//! What no page carries is not published (07-pipeline § Acceptance, rule 3):
//! digits read out of the grain of an empty page, a part of a turned symbol,
//! a number the row's light contradicts, the number a cut symbol seems to
//! have; and what stands instead: the symbol another row reads. Public API
//! only. The pages are drawn here, synthetic, with a fixed noise generator;
//! the last test reads four generated scenes of `fixtures/undrawn/`.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use qrcode_barcode_scanner::{ImageInput, ScanProfile, Scanner, ScoreDepth, Symbology};

/// A page, one light a pixel, row by row.
struct Page {
    width: u32,
    height: u32,
    light: Vec<f64>,
}

/// Where and how a symbol is drawn on a [`Page`].
#[derive(Clone, Copy)]
struct Drawn {
    /// Pixels a module.
    module: f64,
    /// Pixels the bars are tall.
    tall: f64,
    degrees: f64,
    /// The middle of the symbol.
    at: (f64, f64),
    /// Modules each bar is widened by, on each side.
    grown: f64,
}

impl Page {
    /// An empty one.
    fn blank(width: u32, height: u32) -> Self {
        let light = vec![255.0; (width * height) as usize];
        Self {
            width,
            height,
            light,
        }
    }

    /// The bars of `modules`, black, each pixel the mean of sixteen samples.
    fn draw(mut self, modules: &str, drawn: Drawn) -> Self {
        let bars: Vec<(f64, f64)> = runs(modules)
            .into_iter()
            .map(|(from, to)| (from - drawn.grown, to + drawn.grown))
            .collect();
        let half = count(modules.len()) / 2.0;
        let (sin, cos) = drawn.degrees.to_radians().sin_cos();
        for y in 0..self.height {
            for x in 0..self.width {
                let ink = (0..16u32)
                    .filter(|sample| {
                        let dx = f64::from(x) + (f64::from(sample % 4) + 0.5) / 4.0 - drawn.at.0;
                        let dy = f64::from(y) + (f64::from(sample / 4) + 0.5) / 4.0 - drawn.at.1;
                        let along = (dx * cos + dy * sin) / drawn.module + half;
                        let across = dy * cos - dx * sin;
                        across.abs() <= drawn.tall / 2.0
                            && bars.iter().any(|(from, to)| (*from..*to).contains(&along))
                    })
                    .count();
                self.light[(y * self.width + x) as usize] *= 1.0 - count(ink) / 16.0;
            }
        }
        self
    }

    /// The QR Code of `text`, `module` pixels a module, its corner at `left`
    /// and `top`: each row of its modules drawn as bars are.
    fn draw_qr(self, text: &str, module: f64, (left, top): (f64, f64)) -> Self {
        let code = qrcode::QrCode::new(text).unwrap();
        let side = code.width();
        let rows = code.to_colors();
        rows.chunks(side).enumerate().fold(self, |page, (y, row)| {
            let modules: String = row.iter().map(|module| module.select('1', '0')).collect();
            let middle = (count(side) / 2.0, count(y) + 0.5);
            let drawn = Drawn {
                module,
                tall: module,
                degrees: 0.0,
                at: (left + middle.0 * module, top + middle.1 * module),
                grown: 0.0,
            };
            page.draw(&modules, drawn)
        })
    }

    /// A three-tap blur, `times` over, along and across.
    fn blurred(mut self, times: u32) -> Self {
        let (w, h) = (self.width as usize, self.height as usize);
        for _ in 0..times {
            let from = self.light.clone();
            let at = |x: usize, y: usize| from[y.min(h - 1) * w + x.min(w - 1)];
            for y in 0..h {
                for x in 0..w {
                    let row = |y| at(x.saturating_sub(1), y) + 2.0 * at(x, y) + at(x + 1, y);
                    self.light[y * w + x] =
                        (row(y.saturating_sub(1)) + 2.0 * row(y) + row(y + 1)) / 16.0;
                }
            }
        }
        self
    }

