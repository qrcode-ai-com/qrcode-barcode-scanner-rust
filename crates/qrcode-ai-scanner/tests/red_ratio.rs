//! `occurrences[].red_ratio` (spec/01 § Occurrences): the red of the dark
//! part of each printed copy over the red of its light part.
//!
//! The truth is arithmetic: a symbol is redrawn in two known colours, and the
//! ratio of their red, through the sRGB curve, is what the field must say. A
//! drawing with flat colours has no other value, so it is held to the
//! rounding of the field, 0.001. A picture that mixes neighbouring pixels (a
//! JPEG, a reduction) has a value of its own, with the tolerance its test
//! gives and the reason for it.

#![cfg(feature = "engine-rxing")]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]

use image::{GrayImage, Rgb, RgbImage, RgbaImage, imageops};
use qrcode_barcode_scanner::{
    Detection, GeometryKind, ImageInput, Occurrence, ScanProfile, ScanReport, Scanner,
};

type Colour = [u8; 3];

const BLACK: Colour = [0, 0, 0];
const WHITE: Colour = [255, 255, 255];
const RED: Colour = [208, 0, 0];

/// What the field is rounded to.
const ROUNDING: f64 = 0.001;

/// A symbol of each geometry that is measured: an outline and a scan line.
const SYMBOLS: [(&str, GeometryKind, &[u8]); 3] = [
    (
        "qr_code",
        GeometryKind::Quad,
        include_bytes!("../../../fixtures/clean/gs1-fnc1.png"),
    ),
    (
        "datamatrix",
        GeometryKind::Quad,
        include_bytes!("../../../fixtures/symbology/datamatrix.png"),
    ),
    (
        "ean13",
        GeometryKind::Segment,
        include_bytes!("../../../fixtures/symbology/ean13.png"),
    ),
];

fn scan(input: ImageInput<'_>) -> ScanReport {
    let mut config = ScanProfile::Full.config();
    config.budget_ms = None;
    Scanner::builder()
        .profile(ScanProfile::Custom(config))
        .build()
        .scan(input)
        .unwrap()
}

/// A picture as a caller with pixels gives it.
fn scan_pixels(picture: &RgbaImage) -> ScanReport {
    scan(ImageInput::rgba8(
        picture.as_raw(),
        picture.width(),
        picture.height(),
    ))
}

fn opaque(picture: &RgbImage) -> RgbaImage {
    image::DynamicImage::ImageRgb8(picture.clone()).into_rgba8()
}

fn only(detections: &[Detection]) -> &Detection {
    assert_eq!(detections.len(), 1, "one content");
    &detections[0]
}

fn copy(report: &ScanReport) -> &Occurrence {
    let copies = &only(&report.detections).occurrences;
    assert_eq!(copies.len(), 1, "one copy");
    &copies[0]
}

/// The symbol of a fixture in two colours.
fn drawn(symbol: &[u8], dark: Colour, light: Colour) -> RgbImage {
    let grey = image::load_from_memory(symbol).unwrap().into_luma8();
    painted(&grey, dark, light)
}

fn painted(grey: &GrayImage, dark: Colour, light: Colour) -> RgbImage {
    RgbImage::from_fn(grey.width(), grey.height(), |x, y| {
        Rgb(if grey.get_pixel(x, y).0[0] < 128 {
            dark
        } else {
            light
        })
    })
}

/// The linear light of an sRGB value, by the formula of the standard.
fn linear(value: u8) -> f64 {
    let coded = f64::from(value) / 255.0;
    if coded <= 0.04045 {
        coded / 12.92
    } else {
        ((coded + 0.055) / 1.055).powf(2.4)
    }
}

fn assert_ratio(copy: &Occurrence, want: f64, tolerance: f64, what: &str) {
    let got = f64::from(copy.red_ratio.unwrap_or(f32::NAN));
    assert!((got - want).abs() <= tolerance, "{what}: {got}, not {want}");
}

#[test]
fn flat_colours_have_the_ratio_of_their_red() {
    // the darker colour in grey first: it is the dark part, wherever it lies
    for (name, darker, lighter, want) in [
        ("black on white", BLACK, WHITE, 0.0),
        ("red on white", RED, WHITE, 0.631),
        ("dark green on white", [20, 74, 44], WHITE, 0.007),
        ("green with black", [19, 19, 19], [30, 216, 96], 0.502),
        ("more red than its ground", RED, [120, 220, 160], 3.358),
    ] {
        assert!(
            (linear(darker[0]) / linear(lighter[0]) - want).abs() <= ROUNDING,
            "{name}: the truth is written by hand"
        );
        for (symbol, kind, bytes) in SYMBOLS {
            let report = scan_pixels(&opaque(&drawn(bytes, darker, lighter)));
            let copy = copy(&report);
            assert_eq!(copy.geometry.kind, kind, "{name}, {symbol}");
            assert_ratio(copy, want, ROUNDING, &format!("{name}, {symbol}"));
        }
    }
}

