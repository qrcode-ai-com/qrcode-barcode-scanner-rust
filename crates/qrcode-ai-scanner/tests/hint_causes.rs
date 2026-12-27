//! Every hint names what the picture shows: the size of the squares, the gap
//! between the two tones, what is drawn over the squares, the corner patterns
//! and the ground around them (spec/06). The pictures are drawn here, one
//! defect at a time, on a code that reads.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss
)]

use qrcode::{Color, EcLevel, QrCode, Version};
use qrcode_barcode_scanner::{Hint, ImageInput, ScanConfig, ScanProfile, ScanReport, Scanner};

const TEXT: &str = "https://qrcode-ai.com/a-hint-names-its-cause";

/// A place of a drawn code, for a defect to act on.
#[derive(Clone, Copy)]
struct Spot {
    /// From the first corner of the code, in squares.
    column: f32,
    row: f32,
    /// Where it lies across the picture, from 0 to 1.
    across: f32,
    /// The grey of the clean code there.
    grey: f32,
}

/// A code of `pitch` pixels a square in the middle of a picture of `side`
/// pixels, or with four squares of ground around it when that is more.
struct Picture {
    ec: EcLevel,
    pitch: u32,
    side: u32,
}

impl Picture {
    fn scan(&self, defect: impl Fn(Spot, u32) -> f32) -> ScanReport {
        let code = QrCode::with_error_correction_level(TEXT, self.ec).unwrap();
        let squares = code.width() as u32;
        let dark = code.to_colors();
        let side = self.side.max((squares + 8) * self.pitch);
        let margin = (side - squares * self.pitch) / 2;
        let mut data = Vec::with_capacity((side * side) as usize);
        for y in 0..side {
            for x in 0..side {
                let at = |v: u32| (v as f32 + 0.5 - margin as f32) / self.pitch as f32;
                let (column, row) = (at(x), at(y));
                let inside = |v: f32| v >= 0.0 && v < squares as f32;
                let ink = inside(column)
                    && inside(row)
                    && dark[row as usize * squares as usize + column as usize] == Color::Dark;
                let spot = Spot {
                    column,
                    row,
                    across: x as f32 / side as f32,
                    grey: if ink { 0.0 } else { 255.0 },
                };
                data.push(defect(spot, squares).round().clamp(0.0, 255.0) as u8);
            }
        }
        let report = scanner()
            .scan(ImageInput::luma8(&data, side, side))
            .unwrap();
        assert_eq!(report.detections[0].content.text, TEXT, "it reads");
        assert!(report.score.is_some());
        report
    }
}

fn scanner() -> Scanner {
    let mut config = ScanConfig::full();
    config.budget_ms = None;
    Scanner::builder()
        .profile(ScanProfile::Custom(config))
        .build()
}

