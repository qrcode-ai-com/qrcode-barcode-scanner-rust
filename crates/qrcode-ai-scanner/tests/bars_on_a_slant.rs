//! Barcodes laid on a slant: turned so far that no row and no column of the
//! picture crosses every bar (spec/07 property 13). Public API only. Every
//! symbol is drawn here, synthetic.

#![cfg(feature = "engine-rxing")]
#![allow(
    clippy::unwrap_used,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss
)]

use qrcode_barcode_scanner::{
    Detection, GeometryKind, ImageInput, ScanProfile, Scanner, ScoreDepth, Symbology,
};

/// A symbol: its number, and the widths of its bars and spaces in modules, one
/// digit each, from its first bar.
type Symbol = (Symbology, &'static str, &'static str);

const EAN13: Symbol = (
    Symbology::Ean13,
    "9506000134352",
    "11112311123411132111123321111111222114111132141112312122111",
);
const EAN8: Symbol = (
    Symbology::Ean8,
    "95060019",
    "1113112123132111114111113211321122213112111",
);
const UPC_A: Symbol = (
    Symbology::UpcA,
    "614141123452",
    "11111142221113222211132222111111222121221411113212312122111",
);
const UPC_E: Symbol = (
    Symbology::UpcE,
    "01234565",
    "111122221221411231113211114111111",
);
const CODE_128: Symbol = (
    Symbology::Code128,
    "ON A SLANT",
    "2112141331211133212122221113232122222131131321311113231133212133113112222331112",
);
const ITF: Symbol = (
    Symbology::Itf,
    "09506000134352",
    "11111113313311311133131111313313111111333311331311113113133111313113311113311",
);
const SYMBOLS: [Symbol; 6] = [EAN13, EAN8, UPC_A, UPC_E, CODE_128, ITF];

/// A light picture, one byte a pixel.
struct Picture {
    data: Vec<u8>,
    width: usize,
    height: usize,
}

impl Picture {
    fn light(width: usize, height: usize) -> Self {
        let data = vec![255; width * height];
        Self {
            data,
            width,
            height,
        }
    }

    /// Draws `ink`, which says where there is some, in modules of `module`
    /// pixels around `middle`, turned `degrees` clockwise: each pixel is the mean
    /// of nine samples.
    fn draw(
        &mut self,
        middle: (f64, f64),
        module: f64,
        degrees: f64,
        ink: impl Fn(f64, f64) -> bool,
    ) {
        let (sin, cos) = degrees.to_radians().sin_cos();
        for (at, pixel) in self.data.iter_mut().enumerate() {
            let (x, y) = ((at % self.width) as f64, (at / self.width) as f64);
            let inked = (0..9).filter(|sample| {
                let x = (x + (f64::from(sample % 3) + 0.5) / 3.0 - middle.0) / module;
                let y = (y + (f64::from(sample / 3) + 0.5) / 3.0 - middle.1) / module;
                ink(x * cos + y * sin, y * cos - x * sin)
            });
            *pixel -= (inked.count() * 215 / 9) as u8;
        }
    }

    /// Draws `symbol` around `middle`, its bars `tall` modules high.
    fn symbol(&mut self, symbol: Symbol, middle: (f64, f64), tall: f64, module: f64, degrees: f64) {
        self.widths(symbol.2, middle, tall, module, degrees);
    }

    /// Draws the symbol whose bars and spaces have these `widths`.
    fn widths(&mut self, widths: &str, middle: (f64, f64), tall: f64, module: f64, degrees: f64) {
        let bars = bars(widths);
        let half = bars.len() as f64 / 2.0;
        self.draw(middle, module, degrees, |u, v| {
            let at = (u + half).floor();
            v.abs() <= tall / 2.0 && at >= 0.0 && bars.get(at as usize) == Some(&true)
        });
    }

    /// Draws the QR Code of `text` around `middle`.
    fn qr_code(&mut self, text: &str, middle: (f64, f64), module: f64, degrees: f64) {
        let code = qrcode::QrCode::with_error_correction_level(text, qrcode::EcLevel::M).unwrap();
        let (side, modules) = (code.width(), code.to_colors());
        let half = side as f64 / 2.0;
        self.draw(middle, module, degrees, |u, v| {
            let (x, y) = ((u + half).floor(), (v + half).floor());
            let inside = |at: f64| at >= 0.0 && at < side as f64;
            inside(x) && inside(y) && modules[y as usize * side + x as usize] == qrcode::Color::Dark
        });
    }

