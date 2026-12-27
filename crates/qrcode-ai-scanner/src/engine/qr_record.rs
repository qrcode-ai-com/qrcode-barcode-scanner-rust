//! What `rqrr` 0.11.0 answers for the grids our search finds, kept as text,
//! and the scanner's reader held to these answers. Tests only.
//!
//! The scanner read its grids with that library up to 0.15. These files were
//! written with it while it was still a dependency of the tests, by code that
//! stands in the history of this file (`write_the_record`), and a test held
//! every line to it. It is a dependency of nothing any more, so they are not
//! written again: [`the_record_is_the_one_written_with_rqrr`] pins their text.
//!
//! Two of them hold grids:
//!
//! - `drawn.txt`, the grids of the symbols drawn below, one or more for each
//!   class a reader must tell apart, with the bytes `rqrr` gives;
//! - `fixtures.txt`, the grids of the pictures of `fixtures/`, in every pass
//!   of an unbounded full scan without its score. A picture's text is not
//!   kept: the number of its bytes and their hash stand for it.
//!
//! A grid is a line of six fields, a tab between two of them: its name · its
//! modules a side and its four corners · its format and the hash of its
//! masked stream as sampled · the same transposed · the answer of
//! `decode_to`, an error or the version, the format and the bytes · its
//! modules, row after row, in hexadecimal. A `-` stands for a format that
//! does not read, and a line that starts with `#` is a note.
//!
//! Four hold an answer for what the tests draw again:
//!
//! - `formats.txt`, the format of each of the 32,768 words a format can
//!   hold, both copies alike, 64 words a line: a digit in base 32, eight for
//!   each level and its masks, L, M, Q and H, or a `.` where none reads;
//! - `streams.txt`, a symbol of each version at each level: the bits of its
//!   masked stream, its format and the hash of that stream both ways round,
//!   the number of its bytes and their hash;
//! - `bitmaps.txt`, the hash of what the threshold makes of each plane;
//! - `pages.txt`, for each page of codes turned and bent, the codes read in
//!   the grids `rqrr` finds: 1 for the first, 2 for the second and 4 for the
//!   third, added, 50 pages a line.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use qrcode::canvas::MaskPattern;
use qrcode::{Color, Version};

use super::MaskedStream;
use super::locate::{decode_format, format_words, masked_stream};
use super::qr_grid_engine::tests::{dual_symbol, grids_in};
use super::qr_grid_engine::{Decision, decide};
use super::qr_grids;
use super::qr_modules::{Modules, Orientation};
use crate::report::EcLevel;
use crate::rescue::{Acceptance, Rederived, rederive, test_symbols};

/// A level and a mask.
type Format = (EcLevel, u8);

/// Bytes as the record tells them: their number and their hash.
type Bytes = (usize, u64);

/// A grid of the record, and what `rqrr` made of it.
struct Recorded {
    modules: Modules,
    /// The format and the hash of the masked stream, as sampled, then
    /// transposed.
    raw: [Option<(Format, u64)>; 2],
    /// The version, the format and the bytes, or the name of the error.
    answer: Result<(u8, Format, Bytes), String>,
}

/// The levels in the order of `formats.txt`.
const LEVELS_RECORDED: [EcLevel; 4] = [EcLevel::L, EcLevel::M, EcLevel::Q, EcLevel::H];

/// A format as a line writes it: `M3` is the level M under the mask 3.
fn format_of(text: &str) -> Format {
    let (level, mask) = text.split_at(1);
    let level = "LMQH".find(level).unwrap();
    (LEVELS_RECORDED[level], mask.parse().unwrap())
}

/// The field of a line for one orientation.
fn raw_of(field: &str) -> Option<(Format, u64)> {
    let (format, stream) = field.split_once(' ')?;
    Some((format_of(format), u64::from_str_radix(stream, 16).unwrap()))
}

/// The field of a line for the answer of `decode_to`.
fn answer_of(field: &str) -> Result<(u8, Format, Bytes), String> {
    let words: Vec<&str> = field.split(' ').collect();
    let (version, format, bytes) = match words[..] {
        [error] => return Err(error.to_owned()),
        [version, format, text] => {
            let bytes = bytes_of(text);
            (version, format, (bytes.len(), hash(&bytes)))
        }
        [version, format, count, "bytes", hash] => {
            let hash = u64::from_str_radix(hash, 16).unwrap();
            (version, format, (count.parse().unwrap(), hash))
        }
        _ => panic!("an answer: {field}"),
    };
    Ok((version.parse().unwrap(), format_of(format), bytes))
}

