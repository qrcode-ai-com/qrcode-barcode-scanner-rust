//! A retail symbol cropped to its bars reads as the whole one does, though the
//! readers ask for light before and after it, which the picture no longer
//! holds; what is left of a symbol that the picture cuts is not the number of
//! another product. Public API only. Every symbol is drawn here, synthetic.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use qrcode_barcode_scanner::{ImageInput, ScanProfile, Scanner, ScoreDepth, Symbology};

/// Symbols that end on a guard, their number, and their modules.
const SYMBOLS: [(Symbology, &str, &str); 4] = [
    (
        Symbology::Ean13,
        "4006381333931",
        "10100011010100111010111101111010001001011001101010100001010000101000010111010010000101100110101",
    ),
    (
        Symbology::UpcA,
        "036000291452",
        "10100011010111101010111100011010001101000110101010110110011101001100110101110010011101101100101",
    ),
    (
        Symbology::Ean8,
        "96385074",
        "1010001011010111101111010110111010101001110111001010001001011100101",
    ),
    (
        Symbology::UpcE,
        "01234565",
        "101011001100100110111101001110101110010101111010101",
    ),
];

/// How a symbol is drawn: pixels a module, turned a quarter, light bars.
#[derive(Debug, Clone, Copy)]
struct Drawn {
    scale: usize,
    turned: bool,
    light: bool,
}

/// Upright, dark bars.
const fn upright(scale: usize) -> Drawn {
    Drawn {
        scale,
        turned: false,
        light: false,
    }
}

/// A symbology, a text, and where the read starts and ends along the bars.
type Read = (Symbology, String, f32, f32);

/// What `profile` reads, without a time limit, of `modules` 40 modules tall
/// between `before` and `after` light ones.
fn read_in(
    profile: ScanProfile,
    modules: &str,
    (before, after): (usize, usize),
    drawn: Drawn,
) -> Vec<Read> {
    let row = [&"0".repeat(before), modules, &"0".repeat(after)].concat();
    let row = row.bytes().map(|module| module == b'1');
    let row: Vec<bool> = row
        .flat_map(|bar| std::iter::repeat_n(bar, drawn.scale))
        .collect();
    read_row(profile, &row, 40 * drawn.scale, drawn)
}

/// The same of a picture whose rows are all `row`, a bar where it holds, and
/// `across` of them.
fn read_row(profile: ScanProfile, row: &[bool], across: usize, drawn: Drawn) -> Vec<Read> {
    let Drawn { turned, light, .. } = drawn;
    let (width, height) = if turned {
        (across, row.len())
    } else {
        (row.len(), across)
    };
    let luma: Vec<u8> = (0..width * height)
        .map(|i| row[if turned { i / width } else { i % width }])
        .map(|bar| if bar == light { 255 } else { 0 })
        .collect();
    let mut config = profile.config();
    config.budget_ms = None;
    config.score_depth = ScoreDepth::Off;
    let [width, height] = [width, height].map(|side| u32::try_from(side).unwrap());
    Scanner::builder()
        .profile(ScanProfile::Custom(config))
        .build()
        .scan(ImageInput::luma8(&luma, width, height))
        .unwrap()
        .detections
        .into_iter()
        .map(|d| {
            let points = &d.occurrences[0].geometry.points;
            let along = points.iter().map(|p| if turned { p.y } else { p.x });
            let (first, last) = along.fold((f32::MAX, f32::MIN), |(first, last), at| {
                (first.min(at), last.max(at))
            });
            (d.symbology, d.content.text, first, last)
        })
        .collect()
}

/// The same, in the full profile.
fn read(modules: &str, light: (usize, usize), drawn: Drawn) -> Vec<Read> {
    read_in(ScanProfile::Full, modules, light, drawn)
}

/// A quiet zone.
const QUIET: usize = 11;

/// Where a symbology reads without its quiet zone: at both ends, or at either.
fn crops(symbology: Symbology) -> &'static [(usize, usize)] {
    match symbology {
        Symbology::Ean13 | Symbology::UpcA => &[(0, 0), (0, QUIET), (QUIET, 0), (2, 1)],
        _ => &[(0, QUIET), (QUIET, 0), (2, QUIET), (QUIET, 2)],
    }
}