    /// Noise of `sigma` lights: a 64-bit linear congruential sequence, twelve
    /// of its uniforms a pixel.
    fn grain(mut self, mut seed: u64, sigma: f64) -> Self {
        for light in &mut self.light {
            let sum: f64 = (0..12)
                .map(|_| {
                    seed = seed
                        .wrapping_mul(6_364_136_223_846_793_005)
                        .wrapping_add(1_442_695_040_888_963_407);
                    f64::from(u16::try_from(seed >> 48).unwrap()) / 65_536.0
                })
                .sum();
            *light += sigma * (sum - 6.0);
        }
        self
    }

    /// The same page of light bars on a dark ground.
    fn inverted(mut self) -> Self {
        for light in &mut self.light {
            *light = 255.0 - *light;
        }
        self
    }

    /// What the full profile publishes of it, with no wall clock.
    fn read(&self) -> Vec<(Symbology, String)> {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "rounded and clamped to the luma range"
        )]
        let luma: Vec<u8> = self
            .light
            .iter()
            .map(|light| light.round().clamp(0.0, 255.0) as u8)
            .collect();
        let mut config = ScanProfile::Full.config();
        config.budget_ms = None;
        config.score_depth = ScoreDepth::Off;
        Scanner::builder()
            .profile(ScanProfile::Custom(config))
            .build()
            .scan(ImageInput::luma8(&luma, self.width, self.height))
            .unwrap()
            .detections
            .into_iter()
            .map(|d| (d.symbology, d.content.text))
            .collect()
    }
}

fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap())
}

/// Where the bars of `modules` start and end: `1` dark, `0` light.
fn runs(modules: &str) -> Vec<(f64, f64)> {
    let mut runs: Vec<(f64, f64)> = Vec::new();
    let mut last = '0';
    for (i, module) in modules.chars().enumerate() {
        match (last, module) {
            ('0', '1') => runs.push((count(i), count(i + 1))),
            ('1', '1') => runs.last_mut().unwrap().1 = count(i + 1),
            _ => {}
        }
        last = module;
    }
    runs
}

/// `elements`, wide where `wide` says `1`, dark first, as modules.
fn elements(wide: &str, width: usize) -> String {
    wide.chars()
        .enumerate()
        .map(|(i, w)| {
            let module = if i % 2 == 0 { "1" } else { "0" };
            module.repeat(if w == '1' { width } else { 1 })
        })
        .collect()
}

/// An Interleaved 2 of 5 symbol, wide elements three modules.
fn itf(digits: &str) -> String {
    const WIDE: [&str; 10] = [
        "00110", "10001", "01001", "11000", "00101", "10100", "01100", "00011", "10010", "01010",
    ];
    let digits: Vec<usize> = digits.bytes().map(|b| usize::from(b - b'0')).collect();
    let pairs: String = digits
        .chunks(2)
        .map(|pair| {
            let interleaved: String = WIDE[pair[0]]
                .chars()
                .zip(WIDE[pair[1]].chars())
                .flat_map(|(bar, space)| [bar, space])
                .collect();
            elements(&interleaved, 3)
        })
        .collect();
    format!("1010{pairs}11101")
}

/// The modules of a Code 128 symbol in set B, check character computed.
fn code128(text: &str) -> String {
    const START_B: usize = 104;
    let values: Vec<usize> = text.bytes().map(|b| usize::from(b - b' ')).collect();
    let check = (START_B
        + values
            .iter()
            .enumerate()
            .map(|(i, v)| (i + 1) * v)
            .sum::<usize>())
        % 103;
    let mut modules = String::new();
    for value in [START_B].into_iter().chain(values).chain([check]) {
        for (i, width) in CODE128[value].bytes().enumerate() {
            let module = if i % 2 == 0 { "1" } else { "0" };
            modules.push_str(&module.repeat(usize::from(width - b'0')));
        }
    }
    modules + "1100011101011"
}

