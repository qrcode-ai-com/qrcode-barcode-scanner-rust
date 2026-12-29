//! The characters of a Code 128, asked of the light of the row that read them
//! (07-pipeline § Acceptance, rule 3).
//!
//! A character is three bars and three spaces over eleven modules, and a
//! reader takes the one whose six widths lie nearest. On small bars, a width
//! is a pixel or two: two characters read wrong on one row leave the check
//! character right once in 103 times, and give a text nobody printed. The
//! symbol's other rows fall on the same pixels, so they often say it again.
//!
//! The question is the one [`says_another_number`](super::says_another_number)
//! asks of an EAN-13, with the same model of the light: the character that
//! explains each eleven modules best is taken, and when those characters are
//! another symbol with a right check character that leaves less than half
//! ([`CLEARLY`]) of the light the characters read leave unexplained, the read
//! is refused. The other symbol is not published. So is one read along bars laid
//! from their slant whose characters leave more of the light than a number may
//! ([`CROPPED`]).

use super::{CLEARLY, CROPPED, Model, Row, SETTLED, Shift, TERMS, dot, place, terms};

/// Modules of a character.
const CHARACTER: usize = 11;

/// The value of the stop character: the last one of a read.
const STOP: u8 = 106;

/// The dark modules of the stop character, whose seventh element, a bar of
/// two modules, ends the symbol.
const STOP_MODULES: [bool; 13] = [
    true, true, false, false, false, true, true, true, false, true, false, true, true,
];

/// The modules of the characters 0 to 105 (ISO/IEC 15417, table 1), dark
/// ones set, the first on the high bit of eleven; the three start characters
/// last.
const CHARACTERS: [u16; 106] = [
    0b110_1100_1100,
    0b110_0110_1100,
    0b110_0110_0110,
    0b100_1001_1000,
    0b100_1000_1100,
    0b100_0100_1100,
    0b100_1100_1000,
    0b100_1100_0100,
    0b100_0110_0100,
    0b110_0100_1000,
    0b110_0100_0100,
    0b110_0010_0100,
    0b101_1001_1100,
    0b100_1101_1100,
    0b100_1100_1110,
    0b101_1100_1100,
    0b100_1110_1100,
    0b100_1110_0110,
    0b110_0111_0010,
    0b110_0101_1100,
    0b110_0100_1110,
    0b110_1110_0100,
    0b110_0111_0100,
    0b111_0110_1110,
    0b111_0100_1100,
    0b111_0010_1100,
    0b111_0010_0110,
    0b111_0110_0100,
    0b111_0011_0100,
    0b111_0011_0010,
    0b110_1101_1000,
    0b110_1100_0110,
    0b110_0011_0110,
    0b101_0001_1000,
    0b100_0101_1000,
    0b100_0100_0110,
    0b101_1000_1000,
    0b100_0110_1000,
    0b100_0110_0010,
    0b110_1000_1000,
    0b110_0010_1000,
    0b110_0010_0010,
    0b101_1011_1000,
    0b101_1000_1110,
    0b100_0110_1110,
    0b101_1101_1000,
    0b101_1100_0110,
    0b100_0111_0110,
    0b111_0111_0110,
    0b110_1000_1110,
    0b110_0010_1110,
    0b110_1110_1000,
    0b110_1110_0010,
    0b110_1110_1110,
    0b111_0101_1000,
    0b111_0100_0110,
    0b111_0001_0110,
    0b111_0110_1000,
    0b111_0110_0010,
    0b111_0001_1010,
    0b111_0111_1010,
    0b110_0100_0010,
    0b111_1000_1010,
    0b101_0011_0000,
    0b101_0000_1100,
    0b100_1011_0000,
    0b100_1000_0110,
    0b100_0010_1100,
    0b100_0010_0110,
    0b101_1001_0000,
    0b101_1000_0100,
    0b100_1101_0000,
    0b100_1100_0010,
    0b100_0011_0100,
    0b100_0011_0010,
    0b110_0001_0010,
    0b110_0101_0000,
    0b111_1011_1010,
    0b110_0001_0100,
    0b100_0111_1010,
    0b101_0011_1100,
    0b100_1011_1100,
    0b100_1001_1110,
    0b101_1110_0100,
    0b100_1111_0100,
    0b100_1111_0010,
    0b111_1010_0100,
    0b111_1001_0100,
    0b111_1001_0010,
    0b110_1101_1110,
    0b110_1111_0110,
    0b111_1011_0110,
    0b101_0111_1000,
    0b101_0001_1110,
    0b100_0101_1110,
    0b101_1110_1000,
    0b101_1110_0010,
    0b111_1010_1000,
    0b111_1010_0010,
    0b101_1101_1110,
    0b101_1110_1110,
    0b111_0101_1110,
    0b111_1010_1110,
    0b110_1000_0100,
    0b110_1001_0000,
    0b110_1001_1100,
];

