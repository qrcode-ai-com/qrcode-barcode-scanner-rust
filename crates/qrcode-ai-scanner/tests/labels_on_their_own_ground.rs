//! Copies of a QR Code on labels darker than the paper around them
//! (07-pipeline property 14): each is counted where it lies, and a scan that
//! does not look for one says that its count can be short.
//!
//! The symbols are encoded by the `qrcode` crate and drawn here in colour, so
//! the truth is independent of the readers. No scan has a limit of time but
//! where a test gives it one.

#![cfg(feature = "engine-rxing")]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss
)]

use qrcode::{Color, EcLevel, QrCode, Version};
use qrcode_barcode_scanner::{ImageInput, Point, ScanProfile, ScanReport, Scanner, ScoreDepth};

type Rgb = [u8; 3];

const WHITE: Rgb = [255; 3];
const BLACK: Rgb = [0; 3];
const NIGHT: Rgb = [16; 3];
const GREEN: Rgb = [0x1e, 0x8e, 0x3e];
/// Modules of its own ground around a code.
const QUIET: u32 = 4;
/// Pixels of paper around the labels and between them.
const PAPER: u32 = 20;

struct Label<'a> {
    text: &'a str,
    ground: Rgb,
    ink: Rgb,
}

fn label(text: &str, ground: Rgb) -> Label<'_> {
    Label {
        text,
        ground,
        ink: BLACK,
    }
}

struct Sheet {
    rgba: Vec<u8>,
    width: u32,
    /// The outer corners of each code, from its first one on.
    codes: Vec<[Point; 4]>,
}

/// Labels in rows of four on `paper`, each a code of `version`, `module` pixels a
/// module.
fn sheet(paper: Rgb, version: i16, module: u32, labels: &[Label<'_>]) -> Sheet {
    let side = (17 + 4 * version as u32 + 2 * QUIET) * module;
    let across = labels.len().min(4) as u32;
    let down = (labels.len() as u32).div_ceil(4);
    let (width, height) = (
        across * (side + PAPER) + PAPER,
        down * (side + PAPER) + PAPER,
    );
    let mut rgba = [paper[0], paper[1], paper[2], 255].repeat((width * height) as usize);
    let mut codes = Vec::new();
    for (nth, own) in (0..).zip(labels) {
        let (left, top) = (
            PAPER + nth % 4 * (side + PAPER),
            PAPER + nth / 4 * (side + PAPER),
        );
        let code = QrCode::with_version(own.text, Version::Normal(version), EcLevel::L).unwrap();
        let modules = code.width() as u32;
        for y in 0..side {
            for x in 0..side {
                let (column, row) = (
                    (x / module).wrapping_sub(QUIET),
                    (y / module).wrapping_sub(QUIET),
                );
                let is_ink = column < modules
                    && row < modules
                    && code[(column as usize, row as usize)] == Color::Dark;
                let at = (((top + y) * width + left + x) * 4) as usize;
                rgba[at..at + 3].copy_from_slice(if is_ink { &own.ink } else { &own.ground });
            }
        }
        let low = (left + QUIET * module, top + QUIET * module);
        let long = modules * module;
        codes.push(
            [(0, 0), (long, 0), (long, long), (0, long)].map(|(x, y)| Point {
                x: (low.0 + x) as f32,
                y: (low.1 + y) as f32,
            }),
        );
    }
    Sheet { rgba, width, codes }
}

fn scan(sheet: &Sheet, profile: &ScanProfile, budget_ms: Option<u64>) -> ScanReport {
    let mut config = profile.clone().config();
    config.budget_ms = budget_ms;
    config.score_depth = ScoreDepth::Off;
    let height = sheet.rgba.len() as u32 / 4 / sheet.width;
    Scanner::builder()
        .profile(ScanProfile::Custom(config))
        .build()
        .scan(ImageInput::rgba8(&sheet.rgba, sheet.width, height))
        .unwrap()
}

fn middle(points: &[Point]) -> (f32, f32) {
    let mean = |axis: fn(&Point) -> f32| {
        let sum: f32 = points.iter().map(axis).sum();
        sum / points.len() as f32
    };
    (mean(|p| p.x), mean(|p| p.y))
}

/// Which codes of the sheet the copies of each content read lie on, by its text.
fn counted<'a>(report: &'a ScanReport, sheet: &Sheet) -> Vec<(&'a str, Vec<usize>)> {
    let on = |points: &[Point]| {
        let own = middle(points);
        let near = |code: &[Point; 4]| {
            let truth = middle(code);
            (own.0 - truth.0).hypot(own.1 - truth.1) < (code[1].x - code[0].x) / 10.0
        };
        let on: Vec<usize> = (0..sheet.codes.len())
            .filter(|&at| near(&sheet.codes[at]))
            .collect();
        assert_eq!(on.len(), 1, "{points:?} is on one code");
        on[0]
    };
    let mut read: Vec<_> = report
        .detections
        .iter()
        .map(|one| {
            let copies = one.occurrences.iter();
            let mut copies: Vec<usize> = copies.map(|copy| on(&copy.geometry.points)).collect();
            copies.sort_unstable();
            (one.content.text.as_str(), copies)
        })
        .collect();
    read.sort();
    read
}

/// What a report says that it can lack: a copy, or anything the time took.
fn lacks(report: &ScanReport) -> (bool, bool) {
    let saturation = report.trace.saturation.unwrap();
    assert!(!saturation.reads && !saturation.detections);
    (
        saturation.occurrences,
        report.trace.budget_exhausted.unwrap(),
    )
}