/// The widths of the Code 128 characters (ISO/IEC 15417, table 1), bar
/// first; the start characters last.
const CODE128: [&str; 106] = [
    "212222", "222122", "222221", "121223", "121322", "131222", "122213", "122312", "132212",
    "221213", "221312", "231212", "112232", "122132", "122231", "113222", "123122", "123221",
    "223211", "221132", "221231", "213212", "223112", "312131", "311222", "321122", "321221",
    "312212", "322112", "322211", "212123", "212321", "232121", "111323", "131123", "131321",
    "112313", "132113", "132311", "211313", "231113", "231311", "112133", "112331", "132131",
    "113123", "113321", "133121", "313121", "211331", "231131", "213113", "213311", "213131",
    "311123", "311321", "331121", "312113", "312311", "332111", "314111", "221411", "431111",
    "111224", "111422", "121124", "121421", "141122", "141221", "112214", "112412", "122114",
    "122411", "142112", "142211", "241211", "221114", "413111", "241112", "134111", "111242",
    "121142", "121241", "114212", "124112", "124211", "411212", "421112", "421211", "212141",
    "214121", "412121", "111143", "111341", "131141", "114113", "114311", "411113", "411311",
    "113141", "114131", "311141", "411131", "211412", "211214", "211232",
];

/// An EAN-13 with the check digit of its twelve digits, and its modules.
fn ean13(twelve: &str) -> (String, String) {
    const ODD: [&str; 10] = [
        "0001101", "0011001", "0010011", "0111101", "0100011", "0110001", "0101111", "0111011",
        "0110111", "0001011",
    ];
    const FIRST: [&str; 10] = [
        "000000", "001011", "001101", "001110", "010011", "011001", "011100", "010101", "010110",
        "011010",
    ];
    let digits: Vec<usize> = twelve.bytes().map(|b| usize::from(b - b'0')).collect();
    let sum: usize = digits
        .iter()
        .enumerate()
        .map(|(i, d)| if i % 2 == 0 { *d } else { 3 * d })
        .sum();
    let check = (10 - sum % 10) % 10;
    let right = |digit: usize| -> String {
        ODD[digit]
            .chars()
            .map(|c| if c == '1' { '0' } else { '1' })
            .collect()
    };
    let left: String = digits[1..7]
        .iter()
        .zip(FIRST[digits[0]].chars())
        .map(|(digit, set)| match set {
            '0' => ODD[*digit].to_owned(),
            _ => right(*digit).chars().rev().collect(),
        })
        .collect();
    let rest: String = digits[7..]
        .iter()
        .copied()
        .chain([check])
        .map(right)
        .collect();
    (
        format!("{twelve}{check}"),
        format!("101{left}01010{rest}101"),
    )
}

/// A page of 240 by 200 pixels with nothing on it but grain.
fn grain(seed: u64, sigma: f64, blurs: u32) -> Page {
    Page::blank(240, 200)
        .grain(seed * 7919 + 1, sigma)
        .blurred(blurs)
}

#[test]
fn the_grain_of_an_empty_page_is_no_code() {
    // each of them read as a Codabar of two characters, an ITF of six digits
    // or a Code 39 of one before a second line was asked of every one
    for (seed, sigma) in [
        (69, 40.0),
        (234, 40.0),
        (310, 40.0),
        (455, 40.0),
        (602, 60.0),
        (706, 60.0),
        (1232, 60.0),
    ] {
        let first = if sigma < 50.0 { 1 } else { 3 };
        let blurs = first + u32::try_from(seed % 3).unwrap();
        assert_eq!(grain(seed, sigma, blurs).read(), [], "page {seed}");
    }
}

/// A turned ITF of 2 to 3 px a module.
fn turned_itf(digits: &str, module: f64, tall: f64, degrees: f64) -> Vec<(Symbology, String)> {
    let at = (210.0, 100.0);
    let drawn = Drawn {
        module,
        tall,
        degrees,
        at,
        grown: 0.0,
    };
    Page::blank(420, 200).draw(&itf(digits), drawn).read()
}