/// The first of the three start characters.
const START_A: u8 = 103;

/// Whether `characters`, from the start to the check character, are a symbol:
/// the check character is the one of the others, and it holds one at least
/// beside them.
fn is_a_symbol(characters: &[u8]) -> bool {
    let [start, data @ .., check] = characters else {
        return false;
    };
    let sum: usize = data
        .iter()
        .enumerate()
        .map(|(i, value)| (i + 1) * usize::from(*value))
        .sum();
    !data.is_empty() && (usize::from(*start) + sum) % usize::from(START_A) == usize::from(*check)
}

/// The modules of the symbol that carries `characters`, dark ones `true`, its
/// stop character after them.
fn drawn(characters: &[u8]) -> Vec<bool> {
    characters
        .iter()
        .flat_map(|value| {
            let pattern = CHARACTERS[usize::from(*value)];
            (0..CHARACTER).map(move |i| pattern >> (CHARACTER - 1 - i) & 1 == 1)
        })
        .chain(STOP_MODULES)
        .collect()
}

/// The character each eleven modules of `light` say, given what a dark and a
/// light module look like in this symbol (`found`): a start character first,
/// then any but those.
fn nearest(light: &[f64], found: &[f64; TERMS]) -> Vec<u8> {
    let characters = (light.len() - STOP_MODULES.len()) / CHARACTER;
    (0..characters)
        .map(|i| {
            let start = i * CHARACTER;
            // a module of the light says nothing of its neighbours but how
            // many of the two are dark
            let left: [[[f64; 3]; 2]; CHARACTER] = std::array::from_fn(|k| {
                let at = place(start + k, light.len());
                [false, true].map(|dark| {
                    [0.0, 1.0, 2.0].map(|darks| {
                        (light[start + k] - dot(&terms(at, dark, darks), found)).powi(2)
                    })
                })
            });
            let left_by = |value: u8| -> f64 {
                let pattern = CHARACTERS[usize::from(value)];
                // every character, the stop one too, starts with a bar and ends
                // with a space: light before this one, a bar after it
                let dark = |k: usize| match k {
                    0 => false,
                    _ if k > CHARACTER => true,
                    _ => pattern >> (CHARACTER - k) & 1 == 1,
                };
                (1..=CHARACTER)
                    .map(|k| {
                        let darks = usize::from(dark(k - 1)) + usize::from(dark(k + 1));
                        left[k - 1][usize::from(dark(k))][darks]
                    })
                    .sum()
            };
            let values = if i == 0 { START_A..STOP } else { 0..START_A };
            values
                .map(|value| (left_by(value), value))
                .min_by(|(a, _), (b, _)| a.total_cmp(b))
                .map_or(0, |(_, value)| value)
        })
        .collect()
}

/// The modules of a read's `characters`, from its start to its stop, how many
/// lie between its two points, and how many before the first. `None` for
/// values no reader gives.
pub(super) fn laid(characters: &[u8]) -> Option<(Vec<bool>, f64, f64)> {
    let (&STOP, own) = characters.split_last()? else {
        return None;
    };
    if own.iter().any(|value| *value >= STOP) {
        return None;
    }
    let modules = drawn(own);
    #[expect(clippy::cast_precision_loss, reason = "as many modules as a row holds")]
    let (span, guard) = (
        (modules.len() - STOP_MODULES.len()) as f64,
        CHARACTER as f64 / 2.0,
    );
    Some((modules, span, guard))
}

