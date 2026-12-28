//! Acceptance rows (07-pipeline § Acceptance), public API only: what the
//! scanner publishes on inputs whose reads the acceptance rules weigh. The
//! retail barcodes keep settling on their first read; a symbology the
//! readers can invent from noise is published only once a read at an
//! independent scale confirms it. Every input is built here, from committed
//! fixtures or in-test renders with a fixed noise generator.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use qrcode_barcode_scanner::{ImageInput, ScanConfig, ScanProfile, ScanReport, Scanner, Symbology};

/// The GTIN of the low-contrast EAN-13 render (and of `ean13.png`).
const EAN13: &str = "9506000134352";

/// The noise of the low-contrast EAN-13 render: the generator's seed and
/// the standard deviation, in luma steps.
const NOISE_SEED: u64 = 25;
const NOISE_SIGMA: f64 = 9.0;

fn fixture(rel: &str) -> Vec<u8> {
    let path = format!("{}/../../fixtures/{rel}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|e| panic!("missing fixture {path}: {e}"))
}

fn png(img: &image::GrayImage) -> Vec<u8> {
    let mut bytes = Vec::new();
    img.write_to(
        &mut std::io::Cursor::new(&mut bytes),
        image::ImageFormat::Png,
    )
    .unwrap();
    bytes
}

/// A scan under `config` with no wall clock and no scoring: the walk is a
/// pure function of the pixels.
fn scan(bytes: &[u8], mut config: ScanConfig) -> ScanReport {
    config.budget_ms = None;
    config.score_depth = qrcode_barcode_scanner::ScoreDepth::Off;
    Scanner::builder()
        .profile(ScanProfile::Custom(config))
        .build()
        .scan(ImageInput::encoded(bytes))
        .unwrap()
}

/// Every detection as `(symbology, text)`.
fn published(report: &ScanReport) -> Vec<(Symbology, String)> {
    report
        .detections
        .iter()
        .map(|d| (d.symbology, d.content.text.clone()))
        .collect()
}

fn stages(report: &ScanReport) -> Vec<&str> {
    report
        .trace
        .stages
        .iter()
        .map(|s| s.stage.as_str())
        .collect()
}

/// The odd-parity (L) code of each digit in a UPC/EAN symbol; the R code is
/// its complement and the even-parity (G) code its reversed complement.
const L: [&str; 10] = [
    "0001101", "0011001", "0010011", "0111101", "0100011", "0110001", "0101111", "0111011",
    "0110111", "0001011",
];

/// The R code of `digit`.
fn right(digit: usize) -> String {
    L[digit]
        .chars()
        .map(|c| if c == '0' { '1' } else { '0' })
        .collect()
}

/// The 95 modules of an EAN-13 symbol (`true` = bar), its check digit
/// computed.
fn ean13_modules(twelve: &str) -> (String, Vec<bool>) {
    const PARITY: [&str; 10] = [
        "LLLLLL", "LLGLGG", "LLGGLG", "LLGGGL", "LGLLGG", "LGGLLG", "LGGGLL", "LGLGLG", "LGLGGL",
        "LGGLGL",
    ];
    let digits: Vec<usize> = twelve.bytes().map(|b| usize::from(b - b'0')).collect();
    let sum: usize = digits
        .iter()
        .enumerate()
        .map(|(i, d)| if i % 2 == 1 { 3 * d } else { *d })
        .sum();
    let check = (10 - sum % 10) % 10;
    let all: Vec<usize> = digits.iter().copied().chain([check]).collect();
    let mut bits = String::from("101");
    for (parity, &d) in PARITY[all[0]].chars().zip(&all[1..7]) {
        if parity == 'L' {
            bits.push_str(L[d]);
        } else {
            bits.extend(right(d).chars().rev());
        }
    }
    bits.push_str("01010");
    for &d in &all[7..] {
        bits.push_str(&right(d));
    }
    bits.push_str("101");
    let text = all.iter().map(ToString::to_string).collect();
    (text, bits.chars().map(|c| c == '1').collect())
}

/// The 67 modules of an EAN-8 symbol (`true` = bar), its check digit
/// computed.
fn ean8_modules(seven: &str) -> (String, Vec<bool>) {
    let digits: Vec<usize> = seven.bytes().map(|b| usize::from(b - b'0')).collect();
    let sum: usize = digits
        .iter()
        .enumerate()
        .map(|(i, d)| if i % 2 == 0 { 3 * d } else { *d })
        .sum();
    let check = (10 - sum % 10) % 10;
    let all: Vec<usize> = digits.iter().copied().chain([check]).collect();
    let mut bits = String::from("101");
    for &d in &all[..4] {
        bits.push_str(L[d]);
    }
    bits.push_str("01010");
    for &d in &all[4..] {
        bits.push_str(&right(d));
    }
    bits.push_str("101");
    let text = all.iter().map(ToString::to_string).collect();
    (text, bits.chars().map(|c| c == '1').collect())
}

/// The 51 modules of a UPC-E symbol of number system 0 (`true` = bar), its
/// check digit computed over the UPC-A it expands to; and its 8-digit text.
fn upce_modules(six: &str) -> (String, Vec<bool>) {
    // number system 0: the parity of each digit, by check digit (E = even)
    const PARITY: [&str; 10] = [
        "EEEOOO", "EEOEOO", "EEOOEO", "EEOOOE", "EOEEOO", "EOOEEO", "EOOOEE", "EOEOEO", "EOEOOE",
        "EOOEOE",
    ];
    let d: Vec<usize> = six.bytes().map(|b| usize::from(b - b'0')).collect();
    let upca: Vec<usize> = match d[5] {
        0..=2 => vec![0, d[0], d[1], d[5], 0, 0, 0, 0, d[2], d[3], d[4]],
        3 => vec![0, d[0], d[1], d[2], 0, 0, 0, 0, 0, d[3], d[4]],
        4 => vec![0, d[0], d[1], d[2], d[3], 0, 0, 0, 0, 0, d[4]],
        _ => vec![0, d[0], d[1], d[2], d[3], d[4], 0, 0, 0, 0, d[5]],
    };
    let sum: usize = upca
        .iter()
        .enumerate()
        .map(|(i, v)| if i % 2 == 0 { 3 * v } else { *v })
        .sum();
    let check = (10 - sum % 10) % 10;
    let mut bits = String::from("101");
    for (parity, &digit) in PARITY[check].chars().zip(&d) {
        if parity == 'O' {
            bits.push_str(L[digit]);
        } else {
            // even parity: the reversed complement of the odd code
            bits.extend(
                L[digit]
                    .chars()
                    .rev()
                    .map(|c| if c == '0' { '1' } else { '0' }),
            );
        }
    }
    bits.push_str("010101");
    let text = format!("0{six}{check}");
    (text, bits.chars().map(|c| c == '1').collect())
}

/// A clean render of a 1D symbol: `module` px per module, 10 quiet modules
/// each side, `height` px tall bars on white, in a canvas of `height + 40` px.
fn render_1d(modules: &[bool], module: u32, height: u32) -> image::GrayImage {
    let quiet = 10 * module;
    let width = u32::try_from(modules.len()).unwrap() * module + 2 * quiet;
    image::GrayImage::from_fn(width, height + 40, |x, y| {
        let bar = (20..20 + height).contains(&y)
            && x >= quiet
            && modules
                .get(((x - quiet) / module) as usize)
                .copied()
                .unwrap_or(false);
        image::Luma([if bar { 0 } else { 255 }])
    })
}

/// A clean render of a 1D symbol turned `degrees` about its centre: `module`
/// px per module, bars `tall` modules high, 10 quiet modules each side and
/// 12 px of margin, each pixel the mean of nine samples. With `top_third`
/// the canvas is three times as tall and the symbol in its top third: the
/// reader starts at the middle row, off the bars.
fn render_turned(
    modules: &[bool],
    module: f64,
    tall: f64,
    degrees: f64,
    top_third: bool,
) -> image::GrayImage {
    let count = f64::from(u32::try_from(modules.len()).unwrap());
    let (sin, cos) = degrees.to_radians().sin_cos();
    let (half_u, half_v) = ((count / 2.0 + 10.0) * module, tall * module / 2.0);
    let width = (2.0 * ((half_u * cos).abs() + (half_v * sin).abs())).ceil() + 24.0;
    let frame = (2.0 * ((half_u * sin).abs() + (half_v * cos).abs())).ceil() + 24.0;
    let height = if top_third { 3.0 * frame } else { frame };
    let (cx, cy) = (width / 2.0, frame / 2.0);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a positive canvas size"
    )]
    let (columns, rows) = (width as u32, height as u32);
    image::GrayImage::from_fn(columns, rows, |x, y| {
        let ink = (0..9u32)
            .filter(|sample| {
                let dx = f64::from(x) + (f64::from(sample % 3) + 0.5) / 3.0 - cx;
                let dy = f64::from(y) + (f64::from(sample / 3) + 0.5) / 3.0 - cy;
                let (u, v) = (dx * cos + dy * sin, dy * cos - dx * sin);
                let index = (u / module + count / 2.0).floor();
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "a module index, checked not to be negative"
                )]
                let bar = index >= 0.0 && modules.get(index as usize).copied().unwrap_or(false);
                bar && v.abs() <= half_v
            })
            .count();
        image::Luma([u8::try_from((255 * (9 - ink) + 4) / 9).unwrap()])
    })
}

