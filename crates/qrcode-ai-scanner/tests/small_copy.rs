//! The small copy of the picture (spec/07 property 9): a copy of 224 pixels
//! at most, read for the QR family alone, last, by a walk that ends without a
//! matrix code. A picture that a stage reads keeps its report and its time.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use qrcode_barcode_scanner::{ImageInput, ScanConfig, ScanProfile, ScanReport, Scanner, Symbology};

const TEXT: &str = "https://qrcode-ai.com/small-copy";

/// A grey picture: its pixels, its width, its height.
struct Picture {
    data: Vec<u8>,
    width: u32,
    height: u32,
}

impl Picture {
    fn white(width: u32, height: u32) -> Self {
        Self {
            data: vec![255; width as usize * height as usize],
            width,
            height,
        }
    }

    fn at(&self, x: u32, y: u32) -> u8 {
        self.data[(y * self.width + x) as usize]
    }

    fn paste(&mut self, other: &Self, left: u32, top: u32) {
        for y in 0..other.height {
            for x in 0..other.width {
                self.data[((top + y) * self.width + left + x) as usize] = other.at(x, y);
            }
        }
    }

    fn input(&self) -> ImageInput<'_> {
        ImageInput::luma8(&self.data, self.width, self.height)
    }

    /// `ink` where the picture is dark, nothing (transparent) elsewhere.
    fn transparent(&self, ink: [u8; 3]) -> Vec<u8> {
        self.data
            .iter()
            .flat_map(|&value| {
                let [r, g, b] = ink;
                [r, g, b, if value < 128 { 255 } else { 0 }]
            })
            .collect()
    }
}

/// A QR Code of `module` pixels a module, its quiet zone included.
fn qr_code(text: &str, module: u32) -> Picture {
    let code = qrcode::QrCode::with_error_correction_level(text, qrcode::EcLevel::M).unwrap();
    let img = code
        .render::<image::Luma<u8>>()
        .module_dimensions(module, module)
        .build();
    let (width, height) = (img.width(), img.height());
    Picture {
        data: img.into_raw(),
        width,
        height,
    }
}

/// The code printed on ruled paper: `line` black rows of pixels in every
/// `4 * line`, over the whole picture. The lines cross every light module at
/// full size and at 512 pixels, where no reader finds the code; at 224 pixels
/// they are a light grey. One row does it for the code alone, three for a
/// page twice as large as the code.
fn ruled(text: &str, line: usize) -> Picture {
    let mut picture = qr_code(text, 28);
    let width = picture.width as usize;
    for (y, row) in picture.data.chunks_mut(width).enumerate() {
        if y % (4 * line) < line {
            row.fill(0);
        }
    }
    picture
}

fn unbounded(profile: ScanProfile) -> ScanConfig {
    let mut config = profile.config();
    config.budget_ms = None;
    config
}

fn scan(input: ImageInput<'_>, config: ScanConfig) -> ScanReport {
    Scanner::builder()
        .profile(ScanProfile::Custom(config))
        .build()
        .scan(input)
        .unwrap()
}

/// Each stage of the walk and whether it read something.
fn stages(report: &ScanReport) -> Vec<(&str, bool)> {
    report
        .trace
        .stages
        .iter()
        .map(|s| (s.stage.as_str(), s.detections_found > 0))
        .collect()
}

fn reads(report: &ScanReport) -> Vec<(Symbology, &str)> {
    report
        .detections
        .iter()
        .map(|d| (d.symbology, d.content.text.as_str()))
        .collect()
}

#[test]
fn a_code_the_full_size_does_not_read_is_read_in_the_small_copy() {
    let picture = ruled(TEXT, 1);
    let frame = unbounded(ScanProfile::Frame);
    let report = scan(picture.input(), frame.clone());
    assert_eq!(reads(&report), [(Symbology::QrCode, TEXT)]);
    assert_eq!(
        stages(&report),
        [("pyramid", false), ("direct", false), ("small", true)]
    );
    assert_eq!(report.trace.stages[2].transforms_tried, 1);
    assert_eq!(report.trace.budget_exhausted, Some(false));
    // its corners are in the picture's own pixels, within the two modules
    // that so small a copy leaves
    let corners = report.detections[0].corners.expect("measured corners");
    let (near, far) = (4.0 * 28.0, f64::from(picture.width) - 4.0 * 28.0);
    let expected = [(near, near), (far, near), (far, far), (near, far)];
    for (corner, (x, y)) in corners.iter().zip(expected) {
        let (dx, dy) = (f64::from(corner.x) - x, f64::from(corner.y) - y);
        assert!(dx.abs() < 56.0 && dy.abs() < 56.0, "{corners:?}");
    }
    // the witness: without the pyramid and its small copy, nothing
    let mut direct = frame;
    direct.pyramid = false;
    let report = scan(picture.input(), direct);
    assert_eq!(reads(&report), []);
    assert_eq!(stages(&report), [("direct", false)]);
}