/// Whether the light of the row that read `characters`, the values of a
/// Code 128 from its start to its stop, clearly says another symbol. `row`
/// holds the pixels of the row in the direction it was read, `start` and
/// `end` the middles of the first eleven modules of its start and of its stop
/// character. `is_laid`: it was read along bars that were looked for on a slant, and
/// explains the light or is refused. `false` for a symbol under half a pixel a
/// module, and for values no reader gives: the row then says nothing of it.
pub(crate) fn says_other_characters(
    characters: &[u8],
    row: &[u8],
    (start, end): (f32, f32),
    is_laid: bool,
) -> bool {
    let Some((modules, span, guard)) = laid(characters) else {
        return false;
    };
    let own = &characters[..characters.len() - 1];
    let Some(row) = Row::of(row, (start, end), span, guard) else {
        return false;
    };
    let everywhere = |_: usize| true;
    let model = Model::of(&modules, everywhere);
    let (left, mut shift) = if is_laid {
        model.settle_bent(&row)
    } else {
        model.settle(&row, Shift::default(), &everywhere)
    };
    let varies = super::varies(&row.light(modules.len(), shift));
    if left <= SETTLED * varies {
        return false;
    }
    if is_laid && left > CROPPED * varies {
        return true;
    }
    // what the characters found say of the light of a module, and where they
    // lie, may bring one more to its own: they are looked for twice
    let (mut model, mut around, mut before) = (model, modules, own.to_vec());
    for _ in 0..2 {
        let light = row.light(around.len(), shift);
        let characters = nearest(&light, &model.coefficients(&light));
        // the usual answer, and one that would come again: no need to lay it
        if characters == before {
            return false;
        }
        around = drawn(&characters);
        model = Model::of(&around, everywhere);
        let (left_by_other, settled) = model.settle(&row, shift, &everywhere);
        // its own characters, laid from where others lie, say nothing against it
        if characters != own && is_a_symbol(&characters) && left_by_other < CLEARLY * left {
            return true;
        }
        (shift, before) = (settled, characters);
    }
    false
}