    /// `picture` over white, and a light band of 420 pixels at its right.
    fn with_a_band(picture: &image::RgbaImage) -> Self {
        let (width, height) = (picture.width() + 420, picture.height().max(420));
        let mut page = image::RgbaImage::from_pixel(width, height, image::Rgba([255; 4]));
        image::imageops::overlay(&mut page, picture, 0, 0);
        Self {
            data: image::DynamicImage::ImageRgba8(page).to_luma8().into_raw(),
            width: width as usize,
            height: height as usize,
        }
    }

    fn scan(&self, profile: ScanProfile) -> Vec<Detection> {
        let mut config = profile.config();
        config.budget_ms = None;
        config.score_depth = ScoreDepth::Off;
        let scanner = Scanner::builder().profile(ScanProfile::Custom(config));
        let input = ImageInput::luma8(&self.data, self.width as u32, self.height as u32);
        scanner.build().scan(input).unwrap().detections
    }

    fn read(&self, profile: ScanProfile) -> Vec<(Symbology, String)> {
        let read = self.scan(profile).into_iter();
        read.map(|one| (one.symbology, one.content.text)).collect()
    }
}

/// The modules of a symbol: `true` in a bar.
fn bars(widths: &str) -> Vec<bool> {
    let widths = widths
        .bytes()
        .zip([true, false].into_iter().cycle())
        .map(|(width, dark)| (usize::from(width - b'0'), dark));
    widths
        .flat_map(|(width, dark)| std::iter::repeat_n(dark, width))
        .collect()
}

/// `symbol` alone in its picture, ten modules of light around it.
fn alone(symbol: Symbol, tall: f64, module: f64, degrees: f64) -> Picture {
    alone_with(symbol.2, tall, module, degrees)
}

/// The same for the symbol whose bars and spaces have these `widths`.
fn alone_with(widths: &str, tall: f64, module: f64, degrees: f64) -> Picture {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let long = bars(widths).len() as f64 + 20.0;
    let high = tall + 20.0;
    let side = |along: f64, across: f64| {
        (module * (long * along.abs() + high * across.abs())).ceil() as usize
    };
    let mut picture = Picture::light(side(cos, sin), side(sin, cos));
    let middle = (picture.width as f64 / 2.0, picture.height as f64 / 2.0);
    picture.widths(widths, middle, tall, module, degrees);
    picture
}

fn own((symbology, text, _): Symbol) -> (Symbology, String) {
    (symbology, text.to_owned())
}

/// Every angle, the higher and the lower bars, a picture of a camera and a
/// picture on file: one number, the one drawn, and one copy of it.
#[test]
fn a_barcode_reads_at_every_angle() {
    for symbol in SYMBOLS {
        for tall in [20.0, 40.0, 69.0] {
            for degrees in (0..180).step_by(15) {
                let picture = alone(symbol, tall, 3.0, f64::from(degrees));
                for profile in [ScanProfile::Frame, ScanProfile::Fast] {
                    let case = format!("{} {tall} {degrees} {profile:?}", symbol.1);
                    let read = picture.scan(profile);
                    let texts: Vec<_> = read
                        .iter()
                        .map(|one| (one.symbology, one.content.text.clone()))
                        .collect();
                    assert_eq!(texts, [own(symbol)], "{case}");
                    assert_eq!(read[0].occurrences.len(), 1, "{case}");
                }
            }
        }
    }
}

/// A row that leaves turned bars by their side can read the first digits of an
/// ITF, or the last: the number is the whole one or none.
#[test]
fn an_itf_on_a_slant_is_not_cut_short() {
    let mut others = Vec::new();
    for module in [2.0, 3.0, 4.0] {
        for tall in [40.0, 69.0] {
            for degrees in (5..90).step_by(5) {
                let picture = alone(ITF, tall, module, f64::from(degrees));
                let read = picture.read(ScanProfile::Frame);
                if read != [own(ITF)] {
                    others.push((module, tall, degrees, read));
                }
            }
        }
    }
    assert_eq!(others, []);
}