#[test]
fn the_same_picture_gives_the_same_report() {
    let picture = ruled(TEXT, 1);
    let untimed = || {
        let mut report = scan(picture.input(), unbounded(ScanProfile::Frame));
        report.trace.total_ms = 0.0;
        for stage in &mut report.trace.stages {
            stage.ms = 0.0;
        }
        serde_json::to_value(report).unwrap()
    };
    assert_eq!(untimed(), untimed());
}

#[test]
fn a_code_a_stage_reads_pays_for_no_small_copy() {
    let stages_of = |picture: &Picture, profile: ScanProfile| -> Vec<String> {
        let report = scan(picture.input(), unbounded(profile));
        assert_eq!(reads(&report), [(Symbology::QrCode, TEXT)]);
        report.trace.stages.into_iter().map(|s| s.stage).collect()
    };
    for profile in [ScanProfile::Full, ScanProfile::Fast, ScanProfile::Frame] {
        assert_eq!(stages_of(&qr_code(TEXT, 6), profile.clone()), ["direct"]);
        assert_eq!(
            stages_of(&qr_code(TEXT, 28), profile),
            ["pyramid", "direct"]
        );
    }
    // the deep stage reads the ruled code: its answer, its margin and its
    // score stay its own
    assert_eq!(
        stages_of(&ruled(TEXT, 1), ScanProfile::Full),
        ["pyramid", "direct", "enhance", "deep"]
    );
}

#[test]
fn a_scan_with_no_time_does_not_start() {
    // the small copy has a count of pixels and no deadline, but it ends a
    // walk: one that never started reads nothing
    let mut frame = ScanProfile::Frame.config();
    frame.budget_ms = Some(0);
    let report = scan(ruled(TEXT, 1).input(), frame);
    assert_eq!((reads(&report), stages(&report)), (vec![], vec![]));
    assert_eq!(report.trace.budget_exhausted, Some(true));
}

#[test]
fn the_small_copy_is_planned_where_it_can_add_something() {
    let walk = |side: u32, change: &dyn Fn(&mut ScanConfig)| -> Vec<String> {
        let mut config = unbounded(ScanProfile::Frame);
        change(&mut config);
        let report = scan(Picture::white(side, side / 2).input(), config);
        assert_eq!(reads(&report), []);
        report.trace.stages.into_iter().map(|s| s.stage).collect()
    };
    let as_is = |_: &mut ScanConfig| {};
    assert_eq!(walk(224, &as_is), ["direct"], "no smaller than the picture");
    assert_eq!(walk(225, &as_is), ["direct", "small"]);
    assert_eq!(walk(512, &as_is), ["direct", "small"]);
    assert_eq!(walk(513, &as_is), ["pyramid", "direct", "small"]);
    // the pyramid's switch is its own, and a pyramid as small has its place
    assert_eq!(walk(600, &|c| c.pyramid = false), ["direct"]);
    assert_eq!(walk(600, &|c| c.pyramid_side = 224), ["pyramid", "direct"]);
    assert_eq!(
        walk(600, &|c| c.pyramid_side = 225),
        ["pyramid", "direct", "small"]
    );
    // it reads the QR family alone: not planned where no listed format is
    assert_eq!(
        walk(600, &|c| c.formats = vec![Symbology::Ean13]),
        ["pyramid", "direct"]
    );
    assert_eq!(
        walk(600, &|c| c.formats =
            vec![Symbology::Ean13, Symbology::MicroQrCode]),
        ["pyramid", "direct", "small"]
    );
}

fn ean13() -> Picture {
    let bars = image::load_from_memory(include_bytes!("../../../fixtures/symbology/ean13.png"))
        .unwrap()
        .to_luma8();
    Picture {
        width: bars.width(),
        height: bars.height(),
        data: bars.into_raw(),
    }
}

/// The ruled code and a barcode on one page: the bars are too narrow for the
/// 512 pixel copy, and read at full size.
fn beside_a_barcode() -> Picture {
    let bars = ean13();
    let code = ruled(TEXT, 3);
    let mut page = Picture::white(2 * code.width, 2 * code.height);
    page.paste(&code, 0, 0);
    page.paste(&bars, code.width + 200, code.height + 200);
    page
}

#[test]
fn a_code_beside_a_barcode_is_added_to_it() {
    // the barcode is no matrix code: the walk that read it alone gains the
    // QR Code, first as always (the primary detection)
    let page = beside_a_barcode();
    let report = scan(page.input(), unbounded(ScanProfile::Frame));
    assert_eq!(
        stages(&report),
        [("pyramid", false), ("direct", true), ("small", true)]
    );
    assert_eq!(
        reads(&report),
        [
            (Symbology::QrCode, TEXT),
            (Symbology::Ean13, "9506000134352")
        ]
    );
}

