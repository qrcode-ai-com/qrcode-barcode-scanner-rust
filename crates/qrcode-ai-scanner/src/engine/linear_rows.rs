//! Scanner copy of the row loop of rxing 0.10.1's linear readers
//! (`oned/one_d_reader.rs`, `_do_decode`, and the quarter turn its derive
//! macro adds, `rxing-one-d-proc-derive`), Apache-2.0, notice below: the
//! rows of the image from its middle outward, each read forward then
//! backward, then the same over the image turned a quarter, with these local
//! changes (see `THIRD-PARTY.md`):
//!
//! 1. **A read the caller refuses does not end the loop.** Upstream returns
//!    the first row that decodes. Digits read out of the grain of a page, or
//!    out of one row that leaves the bars of a turned symbol by their edge,
//!    then stood for the image, and hid the symbol the next row reads. Here
//!    `keep` is asked about each read, in the frame upstream would return it
//!    in: the loop goes on past a read it refuses, on the same row without
//!    that read's format, then on the next rows, until the pass has refused
//!    [`MOST_REFUSED`] reads. When no row gives a better
//!    read, the first one it held to be worth something ([`Word::Held`])
//!    comes back, or else the first one refused, as upstream would have
//!    returned it: the caller decides what it is worth. A `keep` that
//!    refuses nothing is upstream's loop.
//! 2. **Codabar and Telepen say where they lie.** Upstream counts their
//!    points from the row's first light pixel, and past the stop character
//!    on the right: no point of the image. The row that read them is here,
//!    so their two outer edges are measured on it ([`measured`]).
//! 3. **A retail symbol cropped to its bars reads.** Upstream asks for light
//!    around it that the picture does not hold. A row that gives nothing as
//!    it is, is read with light added where the edge of the picture cuts the
//!    quiet zone of one whole symbol, and nowhere else ([`cropped`]).

