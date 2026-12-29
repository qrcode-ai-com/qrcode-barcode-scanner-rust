//! The digits of an EAN-13, a UPC-A, an EAN-8 or a UPC-E, asked of the light
//! of the row that read them (07-pipeline § Acceptance, rule 3).
//!
//! A reader takes the widths of the bars and of the spaces of a row, in
//! whole pixels, and gives the digit whose four widths lie nearest. The
//! digits 1 and 7, and the digits 2 and 8, have the same four widths but for
//! one module moved from each bar to the space beside it: bars printed or
//! binarized a little wide read a 1 as a 7, bars a little thin a 7 as a 1. A
//! change of two or three digits that leaves the check digit right gives a
//! number that is on no product of the image, and every row of the symbol
//! says it again.
//!
//! The row says more than its widths. Here the modules of the number read
//! are laid along the row, the light of each is measured by area, and a
//! model explains it: an even dark, an even light, a slope across the
//! symbol, and what a module takes from a neighbour of the other colour (its
//! blur, and bars that grow or shrink, the same everywhere). Then the digit
//! that explains each seven modules best is taken. When those digits make
//! another number with a right check digit, and that number leaves less than
//! half ([`CLEARLY`]) of the light the number read leaves unexplained, the
//! read is refused. It is never replaced: the row says the number read is
//! wrong, not that the other one is right. Where the number read explains
//! most of the light, as a symbol does, another one that leaves less than it
//! does is enough ([`BETTER`]): bars under two pixels a module, drawn on whole
//! pixels and made smaller, read four or five digits wrong, and the light of
//! such a row is far from either number. A UPC-E, which two sizes must read,
//! is not asked so much, nor is a row the number read explains well ([`NEAR`]).
//!
//! Such a row is asked from its other end too. The right half of an EAN-13 read
//! backward is six digits of set B, and small bars turn some of them into set
//! A: a first digit is found, and the check digit is right one time in ten.
//! The number drawn cannot be written in that direction, so no digits say it
//! there.
//!
//! The two short symbols are also asked whether the row holds one at all
//! ([`FOREIGN`]): the bars of a longer symbol, or of a `DataBar`, can give
//! eight digits with a right check digit, and every row of it gives them. So
//! are the four when they were read without a quiet zone, with less left to
//! explain ([`CROPPED`]), and every number read along bars that were looked for on
//! a slant: a reader that crosses the bars of a small symbol there can give
//! another number than the one drawn. On a round product the middle of such a row
//! lies some modules from where its ends put it, and is looked for ([`BENT`]).
//!
//! The characters of a Code 128 are asked the same questions ([`code128`]).

mod code128;

pub(crate) use code128::says_other_characters;
// for the tests of `scan_line`, which need the general decoder
#[cfg(all(test, feature = "engine-rxing"))]
pub(crate) use code128::symbol as code128_symbol;

use crate::report::Symbology;

/// The other number must leave less than this share of the light that the
/// number read leaves unexplained. Measured on 6,030 true reads of synthetic
/// pages (1.25 to 6 px per module, turned 0 to 185 degrees, blurred, noisy,
/// bars grown): none has another valid number under 0.58, while the wrong
/// numbers lie from 0.01 to 0.47.
const CLEARLY: f64 = 0.5;

/// The same where the number read leaves no more than [`FOREIGN`] of the
/// row's variation unexplained: a symbol lies there. None of the
/// true reads measured on such rows, drawn or photographed, has another valid
/// number that leaves less than it does; a wrong one has the number drawn, by a
/// little at times.
const BETTER: f64 = 0.9;

/// Under this share of its variation left unexplained, a row is as near the
/// number read as that of a symbol drawn or photographed well: only what says
/// [`CLEARLY`] another one is looked for, and not from its other end.
const NEAR: f64 = 0.05;

/// How many times the digits of a row are taken again from what the ones
/// before say of its light.
const ROUNDS: usize = 3;

/// Under this share of its variation left unexplained, a row says the
/// number read and nothing else is asked.
const SETTLED: f64 = 0.01;

/// Over this share of its variation left unexplained, a row holds no EAN-8
/// and no UPC-E. The middle of a longer symbol, an EAN-13 or a UPC-A crossed
/// at a slant, can give eight digits with a right check digit, and so can the
/// bars of a `DataBar`: a reader forgives each width a third of a module, and
/// the widths of eight digits read there lie that far from any drawn ones.
/// Read on 36,000 drawn pictures of `DataBar` symbols, such digits left 0.35
/// of the variation or more; those of a drawn or photographed symbol lose
/// none of their reads at 0.2.
const FOREIGN: f64 = 0.3;

/// The same for a read made without a quiet zone, and for an EAN-8 or a UPC-E
/// that has none at one end: only its bars say that a symbol lies there. On
/// 72,000 drawn pictures of symbols cut anywhere, 41 numbers of no symbol were
/// read with added light, and none under this limit; on 21,600 of whole symbols
/// cropped to their bars, it cost no read.
///
/// And for a number read along bars laid from their slant. Of 5,181 right ones, on
/// drawn pages, 17 leave more; the wrong ones, from 0.12 on.
const CROPPED: f64 = 0.1;

/// How far the middle of a symbol laid from its slant is looked for on each side
/// of where its ends put it, in modules. Measured on 104 photographs of packs, each
/// turned four ways: the furthest one lies five from there.
const BENT: i32 = 6;

/// The light and dark modules of the digits 0 to 9 left of the middle guard,
/// odd parity (set A), the first module on the high bit. Set C is their
/// complement, set B the mirror of set C.
const SET_A: [u8; 10] = [
    0b000_1101, 0b001_1001, 0b001_0011, 0b011_1101, 0b010_0011, 0b011_0001, 0b010_1111, 0b011_1011,
    0b011_0111, 0b000_1011,
];