/// One draw of the fixed generator: a 64-bit linear congruential sequence;
/// the sum of twelve of its 16-bit uniforms, centred, is about N(0, 1).
struct Noise(u64);

impl Noise {
    fn uniform(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        f64::from(u16::try_from(self.0 >> 48).unwrap()) / 65_536.0
    }

    fn normal(&mut self) -> f64 {
        (0..12).map(|_| self.uniform()).sum::<f64>() - 6.0
    }
}

/// A separable 7-tap binomial blur (1 6 15 20 15 6 1, sigma about 1.22),
/// edges clamped, in integers.
fn blur(img: &image::GrayImage) -> image::GrayImage {
    const TAPS: [u32; 7] = [1, 6, 15, 20, 15, 6, 1];
    let (w, h) = (img.width(), img.height());
    let at = |v: u32, offset: usize, max: u32| -> u32 {
        (i64::from(v) + i64::try_from(offset).unwrap() - 3)
            .clamp(0, i64::from(max) - 1)
            .try_into()
            .unwrap()
    };
    let mut rows = vec![0u32; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            rows[(y * w + x) as usize] = TAPS
                .iter()
                .enumerate()
                .map(|(i, k)| k * u32::from(img.get_pixel(at(x, i, w), y).0[0]))
                .sum();
        }
    }
    image::GrayImage::from_fn(w, h, |x, y| {
        let sum: u32 = TAPS
            .iter()
            .enumerate()
            .map(|(i, k)| k * rows[(at(y, i, h) * w + x) as usize])
            .sum();
        image::Luma([u8::try_from((sum + 2048) / 4096).unwrap()])
    })
}

/// A low-contrast EAN-13 capture: 8 px modules, bars at luma 100 and spaces
/// at 150 on a 140 paper, 1800 x 1000, blurred, with the fixed noise.
fn noisy_ean13(seed: u64, sigma: f64) -> image::GrayImage {
    let (_, modules) = ean13_modules(&EAN13[..12]);
    let (module, bar_h, quiet) = (8u32, 520u32, 11 * 8u32);
    let (w, h) = (1800u32, 1000u32);
    let symbol_w = 95 * module + 2 * quiet;
    let (x0, y0) = ((w - symbol_w) / 2, (h - bar_h) / 2);
    let mut img = image::GrayImage::from_pixel(w, h, image::Luma([140]));
    for y in y0 - 4 * module..y0 + bar_h + 4 * module {
        for x in x0..x0 + symbol_w {
            img.put_pixel(x, y, image::Luma([150]));
        }
    }
    for (i, &bar) in modules.iter().enumerate() {
        if bar {
            let left = x0 + quiet + u32::try_from(i).unwrap() * module;
            for y in y0..y0 + bar_h {
                for x in left..left + module {
                    img.put_pixel(x, y, image::Luma([100]));
                }
            }
        }
    }
    let mut noise = Noise(seed);
    let mut img = blur(&img);
    for pixel in img.pixels_mut() {
        let value = (f64::from(pixel.0[0]) + sigma * noise.normal()).round();
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "rounded and clamped to the luma range"
        )]
        let luma = value.clamp(0.0, 255.0) as u8;
        pixel.0[0] = luma;
    }
    img
}

