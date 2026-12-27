//! A retail symbol that the edge of the picture leaves without its quiet zone
//! (07-pipeline § Acceptance, rule 3).
//!
//! The UPC/EAN readers of rxing ask for light before the first bar and past
//! the last one, and a picture cropped to its bars holds none. Light added
//! around such a picture lets them read it, and also lets them read what is
//! left of a symbol that the picture cuts: they look for the guards further
//! along the row, past bars they have no use for, and forgive each width a
//! third of a module. What is left of a UPC-A can then be eight digits with a
//! right check digit, and the left half of an EAN-13 has the very bars of a
//! UPC-E.
//!
//! So light is added to a row only around the bars of one whole symbol. From
//! the edge of the picture to the first light as wide as a quiet zone
//! ([`QUIET`]), or to the other edge, the row must hold as many bars and
//! spaces as the symbol has, not one fewer and not one more ([`KINDS`]): a
//! reader then has no bar to skip. No symbol of the family holds the bars of
//! an EAN-13, the longest one, and such a symbol reads with an edge at both
//! ends. The bars of an EAN-8 and of a UPC-E are found inside a longer symbol
//! cut at both ends: they read only with a quiet zone of their own at one end.
//! No symbol cut at the other end has them then, but the left half of an
//! EAN-13, which is a UPC-E of number system 1: that one is not read here.

use rxing::BarcodeFormat as F;
use rxing::RXingResultMetadataType as MetaKey;
use rxing::RXingResultMetadataValue as MetaValue;
use rxing::common::BitArray;
use rxing::oned::{MultiFormatOneDReader, OneDReader as _};
use rxing::{BarcodeFormat, DecodeHints, RXingResult, point};

/// The light, in modules, that ends a symbol: a module less than the narrowest
/// quiet zone the symbologies ask for, for bars printed or photographed wide.
/// No space inside a symbol of the family is wider than four modules.
const QUIET: usize = 6;

/// A symbol of the UPC/EAN family, as its bars are counted.
struct Kind {
    /// Its bars and the spaces between them.
    runs: usize,
    modules: usize,
    formats: &'static [BarcodeFormat],
    /// It reads with an edge of the picture at both ends (module doc).
    at_both_ends: bool,
}

const KINDS: [Kind; 3] = [
    Kind {
        runs: 33,
        modules: 51,
        formats: &[F::UPC_E],
        at_both_ends: false,
    },
    Kind {
        runs: 43,
        modules: 67,
        formats: &[F::EAN_8],
        at_both_ends: false,
    },
    Kind {
        runs: MOST_RUNS,
        modules: 95,
        formats: &[F::EAN_13, F::UPC_A],
        at_both_ends: true,
    },
];

const MOST_RUNS: usize = 59;

/// What a read made here carries, for the rules it is held to
/// ([`super::RawDetection::cropped`]).
const MARK: &str = "cropped";

/// Whether `result` is a read made here.
pub(super) fn is_cropped(result: &RXingResult) -> bool {
    matches!(
        result.getRXingResultMetadata().get(&MetaKey::OTHER),
        Some(MetaValue::OTHER(mark)) if mark == MARK
    )
}

/// The bars of one symbol of a row, between light added at both ends.
struct Bars {
    row: BitArray,
    /// The pixels of light added at each end.
    margin: usize,
    /// Where the bars start in the row of the picture.
    start: usize,
    formats: &'static [BarcodeFormat],
}

impl Bars {
    /// The symbol that starts at the first pixel of `row`, or so near it that
    /// a reader finds no quiet zone there.
    fn at_the_start_of(row: &BitArray) -> Option<Self> {
        let size = row.get_size();
        let first = row.getNextSet(0);
        // rxing gives no colour to the first and the last pixel of a row: the
        // bar that lies on one of them starts on its neighbour
        let start = if first <= 1 { 0 } else { first };
        let bars = MOST_RUNS.div_ceil(2);
        let mut dark: Vec<(usize, usize)> = Vec::with_capacity(bars);
        let mut at = first;
        for _ in 0..bars {
            if at >= size {
                break;
            }
            let end = row.getNextUnset(at);
            let next = row.getNextSet(end);
            dark.push((at, end));
            let runs = 2 * dark.len() - 1;
            if let Some(kind) = KINDS.iter().find(|kind| kind.runs == runs) {
                // in 1 / `modules` of a pixel
                let quiet = QUIET * (end - start);
                let whole =
                    (next - end) * kind.modules >= quiet || kind.at_both_ends && next == size;
                if whole && start * kind.modules < quiet {
                    let end = if next == size && size - end <= 1 {
                        size
                    } else {
                        end
                    };
                    if let [first, ..] = &mut dark[..] {
                        first.0 = start;
                    }
                    if let [.., last] = &mut dark[..] {
                        last.1 = end;
                    }
                    return Self::of(&dark, kind);
                }
            }
            at = next;
        }
        None
    }