/// The same with bars higher than the symbol is long, where the row that reads a
/// part of it can lie further from the line of the whole than that one is long.
#[test]
fn an_itf_of_high_bars_is_not_cut_short() {
    let mut others = Vec::new();
    for (digits, degrees) in [
        ("41000012", &[26.0, 29.0, 32.0, 38.0][..]),
        ("09506000134352", &[29.0, 41.0, 50.0]),
        ("09506000134352781946", &[35.0, 65.0]),
    ] {
        let widths = itf(digits);
        let tall = 1.2 * bars(&widths).len() as f64;
        for &degrees in degrees {
            let picture = alone_with(&widths, tall, 3.0, degrees);
            for profile in [ScanProfile::Frame, ScanProfile::Fast] {
                let read = picture.read(profile);
                if read != [(Symbology::Itf, digits.to_owned())] {
                    others.push((digits, degrees, read));
                }
            }
        }
    }
    assert_eq!(others, []);
}

/// The row that reads a part of an ITF crosses the line of the whole one: the
/// part goes, and takes nothing with it.
#[test]
fn a_part_of_an_itf_does_not_take_the_whole_one_away() {
    for (digits, tall, module, degrees) in [
        ("41000012", 0.9, 2.0, 47.0),
        ("09506000134352", 1.0, 3.0, 59.0),
    ] {
        let widths = itf(digits);
        let tall = tall * bars(&widths).len() as f64;
        let picture = alone_with(&widths, tall, module, degrees);
        for profile in [ScanProfile::Frame, ScanProfile::Fast] {
            let whole = [(Symbology::Itf, digits.to_owned())];
            assert_eq!(picture.read(profile), whole, "{digits}");
        }
    }
}

/// Two labels of a pack, the short one under the long one and its digits below
/// the same digits: each is a symbol of its own.
#[test]
fn a_short_itf_under_a_long_one_is_read_too() {
    let (long, module, tall) = (itf(ITF.1), 3.0, 30.0);
    let half = bars(&long).len() as f64 / 2.0;
    for (digits, end) in [("134352", 1.0), ("00134352", 1.0), ("095060", -1.0)] {
        let short = itf(digits);
        let across = end * (half - bars(&short).len() as f64 / 2.0);
        for gap in [15.0, 40.0] {
            for degrees in [0.0, 90.0] {
                let mut picture = Picture::light(700, 700);
                for (widths, x, y) in [(&long, 0.0, -1.0), (&short, across, 1.0)] {
                    let (x, y) = (x * module, y * (tall + gap) / 2.0 * module);
                    let (x, y) = if degrees == 0.0 { (x, y) } else { (-y, x) };
                    picture.widths(widths, (350.0 + x, 350.0 + y), tall, module, degrees);
                }
                for profile in [ScanProfile::Frame, ScanProfile::Fast, ScanProfile::Full] {
                    let mut read = picture.read(profile);
                    read.sort_by_key(|own| std::cmp::Reverse(own.1.len()));
                    let both = [own(ITF), (Symbology::Itf, digits.to_owned())];
                    assert_eq!(read, both, "{digits} {gap} {degrees}");
                }
            }
        }
    }
}

/// The place given is in the pixels of the picture: the line runs from the first
/// bar to the last one.
#[test]
fn the_place_is_that_of_the_picture() {
    let (module, tall) = (3.0, 30.0);
    for degrees in [35.0_f64, 50.0, 130.0] {
        let mut picture = Picture::light(900, 700);
        picture.symbol(EAN13, (520.0, 300.0), tall, module, degrees);
        let read = picture.scan(ScanProfile::Fast);
        assert_eq!(read.len(), 1, "{degrees}");
        let geometry = &read[0].occurrences[0].geometry;
        assert_eq!(geometry.kind, GeometryKind::Segment, "{degrees}");
        let (sin, cos) = degrees.to_radians().sin_cos();
        let mut along: Vec<f64> = geometry
            .points
            .iter()
            .map(|p| {
                let (x, y) = (f64::from(p.x) - 520.0, f64::from(p.y) - 300.0);
                let across = (y * cos - x * sin) / module;
                assert!(across.abs() <= tall / 2.0, "{degrees}: {across}");
                (x * cos + y * sin) / module
            })
            .collect();
        along.sort_by(f64::total_cmp);
        // from the middle of a guard to that of the other
        for (own, end) in along.iter().zip([-46.0, 46.0]) {
            assert!((own - end).abs() < 2.5, "{degrees}: {along:?}");
        }
    }
}