/// A committed fixture at `factor` times its size (nearest neighbour).
fn upscaled_fixture(rel: &str, factor: u32) -> image::GrayImage {
    let img = image::load_from_memory(&fixture(rel)).unwrap().to_luma8();
    image::imageops::resize(
        &img,
        img.width() * factor,
        img.height() * factor,
        image::imageops::FilterType::Nearest,
    )
}

/// How a heart-body QR Code draws the outline of its function patterns.
#[derive(Clone, Copy)]
enum Outline {
    Square,
    Ring,
}

/// Whether the point (`u`, `v`), in modules from a cell's centre with `v`
/// growing downwards, lies in the heart drawn for that cell: two discs side
/// by side and the pentagon that closes them to a tip. The heart is 1.13
/// modules wide, so the hearts of neighbouring cells touch.
fn in_heart(u: f64, v: f64) -> bool {
    // half the distance between the disc centres, their height above the
    // cell's centre, their radius, and the depth of the tip
    const A: f64 = 0.265;
    const B: f64 = 0.16;
    const R: f64 = 0.30;
    const T: f64 = 0.52;
    // multiplications and a square root only: the same pixels on every target
    let across = u.abs() - A;
    if across * across + (v + B) * (v + B) <= R * R {
        return true;
    }
    // the tangent from the tip to the right disc, u = s * (T - v), and the
    // point where it touches
    let h = T + B;
    let s = (A * h + R * (A * A + h * h - R * R).sqrt()) / (h * h - R * R);
    let norm = (1.0 + s * s).sqrt();
    let (pu, pv) = (A + R / norm, -B + R * s / norm);
    let pentagon = [(0.0, T), (pu, pv), (A, -B), (-A, -B), (-pu, pv)];
    (0..5).all(|i| {
        let ((x0, y0), (x1, y1)) = (pentagon[i], pentagon[(i + 1) % 5]);
        (x1 - x0) * (v - y0) - (y1 - y0) * (u - x0) <= 0.0
    })
}

/// A version-3 QR Code of `payload` at EC level H, drawn the way an artistic
/// design draws one: a heart for each dark data module, `outline` for the
/// three finder patterns and the alignment pattern, and a grey ring inside
/// the centre of each. 31 px per module and 62 px of margin, 1023 px a side,
/// 4 x 4 samples per pixel.
fn heart_qr(payload: &str, outline: Outline) -> image::GrayImage {
    const PITCH: f64 = 31.0;
    const MARGIN: f64 = 62.0;
    const RING_LUMA: u32 = 115;
    let code = qrcode::QrCode::with_version(
        payload.as_bytes(),
        qrcode::Version::Normal(3),
        qrcode::EcLevel::H,
    )
    .unwrap();
    let n = i32::try_from(code.width()).unwrap();
    let dark: Vec<bool> = code
        .to_colors()
        .into_iter()
        .map(|color| color == qrcode::Color::Dark)
        .collect();
    let side = f64::from(n);
    // the function patterns, by centre and half side in modules: three
    // finders and the alignment pattern
    let patterns = [
        (3.5, 3.5, 3.5),
        (side - 3.5, 3.5, 3.5),
        (3.5, side - 3.5, 3.5),
        (side - 6.5, side - 6.5, 2.5),
    ];
    let pattern_at = |mx: f64, my: f64| {
        patterns
            .into_iter()
            .find(|(cx, cy, half)| (mx - cx).abs() <= *half && (my - cy).abs() <= *half)
    };
    // the luma of one sample, in module coordinates
    let sample = |mx: f64, my: f64| -> u32 {
        if let Some((cx, cy, half)) = pattern_at(mx, my) {
            let (dx, dy) = ((mx - cx).abs(), (my - cy).abs());
            let round = (dx * dx + dy * dy).sqrt();
            // the grey ring inside the pattern's centre
            let centre = half - 2.0;
            if round > centre * 0.42 && round <= centre * 0.68 {
                return RING_LUMA;
            }
            let ink = match outline {
                Outline::Square => dx.max(dy) <= centre || dx.max(dy) > half - 1.0,
                Outline::Ring => round <= centre || (round > half - 1.0 && round <= half),
            };
            return if ink { 0 } else { 255 };
        }
        // the hearts of this cell and of its neighbours
        #[expect(clippy::cast_possible_truncation, reason = "a module index")]
        let (column, row) = (mx.floor() as i32, my.floor() as i32);
        for r in (row - 1..=row + 1).filter(|r| (0..n).contains(r)) {
            for c in (column - 1..=column + 1).filter(|c| (0..n).contains(c)) {
                let (centre_x, centre_y) = (f64::from(c) + 0.5, f64::from(r) + 0.5);
                if dark[usize::try_from(r * n + c).unwrap()]
                    && pattern_at(centre_x, centre_y).is_none()
                    && in_heart(mx - centre_x, my - centre_y)
                {
                    return 0;
                }
            }
        }
        255
    };
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a whole number of pixels"
    )]
    let pixels = (side * PITCH + 2.0 * MARGIN) as u32;
    image::GrayImage::from_fn(pixels, pixels, |x, y| {
        let sum: u32 = (0..16u32)
            .map(|i| {
                let fx = f64::from(x) + (f64::from(i % 4) + 0.5) / 4.0;
                let fy = f64::from(y) + (f64::from(i / 4) + 0.5) / 4.0;
                sample((fx - MARGIN) / PITCH, (fy - MARGIN) / PITCH)
            })
            .sum();
        image::Luma([u8::try_from(sum / 16).unwrap()])
    })
}

#[test]
fn the_encoders_write_the_symbols_they_name() {
    let (text, modules) = ean13_modules(&EAN13[..12]);
    assert_eq!(text, EAN13);
    assert_eq!(modules.len(), 95);
    let (text, modules) = upce_modules("123456");
    assert_eq!(text, "01234565");
    assert_eq!(modules.len(), 51);
    let (text, modules) = ean8_modules("9638507");
    assert_eq!(text, "96385074");
    assert_eq!(modules.len(), 67);
    let [ean13, upca, ean8] = held_symbols();
    assert_eq!(ean13.0, Symbology::Ean13);
    assert_eq!(ean13.1, EAN13);
    assert_eq!((upca.0, upca.1.as_str()), (Symbology::UpcA, "036000291452"));
    assert_eq!(upca.2.len(), 95);
    assert_eq!((ean8.0, ean8.1.as_str()), (Symbology::Ean8, "96385074"));
}