/// Whether `theirs` are the bytes `ours` as `rqrr` writes them: it gives the
/// Kanji 9F FD to 9F FF the first byte DF.
fn rqrr_writes(ours: &[u8], theirs: Bytes) -> bool {
    let mut written = ours.to_vec();
    for (at, pair) in ours.windows(2).enumerate() {
        if matches!(pair, [0x9F, 0xFD..=0xFF]) {
            written[at] = 0xDF;
        }
    }
    [ours, &written]
        .iter()
        .any(|bytes| (bytes.len(), hash(bytes)) == theirs)
}

impl Recorded {
    /// The grid of a line of `drawn.txt` or of `fixtures.txt`.
    fn from_line(line: &str) -> Self {
        let fields: Vec<&str> = line.split('\t').collect();
        let [_, place, sampled, transposed, answer, modules] = fields[..] else {
            panic!("six fields: {line}");
        };
        let size: usize = place.split(' ').next().unwrap().parse().unwrap();
        let bits = bytes_of(modules);
        Self {
            modules: Modules::sampled(size, |row, column| {
                let at = row * size + column;
                bits[at / 8] & (0x80 >> (at % 8)) != 0
            }),
            raw: [raw_of(sampled), raw_of(transposed)],
            answer: answer_of(answer),
        }
    }

    /// Whether a module is dark, one way round.
    fn dark(&self, orientation: usize, row: usize, column: usize) -> bool {
        let (row, column) = [(row, column), (column, row)][orientation];
        self.modules.dark(row, column)
    }

    /// The masked stream of one orientation, as the scanner reads it.
    fn stream(&self, orientation: usize) -> MaskedStream {
        masked_stream(self.modules.size(), &|row, column| {
            self.dark(orientation, row, column)
        })
    }

    /// The scanner's own correction of one orientation, under the format
    /// `rqrr` reads there.
    fn rederived(&self, orientation: usize) -> Option<Rederived> {
        let ((ec, mask), _) = self.raw[orientation]?;
        let version = u8::try_from((self.modules.size() - 17) / 4).unwrap();
        let stream = self.stream(orientation);
        Some(rederive(&stream, version, ec, mask, Acceptance::Engine))
    }

    /// What the scanner makes of the grid beside the answer of `rqrr`: the
    /// class of the difference, `None` when they agree.
    fn difference(&self) -> Option<&'static str> {
        match (&self.answer, decide(&self.modules)) {
            (Ok((version, format, bytes)), Decision::Read { way, parsed, .. }) => {
                let read = way.reading;
                let same = read.version == *version
                    && (read.ec, read.mask) == *format
                    && rqrr_writes(&parsed.bytes, *bytes);
                (!same).then_some("read by both, not the same")
            }
            (Ok(_), Decision::Malformed(_)) => Some("read by rqrr, a stream not defined"),
            (Ok(_), Decision::Nothing(_)) => {
                // the ways round `rqrr` reads that verify
                let mut verified = (0..2).filter(|&orientation| {
                    self.rederived(orientation)
                        .is_some_and(|derived| derived != Rederived::Unverified)
                });
                Some(match verified.clone().count() {
                    0 => "read by rqrr, no orientation verifies",
                    _ if verified.any(|orientation| self.format_is_guessed(orientation)) => {
                        "read by rqrr, its format a guess"
                    }
                    _ => "read by rqrr, two orientations verify",
                })
            }
            (Err(_), Decision::Read { .. }) => Some("read by the scanner alone"),
            (Err(_), Decision::Malformed(_)) => Some("refused, a stream not defined"),
            (Err(_), Decision::Nothing(_)) => None,
        }
    }

    /// The two words of the format, unmasked, of one orientation.
    fn words(&self, orientation: usize) -> [u16; 2] {
        format_words(self.modules.size(), &|row, column| {
            self.dark(orientation, row, column)
        })
    }

    /// Whether `rqrr` reads the format of one orientation from a word more
    /// than three bits away from any the standard defines.
    fn format_is_guessed(&self, orientation: usize) -> bool {
        self.words(orientation)
            .into_iter()
            .find(|&word| rqrr_format(word).is_some())
            .is_some_and(|word| decode_format(word).is_none())
    }

    /// The mode of the first segment, in a symbol of one block whose first
    /// codeword is whole.
    fn first_mode(&self) -> Option<u8> {
        let ((_, mask), _) = self.raw[0]?;
        let stream = self.stream(0);
        let version = (self.modules.size() - 17) / 4;
        let words = crate::matrix::zigzag::unmask_to_codewords(
            &stream.bits,
            stream.bit_len,
            version,
            mask,
        )?;
        Some(words[0] >> 4)
    }
}