#[test]
fn a_part_of_a_turned_itf_is_not_published_beside_the_whole_or_alone() {
    // a line that leaves the bars by their edge reads the first digits of
    // the symbol, as many pairs of them as it crosses
    for (digits, module, tall, degrees) in [
        ("00147975308642", 2.5, 40.0, 4.0),
        ("00739876543210", 2.0, 70.0, 4.0),
        ("00369938271605", 2.5, 70.0, 7.0),
    ] {
        assert_eq!(
            turned_itf(digits, module, tall, degrees),
            [(Symbology::Itf, digits.to_owned())]
        );
    }
    // where no row crosses the whole symbol it is read along its bars, and no
    // part of it is given for the number. Turned further, where the picture cuts
    // its first digits or its last, nothing is read
    for (digits, module, tall, degrees) in [
        ("00517913580247", 2.0, 40.0, 9.0),
        ("00591901234568", 2.5, 50.0, 10.0),
        ("01701716049383", 2.5, 50.0, 9.0),
    ] {
        assert_eq!(
            turned_itf(digits, module, tall, degrees),
            [(Symbology::Itf, digits.to_owned())]
        );
        for x in [90.0, 330.0] {
            let drawn = Drawn {
                module,
                tall,
                degrees: degrees + 20.0,
                at: (x, 100.0),
                grown: 0.0,
            };
            let cut = Page::blank(420, 200).draw(&itf(digits), drawn);
            assert_eq!(cut.read(), [], "{digits} at {x}");
        }
    }
}

#[test]
fn what_stands_beside_a_barcode_is_read_together() {
    // the EAN-13 is read on the small copy. At full size the bars of the ITF
    // show, and the QR Code does not: its modules are under two pixels wide.
    // Read without it, the page gave `00635660` too, the first digits of the
    // ITF, and no QR Code
    let (number, modules) = ean13("590123412345");
    let (digits, url) = ("0063566041", "https://qrcode-ai.com/en-US/label/0004915");
    let large = Drawn {
        module: 2.25,
        tall: 60.0,
        degrees: 0.0,
        at: (440.0, 290.0),
        grown: 0.0,
    };
    let small = Drawn {
        module: 2.0,
        tall: 50.0,
        degrees: 94.0,
        at: (640.0, 200.0),
        grown: 0.0,
    };
    let mut read = Page::blank(720, 400)
        .draw(&modules, large)
        .draw(&itf(digits), small)
        .draw_qr(url, 1.8, (114.0, 201.0))
        .blurred(1)
        .read();
    read.sort_by(|a, b| a.1.cmp(&b.1));
    assert_eq!(
        read,
        [
            (Symbology::Itf, digits.to_owned()),
            (Symbology::Ean13, number),
            (Symbology::QrCode, url.to_owned()),
        ]
    );
}

/// An EAN-13 of 50 pixels, its bars `grown`.
fn small_ean13(twelve: &str, module: f64, degrees: f64, grown: f64, blurs: u32) -> Page {
    let (_, modules) = ean13(twelve);
    let at = (130.0, 45.0);
    let drawn = Drawn {
        module,
        tall: 50.0,
        degrees,
        at,
        grown,
    };
    Page::blank(260, 90).draw(&modules, drawn).blurred(blurs)
}

#[test]
fn a_number_the_rows_light_contradicts_gives_way_to_the_one_printed() {
    // small bars printed thin or wide: the first row that reads says another
    // number, whose check digit is right; another row says the one printed
    for (number, degrees, grown, blurs) in [
        ("6503827160574", 1.0, -0.05, 0),
        ("8280123456935", 1.0, -0.25, 0),
    ] {
        let page = small_ean13(&number[..12], 1.25, degrees, grown, blurs);
        assert_eq!(page.read(), [(Symbology::Ean13, number.to_owned())]);
    }
    // no row says it: nothing, and not `4052345619221`, two 7s read as 1s
    // and an 8 as a 2
    let page = small_ean13("405234567928", 2.0, 1.0, 0.15, 1);
    assert_eq!(page.read(), []);
    // nor an EAN-8 made of its digits
    assert_eq!(small_ean13("012493827164", 2.0, 1.0, 0.2, 1).read(), []);
}

#[test]
fn a_wrong_number_of_light_bars_is_not_published() {
    // the pages of the test above that no row reads right, light on dark
    for (number, grown) in [("405234567928", 0.15), ("012493827164", 0.2)] {
        let page = small_ean13(number, 2.0, 1.0, grown, 1).inverted();
        assert_eq!(page.read(), [], "{number}");
    }
}