#[test]
fn retail_barcodes_still_settle_on_their_first_read() {
    // EAN-13 and Code 128 are no symbology the readers invent: at twice their
    // size the 512 px pyramid reads them, and the walk ends there
    for (rel, symbology, truth) in [
        ("symbology/ean13.png", Symbology::Ean13, EAN13),
        ("symbology/code128.png", Symbology::Code128, "QRCAI-0042"),
    ] {
        let report = scan(&png(&upscaled_fixture(rel, 2)), ScanProfile::Full.config());
        assert_eq!(published(&report), [(symbology, truth.to_owned())], "{rel}");
        assert_eq!(stages(&report), ["pyramid"], "{rel}");
    }
}

#[test]
fn a_qr_beside_an_ean13_publishes_both() {
    let url = "https://qrc-ai.com/beside";
    let qr = qrcode::QrCode::new(url.as_bytes())
        .unwrap()
        .render::<image::Luma<u8>>()
        .module_dimensions(8, 8)
        .build();
    let ean = image::load_from_memory(&fixture("symbology/ean13.png"))
        .unwrap()
        .to_luma8();
    let mut canvas = image::GrayImage::from_pixel(
        qr.width() + ean.width() + 40,
        qr.height().max(ean.height()) + 40,
        image::Luma([255]),
    );
    image::imageops::replace(&mut canvas, &qr, 20, 20);
    image::imageops::replace(&mut canvas, &ean, i64::from(qr.width() + 20), 20);
    assert!(canvas.width() > 512, "the pyramid runs");
    let report = scan(&png(&canvas), ScanProfile::Full.config());
    assert_eq!(
        published(&report),
        [
            (Symbology::QrCode, url.to_owned()),
            (Symbology::Ean13, EAN13.to_owned())
        ]
    );
}

/// A QR Code of `url` at `version` and EC level M, `scale` px a module and
/// four modules of margin, and the EAN-13 of `twelve` drawn beside it at
/// `module` px a module, bars `tall` px high: below its last row by `gap`
/// px and centred under it, or right of its last column by `gap` px with
/// its bars across the QR Code's middle rows (`right`). With the EAN-13's
/// text.
struct Beside {
    version: i16,
    scale: u32,
    module: u32,
    tall: u32,
    gap: u32,
    right: bool,
}

fn qr_beside_ean13(url: &str, twelve: &str, at: &Beside) -> (image::GrayImage, String) {
    let qr = qrcode::QrCode::with_version(
        url.as_bytes(),
        qrcode::Version::Normal(at.version),
        qrcode::EcLevel::M,
    )
    .unwrap()
    .render::<image::Luma<u8>>()
    .module_dimensions(at.scale, at.scale)
    .build();
    let (text, bars) = ean13_modules(twelve);
    let ean_width = u32::try_from(bars.len()).unwrap() * at.module;
    // the symbol's last row and column, past its four modules of margin
    let edge = qr.width() - 4 * at.scale;
    let (width, height, left, top) = if at.right {
        let top = (qr.height() - at.tall) / 2;
        (
            edge + at.gap + ean_width + 40,
            qr.height(),
            edge + at.gap,
            top,
        )
    } else {
        let left = (qr.width() - ean_width) / 2;
        (
            qr.width(),
            edge + at.gap + at.tall + 40,
            left,
            edge + at.gap,
        )
    };
    let mut canvas = image::GrayImage::from_pixel(width, height, image::Luma([255]));
    image::imageops::replace(&mut canvas, &qr, 0, 0);
    for (i, &bar) in bars.iter().enumerate() {
        if !bar {
            continue;
        }
        let x0 = left + u32::try_from(i).unwrap() * at.module;
        for y in top..top + at.tall {
            for x in x0..x0 + at.module {
                canvas.put_pixel(x, y, image::Luma([0]));
            }
        }
    }
    (canvas, text)
}

/// A shelf label: the EAN-13 of `twelve` with bars of `module` px a module
/// over the price of the shelf, drawn as lines of text would be, and `small`
/// to its right. With the EAN-13's text.
fn shelf_label(
    twelve: &str,
    module: u32,
    small: Option<&image::GrayImage>,
) -> (image::GrayImage, String) {
    let (text, bars) = ean13_modules(twelve);
    let large = render_1d(&bars, module, 300);
    let right = small.map_or(0, |small| small.width() + 60);
    let mut label = image::GrayImage::from_pixel(large.width() + right, 520, image::Luma([250]));
    image::imageops::replace(&mut label, &large, 0, 20);
    if let Some(small) = small {
        image::imageops::replace(&mut label, small, i64::from(large.width() + 20), 60);
    }
    (label, text)
}

fn small_qr(url: &str, scale: u32) -> image::GrayImage {
    qrcode::QrCode::new(url.as_bytes())
        .unwrap()
        .render::<image::Luma<u8>>()
        .module_dimensions(scale, scale)
        .build()
}

#[test]
fn a_small_qr_code_beside_a_large_barcode_is_published() {
    // the EAN-13 is read on the 512 px copy, where the QR Code's modules are
    // a pixel wide and gone: its finder patterns stand at full size
    let url = "https://qrcode-ai.com/shelf";
    let (label, ean) = shelf_label("590123412345", 9, Some(&small_qr(url, 3)));
    for profile in [ScanProfile::Fast, ScanProfile::Full] {
        let report = scan(&png(&label), profile.clone().config());
        let mut found = published(&report);
        found.sort_by(|a, b| a.1.cmp(&b.1));
        assert_eq!(
            found,
            [
                (Symbology::Ean13, ean.clone()),
                (Symbology::QrCode, url.to_owned())
            ],
            "{profile:?}: {:?}",
            stages(&report)
        );
        assert_eq!(stages(&report)[..2], ["pyramid", "direct"], "{profile:?}");
    }
    // a camera has its next picture for a second look: `frame` ends on the copy
    let report = scan(&png(&label), ScanProfile::Frame.config());
    assert_eq!(published(&report), [(Symbology::Ean13, ean)]);
    assert_eq!(stages(&report), ["pyramid"]);
}

