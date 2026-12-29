//! Where a QR Code lies in a large picture (spec/01 § Occurrences): its outline
//! is laid on the picture, whatever smaller image it was read in.
//!
//! The truth is what the pages are drawn from: the squares of the `qrcode`
//! crate, on corners that are no whole pixels.

#![cfg(feature = "engine-rxing")]
#![allow(
    clippy::unwrap_used,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::many_single_char_names
)]

use qrcode::{Color, EcLevel, QrCode, Version};
use qrcode_barcode_scanner::{
    Detection, GeometryKind, ImageInput, ScanConfig, ScanProfile, ScanReport, Scanner,
};

/// A symbol on a page.
struct Drawn {
    /// Its first corner.
    from: (f64, f64),
    /// One square to its right, and one down, in pixels.
    right: (f64, f64),
    down: (f64, f64),
    size: usize,
    dark: Vec<bool>,
}

impl Drawn {
    fn new(text: &str, version: i16, from: (f64, f64), right: (f64, f64)) -> Self {
        let code = QrCode::with_version(text, Version::Normal(version), EcLevel::M).unwrap();
        Self {
            from,
            right,
            down: (-right.1, right.0),
            size: code.width(),
            dark: code.to_colors().iter().map(|c| *c == Color::Dark).collect(),
        }
    }

    fn at(&self, u: f64, v: f64) -> (f64, f64) {
        (
            self.from.0 + u * self.right.0 + v * self.down.0,
            self.from.1 + u * self.right.1 + v * self.down.1,
        )
    }

    fn corners(&self) -> [(f64, f64); 4] {
        let far = self.size as f64;
        [(0.0, 0.0), (far, 0.0), (far, far), (0.0, far)].map(|(u, v)| self.at(u, v))
    }

    /// The pixels of one of its squares.
    fn pitch(&self) -> f64 {
        self.right.0.hypot(self.right.1)
    }

    /// Inks the page where its squares are dark: a part of a pixel in sixteen
    /// where they end inside it.
    fn onto(&self, page: &mut image::GrayImage) {
        let corners = self.corners();
        let least = |of: fn(&(f64, f64)) -> f64| corners.iter().map(of).fold(f64::MAX, f64::min);
        let most = |of: fn(&(f64, f64)) -> f64| corners.iter().map(of).fold(0.0, f64::max);
        let long = self.pitch() * self.pitch();
        for y in least(|p| p.1) as u32..=most(|p| p.1) as u32 {
            for x in least(|p| p.0) as u32..=most(|p| p.0) as u32 {
                let mut inked = 0;
                for part in 0..16 {
                    let (i, j) = (f64::from(part % 4), f64::from(part / 4));
                    let x = f64::from(x) + (i + 0.5) / 4.0 - self.from.0;
                    let y = f64::from(y) + (j + 0.5) / 4.0 - self.from.1;
                    let u = (x * self.right.0 + y * self.right.1) / long;
                    let v = (x * self.down.0 + y * self.down.1) / long;
                    let inside = 0.0..self.size as f64;
                    if inside.contains(&u) && inside.contains(&v) {
                        inked += u32::from(self.dark[v as usize * self.size + u as usize]);
                    }
                }
                let grey = &mut page.get_pixel_mut(x, y).0[0];
                *grey -= (inked * 14) as u8;
            }
        }
    }
}

fn page(width: u32, height: u32, codes: &[Drawn]) -> image::GrayImage {
    let mut page = image::GrayImage::from_pixel(width, height, image::Luma([250]));
    for code in codes {
        code.onto(&mut page);
    }
    page
}

fn scan(page: &image::GrayImage, profile: &ScanProfile) -> ScanReport {
    let mut config: ScanConfig = profile.clone().config();
    config.budget_ms = None;
    Scanner::builder()
        .profile(ScanProfile::Custom(config))
        .build()
        .scan(ImageInput::luma8(
            page.as_raw(),
            page.width(),
            page.height(),
        ))
        .unwrap()
}

/// How far the worst corner of the one copy is from where it is drawn, in
/// squares.
fn worst(detection: &Detection, drawn: &Drawn) -> f64 {
    let [copy] = &detection.occurrences[..] else {
        panic!("one copy: {:?}", detection.occurrences);
    };
    assert_eq!(copy.geometry.kind, GeometryKind::Quad);
    let points = copy.geometry.points.iter();
    let far = points.zip(drawn.corners()).map(|(p, corner)| {
        let (x, y) = (f64::from(p.x) - corner.0, f64::from(p.y) - corner.1);
        x.hypot(y) / drawn.pitch()
    });
    far.fold(0.0, f64::max)
}