/// The two fields of a line that say where a grid is and what it holds.
fn place_and_modules(grid: &qr_grids::Grid) -> [String; 2] {
    let size = grid.modules.size();
    let mut place = size.to_string();
    for at in grid.bounds {
        write!(place, " {},{}", at.x, at.y).unwrap();
    }
    let mut packed = vec![0; (size * size).div_ceil(8)];
    for at in 0..size * size {
        if grid.modules.dark(at / size, at % size) {
            packed[at / 8] |= 0x80 >> (at % 8);
        }
    }
    [place, text_of(&packed)]
}

/// The hexadecimal digits of `bytes`.
fn text_of(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut text, byte| {
        write!(text, "{byte:02x}").unwrap();
        text
    })
}

/// The bytes [`text_of`] wrote.
fn bytes_of(text: &str) -> Vec<u8> {
    (0..text.len() / 2)
        .map(|at| u8::from_str_radix(&text[2 * at..2 * at + 2], 16).unwrap())
        .collect()
}

/// FNV-1a, 64 bits: enough to tell two texts apart, and nothing to depend on.
pub(crate) fn hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The formats of `formats.txt`, one for each word.
static FORMATS: LazyLock<Vec<Option<Format>>> = LazyLock::new(|| {
    let digits = lines_in("formats.txt").concat();
    digits
        .chars()
        .map(|digit| {
            (digit != '.').then(|| {
                let format = digit.to_digit(32).unwrap();
                let level = usize::try_from(format / 8).unwrap();
                (LEVELS_RECORDED[level], u8::try_from(format % 8).unwrap())
            })
        })
        .collect()
});

/// The format `rqrr` reads from a word, unmasked, that both copies hold.
fn rqrr_format(word: u16) -> Option<Format> {
    FORMATS[usize::from(word)]
}

/// Puts two words, unmasked, in the two copies of the format of a symbol.
fn write_format(colors: &mut [Color], width: usize, words: [u16; 2]) {
    let places = |copy: usize, bit: usize| match (copy, bit) {
        (0, 0..=5) => (bit, 8),
        (0, 6) => (7, 8),
        (0, 7) => (8, 8),
        (0, 8) => (8, 7),
        (0, _) => (8, 14 - bit),
        (_, 0..=7) => (8, width - 1 - bit),
        (_, _) => (width - 15 + bit, 8),
    };
    for (copy, word) in words.into_iter().enumerate() {
        let masked = word ^ 0x5412;
        for bit in 0..15 {
            let (row, column) = places(copy, bit);
            colors[row * width + column] = if masked >> bit & 1 == 1 {
                Color::Dark
            } else {
                Color::Light
            };
        }
    }
}

/// A symbol drawn for the record: its name, its modules and its side.
type Drawn = (String, Vec<Color>, usize);

const LEVELS: [qrcode::EcLevel; 4] = [
    qrcode::EcLevel::L,
    qrcode::EcLevel::M,
    qrcode::EcLevel::Q,
    qrcode::EcLevel::H,
];

const MASKS: [MaskPattern; 8] = [
    MaskPattern::Checkerboard,
    MaskPattern::HorizontalLines,
    MaskPattern::VerticalLines,
    MaskPattern::DiagonalLines,
    MaskPattern::LargeCheckerboard,
    MaskPattern::Fields,
    MaskPattern::Diamonds,
    MaskPattern::Meadow,
];

/// The versions drawn mirrored too: the smallest, those around the first
/// alignment patterns and the first version words, one of each width of a
/// count, and the largest.
const MIRRORED: [i16; 8] = [1, 2, 6, 7, 10, 14, 27, 40];

/// The modes `rqrr` refuses: structured append, the two FNC1 positions,
/// Hanzi, and those the standard leaves free.
const REFUSED: [u8; 10] = [3, 5, 6, 9, 10, 11, 12, 13, 14, 15];

/// The data codewords of the damaged symbols, a version 1-L.
const WHOLE: &[u8] = &[0x40, 0x67, 0x26, 0x56, 0x36, 0xF7, 0x26, 0x40];