/// The left part of an EAN-13 in a picture that ends past its middle guard,
/// eight pixels tall, black on white, each edge of a bar moved by up to two
/// pixels. Its number, its size, where it is cut and the edges come from
/// `seed`, by the same sequence as the grain.
fn cut_ean13(mut seed: u64) -> (String, Page) {
    let mut below = |n: u64| {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        u32::try_from((seed >> 33) % n).unwrap()
    };
    let twelve = (0..9).fold("952".to_owned(), |digits, _| {
        format!("{digits}{}", below(10))
    });
    let (number, modules) = ean13(&twelve);
    let (scale, kept) = (4 + below(3), 53 + below(5));
    let kept = &modules[..usize::try_from(kept).unwrap()];
    // eleven light modules on the left, none added on the right
    let mut edge = |module: f64| (11.0 + module) * f64::from(scale) + f64::from(below(4)) - 1.0;
    let bars: Vec<(f64, f64)> = runs(kept)
        .into_iter()
        .map(|(from, to)| (edge(from), edge(to)))
        .collect();
    let width = (11 + u32::try_from(kept.len()).unwrap()) * scale;
    let mut page = Page::blank(width, 8);
    for (light, x) in page.light.iter_mut().zip((0..width).cycle()) {
        let x = f64::from(x);
        if bars.iter().any(|(from, to)| (*from..*to).contains(&x)) {
            *light = 0.0;
        }
    }
    (number, page)
}

#[test]
fn a_cut_ean13_is_not_the_upce_of_another_product() {
    // read from the cut to the left, the bars of these three have the digits,
    // the sets and the check digit of a UPC-E, on every row: `12339211`,
    // `02560218` and `18173215`
    for (seed, number) in [
        (209_597, "9521463333951"),
        (218_630, "9528530313168"),
        (394_749, "9527388773896"),
    ] {
        let (drawn, page) = cut_ean13(seed);
        assert_eq!(drawn, number);
        assert_eq!(page.read(), [], "{number}");
    }
}

#[test]
fn a_label_whose_lower_right_part_is_hidden_gives_one_number() {
    // the left half of these has the digits, the sets and the check digit of a
    // UPC-E: `15224529`, `15260739`, `15255939` and `15213259`. A tag hides the
    // right half of the rows from `below` on, which then hold that half alone,
    // with light after it, at every scale
    for (twelve, degrees, below) in [
        ("952245259791", 0.0, 150),
        ("952607390748", 0.0, 195),
        ("952559333788", 4.0, 150),
        ("952132576232", -6.0, 160),
    ] {
        let (number, page) = half_hidden_ean13(twelve, degrees, below);
        assert_eq!(page.read(), [(Symbology::Ean13, number)], "{twelve}");
    }
    // seven modules of its height are too few to read the EAN-13, and enough to
    // see that the UPC-E goes on
    let (_, page) = half_hidden_ean13("952245259791", 0.0, 65);
    assert_eq!(page.read(), []);
}

/// An EAN-13 of 210 pixels, 3 px a module, the right half of its rows from
/// `below` on hidden: from three modules past the middle of the label.
fn half_hidden_ean13(twelve: &str, degrees: f64, below: usize) -> (String, Page) {
    let (number, modules) = ean13(twelve);
    let drawn = Drawn {
        module: 3.0,
        tall: 210.0,
        degrees,
        at: (210.0, 150.0),
        grown: 0.0,
    };
    let mut page = Page::blank(420, 300).draw(&modules, drawn);
    let width = page.width as usize;
    for row in page.light.chunks_mut(width).skip(below) {
        row[220..].fill(255.0);
    }
    (number, page)
}

/// A Code 128 of 30 pixels.
fn small_code128(text: &str, module: f64, degrees: f64, noise: Option<(u64, f64)>) -> Page {
    let at = (150.0, 45.0);
    let drawn = Drawn {
        module,
        tall: 30.0,
        degrees,
        at,
        grown: 0.0,
    };
    let page = Page::blank(300, 90).draw(&code128(text), drawn);
    match noise {
        Some((seed, sigma)) => page.grain(seed, sigma),
        None => page,
    }
}