/// The values of the symbol of `text` in set B, from its start to its stop,
/// and its modules.
#[cfg(all(test, feature = "engine-rxing"))]
pub(crate) fn symbol(text: &str) -> (Vec<u8>, Vec<bool>) {
    let mut values = vec![START_A + 1];
    values.extend(text.bytes().map(|c| c - b' '));
    let sum: usize = values
        .iter()
        .enumerate()
        .map(|(i, value)| i.max(1) * usize::from(*value))
        .sum();
    values.push(u8::try_from(sum % 103).unwrap_or(0));
    let modules = drawn(&values);
    values.push(STOP);
    (values, modules)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::super::tests::{across, bent};
    use super::*;

    /// Two texts whose symbols differ by a module here and there: one
    /// character of the text, or two, and the check character.
    const NEIGHBOURS: [(&str, &str); 4] = [
        ("STOCK-4827", "SNOCK-4827"),
        ("LOT7731", "LOT7741"),
        ("AB12", "GB/2"),
        ("TABLE-07", "2ABLE-0U"),
    ];

    /// `values`, a start character and what follows it, and their check
    /// character.
    fn checked(values: &[u8]) -> Vec<u8> {
        (0..START_A)
            .map(|check| [values, &[check]].concat())
            .find(|symbol| is_a_symbol(symbol))
            .expect("a check character")
    }

    /// The characters of `text` in set B.
    fn values_of(text: &str) -> Vec<u8> {
        text.bytes().map(|c| c - b' ').collect()
    }

    /// The values of `text` in set B, its check character, not its stop.
    fn values(text: &str) -> Vec<u8> {
        checked(&[&[104], &values_of(text)[..]].concat())
    }

    /// Whether `row`, 2.5 px a module between ten quiet ones
    /// ([`across`]), refuses `values`.
    fn refuses(values: &[u8], row: &[u8]) -> bool {
        refuses_in(false, values, row)
    }

    /// The same, `is_laid` along bars that were looked for on a slant.
    fn refuses_in(is_laid: bool, values: &[u8], row: &[u8]) -> bool {
        let read = [values, &[STOP]].concat();
        says_other_characters(&read, row, ends(values), is_laid)
    }

    /// The points of a read of `values`, in the pixels of such a row.
    fn ends(values: &[u8]) -> (f32, f32) {
        let end = f32::from(u8::try_from(values.len()).expect("few characters")) * 11.0 + 15.5;
        (15.5 * 2.5, end * 2.5)
    }

    #[test]
    fn a_row_says_the_characters_drawn_and_not_their_neighbours() {
        for (one, other) in NEIGHBOURS {
            for (drawn_there, read) in [(one, other), (other, one)] {
                for grown in [-0.2, -0.1, 0.0, 0.1, 0.2] {
                    let row = across(&drawn(&values(drawn_there)), grown);
                    let case = format!("{drawn_there} {grown}");
                    assert!(!refuses(&values(drawn_there), &row), "{case}");
                    assert!(refuses(&values(read), &row), "{case} read {read}");
                }
            }
        }
    }

    #[test]
    fn characters_that_make_no_symbol_refuse_nothing() {
        // the check character drawn is another symbol's: the row says no
        // Code 128, so nothing against the one that was read
        for (one, other) in NEIGHBOURS {
            let mut wrong = values(one);
            let check = wrong.last_mut().expect("a check character");
            *check = (*check + 1) % START_A;
            let row = across(&drawn(&wrong), 0.0);
            assert!(!refuses(&values(other), &row));
            // along bars laid from their slant they explain the light, or are refused
            assert!(!refuses_in(true, &wrong, &row), "{one}");
            assert!(refuses_in(true, &values(other), &row), "{other}");
        }
    }

    #[test]
    fn the_middle_of_a_round_symbol_is_looked_for_along_laid_bars() {
        for (one, other) in NEIGHBOURS {
            let own = values(one);
            let row = across(&drawn(&own), 0.0);
            let (start, end) = ends(&own);
            for by in [-4.0, 4.0] {
                let (row, _, _) = bent(&(row.clone(), start, end), by);
                assert!(!refuses_in(true, &own, &row), "{one} {by}");
                assert!(refuses_in(true, &values(other), &row), "{other} {by}");
            }
        }
    }

    #[test]
    fn a_row_between_two_symbols_refuses_one_when_the_other_is_clear() {
        // the light of the one read, mixed with that of the other: at 0.44
        // the row says the other of the last pair, whose check character is
        // right, and it leaves 0.7 of what the one read leaves
        for (one, other) in NEIGHBOURS {
            let [own, light] = [one, other].map(|text| across(&drawn(&values(text)), 0.0));
            for (share, refused) in [(0.3, true), (0.44, false), (0.5, false)] {
                let row: Vec<u8> = own
                    .iter()
                    .zip(&light)
                    .map(|(own, other)| {
                        let mean = share * f64::from(*own) + (1.0 - share) * f64::from(*other);
                        #[expect(
                            clippy::cast_possible_truncation,
                            clippy::cast_sign_loss,
                            reason = "from 40 to 220"
                        )]
                        let mean = mean.round() as u8;
                        mean
                    })
                    .collect();
                assert_eq!(refuses(&values(one), &row), refused, "{one} {share}");
            }
        }
    }

    #[test]
    fn a_row_says_nothing_of_what_it_cannot_measure() {
        let own = values("SNOCK-4827");
        let read = [&own[..], &[STOP]].concat();
        let row = across(&drawn(&values("STOCK-4827")), 0.0);
        let ends = (38.75, (f32::from(12u8) * 11.0 + 15.5) * 2.5);
        let says = |read: &[u8], row: &[u8], ends| says_other_characters(read, row, ends, false);
        assert!(says(&read, &row, ends));
        // a row of no light, points in the wrong order or on one place
        assert!(!says(&read, &[], ends));
        assert!(!says(&read, &row, (ends.1, ends.0)));
        assert!(!says(&read, &row, (ends.0, ends.0)));
        assert!(!says(&read, &vec![90; row.len()], ends));
        // under half a pixel a module
        let far = |module: f32| (0.0, 11.0 * 12.0 * module);
        let (_, span, guard) = laid(&read).expect("a symbol");
        let measured = |module: f32| Row::of(&row, far(module), span, guard).is_some();
        assert_eq!([0.49, 0.5, 0.51].map(measured), [false, true, true]);
        // no stop character, a value no reader gives, no character of a text
        assert!(!says(&own, &row, ends));
        assert!(!says(&[104, 7, STOP, 7, STOP], &row, ends));
        assert!(!says(&[104, 1, STOP], &row, ends));
        assert!(!says(&[STOP], &row, ends));
        assert!(!says(&[], &row, ends));
    }

    #[test]
    fn a_check_character_is_the_sum_of_the_others() {
        // `PJJ123C` in set A
        let known = [103, 48, 42, 42, 17, 18, 19, 35, 54];
        assert!(is_a_symbol(&known));
        for i in 0..known.len() {
            let mut other = known;
            other[i] += 1;
            assert!(!is_a_symbol(&other), "character {i}");
        }
        assert!(!is_a_symbol(&[104, 1]));
        assert!(!is_a_symbol(&[104]));
        assert!(!is_a_symbol(&[]));
    }

    #[cfg(feature = "engine-rxing")]
    #[test]
    fn a_symbol_drawn_with_each_character_reads_as_it() {
        use crate::engine::{FormatFilter, decode_filtered};
        use crate::input::LumaImage;
        use crate::report::Symbology;
        // the hundred pairs of digits of set C, then the other characters:
        // set B, set A, the first function character, and set A from the start
        let digits: Vec<u8> = (0..100).collect();
        let mut symbols: Vec<Vec<u8>> = digits
            .chunks(20)
            .map(|pairs| [&[105], pairs].concat())
            .collect();
        symbols.push(vec![105, 12, 100, 33, 101, 33, 102, 34]);
        symbols.push(vec![103, 33, 34, 35]);
        symbols.push(vec![104, 33, 34, 35]);
        for values in symbols {
            let values = checked(&values);
            let quiet = [false; 20];
            let row: Vec<u8> = [&quiet[..], &drawn(&values), &quiet]
                .concat()
                .into_iter()
                .flat_map(|dark| [if dark { 0 } else { 255 }; 2])
                .collect();
            let width = u32::try_from(row.len()).expect("a drawn row");
            let plane = LumaImage::new(row.repeat(60), width, 60);
            let reads = decode_filtered(&plane, FormatFilter::Only(Symbology::Code128)).detections;
            assert_eq!(reads.len(), 1, "{values:?}");
            assert_eq!(reads[0].characters, [&values[..], &[STOP]].concat());
        }
    }

    /// The data of a GS1-128 hold a separator after a field of variable
    /// length: the rows asked about a read say it as the read does.
    #[cfg(feature = "engine-rxing")]
    #[test]
    fn a_separator_between_two_fields_is_said_again_by_the_rows() {
        use crate::engine::scan_line::SecondLines;
        use crate::engine::{FormatFilter, decode_filtered, rows_read};
        use crate::input::LumaImage;
        use crate::report::Symbology;
        // 102 is the function character: the batch AB7, then the serial 5
        let fields = [&[102][..], &values_of("10AB7"), &[102], &values_of("215")].concat();
        let symbol = checked(&[&[104], &fields[..]].concat());
        let quiet = [false; 20];
        let row: Vec<u8> = [&quiet[..], &drawn(&symbol), &quiet]
            .concat()
            .into_iter()
            .flat_map(|dark| [if dark { 0 } else { 255 }; 3])
            .collect();
        let width = u32::try_from(row.len()).expect("a drawn row");
        let plane = LumaImage::new(row.repeat(60), width, 60);
        let reads = decode_filtered(&plane, FormatFilter::Only(Symbology::Code128)).detections;
        assert_eq!(reads.len(), 1);
        assert_eq!(reads[0].raw, b"10AB7\x1d215");
        let said = rows_read(&plane, &reads[0], false, &mut 0);
        assert_eq!(said, SecondLines::Same);
    }
}
