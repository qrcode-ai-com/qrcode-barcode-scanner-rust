//! An EAN-13 whose bars end under two pixels a module, in a picture made
//! smaller for the readers or not: some of its bars fall on one pixel, some on
//! two, and a reader can take several digits for others, with a check digit
//! that is right. The light of the row tells (spec/07 § Acceptance, rule 3):
//! the scan of such a picture gives the number drawn or none. Public API only.
//! Every symbol is drawn here, synthetic.

#![allow(
    clippy::unwrap_used,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss
)]

use qrcode_barcode_scanner::{ImageInput, ScanProfile, Scanner, ScoreDepth, Symbology};

/// The modules of the digits 0 to 9 in the odd set of the left half.
const ODD: [&str; 10] = [
    "0001101", "0011001", "0010011", "0111101", "0100011", "0110001", "0101111", "0111011",
    "0110111", "0001011",
];

/// The sets of the left half of a number that starts with a 9: `1` for an
/// even one.
const SETS_OF_9: &str = "011010";

/// The modules of `number`, an EAN-13 that starts with a 9: `true` for a bar.
fn modules(number: &str) -> Vec<bool> {
    let other = |module| if module == '1' { '0' } else { '1' };
    let odd = |digit: char| ODD[digit.to_digit(10).unwrap() as usize].chars();
    let digits: Vec<char> = number.strip_prefix('9').unwrap().chars().collect();
    let left = digits[..6].iter().zip(SETS_OF_9.chars());
    let left = left.map(|(digit, set)| match set {
        '0' => odd(*digit).collect(),
        _ => odd(*digit).rev().map(other).collect::<String>(),
    });
    let left: String = left.collect();
    let right: String = digits[6..]
        .iter()
        .flat_map(|d| odd(*d).map(other))
        .collect();
    format!("101{left}01010{right}101")
        .chars()
        .map(|module| module == '1')
        .collect()
}

/// A symbol in its picture, with nothing beside it.
#[derive(Debug, Clone, Copy)]
struct Drawn {
    number: &'static str,
    /// Pixels of the picture along the bars' row.
    width: usize,
    /// Where the first bar starts, and pixels a module.
    start: f64,
    module: f64,
    /// Bars moved to whole pixels, as a printer or a viewer without smoothing
    /// draws them; otherwise a pixel holds the share of ink that covers it.
    whole: bool,
    /// The picture is upside down.
    turned: bool,
}

/// The numbers that a scan reads in the picture, without a time limit.
fn read(profile: ScanProfile, drawn: Drawn) -> Vec<(Symbology, String)> {
    let modules = modules(drawn.number);
    let mut row = vec![255.0; drawn.width];
    let mut from = 0;
    while from < modules.len() {
        let mut to = from + 1;
        while modules.get(to) == Some(&modules[from]) {
            to += 1;
        }
        if modules[from] {
            let edge = |module: usize| {
                let edge = drawn.start + module as f64 * drawn.module;
                if drawn.whole { edge.round() } else { edge }
            };
            let (first, last) = (edge(from), edge(to));
            for (x, light) in row.iter_mut().enumerate() {
                let covered = last.min(x as f64 + 1.0) - first.max(x as f64);
                *light -= 223.0 * covered.max(0.0);
            }
        }
        from = to;
    }
    let mut row: Vec<u8> = row.iter().map(|light| light.round() as u8).collect();
    if drawn.turned {
        row.reverse();
    }
    let (margin, bars) = (
        (8.0 * drawn.module) as usize,
        (40.0 * drawn.module) as usize,
    );
    let blank = vec![255; drawn.width * margin];
    let luma = [&blank[..], &row.repeat(bars), &blank].concat();
    let mut config = profile.config();
    config.budget_ms = None;
    config.score_depth = ScoreDepth::Off;
    let [width, height] = [drawn.width, 2 * margin + bars].map(|side| side as u32);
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

/// Drawings that gave another number, with a right check digit.
const TAKEN_FOR_ANOTHER: [(Drawn, &str); 7] = [
    // four or five digits taken for others, in the way the number is read
    (
        drawn("9506008970815", 2189, 386.1, 1.4597, true, false),
        "6506668970715",
    ),
    (
        drawn("9506001532966", 2607, 614.11, 1.5085, false, false),
        "9506001572986",
    ),
    (
        drawn("9506003918362", 2634, 164.19, 1.5044, true, true),
        "9506003217762",
    ),
    // the same, refused on the picture and read again on its copy in black
    // and white, which has lost the light that told
    (
        drawn("9506001623602", 3697, 119.27, 3.362, true, true),
        "1586001623602",
    ),
    // the right half read from the other end, as the left half of a number
    (
        drawn("9506002114949", 1805, 1626.27, 1.3495, false, false),
        "7848421108607",
    ),
    (
        drawn("9506001889947", 1541, 1155.71, 1.281, false, true),
        "6149900404601",
    ),
    (
        drawn("9506008970167", 3667, 3368.23, 2.4058, true, false),
        "6561018004601",
    ),
];

const fn drawn(
    number: &'static str,
    width: usize,
    start: f64,
    module: f64,
    whole: bool,
    turned: bool,
) -> Drawn {
    Drawn {
        number,
        width,
        start,
        module,
        whole,
        turned,
    }
}

#[test]
fn small_bars_give_their_number_or_none() {
    let mut others = Vec::new();
    for profile in [ScanProfile::Fast, ScanProfile::Full] {
        for (drawn, _) in TAKEN_FOR_ANOTHER {
            let own = (Symbology::Ean13, drawn.number.to_owned());
            let read = read(profile.clone(), drawn);
            let read = read.into_iter().filter(|read| *read != own);
            others.extend(read.map(|(_, text)| (drawn.number, text, profile.clone())));
        }
    }
    assert_eq!(others, []);
}

#[test]
fn the_same_numbers_read_where_a_module_has_its_two_pixels() {
    // the rule refuses what the row denies, not a number: each of them reads
    // at the same place of its picture, the bars a little larger
    for profile in [ScanProfile::Fast, ScanProfile::Full] {
        for (mut drawn, _) in TAKEN_FOR_ANOTHER {
            drawn.module = 2.0;
            drawn.width = 1200;
            drawn.start = 400.0;
            let read = read(profile.clone(), drawn);
            let own = (Symbology::Ean13, drawn.number.to_owned());
            assert_eq!(read, [own], "{profile:?}: {drawn:?}");
        }
    }
}