/// The first digit of an EAN-13, as the sets of its six left digits: a bit
/// for each, the first on the high one, set for set B.
const FIRST_DIGIT: [u8; 10] = [
    0b00_0000, 0b00_1011, 0b00_1101, 0b00_1110, 0b01_0011, 0b01_1001, 0b01_1100, 0b01_0101,
    0b01_0110, 0b01_1010,
];

/// The check digit of a UPC-E, as the sets of its six digits when its first
/// digit is 0: a bit for each, the first on the high one, set for set B. For
/// a first digit 1 the two sets change places.
const CHECK_DIGIT: [u8; 10] = [
    0b11_1000, 0b11_0100, 0b11_0010, 0b11_0001, 0b10_1100, 0b10_0110, 0b10_0011, 0b10_1010,
    0b10_1001, 0b10_0101,
];

/// Modules of a digit.
const DIGIT: usize = 7;

/// Modules from the edge of the symbol to the middle of its start guard.
const GUARD: f64 = 1.5;

/// Columns of the model: even light, slope, dark, a dark module's light
/// neighbours, a light module's dark neighbours.
const TERMS: usize = 5;

/// How far along the row the modules are moved to find where they lie, in
/// modules: at the start, at the end, in the middle, and one half against
/// the other.
type Shift = [f64; 4];

/// Where the modules that `shift` lays lie for who reads the row from its other
/// end: what is a little further along is a little nearer.
fn from_the_other_end([first, last, middle, halves]: Shift) -> Shift {
    [-last, -first, -middle, halves]
}

/// A character set of the UPC/EAN symbologies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Set {
    A,
    B,
    C,
}

impl Set {
    /// The modules of `digit`, the first on the high bit of seven.
    fn modules(self, digit: usize) -> u8 {
        let odd = SET_A[digit];
        match self {
            Self::A => odd,
            Self::B => (!odd & 0x7f).reverse_bits() >> 1,
            Self::C => !odd & 0x7f,
        }
    }
}

/// The digits of a number, without its check of parity: where each one's
/// modules start and the sets it may be drawn in.
struct Layout {
    places: Vec<(usize, &'static [Set])>,
    /// The dark modules of its guards.
    guards: Vec<usize>,
    modules: usize,
    /// Where the second point of a read lies, in modules: the middle of the
    /// end pattern.
    end: f64,
}

impl Layout {
    /// A symbol of `half` digits either side of its middle guard, the left
    /// ones drawn in `left`.
    fn of(half: usize, left: &'static [Set]) -> Self {
        let right = 3 + half * DIGIT + 5;
        let modules = right + half * DIGIT + 3;
        #[expect(clippy::cast_precision_loss, reason = "at most 95 modules")]
        let end = modules as f64 - GUARD;
        Self {
            places: (0..half)
                .map(|i| (3 + i * DIGIT, left))
                .chain((0..half).map(|i| (right + i * DIGIT, &[Set::C][..])))
                .collect(),
            guards: vec![0, 2, right - 4, right - 2, modules - 3, modules - 1],
            modules,
            end,
        }
    }

    /// A UPC-E: six digits after the start guard, and an end pattern of six
    /// modules, three of them dark.
    fn upce() -> Self {
        Self {
            places: (0..6)
                .map(|i| (3 + i * DIGIT, &[Set::A, Set::B][..]))
                .collect(),
            guards: vec![0, 2, 46, 48, 50],
            modules: 51,
            end: 48.0,
        }
    }

    /// Whether module `k` is the same for every number: one of a guard, or the
    /// first or the last of a digit.
    fn same_for_all(&self, k: usize) -> bool {
        !self
            .places
            .iter()
            .any(|&(at, _)| (at + 1..at + DIGIT - 1).contains(&k))
    }