#[test]
fn a_false_row_of_a_code_128_does_not_hide_the_ones_that_say_what_is_drawn() {
    // the first row that reads says other characters, whose check character
    // is right by chance
    for (text, module, degrees, noise) in [
        ("MIMYS", 1.25, 3.0, None),
        ("MIMYS", 1.25, 2.0, Some((19, 20.0))),
        ("KGKWQSCUU", 1.375, 1.5, Some((263, 20.0))),
        ("HDHTNPZR", 1.25, 3.0, Some((1162, 10.0))),
    ] {
        let read = small_code128(text, module, degrees, noise).read();
        assert_eq!(read, [(Symbology::Code128, text.to_owned())]);
    }
}

/// A symbol with twelve modules of light at each end, in a picture no wider,
/// moved `aside` from the middle of it.
fn tiny(modules: &str, drawn: (f64, f64, f64, f64), aside: f64) -> Page {
    let (module, degrees, grown, tall) = drawn;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a small drawn picture"
    )]
    let width = ((count(modules.len()) + 24.0) * module).ceil() as u32;
    let drawn = Drawn {
        module,
        tall,
        degrees,
        at: (f64::from(width) / 2.0 + aside, 45.0),
        grown,
    };
    Page::blank(width, 90).draw(modules, drawn)
}

#[test]
fn characters_the_rows_light_contradicts_give_way_to_the_ones_printed() {
    // the rows that read say other characters, whose check character is
    // right, and the rows beside them say the same or look alike
    for (text, drawn, aside, grain, blurs) in [
        ("GRYZ", (1.3, 1.5, 0.05, 24.0), 0.0, None, 0),
        ("NLXGB", (1.3, 1.0, -0.25, 40.0), 0.5, None, 0),
        ("WQZQ", (2.0, 0.0, -0.15, 56.0), 0.5, Some(156_906), 0),
        ("SIAR", (1.5, 1.5, -0.2, 24.0), 0.75, Some(172_946), 1),
        ("QFLYLV", (1.25, 1.5, -0.15, 48.0), 0.75, Some(164_163), 0),
    ] {
        let mut page = tiny(&code128(text), drawn, aside);
        if let Some(seed) = grain {
            page = page.grain(seed, 15.0);
        }
        let read = page.blurred(blurs).read();
        assert_eq!(read, [(Symbology::Code128, text.to_owned())]);
    }
    // no row says them: nothing, and not the others
    for (text, drawn, aside, seed, sigma) in [
        ("NZOMDG", (1.25, 0.0, 0.0, 40.0), 0.75, 122_307, 5.0),
        ("GVGBWXO", (1.25, 3.0, 0.1, 24.0), 0.75, 159_917, 0.0),
    ] {
        let page = tiny(&code128(text), drawn, aside).grain(seed, sigma);
        assert_eq!(page.read(), [], "{text}");
    }
}

#[test]
fn the_first_character_of_a_turned_code_128_is_not_read_alone() {
    // `T` is the check character of `S`: a row that leaves the bars by their
    // edge after `ST` reads `S` alone, and the bars lie on beside it
    for (text, module, degrees, tall, grown, blurs, seed, at) in [
        ("STOCK-4827", 2.5, 12.0, 70.0, 0.0, 2, 1, (200.75, 70.75)),
        ("STOCK-4827", 2.625, 9.0, 50.0, -0.2, 2, 2, (200.0, 70.75)),
        ("STOCK-4827", 2.125, 11.5, 60.0, 0.0, 2, 4, (200.25, 70.0)),
        ("STORE 12", 1.875, 9.5, 60.0, 0.2, 0, 1, (200.0, 70.0)),
        ("STORE 12", 2.0, 14.0, 60.0, -0.1, 2, 2, (201.0, 70.5)),
    ] {
        let drawn = Drawn {
            module,
            tall,
            degrees,
            at,
            grown,
        };
        let page = Page::blank(400, 140).draw(&code128(text), drawn);
        let read = page.blurred(blurs).grain(seed, 12.0).read();
        // the whole of it, or nothing
        let part = read.iter().find(|(_, read)| read != text);
        assert_eq!(part, None, "{text} at {module}");
    }
}

