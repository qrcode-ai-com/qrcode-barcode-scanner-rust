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
//!    that read's format, then on the next rows. A format refused
//!    [`MAX_REFUSED`] times is left out of the rows that remain, so the
//!    questions asked are bounded whatever the image holds. When no row gives
//!    a better read, the first one refused comes back, as upstream would
//!    have returned it: the caller decides what it is worth. A `keep` that
//!    refuses nothing is upstream's loop.
//! 2. **Codabar and Telepen say where they lie.** Upstream counts their
//!    points from the row's first light pixel, and past the stop character
//!    on the right: no point of the image. The row that read them is here,
//!    so their two outer edges are measured on it ([`measured`]).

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

use rxing::BarcodeFormat as F;
use rxing::RXingResultMetadataType as MetaKey;
use rxing::RXingResultMetadataValue as MetaValue;
use rxing::common::{BitArray, Result};
use rxing::oned::{MultiFormatOneDReader, OneDReader};
use rxing::{BarcodeFormat, Binarizer, BinaryBitmap, DecodeHints, Exceptions, RXingResult, point};

use super::multi_reader::{LINEAR, with_points};

/// Reads of one format the loop goes on past, over the rows of an image and
/// again over those of its quarter turn.
const MAX_REFUSED: usize = 8;

/// The first read of `image` that `keep` accepts, or the first one made when
/// it accepts none (module doc).
pub(super) fn read<B: Binarizer>(
    image: &mut BinaryBitmap<B>,
    hints: &DecodeHints,
    keep: &dyn Fn(&RXingResult) -> bool,
) -> Result<RXingResult> {
    let mut refused = None;
    if let Some(result) = rows(image, hints, &mut refused, &|result| result, keep) {
        return Ok(result);
    }
    if matches!(hints.TryHarder, Some(true)) && image.is_rotate_supported() {
        let mut turned = image.rotate_counter_clockwise();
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
        if let Some(result) = rows(&mut turned, hints, &mut refused, &back, keep) {
            return Ok(result);
        }
    }
    refused.ok_or(Exceptions::NOT_FOUND)
}

/// The first read `keep` accepts over the rows of `image`, from the middle
/// outward. `back` brings a read of a row into the caller's frame. The first
/// read refused goes to `refused` when it holds none.
fn rows<B: Binarizer>(
    image: &mut BinaryBitmap<B>,
    hints: &DecodeHints,
    refused: &mut Option<RXingResult>,
    back: &dyn Fn(RXingResult) -> RXingResult,
    keep: &dyn Fn(&RXingResult) -> bool,
) -> Option<RXingResult> {
    let (width, height) = (image.get_width(), image.get_height());
    let try_harder = matches!(hints.TryHarder, Some(true));
    let step = (height >> if try_harder { 8 } else { 5 }).max(1);
    let lines = if try_harder { height } else { 15 };
    // what the rows are read with: the formats refused too often left out
    let mut hints = hints.clone();
    let mut reader = MultiFormatOneDReader::new(&hints);
    let mut refusals: Vec<(BarcodeFormat, usize)> = Vec::new();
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
        let Ok(mut row) = image.get_black_row(number) else {
            continue;
        };
        for reversed in [false, true] {
            if reversed {
                row.to_mut().reverse();
            }
            let mut hidden = Vec::new();
            loop {
                let line = u32::try_from(number).unwrap_or(u32::MAX);
                let result = if hidden.is_empty() {
                    reader.decode_row(line, &row, &hints)
                } else if let Some(hints) = without(&hints, &hidden) {
                    MultiFormatOneDReader::new(&hints).decode_row(line, &row, &hints)
                } else {
                    break;
                };
                let Ok(result) = result else {
                    break;
                };
                let mut result = measured(result, &row);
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
                if keep(&result) {
                    return Some(result);
                }
                let format = *result.getBarcodeFormat();
                refused.get_or_insert(result);
                hidden.push(format);
                let index = refusals
                    .iter()
                    .position(|(own, _)| *own == format)
                    .unwrap_or_else(|| {
                        refusals.push((format, 0));
                        refusals.len() - 1
                    });
                refusals[index].1 += 1;
                if refusals[index].1 == MAX_REFUSED {
                    // no format left: nothing more to read here
                    hints = without(&hints, &[format])?;
                    reader = MultiFormatOneDReader::new(&hints);
                }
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
/// a tenth of the ten narrow elements it starts with.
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
            let start = (row.getNextUnset(1) + counted).checked_sub(1)?;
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
/// of a dark one, end in `row`; `None` when it does not hold them.
fn after_runs(row: &BitArray, from: usize, runs: usize) -> Option<usize> {
    let size = row.get_size();
    let dark = |at: usize| at < size && row.get(at);
    if !dark(from) || from > 0 && dark(from - 1) {
        return None;
    }
    (0..runs).try_fold(from, |at, run| {
        (at < size).then(|| {
            if run % 2 == 0 {
                row.getNextUnset(at)
            } else {
                row.getNextSet(at)
            }
        })
    })
}
