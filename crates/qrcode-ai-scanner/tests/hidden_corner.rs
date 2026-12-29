//! A QR Code with one of its three corner patterns out of sight, under a
//! sticker, torn off or past the edge of the picture (spec/07 property 10):
//! it reads from the two others, and nothing that is no such code does.

#![cfg(feature = "engine-qr-grid")]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::many_single_char_names
)]

use image::{Rgba, RgbaImage};
use qrcode::{Color, EcLevel, QrCode, Version};
use qrcode_barcode_scanner::{
    EngineKind, ImageInput, ScanConfig, ScanProfile, ScanReport, Scanner, ScoreDepth, Symbology,
};

const TEXT: &str = "https://qrcode-ai.com/hidden-corner";

const LABEL: Rgba<u8> = Rgba([252, 211, 92, 255]);
const INK: Rgba<u8> = Rgba([28, 44, 122, 255]);
const CORAL: Rgba<u8> = Rgba([238, 84, 66, 255]);
const MINT: Rgba<u8> = Rgba([150, 226, 190, 255]);

/// The corner of a code whose pattern a sticker hides, in the code's own rows
/// and columns.
#[derive(Clone, Copy, Debug)]
enum Corner {
    First,
    Beside,
    Below,
}

const CORNERS: [Corner; 3] = [Corner::First, Corner::Beside, Corner::Below];

/// A code printed on a label, turned and leaning, with a round sticker over
/// one corner.
#[derive(Clone)]
struct Label {
    /// Rows of modules, `true` for the ink.
    ink: Vec<Vec<bool>>,
    /// Pixels a module.
    module: f64,
    /// Degrees it is turned by.
    turned: f64,
    /// How much farther its right side is than its left one, in shares of the
    /// distance of its middle.
    leaning: f64,
    /// The corner under the sticker, and its color.
    sticker: Option<(Corner, Rgba<u8>)>,
}

impl Label {
    fn of(version: i16, level: EcLevel) -> Self {
        let code = QrCode::with_version(TEXT, Version::Normal(version), level).unwrap();
        let dark = |color: &Color| *color == Color::Dark;
        let rows = code.to_colors();
        Self {
            ink: rows
                .chunks(code.width())
                .map(|row| row.iter().map(dark).collect())
                .collect(),
            module: 9.0,
            turned: 0.0,
            leaning: 0.0,
            sticker: None,
        }
    }

    fn under(mut self, corner: Corner) -> Self {
        self.sticker = Some((corner, CORAL));
        self
    }

    fn size(&self) -> usize {
        self.ink.len()
    }

    /// Turns to the other color the modules that `which` says.
    fn with_wrong(mut self, which: impl Fn(usize, usize) -> bool) -> Self {
        for (row, modules) in self.ink.iter_mut().enumerate() {
            for (column, module) in modules.iter_mut().enumerate() {
                *module ^= which(row, column);
            }
        }
        self
    }

    fn drawn(&self) -> RgbaImage {
        let size = self.size() as f64;
        let wide = ((size + 8.0) * self.module * 1.42) as u32;
        let (sin, cos) = self.turned.to_radians().sin_cos();
        let middle = f64::from(wide) / 2.0;
        // over the middle of the pattern, and past its light border
        let radius = 5.1;
        RgbaImage::from_fn(wide, wide, |x, y| {
            let (x, y) = (f64::from(x) + 0.5 - middle, f64::from(y) + 0.5 - middle);
            // farther to the right, and smaller there
            let far = 1.0 / (1.0 - self.leaning * x / middle);
            let (x, y) = (x * far, y * far);
            let column = (x * cos + y * sin) / self.module + size / 2.0;
            let row = (y * cos - x * sin) / self.module + size / 2.0;
            if let Some((corner, color)) = self.sticker {
                let (across, down) = match corner {
                    Corner::First => (3.5, 3.5),
                    Corner::Beside => (size - 3.5, 3.5),
                    Corner::Below => (3.5, size - 3.5),
                };
                if (column - across).hypot(row - down) < radius {
                    return color;
                }
            }
            let inside = |v: f64| (0.0..size).contains(&v);
            if inside(row) && inside(column) && self.ink[row as usize][column as usize] {
                INK
            } else {
                LABEL
            }
        })
    }
}

/// `profile` to the end of its walk, for its reads alone.
fn unbounded(profile: ScanProfile) -> ScanConfig {
    let mut config = profile.config();
    config.budget_ms = None;
    config.score_depth = ScoreDepth::Off;
    config
}

fn scan(picture: &RgbaImage, profile: ScanProfile) -> ScanReport {
    let input = ImageInput::rgba8(picture.as_raw(), picture.width(), picture.height());
    Scanner::builder()
        .profile(ScanProfile::Custom(unbounded(profile)))
        .build()
        .scan(input)
        .unwrap()
}

fn reads(report: &ScanReport) -> Vec<(Symbology, &str)> {
    let found = report.detections.iter();
    found
        .map(|d| (d.symbology, d.content.text.as_str()))
        .collect()
}