#[test]
fn a_small_barcode_beside_a_large_one_is_published() {
    let (small, bars) = ean13_modules("400638133393");
    let small_bars = render_1d(&bars, 2, 80);
    let (label, large) = shelf_label("590123412345", 9, Some(&small_bars));
    for profile in [ScanProfile::Fast, ScanProfile::Full] {
        let report = scan(&png(&label), profile.clone().config());
        let mut found = published(&report);
        found.sort_by(|a, b| a.1.cmp(&b.1));
        assert_eq!(
            found,
            [
                (Symbology::Ean13, small.clone()),
                (Symbology::Ean13, large.clone())
            ],
            "{profile:?}: {:?}",
            stages(&report)
        );
    }
}

#[test]
fn four_small_codes_beside_a_large_data_matrix_are_published() {
    // the Data Matrix is read first, on the 512 px copy, where the others
    // have modules of a pixel or less. At full size the finder patterns of
    // the QR Code and the bars show, and the Aztec Code comes with them
    let url = "https://qrcode-ai.com/shelf";
    let (number, bars) = ean13_modules("590123412345");
    let large = upscaled_fixture("symbology/datamatrix.png", 2);
    // 6 px a module drawn at 3, and 3 px a module drawn at 2
    let reduced = |rel: &str, to: u32, from: u32| {
        let code = upscaled_fixture(rel, 1);
        let (width, height) = (code.width() * to / from, code.height() * to / from);
        let nearest = image::imageops::FilterType::Nearest;
        image::imageops::resize(&code, width, height, nearest)
    };
    let small = [
        small_qr(url, 3),
        render_1d(&bars, 2, 80),
        reduced("symbology/aztec.png", 1, 2),
        reduced("symbology/codabar.png", 2, 3),
    ];
    let mut page = image::GrayImage::from_pixel(1536, 480, image::Luma([255]));
    image::imageops::replace(&mut page, &large, 0, 0);
    let mut left = large.width() + 40;
    for code in &small {
        image::imageops::replace(&mut page, code, i64::from(left), 160);
        left += code.width() + 40;
    }
    assert!(left <= page.width(), "{left}");
    let page = png(&page);
    let matrix = (Symbology::DataMatrix, "https://qrcode-ai.com/dm".to_owned());
    for profile in [ScanProfile::Fast, ScanProfile::Full] {
        let report = scan(&page, profile.clone().config());
        let mut found = published(&report);
        found.sort_by(|a, b| a.1.cmp(&b.1));
        assert_eq!(
            found,
            [
                (Symbology::Codabar, "40156".to_owned()),
                (Symbology::Ean13, number.clone()),
                (Symbology::Aztec, "https://qrcode-ai.com/aztec".to_owned()),
                matrix.clone(),
                (Symbology::QrCode, url.to_owned()),
            ],
            "{profile:?}: {:?}",
            stages(&report)
        );
        assert_eq!(stages(&report)[..2], ["pyramid", "direct"], "{profile:?}");
    }
    // the copy reads the Data Matrix alone, and `frame` ends there
    let report = scan(&page, ScanProfile::Frame.config());
    assert_eq!(published(&report), [matrix]);
    assert_eq!(stages(&report), ["pyramid"]);
}

#[test]
fn a_barcode_alone_ends_the_walk_on_the_small_copy() {
    // nothing stands beside it: no second look is paid for
    let (label, ean) = shelf_label("590123412345", 9, None);
    for profile in [ScanProfile::Frame, ScanProfile::Fast, ScanProfile::Full] {
        let report = scan(&png(&label), profile.clone().config());
        assert_eq!(published(&report), [(Symbology::Ean13, ean.clone())]);
        assert_eq!(stages(&report), ["pyramid"], "{profile:?}");
    }
}

#[test]
fn an_ean13_in_the_quiet_zone_of_a_large_qr_code_is_published_beside_it() {
    // a version 20 QR Code, 6 px a module, and an EAN-13 of 1 px a module,
    // bars 20 px high, 4 px below its last row: the bars reach 24 px below
    // it, past one of its modules (6 px). Grown by its mean side over 21
    // modules (27.7 px) instead of its 97, the QR Code held the EAN-13, the
    // completion of the pyramid for the other families found one value
    // outside it and read nothing (07-pipeline property 8)
    let url = "https://qrcode-ai.com/quiet-zone";
    let at = Beside {
        version: 20,
        scale: 6,
        module: 1,
        tall: 20,
        gap: 4,
        right: false,
    };
    let (img, text) = qr_beside_ean13(url, "590123412345", &at);
    assert!(img.width() > 512, "the pyramid runs");
    let report = scan(&png(&img), ScanProfile::Full.config());
    assert_eq!(
        published(&report),
        [
            (Symbology::QrCode, url.to_owned()),
            (Symbology::Ean13, text)
        ]
    );
    assert_eq!(stages(&report), ["pyramid", "direct"]);
}

#[test]
fn an_ean13_one_bar_of_which_lies_within_one_module_of_a_qr_code_is_published() {
    // a version 3 QR Code, 20 px a module, and an EAN-13 of 3 px a module
    // right of it: its first bar 16 to 19 px out, inside the QR Code grown
    // by one module (20 px), its second bar 22 to 25 px out and every
    // other one past it. Pixels of two values outside the grown QR Code:
    // every family reads
    let url = "https://qrcode-ai.com/one-bar";
    let at = Beside {
        version: 3,
        scale: 20,
        module: 3,
        tall: 160,
        gap: 16,
        right: true,
    };
    let (img, text) = qr_beside_ean13(url, "590123412345", &at);
    assert!(img.width() > 512, "the pyramid runs");
    let report = scan(&png(&img), ScanProfile::Full.config());
    let mut found = published(&report);
    found.sort_by(|a, b| a.1.cmp(&b.1));
    assert_eq!(
        found,
        [
            (Symbology::Ean13, text),
            (Symbology::QrCode, url.to_owned())
        ]
    );
}