#[test]
fn a_symbol_cropped_to_its_bars_reads_in_its_place() {
    for (symbology, number, modules) in SYMBOLS {
        // a UPC-E is read again at three quarters of its size: at 2 px a
        // module it is not, quiet zone or not
        let smallest = if symbology == Symbology::UpcE { 3 } else { 2 };
        for scale in [2, 3, 4, 6].into_iter().filter(|scale| *scale >= smallest) {
            for (turned, light) in [(false, false), (true, false), (false, true)] {
                let drawn = Drawn {
                    scale,
                    turned,
                    light,
                };
                let whole = read(modules, (QUIET, QUIET), drawn);
                let [(_, text, start, end)] = &whole[..] else {
                    panic!("{number} {drawn:?}: {whole:?}");
                };
                assert_eq!(text, number, "{drawn:?}");
                for &(before, after) in crops(symbology) {
                    let case = format!("{number} {drawn:?}, {before} and {after}");
                    let cropped = read(modules, (before, after), drawn);
                    let [(own, text, first, last)] = &cropped[..] else {
                        panic!("{case}: {cropped:?}");
                    };
                    assert_eq!((own, text.as_str()), (&symbology, number), "{case}");
                    #[expect(clippy::cast_precision_loss, reason = "a few pixels")]
                    let moved = ((QUIET - before) * scale) as f32;
                    for (cropped, whole) in [(first, start), (last, end)] {
                        let away = (cropped + moved - whole).abs();
                        assert!(away <= 1.0, "{case}: {away} px");
                    }
                }
            }
        }
    }
}

#[test]
fn every_profile_reads_a_cropped_symbol() {
    for profile in [ScanProfile::Frame, ScanProfile::Fast, ScanProfile::Full] {
        for (symbology, number, modules) in SYMBOLS {
            for &light in crops(symbology) {
                let read = read_in(profile.clone(), modules, light, upright(3));
                let read: Vec<_> = read.iter().map(|r| (r.0, r.1.as_str())).collect();
                assert_eq!(read, [(symbology, number)], "{profile:?} {light:?}");
            }
        }
    }
}

#[test]
fn a_cropped_symbol_reads_upside_down() {
    for (symbology, number, modules) in SYMBOLS {
        let turned: String = modules.chars().rev().collect();
        for scale in [3, 4, 6] {
            for &light in crops(symbology) {
                let read = read(&turned, light, upright(scale));
                let read: Vec<_> = read.iter().map(|r| (r.0, r.1.as_str())).collect();
                assert_eq!(read, [(symbology, number)], "{light:?} at {scale} px");
            }
        }
    }
}

#[test]
fn a_short_symbol_with_no_light_at_either_end_is_not_read() {
    // the middle of a longer symbol, cut at both ends, has the same bars
    for (symbology, number, modules) in SYMBOLS {
        if matches!(symbology, Symbology::Ean8 | Symbology::UpcE) {
            for scale in [2, 3, 4, 6] {
                let read = read(modules, (0, 0), upright(scale));
                assert_eq!(read, [], "{number} at {scale} px");
            }
        }
    }
}

#[test]
fn bars_the_edge_of_a_picture_cuts_do_not_hide_the_symbol_beside_them() {
    // two bars at the left edge, as wide as the space between them: with
    // light before them they are a start guard, and no number follows
    for (symbology, number, modules) in SYMBOLS {
        for wide in [3, 4, 6] {
            let edge = ["1", "0", "1"].map(|bar| bar.repeat(wide)).concat();
            let row = format!("{edge}{}{modules}", "0".repeat(QUIET));
            let read = read(&row, (0, QUIET), upright(3));
            let read: Vec<_> = read.iter().map(|r| (r.0, r.1.as_str())).collect();
            assert_eq!(read, [(symbology, number)], "bars of {wide} modules");
        }
    }
}

#[test]
fn a_symbol_the_picture_cuts_is_not_read() {
    // one to eight modules of either end left out of the picture, the other
    // end cropped to its bars or not
    for (_, number, modules) in SYMBOLS {
        for cut in 1..=8 {
            for light in [0, QUIET] {
                let (start, end) = (&modules[cut..], &modules[..modules.len() - cut]);
                for (part, light) in [(start, (0, light)), (end, (light, 0))] {
                    let read = read(part, light, upright(3));
                    assert_eq!(read, [], "{number} without {cut} modules, {light:?}");
                }
            }
        }
    }
}