const PROFILES: [ScanProfile; 3] = [ScanProfile::Full, ScanProfile::Fast, ScanProfile::Frame];

/// Read in the small copy of the picture, where a square is one pixel wide or
/// two, a code is placed in the picture itself.
#[test]
fn a_code_read_in_a_small_copy_lies_where_the_picture_shows_it() {
    let codes = [
        Drawn::new(
            "https://qrcode-ai.com/a",
            4,
            (813.62, 868.65),
            (8.167, 0.004),
        ),
        Drawn::new(
            "https://qrcode-ai.com/b",
            4,
            (1_083.3, 1_138.4),
            (-8.16, 0.02),
        ),
        Drawn::new("https://qrcode-ai.com/c", 7, (762.1, 610.3), (10.35, 9.73)),
        Drawn::new("https://qrcode-ai.com/d", 2, (1_500.4, 700.7), (3.1, 9.2)),
    ];
    for drawn in codes {
        let page = page(3_400, 3_400, std::slice::from_ref(&drawn));
        for profile in PROFILES {
            let report = scan(&page, &profile);
            let [detection] = &report.detections[..] else {
                panic!("{profile:?}: {:?}", report.detections);
            };
            let far = worst(detection, &drawn);
            assert!(far < 0.05, "{profile:?}: {far} squares off");
        }
    }
}

/// A corner on a whole pixel is placed on it, whatever image the code was read
/// in, and so it is in a picture made half as large: a corner in the middle of
/// a pixel is placed there.
#[test]
fn a_code_on_whole_pixels_is_placed_on_whole_pixels() {
    let text = "https://qrcode-ai.com/whole";
    let drawn = Drawn::new(text, 3, (1_201.0, 822.0), (8.0, 0.0));
    let large = page(2_900, 2_100, std::slice::from_ref(&drawn));
    let half = image::GrayImage::from_fn(1_450, 1_050, |x, y| {
        let four = [(0, 0), (1, 0), (0, 1), (1, 1)];
        let of = |(i, j)| u32::from(large.get_pixel(2 * x + i, 2 * y + j).0[0]);
        image::Luma([(four.map(of).iter().sum::<u32>() / 4) as u8])
    });
    for (page, part) in [(&large, 1.0), (&half, 0.5)] {
        for profile in PROFILES {
            let report = scan(page, &profile);
            let points = report.detections[0].occurrences[0].geometry.points.iter();
            let placed: Vec<(f64, f64)> =
                points.map(|p| (f64::from(p.x), f64::from(p.y))).collect();
            let corners = drawn.corners().map(|(x, y)| (x * part, y * part));
            assert_eq!(placed, corners, "{profile:?} at {part}");
        }
    }
}

/// Four copies of one code, each at its own angle: each has its own outline.
#[test]
fn each_copy_of_a_code_has_its_own_outline() {
    let text = "https://qrcode-ai.com/copies";
    let copies = [
        ((300.3, 260.6), (9.0, 0.0)),
        ((1_900.2, 300.1), (8.2, 3.1)),
        ((700.7, 1_500.4), (6.4, 6.6)),
        ((2_300.8, 1_600.9), (-2.0, 9.5)),
    ];
    let drawn = copies.map(|(from, right)| Drawn::new(text, 3, from, right));
    let page = page(3_000, 2_400, &drawn);
    let report = scan(&page, &ScanProfile::Full);
    let [detection] = &report.detections[..] else {
        panic!("{:?}", report.detections);
    };
    assert_eq!(detection.occurrences.len(), 4);
    for drawn in &drawn {
        let nearest = detection.occurrences.iter().map(|copy| {
            let points = copy.geometry.points.iter().zip(drawn.corners());
            let far = points.map(|(p, corner)| {
                (f64::from(p.x) - corner.0).hypot(f64::from(p.y) - corner.1) / drawn.pitch()
            });
            far.fold(0.0, f64::max)
        });
        let nearest = nearest.fold(f64::MAX, f64::min);
        assert!(nearest < 0.05, "{nearest} squares off");
    }
}