    /// The modules of the symbol that carries `digits`, dark ones `true`.
    fn drawn(&self, digits: &[(Set, usize)]) -> Vec<bool> {
        let mut modules = vec![false; self.modules];
        for guard in &self.guards {
            modules[*guard] = true;
        }
        for ((start, _), (set, digit)) in self.places.iter().zip(digits) {
            let pattern = set.modules(*digit);
            for i in 0..DIGIT {
                modules[start + i] = pattern >> (DIGIT - 1 - i) & 1 == 1;
            }
        }
        modules
    }
}

/// The digits of `number` as `symbology` draws them, and where: `None` when
/// it is no number of the 8, 12 or 13 digits it holds.
fn drawn_digits(symbology: Symbology, number: &[u8]) -> Option<(Layout, Vec<(Set, usize)>)> {
    let digits = number
        .iter()
        .map(|c| c.is_ascii_digit().then(|| usize::from(c - b'0')))
        .collect::<Option<Vec<usize>>>()?;
    let (first, rest) = match digits.len() {
        8 if symbology == Symbology::UpcE => {
            let sets = upce_sets(digits[0], digits[7])?;
            return Some((
                Layout::upce(),
                sets.into_iter().zip(digits[1..7].iter().copied()).collect(),
            ));
        }
        8 => {
            let sets = [Set::A, Set::C].into_iter().flat_map(|set| [set; 4]);
            return Some((Layout::of(4, &[Set::A]), sets.zip(digits).collect()));
        }
        12 => (0, &digits[..]),
        13 => (digits[0], &digits[1..]),
        _ => return None,
    };
    let sets = (0..12).map(
        |i| match FIRST_DIGIT[first] >> (5_usize.saturating_sub(i)) & 1 {
            _ if i >= 6 => Set::C,
            0 => Set::A,
            _ => Set::B,
        },
    );
    Some((
        Layout::of(6, &[Set::A, Set::B]),
        sets.zip(rest.iter().copied()).collect(),
    ))
}

/// The sets that draw the six digits of a UPC-E whose first digit is `first`
/// and whose check digit is `check`; `None` for another first digit than 0
/// and 1.
fn upce_sets(first: usize, check: usize) -> Option<[Set; 6]> {
    (first < 2).then(|| {
        std::array::from_fn(|i| {
            let set_b = usize::from(CHECK_DIGIT[check] >> (5 - i) & 1) != first;
            if set_b { Set::B } else { Set::A }
        })
    })
}

/// Whether the six `digits` of a UPC-E are a number: their sets name a first
/// digit and the check digit of the UPC-A they stand for.
fn is_a_upce(digits: &[(Set, usize)]) -> bool {
    let sets = |(first, check): &(usize, usize)| {
        upce_sets(*first, *check)
            .is_some_and(|sets| sets.iter().eq(digits.iter().map(|(set, _)| set)))
    };
    let Some((first, check)) = (0..2)
        .flat_map(|first| (0..10).map(move |check| (first, check)))
        .find(sets)
    else {
        return false;
    };
    let number: String = std::iter::once(first)
        .chain(digits.iter().map(|(_, digit)| *digit))
        .chain([check])
        .map(|digit| char::from(b"0123456789"[digit]))
        .collect();
    crate::gs1::expand_upce_to_upca(&number).is_some_and(|upca| crate::gs1::check_digit_ok(&upca))
}

/// Whether `digits` are a number: the sets of its left half name a first
/// digit, and its check digit is right.
fn is_a_number(digits: &[(Set, usize)]) -> bool {
    if digits.len() == 6 {
        return is_a_upce(digits);
    }
    let first = if digits.len() == 12 {
        let sets = digits[..6]
            .iter()
            .fold(0, |sets, (set, _)| sets << 1 | u8::from(*set == Set::B));
        let Some(first) = FIRST_DIGIT.iter().position(|own| *own == sets) else {
            return false;
        };
        first
    } else {
        0
    };
    // the weights run 1, 3, 1 … from the check digit: the first digit of an
    // EAN-13 is its thirteenth
    let sum: usize = digits
        .iter()
        .rev()
        .enumerate()
        .map(|(i, (_, digit))| if i % 2 == 0 { *digit } else { 3 * digit })
        .sum();
    (sum + first).is_multiple_of(10)
}

/// The light of one row of a symbol, from its first pixel to its last in the
/// direction it was read.
struct Row {
    /// The light of the pixels before each one.
    before: Vec<f64>,
    /// The middle of the start guard, in pixels.
    start: f64,
    /// Pixels a module.
    module: f64,
    /// Modules between the middles of the two guards.
    span: f64,
    /// Modules from the edge of the symbol to the middle of its start guard.
    guard: f64,
}

impl Row {
    /// The row of `pixels`, in the direction it was read, across a symbol
    /// whose two guards have their middles at `start` and `end`, `span`
    /// modules apart, the first one `guard` modules from its edge. `None`
    /// under half a pixel a module: the row then says nothing of it.
    fn of(pixels: &[u8], (start, end): (f32, f32), span: f64, guard: f64) -> Option<Self> {
        let module = f64::from(end - start) / span;
        if pixels.is_empty() || !module.is_finite() || module < 0.5 {
            return None;
        }
        let mut before = Vec::with_capacity(pixels.len() + 1);
        before.push(0.0);
        let mut sum = 0.0;
        for pixel in pixels {
            sum += f64::from(*pixel);
            before.push(sum);
        }
        Some(Self {
            before,
            start: f64::from(start),
            module,
            span,
            guard,
        })
    }

    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "positions inside one row of the engine-capped image, clamped to it"
    )]
    fn light(&self, modules: usize, shift: Shift) -> Vec<f64> {
        let pixels = self.before.len() - 1;
        let edge = |k: usize| {
            let from_start = k as f64 - self.guard;
            let t = from_start / self.span;
            let bend = 4.0 * t * (1.0 - t);
            let moved = shift[0] * (1.0 - t)
                + shift[1] * t
                + shift[2] * bend
                + shift[3] * 2.5 * bend * (1.0 - 2.0 * t);
            (self.start + (from_start + moved) * self.module).clamp(0.0, pixels as f64)
        };
        let sum = |x: f64| {
            let whole = (x as usize).min(pixels - 1);
            self.before[whole] + (x - whole as f64) * (self.before[whole + 1] - self.before[whole])
        };
        (0..modules)
            .map(|k| {
                let (from, to) = (edge(k), edge(k + 1));
                (sum(to) - sum(from)) / (to - from).max(1e-6)
            })
            .collect()
    }
}

/// How the light of a symbol's modules is explained: an orthonormal basis of
/// the model's columns over the modules asked, and what brings a coefficient
/// back to its column.
struct Model {
    basis: Vec<Vec<f64>>,
    /// `back[i][j]`: the part of column `j` along `basis[i]`.
    back: [[f64; TERMS]; TERMS],
}

/// The model's columns at one module: `at` its place in the symbol from -1
/// to 1, `dark` whether it is, `darks` how many of its two neighbours are.
fn terms(at: f64, dark: bool, darks: f64) -> [f64; TERMS] {
    if dark {
        [1.0, at, 1.0, 2.0 - darks, 0.0]
    } else {
        [1.0, at, 0.0, 0.0, darks]
    }
}

/// Where module `k` of `modules` lies in the symbol, from -1 to 1.
#[expect(clippy::cast_precision_loss, reason = "as many modules as a row holds")]
fn place(k: usize, modules: usize) -> f64 {
    2.0 * k as f64 / (modules - 1) as f64 - 1.0
}

