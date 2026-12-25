//! A number drawn as a GS1 `DataBar` comes back or does not: never as another
//! one, whatever the symbology that would say it. Each of its bars runs the
//! whole height of the symbol, so a reader of another symbology that finds
//! digits in them finds the same on every row. Public API only. Every symbol
//! is drawn here, synthetic, from numbers of a fixed generator.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use qrcode_barcode_scanner::{ImageInput, ScanProfile, Scanner, ScoreDepth, Symbology};

/// Each way to share `modules` among `elements` of 1 to `widest` modules, in
/// the order in which a character counts them; with `narrow`, only those with
/// an element of one module.
fn shared(modules: usize, elements: usize, widest: usize, narrow: bool) -> Vec<Vec<usize>> {
    if elements == 1 {
        let one = (1..=widest).contains(&modules) && (!narrow || modules == 1);
        return if one { vec![vec![modules]] } else { vec![] };
    }
    (1..=widest.min(modules + 1 - elements))
        .flat_map(|width| {
            shared(modules - width, elements - 1, widest, narrow && width > 1)
                .into_iter()
                .map(move |rest| [&[width][..], &rest].concat())
        })
        .collect()
}

/// The modules of one kind of element of a group of values: how many they
/// share, the widest one, and how many ways the standard counts.
type Share = (usize, usize, usize);

/// A kind of character: its elements by two, the groups of its values (odd
/// elements, then even ones), whether the odd ones are counted last, and
/// which of the two always have an element of one module.
struct Kind {
    elements: usize,
    groups: &'static [(Share, Share)],
    odd_is_slow: bool,
    narrow_is_odd: bool,
}

impl Kind {
    /// The widths of the character that says `value`, odd and even in turn,
    /// from the outside to the finder.
    fn widths(&self, mut value: usize) -> Vec<usize> {
        let mut groups = self.groups.iter();
        let (odd, even) = loop {
            let (odd, even) = groups.next().expect("no character has this value");
            if value < odd.2 * even.2 {
                break (odd, even);
            }
            value -= odd.2 * even.2;
        };
        let (odd_way, even_way) = if self.odd_is_slow {
            (value / even.2, value % even.2)
        } else {
            (value % odd.2, value / odd.2)
        };
        let ways = |share: &Share, way: usize, narrow: bool| {
            shared(share.0, self.elements, share.1, narrow).swap_remove(way)
        };
        let odd = ways(odd, odd_way, self.narrow_is_odd);
        let even = ways(even, even_way, !self.narrow_is_odd);
        odd.into_iter()
            .zip(even)
            .flat_map(|(a, b)| [a, b])
            .collect()
    }
}

/// The outside characters of an omnidirectional symbol, of 16 modules, and
/// the inside ones, of 15 (ISO/IEC 24724).
const OUTSIDE: Kind = Kind {
    elements: 4,
    groups: &[
        ((12, 8, 161), (4, 1, 1)),
        ((10, 6, 80), (6, 3, 10)),
        ((8, 4, 31), (8, 5, 34)),
        ((6, 3, 10), (10, 6, 70)),
        ((4, 1, 1), (12, 8, 126)),
    ],
    odd_is_slow: true,
    narrow_is_odd: false,
};
const INSIDE: Kind = Kind {
    elements: 4,
    groups: &[
        ((5, 2, 4), (10, 7, 84)),
        ((7, 4, 20), (8, 5, 35)),
        ((9, 6, 48), (6, 3, 10)),
        ((11, 8, 81), (4, 1, 1)),
    ],
    odd_is_slow: false,
    narrow_is_odd: true,
};
const FINDERS: [[usize; 5]; 9] = [
    [3, 8, 2, 1, 1],
    [3, 5, 5, 1, 1],
    [3, 3, 7, 1, 1],
    [3, 1, 9, 1, 1],
    [2, 7, 4, 1, 1],
    [2, 5, 6, 1, 1],
    [2, 3, 8, 1, 1],
    [1, 5, 7, 1, 1],
    [1, 3, 9, 1, 1],
];
/// The two characters of a limited symbol, of 26 modules.
const LIMITED: Kind = Kind {
    elements: 7,
    groups: &[
        ((17, 6, 6538), (9, 3, 28)),
        ((13, 5, 875), (13, 4, 728)),
        ((9, 3, 28), (17, 6, 6454)),
        ((15, 5, 2415), (11, 4, 203)),
        ((11, 4, 203), (15, 5, 2408)),
        ((19, 8, 17094), (7, 1, 1)),
        ((7, 1, 1), (19, 8, 16632)),
    ],
    odd_is_slow: true,
    narrow_is_odd: false,
};

/// The check value of `characters`: each width times a power of 3.
fn weighed(characters: &[&[usize]], modulus: usize) -> usize {
    let mut power = 1;
    let mut sum = 0;
    for width in characters.iter().copied().flatten() {
        sum += power * width;
        power = power * 3 % modulus;
    }
    sum % modulus
}

/// The modules of elements that alternate, the first one light.
fn modules(widths: &[usize]) -> Vec<bool> {
    let element = |(i, width): (usize, &usize)| vec![i % 2 == 1; *width];
    widths.iter().enumerate().flat_map(element).collect()
}

