//! A grid rqrr detected, sampled once and read by the scanner's own
//! functions.
//!
//! rqrr 0.11.0's `get_raw_data` reads a grid's format information, the
//! version its size states and the still-masked stream, sampling the image
//! anew for each read and again for the transposed orientation its mirrored
//! retry decodes. Here the grid is sampled once, one bit per module, and both
//! orientations read that copy: the two format copies with
//! [`format_words`], the version from the size, the stream in placement
//! order with [`masked_stream`]. Each read equals rqrr's on the same grid
//! (the tests below hold rqrr's own reads against them on every format word
//! and every version, as sampled and transposed). The format correction is
//! rqrr's rule ([`correct_format`]), not the minimum-distance rule of the
//! re-read ([`crate::engine::locate::decode_format`]): of the 32,768 words
//! they differ on 576, each four or more bits from every format codeword,
//! which rqrr's rule corrects and the minimum-distance rule refuses.

use crate::engine::MaskedStream;
use crate::engine::locate::{format_words, masked_stream};
use crate::report::{EcLevel, Point};

/// One detected grid as sampled: its module count per side, whether each
/// module is dark, and its bounds.
#[derive(Debug)]
pub(super) struct SampledGrid {
    /// Module count per side.
    size: usize,
    /// Row-major, `true` where the module sampled dark.
    modules: Vec<bool>,
    /// rqrr's bounds: the frame of `size + 1` cells, top-left, top-right,
    /// bottom-right, bottom-left, in the attempt image's pixels.
    bounds: [Point; 4],
}

/// One orientation of a sampled grid as read: its format information, the
/// version its size states, and its stream, still masked.
#[derive(Debug, Clone)]
pub(super) struct Oriented {
    /// QR version, 1-40.
    pub(super) version: u8,
    /// The format information's EC level.
    pub(super) ec: EcLevel,
    /// The format information's mask pattern, 0-7.
    pub(super) mask: u8,
    /// The data modules in placement order, still masked.
    pub(super) stream: MaskedStream,
}

impl SampledGrid {
    /// A `size`-module grid whose module `(row, column)` is dark when `dark`
    /// says so, sampled once per module.
    pub(super) fn new(
        size: usize,
        bounds: [Point; 4],
        dark: impl Fn(usize, usize) -> bool,
    ) -> Self {
        let modules = (0..size)
            .flat_map(|row| (0..size).map(move |column| (row, column)))
            .map(|(row, column)| dark(row, column))
            .collect();
        Self {
            size,
            modules,
            bounds,
        }
    }

    /// Module count per side.
    pub(super) fn size(&self) -> usize {
        self.size
    }

    /// The grid's bounds, as rqrr measured them.
    pub(super) fn bounds(&self) -> [Point; 4] {
        self.bounds
    }

    /// The version the size states: `(size - 17) / 4` when that is 1-40,
    /// as rqrr's `Version::from_size` (its timing snap makes every grid
    /// `4v + 17` modules, a 17-module one included).
    pub(super) fn version(&self) -> Option<u8> {
        u8::try_from(self.size.saturating_sub(17) / 4)
            .ok()
            .filter(|version| (1..=40).contains(version))
    }

    /// Whether module `(row, column)` is dark, in the orientation read: the
    /// transpose swaps rows and columns (a mirrored symbol).
    fn dark(&self, row: usize, column: usize, transposed: bool) -> bool {
        let (row, column) = if transposed {
            (column, row)
        } else {
            (row, column)
        };
        self.modules
            .get(row * self.size + column)
            .copied()
            .unwrap_or(false)
    }

    /// The grid read as sampled or transposed: `None` when its size states
    /// no version or neither format copy corrects. The first copy decides
    /// when it corrects, the second otherwise, as rqrr reads them.
    pub(super) fn read(&self, transposed: bool) -> Option<Oriented> {
        let version = self.version()?;
        let dark = |row, column| self.dark(row, column, transposed);
        let [first, second] = format_words(self.size, &dark);
        let (ec, mask) = correct_format(first).or_else(|| correct_format(second))?;
        Some(Oriented {
            version,
            ec,
            mask,
            stream: masked_stream(self.size, &dark),
        })
    }
}

/// A polynomial over GF(16), lowest degree first. The error locator of six
/// syndromes has degree at most six, and the multiple of the previous
/// locator added to it at most the locator's length.
type Poly = [u8; 16];

/// αⁱ in GF(16) under x⁴ + x + 1, α = x, for `i` below 15.
const EXP: [u8; 15] = [1, 2, 4, 8, 3, 6, 12, 11, 5, 10, 7, 14, 15, 13, 9];

/// The `i` with αⁱ = `a`, for `a` from 1 to 15 (`LOG[0]` is unused).
const LOG: [u8; 16] = [0, 0, 1, 4, 2, 8, 5, 10, 3, 14, 9, 7, 6, 13, 11, 12];