#[test]
fn a_code_reads_with_any_one_of_its_corner_patterns_under_a_sticker() {
    for (version, level) in [(3, EcLevel::M), (5, EcLevel::Q), (8, EcLevel::H)] {
        for corner in CORNERS {
            for (color, turned) in [(CORAL, 0.0), (MINT, 0.0), (CORAL, 24.0), (MINT, 131.0)] {
                let mut label = Label::of(version, level).under(corner);
                label.turned = turned;
                label.sticker = Some((corner, color));
                let report = scan(&label.drawn(), ScanProfile::Full);
                assert_eq!(
                    reads(&report),
                    [(Symbology::QrCode, TEXT)],
                    "version {version}, {corner:?}, turned by {turned}"
                );
                assert_eq!(report.detections[0].engines, [EngineKind::QrGrid]);
            }
        }
    }
}

/// Only the `full` profile looks for them: `fast` and `frame` spend no time on
/// a code that needs its three patterns, and leave it as they always did.
#[test]
fn fast_and_frame_leave_a_code_with_a_hidden_corner() {
    for (version, level) in [(3, EcLevel::M), (5, EcLevel::Q), (8, EcLevel::H)] {
        for corner in CORNERS {
            let picture = Label::of(version, level).under(corner).drawn();
            for profile in [ScanProfile::Fast, ScanProfile::Frame] {
                let found = scan(&picture, profile.clone());
                assert_eq!(
                    reads(&found),
                    [],
                    "version {version}, {corner:?}, {profile:?}"
                );
            }
        }
    }
}

#[test]
fn a_leaning_code_reads_with_a_corner_pattern_under_a_sticker() {
    for (version, level) in [(3, EcLevel::M), (5, EcLevel::Q), (8, EcLevel::H)] {
        for corner in CORNERS {
            for (leaning, turned) in [(0.12, 0.0), (-0.12, 30.0)] {
                let mut label = Label::of(version, level).under(corner);
                (label.leaning, label.turned) = (leaning, turned);
                assert_eq!(
                    reads(&scan(&label.drawn(), ScanProfile::Full)),
                    [(Symbology::QrCode, TEXT)],
                    "version {version}, {corner:?}, leaning by {leaning}"
                );
            }
        }
    }
}

#[test]
fn a_code_reads_with_a_corner_pattern_past_the_edge_of_the_picture() {
    // the pattern below hangs out of the picture, by the first of its rows on
    let label = Label::of(5, EcLevel::Q);
    let whole = label.drawn();
    let (width, height) = whole.dimensions();
    let below = f64::from(height) / 2.0 + (label.size() as f64 / 2.0 - 6.0) * label.module;
    let cut = image::imageops::crop_imm(&whole, 0, 0, width, below as u32).to_image();
    assert_eq!(
        reads(&scan(&cut, ScanProfile::Full)),
        [(Symbology::QrCode, TEXT)]
    );
}

/// The modules of a code that hold neither a pattern, nor its format, nor its
/// version.
fn holds_data(size: usize, row: usize, column: usize) -> bool {
    let version = (size - 17) / 4;
    let corner = |row: usize, column: usize| {
        row < 9 && (column < 9 || column >= size - 8) || row >= size - 8 && column < 9
    };
    let states = |row: usize, column: usize| {
        version >= 7 && row < 6 && (size - 11..size - 8).contains(&column)
    };
    // version 2 to 6: one alignment pattern
    let aligned = (2..7).contains(&version)
        && (size - 9..size - 4).contains(&row)
        && (size - 9..size - 4).contains(&column);
    !(corner(row, column)
        || row == 6
        || column == 6
        || states(row, column)
        || states(column, row)
        || aligned)
}

/// What each mask turns over (ISO/IEC 18004 § 7.8.2).
fn is_masked(mask: u8, row: usize, column: usize) -> bool {
    let (i, j) = (row, column);
    match mask {
        0 => (i + j) % 2 == 0,
        1 => i % 2 == 0,
        2 => j % 3 == 0,
        3 => (i + j) % 3 == 0,
        4 => (i / 2 + j / 3) % 2 == 0,
        5 => i * j % 2 + i * j % 3 == 0,
        6 => (i * j % 2 + i * j % 3) % 2 == 0,
        _ => ((i + j) % 2 + i * j % 3) % 2 == 0,
    }
}

/// A drawing with every pattern of a code and a regular one where its data
/// would be, the very one its mask adds: it holds nothing, and its error
/// correction finds nothing wrong with it.
#[test]
fn a_regular_drawing_between_two_corner_patterns_is_no_code() {
    for (version, level) in [(1, EcLevel::L), (3, EcLevel::M), (5, EcLevel::Q)] {
        let code = QrCode::with_version("1", Version::Normal(version), level).unwrap();
        let mut label = Label::of(5, EcLevel::Q);
        let size = code.width();
        let colors = code.to_colors();
        let dark = |row: usize, column: usize| colors[row * size + column] == Color::Dark;
        // bits 12 to 10 of the first copy of the format, themselves masked
        let mask = [(2, true), (3, false), (4, true)]
            .iter()
            .fold(0, |mask, &(column, over)| {
                mask * 2 + u8::from(dark(8, column) != over)
            });
        label.ink = (0..size)
            .map(|row| {
                let module = |column| {
                    if holds_data(size, row, column) {
                        is_masked(mask, row, column)
                    } else {
                        dark(row, column)
                    }
                };
                (0..size).map(module).collect()
            })
            .collect();
        for corner in CORNERS {
            let picture = label.clone().under(corner).drawn();
            let report = scan(&picture, ScanProfile::Full);
            assert_eq!(reads(&report), [], "version {version}, {corner:?}");
        }
    }
}