/// A version `version` whose bytes fill it, so that every codeword counts.
fn full(version: i16, level: usize, mask: usize) -> (Vec<Color>, usize) {
    let (drawn, ec) = (Version::Normal(version), LEVELS[level]);
    let bits = qrcode::bits::Bits::new(drawn).max_len(ec).unwrap();
    let count = if version < 10 { 8 } else { 16 };
    let bytes: Vec<u8> = (0..(bits - 4 - count) / 8)
        .map(|at| u8::try_from(32 + (at * 7 + mask) % 95).unwrap())
        .collect();
    test_symbols::masked_colors(drawn, ec, MASKS[mask], |bits| bits.push_byte_data(&bytes))
}

/// Every version, and with them every level under every mask.
fn versions() -> Vec<Drawn> {
    let mut all = Vec::new();
    for version in 1..=40_i16 {
        let pair = usize::from(version.unsigned_abs()) - 1;
        let (level, mask) = (pair % 4, pair / 4 % 8);
        let (colors, width) = full(version, level, mask);
        if MIRRORED.contains(&version) {
            let mirrored = test_symbols::mirror(&colors, width);
            all.push((format!("version {version} mirrored"), mirrored, width));
        }
        all.push((format!("version {version}"), colors, width));
    }
    all
}

/// Every kind of segment, alone in a version 3-M, then all of them where a
/// count takes each of its three widths.
fn segments() -> Vec<Drawn> {
    type Push = fn(&mut qrcode::bits::Bits) -> qrcode::types::QrResult<()>;
    // the last two pairs are the values 5949 and 5951
    const KANJI: &[u8] = &[0x93, 0x5F, 0xE4, 0xAA, 0x9F, 0xFD, 0x9F, 0xFF];
    let all: Push = |bits| {
        bits.push_numeric_data(b"0123456789")?;
        bits.push_alphanumeric_data(b"QR-CODE 7")?;
        bits.push_eci_designator(26)?;
        bits.push_byte_data("é ß 7".as_bytes())?;
        bits.push_kanji_data(KANJI)
    };
    let alone: [(&str, i16, Push); 14] = [
        ("empty", 3, |_| Ok(())),
        ("numeric of 6", 3, |bits| bits.push_numeric_data(b"012345")),
        ("numeric of 7", 3, |bits| bits.push_numeric_data(b"0123456")),
        ("numeric of 8", 3, |bits| {
            bits.push_numeric_data(b"01234567")
        }),
        ("alphanumeric of 9", 3, |bits| {
            bits.push_alphanumeric_data(b"AB $%*+-.")
        }),
        ("alphanumeric of 10", 3, |bits| {
            bits.push_alphanumeric_data(b"AB $%*+-./")
        }),
        ("byte", 3, |bits| {
            bits.push_byte_data(&[0x00, 0x7F, 0x80, 0xFF])
        }),
        ("kanji", 3, |bits| bits.push_kanji_data(KANJI)),
        ("eci of 1 byte", 3, |bits| {
            bits.push_eci_designator(4)?;
            bits.push_byte_data(&[0xA1])
        }),
        ("eci of 2 bytes", 3, |bits| {
            bits.push_eci_designator(899)?;
            bits.push_byte_data(&[0xA1])
        }),
        ("eci of 3 bytes", 3, |bits| {
            bits.push_eci_designator(20_000)?;
            bits.push_byte_data(&[0xA1])
        }),
        ("all in version 9", 9, all),
        ("all in version 26", 26, all),
        ("all in version 27", 27, all),
    ];
    let mut drawn: Vec<Drawn> = alone
        .into_iter()
        .map(|(name, version, push)| {
            let level = qrcode::EcLevel::M;
            let (colors, width) =
                test_symbols::masked_colors(Version::Normal(version), level, MASKS[0], push);
            (format!("segments {name}"), colors, width)
        })
        .collect();
    let codewords = |name: String, data: &[u8]| {
        let (version, level) = (Version::Normal(3), qrcode::EcLevel::M);
        let (colors, width) = test_symbols::codeword_colors(version, level, data, &[]);
        (name, colors, width)
    };
    for mode in REFUSED {
        // the mode, a count or a parameter, a byte segment behind it
        let data = [mode << 4 | 1, 0x14, 0x01, 0x41, 0x00];
        drawn.push(codewords(format!("refused mode {mode:x}"), &data));
    }
    // two streams the standard does not define: `rqrr` reads the first
    drawn.push(codewords(
        "designator 111".to_owned(),
        &[0x7E, 0x04, 0x01, 0x41, 0x00],
    ));
    drawn.push(codewords("count past the end".to_owned(), &[0x4F, 0xF4]));
    drawn
}