/// How many neighbours of module `k` are dark, a light one past each end.
fn dark_neighbours(modules: &[bool], k: usize) -> f64 {
    let before = k > 0 && modules[k - 1];
    let after = modules.get(k + 1).copied().unwrap_or(false);
    f64::from(u8::from(before) + u8::from(after))
}

impl Model {
    /// The model of `modules`, fitted on those `asked` accepts.
    fn of(modules: &[bool], asked: impl Fn(usize) -> bool) -> Self {
        let rows: Vec<[f64; TERMS]> = (0..modules.len())
            .map(|k| {
                if asked(k) {
                    let at = place(k, modules.len());
                    terms(at, modules[k], dark_neighbours(modules, k))
                } else {
                    [0.0; TERMS]
                }
            })
            .collect();
        let mut basis: Vec<Vec<f64>> = Vec::with_capacity(TERMS);
        let mut back = [[0.0; TERMS]; TERMS];
        for j in 0..TERMS {
            let mut column: Vec<f64> = rows.iter().map(|row| row[j]).collect();
            for (i, unit) in basis.iter().enumerate() {
                let along = dot(unit, &column);
                back[i][j] = along;
                for (c, u) in column.iter_mut().zip(unit) {
                    *c -= along * u;
                }
            }
            // a column the others already give explains nothing more
            let length = dot(&column, &column).sqrt();
            if length > 1e-6 {
                back[j][j] = length;
                for c in &mut column {
                    *c /= length;
                }
            } else {
                column.fill(0.0);
            }
            basis.push(column);
        }
        Self { basis, back }
    }

    /// What the model leaves of `light` over the modules `asked` accepts.
    fn left(&self, light: &[f64], asked: impl Fn(usize) -> bool) -> f64 {
        let whole: f64 = light
            .iter()
            .enumerate()
            .filter(|(k, _)| asked(*k))
            .map(|(_, y)| y * y)
            .sum();
        let explained: f64 = self.basis.iter().map(|unit| dot(unit, light).powi(2)).sum();
        (whole - explained).max(0.0)
    }

    /// The coefficients that explain `light` best.
    fn coefficients(&self, light: &[f64]) -> [f64; TERMS] {
        let mut found = [0.0; TERMS];
        for i in (0..TERMS).rev() {
            if self.back[i][i] > 0.0 {
                let known: f64 = (i + 1..TERMS).map(|j| self.back[i][j] * found[j]).sum();
                found[i] = (dot(&self.basis[i], light) - known) / self.back[i][i];
            }
        }
        found
    }

    /// The shift, from `shift` on, that leaves least of the row's light, and
    /// what it leaves: a descent on each term of the shift in turn, by half a
    /// module, a quarter, an eighth.
    fn settle(&self, row: &Row, shift: Shift, asked: &dyn Fn(usize) -> bool) -> (f64, Shift) {
        let modules = self.basis[0].len();
        let left = |shift| self.left(&row.light(modules, shift), asked);
        let (mut least, mut best) = (left(shift), shift);
        for step in [0.5, 0.25, 0.125] {
            for _ in 0..2 {
                let before = least;
                for term in 0..best.len() {
                    for by in [-step, step] {
                        let mut tried = best;
                        tried[term] += by;
                        let found = left(tried);
                        if found < least {
                            (least, best) = (found, tried);
                        }
                    }
                }
                // a term moves only when less is left
                if least >= before {
                    break;
                }
            }
        }
        (least, best)
    }

    /// [`Self::settle`] on a row laid along the bars of a symbol that may be
    /// round: where its ends put the modules, or, when more than [`CROPPED`] of the
    /// light is left there, from the place of its middle that leaves least.
    fn settle_bent(&self, row: &Row) -> (f64, Shift) {
        let everywhere = |_: usize| true;
        let modules = self.basis[0].len();
        let even = self.settle(row, Shift::default(), &everywhere);
        if even.0 <= CROPPED * varies(&row.light(modules, even.1)) {
            return even;
        }
        let (_, middle) = (-BENT..=BENT)
            .map(|middle| [0.0, 0.0, f64::from(middle), 0.0])
            .map(|shift| (self.left(&row.light(modules, shift), everywhere), shift))
            .fold((f64::INFINITY, even.1), |best, next| {
                if next.0 < best.0 { next } else { best }
            });
        let bent = self.settle(row, middle, &everywhere);
        if bent.0 < even.0 { bent } else { even }
    }
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

/// How much the `light` of the modules varies: what an even light leaves.
#[expect(clippy::cast_precision_loss, reason = "as many modules as a row holds")]
fn varies(light: &[f64]) -> f64 {
    let even = light.iter().sum::<f64>() / light.len() as f64;
    light.iter().map(|y| (y - even).powi(2)).sum()
}

/// The digit each seven modules of `light` say, given what a dark and a
/// light module look like in this symbol (`found`) and the `modules` around
/// each digit.
fn nearest(
    layout: &Layout,
    modules: &[bool],
    light: &[f64],
    found: &[f64; TERMS],
) -> Vec<(Set, usize)> {
    let left_by = |start: usize, set: Set, digit: usize| -> f64 {
        let pattern = set.modules(digit);
        let dark = |i: usize| match i {
            0 => modules[start - 1],
            _ if i > DIGIT => modules[start + DIGIT],
            _ => pattern >> (DIGIT - i) & 1 == 1,
        };
        (1..=DIGIT)
            .map(|i| {
                let k = start + i - 1;
                let darks = f64::from(u8::from(dark(i - 1)) + u8::from(dark(i + 1)));
                let own = terms(place(k, layout.modules), dark(i), darks);
                (light[k] - dot(&own, found)).powi(2)
            })
            .sum()
    };
    layout
        .places
        .iter()
        .map(|&(start, sets)| {
            let mut least = (f64::INFINITY, (Set::A, 0));
            for &set in sets {
                for digit in 0..SET_A.len() {
                    let left = left_by(start, set, digit);
                    if left < least.0 {
                        least = (left, (set, digit));
                    }
                }
            }
            least.1
        })
        .collect()
}

/// Whether the digits that `row` itself says are a number other than `own` that
/// leaves less than `most` of its light: taken from where `shift` lays the
/// modules and what `found` says a dark and a light one look like, then again
/// from what those digits say. The modules beside a digit are the same for
/// every number, a guard or the edge of another digit, so any `modules` do.
fn says_a_number(
    (layout, modules): (&Layout, &[bool]),
    own: Option<&[(Set, usize)]>,
    row: &Row,
    (mut shift, mut found): (Shift, [f64; TERMS]),
    most: f64,
) -> bool {
    let everywhere = |_: usize| true;
    (0..ROUNDS).any(|_| {
        let light = row.light(layout.modules, shift);
        let digits = nearest(layout, modules, &light, &found);
        if own == Some(&digits[..]) {
            return false;
        }
        let other = Model::of(&layout.drawn(&digits), everywhere);
        let (left, settled) = other.settle(row, shift, &everywhere);
        shift = settled;
        found = other.coefficients(&row.light(layout.modules, shift));
        is_a_number(&digits) && left < most
    })
}

/// Where a number was read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Setting {
    /// Between its quiet zones.
    Quiet,
    /// Without one of them.
    Bare,
    /// Along bars that were looked for on a slant.
    Laid,
}