fn fixture(rel: &str) -> ScanReport {
    let path = format!("{}/../../fixtures/{rel}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("missing fixture {path}: {e}"));
    scanner().scan(ImageInput::encoded(&bytes)).unwrap()
}

fn clean(spot: Spot, _: u32) -> f32 {
    spot.grey
}

/// How far a place lies from the middle of the code, in squares.
fn from_middle(spot: Spot, squares: u32) -> f32 {
    let middle = squares as f32 / 2.0;
    (spot.column - middle).hypot(spot.row - middle)
}

/// A round logo of `radius` squares over the middle of the code.
fn logo(radius: f32) -> impl Fn(Spot, u32) -> f32 {
    move |spot, squares| {
        if from_middle(spot, squares) < radius {
            230.0
        } else {
            spot.grey
        }
    }
}

fn picture(ec: EcLevel, pitch: u32, side: u32) -> Picture {
    Picture { ec, pitch, side }
}

fn value(report: &ScanReport) -> u8 {
    report.score.as_ref().unwrap().value
}

const NONE: [Hint; 0] = [];

/// The advice is about the squares themselves: a code whose squares are large
/// is not told to enlarge them because the page around it is large, and a
/// code of tiny squares is told so whatever its score.
#[test]
fn the_size_hint_reads_the_squares_and_not_the_page() {
    for (pitch, side) in [(8, 1400), (6, 1000), (4, 1400)] {
        let report = picture(EcLevel::M, pitch, side).scan(clean);
        assert_eq!(report.hints, NONE, "{pitch} px in a page of {side}");
        assert!(value(&report) < 80, "a page this large costs points");
    }
    assert_eq!(
        picture(EcLevel::M, 2, 0).scan(clean).hints,
        [Hint::EnlargeModules]
    );
    assert_eq!(picture(EcLevel::M, 3, 0).scan(clean).hints, NONE);
}

/// The bars of a linear code are read on its scan line.
#[test]
fn the_size_hint_reads_the_narrowest_bars() {
    let two_pixels = fixture("symbology/code128.png");
    assert_eq!(two_pixels.hints, [Hint::EnlargeModules]);
    let three_pixels = fixture("symbology/gs1-128-lot-first.png");
    assert_eq!(three_pixels.hints, NONE);
}

/// The advice is about the two tones of the code, wherever they lie on the
/// scale of greys, and not about the light that falls on them.
#[test]
fn the_contrast_hint_reads_the_two_tones_and_not_the_light() {
    for (dark, light) in [(200.0, 250.0), (0.0, 50.0), (100.0, 175.0)] {
        let report =
            picture(EcLevel::M, 8, 0).scan(|spot, _| dark + (light - dark) * spot.grey / 255.0);
        assert_eq!(report.hints, [Hint::IncreaseContrast], "{dark} on {light}");
    }
    let shaded = picture(EcLevel::M, 8, 0)
        .scan(|spot, _| (20.0 + spot.grey * 0.9) * (1.0 - 0.8 * spot.across));
    assert!(
        !shaded.hints.contains(&Hint::IncreaseContrast),
        "{shaded:?}"
    );
}

/// A logo that spends the correction is what the code is told about, at every
/// level; a higher level is offered while there is one.
#[test]
fn the_drawing_hint_names_the_logo_that_spends_the_margin() {
    let at_h = picture(EcLevel::H, 12, 0).scan(logo(7.0));
    assert_eq!(at_h.hints, [Hint::ReduceArtTexture]);
    let at_m = picture(EcLevel::M, 12, 0).scan(logo(4.8));
    assert_eq!(
        at_m.hints,
        [
            Hint::ReduceArtTexture,
            Hint::RaiseErrorCorrection {
                current: qrcode_barcode_scanner::EcLevel::M
            }
        ]
    );
    assert_eq!(picture(EcLevel::H, 12, 0).scan(logo(4.0)).hints, NONE);
}

/// A drawing that marks the squares is named even when it spends no
/// correction.
#[test]
fn the_drawing_hint_names_a_texture_the_correction_does_not_see() {
    let drawn = |depth: f32| {
        picture(EcLevel::M, 12, 0).scan(move |spot, _| {
            let wave = (spot.column * 5.1).sin() * (spot.row * 4.3).sin();
            let toward = if spot.grey > 128.0 { -1.0 } else { 1.0 };
            spot.grey + toward * depth * wave.max(0.0)
        })
    };
    let heavy = drawn(150.0);
    assert_eq!(heavy.hints, [Hint::ReduceArtTexture]);
    let uec = heavy.score.as_ref().unwrap().uec.unwrap();
    assert!((uec.margin - 1.0).abs() < f32::EPSILON, "{uec:?}");
    assert_eq!(drawn(60.0).hints, NONE);
}

/// A low score is no reason to raise the correction: ink in the margin is
/// what costs this one, and its correction is whole.
#[test]
fn a_higher_level_is_offered_for_a_spent_correction_alone() {
    let framed = picture(EcLevel::M, 12, 0).scan(|spot, squares| {
        let far = |v: f32| (-v).max(v - squares as f32);
        let away = far(spot.column).max(far(spot.row));
        if (1.0..1.5).contains(&away) {
            0.0
        } else {
            spot.grey
        }
    });
    assert_eq!(framed.hints, [Hint::RestoreQuietZone]);
    assert_eq!(value(&framed), 60);
}

/// A corner of a large version at one pixel a square cannot be sampled, and
/// reads broken. The score keeps its cap, and the code is told that it is small.
#[test]
fn the_corner_hint_reads_squares_that_can_be_sampled() {
    let code = QrCode::with_version(TEXT, Version::Normal(32), EcLevel::M).unwrap();
    let side = code.width() as u32;
    let data: Vec<u8> = code
        .to_colors()
        .into_iter()
        .map(|color| if color == Color::Dark { 0 } else { 255 })
        .collect();
    let report = scanner()
        .scan(ImageInput::luma8(&data, side, side))
        .unwrap();
    assert_eq!(report.detections[0].content.text, TEXT, "it reads");
    let score = report.score.as_ref().unwrap();
    let corners = score.structural.as_ref().unwrap().finder_integrity;
    assert!(corners.iter().any(|&whole| whole < 0.5), "{corners:?}");
    assert_eq!(score.value, 40);
    assert_eq!(report.hints, [Hint::EnlargeModules]);
}

/// A corner in the shade darkens the ground there as it darkens the code: the
/// score keeps its cap, and nobody is told to clear a ground that is clear.
#[test]
fn the_ground_hint_reads_the_marks_and_not_the_light() {
    let shaded = picture(EcLevel::M, 8, 0).scan(|spot, squares| {
        let from_corner = (2.0 * (squares as f32 + 4.0) - spot.column - spot.row) / 2.0;
        let lit = (from_corner / 40.0).clamp(0.0, 1.0);
        let light = 0.1 + 0.9 * lit * lit * (3.0 - 2.0 * lit);
        (30.0 + spot.grey * 225.0 / 255.0) * light
    });
    let structural = shaded.score.as_ref().unwrap().structural.as_ref().unwrap();
    assert!(!structural.quiet_zone_ok, "{structural:?}");
    assert_eq!(value(&shaded), 60);
    assert_eq!(shaded.hints, NONE);
}
