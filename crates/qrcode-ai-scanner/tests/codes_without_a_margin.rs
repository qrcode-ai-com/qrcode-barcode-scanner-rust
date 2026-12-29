//! QR Codes printed to the edge of a dark ground, with no light margin
//! (07-pipeline, the QR grid search): the dark rings of their three finder
//! patterns are part of the ground, and what is whole of each is the light ring
//! inside.
//!
//! The symbols are encoded by the `qrcode` crate and drawn here in gray, so the
//! truth is independent of the readers. No scan has a limit of time.

#![cfg(feature = "engine-qr-grid")]
#![allow(
    clippy::unwrap_used,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss
)]

use qrcode::{Color, EcLevel, QrCode, Version};
use qrcode_barcode_scanner::{Hint, ImageInput, ScanProfile, ScanReport, Scanner, ScoreDepth};

const TEXT: &str = "https://qrcode-ai.com";
/// Pixels of the ground around a code.
const GROUND: f64 = 40.0;

/// A gray picture, `width` pixels wide.
struct Picture {
    gray: Vec<u8>,
    width: usize,
    /// The outer corners of its code, from the first one on.
    code: [(f64, f64); 4],
}

/// What is drawn: a code of `version`, `module` pixels a module, turned by
/// `degrees`, in the grays of its ink, its paper and the ground around it.
#[derive(Clone, Copy, Debug)]
struct Print {
    version: i16,
    module: f64,
    degrees: f64,
    /// Modules of paper around the code.
    margin: f64,
    ink: u8,
    paper: u8,
    ground: u8,
}

const PRINT: Print = Print {
    version: 3,
    module: 6.0,
    degrees: 0.0,
    margin: 0.0,
    ink: 0,
    paper: 255,
    ground: 0,
};

/// The picture of `print`, each pixel the mean of the sixteen places in it.
fn picture(print: Print) -> Picture {
    let version = Version::Normal(print.version);
    let code = QrCode::with_version(TEXT, version, EcLevel::L).unwrap();
    let modules = code.width() as f64;
    let half = modules * print.module / 2.0;
    let side = (2.0 * (half * std::f64::consts::SQRT_2 + print.margin * print.module + GROUND))
        .ceil() as usize;
    let (sin, cos) = print.degrees.to_radians().sin_cos();
    let middle = side as f64 / 2.0;
    let gray_at = |x: f64, y: f64| {
        let (x, y) = (x - middle, y - middle);
        let (u, v) = (
            (x * cos + y * sin) / print.module + modules / 2.0,
            (y * cos - x * sin) / print.module + modules / 2.0,
        );
        let inside = |at: f64, more: f64| at >= -more && at < modules + more;
        if inside(u, 0.0) && inside(v, 0.0) {
            match code[(u as usize, v as usize)] {
                Color::Dark => print.ink,
                Color::Light => print.paper,
            }
        } else if inside(u, print.margin) && inside(v, print.margin) {
            print.paper
        } else {
            print.ground
        }
    };
    let gray = (0..side * side)
        .map(|at| {
            let (x, y) = ((at % side) as f64, (at / side) as f64);
            let places = (0..16).map(|k| {
                let (dx, dy) = (f64::from(k % 4), f64::from(k / 4));
                u32::from(gray_at(x + dx / 4.0 + 0.125, y + dy / 4.0 + 0.125))
            });
            (places.sum::<u32>() / 16) as u8
        })
        .collect();
    let code = [(-half, -half), (half, -half), (half, half), (-half, half)]
        .map(|(x, y)| (middle + x * cos - y * sin, middle + x * sin + y * cos));
    Picture {
        gray,
        width: side,
        code,
    }
}

fn scan(picture: &Picture, profile: &ScanProfile) -> ScanReport {
    let mut config = profile.clone().config();
    config.budget_ms = None;
    config.score_depth = ScoreDepth::Off;
    let (width, height) = (picture.width, picture.gray.len() / picture.width);
    Scanner::builder()
        .profile(ScanProfile::Custom(config))
        .build()
        .scan(ImageInput::luma8(
            &picture.gray,
            width as u32,
            height as u32,
        ))
        .unwrap()
}

fn texts(report: &ScanReport) -> Vec<&str> {
    let texts = report.detections.iter();
    texts.map(|read| read.content.text.as_str()).collect()
}

const PROFILES: [ScanProfile; 3] = [ScanProfile::Frame, ScanProfile::Fast, ScanProfile::Full];

/// How far the worst corner of the one copy of the one code of `report` lies
/// from where it is drawn, in pixels.
fn off(report: &ScanReport, picture: &Picture) -> f64 {
    let [copy] = &report.detections[0].occurrences[..] else {
        panic!("one copy: {:?}", report.detections[0].occurrences);
    };
    let far = copy.geometry.points.iter().zip(picture.code);
    far.map(|(at, (x, y))| (f64::from(at.x) - x).hypot(f64::from(at.y) - y))
        .fold(0.0, f64::max)
}

/// Every profile reads the code of `print`, alone, where it is drawn.
#[track_caller]
fn is_read(print: Print) {
    let picture = picture(print);
    for profile in &PROFILES {
        let report = scan(&picture, profile);
        assert_eq!(texts(&report), [TEXT], "{print:?} {profile:?}");
        let off = off(&report, &picture) / print.module;
        assert!(off < 0.5, "{print:?} {profile:?}: {off} modules away");
    }
}