/// The most of its variation that the row of a read of `symbology` may leave
/// unexplained; `None` when it is not asked.
fn most_unexplained(symbology: Symbology, setting: Setting) -> Option<f64> {
    match setting {
        Setting::Bare | Setting::Laid => Some(CROPPED),
        Setting::Quiet => matches!(symbology, Symbology::Ean8 | Symbology::UpcE).then_some(FOREIGN),
    }
}

/// Whether the light of the row that read `number` clearly says another one,
/// or, asked in its `setting` whether it holds one at all, leaves more of its
/// variation unexplained than it may ([`most_unexplained`]).
/// `pixels` are those of the row in the direction it was read, `ends` the
/// middles of its two guards.
/// `false` for a number of no known layout, or a symbol under half a pixel a
/// module: the row then says nothing of it.
pub(crate) fn says_another_number(
    symbology: Symbology,
    number: &[u8],
    pixels: &[u8],
    ends: (f32, f32),
    setting: Option<Setting>,
) -> bool {
    let Some((layout, own)) = drawn_digits(symbology, number) else {
        return false;
    };
    let laid = |pixels: &[u8], ends| Row::of(pixels, ends, layout.end - GUARD, GUARD);
    let Some(row) = laid(pixels, ends) else {
        return false;
    };
    let everywhere = |_: usize| true;
    let modules = layout.drawn(&own);
    let model = Model::of(&modules, everywhere);
    let (left, shift) = if setting == Some(Setting::Laid) {
        model.settle_bent(&row)
    } else {
        model.settle(&row, [0.0; 4], &everywhere)
    };
    let light = row.light(layout.modules, shift);
    let varies = varies(&light);
    if left <= SETTLED * varies {
        return false;
    }
    let most = setting.and_then(|setting| most_unexplained(symbology, setting));
    if most.is_some_and(|most| left > most * varies) {
        return true;
    }
    // a UPC-E is published once two sizes read it, and a wrong one asks for the
    // look at another size that gives the right one: it is asked less
    let asked_more = symbology != Symbology::UpcE && left > NEAR * varies;
    let limit = left
        * if asked_more && left <= FOREIGN * varies {
            BETTER
        } else {
            CLEARLY
        };
    // read from the other end, where a UPC-E has no digits to say
    if asked_more {
        let turned: Vec<u8> = pixels.iter().rev().copied().collect();
        #[expect(clippy::cast_precision_loss, reason = "a row of the image")]
        let length = pixels.len() as f32;
        let mut found = model.coefficients(&light);
        found[1] = -found[1];
        let starts = (from_the_other_end(shift), found);
        if laid(&turned, (length - ends.1, length - ends.0))
            .is_some_and(|turned| says_a_number((&layout, &modules), None, &turned, starts, limit))
        {
            return true;
        }
    }
    // where the modules lie is found from the whole number read, then from the
    // digits that have no twin: a number wrong on several digits draws the
    // modules toward what it says. Then from what is the same for every number,
    // the guards and the edges of the digits
    let sure = |k: usize| {
        !layout
            .places
            .iter()
            .zip(&own)
            .any(|(&(at, _), (_, digit))| {
                (at..at + DIGIT).contains(&k) && matches!(digit, 1 | 2 | 7 | 8)
            })
    };
    let fixed = |k: usize| layout.same_for_all(k);
    let says = |model: &Model, shift: Shift| {
        let from = (shift, model.coefficients(&row.light(layout.modules, shift)));
        says_a_number((&layout, &modules), Some(&own), &row, from, limit)
    };
    let laid_from = |asked: &dyn Fn(usize) -> bool| {
        let model = Model::of(&modules, asked);
        let (_, shift) = model.settle(&row, [0.0; 4], asked);
        says(&model, shift)
    };
    says(&model, shift) || laid_from(&sure) || (asked_more && laid_from(&fixed))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn the_places_of_the_modules_go_from_minus_one_to_one() {
        for (k, at) in [(0, -1.0), (1, -0.5), (2, 0.0), (3, 0.5), (4, 1.0)] {
            assert!((place(k, 5) - at).abs() < 1e-12, "module {k}");
        }
    }

    /// Two numbers with a right check digit that differ by three digits: a 1 or
    /// a 2 of the first is a 7 or an 8 of the second.
    const TWINS: [(Symbology, &str, &str); 2] = [
        (Symbology::Ean13, "3982597919071", "3988597979077"),
        (Symbology::UpcE, "01113457", "07773457"),
    ];

    /// The pixels of a row, and the middles of its two guards.
    type Drawn = (Vec<u8>, f32, f32);

    /// The pixels of a row across the symbol that carries `number`
    /// ([`across`]), and where the middles of its guards lie.
    fn row(symbology: Symbology, number: &str, grown: f64) -> Drawn {
        let (layout, own) = drawn_digits(symbology, number.as_bytes()).expect("a number");
        let pixels = across(&layout.drawn(&own), grown);
        #[expect(clippy::cast_possible_truncation, reason = "at most 95 modules")]
        let end = (layout.end as f32 + 10.0) * 2.5;
        (pixels, 11.5 * 2.5, end)
    }

    /// The pixels of a row across `modules`, 2.5 px a module between ten
    /// quiet ones: bars grown by `grown` modules on each side, light 220 on
    /// dark 40.
    pub(super) fn across(modules: &[bool], grown: f64) -> Vec<u8> {
        let count = u32::try_from(modules.len()).expect("few modules");
        let dark = |at: f64| {
            let near = |by: f64| {
                (0..count)
                    .find(|k| (f64::from(*k)..f64::from(k + 1)).contains(&(at + by)))
                    .is_some_and(|k| modules[k as usize])
            };
            // a thinner bar is a wider space
            if grown < 0.0 {
                near(grown) && near(-grown)
            } else {
                near(grown) || near(-grown)
            }
        };
        let width = (f64::from(count) + 20.0) * 2.5;
        let mut pixels = Vec::new();
        let mut x = 0.0;
        while x < width {
            let ink: f64 = (0..10u32)
                .map(|i| (x + f64::from(i) / 10.0 + 0.05) / 2.5 - 10.0)
                .map(|at| f64::from(u8::from(dark(at))))
                .sum();
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "from 40 to 220"
            )]
            pixels.push((220.0 - 18.0 * ink).round() as u8);
            x += 1.0;
        }
        pixels
    }

    /// A module is asked with the two beside it: where the ink spreads, a space
    /// between two bars is darker than one beside a single bar, and a thin bar
    /// lighter than one between two others.
    #[test]
    fn the_digits_of_a_row_are_those_whose_modules_it_shows() {
        let found = [200.0, 0.0, -150.0, 40.0, -80.0];
        for number in ["9506002114949", "4006381333931", "0012345678905"] {
            let (layout, own) = drawn_digits(Symbology::Ean13, number.as_bytes()).unwrap();
            let modules = layout.drawn(&own);
            let light = |k: usize| {
                let darks = dark_neighbours(&modules, k);
                dot(&terms(place(k, layout.modules), modules[k], darks), &found)
            };
            let light: Vec<f64> = (0..layout.modules).map(light).collect();
            assert!(
                nearest(&layout, &modules, &light, &found) == own,
                "{number}"
            );
        }
    }

    /// Whether the row refuses `number`, read between its quiet zones.
    fn refuses(symbology: Symbology, number: &str, row: &Drawn) -> bool {
        refuses_in(Setting::Quiet, symbology, number, row)
    }

    /// Whether the row refuses `number`, read in `setting`.
    fn refuses_in(
        setting: Setting,
        symbology: Symbology,
        number: &str,
        (pixels, start, end): &Drawn,
    ) -> bool {
        let (number, ends) = (number.as_bytes(), (*start, *end));
        says_another_number(symbology, number, pixels, ends, Some(setting))
    }

    /// The row across a round product: the middle of its symbol lies `by` modules
    /// further along than the middle between its ends.
    pub(super) fn bent((pixels, start, end): &Drawn, by: f64) -> Drawn {
        let (from, to) = (f64::from(*start), f64::from(*end));
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_precision_loss,
            clippy::cast_sign_loss,
            reason = "a place of the drawn row"
        )]
        let at = |x: usize| {
            // where the pixel lay before: the bend, which goes on past the two
            // ends, moves less than a pixel for each
            let mut lay = x as f64;
            for _ in 0..40 {
                let t = (lay - from) / (to - from);
                let bend = by * 2.5 * 4.0 * t * (1.0 - t);
                lay = (x as f64 - bend).clamp(0.0, (pixels.len() - 1) as f64);
            }
            let (left, part) = (lay as usize, lay.fract());
            let next = (left + 1).min(pixels.len() - 1);
            let light = f64::from(pixels[left]) * (1.0 - part) + f64::from(pixels[next]) * part;
            light.round() as u8
        };
        ((0..pixels.len()).map(at).collect(), *start, *end)
    }

    /// A row that holds no number, for its check digit is another one, and a number
    /// that differs from it by three digits or four.
    const UNLIKE: [(Symbology, &str, &str); 3] = [
        (Symbology::UpcA, "502759425613", "502759421810"),
        (Symbology::Ean13, "9506002114948", "9506002774943"),
        (Symbology::Ean13, "4006381333932", "4006391333938"),
    ];

    #[test]
    fn a_number_read_along_laid_bars_explains_their_light() {
        for (symbology, drawn, read) in UNLIKE {
            let row = row(symbology, drawn, 0.0);
            // between its quiet zones it is refused for another number alone
            assert!(!refuses(symbology, read, &row), "{read}");
            assert!(
                !refuses_in(Setting::Laid, symbology, drawn, &row),
                "{drawn}"
            );
            assert!(refuses_in(Setting::Laid, symbology, read, &row), "{read}");
        }
    }

    #[test]
    fn the_middle_of_a_round_symbol_is_looked_for_along_laid_bars() {
        for (symbology, drawn, read) in UNLIKE {
            for by in [-5.0, -3.0, 3.0, 5.0] {
                let row = bent(&row(symbology, drawn, 0.0), by);
                let refuses = |number| refuses_in(Setting::Laid, symbology, number, &row);
                assert!(!refuses(drawn), "{drawn} {by}");
                // more places to lie in make no other number agree
                assert!(refuses(read), "{read} {by}");
            }
            // further than any was seen
            let row = bent(&row(symbology, drawn, 0.0), 9.0);
            assert!(refuses_in(Setting::Laid, symbology, drawn, &row));
        }
    }

    /// Four modules of forty pixels, each as light as its place in the row. The
    /// last of the four shifts moves what is before the middle one way and what
    /// is after it the other, most at a quarter from each end: fifteen pixels
    /// here. The third moves all of it one way, most in the middle.
    #[test]
    fn the_edges_of_the_modules_move_as_a_bent_row_does() {
        let pixels: Vec<u8> = (0..200).collect();
        let row = Row::of(&pixels, (20.0, 180.0), 4.0, 0.0).unwrap();
        // the light of whole pixels from one place to another is their mean
        for (shift, edges) in [
            ([0.0; 4], [20.0, 60.0, 100.0, 140.0, 180.0]),
            ([0.0, 0.0, 0.0, 0.4], [20.0, 75.0, 100.0, 125.0, 180.0]),
            ([0.0, 0.0, 0.4, 0.0], [20.0, 72.0, 116.0, 152.0, 180.0]),
        ] {
            let light = row.light(4, shift);
            for (light, edge) in light.iter().zip(edges.windows(2)) {
                let mean = f64::midpoint(edge[0], edge[1] - 1.0);
                assert!((light - mean).abs() < 1e-6, "{light} for {mean}, {shift:?}");
            }
        }
    }

    #[test]
    fn grown_bars_say_the_number_drawn_and_not_its_twin() {
        // bars printed wide read a 1 as a 7 and a 2 as an 8, thin ones the
        // other way about: both numbers have a right check digit
        for (symbology, narrow, wide) in TWINS {
            for grown in [0.0, 0.1, 0.2, 0.25] {
                for (drawn, twin, grown) in [(narrow, wide, grown), (wide, narrow, -grown)] {
                    let row = row(symbology, drawn, grown);
                    assert!(!refuses(symbology, drawn, &row), "{drawn} {grown}");
                    assert!(refuses(symbology, twin, &row), "{drawn} {grown}");
                }
            }
        }
    }

    #[test]
    fn a_number_read_from_the_other_end_is_not_the_one_drawn() {
        // the six digits of set B that the right half gives from its end, some
        // taken for their twin of set A, name a first digit
        for (drawn, other) in [
            ("9506002114949", "7848421108607"),
            ("9506008970167", "6561018004601"),
        ] {
            let (mut pixels, start, end) = row(Symbology::Ean13, drawn, 0.0);
            #[expect(clippy::cast_precision_loss, reason = "a drawn row")]
            let length = pixels.len() as f32;
            pixels.reverse();
            // the ends found where they lie, and by a third of a module off
            for (first, last) in [(0.0, 0.0), (0.8, 0.8), (-0.8, -0.8), (0.8, -0.8)] {
                let row = (pixels.clone(), length - end + first, length - start + last);
                assert!(
                    refuses(Symbology::Ean13, other, &row),
                    "{other} {first} {last}"
                );
            }
        }
    }

    #[test]
    fn a_row_laid_from_its_other_end_has_the_same_modules() {
        let (pixels, start, end) = row(Symbology::Ean13, "9506002114949", 0.1);
        let (layout, _) = drawn_digits(Symbology::Ean13, b"9506002114949").expect("a number");
        let laid = |pixels: &[u8], ends| Row::of(pixels, ends, layout.end - GUARD, GUARD);
        let turned: Vec<u8> = pixels.iter().rev().copied().collect();
        #[expect(clippy::cast_precision_loss, reason = "a drawn row")]
        let length = pixels.len() as f32;
        let turned = laid(&turned, (length - end, length - start)).expect("a row");
        let row = laid(&pixels, (start, end)).expect("a row");
        for shift in [
            [0.0; 4],
            [0.4, 0.0, 0.0, 0.0],
            [0.0, 0.4, 0.0, 0.0],
            [0.0, 0.0, 0.4, 0.0],
            [0.0, 0.0, 0.0, 0.4],
            [0.3, -0.2, 0.1, -0.4],
        ] {
            let mut light = turned.light(layout.modules, from_the_other_end(shift));
            light.reverse();
            for (k, (there, here)) in light
                .iter()
                .zip(row.light(layout.modules, shift))
                .enumerate()
            {
                assert!((there - here).abs() < 1e-3, "{shift:?}, module {k}");
            }
        }
    }

    #[test]
    fn the_modules_the_same_for_every_number_are_those_no_digit_changes() {
        for (symbology, number) in [
            (Symbology::Ean13, "9506002114949"),
            (Symbology::Ean8, "96385074"),
            (Symbology::UpcE, "01234565"),
        ] {
            let (layout, _) = drawn_digits(symbology, number.as_bytes()).expect("a number");
            // every digit at every place, in every set it may be drawn in
            let drawn: Vec<Vec<bool>> = (0..20)
                .map(|n| {
                    let set = |sets: &[Set]| sets[n / 10 % sets.len()];
                    let digits: Vec<(Set, usize)> = layout
                        .places
                        .iter()
                        .map(|(_, sets)| (set(sets), n % 10))
                        .collect();
                    layout.drawn(&digits)
                })
                .collect();
            for k in 0..layout.modules {
                let same = drawn.iter().all(|modules| modules[k] == drawn[0][k]);
                assert_eq!(layout.same_for_all(k), same, "{symbology:?}, module {k}");
            }
        }
    }

    /// The light of two EAN-13 one over the other, as of two symbols printed on
    /// the same place, `share` of it from the second: neither explains it whole,
    /// and the stronger one a little more.
    fn mixed(numbers: [&str; 2], share: f64) -> Drawn {
        let [one, other] = numbers.map(|number| row(Symbology::Ean13, number, 0.0));
        let mixed = one.0.iter().zip(&other.0).map(|(a, b)| {
            let light = f64::from(*a) * (1.0 - share) + f64::from(*b) * share;
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "between two pixels"
            )]
            let light = light.round() as u8;
            light
        });
        (mixed.collect(), one.1, one.2)
    }

    #[test]
    fn a_little_better_is_asked_of_a_row_near_enough_and_far_enough_alone() {
        // more than three tenths left: no symbol lies there, and only a clearly
        // better number refuses the read
        let far = mixed(["9382789320878", "9628120689212"], 0.57);
        assert!(!refuses(Symbology::Ean13, "9382789320878", &far));
        // two digits apart, less than a twentieth left: the same
        let near = mixed(["6117560491460", "6711560491460"], 0.54);
        assert!(!refuses(Symbology::Ean13, "6117560491460", &near));
        // between the two, a little better is enough
        let between = mixed(["3982597919071", "3988597979077"], 0.55);
        assert!(refuses(Symbology::Ean13, "3982597919071", &between));
    }

    #[test]
    fn a_shaded_row_says_its_number_from_the_other_end() {
        // the other end of the row, the light falling by seven tenths along it
        let (mut pixels, start, end) = row(Symbology::Ean13, "2228083592009", 0.0);
        pixels.reverse();
        let length = u16::try_from(pixels.len()).expect("a few hundred pixels");
        for (at, pixel) in (0..length).zip(&mut pixels) {
            let light = f64::from(*pixel) * (1.0 - 0.7 * f64::from(at) / f64::from(length));
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "under the light of the pixel"
            )]
            let light = light.round() as u8;
            *pixel = light;
        }
        let shaded = (pixels, start, end);
        assert!(refuses(Symbology::Ean13, "3743401418841", &shaded));
    }

    #[test]
    fn a_row_no_number_explains_is_refused_by_a_clearly_better_one_alone() {
        let numbers = ["4006381333931", "9506002114949"];
        let refused = |share| refuses(Symbology::Ean13, numbers[0], &mixed(numbers, share));
        assert!(!refused(0.0));
        assert!(!refused(0.55), "a little more is not enough");
        assert!(refused(0.75), "three times less is left");
    }

    #[test]
    fn a_number_read_right_is_kept_whatever_its_other_end_says() {
        // bars printed thin or wide, whose light no number explains whole
        for (symbology, number) in [
            (Symbology::Ean13, "9506002114949"),
            (Symbology::UpcA, "036000291452"),
            (Symbology::Ean8, "96385074"),
            (Symbology::UpcE, "01234565"),
        ] {
            for grown in [-0.25, -0.1, 0.0, 0.1, 0.25] {
                let row = row(symbology, number, grown);
                assert!(!refuses(symbology, number, &row), "{number} {grown}");
            }
        }
    }

    #[test]
    fn a_row_with_no_short_symbol_says_so() {
        // eight digits with a right check digit claimed over the middle of
        // an EAN-13, and over their own bars
        let (longer, _, _) = row(Symbology::Ean13, "4006381333931", 0.0);
        for (symbology, number) in [
            (Symbology::Ean8, "96385074"),
            (Symbology::UpcE, "01234565"),
            (Symbology::UpcE, "11234562"),
        ] {
            assert!(refuses(symbology, number, &(longer.clone(), 60.0, 220.0)));
            assert!(!refuses(symbology, number, &row(symbology, number, 0.0)));
        }
    }

    #[test]
    fn a_row_says_nothing_of_what_it_cannot_measure() {
        let (pixels, start, end) = row(Symbology::Ean13, "4006381333931", 0.0);
        let flat = vec![128; pixels.len()];
        for (number, row) in [
            // no number of these symbologies
            ("400638133393", (vec![], start, end)),
            ("40063", (pixels.clone(), start, end)),
            ("400638133393X", (pixels.clone(), start, end)),
            // no length, or under half a pixel a module
            ("4006381333931", (pixels.clone(), end, start)),
            ("4006381333931", (pixels, 30.0, 70.0)),
            // one light all along
            ("4006381333931", (flat, start, end)),
        ] {
            assert!(!refuses(Symbology::Ean13, number, &row), "{number}");
        }
        // a first digit no UPC-E has
        let row = row(Symbology::UpcE, "01234565", 0.0);
        assert!(!refuses(Symbology::UpcE, "21234565", &row));
    }

    #[test]
    fn a_upce_says_its_first_digit_and_its_check_digit_by_its_sets() {
        for (number, right) in [
            // the check digit is the one of the UPC-A they stand for
            ("01234505", true),
            ("01234565", true),
            ("11234562", true),
            ("01234575", false),
            ("11234565", false),
        ] {
            let (_, digits) = drawn_digits(Symbology::UpcE, number.as_bytes()).expect("a number");
            assert_eq!(is_a_number(&digits), right, "{number}");
        }
    }
}