#[test]
fn a_upce_read_is_published_once_another_scale_reads_it() {
    // UPC-E is a symbology the readers invent from noise: a read waits for one
    // at an independent scale. A clean UPC-E large enough for the 512 px
    // pyramid is read there, and again by the decode of that plane at three
    // quarters of its size: published at the pyramid, where the walk ends
    let (text, modules) = upce_modules("123456");
    let img = render_1d(&modules, 12, 300);
    assert!(img.width() > 512, "the pyramid runs");
    let report = scan(&png(&img), ScanProfile::Full.config());
    assert_eq!(published(&report), [(Symbology::UpcE, text)]);
    assert_eq!(stages(&report), ["pyramid"]);
}

#[test]
fn a_low_contrast_ean13_only_the_pyramid_reads_still_settles_there() {
    // the full-resolution decode of this capture reads no EAN-13: the 512 px
    // pyramid's read is the only one, and an EAN-13 needs no second
    let bytes = png(&noisy_ean13(NOISE_SEED, NOISE_SIGMA));
    for profile in [ScanProfile::Full, ScanProfile::Frame] {
        let report = scan(&bytes, profile.clone().config());
        assert_eq!(
            published(&report),
            [(Symbology::Ean13, EAN13.to_owned())],
            "{profile:?}"
        );
        assert_eq!(stages(&report), ["pyramid"], "{profile:?}");
    }
}

#[test]
fn a_databar_expanded_read_out_of_noise_is_not_published() {
    // without the pyramid, the full-resolution decode of the same capture
    // reads a DataBar Expanded out of its noise. The decode of that plane at
    // three quarters of its size does not read it again: nothing stands
    let bytes = png(&noisy_ean13(NOISE_SEED, NOISE_SIGMA));
    let mut config = ScanProfile::Full.config();
    config.pyramid = false;
    config.enhance = false;
    config.deep = false;
    let report = scan(&bytes, config);
    assert_eq!(published(&report), Vec::<(Symbology, String)>::new());
    let direct = &report.trace.stages[0];
    assert_eq!(
        (direct.stage.as_str(), direct.detections_found),
        ("direct", 1)
    );
}

/// The payload of the heart-body renders: in one line across its hearts, the
/// dark and light runs are no wider than four modules of a UPC-E, and rxing
/// reads eight digits out of them at the 512 px pyramid. They read on that one
/// line and on no line beside it. Few payloads give such digits: a decoder
/// that asks more of a UPC-E may need another one here, that the two tests
/// below still count.
const HEART_URL: &str = "https://example.com/504";

fn found(report: &ScanReport) -> Vec<u32> {
    report
        .trace
        .stages
        .iter()
        .map(|stage| stage.detections_found)
        .collect()
}

#[test]
fn a_upce_read_on_one_line_of_a_qr_code_is_not_published_beside_it() {
    // square finders with a grey ring in their centre: qr_grid reads the QR
    // Code at the pyramid and rxing does not, so rxing's pass holds no QR
    // Code to tell it the digits are that symbol's texture. The report used
    // to hold the QR Code and the UPC-E
    let bytes = png(&heart_qr(HEART_URL, Outline::Square));
    let report = scan(&bytes, ScanProfile::Full.config());
    assert_eq!(
        published(&report),
        [(Symbology::QrCode, HEART_URL.to_owned())]
    );
    assert_eq!(stages(&report), ["pyramid", "direct"]);
    // the read rxing delivered is still counted
    assert_eq!(found(&report), [2, 0]);
}

#[test]
fn a_upce_read_on_one_line_of_a_qr_code_does_not_hide_it() {
    // ring finders with a grey centre keep both QR readers silent until the
    // enhance stage: the digits used to settle the walk at the pyramid, and
    // the report held a UPC-E and no QR Code. Refused, they settle nothing,
    // and the walk goes on to the QR Code
    let bytes = png(&heart_qr(HEART_URL, Outline::Ring));
    let report = scan(&bytes, ScanProfile::Full.config());
    assert_eq!(
        published(&report),
        [(Symbology::QrCode, HEART_URL.to_owned())]
    );
    assert_eq!(stages(&report), ["pyramid", "direct", "enhance"]);
    assert_eq!(found(&report), [1, 0, 1]);
}

#[test]
fn a_upce_keeps_being_published_down_to_bars_seven_modules_tall() {
    // the second line of a UPC-E read is looked for from three to eight
    // modules away from the first, on either side: read at mid-height, bars
    // six modules tall leave room for it at the pyramid and at three
    // quarters of it (measured: five do not), and seven do with a margin
    let (text, modules) = upce_modules("123456");
    let report = scan(
        &png(&render_1d(&modules, 12, 84)),
        ScanProfile::Full.config(),
    );
    assert_eq!(published(&report), [(Symbology::UpcE, text)]);
    assert_eq!(stages(&report), ["pyramid"]);
}

#[test]
fn a_upce_followed_by_a_five_digit_add_on_is_still_published() {
    // rxing appends the two points of the add-on it reads to the symbol's
    // own. The second line is looked for beside the symbol's line, its
    // first two points, and the bands stop before the add-on
    let (text, mut modules) = upce_modules("123456");
    modules.extend([false; 9]);
    modules.extend(ADD_ON_12345.chars().map(|c| c == '1'));
    let report = scan(
        &png(&render_1d(&modules, 8, 160)),
        ScanProfile::Full.config(),
    );
    assert_eq!(published(&report), [(Symbology::UpcE, text)]);
    assert_eq!(stages(&report), ["pyramid"]);
}

#[test]
fn a_upce_four_modules_tall_read_at_mid_height_is_not_published() {
    // the named cost of the second line, for bars in the middle of their
    // image: the row that reads them is at their mid-height, no line three
    // modules from it crosses bars four modules tall, and that row turned
    // six degrees leaves them before their guards
    let (_, modules) = upce_modules("123456");
    let report = scan(
        &png(&render_1d(&modules, 12, 48)),
        ScanProfile::Full.config(),
    );
    assert_eq!(published(&report), Vec::<(Symbology, String)>::new());
}