/// αᵉ.
fn power(exponent: usize) -> u8 {
    EXP[exponent % 15]
}

/// `a · b` in GF(16).
fn mul(a: u8, b: u8) -> u8 {
    if a == 0 || b == 0 {
        0
    } else {
        power(usize::from(LOG[usize::from(a)]) + usize::from(LOG[usize::from(b)]))
    }
}

/// `a / b` in GF(16), for `b` other than zero.
fn div(a: u8, b: u8) -> u8 {
    if a == 0 {
        0
    } else {
        power(usize::from(LOG[usize::from(a)]) + 15 - usize::from(LOG[usize::from(b)]))
    }
}

/// The six syndromes S₁..S₆ of a 15-bit word, bit `j` the coefficient of xʲ:
/// all zero exactly when the word is a format codeword.
fn format_syndromes(word: u16) -> [u8; 6] {
    let mut syndromes = [0; 6];
    for (i, syndrome) in syndromes.iter_mut().enumerate() {
        for j in (0..15).filter(|&j| word & (1 << j) != 0) {
            *syndrome ^= power((i + 1) * j);
        }
    }
    syndromes
}

/// `poly(x)`.
fn evaluate(poly: &Poly, x: u8) -> u8 {
    poly.iter()
        .rev()
        .fold(0, |sum, &coefficient| mul(sum, x) ^ coefficient)
}

/// `target += factor · x^shift · source`, past the last coefficient dropped.
fn add_shifted(target: &mut Poly, source: &Poly, factor: u8, shift: usize) {
    for (to, &from) in target.iter_mut().skip(shift).zip(source) {
        *to ^= mul(from, factor);
    }
}

/// The error locator of six syndromes, by Berlekamp-Massey as rqrr 0.11.0
/// (quirc lineage) computes it.
fn berlekamp_massey(syndromes: [u8; 6]) -> Poly {
    let mut locator: Poly = [0; 16];
    locator[0] = 1;
    let mut previous = locator;
    let mut length = 0;
    let mut shift = 1;
    let mut last = 1;
    for (n, &syndrome) in syndromes.iter().enumerate() {
        // `length` is at most `n` here, so `n - i` stays a syndrome index
        let discrepancy =
            (1..=length).fold(syndrome, |sum, i| sum ^ mul(locator[i], syndromes[n - i]));
        let factor = div(discrepancy, last);
        if discrepancy == 0 {
            shift += 1;
        } else if length * 2 <= n {
            let saved = locator;
            add_shifted(&mut locator, &previous, factor, shift);
            previous = saved;
            length = n + 1 - length;
            last = discrepancy;
            shift = 1;
        } else {
            add_shifted(&mut locator, &previous, factor, shift);
            shift += 1;
        }
    }
    locator
}