#[test]
fn a_code_on_a_black_ground_is_read() {
    for version in [2, 3, 7] {
        for module in [3.0, 6.0, 12.0] {
            is_read(Print {
                version,
                module,
                ..PRINT
            });
        }
    }
}

#[test]
fn a_turned_code_on_a_black_ground_is_read() {
    for degrees in [-40.0, -25.0, -10.0, 5.0, 15.0, 30.0, 45.0] {
        for module in [4.0, 9.0] {
            is_read(Print {
                module,
                degrees,
                ..PRINT
            });
        }
    }
}

/// The ground is lighter than the ink of the code, and the paper is not white.
#[test]
fn a_code_on_a_dark_gray_ground_is_read() {
    for (ground, paper) in [(20, 255), (45, 230), (70, 255), (90, 255)] {
        for degrees in [0.0, 20.0] {
            is_read(Print {
                degrees,
                paper,
                ground,
                ..PRINT
            });
        }
    }
}

/// The score says how a code reads without the look at its light rings, and what
/// to do about it: another reader may not have such a look.
#[test]
fn a_code_without_a_margin_scores_low_and_says_why() {
    let scored = |print: Print| {
        let Picture { gray, width, .. } = picture(print);
        let side = width as u32;
        let scanner = Scanner::builder().profile(ScanProfile::Fast).build();
        let report = scanner.scan(ImageInput::luma8(&gray, side, side)).unwrap();
        assert_eq!(texts(&report), [TEXT], "{print:?}");
        let score = report.score.unwrap();
        let is_clear = score.structural.unwrap().quiet_zone_ok;
        (score.value, is_clear, report.hints)
    };
    for ground in [0, 45, 70] {
        let (value, is_clear, hints) = scored(Print { ground, ..PRINT });
        assert!(value < 50 && !is_clear, "{ground}: {value}");
        assert!(
            hints.contains(&Hint::RestoreQuietZone),
            "{ground}: {hints:?}"
        );
        let with = Print {
            margin: 4.0,
            ground,
            ..PRINT
        };
        let (value, is_clear, hints) = scored(with);
        assert!(value > 80 && is_clear, "{ground}, in its margin: {value}");
        assert_eq!(hints, [], "{ground}, in its margin");
    }
}

/// A ground that covers one half of the picture: the patterns on the other half
/// stand on paper, and are whole.
#[test]
fn a_code_half_on_a_dark_ground_is_read() {
    let on_paper = picture(Print {
        ground: 255,
        ..PRINT
    });
    let on_black = picture(PRINT);
    let width = on_paper.width;
    for dark_side in [0, 1] {
        let mut half = picture(PRINT);
        for (at, gray) in half.gray.iter_mut().enumerate() {
            let is_dark = usize::from(at % width >= width / 2) == dark_side;
            *gray = if is_dark { &on_black } else { &on_paper }.gray[at];
        }
        for profile in &PROFILES {
            let report = scan(&half, profile);
            assert_eq!(texts(&report), [TEXT], "{dark_side} {profile:?}");
        }
    }
}

/// Three light rings around a stone, as those of a code, and a grid that is
/// none between them: nothing is read, and a code beside them is.
#[test]
fn light_rings_of_no_code_give_nothing() {
    let code = picture(PRINT);
    let (width, height) = (code.width, code.gray.len() / code.width);
    let mut rings = vec![0_u8; width * height];
    for (at, gray) in rings.iter_mut().enumerate() {
        let (x, y) = (at % width, at / width);
        for (left, top) in [(60, 60), (180, 60), (60, 180)] {
            let ring = |at: usize, from: usize| (at / 6).abs_diff(from / 6 + 2);
            let from = ring(x, left).max(ring(y, top));
            if x >= left && y >= top && from == 2 {
                *gray = 255;
            }
        }
        if x > 100 && y > 100 && (x / 6 + y / 6 * 3) % 5 < 2 {
            *gray = 255;
        }
    }
    let both: Vec<u8> = (0..height)
        .flat_map(|y| {
            [
                &rings[y * width..][..width],
                &code.gray[y * width..][..width],
            ]
            .concat()
        })
        .collect();
    let alone = Picture {
        gray: rings,
        ..picture(PRINT)
    };
    let both = Picture {
        gray: both,
        width: 2 * width,
        code: code.code,
    };
    for profile in &PROFILES {
        assert_eq!(texts(&scan(&alone, profile)), [""; 0], "{profile:?}");
        assert_eq!(texts(&scan(&both, profile)), [TEXT], "{profile:?}");
    }
}

/// Light letters stand around a code, a thousand of them, each a ring around a
/// stone as those of the code are: its patterns are larger, and tried first.
#[test]
fn a_code_among_light_letters_is_read() {
    let mut page = picture(PRINT);
    let (code, side) = (page.width, 700);
    let from = side - code;
    let mut gray = vec![0_u8; side * side];
    for (at, gray) in gray.iter_mut().enumerate() {
        let (x, y) = (at % side, at / side);
        let ring = |at: usize| (at % 20 / 2).abs_diff(3);
        *gray = if x >= from && y >= from {
            page.gray[(y - from) * code + x - from]
        } else {
            255 * u8::from(ring(x).max(ring(y)) == 2)
        };
    }
    page = Picture {
        gray,
        width: side,
        ..page
    };
    for profile in &PROFILES {
        assert_eq!(texts(&scan(&page, profile)), [TEXT], "{profile:?}");
    }
}