#[test]
fn a_upce_off_the_middle_row_is_published_from_bars_four_modules_tall() {
    // away from the middle row the reader meets the bars at their edge, and
    // the band beside that row lies inside bars four modules tall. Bars
    // three modules tall hold no second line there, and bars two modules
    // tall hold none wherever they are
    let (text, modules) = upce_modules("123456");
    let scanned = |tall: f64, top_third: bool| {
        let img = render_turned(&modules, 4.0, tall, 0.0, top_third);
        published(&scan(&png(&img), ScanProfile::Full.config()))
    };
    assert_eq!(scanned(4.0, true), [(Symbology::UpcE, text.clone())]);
    assert_eq!(scanned(3.0, true), []);
    assert_eq!(scanned(2.0, true), []);
    assert_eq!(scanned(2.0, false), []);
}

#[test]
fn a_upce_turned_from_the_rows_is_still_published() {
    // bars of the nominal height (69 modules), of 40, 20 and 12 modules, at
    // the tilts where a straight row still crosses every one of them: the
    // tall ones read again three modules away, further along the row; the
    // short ones leave no such row and read on the first one turned toward
    // them. Upside down the row reads backwards, and the same lines hold
    let (text, modules) = upce_modules("123456");
    for (tall, degrees) in [
        (69.0, 15.0),
        (69.0, 25.0),
        (40.0, 25.0),
        (20.0, 20.0),
        (12.0, 10.0),
        (20.0, 180.0),
        (20.0, 195.0),
    ] {
        let img = render_turned(&modules, 4.0, tall, degrees, false);
        let report = scan(&png(&img), ScanProfile::Full.config());
        assert_eq!(
            published(&report),
            [(Symbology::UpcE, text.clone())],
            "{tall} modules at {degrees} degrees"
        );
    }
}

#[test]
fn a_small_upce_keeps_its_second_line() {
    // 2 px per module, turned ten degrees, in an image 188 px wide: a
    // module of the read is two pixels and the bands a few rows
    let (text, modules) = upce_modules("123456");
    let img = render_turned(&modules, 2.0, 69.0, 10.0, false);
    assert!(img.width() <= 512 && img.height() <= 512);
    let report = scan(&png(&img), ScanProfile::Full.config());
    assert_eq!(published(&report), [(Symbology::UpcE, text)]);
}

#[test]
fn a_small_upce_is_read_where_some_of_its_rows_say_another_one() {
    // turned, at a module and a half, some rows give another number, with a
    // right check digit. The light of the row refuses it where the modules are
    // laid from the whole of that number, a start without which the first two
    // are not read. On a copy of the picture it is kept: refused there, it no
    // longer asks for the size that reads the last two
    for (six, module, tall, degrees) in [
        ("123447", 1.75, 55.0, -6.0),
        ("123922", 1.4, 50.0, 174.5),
        ("123794", 1.4, 45.0, 9.5),
        ("123208", 1.35, 60.0, -6.0),
    ] {
        let (text, modules) = upce_modules(six);
        let img = render_turned(&modules, module, tall, degrees, false);
        let report = scan(&png(&img), ScanProfile::Fast.config());
        assert_eq!(published(&report), [(Symbology::UpcE, text)]);
    }
}

/// The modules of the five-digit add-on `12345`, which follows a UPC/EAN
/// symbol nine modules after its end.
const ADD_ON_12345: &str = "10110110011010010011010100001010100011010110001";

/// A real symbol of each symbology held to a second line besides UPC-E: its
/// symbology, the text a read of it publishes, and its modules. A UPC-A is
/// an EAN-13 led by a zero, published without it.
fn held_symbols() -> [(Symbology, String, Vec<bool>); 3] {
    let (ean13, ean13_bars) = ean13_modules(&EAN13[..12]);
    let (upca, upca_bars) = ean13_modules("003600029145");
    let (ean8, ean8_bars) = ean8_modules("9638507");
    [
        (Symbology::Ean13, ean13, ean13_bars),
        (Symbology::UpcA, upca[1..].to_owned(), upca_bars),
        (Symbology::Ean8, ean8, ean8_bars),
    ]
}

/// The full profile's scan of `modules` drawn by [`render_turned`]: what it
/// publishes and the stages the walk ran.
fn scanned_turned(
    modules: &[bool],
    module: f64,
    tall: f64,
    degrees: f64,
    top_third: bool,
) -> (Vec<(Symbology, String)>, Vec<String>) {
    let img = render_turned(modules, module, tall, degrees, top_third);
    let report = scan(&png(&img), ScanProfile::Full.config());
    let stages = stages(&report).into_iter().map(str::to_owned).collect();
    (published(&report), stages)
}