/// The row of a GS1 `DataBar` Omnidirectional that carries `gtin`, whose
/// check digit the symbol leaves out.
fn omnidirectional(gtin: &str) -> Vec<bool> {
    let value: usize = gtin[..13].parse().unwrap();
    let (left, right) = (value / (2841 * 1597), value % (2841 * 1597));
    let [first, fourth] = [left / 1597, right / 1597].map(|value| OUTSIDE.widths(value));
    let [second, third] = [left % 1597, right % 1597].map(|value| INSIDE.widths(value));
    let mut check = weighed(&[&first, &second, &fourth, &third], 79);
    check += usize::from(check >= 8);
    check += usize::from(check >= 72);
    let mut row = vec![1, 1];
    row.extend(&first);
    row.extend(FINDERS[check / 9]);
    row.extend(second.iter().rev());
    row.extend(&third);
    row.extend(FINDERS[check % 9].iter().rev());
    row.extend(fourth.iter().rev());
    row.extend([1, 1]);
    modules(&row)
}

/// The row of a GS1 `DataBar` Limited that carries `gtin`, whose first digit
/// is 0 or 1.
fn limited(gtin: &str) -> Vec<bool> {
    let value: usize = gtin[..13].parse().unwrap();
    let [left, right] = [value / 2_013_571, value % 2_013_571].map(|value| LIMITED.widths(value));
    // the 89 patterns of the check character, of the 441 there would be
    let patterns: Vec<usize> = [
        0..44,
        45..46,
        52..53,
        57..58,
        63..67,
        73..80,
        82..83,
        126..131,
        132..133,
        141..147,
        210..218,
        220..221,
        316..321,
        322..324,
        326..327,
        337..338,
    ]
    .into_iter()
    .flatten()
    .collect();
    let pattern = patterns[weighed(&[&left, &right], 89)];
    let ways = shared(8, 6, 3, false);
    let check = ways[pattern / 21].iter().zip(&ways[pattern % 21]);
    let mut row = vec![1, 1];
    row.extend(&left);
    row.extend(check.flat_map(|(odd, even)| [odd, even]));
    row.extend([1, 1]);
    row.extend(&right);
    row.extend([1, 1, 5]);
    modules(&row)
}

/// What the full profile reads, with no wall clock, of `row` drawn `tall`
/// modules high at `scale` pixels a module, eleven light ones on every side.
fn read(row: &[bool], tall: usize, scale: usize) -> Vec<(Symbology, String)> {
    let (width, height) = ((row.len() + 22) * scale, (tall + 22) * scale);
    let dark = |x: usize, y: usize| {
        let module = |at: usize| (at / scale).checked_sub(11);
        module(y).is_some_and(|y| y < tall)
            && module(x).is_some_and(|x| row.get(x).copied().unwrap_or(false))
    };
    let luma: Vec<u8> = (0..width * height)
        .map(|i| if dark(i % width, i / width) { 0 } else { 255 })
        .collect();
    let mut config = ScanProfile::Full.config();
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
        .map(|d| (d.symbology, d.content.text))
        .collect()
}

/// Thirteen digits and their check digit, the first one 0: a 64-bit linear
/// congruential sequence, a digit from its high bits.
fn gtins(mut seed: u64) -> impl Iterator<Item = String> {
    std::iter::repeat_with(move || {
        let mut digits: Vec<u32> = (0..13)
            .map(|_| {
                seed = seed
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                u32::try_from((seed >> 33) % 10).unwrap()
            })
            .collect();
        digits[0] = 0;
        let sum: u32 = digits.iter().step_by(2).map(|d| 3 * d).sum::<u32>()
            + digits.iter().skip(1).step_by(2).sum::<u32>();
        digits.push((10 - sum % 10) % 10);
        digits.iter().map(ToString::to_string).collect()
    })
}

/// How many times `gtin`, drawn as `row`, was read at 3, 4 and 6 pixels a
/// module; nothing else may be read.
fn times_read(gtin: &str, row: &[bool], tall: usize) -> usize {
    [3, 4, 6]
        .into_iter()
        .filter(|scale| {
            let found = read(row, tall, *scale);
            let wrong: Vec<_> = found
                .iter()
                .filter(|(_, text)| !text.contains(gtin))
                .collect();
            assert!(wrong.is_empty(), "{gtin} at {scale} px: {found:?}");
            !found.is_empty()
        })
        .count()
}

#[test]
fn an_omnidirectional_databar_comes_back_or_not_at_all() {
    let read: usize = gtins(1)
        .take(60)
        .map(|gtin| times_read(&gtin, &omnidirectional(&gtin), 33))
        .sum();
    assert_eq!(read, 126, "of 180");
}

#[test]
fn a_limited_databar_comes_back_or_not_at_all() {
    let read: usize = gtins(2)
        .take(60)
        .map(|gtin| times_read(&gtin, &limited(&gtin), 10))
        .sum();
    assert_eq!(read, 180);
}

#[test]
fn the_bars_of_a_databar_are_no_ean8_and_no_upce() {
    // numbers whose bars give eight digits with a right check digit, on
    // every row, at one size or more: another product's
    for (gtin, tall) in [
        ("09520155923456", 33),
        ("09524691773865", 13),
        ("09526086129639", 13),
        ("09525975137885", 13),
        ("09520727343019", 13),
    ] {
        times_read(gtin, &omnidirectional(gtin), tall);
    }
    let gtin = "09524644862714";
    assert_eq!(times_read(gtin, &limited(gtin), 10), 3);
}