/*
 * Copyright 2008 ZXing authors
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *      http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

use std::cell::Cell;

use rxing::BarcodeFormat as F;
use rxing::RXingResultMetadataType as MetaKey;
use rxing::RXingResultMetadataValue as MetaValue;
use rxing::common::{BitArray, Result};
use rxing::oned::{MultiFormatOneDReader, OneDReader};
use rxing::{BarcodeFormat, Binarizer, BinaryBitmap, DecodeHints, Exceptions, RXingResult, point};

use super::cropped;
use super::multi_reader::{LINEAR, with_points};
use super::view::View;

/// The refused read of a pass over one image, its regions counted together,
/// that ends the rows it was made on, and so does every read after it, as
/// upstream's do. Each one gone past reads its row again, for the readers
/// left.
///
/// 32 is the round number above what was needed. On 11,000 drawn pages, 938
/// pictures and 100 pages of many small codes, a count of 23 or more loses no
/// code that is read without one, 16 loses one, 8 seven, and none read past
/// 83. The count ends a case nothing else would end, and is no promise of
/// time.
pub(super) const MOST_REFUSED: usize = 32;

/// What the caller says of a read of a row (module doc, change 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Word {
    /// The loop ends with it.
    Kept,
    /// The loop goes on while the pass does ([`MOST_REFUSED`]): another row
    /// may give a better one, and this one comes back when none does.
    Held,
    /// The same, and it comes back when no row gave anything else.
    Refused,
}

/// The first read of `view` that `keep` keeps; the first it held, or else
/// the first one made, when it keeps none (module doc). `left`: the refused
/// reads the pass still makes before one ends its rows ([`MOST_REFUSED`]).
/// `whole`: the edges of `view` are the picture's (module doc, change 3).
pub(super) fn read<B: Binarizer>(
    view: &mut View<'_, B>,
    hints: &DecodeHints,
    whole: bool,
    keep: &dyn Fn(&RXingResult) -> Word,
    left: &Cell<usize>,
) -> Result<RXingResult> {
    let mut refused = Refused { best: None, left };
    let image = view.image();
    if let Some(result) = rows(image, (hints, whole), &mut refused, &|result| result, keep) {
        return Ok(result);
    }
    let turns = matches!(hints.TryHarder, Some(true)) && image.is_rotate_supported();
    if turns && !refused.end_the_rows() {
        let turned = view.turned();
        #[expect(
            clippy::cast_precision_loss,
            reason = "a side of the engine-capped image"
        )]
        let height = turned.get_height() as f32;
        // back in the frame of the image: read 90 degrees counterclockwise,
        // 270 clockwise, and half a turn more for a row read backward
        let back = |mut result: RXingResult| {
            let reversed = match result.getRXingResultMetadata().get(&MetaKey::ORIENTATION) {
                Some(MetaValue::Orientation(degrees)) => *degrees,
                _ => 0,
            };
            result.putMetadata(
                MetaKey::ORIENTATION,
                MetaValue::Orientation((270 + reversed) % 360),
            );
            for p in result.getPointsMut() {
                *p = point(height - p.y - 1.0, p.x);
            }
            result
        };
        if let Some(result) = rows(turned, (hints, whole), &mut refused, &back, keep) {
            return Ok(result);
        }
    }
    refused
        .best
        .map(|(result, _)| result)
        .ok_or(Exceptions::NOT_FOUND)
}

/// The reads refused so far.
struct Refused<'l> {
    /// The one that comes back when none is kept.
    best: Option<(RXingResult, Word)>,
    /// The refused reads the pass still makes before one ends its rows.
    left: &'l Cell<usize>,
}

impl Refused<'_> {
    fn add(&mut self, result: RXingResult, word: Word) {
        self.left.set(self.left.get().saturating_sub(1));
        let before = self.best.as_ref().map(|(_, word)| *word);
        if before.is_none() || word == Word::Held && before == Some(Word::Refused) {
            self.best = Some((result, word));
        }
    }

    /// Whether the pass has made as many of them as end its rows.
    fn end_the_rows(&self) -> bool {
        self.best.is_some() && self.left.get() == 0
    }
}

/// The first read `keep` accepts over the rows of `image`, from the middle
/// outward. `back` brings a read of a row into the caller's frame. The reads
/// refused go to `refused`, which may end the rows.
fn rows<B: Binarizer>(
    image: &BinaryBitmap<B>,
    (hints, whole): (&DecodeHints, bool),
    refused: &mut Refused<'_>,
    back: &dyn Fn(RXingResult) -> RXingResult,
    keep: &dyn Fn(&RXingResult) -> Word,
) -> Option<RXingResult> {
    let (width, height) = (image.get_width(), image.get_height());
    let try_harder = matches!(hints.TryHarder, Some(true));
    let step = (height >> if try_harder { 8 } else { 5 }).max(1);
    let lines = if try_harder { height } else { 15 };
    let mut reader = MultiFormatOneDReader::new(hints);
    for x in 0..lines {
        let away = step * x.div_ceil(2);
        let number = if x % 2 == 0 {
            Some(height / 2 + away).filter(|row| *row < height)
        } else {
            (height / 2).checked_sub(away)
        };
        let Some(number) = number else {
            break;
        };
        let Ok(row) = image.get_black_row(number) else {
            continue;
        };
        let mut reverse = row.clone().into_owned();
        reverse.reverse();
        let line = u32::try_from(number).unwrap_or(u32::MAX);
        for (reversed, row) in [(false, &*row), (true, &reverse)] {
            let mut hidden = Vec::new();
            loop {
                let result = if hidden.is_empty() {
                    reader.decode_row(line, row, hints)
                } else if let Some(hints) = without(hints, &hidden) {
                    MultiFormatOneDReader::new(&hints).decode_row(line, row, &hints)
                } else {
                    break;
                };
                let Ok(result) = result else {
                    break;
                };
                let mut result = measured(result, row);
                if reversed {
                    result.putMetadata(MetaKey::ORIENTATION, MetaValue::Orientation(180));
                    #[expect(
                        clippy::cast_precision_loss,
                        reason = "a side of the engine-capped image"
                    )]
                    let width = width as f32;
                    // the symbol's own two points: those of an add-on stay
                    if let [a, b, ..] = &mut result.getPointsMut()[..] {
                        *a = point(width - a.x - 1.0, a.y);
                        *b = point(width - b.x - 1.0, b.y);
                    }
                }
                let result = back(result);
                let word = keep(&result);
                if word == Word::Kept {
                    return Some(result);
                }
                let format = *result.getBarcodeFormat();
                hidden.push(format);
                refused.add(result, word);
                if refused.end_the_rows() {
                    return None;
                }
            }
        }
        if !whole {
            continue;
        }
        for result in cropped::reads(&row, &reverse, line, hints) {
            let result = back(result);
            let word = keep(&result);
            if word == Word::Kept {
                return Some(result);
            }
            refused.add(result, word);
            if refused.end_the_rows() {
                return None;
            }
        }
    }
    None
}

/// `hints` without the linear formats `hidden`; `None` when no linear format
/// is left. An EAN-13 led by a zero is a UPC-A: the two hide each other.
fn without(hints: &DecodeHints, hidden: &[BarcodeFormat]) -> Option<DecodeHints> {
    let twins = [F::EAN_13, F::UPC_A];
    let both = hidden.iter().any(|format| twins.contains(format));
    let open = |format: &BarcodeFormat| {
        let out = hidden.contains(format) || both && twins.contains(format);
        !out && hints
            .PossibleFormats
            .as_ref()
            .is_none_or(|set| set.is_empty() || set.contains(format))
    };
    let left: std::collections::HashSet<BarcodeFormat> =
        LINEAR.into_iter().filter(|format| open(format)).collect();
    (!left.is_empty()).then(|| DecodeHints {
        PossibleFormats: Some(left),
        ..hints.clone()
    })
}

/// `result`, read out of `row`, with the points of a Codabar or a Telepen on
/// the outer edges of its first and last bars, or none when the row does not
/// show them where the reader says. rxing 0.10.1 gives the pixels it counted
/// before the start character: Codabar from the row's first light pixel
/// (`coda_bar_reader.rs`, `setCounters`), Telepen from the first light one
/// past the row's first pixel, and one more (`telepen_reader.rs`). A Codabar
/// ends after the bars and spaces of its characters; a Telepen, whose
/// readers forgive a speck, after sixteen modules a character, a module being
/// a tenth of the ten narrow elements it starts with. The Telepen reader
/// takes a start character of either colour: light bars on a dark ground are
/// read on the image as it is, and nothing is counted before the first run.
fn measured(result: RXingResult, row: &BitArray) -> RXingResult {
    let format = *result.getBarcodeFormat();
    if !matches!(format, F::CODABAR | F::TELEPEN) {
        return result;
    }
    let edges = result.getPoints().first().and_then(|first| {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a count of the row's pixels"
        )]
        let counted = first.x.max(0.0) as usize;
        let edges = if format == F::CODABAR {
            let start = row.getNextUnset(0) + counted;
            // seven elements a character and the space after it, the start
            // and stop characters not in the text
            let runs = 8 * (result.getText().chars().count() + 2) - 1;
            (start, after_runs(row, start, runs)?)
        } else {
            let start = row.getNextUnset(1) + counted.saturating_sub(1);
            let narrow = after_runs(row, start, 10)? - start;
            let end = start + narrow * 16 * result.getRawBytes().len() / 10;
            (start, end.min(row.get_size()))
        };
        Some((edges, first.y))
    });
    #[expect(
        clippy::cast_precision_loss,
        reason = "positions in a row of the engine-capped image"
    )]
    let points = edges.map_or_else(Vec::new, |((start, end), y)| {
        vec![point(start as f32, y), point(end as f32, y)]
    });
    with_points(&result, points)
}

/// Where the `runs` runs of one colour that follow `from`, the first pixel
/// of one, end in `row`; `None` when it does not hold them.
fn after_runs(row: &BitArray, from: usize, runs: usize) -> Option<usize> {
    let size = row.get_size();
    if from >= size || from > 0 && row.get(from - 1) == row.get(from) {
        return None;
    }
    (0..runs).try_fold(from, |at, _| {
        (at < size).then(|| {
            if row.get(at) {
                row.getNextUnset(at)
            } else {
                row.getNextSet(at)
            }
        })
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use rxing::Luma8LuminanceSource;
    use rxing::common::HybridBinarizer;

    /// The EAN-8 symbols `96385074` and `01234565`.
    const FIRST: &str = "1010001011010111101111010110111010101001110111001010001001011100101";
    const SECOND: &str = "1010001101001100100100110111101010101011100100111010100001001110101";

    /// An image 100 rows tall, 3 px a module: [`FIRST`] on its middle row
    /// alone, [`SECOND`] on the rows 5 to 44.
    fn image() -> BinaryBitmap<HybridBinarizer<Luma8LuminanceSource>> {
        image_after(40)
    }

    /// The same with `light` pixels before the bars, of the 80 beside them.
    fn image_after(light: usize) -> BinaryBitmap<HybridBinarizer<Luma8LuminanceSource>> {
        let width = 67 * 3 + 80usize;
        let data = (0..100usize)
            .flat_map(|y| (0..width).map(move |x| (x, y)))
            .map(|(x, y)| {
                let modules = match y {
                    50 => FIRST,
                    5..=44 => SECOND,
                    _ => "",
                };
                let module = x.checked_sub(light).map(|inside| inside / 3);
                let bar = module.and_then(|i| modules.as_bytes().get(i)) == Some(&b'1');
                if bar { 0u8 } else { 255 }
            })
            .collect();
        let (width, height) = (u32::try_from(width).expect("few pixels"), 100);
        let source = Luma8LuminanceSource::new(data, width, height).expect("an image");
        BinaryBitmap::new(HybridBinarizer::new(source))
    }

    fn hints() -> DecodeHints {
        DecodeHints {
            TryHarder: Some(true),
            PossibleFormats: Some([F::EAN_8].into_iter().collect()),
            ..DecodeHints::default()
        }
    }

    #[test]
    fn a_refused_read_gives_way_to_the_next_row_that_is_kept() {
        use Word::{Held, Kept, Refused};
        let text = |[first, second]: [Word; 2]| {
            let keep = |result: &RXingResult| match result.getText() {
                "96385074" => first,
                _ => second,
            };
            let left = Cell::new(MOST_REFUSED);
            let read = read(&mut View::of(&mut image()), &hints(), true, &keep, &left)
                .expect("two rows read");
            read.getText().to_owned()
        };
        // upstream's answer: the first row that reads
        assert_eq!(text([Kept, Kept]), "96385074");
        assert_eq!(text([Refused, Kept]), "01234565");
        assert_eq!(text([Held, Kept]), "01234565");
        // none kept: the first read made comes back, for the caller to judge
        assert_eq!(text([Refused, Refused]), "96385074");
        // but not before one it held, whichever row came first
        assert_eq!(text([Refused, Held]), "01234565");
        assert_eq!(text([Held, Refused]), "96385074");
        assert_eq!(text([Held, Held]), "96385074");
    }

    #[test]
    fn a_refused_read_without_a_quiet_zone_gives_way_too() {
        use Word::{Kept, Refused};
        for (whole, [first, second], expected) in [
            (true, [Kept, Kept], Some("96385074")),
            (true, [Refused, Kept], Some("01234565")),
            (true, [Refused, Refused], Some("96385074")),
            // the edge of a part of the picture is no edge of the picture
            (false, [Kept, Kept], None),
        ] {
            let keep = |result: &RXingResult| match result.getText() {
                "96385074" => first,
                _ => second,
            };
            let left = Cell::new(MOST_REFUSED);
            let read = read(
                &mut View::of(&mut image_after(0)),
                &hints(),
                whole,
                &keep,
                &left,
            )
            .ok();
            assert_eq!(read.as_ref().map(RXingResult::getText), expected);
            assert!(read.iter().all(cropped::is_cropped));
        }
    }

    #[test]
    fn the_reads_a_pass_refuses_end_its_rows_once_they_are_as_many_as_the_count() {
        let asked = Cell::new(0);
        let refuses = |_: &RXingResult| {
            asked.set(asked.get() + 1);
            Word::Refused
        };
        let left = Cell::new(5);
        for (asks, before) in [(5, 5), (1, 0), (1, 0)] {
            assert_eq!(left.get(), before);
            asked.set(0);
            let read =
                read(&mut View::of(&mut image()), &hints(), true, &refuses, &left).expect("a read");
            // the first one made, as upstream's rows end at it
            assert_eq!(read.getText(), "96385074");
            assert_eq!(asked.get(), asks);
        }
        // a read that is kept on the rows before counts for nothing
        let left = Cell::new(2);
        let keep = |result: &RXingResult| match result.getText() {
            "96385074" => Word::Refused,
            _ => Word::Kept,
        };
        let read = read(&mut View::of(&mut image()), &hints(), true, &keep, &left).expect("a read");
        assert_eq!((read.getText(), left.get()), ("01234565", 1));
    }

    /// A symbol of `modules`, `module` px each, between 20 px of ground,
    /// 20 rows tall: dark bars on a light ground, or the opposite.
    fn symbol(
        modules: &str,
        module: usize,
        light_bars: bool,
    ) -> BinaryBitmap<HybridBinarizer<Luma8LuminanceSource>> {
        let width = modules.len() * module + 40;
        let data = (0..20 * width)
            .map(|at| {
                let inside = (at % width).checked_sub(20).map(|x| x / module);
                let bar = inside.and_then(|i| modules.as_bytes().get(i)) == Some(&b'1');
                if bar == light_bars { 255u8 } else { 0 }
            })
            .collect();
        let side = u32::try_from(width).expect("few pixels");
        let source = Luma8LuminanceSource::new(data, side, 20).expect("an image");
        BinaryBitmap::new(HybridBinarizer::new(source))
    }

    /// What `image` reads as a symbol of `format`, and where its two points
    /// lie along the row.
    fn along<B: Binarizer>(
        image: &mut BinaryBitmap<B>,
        format: BarcodeFormat,
    ) -> (String, Vec<f32>) {
        let hints = DecodeHints {
            TryHarder: Some(true),
            PossibleFormats: Some([format].into_iter().collect()),
            ..DecodeHints::default()
        };
        let left = Cell::new(MOST_REFUSED);
        let result =
            read(&mut View::of(image), &hints, true, &|_| Word::Kept, &left).expect("a symbol");
        let along = result.getPoints().iter().map(|p| p.x).collect();
        (result.getText().to_owned(), along)
    }

    #[test]
    fn a_codabar_says_where_its_bars_start_and_end() {
        // `A12B`, narrow elements 2 px, wide ones 4: 41 modules
        let row = ["1011001001", "101011001", "101001011", "1001001011"].join("0");
        assert_eq!(row.len(), 41);
        assert_eq!(
            along(&mut symbol(&row, 2, false), F::CODABAR),
            ("12".to_owned(), vec![20.0, 102.0])
        );
        let mut inverted = symbol(&row, 2, true);
        inverted.invert();
        assert_eq!(
            along(&mut inverted, F::CODABAR),
            ("12".to_owned(), vec![20.0, 102.0])
        );
    }

    #[test]
    fn a_telepen_says_where_its_bars_start_and_end_whichever_colour_they_are() {
        // `TELEPEN-4827`, 3 px a module: 15 characters of 16 modules, the
        // light one that ends the last included
        let row = concat!(
            "101010101011100011101011100010101011100011101010111010101110",
            "101010111000111010101110111010111000101110001110101010001010",
            "001110001010001000101110111010100010001011101000101000101110",
            "001000100010101010100010001011100010100010001110001010101010",
        );
        let whole = ("TELEPEN-4827".to_owned(), vec![20.0, 740.0]);
        assert_eq!(along(&mut symbol(row, 3, false), F::TELEPEN), whole);
        // light bars: read on the image as it is, and on its inverted view
        assert_eq!(along(&mut symbol(row, 3, true), F::TELEPEN), whole);
        let mut inverted = symbol(row, 3, true);
        inverted.invert();
        assert_eq!(along(&mut inverted, F::TELEPEN), whole);
    }
}