/// The modules of the digits 0 to 9 in the odd set of an EAN's left half.
const ODD: [&str; 10] = [
    "0001101", "0011001", "0010011", "0111101", "0100011", "0110001", "0101111", "0111011",
    "0110111", "0001011",
];

/// The sets of the left half of an EAN-13, by its first digit: `1` for an
/// even one. Those of 1 to 9 are also the sets of a UPC-E of number system 1,
/// by its check digit.
const SETS: [&str; 10] = [
    "000000", "001011", "001101", "001110", "010011", "011001", "011100", "010101", "010110",
    "011010",
];

/// `modules` with dark and light changed over: a digit of the right half.
fn right(digit: usize) -> String {
    let other = |module| if module == '1' { '0' } else { '1' };
    ODD[digit].chars().map(other).collect()
}

/// The check digit of the digits before it.
fn check_digit(digits: &[usize]) -> usize {
    let weighed = digits.iter().rev().enumerate();
    let sum: usize = weighed.map(|(i, d)| d * [3, 1][i % 2]).sum();
    (10 - sum % 10) % 10
}

/// The modules of an EAN-13 led by `first` whose other digits are `left` and
/// `right_half`.
fn ean13(first: usize, left: &[usize], right_half: &[usize]) -> String {
    let left: String = left
        .iter()
        .zip(SETS[first].chars())
        .map(|(digit, set)| match set {
            '0' => ODD[*digit].to_owned(),
            _ => right(*digit).chars().rev().collect(),
        })
        .collect();
    let right_half: String = right_half.iter().map(|digit| right(*digit)).collect();
    format!("101{left}01010{right_half}101")
}

/// Digits drawn from a seed.
struct Digits(u64);

impl Digits {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from((self.0 >> 20) % n as u64).unwrap()
    }

    fn take(&mut self, n: usize) -> Vec<usize> {
        (0..n).map(|_| self.below(10)).collect()
    }
}

/// `modules` and the same upside down.
fn both_ways(modules: &str) -> [String; 2] {
    [modules.to_owned(), modules.chars().rev().collect()]
}

#[test]
fn the_left_half_of_an_ean13_is_not_the_number_of_another_product() {
    // `six` after a first digit that is the check digit of the UPC-E
    // `1 six`: up to the first bar past its middle guard, the EAN-13 has the
    // bars of that UPC-E
    let mut digits = Digits(20_261_224);
    let mut asked = 0;
    while asked < 6 {
        let six = digits.take(6);
        let (d, last) = (&six, six[5]);
        let upca = match last {
            0..=2 => [1, d[0], d[1], last, 0, 0, 0, 0, d[2], d[3], d[4]],
            3 => [1, d[0], d[1], d[2], 0, 0, 0, 0, 0, d[3], d[4]],
            4 => [1, d[0], d[1], d[2], d[3], 0, 0, 0, 0, 0, d[4]],
            _ => [1, d[0], d[1], d[2], d[3], d[4], 0, 0, 0, 0, last],
        };
        let first = check_digit(&upca);
        if first == 0 {
            continue;
        }
        asked += 1;
        let mut number = [&[first][..], &six, &digits.take(5)].concat();
        number.push(check_digit(&number));
        let modules = ean13(first, &number[1..7], &number[7..]);
        for to in 50..=52 {
            for light in [0, QUIET] {
                let [part, upside_down] = both_ways(&modules[..to]);
                for (part, light) in [(part, (light, 0)), (upside_down, (0, light))] {
                    let read = read(&part, light, upright(4));
                    assert_eq!(read, [], "{number:?}, {to} modules, {light:?}");
                }
            }
        }
    }
}