/// A version 1-L corrects three wrong codewords.
fn damages() -> Vec<Drawn> {
    let damaged = |name: &str, corrupt: &[usize]| {
        let (version, level) = (Version::Normal(1), qrcode::EcLevel::L);
        let (colors, width) = test_symbols::codeword_colors(version, level, WHOLE, corrupt);
        (name.to_owned(), colors, width)
    };
    let mut drawn = vec![
        damaged("three wrong codewords", &[0, 9, 25]),
        damaged("four wrong codewords", &[0, 9, 17, 25]),
        damaged("four wrong codewords rqrr reads", &ONE_MORE_AND_READ),
    ];
    let both = dual_symbol([
        "0111 11100000 0100 00000001 01000001 0000",
        "0100 00000000 0000",
    ]);
    drawn.push(("two orientations".to_owned(), both, 25));
    drawn
}

/// Four of the codewords of [`WHOLE`] which, turned over, `rqrr` reads: one
/// more than the code promises to correct, where a bounded decoder stops.
const ONE_MORE_AND_READ: [usize; 4] = [0, 1, 4, 14];

/// The words of a format, unmasked, that `rqrr` reads and that are more than
/// three bits away from any the standard defines.
fn guessed_words() -> Vec<(u16, Format)> {
    (0..1 << 15)
        .filter(|&word| decode_format(word).is_none())
        .filter_map(|word| rqrr_format(word).map(|format| (word, format)))
        .collect()
}

/// A version 1 of a format whose two copies hold `words`.
fn worded((ec, mask): Format, words: [u16; 2]) -> (Vec<Color>, usize) {
    let level = LEVELS_RECORDED.iter().position(|&level| level == ec);
    let (mut colors, width) = full(1, level.unwrap(), usize::from(mask));
    write_format(&mut colors, width, words);
    (colors, width)
}

/// Every word of a format `rqrr` guesses, in a symbol of the format guessed;
/// then what each of the two copies gives beside another.
fn formats() -> Vec<Drawn> {
    let guessed = guessed_words();
    let named = |name: String, (colors, width): (Vec<Color>, usize)| (name, colors, width);
    let mut drawn: Vec<Drawn> = guessed
        .iter()
        .map(|&(word, format)| named(format!("format {word:04x}"), worded(format, [word; 2])))
        .collect();
    let (guess, format) = guessed[0];
    let whole = (0..1 << 15)
        .find(|&word| decode_format(word) == Some(format))
        .unwrap();
    let none = (0..1 << 15)
        .find(|&word| rqrr_format(word).is_none())
        .unwrap();
    for (name, words) in [
        ("format guessed then whole", [guess, whole]),
        ("format none then guessed", [none, guess]),
        ("format none then whole", [none, whole]),
        ("format none", [none, none]),
    ] {
        drawn.push(named(name.to_owned(), worded(format, words)));
    }
    drawn
}

/// A file of the record.
fn file(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/qr-grid")
        .join(name)
}

/// The lines of a file of the record, its notes aside.
fn lines_in(name: &str) -> Vec<String> {
    std::fs::read_to_string(file(name))
        .unwrap_or_else(|error| panic!("{name}: {error}"))
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(str::to_owned)
        .collect()
}

/// The grids of a file of the record, each with its name.
fn record(name: &str) -> Vec<(String, Recorded)> {
    lines_in(name)
        .iter()
        .map(|line| {
            let name = line.split('\t').next().unwrap();
            (name.to_owned(), Recorded::from_line(line))
        })
        .collect()
}

/// What `rqrr` reads in the grids of a picture of `fixtures/`.
pub(crate) fn rqrr_reads_in(picture: &str) -> BTreeSet<Bytes> {
    record("fixtures.txt")
        .into_iter()
        .filter(|(name, _)| name == picture)
        .filter_map(|(_, grid)| grid.answer.ok())
        .map(|(_, _, bytes)| bytes)
        .collect()
}

/// The planes of `bitmaps.txt`, each with the hash of its bitmap.
pub(super) fn bitmaps() -> Vec<(String, u64)> {
    let read = |line: &String| {
        let (name, hash) = line.split_once('\t').unwrap();
        (name.to_owned(), u64::from_str_radix(hash, 16).unwrap())
    };
    lines_in("bitmaps.txt").iter().map(read).collect()
}