#[test]
fn small_bars_one_row_alone_reads_are_kept_by_the_rows_beside_it() {
    // under two pixels a module no second line reads these: the light of
    // the rows beside is that of the row that did
    for (text, module, degrees, noise) in [
        ("YUYKEGQII", 1.375, 2.0, None),
        ("MIMYSUEWW", 1.375, 0.5, None),
        ("PLPBVXHZ", 1.25, 1.5, Some((4, 30.0))),
    ] {
        let read = small_code128(text, module, degrees, noise).read();
        assert_eq!(read, [(Symbology::Code128, text.to_owned())]);
    }
    // and the mean of the rows beside reads these numbers again, where none
    // of them does
    for (number, module, degrees, grown, blurs) in [
        ("6052222222313", 1.75, 2.0, 0.1, 0),
        ("3645925926041", 2.0, 2.0, -0.3, 1),
        ("2432592592881", 2.0, 2.0, -0.3, 1),
    ] {
        let page = small_ean13(&number[..12], module, degrees, grown, blurs);
        assert_eq!(page.read(), [(Symbology::Ean13, number.to_owned())]);
    }
}

#[test]
fn nothing_is_read_beside_the_codes_of_a_scene() {
    // each picture, the linear code read in it that nobody drew, and the
    // codes it holds
    for (name, picture, undrawn, drawn) in [
        // the first character of a turned symbol, whose second is its check
        // character
        (
            "code128-s-in-stock-4827.jpg",
            &include_bytes!("../../../fixtures/undrawn/code128-s-in-stock-4827.jpg")[..],
            (Symbology::Code128, "S"),
            &[
                (Symbology::QrCode, "https://qrcode-ai.com/sr-RS"),
                (Symbology::Code128, "STOCK-4827"),
            ][..],
        ),
        (
            "code39-y-in-a-market-scene.jpg",
            include_bytes!("../../../fixtures/undrawn/code39-y-in-a-market-scene.jpg"),
            (Symbology::Code39, "Y"),
            &[
                (Symbology::QrCode, "https://qrcode-ai.com/bg-BG"),
                (Symbology::Ean13, "2400612002405"),
                (Symbology::DataMatrix, "SHTAYGA-07"),
                (Symbology::Aztec, "EUR 14,00"),
                (Symbology::Code128, "48120612"),
            ],
        ),
        (
            "itf-638136-in-a-market-scene.jpg",
            include_bytes!("../../../fixtures/undrawn/itf-638136-in-a-market-scene.jpg"),
            (Symbology::Itf, "638136"),
            &[
                (Symbology::QrCode, "https://qrcode-ai.com/de-DE"),
                (Symbology::DataMatrix, "KISTE-07"),
                (Symbology::Aztec, "BEZAHLT 14,50"),
                (Symbology::Ean13, "2400612002405"),
                (Symbology::Code128, "48120612"),
            ],
        ),
        // the lines of the frames drawn over the codes
        (
            "codabar-21-in-drawn-frames.webp",
            include_bytes!("../../../fixtures/undrawn/codabar-21-in-drawn-frames.webp"),
            (Symbology::Codabar, "21"),
            &[
                (Symbology::QrCode, "https://qrcode-ai.com/nl-NL"),
                (Symbology::DataMatrix, "KRAT-07"),
                (Symbology::Aztec, "BETAALD 19,05"),
                (Symbology::Code128, "48120612"),
                (Symbology::Ean13, "2400612002405"),
            ],
        ),
    ] {
        let mut config = ScanProfile::Full.config();
        config.budget_ms = None;
        config.score_depth = ScoreDepth::Off;
        let read: Vec<(Symbology, String)> = Scanner::builder()
            .profile(ScanProfile::Custom(config))
            .build()
            .scan(ImageInput::encoded(picture))
            .unwrap()
            .detections
            .into_iter()
            .map(|d| (d.symbology, d.content.text))
            .collect();
        let of = |(symbology, text): (Symbology, &str)| (symbology, text.to_owned());
        assert!(!read.contains(&of(undrawn)), "{name}: {read:?}");
        let left: Vec<_> = read
            .iter()
            .filter(|read| !drawn.iter().any(|drawn| **read == of(*drawn)))
            .collect();
        assert!(left.is_empty(), "{name}: {left:?}");
        let missed = drawn.iter().find(|drawn| !read.contains(&of(**drawn)));
        assert_eq!(missed, None, "{name}: {read:?}");
    }
}
