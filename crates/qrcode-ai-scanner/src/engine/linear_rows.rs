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
//! 4. **A row of too few bars is not read.** No reader reads one of fewer
//!    than [`FEWEST_RUNS`] bars and spaces, or keeps anything of it for the
//!    rows after it. Upstream walks its pixels once for every reader.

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

/// The bars and spaces of a row that a linear reader can take something from.
///
/// `DataBar` Expanded asks for the fewest: it keeps one pair of a stacked
/// symbol for the rows after it, which is the four elements of a finder
/// pattern that it looks for, the start of the element past them, and nine
/// elements before them, of which it measures eight. A `DataBar` pair is a
/// character more. The others read a whole symbol in one row, or nothing, and
/// no symbol is as short.
const FEWEST_RUNS: usize = 14;

/// Whether `row` holds [`FEWEST_RUNS`] bars and spaces.
pub(super) fn can_be_read(row: &BitArray) -> bool {
    let size = row.get_size();
    let mut at = 0;
    (1..FEWEST_RUNS).all(|_| {
        at = if at < size && row.get(at) {
            row.getNextUnset(at)
        } else {
            row.getNextSet(at)
        };
        at < size
    })
}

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
    refused.answer()
}

/// [`read`] of an image laid along its bars, whose edges are not the picture's:
/// its rows cross them, and its columns cross none.
pub(super) fn read_laid<B: Binarizer>(
    view: &mut View<'_, B>,
    hints: &DecodeHints,
    keep: &dyn Fn(&RXingResult) -> Word,
    left: &Cell<usize>,
) -> Result<RXingResult> {
    let mut refused = Refused { best: None, left };
    let every = (hints, false);
    match rows(view.image(), every, &mut refused, &|result| result, keep) {
        Some(result) => Ok(result),
        None => refused.answer(),
    }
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

    /// The one that comes back when none was kept.
    fn answer(self) -> Result<RXingResult> {
        self.best
            .map(|(result, _)| result)
            .ok_or(Exceptions::NOT_FOUND)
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
    // a `DataBar` the caller refused is read again out of the pairs its
    // reader keeps, whatever the row holds: no row is left out after a read
    let mut has_read = false;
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
        if !has_read && !can_be_read(&row) {
            continue;
        }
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
                has_read = true;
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
    fn a_hidden_format_is_asked_for_no_more() {
        let asked = |formats: &[BarcodeFormat], hidden: &[BarcodeFormat]| {
            let hints = DecodeHints {
                PossibleFormats: Some(formats.iter().copied().collect()),
                ..DecodeHints::default()
            };
            without(&hints, hidden).and_then(|hints| hints.PossibleFormats)
        };
        let some = [F::EAN_13, F::UPC_A, F::EAN_8, F::CODE_128];
        assert_eq!(asked(&some, &[F::CODE_128]), asked(&some[..3], &[]));
        // an EAN-13 hides the UPC-A it may be, and the other way round
        assert_eq!(asked(&some, &[F::UPC_A]), asked(&some[2..], &[]));
        assert_eq!(asked(&some[..2], &[F::EAN_13]), None);
    }

    #[test]
    fn a_row_of_no_pixel_holds_nothing_to_read() {
        assert!(!can_be_read(&BitArray::new()));
    }

    #[test]
    fn an_image_is_turned_for_a_read_that_tries_harder_alone() {
        let text = |harder: bool| {
            let hints = DecodeHints {
                TryHarder: harder.then_some(true),
                ..hints()
            };
            let mut standing = image().rotate_counter_clockwise();
            let left = Cell::new(MOST_REFUSED);
            read(
                &mut View::of(&mut standing),
                &hints,
                true,
                &|_| Word::Kept,
                &left,
            )
            .map(|read| read.getText().to_owned())
            .ok()
        };
        assert_eq!(text(true).as_deref(), Some("96385074"));
        assert_eq!(text(false), None);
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
    fn what_was_read_is_hidden_from_the_next_look() {
        let left = |hidden: &[BarcodeFormat]| {
            let every = DecodeHints::default();
            let left = without(&every, hidden).and_then(|hints| hints.PossibleFormats);
            left.unwrap_or_default()
        };
        let of = |hidden: &[BarcodeFormat]| {
            LINEAR
                .into_iter()
                .filter(|format| !hidden.contains(format))
                .collect::<std::collections::HashSet<_>>()
        };
        assert_eq!(left(&[]), of(&[]));
        assert_eq!(left(&[F::CODE_128]), of(&[F::CODE_128]));
        // an EAN-13 led by a zero is a UPC-A: one hides the other
        let twins = [F::EAN_13, F::UPC_A];
        assert_eq!(left(&twins[..1]), of(&twins));
        assert_eq!(left(&twins[1..]), of(&twins));
        assert!(without(&DecodeHints::default(), &LINEAR).is_none());
        // a caller that names its formats gets those, and one that names none gets all
        let asked = |formats: &[BarcodeFormat]| {
            let named = DecodeHints {
                PossibleFormats: Some(formats.iter().copied().collect()),
                ..DecodeHints::default()
            };
            without(&named, &[F::CODE_128]).and_then(|hints| hints.PossibleFormats)
        };
        let only = std::collections::HashSet::from([F::EAN_13]);
        assert_eq!(asked(&[F::CODE_128, F::EAN_13]), Some(only));
        assert_eq!(asked(&[]), Some(of(&[F::CODE_128])));
        assert_eq!(asked(&[F::CODE_128]), None);
    }

    #[test]
    fn runs_are_counted_from_the_first_pixel_of_one_to_the_end_of_the_row() {
        // two light pixels, three dark ones, one light, four dark
        let mut row = BitArray::with_size(10);
        for x in (2..5).chain(6..10) {
            row.set(x);
        }
        let after = |from: usize| [1, 2, 3, 4].map(|runs| after_runs(&row, from, runs));
        assert_eq!(after(0), [Some(2), Some(5), Some(6), Some(10)]);
        // the row ends with the fourth run: there is no other
        assert_eq!(after(2), [Some(5), Some(6), Some(10), None]);
        assert_eq!(after(6), [Some(10), None, None, None]);
        for inside in [1, 3, 7, 9, 10, 11] {
            assert_eq!(after(inside), [None; 4], "{inside}");
        }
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

    /// A row of the runs `widths`, the first one dark or light.
    fn row_of(widths: &[usize], mut dark: bool) -> BitArray {
        let mut row = BitArray::with_size(widths.iter().sum());
        let mut at = 0;
        for width in widths {
            if dark {
                (at..at + width).for_each(|x| row.set(x));
            }
            at += width;
            dark = !dark;
        }
        row
    }

    #[test]
    fn a_row_is_read_from_the_fewest_runs_a_reader_can_use() {
        for first_dark in [false, true] {
            for runs in 1..=FEWEST_RUNS + 2 {
                for width in [1, 3, 32, 64] {
                    let row = row_of(&vec![width; runs], first_dark);
                    assert_eq!(can_be_read(&row), runs >= FEWEST_RUNS, "{runs} runs");
                }
            }
        }
    }

    /// Every reader finds nothing in a row of fewer runs than
    /// [`FEWEST_RUNS`] and panics on none, and the one that would keep the
    /// shortest part of a symbol keeps nothing of it.
    #[test]
    fn no_reader_takes_anything_from_a_row_of_too_few_runs() {
        use crate::engine::databar_expanded::RSSExpandedReader;
        let every = DecodeHints {
            TryHarder: Some(true),
            ..DecodeHints::default()
        };
        // the widths the readers' patterns are made of, and wider ones for
        // the quiet zones, drawn by a fixed generator
        let mut state = 0x2545_F491_4F6C_DD1D_u64;
        let mut draw = |below: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            usize::try_from(state >> 33).expect("31 bits") % below
        };
        let mut together = MultiFormatOneDReader::new(&every);
        let mut expanded = RSSExpandedReader::new();
        for line in 0..60_000 {
            let runs = 1 + draw(FEWEST_RUNS - 1);
            let module = 1 + draw(4);
            let widths: Vec<usize> = (0..runs)
                .map(|_| match draw(12) {
                    0 => 1 + draw(40),
                    _ => module * (1 + draw(9)),
                })
                .collect();
            let mut row = row_of(&widths, draw(2) == 0);
            assert!(!can_be_read(&row), "{widths:?}");
            for _ in 0..2 {
                assert!(
                    together.decode_row(line, &row, &every).is_err(),
                    "{widths:?}"
                );
                assert!(expanded.read_pairs(line, &row).is_err(), "{widths:?}");
                row.reverse();
            }
            assert!(expanded.rows.is_empty(), "{widths:?}");
        }
    }

    /// The runs of the middle row of a committed image, light first.
    fn runs_of(name: &str) -> Vec<usize> {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/symbology/");
        let image = image::open(format!("{folder}{name}"))
            .expect("a committed fixture")
            .to_luma8();
        let middle = image.height() / 2;
        let (mut runs, mut dark) = (vec![0], false);
        for x in 0..image.width() {
            if (image.get_pixel(x, middle).0[0] < 128) != dark {
                dark = !dark;
                runs.push(0);
            }
            *runs.last_mut().expect("one run") += 1;
        }
        runs
    }

    /// The parts of real symbols, which random rows seldom look like: all of
    /// one run too few give nothing, and one run more is a pair to keep.
    #[test]
    fn a_part_of_a_symbol_is_read_from_the_fewest_runs_on() {
        use crate::engine::databar_expanded::RSSExpandedReader;
        let every = DecodeHints {
            TryHarder: Some(true),
            ..DecodeHints::default()
        };
        let mut parts = 0;
        let mut kept = [0, 0];
        for name in [
            "codabar.png",
            "code128.png",
            "code39.png",
            "code93-bwipp-checked.png",
            "databar-expanded-bwipp-regression.png",
            "databar-gtin.png",
            "databar-limited-gtin.png",
            "ean13-addon5-code128.png",
            "ean13.png",
            "ean8.png",
            "itf14.png",
            "telepen.png",
        ] {
            let runs = runs_of(name);
            assert!(runs.len() > 2 * FEWEST_RUNS, "{name}: {} runs", runs.len());
            for (more, kept) in kept.iter_mut().enumerate() {
                let mut together = MultiFormatOneDReader::new(&every);
                for (at, part) in runs.windows(FEWEST_RUNS - 1 + more).enumerate() {
                    let mut row = row_of(part, at % 2 == 1);
                    assert_eq!(can_be_read(&row), more == 1, "{name} from {at}");
                    for _ in 0..2 {
                        let mut expanded = RSSExpandedReader::new();
                        assert!(expanded.read_pairs(0, &row).is_err(), "{name} from {at}");
                        *kept += usize::from(!expanded.rows.is_empty());
                        let read = together.decode_row(0, &row, &every);
                        assert!(read.is_err(), "{name} from {at}");
                        row.reverse();
                    }
                    parts += 1;
                }
            }
        }
        assert!(parts > 1_000, "{parts} parts");
        assert_eq!(kept[0], 0, "a pair of too few runs");
        assert!(kept[1] > 0, "the shortest pair has {FEWEST_RUNS} runs");
    }

    #[test]
    fn a_databar_the_caller_refuses_comes_back_on_blank_rows() {
        // six rows of the symbol in the middle of a blank image: its reader
        // holds both pairs from the second one, and reads them again
        // whatever the row, as many times as the pass refuses
        let symbol = image::open(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../fixtures/symbology/databar-gtin.png"
        ))
        .expect("a committed fixture")
        .to_luma8();
        let (width, middle) = (symbol.width(), symbol.height() / 2);
        let data: Vec<u8> = (0..200u32)
            .flat_map(|y| (0..width).map(move |x| (x, y)))
            .map(|(x, y)| match y {
                97..=102 => symbol.get_pixel(x, middle).0[0],
                _ => 255,
            })
            .collect();
        let source = Luma8LuminanceSource::new(data, width, 200).expect("an image");
        let mut image = BinaryBitmap::new(HybridBinarizer::new(source));
        let asked = Cell::new(0);
        let refuses = |result: &RXingResult| {
            assert_eq!(result.getBarcodeFormat(), &F::RSS_14);
            asked.set(asked.get() + 1);
            Word::Refused
        };
        let hints = DecodeHints {
            TryHarder: Some(true),
            ..DecodeHints::default()
        };
        let left = Cell::new(MOST_REFUSED);
        let read = read(&mut View::of(&mut image), &hints, true, &refuses, &left);
        assert!(read.is_ok());
        assert_eq!((asked.get(), left.get()), (MOST_REFUSED, 0));
    }
}