/// The digits of `pages.txt`.
pub(super) fn reads_on_the_pages() -> Vec<u32> {
    let digits = lines_in("pages.txt").concat();
    digits
        .chars()
        .map(|digit| digit.to_digit(8).unwrap())
        .collect()
}

/// The answers are those of `rqrr`, not ours: a file that changes here is no
/// longer what the reader was measured against.
#[test]
fn the_record_is_the_one_written_with_rqrr() {
    let files = [
        "drawn.txt",
        "fixtures.txt",
        "formats.txt",
        "streams.txt",
        "bitmaps.txt",
        "pages.txt",
    ];
    let texts = files.map(|name| {
        let lines = lines_in(name);
        (name, lines.len(), hash(lines.join("\n").as_bytes()))
    });
    assert_eq!(
        texts,
        [
            ("drawn.txt", 658, 0xbac7_ef90_aa1c_0dea),
            ("fixtures.txt", 71, 0x627e_aa62_f395_bf71),
            ("formats.txt", 512, 0x900e_29ce_213d_2589),
            ("streams.txt", 160, 0xb6ae_adba_af51_ce57),
            ("bitmaps.txt", 69, 0xc047_3b15_e53d_f1d6),
            ("pages.txt", 8, 0x8d25_8d4e_19bf_0275),
        ]
    );
    let folder = std::fs::read_dir(file("")).unwrap();
    assert_eq!(folder.count(), files.len());
}

/// The search still finds each symbol drawn where it was recorded, and
/// samples the same modules there.
#[test]
fn the_drawn_symbols_give_their_record() {
    let lines = lines_in("drawn.txt");
    let drawn = [versions(), segments(), damages(), formats()].concat();
    assert_eq!(lines.len(), drawn.len());
    for (line, (name, colors, width)) in lines.iter().zip(&drawn) {
        let grids = grids_in(&test_symbols::render(colors, *width));
        assert_eq!(grids.len(), 1, "{name}");
        let [place, modules] = place_and_modules(&grids[0]);
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!([fields[0], fields[1], fields[5]], [name, &place, &modules]);
    }
}

#[test]
fn the_pictures_of_the_record_are_those_of_the_repository() {
    let fixtures = record("fixtures.txt");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for (name, _) in &fixtures {
        assert!(name.starts_with("fixtures/"), "{name}");
        assert!(root.join(name).is_file(), "{name}");
    }
    let read = fixtures.iter().filter(|(_, grid)| grid.answer.is_ok());
    assert_eq!((fixtures.len(), read.count()), (71, 49));
}

#[test]
fn the_record_holds_every_class() {
    let drawn = record("drawn.txt");
    let parses = |seen: &Recorded, orientation: usize| {
        matches!(seen.rederived(orientation), Some(Rederived::Parsed { .. }))
    };
    // the grids read as sampled, then those read by their transpose alone
    let (whole, mirrored): (Vec<&Recorded>, Vec<&Recorded>) = drawn
        .iter()
        .map(|(_, seen)| seen)
        .filter(|seen| seen.answer.is_ok() && (parses(seen, 0) || parses(seen, 1)))
        .partition(|seen| parses(seen, 0));
    let side = |version: usize| 17 + 4 * version;
    let sizes: BTreeSet<usize> = whole.iter().map(|seen| seen.modules.size()).collect();
    assert_eq!(sizes, (1..=40).map(side).collect());
    let sizes: BTreeSet<usize> = mirrored.iter().map(|seen| seen.modules.size()).collect();
    let of = MIRRORED.map(|version| side(usize::from(version.unsigned_abs())));
    assert_eq!(sizes, BTreeSet::from(of));
    let formats: BTreeSet<Format> = whole
        .iter()
        .filter_map(|seen| seen.answer.as_ref().ok())
        .map(|&(_, format, _)| format)
        .collect();
    assert_eq!(formats.len(), 4 * 8);

    // each kind of segment first, in a version 3; each mode `rqrr` refuses
    let modes: BTreeSet<u8> = whole
        .iter()
        .filter(|seen| seen.modules.size() == side(3))
        .filter_map(|seen| seen.first_mode())
        .collect();
    assert_eq!(modes, BTreeSet::from([0, 1, 2, 4, 7, 8]));
    let failed = |of: &str| -> Vec<&Recorded> {
        drawn
            .iter()
            .map(|(_, seen)| seen)
            .filter(|seen| seen.answer.as_ref().is_err_and(|error| error == of))
            .collect()
    };
    let refused: BTreeSet<u8> = failed("UnknownDataType")
        .iter()
        .filter_map(|seen| seen.first_mode())
        .collect();
    assert_eq!(refused, BTreeSet::from(REFUSED));
    for error in ["DataUnderflow", "DataEcc", "FormatEcc"] {
        assert_eq!(failed(error).len(), 1, "{error}");
    }

    // every word of a format that is a guess
    let guessed: Vec<u16> = guessed_words().iter().map(|&(word, _)| word).collect();
    assert_eq!(guessed.len(), 576);
    let recorded: BTreeSet<u16> = drawn
        .iter()
        .filter(|(_, seen)| seen.answer.is_ok() && seen.format_is_guessed(0))
        .map(|(_, seen)| seen.words(0))
        .filter(|[first, second]| first == second)
        .map(|[word, _]| word)
        .collect();
    assert_eq!(Vec::from_iter(recorded), guessed);
}