const ONE: &str = "https://a.io/one";
/// Another code, by one character.
const OTHER: &str = "https://a.io/onf";

/// Greys from the lightest that a reader lost beside white paper to a dark one,
/// and three colours of labels.
const GROUNDS: [Rgb; 8] = [
    [0xaa; 3],
    [0xa0; 3],
    [0x90; 3],
    [0x80; 3],
    GREEN,
    [0x40, 0xe0, 0xd0],
    [0xd3, 0x2f, 0x2f],
    [0x40; 3],
];

#[test]
fn a_copy_on_a_darker_label_is_counted() {
    for ground in GROUNDS {
        for (version, module) in [(1, 6), (2, 4), (2, 8), (4, 3), (7, 5)] {
            let sheet = sheet(
                WHITE,
                version,
                module,
                &[label(&ONE[8..], WHITE), label(&ONE[8..], ground)],
            );
            for profile in [ScanProfile::Fast, ScanProfile::Full] {
                let report = scan(&sheet, &profile, None);
                let context = format!("{ground:?}, version {version}, {module} px, {profile:?}");
                assert_eq!(
                    counted(&report, &sheet),
                    [(&ONE[8..], vec![0, 1])],
                    "{context}"
                );
                assert_eq!(lacks(&report), (false, false), "{context}");
            }
        }
    }
}

/// Every label of a sheet stands at its own contrast: there is no count of
/// grounds past which one is left out.
#[test]
fn eight_labels_on_eight_grounds_are_eight_copies() {
    let labels: Vec<Label<'_>> = [WHITE]
        .into_iter()
        .chain(GROUNDS.into_iter().skip(1))
        .map(|ground| label(ONE, ground))
        .collect();
    let sheet = sheet(WHITE, 2, 5, &labels);
    for profile in [ScanProfile::Fast, ScanProfile::Full] {
        let report = scan(&sheet, &profile, None);
        assert_eq!(
            counted(&report, &sheet),
            [(ONE, (0..8).collect())],
            "{profile:?}"
        );
        assert_eq!(lacks(&report), (false, false), "{profile:?}");
        // each says the colours of its own label
        let mut grounds: Vec<String> = report.detections[0]
            .occurrences
            .iter()
            .map(|copy| format!("{:?}", copy.surface.as_ref().unwrap()))
            .collect();
        grounds.sort();
        grounds.dedup();
        assert_eq!(grounds.len(), 8, "{profile:?}");
    }
}

#[test]
fn a_light_code_on_a_label_lighter_than_a_dark_paper_is_counted() {
    for ground in [GREEN, [0x80; 3], [0x90; 3]] {
        let light = |ground| Label {
            text: ONE,
            ground,
            ink: WHITE,
        };
        let sheet = sheet(NIGHT, 2, 6, &[light(NIGHT), light(ground)]);
        for profile in [ScanProfile::Fast, ScanProfile::Full] {
            let report = scan(&sheet, &profile, None);
            let context = format!("{ground:?}, {profile:?}");
            assert_eq!(counted(&report, &sheet), [(ONE, vec![0, 1])], "{context}");
            assert_eq!(lacks(&report), (false, false), "{context}");
        }
        // one that is read nowhere else is said to be light
        let mut labels = [light(NIGHT), light(ground)];
        labels[1].text = OTHER;
        let report = scan(&self::sheet(NIGHT, 2, 6, &labels), &ScanProfile::Fast, None);
        let read = report.detections.iter();
        let read = read.map(|own| (own.content.text.as_str(), own.meta.inverted));
        let other = read.filter(|own| own.0 == OTHER).collect::<Vec<_>>();
        assert_eq!(other, [(OTHER, Some(true))], "{ground:?}");
    }
}

/// Codes that differ by one character are two contents, whatever they lie on,
/// and the one on the darker label is no less found than a copy.
#[test]
fn another_code_on_a_darker_label_stays_another_code() {
    for (module, version) in [(4, 2), (8, 2), (5, 5)] {
        let labels = [
            label(ONE, WHITE),
            label(OTHER, GREEN),
            label(ONE, GREEN),
            label(OTHER, WHITE),
        ];
        let sheet = sheet(WHITE, version, module, &labels);
        for profile in [ScanProfile::Fast, ScanProfile::Full] {
            let report = scan(&sheet, &profile, None);
            let want = [(ONE, vec![0, 2]), (OTHER, vec![1, 3])];
            assert_eq!(counted(&report, &sheet), want, "{module} px, {profile:?}");
        }
    }
}

/// A camera's scan leaves such a label to its next picture, and says that its
/// count can be short. It says nothing of the kind of a page that it read whole.
#[test]
fn a_camera_says_that_it_can_lack_a_copy() {
    for (ground, is_short) in [(GREEN, true), (WHITE, false)] {
        let sheet = sheet(WHITE, 2, 6, &[label(ONE, WHITE), label(ONE, ground)]);
        let report = scan(&sheet, &ScanProfile::Frame, None);
        let copies = if is_short { vec![0] } else { vec![0, 1] };
        assert_eq!(counted(&report, &sheet), [(ONE, copies)]);
        assert_eq!(lacks(&report), (is_short, false), "{ground:?}");
        let passes: u32 = report
            .trace
            .stages
            .iter()
            .map(|stage| stage.transforms_tried)
            .sum();
        assert!(passes <= 2, "no pass more than before");
    }
}