/// The EC level and mask of an unmasked format word (`^ 0x5412`), corrected
/// as rqrr 0.11.0 corrects it: Berlekamp-Massey's locator over the six
/// syndromes, every one of the 15 positions whose inverse is one of its
/// roots flipped, and the result kept only when it is a codeword. Within
/// three bit errors this is the nearest codeword; past three it is the
/// codeword some locators reach, where the minimum-distance rule refuses.
pub(super) fn correct_format(word: u16) -> Option<(EcLevel, u8)> {
    let mut corrected = word;
    let syndromes = format_syndromes(word);
    if syndromes != [0; 6] {
        let locator = berlekamp_massey(syndromes);
        for i in 0..15 {
            if evaluate(&locator, power(15 - i)) == 0 {
                corrected ^= 1 << i;
            }
        }
        if format_syndromes(corrected) != [0; 6] {
            return None;
        }
    }
    let data = corrected >> 10;
    let ec = match data >> 3 {
        0 => EcLevel::M,
        1 => EcLevel::L,
        2 => EcLevel::H,
        3 => EcLevel::Q,
        _ => return None,
    };
    Some((ec, u8::try_from(data & 7).ok()?))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use std::cell::Cell;
    use std::fmt::Display;

    use super::{Oriented, SampledGrid, correct_format, format_syndromes, mul};
    use crate::engine::locate::{decode_format, format_words};
    use crate::report::{EcLevel, Point};

    const NOWHERE: [Point; 4] = [Point { x: 0.0, y: 0.0 }; 4];

    /// The words four or more bits from every format codeword that rqrr's
    /// rule corrects to one, where the minimum-distance rule refuses: 576
    /// of the 14,336 such words.
    const PAST_THREE: usize = 576;

    /// rqrr's grid with x and y swapped: what its mirrored retry reads.
    struct Transposed<'g, G>(&'g G);

    impl<G: rqrr::BitGrid> rqrr::BitGrid for Transposed<'_, G> {
        fn size(&self) -> usize {
            self.0.size()
        }

        fn bit(&self, y: usize, x: usize) -> bool {
            self.0.bit(x, y)
        }
    }

    type RqrrRead = Result<(rqrr::MetaData, rqrr::RawData), rqrr::DeQRError>;

    /// rqrr's own read of a `size`-module grid (row-major `modules`), as
    /// sampled or transposed.
    fn rqrr_read(size: usize, modules: &[bool], transposed: bool) -> RqrrRead {
        let grid = rqrr::SimpleGrid::from_func(size, |x, y| modules[y * size + x]);
        if transposed {
            rqrr::Grid::new(Transposed(&grid)).get_raw_data()
        } else {
            rqrr::Grid::new(grid).get_raw_data()
        }
    }

    /// The scanner's read of the same grid.
    fn own_read(size: usize, modules: &[bool], transposed: bool) -> Option<Oriented> {
        SampledGrid::new(size, NOWHERE, |row, column| modules[row * size + column]).read(transposed)
    }

    /// rqrr's two-bit format field: M=0 · L=1 · H=2 · Q=3.
    fn level(field: u16) -> EcLevel {
        match field {
            0 => EcLevel::M,
            1 => EcLevel::L,
            2 => EcLevel::H,
            3 => EcLevel::Q,
            _ => panic!("rqrr's format field {field}"),
        }
    }

    /// Both refuse, or both read the same version, EC level, mask and
    /// stream.
    fn assert_same_read(ours: Option<Oriented>, theirs: RqrrRead, what: &dyn Display) {
        match (ours, theirs) {
            (None, Err(_)) => {}
            (Some(ours), Ok((meta, raw))) => {
                assert_eq!(
                    (usize::from(ours.version), ours.ec, u16::from(ours.mask)),
                    (meta.version.0, level(meta.ecc_level), meta.mask),
                    "{what}"
                );
                assert_eq!(ours.stream.bit_len, raw.len, "{what}");
                assert_eq!(ours.stream.bits, raw.data[..raw.len.div_ceil(8)], "{what}");
            }
            (ours, theirs) => panic!(
                "{what}: ours {ours:?}, rqrr's {:?}",
                theirs.map(|(meta, _)| meta)
            ),
        }
    }

    /// Writes `word` (unmasked, as read) into format copy `copy` (0 or 1) of
    /// a `size`-module grid, at rqrr's positions (`read_format`): the first
    /// copy bit 0 first, the second most significant bit first.
    fn place_format(modules: &mut [bool], size: usize, copy: usize, word: u16) {
        const XS: [usize; 15] = [8, 8, 8, 8, 8, 8, 8, 8, 7, 5, 4, 3, 2, 1, 0];
        const YS: [usize; 15] = [0, 1, 2, 3, 4, 5, 7, 8, 8, 8, 8, 8, 8, 8, 8];
        let masked = word ^ 0x5412;
        let bit = |i: usize| masked & (1 << i) != 0;
        if copy == 0 {
            for (i, (&y, &x)) in YS.iter().zip(&XS).enumerate() {
                modules[y * size + x] = bit(i);
            }
        } else {
            for i in 0..7 {
                modules[(size - 1 - i) * size + 8] = bit(14 - i);
            }
            for i in 0..8 {
                modules[8 * size + size - 8 + i] = bit(7 - i);
            }
        }
    }

    /// The format codeword of five data bits (EC level, then mask).
    fn codeword(data: u16) -> u16 {
        let mut remainder = data << 10;
        for bit in (10..15).rev() {
            if remainder & (1 << bit) != 0 {
                remainder ^= 0x537 << (bit - 10);
            }
        }
        (data << 10) | remainder
    }

    /// A deterministic fill: a linear congruential sequence, its top bit
    /// per module.
    fn noise(size: usize, seed: u32) -> Vec<bool> {
        let mut state = seed.wrapping_mul(2_654_435_761).wrapping_add(1);
        (0..size * size)
            .map(|_| {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                state >> 31 == 1
            })
            .collect()
    }

    fn transpose(modules: &[bool], size: usize) -> Vec<bool> {
        (0..size * size)
            .map(|i| modules[(i % size) * size + i / size])
            .collect()
    }

    #[test]
    fn format_correction_equals_rqrrs_on_every_word_in_either_copy() {
        // a version 1 grid, every module light but the two format copies
        let read = |first, second| {
            let mut modules = vec![false; 21 * 21];
            place_format(&mut modules, 21, 0, first);
            place_format(&mut modules, 21, 1, second);
            let dark = |row: usize, column: usize| modules[row * 21 + column];
            assert_eq!(format_words(21, &dark), [first, second]);
            (
                own_read(21, &modules, false),
                rqrr_read(21, &modules, false),
            )
        };
        // a word rqrr refuses keeps the other copy alone in the decision
        let refused = (0..1 << 15)
            .find(|&word| read(word, word).1.is_err())
            .expect("rqrr refuses some word");
        assert_eq!(correct_format(refused), None);
        let (mut accepted, mut past_three) = (0, 0);
        for word in 0..1u16 << 15 {
            for (first, second, copy) in [(word, refused, "first"), (refused, word, "second")] {
                let (ours, theirs) = read(first, second);
                assert_same_read(ours, theirs, &format_args!("{word:#06x}, {copy} copy"));
            }
            // the re-read's minimum-distance rule agrees within three bit
            // errors; past three, only rqrr's rule ever corrects
            match (correct_format(word), decode_format(word)) {
                (Some(ours), Some(nearest)) => {
                    assert_eq!(ours, nearest, "{word:#06x}");
                    accepted += 1;
                }
                (Some(_), None) => past_three += 1,
                (None, nearest) => assert_eq!(nearest, None, "{word:#06x}"),
            }
        }
        // 32 codewords, each with 1 + 15 + 105 + 455 words within three
        // bit errors
        assert_eq!(accepted, 32 * 576);
        assert_eq!(past_three, PAST_THREE);
    }

    #[test]
    fn a_word_and_its_complement_share_their_syndromes() {
        // the all-ones word is a codeword: 1 is not a root of the generator
        assert_eq!(format_syndromes(0x7fff), [0; 6]);
        for word in 0..1u16 << 15 {
            assert_eq!(
                format_syndromes(word),
                format_syndromes(!word & 0x7fff),
                "{word:#06x}"
            );
        }
    }

    #[test]
    fn every_even_syndrome_is_the_square_of_its_half() {
        // S₂ₖ = Sₖ² for a binary word: the premise that makes the
        // discrepancy of every even syndrome zero in berlekamp_massey
        let mut nonzero = 0;
        for word in 0..1u16 << 15 {
            let s = format_syndromes(word);
            for k in 1..=3 {
                assert_eq!(
                    s[2 * k - 1],
                    mul(s[k - 1], s[k - 1]),
                    "{word:#06x}, S{}",
                    2 * k
                );
            }
            nonzero += usize::from(s != [0; 6]);
        }
        // every word but the 32 codewords has a syndrome
        assert_eq!(nonzero, (1 << 15) - 32);
    }

    #[test]
    fn reads_equal_rqrrs_at_every_version_as_sampled_and_transposed() {
        // each version and orientation: both format copies valid, only the
        // second, neither (noise); the noise around them differs per case
        for version in 1..=40u16 {
            let size = usize::from(version) * 4 + 17;
            for transposed in [false, true] {
                for valid in [2, 1, 0] {
                    let case = u32::from(version) * 6 + u32::from(transposed) * 3 + valid;
                    let data = u16::try_from(case % 32).unwrap();
                    // the grid as the orientation reads it, then as stored
                    let mut read = noise(size, case);
                    for copy in (2 - valid)..2 {
                        place_format(
                            &mut read,
                            size,
                            usize::try_from(copy).unwrap(),
                            codeword(data),
                        );
                    }
                    let stored = if transposed {
                        transpose(&read, size)
                    } else {
                        read
                    };
                    let ours = own_read(size, &stored, transposed);
                    if valid == 2 {
                        let oriented = ours.as_ref().expect("both copies are codewords");
                        assert_eq!(u16::from(oriented.version), version);
                    }
                    assert_same_read(
                        ours,
                        rqrr_read(size, &stored, transposed),
                        &format_args!("v{version}, transposed {transposed}, {valid} valid"),
                    );
                }
            }
        }
        // sizes past the versions: both refuse
        for size in [17, 181] {
            let mut modules = vec![false; size * size];
            place_format(&mut modules, size, 0, codeword(0b01_000));
            place_format(&mut modules, size, 1, codeword(0b01_000));
            assert!(own_read(size, &modules, false).is_none(), "{size}");
            assert!(matches!(
                rqrr_read(size, &modules, false),
                Err(rqrr::DeQRError::InvalidVersion)
            ));
        }
    }

    #[test]
    fn a_grid_is_sampled_once_per_module_and_read_either_way() {
        let calls = Cell::new(0);
        let dark = |row: usize, column: usize| (row * 3 + column).is_multiple_of(5);
        let grid = SampledGrid::new(25, NOWHERE, |row, column| {
            calls.set(calls.get() + 1);
            dark(row, column)
        });
        assert_eq!(calls.get(), 25 * 25);
        for row in 0..25 {
            for column in 0..25 {
                assert_eq!(grid.dark(row, column, false), dark(row, column));
                assert_eq!(grid.dark(row, column, true), dark(column, row));
            }
        }
        assert_eq!(grid.size(), 25);
        assert_eq!(grid.version(), Some(2));
    }
}
