//! A picture that shows several QR Codes (spec/07 property 2): the pyramid
//! reads the large one, and the full size is then read around it for the small
//! ones as well, by the profiles that look past the direct stage.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use qrcode_barcode_scanner::{ImageInput, ScanConfig, ScanProfile, ScanReport, Scanner, Symbology};

const LARGE: &str = "https://qrcode-ai.com/large";
const SMALL: &str = "https://qrcode-ai.com/small";

/// A page of 1,600 by 1,000 pixels: a code of `module` pixels a module where
/// it is pasted, its quiet zone included.
struct Page {
    data: Vec<u8>,
}

impl Page {
    const WIDTH: u32 = 1_600;
    const HEIGHT: u32 = 1_000;

    fn white() -> Self {
        Self {
            data: vec![255; (Self::WIDTH * Self::HEIGHT) as usize],
        }
    }

    fn with(mut self, text: &str, module: u32, (left, top): (u32, u32)) -> Self {
        let code = qrcode::QrCode::with_error_correction_level(text, qrcode::EcLevel::M)
            .unwrap()
            .render::<image::Luma<u8>>()
            .module_dimensions(module, module)
            .build();
        for (x, y, pixel) in code.enumerate_pixels() {
            self.data[((top + y) * Self::WIDTH + left + x) as usize] = pixel.0[0];
        }
        self
    }

    fn scan(&self, config: ScanConfig) -> ScanReport {
        Scanner::builder()
            .profile(ScanProfile::Custom(config))
            .build()
            .scan(ImageInput::luma8(&self.data, Self::WIDTH, Self::HEIGHT))
            .unwrap()
    }
}

/// A large code, which a copy of 512 pixels reads, and a small one, of three
/// pixels a module, which only the full size reads.
fn two_codes(small: &str) -> Page {
    Page::white()
        .with(LARGE, 20, (40, 40))
        .with(small, 3, (1_200, 700))
}

fn unbounded(profile: ScanProfile) -> ScanConfig {
    let mut config = profile.config();
    config.budget_ms = None;
    config
}

/// Each content the report gives, and how many copies of it.
fn reads(report: &ScanReport) -> Vec<(&str, usize)> {
    report
        .detections
        .iter()
        .map(|d| (d.content.text.as_str(), d.occurrences.len()))
        .collect()
}

/// Each stage of the walk and how many reads it made.
fn stages(report: &ScanReport) -> Vec<(&str, bool)> {
    report
        .trace
        .stages
        .iter()
        .map(|s| (s.stage.as_str(), s.detections_found > 0))
        .collect()
}

#[test]
fn a_small_code_beside_a_large_one_is_read_too() {
    let page = two_codes(SMALL);
    for profile in [ScanProfile::Full, ScanProfile::Fast] {
        let report = page.scan(unbounded(profile.clone()));
        // both engines read each code: the one that the pyramid read stays
        // first, and the score judges it
        assert_eq!(
            reads(&report),
            [(LARGE, 1), (SMALL, 1)],
            "{profile:?}: {:?}",
            report.trace
        );
        assert_eq!(stages(&report), [("pyramid", true), ("direct", true)]);
        assert_eq!(report.trace.budget_exhausted, Some(false));
    }
}

#[test]
fn a_scan_for_qr_codes_alone_reads_the_small_one_too() {
    let mut config = unbounded(ScanProfile::Fast);
    config.formats = vec![Symbology::QrCode];
    let report = two_codes(SMALL).scan(config);
    assert_eq!(reads(&report), [(LARGE, 1), (SMALL, 1)]);
    assert_eq!(stages(&report), [("pyramid", true), ("direct", true)]);
}

/// The same text on both codes: two places of one content, each where it
/// lies. The large one is not read a second time by the pass at full size.
#[test]
fn a_small_code_with_the_text_of_the_large_one_is_a_second_place() {
    let report = two_codes(LARGE).scan(unbounded(ScanProfile::Full));
    assert_eq!(reads(&report), [(LARGE, 2)], "{:?}", report.trace);
    let mut corners: Vec<(f32, f32)> = report.detections[0]
        .occurrences
        .iter()
        .map(|o| {
            let points = &o.geometry.points;
            assert_eq!(points.len(), 4, "{:?}", o.geometry);
            points
                .iter()
                .fold((f32::MAX, f32::MAX), |(x, y), p| (x.min(p.x), y.min(p.y)))
        })
        .collect();
    corners.sort_by(|a, b| a.0.total_cmp(&b.0));
    // the first module of each code, four quiet modules in from its corner;
    // the large one was measured on a copy three times smaller
    for ((x, y), (left, top)) in corners.iter().zip([(120.0, 120.0), (1_212.0, 712.0)]) {
        assert!(
            (x - left).abs() < 8.0 && (y - top).abs() < 8.0,
            "{corners:?}"
        );
    }
}

/// One code on a page that is not plain, so that the second pass has a page
/// to read: the code stays one content at one place.
#[test]
fn a_code_alone_on_a_textured_page_stays_one_place() {
    let mut page = Page::white();
    for (i, pixel) in page.data.iter_mut().enumerate() {
        // a fixed weave of near-whites: no code in it, no two pixels alike
        // for long
        *pixel = 225 + u8::try_from((i * 7 + i / 1_600 * 13) % 31).unwrap();
    }
    let report = page
        .with(LARGE, 20, (40, 40))
        .scan(unbounded(ScanProfile::Full));
    assert_eq!(reads(&report), [(LARGE, 1)], "{:?}", report.trace);
    assert_eq!(stages(&report), [("pyramid", true), ("direct", false)]);
}

/// The camera profile answers with the code it has: the next frame is its
/// second look, and its time is what a person waits for at each frame.
#[test]
fn the_camera_profile_keeps_its_short_walk() {
    let page = two_codes(SMALL);
    let report = page.scan(unbounded(ScanProfile::Frame));
    assert_eq!(reads(&report), [(LARGE, 1)]);
    assert_eq!(stages(&report), [("pyramid", true), ("direct", false)]);

    let mut config = unbounded(ScanProfile::Frame);
    config.formats = vec![Symbology::QrCode];
    let report = page.scan(config);
    assert_eq!(reads(&report), [(LARGE, 1)]);
    assert_eq!(stages(&report), [("pyramid", true)]);
}
