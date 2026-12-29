//! A QR Code too small in its picture, or too blurred, to be cut in black and
//! white (spec/07 property 11): it reads from its light in the `full` profile,
//! when the scan has read nothing else, and nothing that is no code does.

#![cfg(feature = "engine-qr-grid")]
#![allow(
    clippy::unwrap_used,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss
)]

use std::time::Instant;

use image::codecs::jpeg::JpegEncoder;
use image::{Rgb, RgbImage, RgbaImage, imageops};
use qrcode::{Color, EcLevel, QrCode, Version};
use qrcode_barcode_scanner::{
    EngineKind, ImageInput, ScanConfig, ScanProfile, ScanReport, Scanner, ScoreDepth, Symbology,
};

const TEXT: &str = "https://qrcode-ai.com/small";

const LABEL: Rgb<u8> = Rgb([252, 211, 92]);
const INK: Rgb<u8> = Rgb([28, 44, 122]);

/// A code printed on a label, seen from far away or out of focus.
#[derive(Clone)]
struct Label {
    /// Modules a side, and those that are ink.
    size: usize,
    ink: Vec<bool>,
    /// Pixels a module.
    module: f64,
    /// How far the light of a point runs, in modules (the standard deviation).
    blur: f64,
    /// Degrees it is turned by.
    turned: f64,
    /// How much a pixel strays from its light, at most.
    noise: u64,
}

impl Label {
    fn of(version: i16, level: EcLevel) -> Self {
        Self::holding(TEXT, version, level)
    }

    fn holding(text: &str, version: i16, level: EcLevel) -> Self {
        let code = QrCode::with_version(text, Version::Normal(version), level).unwrap();
        let ink = |color| color == Color::Dark;
        Self {
            size: code.width(),
            ink: code.into_colors().into_iter().map(ink).collect(),
            module: 1.8,
            blur: 0.6,
            turned: 0.0,
            noise: 0,
        }
    }

    /// Turns to the other color the modules that `which` says.
    fn with_wrong(mut self, mut which: impl FnMut(usize, usize) -> bool) -> Self {
        for (at, ink) in self.ink.iter_mut().enumerate() {
            *ink ^= which(at / self.size, at % self.size);
        }
        self
    }

    fn width(&self) -> f64 {
        ((self.size + 8) as f64 * self.module * 1.42).floor()
    }

    /// The picture as a camera saves it: drawn four times as large, blurred,
    /// reduced, with its noise, then compressed.
    fn seen(&self) -> RgbaImage {
        const FINE: u32 = 4;
        let wide = self.width() as u32 * FINE;
        let module = self.module * f64::from(FINE);
        let (sin, cos) = self.turned.to_radians().sin_cos();
        let middle = f64::from(wide) / 2.0;
        let half = self.size as f64 / 2.0;
        let sharp = RgbImage::from_fn(wide, wide, |x, y| {
            let (x, y) = (f64::from(x) + 0.5 - middle, f64::from(y) + 0.5 - middle);
            let column = (x * cos + y * sin) / module + half;
            let row = (y * cos - x * sin) / module + half;
            let inside = |v: f64| (0.0..self.size as f64).contains(&v);
            let is_ink = inside(row)
                && inside(column)
                && self.ink[row as usize * self.size + column as usize];
            if is_ink { INK } else { LABEL }
        });
        let blurred = imageops::blur(&sharp, (self.blur * module) as f32);
        let side = wide / FINE;
        let mut picture = imageops::resize(&blurred, side, side, imageops::FilterType::Triangle);
        let mut random = Random(self.size as u64 + 1);
        for pixel in picture.pixels_mut() {
            let stray = random.next(2 * self.noise + 1);
            let strayed = |v: u8| (u64::from(v) + stray).saturating_sub(self.noise);
            pixel.0 = pixel.0.map(|v| strayed(v).min(255) as u8);
        }
        let mut saved = Vec::new();
        picture
            .write_with_encoder(JpegEncoder::new_with_quality(&mut saved, 90))
            .unwrap();
        image::load_from_memory(&saved).unwrap().to_rgba8()
    }
}