/// A code that two patterns lay is held to its own marks too: it reads with
/// a few of them wrong, and not once they say another grid.
#[test]
fn a_code_with_a_hidden_corner_is_held_to_its_other_marks() {
    let label = |version, level| Label::of(version, level).under(Corner::Below);
    let read = |label: &Label| {
        let report = scan(&label.drawn(), ScanProfile::Full);
        let found = reads(&report).len();
        assert!(found == 0 || reads(&report) == [(Symbology::QrCode, TEXT)]);
        found == 1
    };
    let five = || label(5, EcLevel::Q);
    // the timing pattern of its upper row, whose 23 modules may have 3 wrong
    let beats = |wrong: usize| {
        five().with_wrong(|row, column| row == 6 && (9..9 + wrong).contains(&column))
    };
    assert!(read(&beats(3)));
    assert!(!read(&beats(5)));
    // the copy of its format around the first pattern, which may have 3 wrong
    // of 15; the other copy is half under the sticker
    let format = |wrong: usize| five().with_wrong(|row, column| row == 8 && column < wrong);
    assert!(read(&format(3)));
    assert!(!read(&format(5)));
    // and under the first pattern the other way round: the copy around it
    // counts for nothing, and the one beside the two others for all
    let first = |from: usize| {
        let label = Label::of(5, EcLevel::Q).under(Corner::First);
        read(&label.with_wrong(|row, column| row == 8 && (from..from + 6).contains(&column)))
    };
    assert!(first(0));
    assert!(!first(37 - 6));
    // its data, past the errors its level allows with some kept in reserve
    let data = |rows: usize| {
        five().with_wrong(|row, column| {
            (12..12 + rows).contains(&row) && holds_data(37, row, column) && (row + column) % 2 == 0
        })
    };
    assert!(read(&data(2)));
    assert!(!read(&data(12)));
    // from version 7 on, what states its version: both copies, or one
    let eight = |both: bool| {
        label(8, EcLevel::H).with_wrong(|row, column| {
            let copy = |row: usize, column: usize| row < 6 && (38..41).contains(&column) && row < 2;
            copy(row, column) || both && copy(column, row)
        })
    };
    assert!(read(&eight(false)));
    assert!(!read(&eight(true)));
}

/// What a code holds stays read once: a grid whose three patterns are seen is
/// left to the search that needs them, beside one with two.
#[test]
fn a_hidden_corner_beside_a_whole_code_reads_both() {
    let mut other = Label::of(3, EcLevel::M);
    let text = "https://qrcode-ai.com/whole";
    let code = QrCode::with_version(text, Version::Normal(3), EcLevel::M).unwrap();
    other.ink = code
        .to_colors()
        .chunks(code.width())
        .map(|row| row.iter().map(|color| *color == Color::Dark).collect())
        .collect();
    let hidden = Label::of(3, EcLevel::M).under(Corner::Beside).drawn();
    let whole = other.drawn();
    let (width, height) = whole.dimensions();
    let mut both = RgbaImage::from_pixel(2 * width, height, LABEL);
    image::imageops::replace(&mut both, &hidden, 0, 0);
    image::imageops::replace(&mut both, &whole, i64::from(width), 0);
    let report = scan(&both, ScanProfile::Full);
    let mut found = reads(&report);
    found.sort_unstable_by_key(|(_, text)| *text);
    assert_eq!(
        found,
        [(Symbology::QrCode, TEXT), (Symbology::QrCode, text)]
    );
}

/// A row of light rings on a dark band, larger than the patterns of the code
/// under it. A letter looks like one of them, and takes no turn from the code.
#[test]
fn light_letters_take_nothing_from_a_code_with_a_hidden_corner() {
    let code = Label::of(3, EcLevel::M).under(Corner::First).drawn();
    let (wide, band) = (code.width().max(12 * 8 * 10), 120);
    let mut picture = RgbaImage::from_pixel(wide, band + code.height(), LABEL);
    for (x, y, pixel) in picture.enumerate_pixels_mut() {
        if y >= band {
            continue;
        }
        let ring = |at: u32| (at / 12).abs_diff(3);
        let is_ring = ring(x % 120).max(ring(y.saturating_sub(12))) == 2;
        *pixel = if is_ring { LABEL } else { INK };
    }
    image::imageops::replace(&mut picture, &code, 0, i64::from(band));
    let report = scan(&picture, ScanProfile::Full);
    assert_eq!(reads(&report), [(Symbology::QrCode, TEXT)]);
}