    /// The symbol of the bars `dark`, each from its first pixel to the one
    /// past its last.
    fn of(dark: &[(usize, usize)], kind: &Kind) -> Option<Self> {
        let (start, end) = (dark.first()?.0, dark.last()?.1);
        // more than any reader asks for: twice the end pattern of a UPC-E
        let margin = 12 * (end - start) / kind.modules + 2;
        let mut row = BitArray::with_size(end - start + 2 * margin);
        // one by one: rxing's `setRange` overflows at the end of a word
        for x in dark.iter().flat_map(|(from, to)| *from..*to) {
            row.set(x - start + margin);
        }
        Some(Self {
            row,
            margin,
            start,
            formats: kind.formats,
        })
    }

    /// The same bars in the row of `size` pixels that `self` is the reverse of.
    fn turned_back(mut self, size: usize) -> Self {
        let bars = self.row.get_size() - 2 * self.margin;
        self.row.reverse();
        self.start = size - self.start - bars;
        self
    }

    /// What the readers `hints` ask for read of the bars, each way, in the
    /// frame of the picture's row.
    fn reads(self, line: u32, hints: &DecodeHints) -> impl Iterator<Item = RXingResult> {
        let asked = |format: &BarcodeFormat| {
            hints
                .PossibleFormats
                .as_ref()
                .is_none_or(|set| set.is_empty() || set.contains(format))
        };
        let formats: std::collections::HashSet<BarcodeFormat> =
            self.formats.iter().copied().filter(asked).collect();
        let hints = (!formats.is_empty()).then(|| DecodeHints {
            PossibleFormats: Some(formats),
            ..hints.clone()
        });
        let mut row = self.row;
        let (margin, start) = (self.margin, self.start);
        [false, true].into_iter().filter_map(move |reversed| {
            if reversed {
                row.reverse();
            }
            let hints = hints.as_ref()?;
            let read = MultiFormatOneDReader::new(hints).decode_row(line, &row, hints);
            let mut result = read.ok().filter(|read| !left_half(read))?;
            result.putMetadata(MetaKey::OTHER, MetaValue::OTHER(MARK.to_owned()));
            #[expect(
                clippy::cast_precision_loss,
                reason = "positions in a row of the engine-capped image"
            )]
            let (width, before) = (row.get_size() as f32, margin as f32 - start as f32);
            if reversed {
                result.putMetadata(MetaKey::ORIENTATION, MetaValue::Orientation(180));
            }
            for p in result.getPointsMut() {
                // a reversed row's points go back as the row loop's do
                let x = if reversed { width - p.x - 1.0 } else { p.x };
                *p = point(x - before, p.y);
            }
            Some(result)
        })
    }
}

/// Whether `read` can be the left half of an EAN-13: a UPC-E of number
/// system 1 has the bars that one shows up to the first bar past its middle
/// guard, whatever its first digit.
fn left_half(read: &RXingResult) -> bool {
    *read.getBarcodeFormat() == F::UPC_E && read.getText().starts_with('1')
}