/// Numbers that look drawn at random (xorshift).
struct Random(u64);

impl Random {
    /// One under `most`.
    fn next(&mut self, most: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 20) % most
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

/// The labels too small or too blurred, and what they are. They are near the
/// end of what reads: of the same ones at other angles, one in ten does not.
fn labels() -> Vec<(Label, String)> {
    let mut labels = Vec::new();
    for (version, level) in [(3, EcLevel::M), (5, EcLevel::Q), (8, EcLevel::H)] {
        for (module, blur) in [(1.5, 0.5), (1.8, 0.6), (2.6, 0.65), (6.0, 0.6)] {
            for turned in [0.0, 17.0, 45.0, 131.0] {
                let label = Label {
                    module,
                    blur,
                    turned,
                    noise: 3,
                    ..Label::of(version, level)
                };
                let what = format!(
                    "version {version}, {module} pixels a module, blur {blur}, turned by {turned}"
                );
                labels.push((label, what));
            }
        }
    }
    labels
}

#[test]
fn a_small_or_blurred_code_reads_in_the_full_profile() {
    for (label, what) in labels() {
        let report = scan(&label.seen(), ScanProfile::Full);
        assert_eq!(reads(&report), [(Symbology::QrCode, TEXT)], "{what}");
        assert_eq!(report.detections[0].engines, [EngineKind::QrGrid], "{what}");
    }
}

/// The look comes after the other stages: with it, their times still fit in the
/// one of the scan, and that one in the time that went by.
#[test]
fn the_times_of_the_trace_fit_in_the_scan() {
    let picture = Label::of(8, EcLevel::H).seen();
    let started = Instant::now();
    let report = scan(&picture, ScanProfile::Full);
    let spent = started.elapsed().as_secs_f64() * 1_000.0;
    let stages: f64 = report.trace.stages.iter().map(|stage| stage.ms).sum();
    let total = report.trace.total_ms;
    assert_eq!(reads(&report), [(Symbology::QrCode, TEXT)]);
    assert!(stages <= total + 1e-6, "{stages} ms of {total}");
    assert!(total <= spent, "{total} ms of {spent}");
}

/// Only the `full` profile looks for them: `fast` and `frame` spend no time on
/// them, and leave them as they always did.
#[test]
fn fast_and_frame_leave_a_small_or_blurred_code() {
    for (label, what) in labels() {
        let picture = label.seen();
        for profile in [ScanProfile::Fast, ScanProfile::Frame] {
            let report = scan(&picture, profile.clone());
            assert_eq!(reads(&report), [], "{what}, {profile:?}");
        }
    }
}

/// The corners published are where those of the same code are when it is clear,
/// at any of the sizes that it is looked for at.
#[test]
fn the_corners_of_a_blurred_code_are_those_of_a_clear_one() {
    for turned in [0.0, 17.0, 131.0] {
        let corners = |module: f64, blur: f64| {
            let label = Label {
                module,
                blur,
                turned,
                ..Label::of(5, EcLevel::Q)
            };
            let report = scan(&label.seen(), ScanProfile::Full);
            let middle = label.width() / 2.0;
            // in modules, from the middle of the code
            let place = |at: f32| (f64::from(at) - middle) / module;
            let corners = report.detections[0].corners.unwrap();
            corners.map(|at| (place(at.x), place(at.y)))
        };
        let clear = corners(8.0, 0.1);
        for module in [1.8, 8.0] {
            for (one, other) in corners(module, 0.6).iter().zip(clear) {
                let off = (one.0 - other.0).hypot(one.1 - other.1);
                assert!(off < 0.8, "{one:?} for {other:?} at {module}, {turned}");
            }
        }
    }
}

/// A scan that reads something else has no use for this look, and is as it was
/// before it.
#[test]
fn a_blurred_code_beside_a_clear_one_is_left() {
    let clear = Label {
        module: 6.0,
        blur: 0.1,
        ..Label::holding("beside", 3, EcLevel::M)
    };
    let (clear, blurred) = (clear.seen(), Label::of(3, EcLevel::M).seen());
    let mut page = RgbaImage::from_pixel(
        clear.width() + blurred.width(),
        clear.height(),
        *clear.get_pixel(0, 0),
    );
    imageops::replace(&mut page, &clear, 0, 0);
    imageops::replace(&mut page, &blurred, i64::from(clear.width()), 0);
    let report = scan(&page, ScanProfile::Full);
    assert_eq!(reads(&report), [(Symbology::QrCode, "beside")]);
}

/// A barcode on a slant is no such read (spec/07 property 13): it hides nothing.
#[test]
#[cfg(feature = "engine-rxing")]
fn a_blurred_code_beside_a_barcode_on_a_slant_is_read() {
    // an EAN-13, from its first bar: the widths of its bars and spaces
    let widths = "11112311123411132111123321111111222114111132141112312122111";
    let bars: Vec<bool> = widths
        .bytes()
        .zip([true, false].into_iter().cycle())
        .flat_map(|(width, dark)| std::iter::repeat_n(dark, usize::from(width - b'0')))
        .collect();
    let blurred = Label::of(5, EcLevel::Q).seen();
    let (left, high) = (blurred.width() + 20, blurred.height().max(360));
    let mut picture = RgbaImage::from_fn(left + 360, high, |x, y| {
        // three pixels a module, forty-five degrees, thirty modules high
        let (x, y) = (f64::from(x) - f64::from(left) - 180.0, f64::from(y) - 180.0);
        let turned = std::f64::consts::FRAC_1_SQRT_2 / 3.0;
        let (along, across) = ((x + y) * turned + 47.5, (y - x) * turned);
        let is_bar = along >= 0.0 && bars.get(along as usize) == Some(&true);
        let light = if is_bar && across.abs() <= 15.0 {
            30
        } else {
            255
        };
        image::Rgba([light, light, light, 255])
    });
    imageops::overlay(&mut picture, &blurred, 0, 0);
    let report = scan(&picture, ScanProfile::Full);
    let both = [
        (Symbology::QrCode, TEXT),
        (Symbology::Ean13, "9506000134352"),
    ];
    assert_eq!(reads(&report), both);
}

/// Codes of which too much is wrong for their error correction, and drawings
/// that have the patterns of a code and hold nothing: none gives a text.
#[test]
fn nothing_is_read_that_is_not_there() {
    let mut random = Random(2_026);
    for (version, level) in [(1, EcLevel::L), (3, EcLevel::M), (5, EcLevel::Q)] {
        let label = Label::holding("SMALL", version, level);
        let size = label.size;
        // the patterns, the format, and the alignment pattern of 2 to 6
        let is_data = |row: usize, column: usize| {
            let (near, far) = (0..9, size - 9..size);
            let corner = near.contains(&row) && (near.contains(&column) || far.contains(&column))
                || far.contains(&row) && near.contains(&column);
            let aligned = far.contains(&row) && far.contains(&column);
            !(corner || aligned || row == 6 || column == 6)
        };
        assert_eq!(scan(&label.seen(), ScanProfile::Full).detections.len(), 1);
        for _ in 0..12 {
            let spoiled = label
                .clone()
                .with_wrong(|row, column| is_data(row, column) && random.next(3) == 0);
            let report = scan(&spoiled.seen(), ScanProfile::Full);
            assert_eq!(reads(&report), [], "version {version}");
        }
        for mask in [2, 3, 5] {
            let drawing = Label {
                ink: (0..size * size)
                    .map(|at| {
                        let (row, column) = (at / size, at % size);
                        if is_data(row, column) || row > size - 9 && column > size - 9 {
                            (row + column).is_multiple_of(mask)
                        } else {
                            label.ink[at]
                        }
                    })
                    .collect(),
                ..label.clone()
            };
            let report = scan(&drawing.seen(), ScanProfile::Full);
            assert_eq!(reads(&report), [], "version {version}, one of {mask}");
        }
    }
}