#[test]
fn a_symbol_printed_light_on_dark_is_measured_the_same_way() {
    // The dark part is the ground: the ratio does not depend on which of the
    // two carries the code.
    let (_, _, qr) = SYMBOLS[0];
    let report = scan_pixels(&opaque(&drawn(qr, WHITE, BLACK)));
    assert_ratio(copy(&report), 0.0, ROUNDING, "white on black");
    let report = scan_pixels(&opaque(&drawn(qr, WHITE, RED)));
    assert_ratio(copy(&report), 0.631, ROUNDING, "white on red");
}

#[test]
fn each_copy_has_its_own_ratio() {
    let (_, _, qr) = SYMBOLS[0];
    let (black, red) = (drawn(qr, BLACK, WHITE), drawn(qr, RED, WHITE));
    let mut both = RgbImage::from_pixel(black.width() * 2, black.height(), Rgb(WHITE));
    imageops::replace(&mut both, &black, 0, 0);
    imageops::replace(&mut both, &red, i64::from(black.width()), 0);
    let report = scan_pixels(&opaque(&both));
    let copies = &only(&report.detections).occurrences;
    assert_eq!(copies.len(), 2);
    for copy in copies {
        let on_the_left = copy.geometry.points[0].x < 296.0;
        let want = if on_the_left { 0.0 } else { 0.631 };
        assert_ratio(copy, want, ROUNDING, &format!("left: {on_the_left}"));
    }
}

#[test]
fn a_reduced_picture_keeps_the_ratio_while_a_module_has_a_middle() {
    // 8 px modules brought to 3.2 px. The darkest quarter of the dark pixels
    // still lies inside flat ink, or a neighbour's edge has lightened it by a
    // few levels: 0.02 is under four levels of red at 208 (0.0055 each).
    let (_, _, qr) = SYMBOLS[0];
    let whole = drawn(qr, RED, WHITE);
    let side = whole.width() * 2 / 5;
    let small = imageops::resize(&whole, side, side, imageops::FilterType::Triangle);
    assert_ratio(copy(&scan_pixels(&opaque(&small))), 0.631, 0.02, "at 40 %");
}

#[test]
fn a_jpeg_lowers_the_ratio_of_a_red_symbol() {
    // The same red on 3 px modules, saved with its colour at half size, as
    // most pictures of the web are: the encoder mixes the red of a module with
    // the white beside it, and what comes back is darker than the ink. The
    // tolerance is for a decoder that rounds a pixel by up to five levels,
    // each worth 0.005 here; the 0.631 of the ink is far outside it.
    let bytes = include_bytes!("../../../fixtures/symbology/qr-red-half-chroma.jpg");
    let report = scan(ImageInput::encoded(bytes));
    assert_ratio(copy(&report), 0.509, 0.03, "half-size colour");
}

#[test]
fn a_grey_picture_has_no_ratio() {
    for (symbol, kind, bytes) in SYMBOLS {
        // the file itself is grey, then its pixels are given as grey
        let grey = image::load_from_memory(bytes).unwrap().into_luma8();
        for input in [
            ImageInput::encoded(bytes),
            ImageInput::luma8(grey.as_raw(), grey.width(), grey.height()),
        ] {
            let report = scan(input);
            assert_eq!(copy(&report).geometry.kind, kind, "{symbol}");
            assert_eq!(copy(&report).red_ratio, None, "{symbol}");
        }
    }
}

#[test]
fn a_symbol_with_no_place_has_no_ratio() {
    // MaxiCode is read and measured nowhere; a DataBar's finder edges are
    // neither an outline nor a scan line.
    for (kind, bytes) in [
        (
            GeometryKind::Unavailable,
            &include_bytes!("../../../fixtures/symbology/sid-maxicode-mode2.png")[..],
        ),
        (
            GeometryKind::Partial,
            &include_bytes!("../../../fixtures/symbology/databar-gtin.png")[..],
        ),
    ] {
        let report = scan_pixels(&opaque(&drawn(bytes, BLACK, WHITE)));
        assert_eq!(copy(&report).geometry.kind, kind);
        assert_eq!(copy(&report).red_ratio, None, "{kind:?}");
    }
}

#[test]
fn a_background_the_scanner_chose_has_no_ratio() {
    let (_, _, qr) = SYMBOLS[0];
    let mut cut_out = opaque(&drawn(qr, RED, WHITE));
    for pixel in cut_out.pixels_mut() {
        if pixel.0[1] == 255 {
            pixel.0[3] = 0;
        }
    }
    let report = scan_pixels(&cut_out);
    assert!(report.alpha.is_some(), "the background is transparent");
    assert_eq!(copy(&report).geometry.kind, GeometryKind::Quad);
    assert_eq!(copy(&report).red_ratio, None);
}

#[cfg(feature = "serde")]
#[test]
fn the_report_writes_the_ratio_or_leaves_its_key_out() {
    let (_, _, qr) = SYMBOLS[0];
    let written = |report: &ScanReport| {
        serde_json::to_value(copy(report))
            .unwrap()
            .get("red_ratio")
            .cloned()
    };
    let red = scan_pixels(&opaque(&drawn(qr, RED, WHITE)));
    assert_eq!(written(&red), Some(serde_json::json!(0.631)));
    assert_eq!(written(&scan(ImageInput::encoded(qr))), None);
}