/// What the readers `hints` ask for read of the symbols of `row` that an edge
/// of the picture leaves without a quiet zone: one on each side, or one that
/// takes the whole row. `reversed` is `row` from its end to its start.
pub(super) fn reads(
    row: &BitArray,
    reversed: &BitArray,
    line: u32,
    hints: &DecodeHints,
) -> impl Iterator<Item = RXingResult> {
    let first = Bars::at_the_start_of(row);
    let last = Bars::at_the_start_of(reversed)
        .map(|bars| bars.turned_back(row.get_size()))
        .filter(|last| first.as_ref().is_none_or(|first| first.start != last.start));
    first
        .into_iter()
        .chain(last)
        .flat_map(move |bars| bars.reads(line, hints))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    /// The modules of an EAN-13, a UPC-A, an EAN-8 and a UPC-E.
    const EAN13: (&str, &str) = (
        "4006381333931",
        "10100011010100111010111101111010001001011001101010100001010000101000010111010010000101100110101",
    );
    const UPCA: (&str, &str) = (
        "036000291452",
        "10100011010111101010111100011010001101000110101010110110011101001100110101110010011101101100101",
    );
    const EAN8: (&str, &str) = (
        "96385074",
        "1010001011010111101111010110111010101001110111001010001001011100101",
    );
    const UPCE: (&str, &str) = (
        "01234565",
        "101011001100100110111101001110101110010101111010101",
    );
    /// The UPC-E `1 123456 2`, whose bars the EAN-13s `2123456…` start with.
    const LEFT_HALF: &str = "101001100100100110100001001110101100010000101010101";

    /// A row `pixels` a module; `|` is one pixel of light.
    fn row(modules: &str, pixels: usize) -> BitArray {
        let runs = modules.chars().flat_map(|module| {
            let wide = if module == '|' { 1 } else { pixels };
            std::iter::repeat_n(module == '1', wide)
        });
        let dark: Vec<bool> = runs.collect();
        let mut row = BitArray::with_size(dark.len());
        for (x, _) in dark.iter().enumerate().filter(|(_, dark)| **dark) {
            row.set(x);
        }
        row
    }

    /// What is read of `row`, asked for `formats` or for all of them.
    fn read_of(row: &BitArray, formats: &[BarcodeFormat]) -> Vec<RXingResult> {
        let mut reversed = row.clone();
        reversed.reverse();
        let hints = DecodeHints {
            PossibleFormats: (!formats.is_empty()).then(|| formats.iter().copied().collect()),
            ..DecodeHints::default()
        };
        reads(row, &reversed, 0, &hints).collect()
    }

    /// The numbers read of `modules`, 3 px each.
    fn numbers(modules: &str) -> Vec<String> {
        let read = read_of(&row(modules, 3), &[]);
        assert!(read.iter().all(is_cropped));
        read.iter().map(|read| read.getText().to_owned()).collect()
    }

    fn light(modules: usize) -> String {
        "0".repeat(modules)
    }

    #[test]
    fn a_whole_symbol_reads_where_an_edge_cuts_its_quiet_zone() {
        for (number, modules) in [EAN13, UPCA, EAN8, UPCE] {
            let long = modules.len() == 95;
            for (before, after, reads) in [
                (0, 0, long),
                (5, 5, long),
                (0, 5, long),
                (0, 6, true),
                (6, 0, true),
                (5, 20, true),
                // a quiet zone at both ends: the readers ask for no more
                (6, 6, false),
            ] {
                let row = [&light(before), modules, &light(after)].concat();
                let expected: &[&str] = if reads { &[number] } else { &[] };
                assert_eq!(numbers(&row), expected, "{before} and {after} of light");
            }
        }
    }

    #[test]
    fn as_many_bars_as_the_symbol_has_and_no_more() {
        for (number, modules) in [EAN13, UPCA, EAN8, UPCE] {
            // a bar less, then a bar more, at either end
            let inside = modules.trim_start_matches('1').trim_start_matches('0');
            for (before, bars, after) in
                [("", inside, ""), ("10", modules, ""), ("", modules, "01")]
            {
                let row = [before, bars, after, &light(7)].concat();
                assert_eq!(
                    numbers(&row),
                    Vec::<String>::new(),
                    "{number} {before} {after}"
                );
            }
            // past a quiet zone, whatever lies there
            let row = [modules, &light(7), "1101011"].concat();
            assert_eq!(numbers(&row), [number]);
            let row = ["1101011", &light(7), modules].concat();
            assert_eq!(numbers(&row), [number]);
        }
    }

    #[test]
    fn the_end_of_the_row_is_no_bar() {
        // the first 29 bars of an EAN-13, then light to the edge
        let bars = |modules: &str| {
            let bars = Bars::at_the_start_of(&row(modules, 2))?;
            Some((bars.margin, bars.row.get_size()))
        };
        let missing_one = EAN13.1.strip_suffix('1').expect("a bar");
        assert_eq!(bars(missing_one), None);
        assert_eq!(bars("1"), None);
        // twelve modules of light and two pixels are added at each end
        assert_eq!(bars(EAN13.1), Some((26, 242)));
        assert_eq!(bars(&[EAN13.1, &light(7)].concat()), Some((26, 242)));
        assert_eq!(bars(&["0", EAN13.1].concat()), Some((26, 242)));
        // as much of it wherever the bars start in the row
        assert_eq!(bars(&[&light(5), EAN13.1].concat()), Some((26, 242)));
    }

    #[test]
    fn a_symbol_of_as_many_bars_in_another_symbology_is_left_to_its_reader() {
        // a Code 39 of four characters has the 59 bars and spaces of an EAN-13
        let characters = [
            0b0_1001_0100, // *
            0b1_0010_0001, // 1
            0b0_0110_0001, // 2
            0b1_0110_0000, // 3
            0b0_0011_0001, // 4
            0b0_1001_0100, // *
        ];
        let modules: Vec<String> = characters
            .iter()
            .map(|wide| {
                let run = |i: usize| {
                    let modules = if wide >> (8 - i) & 1 == 1 { 3 } else { 1 };
                    ["1", "0"][i % 2].repeat(modules)
                };
                (0..9).map(run).collect()
            })
            .collect();
        let modules = modules.join("0");
        let row = |modules: &str| row(modules, 3);
        let bars = Bars::at_the_start_of(&row(&modules)).expect("59 bars and spaces");
        assert_eq!(bars.formats, [F::EAN_13, F::UPC_A]);
        let formats = [F::CODE_39, F::EAN_13, F::UPC_A];
        let hints = DecodeHints {
            PossibleFormats: Some(formats.into_iter().collect()),
            ..DecodeHints::default()
        };
        let read = MultiFormatOneDReader::new(&hints)
            .decode_row(0, &row(&modules), &hints)
            .expect("a Code 39");
        assert_eq!(read.getText(), "1234");
        let read = read_of(&row(&modules), &formats);
        let texts: Vec<&str> = read.iter().map(RXingResult::getText).collect();
        assert_eq!(texts, Vec::<&str>::new());
    }

    #[test]
    fn a_symbol_at_each_edge_reads_and_one_that_takes_the_row_reads_once() {
        let row = [EAN13.1, &light(7), EAN8.1].concat();
        assert_eq!(numbers(&row), [EAN13.0, EAN8.0]);
        assert_eq!(numbers(UPCA.1), [UPCA.0]);
    }

    #[test]
    fn the_left_half_of_an_ean13_is_no_upce() {
        assert_eq!(LEFT_HALF.len(), 51);
        // rxing reads it between two quiet zones
        let quiet = row(&[&light(9), LEFT_HALF, &light(9)].concat(), 3);
        let read = MultiFormatOneDReader::new(&DecodeHints::default())
            .decode_row(0, &quiet, &DecodeHints::default())
            .expect("a UPC-E");
        assert_eq!(read.getText(), "11234562");
        assert_eq!(
            numbers(&[LEFT_HALF, &light(9)].concat()),
            Vec::<String>::new()
        );
        assert_eq!(
            numbers(&[&light(9), LEFT_HALF].concat()),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_read_lies_where_its_bars_do_in_the_row() {
        let middles = |row: &BitArray| {
            let read = read_of(row, &[]);
            let [read] = &read[..] else {
                panic!("{} reads", read.len());
            };
            read.getPoints().iter().map(|p| p.x).collect::<Vec<_>>()
        };
        // the middle of the start guard, and of the end one
        assert_eq!(middles(&row(EAN13.1, 3)), [4.5, 280.5]);
        assert_eq!(
            middles(&row(&["00", EAN13.1, "0"].concat(), 3)),
            [10.5, 286.5]
        );
        assert_eq!(
            middles(&row(&[&light(9), EAN8.1].concat(), 3)),
            [31.5, 223.5]
        );
        // upside down: from the other end, a pixel less as the row loop's are
        let upside_down: String = EAN13.1.chars().rev().collect();
        let turned = row(&["00", &upside_down, "0"].concat(), 3);
        assert_eq!(middles(&turned), [285.5, 9.5]);
        let read = read_of(&turned, &[]);
        assert!(matches!(
            read[0].getRXingResultMetadata().get(&MetaKey::ORIENTATION),
            Some(MetaValue::Orientation(180))
        ));
    }

    #[test]
    fn the_pixel_rxing_gives_no_colour_to_belongs_to_the_bar_beside_it() {
        // the first and the last pixel of the row, light whatever they hold
        let mut row = row(EAN13.1, 2);
        let last = row.get_size() - 1;
        row.unset(0);
        row.unset(last);
        let read = read_of(&row, &[]);
        assert_eq!(read[0].getText(), EAN13.0);
        let points: Vec<f32> = read[0].getPoints().iter().map(|p| p.x).collect();
        assert_eq!(points, [3.0, 187.0]);
    }

    #[test]
    fn only_the_formats_asked_for_are_read() {
        let read = |modules: &str, formats: &[BarcodeFormat]| {
            let read = read_of(&row(modules, 3), formats);
            let named = |read: &RXingResult| (*read.getBarcodeFormat(), read.getText().to_owned());
            read.iter().map(named).collect::<Vec<_>>()
        };
        let named = |format, number: &str| vec![(format, number.to_owned())];
        assert_eq!(read(EAN13.1, &[F::EAN_13]), named(F::EAN_13, EAN13.0));
        assert_eq!(read(EAN13.1, &[F::EAN_8, F::CODE_128]), []);
        assert_eq!(read(UPCA.1, &[F::UPC_A]), named(F::UPC_A, UPCA.0));
        assert_eq!(read(UPCA.1, &[]), named(F::UPC_A, UPCA.0));
        assert_eq!(
            read(UPCA.1, &[F::EAN_13]),
            named(F::EAN_13, "0036000291452")
        );
    }

    #[test]
    fn a_row_without_a_bar_reads_nothing() {
        assert_eq!(numbers(&light(40)), Vec::<String>::new());
        assert_eq!(numbers("1"), Vec::<String>::new());
    }
}