/// The scanner's reader on every recorded grid: the bytes and the format of
/// `rqrr`, but for the grids named here.
#[test]
fn our_reader_answers_as_rqrr_but_for_the_classes_named() {
    let of = |file: &str| {
        let mut differ = std::collections::BTreeMap::<&str, Vec<String>>::new();
        for (name, seen) in record(file) {
            if let Some(class) = seen.difference() {
                differ.entry(class).or_default().push(name);
            }
        }
        differ
    };
    let mut drawn = of("drawn.txt");
    // a format taken from a guess, where neither copy of it is whole
    let mut unread = drawn.remove("read by rqrr, its format a guess").unwrap();
    let guessed: BTreeSet<String> = guessed_words()
        .iter()
        .map(|(word, _)| format!("format {word:04x}"))
        .collect();
    let recorded = unread.len();
    unread.retain(|name| !guessed.contains(name));
    assert_eq!(recorded - unread.len(), 576);
    assert_eq!(unread, ["format none then guessed"]);
    let named = |names: &[&str]| -> Vec<String> { names.iter().map(ToString::to_string).collect() };
    assert_eq!(
        drawn.into_iter().collect::<Vec<_>>(),
        [
            // a word taken past what the code corrects
            (
                "read by rqrr, no orientation verifies",
                named(&["four wrong codewords rqrr reads"])
            ),
            // two streams of one grid: nothing decides between them
            (
                "read by rqrr, two orientations verify",
                named(&["two orientations"])
            ),
            // streams ISO/IEC 18004 does not define
            (
                "read by rqrr, a stream not defined",
                named(&["designator 111"])
            ),
            // FNC1 in second position, then a whole segment
            ("read by the scanner alone", named(&["refused mode 9"])),
            // modes that are not defined, and segments whose count runs past
            // the data: what follows modes 3 and 5 here is one of those
            (
                "refused, a stream not defined",
                named(&[
                    "refused mode 3",
                    "refused mode 5",
                    "refused mode 6",
                    "refused mode a",
                    "refused mode b",
                    "refused mode c",
                    "refused mode d",
                    "refused mode e",
                    "refused mode f",
                    "count past the end",
                ])
            ),
        ]
        .into_iter()
        .collect::<std::collections::BTreeMap<_, _>>()
        .into_iter()
        .collect::<Vec<_>>()
    );
    // the pictures of the repository: the codes with FNC1 and with Hanzi
    assert_eq!(
        of("fixtures.txt"),
        std::collections::BTreeMap::from([(
            "read by the scanner alone",
            named(&[
                "fixtures/clean/gs1-fnc1.png",
                "fixtures/eci/hanzi-zhongwen.png",
                "fixtures/symbology/d5-ai-3170.png",
                "fixtures/symbology/d5-ai-418.png",
                "fixtures/symbology/d6-date-day-00.png",
                "fixtures/symbology/d6-date-feb-31.png",
                "fixtures/symbology/d6-date-month-13.png",
                "fixtures/symbology/qr-red-half-chroma.jpg",
            ])
        )])
    );
}

/// Every word a format can hold, 15 bits: the scanner reads one within three
/// bits of a format, as `rqrr` does, and refuses the 576 others `rqrr` takes.
#[test]
fn our_reader_takes_the_formats_of_rqrr_but_for_its_guesses() {
    let mut refused = 0;
    for word in 0..1 << 15 {
        match (decode_format(word), rqrr_format(word)) {
            (Some(ours), theirs) => assert_eq!(theirs, Some(ours), "{word:04x}"),
            (None, Some(_)) => refused += 1,
            (None, None) => {}
        }
    }
    assert_eq!(refused, 576);
}