#[test]
fn the_middle_of_a_upca_is_not_the_number_of_another_product() {
    // cut in its second digit, a 0 or a 3, and in its eleventh, a 4 or a 6:
    // the bars left are those of the EAN-8 its eight digits between make
    let mut digits = Digits(20_261_227);
    for (second, eleventh) in [(0, 4), (0, 6), (3, 4), (3, 6)] {
        let mut eight = digits.take(7);
        eight.push(check_digit(&eight));
        let mut number = [&digits.take(1)[..], &[second], &eight, &[eleventh]].concat();
        number.push(check_digit(&number));
        let modules = ean13(0, &number[..6], &number[6..]);
        let last = modules.len();
        assert!(modules[14..].starts_with("101"), "{number:?}");
        assert!(modules[..last - 14].ends_with("101"), "{number:?}");
        for (from, to, light) in [
            // cut at both ends, at one, and at one with some of the light its
            // next bar follows
            (14, last - 14, (0, 0)),
            (14, last, (0, QUIET)),
            (0, last - 14, (QUIET, 0)),
            (14, last - 11, (0, 0)),
        ] {
            for scale in [2, 3, 4] {
                let read = read(&modules[from..to], light, upright(scale));
                assert_eq!(read, [], "{number:?} {from} to {to} at {scale} px");
            }
        }
    }
}

#[test]
fn a_symbol_cut_anywhere_gives_no_other_number() {
    // a small sample of a larger measure: numbers at random, cut at random by
    // either edge of the picture
    let mut digits = Digits(8_051_990);
    for _ in 0..12 {
        let mut long = digits.take(12);
        long.push(check_digit(&long));
        let retail = ean13(long[0], &long[1..7], &long[7..]);
        long[0] = 0;
        long[12] = check_digit(&long[..12]);
        let upca = ean13(0, &long[1..7], &long[7..]);
        let mut short = digits.take(7);
        short.push(check_digit(&short));
        let [left, right_half] = [&short[..4], &short[4..]];
        let left: String = left.iter().map(|digit| ODD[*digit]).collect();
        let right_half: String = right_half.iter().map(|digit| right(*digit)).collect();
        let ean8 = format!("101{left}01010{right_half}101");
        for modules in [&retail, &upca, &ean8] {
            let kept = 20 + digits.below(modules.len() - 21);
            let scale = 3 + digits.below(2);
            let (start, end) = (&modules[..kept], &modules[modules.len() - kept..]);
            for (part, light) in [(start, (QUIET, 0)), (end, (0, QUIET)), (start, (0, 0))] {
                let read = read(part, light, upright(scale));
                assert_eq!(read, [], "{kept} modules of {modules}, {light:?}");
            }
        }
    }
}

#[test]
fn digits_inside_a_upca_printed_thin_are_not_an_ean8() {
    // the second digit is a 0, the third to the tenth have the check digit of
    // an EAN-8. Bars printed thin leave its spaces wide enough for the three
    // modules of light a reader asks for, where the picture cuts two to ten
    // modules of the UPC-A and leaves its other margin whole
    const SCALE: usize = 5;
    for (number, inside) in [
        ("006312502362", "63125023"),
        ("101766697869", "17666978"),
        ("002893501862", "28935018"),
    ] {
        let digits: Vec<usize> = number.bytes().map(|d| usize::from(d - b'0')).collect();
        assert!(number[2..].starts_with(inside));
        assert_eq!(check_digit(&digits[2..9]), digits[9], "{number}");
        assert_eq!(check_digit(&digits[..11]), digits[11], "{number}");
        let modules = ean13(0, &digits[..6], &digits[6..]);
        let bar = |at: usize| modules.as_bytes().get(at) == Some(&b'1');
        // a bar ends two pixels before its last module does
        let row: Vec<bool> = (0..modules.len() * SCALE)
            .map(|x| bar(x / SCALE) && (bar(x / SCALE + 1) || x % SCALE < 3))
            .collect();
        let quiet = [false; QUIET * SCALE];
        for cut in 2 * SCALE..=10 * SCALE {
            for row in [
                [&row[cut..], &quiet[..]].concat(),
                [&quiet[..], &row[..row.len() - cut]].concat(),
            ] {
                let read = read_row(ScanProfile::Full, &row, 30 * SCALE, upright(SCALE));
                assert_eq!(read, [], "{number} without {cut} px");
            }
        }
        // whole, it is read
        let row = [&quiet[..], &row, &quiet].concat();
        let read = read_row(ScanProfile::Full, &row, 30 * SCALE, upright(SCALE));
        let read: Vec<_> = read.iter().map(|r| (r.0, r.1.as_str())).collect();
        assert_eq!(read, [(Symbology::UpcA, number)]);
    }
}