/// Beside a code that was read, `fast` and `full` look for a barcode on a slant.
/// `frame` answers with what it sees first.
#[test]
fn a_barcode_on_a_slant_is_read_beside_another_code() {
    let mut picture = Picture::light(1000, 600);
    picture.qr_code("beside", (220.0, 300.0), 12.0, 0.0);
    picture.symbol(EAN8, (700.0, 300.0), 30.0, 3.0, 45.0);
    let qr = (Symbology::QrCode, "beside".to_owned());
    for profile in [ScanProfile::Fast, ScanProfile::Full] {
        let read = picture.read(profile.clone());
        assert_eq!(read, [qr.clone(), own(EAN8)], "{profile:?}");
    }
    assert_eq!(picture.read(ScanProfile::Frame), [qr]);
}

/// A barcode on a slant ends no walk. With one on a light band beside it, each of
/// these pictures gives the code that it gives alone, which a stage after the
/// direct one reads, or a look after them all.
#[test]
#[cfg(feature = "engine-qr-grid")]
fn a_barcode_on_a_slant_hides_no_code_that_is_read_later() {
    let all = [ScanProfile::Frame, ScanProfile::Fast, ScanProfile::Full];
    for (name, profiles) in [
        ("degraded/logo-occluded-rescue.png", &all[..]),
        ("artistic/OK_1069ms_85_8b6a54b3.png", &all[2..]),
        ("artistic/blob-style-monkey-logo.webp", &all[2..]),
    ] {
        let path = format!("{}/../../fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
        let picture = image::open(path).unwrap().to_rgba8();
        let mut picture = Picture::with_a_band(&picture);
        let mut read: Vec<_> = profiles
            .iter()
            .map(|own| picture.read(own.clone()))
            .collect();
        let middle = (picture.width as f64 - 210.0, picture.height as f64 / 2.0);
        picture.symbol(EAN13, middle, 30.0, 3.0, 45.0);
        for (alone, profile) in read.iter_mut().zip(profiles) {
            assert_eq!(alone.len(), 1, "{name} {profile:?}");
            alone.push(own(EAN13));
            assert_eq!(picture.read(profile.clone()), *alone, "{name} {profile:?}");
        }
    }
}

/// Nor does it keep a transparent picture from being read over the opposite
/// background: this one is light, so over black first, where its QR Code cannot
/// be seen and its label can.
#[test]
fn a_barcode_on_a_slant_leaves_the_opposite_background_to_be_read() {
    let mut label = Picture::light(400, 400);
    label.symbol(EAN13, (200.0, 200.0), 30.0, 3.0, 45.0);
    let mut code = Picture::light(400, 400);
    code.qr_code("over white", (200.0, 200.0), 8.0, 0.0);
    let rows = label.data.chunks(400).zip(code.data.chunks(400));
    let pixels = rows.flat_map(|(label, code)| {
        let label = label.iter().map(|&light| [light, light, light, 255]);
        let code = code.iter().map(|&light| [0, 0, 0, 255 - light]);
        label.chain(code)
    });
    let pixels: Vec<u8> = pixels.flatten().collect();
    for profile in [ScanProfile::Frame, ScanProfile::Fast, ScanProfile::Full] {
        let mut config = profile.clone().config();
        config.budget_ms = None;
        config.score_depth = ScoreDepth::Off;
        let scanner = Scanner::builder().profile(ScanProfile::Custom(config));
        let report = scanner
            .build()
            .scan(ImageInput::rgba8(&pixels, 800, 400))
            .unwrap();
        let read = report.detections.into_iter();
        let read: Vec<_> = read.map(|one| (one.symbology, one.content.text)).collect();
        let both = [(Symbology::QrCode, "over white".to_owned()), own(EAN13)];
        assert_eq!(read, both, "{profile:?}");
        assert!(report.alpha.unwrap().fallback_used, "{profile:?}");
    }
}

/// A QR Code past the last bar of a barcode on a slant stands in the ground kept
/// there, and not on the bars: both are read.
#[test]
fn a_code_at_the_end_of_a_barcode_on_a_slant_does_not_hide_it() {
    let (module, half) = (3.0, 47.5);
    for degrees in [30.0_f64, 45.0, 60.0] {
        let (sin, cos) = degrees.to_radians().sin_cos();
        for (gap, qr_module) in [(7.0, 2.0), (10.0, 3.0)] {
            let mut picture = Picture::light(900, 900);
            picture.symbol(EAN13, (400.0, 400.0), 30.0, module, degrees);
            let away = (half + gap) * module + 10.5 * qr_module;
            let middle = (400.0 + away * cos, 400.0 + away * sin);
            picture.qr_code("near", middle, qr_module, degrees);
            let both = [(Symbology::QrCode, "near".to_owned()), own(EAN13)];
            for profile in [ScanProfile::Fast, ScanProfile::Full] {
                assert_eq!(picture.read(profile), both, "{degrees} {gap} {qr_module}");
            }
        }
    }
}

/// A sheet of labels, each on its own slant.
#[test]
fn each_barcode_of_a_picture_reads_along_its_own_slant() {
    let mut picture = Picture::light(1200, 900);
    let labels = [
        (EAN13, (300.0, 230.0), 45.0),
        (UPC_A, (880.0, 230.0), 135.0),
        (EAN8, (300.0, 660.0), 60.0),
        (CODE_128, (840.0, 640.0), 30.0),
    ];
    for (symbol, middle, degrees) in labels {
        picture.symbol(symbol, middle, 30.0, 3.0, degrees);
    }
    for profile in [ScanProfile::Frame, ScanProfile::Fast] {
        let mut read = picture.read(profile);
        read.sort_by(|a, b| a.1.cmp(&b.1));
        let mut drawn = labels.map(|(symbol, ..)| own(symbol));
        drawn.sort_by(|a, b| a.1.cmp(&b.1));
        assert_eq!(read, drawn);
    }
}

/// A UPC-E is given once a second size says its number too, and a walk asks that
/// of four numbers at most: each place of the picture has four of its own.
#[test]
fn each_place_has_its_own_confirmations() {
    let labels = [
        ("01234565", "111122221221411231113211114111111"),
        ("04252614", "111231121221321221211142221111111"),
        ("07830976", "111213112131411321121132131111111"),
        ("06143251", "111411112221132114121221231111111"),
        ("09506000", "111211313211123111432113211111111"),
        ("03019283", "111114111232221311221223121111111"),
    ];
    let mut picture = Picture::light(1200, 800);
    for (at, (text, widths)) in labels.into_iter().enumerate() {
        let middle = ((at % 3 * 400 + 200) as f64, (at / 3 * 400 + 200) as f64);
        let symbol = (Symbology::UpcE, text, widths);
        // no bar is fine: no second size of a place confirms its read
        picture.symbol(symbol, middle, 24.0, 4.0, 45.0);
    }
    for profile in [ScanProfile::Frame, ScanProfile::Fast] {
        let mut read = picture.read(profile);
        read.sort_by(|a, b| a.1.cmp(&b.1));
        let mut drawn = labels.map(|(text, _)| (Symbology::UpcE, text.to_owned()));
        drawn.sort_by(|a, b| a.1.cmp(&b.1));
        assert_eq!(read, drawn);
    }
}

/// The last digits of an ITF are gone from the upper half of its bars, and one
/// of its bars is worn in the lower half: the rows of the upper half read its
/// first twelve digits, the others nothing. It gives no number.
#[test]
fn a_worn_itf_is_not_read_for_a_part_of_it() {
    // the second bar of the last pair of digits is the last one of the upper
    // half: it looks like the end of an ITF
    let end = 4 + 6 * 10 + 3;
    let whole: usize = ITF.2[..end]
        .bytes()
        .map(|own| usize::from(own - b'0'))
        .sum();
    let mut worn = ITF.2.to_owned();
    worn.replace_range(end + 1..end + 2, "1");
    let worn = bars(&worn);
    let half = worn.len() as f64 / 2.0;
    let mut read = Vec::new();
    for degrees in [30.0, 45.0, 60.0, 135.0] {
        let mut picture = Picture::light(700, 700);
        picture.draw((350.0, 350.0), 4.0, degrees, |u, v| {
            let at = (u + half).floor();
            let is_there = v.abs() <= 20.0 && at >= 0.0 && (v >= 0.0 || at < whole as f64);
            is_there && worn.get(at as usize) == Some(&true)
        });
        for profile in [ScanProfile::Frame, ScanProfile::Fast] {
            read.extend(picture.read(profile).into_iter().map(|own| (degrees, own)));
        }
    }
    assert_eq!(read, []);
}

/// The lower half of an EAN-13 lies between other bars, four modules of light
/// away: as many as its reader asks for, and fewer than a symbol has around it.
/// The rows of the upper half read it, and it is a part of the bars that those of
/// the lower half cross. With nine modules it is a symbol of its own.
#[test]
fn a_part_of_the_bars_is_not_read_for_another_symbol() {
    let other = "21312111321";
    let beside = bars(other).len();
    for (light, is_read) in [("4", false), ("9", true)] {
        let widths = bars(&[other, light, EAN13.2, light, other].concat());
        let own_bars = beside..widths.len() - beside;
        let half = widths.len() as f64 / 2.0;
        let mut read = Vec::new();
        for degrees in [30.0, 45.0, 60.0, 135.0] {
            let mut picture = Picture::light(900, 900);
            picture.draw((450.0, 450.0), 4.0, degrees, |u, v| {
                let at = (u + half).floor();
                let is_there = v.abs() <= 20.0 && at >= 0.0;
                is_there
                    && (v >= 0.0 || own_bars.contains(&(at as usize)))
                    && widths.get(at as usize) == Some(&true)
            });
            for profile in [ScanProfile::Frame, ScanProfile::Fast] {
                read.extend(picture.read(profile));
            }
        }
        let want = if is_read { vec![own(EAN13); 8] } else { vec![] };
        assert_eq!(read, want, "{light}");
    }
}

/// A row that leaves an ITF a little turned by its side crosses twelve digits of
/// an EAN-13 that nobody drew, then one wide bar where the last guard would be.
/// Blur closes a guard into one bar, but these bars are sharp.
#[test]
fn a_wide_bar_of_an_itf_is_no_end_of_an_ean_13() {
    for (digits, thin, wide, slant) in [
        ("19501150599300", 4, 11, 0.4),
        ("29501134193378", 4, 11, 1.2),
        ("29502180659344", 5, 14, 5.2),
        ("39503139753325", 5, 14, 8.0),
    ] {
        let bars: Vec<bool> = itf(digits)
            .bytes()
            .zip([true, false].into_iter().cycle())
            .flat_map(|(width, dark)| {
                std::iter::repeat_n(dark, if width == b'1' { thin } else { wide })
            })
            .collect();
        let half = bars.len() as f64 / 2.0;
        for degrees in [-slant, slant] {
            let mut picture = Picture::light(bars.len() + 160, 420);
            let middle = (half + 80.0, 210.0);
            picture.draw(middle, 1.0, degrees, |u, v| {
                let at = (u + half).floor();
                v.abs() <= 110.0 && at >= 0.0 && bars.get(at as usize) == Some(&true)
            });
            for profile in [ScanProfile::Fast, ScanProfile::Full] {
                let read = picture.read(profile);
                assert_eq!(read, [(Symbology::Itf, digits.to_owned())], "{degrees}");
            }
        }
    }
}

/// The bars and spaces of the ITF that holds `digits`.
fn itf(digits: &str) -> String {
    const WIDTHS: [&str; 10] = [
        "11331", "31113", "13113", "33111", "11313", "31311", "13311", "11133", "31131", "13131",
    ];
    let mut widths = String::from("1111");
    for pair in digits.as_bytes().as_chunks::<2>().0 {
        let [bars, spaces] = pair.map(|digit| WIDTHS[usize::from(digit - b'0')]);
        for (bar, space) in bars.chars().zip(spaces.chars()) {
            widths.extend([bar, space]);
        }
    }
    widths + "311"
}

#[test]
fn a_number_that_the_light_of_its_bars_denies_is_not_given() {
    // modules near the size of a pixel: what is read is the number of the symbol, or
    // nothing
    let symbol: Symbol = (
        Symbology::Code128,
        "1777507874",
        "2112321232214131112311312411121422112411122331112",
    );
    for (module, is_read) in [(1.2, false), (2.0, true)] {
        let mut picture = Picture::light(200, 160);
        picture.symbol(symbol, (100.0, 80.0), 40.0, module, 14.0);
        for profile in [ScanProfile::Frame, ScanProfile::Fast, ScanProfile::Full] {
            let read = picture.read(profile);
            let own = read.iter().filter(|read| **read == own(symbol)).count();
            assert_eq!(read.len(), own, "{module} {read:?}");
            assert!(own == 1 || !is_read, "{module} {read:?}");
        }
    }
}

/// The can or the jar a barcode is printed on brings its middle nearer to one end.
#[test]
fn a_barcode_of_a_round_product_is_read_on_its_slant() {
    for symbol in [EAN13, CODE_128] {
        let bars = bars(symbol.2);
        let long = bars.len() as f64;
        for by in [-4.0, 4.0] {
            let mut picture = Picture::light(340, 340);
            picture.draw((170.0, 170.0), 2.5, 40.0, |u, v| {
                // where this place of the picture lay before the bars were bent
                let at = u + long / 2.0;
                let mut lay = at;
                for _ in 0..40 {
                    let t = (lay / long).clamp(0.0, 1.0);
                    lay = at - by * 4.0 * t * (1.0 - t);
                }
                v.abs() <= 20.0 && lay >= 0.0 && bars.get(lay as usize) == Some(&true)
            });
            for profile in [ScanProfile::Frame, ScanProfile::Fast, ScanProfile::Full] {
                let said = format!("{by} {profile:?}");
                assert_eq!(picture.read(profile), [own(symbol)], "{said}");
            }
        }
    }
}

/// An ITF on a slant is read at a second scale before it is given, each of a
/// sheet on its own account.
#[test]
fn every_itf_of_a_sheet_is_read() {
    assert_eq!(itf(ITF.1), ITF.2);
    let mut picture = Picture::light(1500, 1000);
    let numbers = [
        "41000012", "41000029", "41000036", "41000043", "41000050", "41000067",
    ];
    for (at, digits) in (0..).zip(numbers) {
        let bars = bars(&itf(digits));
        let half = bars.len() as f64 / 2.0;
        let middle = (
            250.0 + 500.0 * f64::from(at % 3),
            250.0 + 500.0 * f64::from(at / 3),
        );
        let degrees = 30.0 + 6.0 * f64::from(at);
        picture.draw(middle, 4.0, degrees, |u, v| {
            let at = (u + half).floor();
            v.abs() <= 15.0 && at >= 0.0 && bars.get(at as usize) == Some(&true)
        });
    }
    for profile in [ScanProfile::Frame, ScanProfile::Fast] {
        let read = picture.read(profile).into_iter().map(|(_, text)| text);
        let mut read: Vec<_> = read.collect();
        read.sort();
        assert_eq!(read, numbers);
    }
}

/// A picture larger than what the readers see is read at its own pixels there.
#[test]
fn small_bars_on_a_slant_are_read_in_the_picture_itself() {
    let mut picture = Picture::light(3600, 1200);
    picture.symbol(EAN13, (2500.0, 600.0), 40.0, 2.5, 45.0);
    assert_eq!(picture.read(ScanProfile::Frame), [own(EAN13)]);
}

/// Boards, blinds and bars of chance on a slant are no barcode.
#[test]
fn bars_that_are_no_symbol_give_nothing() {
    let mut read = Vec::new();
    for degrees in [30.0, 45.0, 70.0] {
        for (name, widths) in [
            ("blinds", "1".repeat(95)),
            ("boards", "24".repeat(20)),
            // the guards and all but two of the digits of an EAN-13
            ("other bars", EAN13.2.replacen("3411132", "1411332", 1)),
            (
                "chance",
                "31142113222141311232114122331141213122411".to_owned(),
            ),
        ] {
            let mut picture = Picture::light(700, 700);
            let bars = bars(&widths);
            let half = bars.len() as f64 / 2.0;
            picture.draw((350.0, 350.0), 3.0, degrees, |u, v| {
                let at = (u + half).floor();
                v.abs() <= 25.0 && at >= 0.0 && bars.get(at as usize) == Some(&true)
            });
            let found = picture.read(ScanProfile::Full);
            read.extend(found.into_iter().map(|own| (name, degrees, own)));
        }
    }
    assert_eq!(read, []);
}

/// The scan reads what the host names, on a slant as anywhere else.
#[test]
fn the_formats_hold_on_a_slant() {
    let picture = alone(EAN13, 40.0, 3.0, 45.0);
    for (formats, reads) in [
        (vec![Symbology::Ean13], true),
        (vec![Symbology::Code128, Symbology::QrCode], false),
        (vec![Symbology::QrCode], false),
    ] {
        let mut config = ScanProfile::Fast.config();
        config.budget_ms = None;
        config.formats.clone_from(&formats);
        let scanner = Scanner::builder().profile(ScanProfile::Custom(config));
        let (width, height) = (picture.width as u32, picture.height as u32);
        let input = ImageInput::luma8(&picture.data, width, height);
        let report = scanner.build().scan(input).unwrap();
        assert_eq!(!report.detections.is_empty(), reads, "{formats:?}");
    }
}