/// `stages` as owned strings.
fn owned(stages: &[&str]) -> Vec<String> {
    stages.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn an_ean_or_upca_six_modules_tall_is_published_and_five_are_not() {
    // the named loss of the second line, read at mid-height (07-pipeline §
    // Acceptance, rule 3): the bands start three modules from the row that
    // read the bars, for every symbology, so bars six modules tall hold one
    // and bars five do not. Refused, the read settles nothing and the walk
    // runs to its end, the small copy included, but for an EAN-8 at 2 px per
    // module: 198 px wide, it is smaller than that copy. From 12 px per
    // module the image is wide enough for the pyramid: bars six modules tall
    // drawn that large hold no band at the pyramid's scale, and the
    // full-resolution decode reads them, then the small copy looks for a QR
    // Code beside them
    let none = Vec::<(Symbology, String)>::new();
    for (symbology, text, modules) in held_symbols() {
        for (module, read_at, walk) in [
            (2.0, &["direct"][..], &["direct", "enhance", "deep"][..]),
            (4.0, &["direct"][..], &["direct", "enhance", "deep"][..]),
            (
                12.0,
                &["pyramid", "direct", "small"][..],
                &["pyramid", "direct", "enhance", "deep"][..],
            ),
        ] {
            let at = format!("{symbology:?} at {module} px per module");
            let mut walk = owned(walk);
            if symbology != Symbology::Ean8 || module > 2.0 {
                walk.push("small".to_owned());
            }
            assert_eq!(
                scanned_turned(&modules, module, 6.0, 0.0, false),
                (vec![(symbology, text.clone())], owned(read_at)),
                "{at}, six modules"
            );
            assert_eq!(
                scanned_turned(&modules, module, 5.0, 0.0, false),
                (none.clone(), walk),
                "{at}, five modules"
            );
        }
    }
}

#[test]
fn an_ean_or_upca_off_the_middle_row_is_published_from_bars_four_modules_tall() {
    // away from the middle row the reader meets the bars at their edge, and
    // the band beside that row lies inside bars four modules tall. Bars
    // three modules tall hold no second line there
    for (symbology, text, modules) in held_symbols() {
        assert_eq!(
            scanned_turned(&modules, 4.0, 4.0, 0.0, true),
            (vec![(symbology, text.clone())], owned(&["direct"])),
            "{symbology:?}, four modules"
        );
        assert_eq!(
            scanned_turned(&modules, 4.0, 3.0, 0.0, true).0,
            [],
            "{symbology:?}, three modules"
        );
    }
}

#[test]
fn an_ean_turned_from_the_rows_is_still_published() {
    // tall bars turned up to twenty degrees read again three modules away,
    // further along the row; short ones leave no such row and read on the
    // row turned toward them; upside down the row reads backwards. Each
    // render is one the build without the second line read, at the same
    // stage
    let [ean13, _, ean8] = held_symbols();
    for ((symbology, text, modules), tall, degrees, stage) in [
        (&ean13, 69.0, 20.0, "pyramid"),
        (&ean13, 40.0, 20.0, "direct"),
        (&ean13, 20.0, 10.0, "direct"),
        (&ean13, 12.0, 5.0, "direct"),
        (&ean13, 20.0, 190.0, "direct"),
        (&ean13, 69.0, 195.0, "pyramid"),
        (&ean8, 69.0, 20.0, "direct"),
        (&ean8, 40.0, 20.0, "direct"),
        (&ean8, 20.0, 15.0, "direct"),
        (&ean8, 12.0, 10.0, "direct"),
        (&ean8, 20.0, 195.0, "direct"),
        (&ean8, 69.0, 195.0, "direct"),
    ] {
        assert_eq!(
            scanned_turned(modules, 4.0, tall, degrees, false),
            (vec![(*symbology, text.clone())], owned(&[stage])),
            "{symbology:?}: {tall} modules at {degrees} degrees"
        );
    }
}

#[test]
fn a_small_ean13_keeps_its_second_line() {
    // 2 px per module, turned ten degrees: a module of the read is two
    // pixels and the bands a few rows
    let [(symbology, text, modules), ..] = held_symbols();
    let img = render_turned(&modules, 2.0, 69.0, 10.0, false);
    assert!(img.width() <= 512 && img.height() <= 512);
    assert_eq!(
        scanned_turned(&modules, 2.0, 69.0, 10.0, false),
        (vec![(symbology, text)], owned(&["direct"]))
    );
}

#[test]
fn an_ean13_followed_by_a_five_digit_add_on_is_still_published() {
    // the bands lie beside the symbol's own two points and stop before the
    // add-on, whose two points rxing appends to them
    let (text, mut modules) = ean13_modules(&EAN13[..12]);
    modules.extend([false; 9]);
    modules.extend(ADD_ON_12345.chars().map(|c| c == '1'));
    let report = scan(
        &png(&render_1d(&modules, 8, 160)),
        ScanProfile::Full.config(),
    );
    assert_eq!(published(&report), [(Symbology::Ean13, text)]);
    assert_eq!(stages(&report), ["pyramid"]);
}

/// What the full profile publishes, scored, with no wall clock: every
/// detection, the score, and the stages the walk ran.
fn judged(
    bytes: &[u8],
    formats: &[Symbology],
) -> (Vec<(Symbology, String)>, Option<u8>, Vec<String>) {
    let mut config = ScanProfile::Full.config();
    config.budget_ms = None;
    config.formats = formats.to_vec();
    let report = Scanner::builder()
        .profile(ScanProfile::Custom(config))
        .build()
        .scan(ImageInput::encoded(bytes))
        .unwrap();
    let stages = report
        .trace
        .stages
        .iter()
        .map(|s| s.stage.clone())
        .collect();
    (published(&report), report.score.map(|s| s.value), stages)
}

#[test]
fn an_ean_read_on_one_line_of_a_qr_code_does_not_hide_it() {
    // ring finders with a grey centre keep both QR readers silent until the
    // enhance stage. Up to 0.10.2 the decoder read an EAN-8 out of one line of
    // the hearts of the first payload, an EAN-13 out of the second's, at the
    // pyramid and at three quarters of it: the digits settled the walk there,
    // and the report held them and no QR Code. Held to a second line they
    // settle nothing, and the QR Code is published as a scan asked for it
    // alone publishes it: same stages, same score
    for (payload, digits) in [
        ("https://example.com/165", "42046363"),
        ("https://example.com/355", "1876866222332"),
    ] {
        let bytes = png(&heart_qr(payload, Outline::Ring));
        let unrestricted = judged(&bytes, &[]);
        assert_eq!(
            unrestricted.0,
            [(Symbology::QrCode, payload.to_owned())],
            "{payload}: not {digits}"
        );
        assert_eq!(
            unrestricted.2,
            ["pyramid", "direct", "enhance"],
            "{payload}"
        );
        assert_eq!(
            unrestricted,
            judged(&bytes, &[Symbology::QrCode]),
            "{payload}"
        );
    }
}

#[test]
fn an_ean_read_on_one_line_of_a_qr_code_is_not_published_beside_it() {
    // square finders with a grey centre: qr_grid reads the QR Code at the
    // pyramid and rxing does not, and up to 0.10.2 the decoder read the same
    // digits out of the hearts. The report used to hold both
    for payload in ["https://example.com/165", "https://example.com/355"] {
        let bytes = png(&heart_qr(payload, Outline::Square));
        let report = scan(&bytes, ScanProfile::Full.config());
        assert_eq!(
            published(&report),
            [(Symbology::QrCode, payload.to_owned())],
            "{payload}"
        );
        assert_eq!(stages(&report), ["pyramid", "direct"], "{payload}");
    }
}

#[test]
fn a_qr_code_asked_for_upce_alone_publishes_no_digits() {
    // the scan restricted to UPC-E reads the same line of the same modules,
    // with no QR Code beside it: the second line refuses it there too
    for outline in [Outline::Square, Outline::Ring] {
        let mut config = ScanProfile::Full.config();
        config.formats = vec![Symbology::UpcE];
        let report = scan(&png(&heart_qr(HEART_URL, outline)), config);
        assert_eq!(published(&report), Vec::<(Symbology, String)>::new());
    }
}