#[test]
fn a_barcode_the_first_stage_reads_ends_the_walk() {
    let report = scan(ean13().input(), unbounded(ScanProfile::Full));
    assert_eq!(reads(&report), [(Symbology::Ean13, "9506000134352")]);
    assert_eq!(stages(&report), [("direct", true)]);
}

#[test]
fn a_transparent_design_is_read_over_its_declared_background() {
    let picture = ruled(TEXT, 1);
    let pixels = picture.transparent([0, 0, 0]);
    let input = ImageInput::rgba8(&pixels, picture.width, picture.height);
    let report = scan(input, unbounded(ScanProfile::Frame));
    assert_eq!(reads(&report), [(Symbology::QrCode, TEXT)]);
    let alpha = report.alpha.as_ref().expect("a transparent input");
    assert!(!alpha.fallback_used, "{alpha:?}");
    // the walk over the opposite background still ran, and read nothing
    assert_eq!(
        stages(&report),
        [
            ("pyramid", false),
            ("direct", false),
            ("small", true),
            ("pyramid", false),
            ("direct", false),
            ("small", false),
        ]
    );
}

/// Drawings side by side on transparency, each in its ink, over an opaque
/// black plate as large as they are: what shows is dark, so `auto` flattens
/// over white first and over black next.
fn over_a_black_plate(drawings: &[(Picture, [u8; 3])]) -> (Vec<u8>, u32, u32) {
    let width: u32 = drawings.iter().map(|(picture, _)| picture.width).sum();
    let height = drawings.iter().map(|(p, _)| p.height).max().unwrap();
    let row_bytes = width as usize * 4;
    let mut pixels = vec![0u8; row_bytes * height as usize];
    let mut left = 0;
    for (picture, ink) in drawings {
        for (y, row) in picture
            .transparent(*ink)
            .chunks(picture.width as usize * 4)
            .enumerate()
        {
            let start = y * row_bytes + left;
            pixels[start..start + row.len()].copy_from_slice(row);
        }
        left += picture.width as usize * 4;
    }
    for _ in 0..width * height {
        pixels.extend([0, 0, 0, 255]);
    }
    (pixels, width, 2 * height)
}

#[test]
fn the_small_copy_over_the_opposite_background_answers_last() {
    let (pixels, width, height) = over_a_black_plate(&[(ruled(TEXT, 3), [255; 3])]);
    let input = ImageInput::rgba8(&pixels, width, height);
    let report = scan(input, unbounded(ScanProfile::Frame));
    assert_eq!(reads(&report), [(Symbology::QrCode, TEXT)]);
    let names = stages(&report);
    let read: Vec<bool> = names.iter().map(|(_, read)| *read).collect();
    assert_eq!(read, [false, false, false, false, false, true], "{names:?}");
    assert!(report.alpha.as_ref().unwrap().fallback_used);
}

#[test]
fn a_barcode_read_over_the_opposite_background_gains_the_code_beside_it() {
    // over white, white ink shows nothing; over black, the bars read at full
    // size and the ruled code in the small copy of that same walk
    let mut bars = ean13();
    for value in &mut bars.data {
        *value = 255 - *value;
    }
    let (pixels, width, height) =
        over_a_black_plate(&[(ruled(TEXT, 3), [255; 3]), (bars, [255; 3])]);
    let input = ImageInput::rgba8(&pixels, width, height);
    let report = scan(input, unbounded(ScanProfile::Frame));
    assert_eq!(
        reads(&report),
        [
            (Symbology::QrCode, TEXT),
            (Symbology::Ean13, "9506000134352")
        ]
    );
    assert!(report.alpha.as_ref().unwrap().fallback_used);
}

#[test]
fn a_walk_over_the_opposite_background_comes_before_a_small_copy() {
    // over white, the ruled black code reads in the small copy alone; over
    // black, the plain white code reads at full size, and is the report
    let plain = "https://qrcode-ai.com/plain";
    let (pixels, width, height) =
        over_a_black_plate(&[(ruled(TEXT, 3), [0; 3]), (qr_code(plain, 28), [255; 3])]);
    let input = ImageInput::rgba8(&pixels, width, height);
    let report = scan(input, unbounded(ScanProfile::Frame));
    assert_eq!(reads(&report), [(Symbology::QrCode, plain)]);
    let names = stages(&report);
    assert_eq!(names[2], ("small", true), "{names:?}");
    assert!(report.alpha.as_ref().unwrap().fallback_used);
}