/// Both ways round, in the order of [`Recorded::raw`].
const ORIENTATIONS: [Orientation; 2] = [Orientation::Sampled, Orientation::Transposed];

/// Whether the scanner reads the format and the stream of a grid as `rqrr`
/// does, one way round.
fn same(seen: &Recorded, orientation: usize) -> bool {
    let ours = seen.modules.read(ORIENTATIONS[orientation]);
    match (&ours, &seen.raw[orientation]) {
        (Some(ours), Some((format, stream))) => {
            usize::from(ours.version) == (seen.modules.size() - 17) / 4
                && (ours.ec, ours.mask) == *format
                && hash(&ours.stream.bits) == *stream
        }
        (None, None) => true,
        _ => false,
    }
}

/// `rqrr` takes 576 words for a format that are more than three bits away
/// from any; the scanner does not. In a version 21, `rqrr` puts the last
/// alignment patterns two modules off and reads some codewords beside their
/// place; the scanner does not. Everything else is the same.
#[test]
fn our_stream_is_that_of_rqrr() {
    let mut lines = lines_in("streams.txt").into_iter();
    for version in 1..=40_i16 {
        for level in 0..4 {
            let mask = (usize::from(version.unsigned_abs()) + level) % 8;
            let line = lines.next().unwrap();
            let fields: Vec<&str> = line.split('\t').collect();
            let [name, bits, sampled, transposed, answer] = fields[..] else {
                panic!("five fields: {line}");
            };
            assert_eq!(name, format!("version {version} level {level} mask {mask}"));
            let (colors, width) = full(version, level, mask);
            let seen = Recorded {
                modules: Modules::sampled(width, |row, column| {
                    colors[row * width + column] == Color::Dark
                }),
                raw: [raw_of(sampled), raw_of(transposed)],
                answer: answer_of(answer),
            };
            assert!(seen.answer.is_ok(), "version {version} level {level}");
            assert_eq!(bits, format!("{} bits", seen.stream(0).bit_len));
            if version == 21 {
                // two streams, and the same text once `rqrr` corrects its own
                assert!(!same(&seen, 0) && !same(&seen, 1), "level {level}");
                assert_eq!(seen.difference(), None, "level {level}");
                continue;
            }
            for orientation in 0..2 {
                assert!(
                    same(&seen, orientation) || seen.format_is_guessed(orientation),
                    "version {version} level {level} orientation {orientation}"
                );
            }
            assert!(same(&seen, 0), "version {version} level {level}");
        }
    }
    assert_eq!(lines.next(), None);

    // the recorded grids that differ: how many of those drawn for one word
    // of a format, and the names of the others
    let others = |of: &str, orientation: usize| -> (usize, Vec<String>) {
        let mut names = Vec::new();
        for (name, seen) in record(of) {
            if !same(&seen, orientation) {
                if name == "version 21" {
                    continue; // two modules off, as above
                }
                assert!(seen.format_is_guessed(orientation), "{name}");
                names.push(name);
            }
        }
        let words: BTreeSet<String> = guessed_words()
            .iter()
            .map(|(word, _)| format!("format {word:04x}"))
            .collect();
        let recorded = names.len();
        names.retain(|name| !words.contains(name));
        (recorded - names.len(), names)
    };
    let of = |names: &[&str]| -> Vec<String> { names.iter().map(ToString::to_string).collect() };
    // a mirrored symbol is sampled the wrong way round. The second copy of
    // the last is a guess too; that of "format guessed then whole" is whole
    // and gives the format rqrr guesses
    let sampled = [
        "version 1 mirrored",
        "version 40 mirrored",
        "format none then guessed",
    ];
    assert_eq!(others("drawn.txt", 0), (576, of(&sampled)));
    assert_eq!(others("fixtures.txt", 0), (0, of(&[])));
    // the wrong way round of a symbol that is not mirrored
    let transposed = [1, 8, 13, 20, 25, 32, 33, 40].map(|version| format!("version {version}"));
    assert_eq!(others("drawn.txt", 1), (2, transposed.to_vec()));
    let transposed = [
        "fixtures/clean/gen_v10_h.png",
        "fixtures/clean/gen_v2_h.png",
        "fixtures/clean/gen_v5_h.png",
        "fixtures/symbology/d5-ai-418.png",
    ];
    assert_eq!(others("fixtures.txt", 1), (0, of(&transposed)));
}
