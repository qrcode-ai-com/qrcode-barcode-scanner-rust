//! The reader of QR Code grids — the geometry + metadata engine.
//!
//! The scanner's own from end to end: the grids of an image are found by
//! `qr_grids`, their modules sampled once and read by `qr_modules`, and the
//! codewords go through the path every other stream of the scanner takes
//! (`rescue`). What a grid gives is decided in one place, [`decide`]: the
//! orientation whose codewords verify, checked and never assumed. The
//! payload, its ECI declarations, its FNC1 position and its double-byte
//! segments all come from that one stream, so nothing of a read is left for
//! another part of the scanner to find out.
//!
//! Reports name this reader `qr_grid`. Up to 0.15 they named it `rqrr`, after
//! the crate (quirc lineage) that read the grids before; the tests hold the
//! search, the threshold and the streams to what that crate answered, kept as
//! text (`qr_record`).
//!
//! A grid that verifies neither way round is the rescue input as sampled
//! (S5). So is one whose stream as sampled verifies and is malformed, when its
//! transpose verifies to something else.

use super::content::{EciEvidence, EngineReading, Segments};
use super::occurrence::{UNIT_PIXEL, grid_footprint};
use super::qr_blurred;
use super::qr_grids::{self, Bitmap, Hidden, Left, Rest, Stone};
use super::qr_modules::{Modules, Orientation, Reading};
use super::{Ends, Grid, MatrixRegion, RawDetection, Refusal};
use crate::input::LumaImage;
use crate::report::{EngineKind, Point, Symbology};
use crate::rescue::bitstream::{Parsed, PortRead};
use crate::rescue::{Margin, Rederived, RescueCandidate};

/// One pass over the grids of an image.
pub(super) struct Pass {
    /// The grids read.
    pub(super) found: Vec<RawDetection>,
    /// Those read by the light rings of their patterns alone
    /// ([`qr_grids::Grid::open`]).
    pub(super) aside: Vec<RawDetection>,
    /// The S5 rescue inputs: the grids found but not read whose format
    /// information reads, and those read past the Annex B reserve.
    pub(super) rescue: Vec<RescueCandidate>,
    /// The grids whose stream is malformed: what they withhold in the
    /// ladder, and where they are.
    pub(super) refused: Vec<Refusal>,
    /// The scan ended before the pass did: grids may be missing.
    pub(super) cut: bool,
    /// It ended the look for the codes with no margin on a dark ground
    /// ([`Left::is_late`]).
    pub(super) late: bool,
}

/// rqrr's binarization of a luma plane, `true` where it paints a pixel
/// black: the adaptive threshold of the pinned `PreparedImage::prepare`
/// (quirc lineage), whose grids the search is held to.
///
/// Two running averages sweep every row, one from each end; each step is
/// `average * (span - 1) / span + pixel`, with `span` an eighth of the
/// width. A pixel is black when it is under 95 % of the mean of the two
/// averages at its column.
///
/// rqrr divides three times per pixel, and two of those divisions sit on
/// the path from one step of a sweep to the next: they set the pace of the
/// whole pass. Here a step shifts when `span` is a power of two (a width
/// of 512, 1024 or 2048) and multiplies by the reciprocal of `span`
/// otherwise ([`quotient`]), and the comparison is cross-multiplied. Same
/// integers, same bitmap: the test `binarize_matches_rqrr` reads rqrr's
/// own back.
///
/// An average stays within `255 * span`, so the product a step divides
/// stays within `255 * span²`: the reciprocal is exact while `255 * span³`
/// fits 64 bits (a width of three million pixels), and the division itself
/// answers past that. Everything is counted in 64 bits on every machine: a
/// `usize` of 32 holds these products up to a width of 32,839 pixels.
pub(super) fn binarize(luma: &LumaImage) -> Vec<bool> {
    let span = u64::from(luma.width() / 8).max(1);
    if span.is_power_of_two() {
        let shift = span.trailing_zeros();
        binarize_with(luma, span, |average| (average * (span - 1)) >> shift)
    } else if span
        .checked_pow(3)
        .is_some_and(|cube| cube.checked_mul(255).is_some())
    {
        let reciprocal = reciprocal(span);
        binarize_with(luma, span, |average| {
            quotient(average * (span - 1), reciprocal)
        })
    } else {
        binarize_with(luma, span, |average| average * (span - 1) / span)
    }
}

/// `⌈2⁶⁴ / span⌉` for a `span` of two or more.
fn reciprocal(span: u64) -> u64 {
    // one more than ⌊(2⁶⁴ - 1) / span⌋, whether `span` divides 2⁶⁴ or not
    u64::MAX / span + 1
}

/// `⌊n / span⌋` from the [`reciprocal`] of `span`, exact while `n * span`
/// fits 64 bits: `reciprocal * span` is `2⁶⁴ + e` with `e < span`, so
/// `n * reciprocal / 2⁶⁴` is `n / span` plus `n * e / (span * 2⁶⁴)`, a
/// surplus under `1 / span` that cannot reach the next whole number.
fn quotient(n: u64, reciprocal: u64) -> u64 {
    ((u128::from(reciprocal) * u128::from(n)) >> 64) as u64
}

/// [`binarize`] under one way to take `average * (span - 1) / span`.
fn binarize_with(luma: &LumaImage, span: u64, decay: impl Fn(u64) -> u64) -> Vec<bool> {
    let width = luma.width() as usize;
    let mut black = Vec::with_capacity(luma.data().len());
    let mut sums = vec![0_u64; width];
    let scale = 200 * span;
    // rqrr's `avg_u` and `avg_v`: neither restarts at a new row, and the one
    // that ended a row at the right edge sweeps the next row from there
    let (mut forward, mut backward) = (0_u64, 0_u64);
    for row in luma.data().chunks_exact(width.max(1)) {
        sums.fill(0);
        for (x, (&front, &back)) in row.iter().zip(row.iter().rev()).enumerate() {
            forward = decay(forward) + u64::from(front);
            backward = decay(backward) + u64::from(back);
            sums[x] += forward;
            sums[width - 1 - x] += backward;
        }
        // `pixel < sum * 95 / (200 * span)` without the division: for whole
        // numbers, p < ⌊a / b⌋ exactly when (p + 1) · b ≤ a
        black.extend(
            row.iter()
                .zip(&sums)
                .map(|(&pixel, &sum)| (u64::from(pixel) + 1) * scale <= sum * 95),
        );
        std::mem::swap(&mut forward, &mut backward);
    }
    black
}

/// The side of the square around a pixel that [`binarize_near`] holds it to,
/// in pixels. Measured on photographs of codes under shadows, reflections and
/// strong light, looked at again where [`binarize`] left a finder pattern: any
/// side from 11 to 25 pixels reads about as many codes more, 21 the most and
/// none that is not there. A finder pattern has seven modules a side, so the
/// square goes past one of modules up to three pixels wide; the dark of wider
/// ones comes out hollow from seven pixels on, and those codes are found in a
/// smaller copy only.
const NEAR: usize = 21;

/// A luma plane, `true` where a pixel is darker than what stands right around
/// it: under 95 % of the mean of the square of [`NEAR`] pixels a side whose
/// middle it is, or of the part of that square the image holds.
///
/// [`binarize`] holds a pixel to an eighth of its row on either side. Where
/// the light changes in less than that, at the edge of a shadow or beside a
/// reflection, it paints paper black or ink white: this one looks nearer, up
/// and down as well as along the row.
fn binarize_near(luma: &LumaImage) -> Vec<bool> {
    let (width, height) = (luma.width() as usize, luma.height() as usize);
    let reach = NEAR / 2;
    let row = |y: usize| &luma.data()[y * width..][..width];
    let mut black = Vec::with_capacity(luma.data().len());
    // what each column holds of the rows of the square, and all the columns
    // before each one together
    let mut columns = vec![0_u64; width];
    let mut before = vec![0_u64; width + 1];
    for y in 0..reach.min(height) {
        for (column, &pixel) in columns.iter_mut().zip(row(y)) {
            *column += u64::from(pixel);
        }
    }
    for y in 0..height {
        if y + reach < height {
            for (column, &pixel) in columns.iter_mut().zip(row(y + reach)) {
                *column += u64::from(pixel);
            }
        }
        if y > reach {
            for (column, &pixel) in columns.iter_mut().zip(row(y - reach - 1)) {
                *column -= u64::from(pixel);
            }
        }
        let mut sum = 0;
        for (all, column) in before[1..].iter_mut().zip(&columns) {
            sum += column;
            *all = sum;
        }
        let rows = (y + reach + 1).min(height) - y.saturating_sub(reach);
        black.extend(row(y).iter().enumerate().map(|(x, &pixel)| {
            let (from, to) = (x.saturating_sub(reach), (x + reach + 1).min(width));
            let pixels = (rows * (to - from)) as u64;
            u64::from(pixel) * pixels * 100 < (before[to] - before[from]) * 95
        }));
    }
    black
}

/// One pass over an image: every flat grid it holds, read, until `ends` ends
/// it. The codes on surfaces that are not flat are left aside.
pub(super) fn decode_within(luma: &LumaImage, ends: Ends<'_>) -> Pass {
    let black = binarize(luma);
    read_flat(Bitmap::new(luma.width() as usize, &black), ends).0
}

/// Every grid of an image, flat or not, to its end.
#[cfg(test)]
pub(super) fn decode(luma: &LumaImage) -> Pass {
    let black = binarize(luma);
    read(Bitmap::new(luma.width() as usize, &black).with(luma.data()))
}

/// The grids of a black and white image, flat or not, each read to its end.
#[cfg(test)]
pub(super) fn read(image: Bitmap<'_>) -> Pass {
    let (mut pass, left) = read_flat(image, Ends::NEVER);
    pass.found.extend(read_bent(left, &[]).0);
    pass
}

/// The flat grids of a black and white image, each read ([`decode_within`]),
/// and what is left of it to look for bent codes in ([`read_bent`]).
pub(super) fn read_flat<'b>(image: Bitmap<'b>, ends: Ends<'b>) -> (Pass, Left<'b>) {
    let mut pass = Pass {
        found: Vec::new(),
        aside: Vec::new(),
        rescue: Vec::new(),
        refused: Vec::new(),
        cut: false,
        late: false,
    };
    let left = qr_grids::find(image, ends, |grid| {
        // a letter looks like one of these patterns: a grid of theirs that does
        // not read is no code to rescue, and refuses nothing
        if grid.open {
            return show(&mut pass.aside, late_read(grid, None));
        }
        match decide(&grid.modules) {
            Decision::Read {
                way,
                parsed,
                margin,
            } => {
                // a word errors alone took past the Annex B reserve publishes
                // nothing unless another read confirms its content: S5 may
                // rescue its grid
                if margin < 0 {
                    pass.rescue.push(candidate(grid, way.clone()));
                }
                pass.found.push(detection(
                    corners(grid),
                    grid.modules.size(),
                    way.reading,
                    parsed,
                    margin,
                ));
                margin >= 0
            }
            Decision::Malformed(port) => {
                pass.refused.push(Refusal {
                    port: port.map(super::port_key),
                    place: Some(corners(grid)),
                    grid: measured(grid),
                });
                true
            }
            Decision::Nothing(way) => {
                pass.rescue.extend(way.map(|way| candidate(grid, way)));
                false
            }
        }
    });
    pass.cut = left.is_cut();
    pass.late = left.is_late();
    (pass, left)
}

/// The codes on surfaces that are not flat ([`super::qr_surface`]), looked
/// for in what [`read_flat`] left and outside the codes that another reader
/// read, whose corners `read` holds, and what is left then ([`read_near`]).
pub(super) fn read_bent(left: Left<'_>, read: &[[Point; 4]]) -> (Vec<RawDetection>, Rest) {
    let mut found = Vec::new();
    let rest = left.bent(read, |grid| show(&mut found, late_read(grid, None)));
    (found, rest)
}

/// The codes of an image with one of their finder patterns out of sight, looked
/// for among the `patterns` that no code read holds, until `ends` ends the
/// scan. `true` when it ended first.
pub(super) fn read_hidden(
    luma: &LumaImage,
    patterns: Vec<Stone>,
    ends: Ends<'_>,
) -> (Vec<RawDetection>, bool) {
    let black = binarize(luma);
    let image = Bitmap::new(luma.width() as usize, &black);
    read_past(image, patterns, ends)
}

/// [`read_hidden`] of a black and white image.
///
/// Two patterns and a guess lay such a grid, so it is held to the marks that
/// the third leaves whole ([`Modules::read_past`]), and has to hold something:
/// a page of zeros between two patterns is a word of the correction too.
pub(super) fn read_past(
    image: Bitmap<'_>,
    patterns: Vec<Stone>,
    ends: Ends<'_>,
) -> (Vec<RawDetection>, bool) {
    let mut found = Vec::new();
    let cut = qr_grids::look_past(image, patterns, ends, |grid, hidden| {
        let read = late_read(grid, Some(hidden));
        show(&mut found, read.filter(|read| !read.raw.is_empty()))
    });
    (found, cut)
}

/// The small and blurred codes of an image, whose modules only their light tells
/// ([`qr_blurred`]), until `ends` ends the scan. `true` when it ended first.
///
/// Such a grid lies where the known modules of a code of its size stand, and
/// has to hold something as well: a page of zeros is a word of the correction
/// too.
pub(super) fn read_blurred(luma: &LumaImage, ends: Ends<'_>) -> (Vec<RawDetection>, bool) {
    let mut found = Vec::new();
    let cut = qr_blurred::look(luma, ends, |modules, bounds| {
        let read = match decide(modules) {
            Decision::Read {
                way,
                parsed,
                margin,
            } if margin >= 0 && !parsed.bytes.is_empty() => Some(detection(
                bounds,
                modules.size(),
                way.reading,
                parsed,
                margin,
            )),
            _ => None,
        };
        show(&mut found, read)
    });
    (found, cut)
}

/// Every look at a black and white image, each to its end.
#[cfg(fuzzing)]
pub(super) fn read_all(image: Bitmap<'_>) {
    let (_, left) = read_flat(image, Ends::NEVER);
    let (_, rest) = read_bent(left, &[]);
    read_past(image, rest.patterns, Ends::NEVER);
}

/// The codes of an image that the light hides from [`binarize`], looked for
/// where a pixel is held to what stands right around it ([`binarize_near`]),
/// then with no light above the paper of the `patterns` still in no code
/// ([`without_the_lamp`]), for `most` pixels in all and outside the codes read,
/// whose corners `read` holds. Those read by the light rings of their patterns
/// alone come apart ([`Pass::aside`]). `true` when `ends` ended the scan first.
///
/// What stands right around a pixel may put every pattern in a code. A lamp
/// hides another code all the same, patterns and all, so the paper is then the
/// one of the codes just read.
pub(super) fn read_near(
    luma: &LumaImage,
    most: u64,
    patterns: &[qr_grids::Stone],
    read: &[[Point; 4]],
    ends: Ends<'_>,
) -> (Vec<RawDetection>, Vec<RawDetection>, bool) {
    let width = luma.width() as usize;
    let (mut found, mut aside) = (Vec::new(), Vec::new());
    let near = binarize_near(luma);
    let image = Bitmap::new(width, &near).with(luma.data());
    let rest = qr_grids::find_again(image, ends, most, read, |grid| {
        let to = if grid.open { &mut aside } else { &mut found };
        show(to, late_read(grid, None))
    });
    let late = rest.cut || rest.late;
    if rest.cut || rest.work() == 0 {
        return (found, aside, late);
    }
    let known: Vec<_> = read
        .iter()
        .copied()
        .chain(found.iter().filter_map(|read| read.location))
        .collect();
    let outside = |codes| {
        let patterns = patterns.iter();
        patterns.filter(move |pattern| !qr_grids::is_read(codes, pattern.center))
    };
    let all_read = outside(&known[..]).next().is_none();
    let told = outside(if all_read { read } else { &known });
    let Some(even) = without_the_lamp(luma, told) else {
        return (found, aside, late);
    };
    let black = binarize(&even);
    let image = Bitmap::new(width, &black).with(even.data());
    let rest = qr_grids::find_again(image, ends, rest.work(), &known, |grid| {
        let to = if grid.open { &mut aside } else { &mut found };
        show(to, late_read(grid, None))
    });
    (found, aside, late || rest.cut || rest.late)
}

/// An image with nothing much lighter than the paper of these finder
/// `patterns`: a lamp, its reflection or a window beside a code counts for no more
/// than paper in the means that [`binarize`] holds a pixel to, and its glow
/// paints no paper black. `None` where nothing in the image is a third lighter
/// than that paper: the first pass saw all of it.
///
/// The paper of a pattern is the lightest of sixteen pixels on a circle of two
/// modules around its middle: however it is turned, some of them lie in its
/// light ring. Of several patterns the lightest paper counts.
fn without_the_lamp<'p>(
    luma: &LumaImage,
    patterns: impl Iterator<Item = &'p qr_grids::Stone>,
) -> Option<LumaImage> {
    let paper = patterns
        .filter_map(|pattern| paper_of(luma, pattern))
        .max()?;
    let lightest = luma.data().iter().copied().max()?;
    if u32::from(lightest) * 3 <= u32::from(paper) * 4 {
        return None;
    }
    // a fifth more than one pixel of the paper: another may be lighter
    let most = paper.saturating_add(paper / 5);
    let data = luma.data().iter().map(|&light| light.min(most)).collect();
    Some(LumaImage::new(data, luma.width(), luma.height()))
}

/// Sixteen places on a circle of radius one, a sixteenth of a turn apart. A
/// table, so that every platform gives the same bits.
const CIRCLE: [(f32, f32); 16] = {
    const A: f32 = 0.923_879_5;
    const B: f32 = std::f32::consts::FRAC_1_SQRT_2;
    const C: f32 = 0.382_683_43;
    [
        (1.0, 0.0),
        (A, C),
        (B, B),
        (C, A),
        (0.0, 1.0),
        (-C, A),
        (-B, B),
        (-A, C),
        (-1.0, 0.0),
        (-A, -C),
        (-B, -B),
        (-C, -A),
        (0.0, -1.0),
        (C, -A),
        (B, -B),
        (A, -C),
    ]
};

/// The light of the ring of a finder pattern ([`without_the_lamp`]), `None`
/// where the image holds none of its circle.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a distance in an image of the engines' size"
)]
fn paper_of(luma: &LumaImage, pattern: &qr_grids::Stone) -> Option<u8> {
    let (width, (_, module)) = (luma.width() as usize, pattern.measured());
    let circle = CIRCLE.into_iter().filter_map(|(x, y)| {
        let x = pattern.center.x + (2.0 * module * x) as i32;
        let y = pattern.center.y + (2.0 * module * y) as i32;
        let (x, y) = (usize::try_from(x).ok()?, usize::try_from(y).ok()?);
        let row = luma.data().chunks_exact(width.max(1)).nth(y)?;
        row.get(x).copied()
    });
    circle.max()
}

/// Keeps a read, if it is one, and says whether it is.
fn show(found: &mut Vec<RawDetection>, read: Option<RawDetection>) -> bool {
    let is_one = read.is_some();
    found.extend(read);
    is_one
}

/// What a grid gives that was looked for after the flat ones of the image,
/// and does not read there: a read inside the Annex B reserve, or nothing.
/// One that spends the reserve is not kept for another read to confirm, and
/// a malformed stream refuses nothing. The corners of a grid that is not flat
/// ([`super::qr_surface`]) say where the code is and frame no flat grid, so
/// the read publishes none: the score would measure the patterns of a bent
/// code where a flat one has them. Nor its stream: the score would take what
/// the walk misread for what the code leaves of its correction, on a code
/// that other reads find whole. A finder pattern `hidden` is out of sight.
fn late_read(grid: &qr_grids::Grid, hidden: Option<Hidden>) -> Option<RawDetection> {
    let modules = &grid.modules;
    let decision = match hidden {
        None => decide(modules),
        Some(_) => decided(|orientation| modules.read_past(hidden, orientation)),
    };
    match decision {
        Decision::Read {
            way,
            parsed,
            margin,
        } if margin >= 0 => {
            let read = detection(corners(grid), modules.size(), way.reading, parsed, margin);
            Some(RawDetection {
                corners: read.corners.filter(|_| grid.flat),
                masked_stream: read.masked_stream.filter(|_| grid.flat),
                ..read
            })
        }
        _ => None,
    }
}

/// A grid read one way round.
#[derive(Debug, Clone)]
pub(super) struct Way {
    pub(super) orientation: Orientation,
    pub(super) reading: Reading,
}

/// What a grid holds.
#[derive(Debug)]
pub(super) enum Decision {
    /// The codewords of one way round verify, and their stream is one ISO
    /// 18004 defines: the read, with the worst block's correction margin.
    Read {
        way: Way,
        parsed: Parsed,
        margin: i32,
    },
    /// The codewords verify, and their stream is not one ISO 18004 defines:
    /// what rxing's port reports for it, when that reader tolerates it.
    Malformed(Option<PortRead>),
    /// No way round verifies, or the stream as sampled is malformed and the
    /// transpose verifies to another result: neither a read nor a refusal. A
    /// grid that parses as sampled is a read whatever its transpose holds,
    /// which is not looked at. The grid as sampled, when its format
    /// information reads.
    Nothing(Option<Way>),
}

/// What the grid of `modules` holds: two readings and two corrections at
/// most, whatever it holds, and none of them looks at the image.
pub(super) fn decide(modules: &Modules) -> Decision {
    decided(|orientation| modules.read(orientation))
}

/// [`decide`], of what `read` gives each way round.
fn decided(read: impl Fn(Orientation) -> Option<Reading>) -> Decision {
    settle(|orientation| {
        read(orientation).map(|reading| {
            let derived = reading.rederived();
            let way = Way {
                orientation,
                reading,
            };
            (way, derived)
        })
    })
}

/// Which way round stands, each asked of `read` once at most (`None`: its
/// format information does not read). As sampled a grid stands when it
/// parses. It also stands when it is malformed, unless its transpose verifies
/// to another result: two streams of one grid that differ decide nothing
/// (crafted grids only), never a refusal. When it does not verify, its
/// transpose decides: a symbol mirrored left to right samples as its
/// transpose.
fn settle(read: impl Fn(Orientation) -> Option<(Way, Rederived)>) -> Decision {
    let sampled = match read(Orientation::Sampled) {
        Some((way, Rederived::Parsed { parsed, margin })) => {
            return Decision::Read {
                way,
                parsed,
                margin,
            };
        }
        Some((way, Rederived::Malformed { port })) => {
            return match read(Orientation::Transposed) {
                None | Some((_, Rederived::Unverified)) => Decision::Malformed(port),
                Some((_, Rederived::Malformed { port: other })) if other == port => {
                    Decision::Malformed(port)
                }
                Some(_) => Decision::Nothing(Some(way)),
            };
        }
        Some((way, Rederived::Unverified)) => Some(way),
        None => None,
    };
    match read(Orientation::Transposed) {
        Some((way, Rederived::Parsed { parsed, margin })) => Decision::Read {
            way,
            parsed,
            margin,
        },
        Some((_, Rederived::Malformed { port })) => Decision::Malformed(port),
        Some((_, Rederived::Unverified)) | None => Decision::Nothing(sampled),
    }
}

/// The read of a grid of `size` modules at `bounds`, with the stream and the
/// format that verified: the input of the synthetic UEC error-corrects under
/// the version, the level and the mask published beside it.
fn detection(
    bounds: [Point; 4],
    size: usize,
    reading: Reading,
    parsed: Parsed,
    margin: i32,
) -> RawDetection {
    RawDetection {
        symbology: Symbology::QrCode,
        raw: parsed.bytes,
        eci: EciEvidence::from_marks(parsed.eci),
        masked_stream: Some(reading.stream),
        corners: Some(bounds),
        version: Some(reading.version),
        ec: Some(reading.ec),
        mask: Some(reading.mask),
        fnc1: parsed.fnc1,
        parsed: true,
        engine: EngineKind::QrGrid,
        segments: Segments::Observed(parsed.segments),
        engine_reading: EngineReading::None,
        location: Some(bounds),
        matrix_region: Some(MatrixRegion {
            corners: bounds,
            grid: Grid::of_bounds(bounds, size, UNIT_PIXEL),
        }),
        footprint: grid_footprint(bounds, size, UNIT_PIXEL),
        line: None,
        inverted: false,
        cropped: false,
        second_lines: None,
        characters: Vec::new(),
        locate: None,
        needs_confirmation: false,
        linked_composite: false,
        margin: Margin::Known(margin),
        identifier: super::identifier::Stated::Nothing,
    }
}

/// The rescue input of a grid read one way round.
fn candidate(grid: &qr_grids::Grid, way: Way) -> RescueCandidate {
    let Way {
        orientation,
        reading,
    } = way;
    RescueCandidate {
        stream: reading.stream,
        corners: corners(grid),
        pixel: UNIT_PIXEL,
        version: reading.version,
        ec: reading.ec,
        mask: reading.mask,
        inverted: false, // stamped by the ladder per attempt
        transposed: orientation == Orientation::Transposed,
    }
}

/// The detected grid's corners, in attempt-image pixels.
#[expect(
    clippy::cast_precision_loss,
    reason = "corner coordinates are bounded by Limits::max_dimension (10k) — exact in f32 (2^24)"
)]
fn corners(grid: &qr_grids::Grid) -> [Point; 4] {
    grid.bounds.map(|p| Point {
        x: p.x as f32,
        y: p.y as f32,
    })
}

/// The grid as the ladder measures it: its symbol's outer corners and its
/// modules along a side.
fn measured(grid: &qr_grids::Grid) -> Option<Grid> {
    Grid::of_bounds(corners(grid), grid.modules.size(), UNIT_PIXEL)
}

#[cfg(test)]
pub(super) mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::cast_precision_loss)]

    use super::{
        Bitmap, Decision, Ends, Modules, NEAR, Orientation, Point, RawDetection, Reading, Way,
        binarize, binarize_near, decide, decode, paper_of, qr_grids, quotient, read_bent,
        read_flat, read_near, reciprocal, settle, without_the_lamp,
    };
    use crate::engine::content::{ContentKey, EciEvidence, EciMark, Fnc1};
    use crate::engine::qr_record;
    use crate::input::LumaImage;
    use crate::report::{EcLevel, EngineKind, Symbology};
    use crate::rescue::bitstream::{Parsed, PortRead};
    use crate::rescue::test_symbols::{self, MODULE, code_of, shaded};
    use crate::rescue::{Acceptance, Margin, Rederived, RescueCandidate};

    fn parsed_bytes(bytes: &[u8]) -> Rederived {
        Rederived::Parsed {
            parsed: Parsed {
                bytes: bytes.to_vec(),
                eci: Vec::new(),
                fnc1: Fnc1::None,
                structured_append: false,
                segments: Vec::new(),
                byte_segments: Vec::new(),
            },
            margin: 0,
        }
    }

    fn malformed() -> Rederived {
        Rederived::Malformed { port: None }
    }

    /// A malformed re-derivation whose tolerant reading is `bytes`.
    fn malformed_reading(bytes: &[u8]) -> Rederived {
        Rederived::Malformed {
            port: Some(PortRead {
                bytes: bytes.to_vec(),
                signalled: true,
                fnc1: Fnc1::None,
            }),
        }
    }

    /// What a grid holds, without its streams: the parse and the way round
    /// that gave it, what a refusal names, or the way round kept for S5.
    #[derive(Debug, PartialEq)]
    enum Held {
        Read(Orientation, Vec<u8>, i32),
        Malformed(Option<PortRead>),
        Nothing(Option<Orientation>),
    }

    fn held(decision: Decision) -> Held {
        match decision {
            Decision::Read {
                way,
                parsed,
                margin,
            } => Held::Read(way.orientation, parsed.bytes, margin),
            Decision::Malformed(port) => Held::Malformed(port),
            Decision::Nothing(way) => Held::Nothing(way.map(|way| way.orientation)),
        }
    }

    /// One way round as read: `derived`, behind a stream nobody looks at.
    fn way(orientation: Orientation, derived: Rederived) -> (Way, Rederived) {
        let reading = Reading {
            version: 1,
            ec: EcLevel::M,
            mask: 0,
            stream: crate::engine::MaskedStream {
                bits: Vec::new(),
                bit_len: 0,
            },
        };
        let way = Way {
            orientation,
            reading,
        };
        (way, derived)
    }

    #[test]
    fn one_way_round_of_a_grid_stands_or_none_does() {
        use Orientation::{Sampled, Transposed};
        use Rederived::Unverified;
        // (the case, as sampled, transposed, what the grid holds); `None`:
        // no format information reads that way round
        type Case = (&'static str, Option<Rederived>, Option<Rederived>, Held);
        let abc = || Some(parsed_bytes(b"abc"));
        let read = |orientation| Held::Read(orientation, b"abc".to_vec(), 0);
        let port = |bytes: &[u8]| match malformed_reading(bytes) {
            Rederived::Malformed { port } => port,
            other => panic!("{other:?}"),
        };
        let cases: Vec<Case> = vec![
            ("mirrored", Some(Unverified), abc(), read(Transposed)),
            (
                "mirrored, no format as sampled",
                None,
                abc(),
                read(Transposed),
            ),
            (
                "mirrored and malformed",
                Some(Unverified),
                Some(malformed_reading(b"abc")),
                Held::Malformed(port(b"abc")),
            ),
            (
                "malformed",
                Some(malformed_reading(b"abc")),
                Some(Unverified),
                Held::Malformed(port(b"abc")),
            ),
            (
                "malformed, no format transposed",
                Some(malformed()),
                None,
                Held::Malformed(None),
            ),
            (
                "malformed both ways, the same",
                Some(malformed_reading(b"abc")),
                Some(malformed_reading(b"abc")),
                Held::Malformed(port(b"abc")),
            ),
            (
                "malformed both ways, not the same",
                Some(malformed_reading(b"abc")),
                Some(malformed_reading(b"xyz")),
                Held::Nothing(Some(Sampled)),
            ),
            (
                "malformed, and a parse transposed",
                Some(malformed()),
                abc(),
                Held::Nothing(Some(Sampled)),
            ),
            (
                "neither verifies",
                Some(Unverified),
                Some(Unverified),
                Held::Nothing(Some(Sampled)),
            ),
            (
                "one format reads",
                Some(Unverified),
                None,
                Held::Nothing(Some(Sampled)),
            ),
            (
                "only the format transposed reads",
                None,
                Some(Unverified),
                Held::Nothing(None),
            ),
            ("no format reads", None, None, Held::Nothing(None)),
        ];
        for (name, sampled, transposed, expected) in cases {
            let decision = settle(|orientation| {
                let derived = match orientation {
                    Sampled => sampled.clone(),
                    Transposed => transposed.clone(),
                };
                derived.map(|derived| way(orientation, derived))
            });
            assert_eq!(held(decision), expected, "{name}");
        }
        // a parse as sampled stands, and its transpose is not read
        let decision = settle(|orientation| {
            assert_eq!(orientation, Sampled, "the transpose is not needed");
            abc().map(|derived| way(orientation, derived))
        });
        assert_eq!(held(decision), read(Sampled));
    }

    /// The grids of `luma`, as the search finds and samples them.
    pub(in crate::engine) fn grids_in(luma: &LumaImage) -> Vec<qr_grids::Grid> {
        let (black, mut grids) = (binarize(luma), Vec::new());
        let image = Bitmap::new(luma.width() as usize, &black);
        let left = qr_grids::find(image, Ends::NEVER, |grid| {
            grids.push(grid.clone());
            true
        });
        assert!(!left.is_cut());
        grids
    }

    /// The one grid of `luma`.
    fn grid_of(luma: &LumaImage) -> qr_grids::Grid {
        let mut grids = grids_in(luma);
        assert_eq!(grids.len(), 1);
        grids.remove(0)
    }

    /// What the grids of `luma` give the rescue, each read one way round: as
    /// sampled, or `transposed`.
    pub(crate) fn candidates(luma: &LumaImage, transposed: bool) -> Vec<RescueCandidate> {
        let orientation = if transposed {
            Orientation::Transposed
        } else {
            Orientation::Sampled
        };
        grids_in(luma)
            .iter()
            .map(|grid| {
                let reading = grid.modules.read(orientation).expect("its format reads");
                let way = Way {
                    orientation,
                    reading,
                };
                super::candidate(grid, way)
            })
            .collect()
    }

    /// The one grid of `luma` corrected as sampled, then transposed.
    fn orientations(luma: &LumaImage) -> [Rederived; 2] {
        let modules = grid_of(luma).modules;
        [Orientation::Sampled, Orientation::Transposed].map(|orientation| {
            modules
                .read(orientation)
                .map_or(Rederived::Unverified, |reading| reading.rederived())
        })
    }

    #[test]
    fn one_orientation_of_a_drawn_symbol_verifies() {
        // on real renders exactly one orientation verifies, the transpose of
        // a mirrored symbol, and it is the one that stands
        let eci4 = |b: &mut qrcode::bits::Bits| {
            b.push_eci_designator(4)?;
            b.push_byte_data(&[0xA1])
        };
        let kanji = |b: &mut qrcode::bits::Bits| b.push_kanji_data(&[0x9F, 0xFD]);
        let (v3, m) = (qrcode::Version::Normal(3), qrcode::EcLevel::M);
        // v3-M: 26 parity codewords, no error — a margin of 13
        let located = |bytes: &[u8]| Rederived::Parsed {
            parsed: Parsed {
                bytes: bytes.to_vec(),
                eci: vec![EciMark { value: 4, start: 0 }],
                fnc1: Fnc1::None,
                structured_append: false,
                segments: Vec::new(),
                byte_segments: std::iter::once(0..bytes.len()).collect(),
            },
            margin: 13,
        };
        let kanji_pair = || Rederived::Parsed {
            parsed: Parsed {
                bytes: vec![0x9F, 0xFD],
                eci: Vec::new(),
                fnc1: Fnc1::None,
                structured_append: false,
                segments: vec![crate::engine::content::DoubleByteSpan {
                    mode: crate::engine::content::DoubleByteMode::Kanji,
                    start: 0,
                    end: 2,
                }],
                byte_segments: Vec::new(),
            },
            margin: 13,
        };
        let cases: [(&str, LumaImage, bool, Rederived); 4] = [
            (
                "ECI 4",
                test_symbols::from_segments(v3, m, eci4),
                false,
                located(&[0xA1]),
            ),
            (
                "mirrored ECI 4",
                test_symbols::from_segments_mirrored(v3, m, eci4),
                true,
                located(&[0xA1]),
            ),
            (
                "Kanji 9F FD",
                test_symbols::from_segments(v3, m, kanji),
                false,
                kanji_pair(),
            ),
            (
                "mirrored Kanji 9F FD",
                test_symbols::from_segments_mirrored(v3, m, kanji),
                true,
                kanji_pair(),
            ),
        ];
        for (name, luma, mirrored, verified) in cases {
            let [sampled, transposed] = orientations(&luma);
            let (right, wrong) = if mirrored {
                (transposed, sampled)
            } else {
                (sampled, transposed)
            };
            assert_eq!(right, verified, "{name}: the right way round");
            assert_eq!(wrong, Rederived::Unverified, "{name}: the other one");
            let Rederived::Parsed { parsed, margin } = verified else {
                panic!("{name}: a parse");
            };
            let right = if mirrored {
                Orientation::Transposed
            } else {
                Orientation::Sampled
            };
            assert_eq!(
                held(decide(&grid_of(&luma).modules)),
                Held::Read(right, parsed.bytes, margin),
                "{name}"
            );
        }
    }

    /// Render a QR to a luma plane (default 4-module quiet zone, 6px modules)
    /// and report the symbol version the encoder chose.
    fn render(content: &[u8], ec: qrcode::EcLevel) -> (LumaImage, u8) {
        let code = qrcode::QrCode::with_error_correction_level(content, ec).unwrap();
        let version = match code.version() {
            qrcode::Version::Normal(v) => u8::try_from(v).unwrap(),
            qrcode::Version::Micro(_) => 0,
        };
        let img = code
            .render::<image::Luma<u8>>()
            .module_dimensions(6, 6)
            .build();
        let (w, h) = (img.width(), img.height());
        (LumaImage::new(img.into_raw(), w, h), version)
    }

    #[test]
    fn decodes_a_clean_qr_with_geometry_version_and_meta() {
        // 21-byte payload overflows v1-M (14-byte cap), so the encoder picks
        // v2+. The geometry engine: corners/version/mask/ec are all
        // measured here (the rxing QR path leaves them None).
        let (luma, version) = render(b"https://qrc-ai.com/v2", qrcode::EcLevel::M);
        assert!(version >= 2, "want a v2+ symbol, got v{version}");
        let pass = decode(&luma);
        let d = pass.found.first().expect("a clean QR is read");
        assert_eq!(d.raw, b"https://qrc-ai.com/v2");
        assert_eq!(d.symbology, Symbology::QrCode);
        assert_eq!(d.engine, EngineKind::QrGrid);
        assert_eq!(d.version, Some(version));
        assert_eq!(d.ec, Some(EcLevel::M));
        assert!(d.mask.is_some_and(|m| m <= 7), "mask {:?}", d.mask);
        assert!(d.masked_stream.is_some(), "the sampled stream");
        let corners = d.corners.expect("its corners");
        let side = luma.width() as f32;
        assert!(
            corners
                .iter()
                .all(|p| p.x >= 0.0 && p.x < side && p.y >= 0.0 && p.y < side),
            "{corners:?}"
        );
        assert_eq!(d.fnc1, Fnc1::None, "a plain byte-mode QR is not FNC1");
        assert_eq!(d.eci, EciEvidence::NoEci, "observed: no designator");
        assert!(d.parsed, "the scanner's parser read the stream");
    }

    #[test]
    fn fnc1_and_structured_append_symbols_are_read() {
        // the modes rqrr refused: each reads here, with what its header says
        type Push = fn(&mut qrcode::bits::Bits) -> qrcode::types::QrResult<()>;
        let first: Push = |b| {
            b.push_fnc1_first_position()?;
            b.push_byte_data(b"0109506000134352")
        };
        let second: Push = |b| {
            b.push_fnc1_second_position(37)?;
            b.push_byte_data(b"0109506000134352")
        };
        for (push, raw, fnc1) in [
            (first, &b"0109506000134352"[..], Fnc1::First),
            (second, &b"370109506000134352"[..], Fnc1::Second),
        ] {
            let luma =
                test_symbols::from_segments(qrcode::Version::Normal(3), qrcode::EcLevel::M, push);
            let pass = decode(&luma);
            let [read] = &pass.found[..] else {
                panic!("one read: {:?}", pass.found);
            };
            assert_eq!((read.raw.as_slice(), read.fnc1), (raw, fnc1));
            assert!(read.parsed && pass.rescue.is_empty() && pass.refused.is_empty());
        }
        // structured append: symbol 1 of 2, its parity, then "abc"
        let data = test_symbols::stream(
            "0011 0000 0001 01100000 0100 00000011 01100001 01100010 01100011 0000",
        );
        let luma =
            test_symbols::from_codewords(qrcode::Version::Normal(1), qrcode::EcLevel::M, &data);
        let pass = decode(&luma);
        let [read] = &pass.found[..] else {
            panic!("one read: {:?}", pass.found);
        };
        assert_eq!((read.raw.as_slice(), read.fnc1), (&b"abc"[..], Fnc1::None));
    }

    #[test]
    fn a_blank_image_yields_no_detection_and_never_panics() {
        // No finder patterns, no grid. (The panic-isolation boundary itself
        // lives in engine::run_isolated, exercised in mod.rs.)
        let blank = LumaImage::new(vec![255u8; 48 * 48], 48, 48);
        let pass = decode(&blank);
        assert!(pass.found.is_empty() && pass.rescue.is_empty() && pass.refused.is_empty());
    }

    #[test]
    fn a_read_carries_its_declarations() {
        // the ECI 4 designator, at the byte it takes effect
        let luma =
            test_symbols::from_segments(qrcode::Version::Normal(3), qrcode::EcLevel::M, |b| {
                b.push_numeric_data(b"12345")?;
                b.push_eci_designator(4)?;
                b.push_byte_data(&[0xA1])
            });
        let pass = decode(&luma);
        let d = pass.found.first().expect("the clean render is read");
        assert_eq!(d.raw, b"12345\xA1");
        assert_eq!(
            d.eci,
            EciEvidence::Located(vec![EciMark { value: 4, start: 5 }])
        );
    }

    #[test]
    fn a_kanji_pair_is_its_shift_jis_value() {
        // Shift JIS 9F FD is the 13-bit Kanji value 5949 (ISO 18004 §7.4.6);
        // rqrr wrote it DF FD (the `kanji` line of `drawn.txt`)
        let luma =
            test_symbols::from_segments(qrcode::Version::Normal(3), qrcode::EcLevel::M, |b| {
                b.push_kanji_data(&[0x9F, 0xFD])
            });
        let pass = decode(&luma);
        let d = pass.found.first().expect("the clean render is read");
        assert_eq!(d.raw, vec![0x9F, 0xFD]);
        assert_eq!(d.eci, EciEvidence::NoEci);
        assert!(d.parsed);
    }

    #[test]
    fn a_mirrored_symbol_is_read_on_the_transposed_grid() {
        let luma = test_symbols::from_segments_mirrored(
            qrcode::Version::Normal(3),
            qrcode::EcLevel::M,
            |b| {
                b.push_eci_designator(4)?;
                b.push_byte_data(&[0xA1])
            },
        );
        let pass = decode(&luma);
        let d = pass.found.first().expect("the mirrored render is read");
        assert_eq!(d.raw, vec![0xA1]);
        assert_eq!(
            d.eci,
            EciEvidence::Located(vec![EciMark { value: 4, start: 0 }])
        );
        assert!(d.parsed);
    }

    #[test]
    fn a_mirrored_read_publishes_the_verified_stream() {
        // The read publishes the stream and format of the orientation that
        // decided — the transpose for a mirrored symbol — and they
        // error-correct errors-only under the published version/EC/mask
        // (the synthetic-UEC input). As sampled, a mirrored format word may
        // still decode, to another word: L/mask 1 reads as L/mask 4, three
        // wrong bits away. L/mask 0 is four away from any, and reads as no
        // format (rqrr took it for H/mask 2).
        let eci4 = |b: &mut qrcode::bits::Bits| {
            b.push_eci_designator(4)?;
            b.push_byte_data(&[0xA1])
        };
        let (v3, m) = (qrcode::Version::Normal(3), qrcode::EcLevel::M);
        let mirrored = |mask| {
            let (version, level) = (qrcode::Version::Normal(2), qrcode::EcLevel::L);
            let (colors, width) = test_symbols::masked_colors(version, level, mask, eci4);
            test_symbols::render(&test_symbols::mirror(&colors, width), width)
        };
        let cases = [
            ("upright", test_symbols::from_segments(v3, m, eci4), false),
            (
                "mirrored",
                test_symbols::from_segments_mirrored(v3, m, eci4),
                true,
            ),
            (
                "mirrored L0",
                mirrored(qrcode::canvas::MaskPattern::Checkerboard),
                true,
            ),
            (
                "mirrored L1",
                mirrored(qrcode::canvas::MaskPattern::HorizontalLines),
                true,
            ),
        ];
        for (name, luma, mirrored) in cases {
            let modules = grid_of(&luma).modules;
            let right = if mirrored {
                Orientation::Transposed
            } else {
                Orientation::Sampled
            };
            let expected = modules.read(right).unwrap();
            let pass = decode(&luma);
            let d = pass.found.first().expect("the render is read");
            let stream = d.masked_stream.as_ref().expect("the verified stream");
            assert_eq!(stream.bits, expected.stream.bits, "{name}");
            let (version, ec, mask) = (d.version.unwrap(), d.ec.unwrap(), d.mask.unwrap());
            let Rederived::Parsed { parsed, .. } =
                crate::rescue::rederive(stream, version, ec, mask, Acceptance::Engine)
            else {
                panic!("{name}: the published stream error-corrects");
            };
            assert_eq!(parsed.bytes, vec![0xA1], "{name}");
            let format = |Reading { ec, mask, .. }| (ec, mask);
            let sampled = modules.read(Orientation::Sampled).map(format);
            match name {
                "mirrored L0" => {
                    assert_eq!(sampled, None, "{name}: no format as sampled");
                    assert_eq!((ec, mask), (EcLevel::L, 0), "{name}");
                }
                "mirrored L1" => {
                    assert_eq!(sampled, Some((EcLevel::L, 4)), "{name}: as sampled");
                    assert_eq!((ec, mask), (EcLevel::L, 1), "{name}");
                }
                _ => {}
            }
        }
    }

    #[test]
    fn a_sheet_of_mirrored_codes_that_carry_fnc1_is_read() {
        // both ways round are tried for every grid of a pass, not for the
        // first of them: six mirrored GS1 codes, six reads
        let gs1 = |b: &mut qrcode::bits::Bits| {
            b.push_fnc1_first_position()?;
            b.push_numeric_data(b"0109506000134352")
        };
        let (colors, width) = test_symbols::masked_colors(
            qrcode::Version::Normal(2),
            qrcode::EcLevel::M,
            qrcode::canvas::MaskPattern::Checkerboard,
            gs1,
        );
        let mirrored = (test_symbols::mirror(&colors, width), width);
        let pass = decode(&test_symbols::row(&vec![mirrored; 6]));
        assert_eq!(pass.found.len(), 6);
        assert!(pass.rescue.is_empty() && pass.refused.is_empty());
        for read in &pass.found {
            assert_eq!(read.raw, b"0109506000134352");
            assert_eq!(read.fnc1, Fnc1::First);
            // v2-M: 16 parity codewords, no error
            assert_eq!(read.margin, Margin::Known(8));
        }
    }

    #[test]
    fn a_read_past_the_reserve_is_a_rescue_input_too() {
        // "abc" symbols at v1-M, five codewords corrected — one past the
        // Annex B reserve (⌊(10 − 2)/2⌋ − 5 = −1). Each is a read that waits
        // for another, and each is a rescue input the way round that
        // verified, mirrored ones transposed
        let data = test_symbols::stream("0100 00000011 01100001 01100010 01100011 0000");
        let (colors, width) = test_symbols::codeword_colors(
            qrcode::Version::Normal(1),
            qrcode::EcLevel::M,
            &data,
            &[6, 8, 10, 12, 14],
        );
        let mirrored = test_symbols::mirror(&colors, width);
        for (colors, transposed) in [(colors, false), (mirrored, true)] {
            let pass = decode(&test_symbols::row(&vec![(colors, width); 6]));
            assert_eq!(pass.found.len(), 6);
            for read in &pass.found {
                assert_eq!(read.raw, b"abc");
                assert_eq!(read.margin, Margin::Known(-1));
            }
            assert_eq!(pass.rescue.len(), 6);
            for (candidate, read) in pass.rescue.iter().zip(&pass.found) {
                assert_eq!(candidate.transposed, transposed);
                assert_eq!(Some(candidate.corners), read.corners);
                assert_eq!(Some(&candidate.stream), read.masked_stream.as_ref());
            }
        }
    }

    #[test]
    fn a_malformed_designator_is_refused() {
        // a 111xxxxx designator, which rqrr read as one byte before "abc",
        // violates ISO 18004 Table 4: no detection, no rescue input, one
        // refusal where the grid is — mirrored or not
        let data =
            test_symbols::stream("0111 11100000 0100 00000011 01100001 01100010 01100011 0000");
        for luma in [
            test_symbols::from_codewords(qrcode::Version::Normal(1), qrcode::EcLevel::M, &data),
            test_symbols::from_codewords_mirrored(
                qrcode::Version::Normal(1),
                qrcode::EcLevel::M,
                &data,
            ),
        ] {
            let pass = decode(&luma);
            assert!(pass.found.is_empty(), "{:?}", pass.found);
            assert!(pass.rescue.is_empty());
            let [refusal] = &pass.refused[..] else {
                panic!("one refused stream: {:?}", pass.refused);
            };
            assert_eq!(refusal.port, None, "the port refuses it too");
            assert!(refusal.place.is_some(), "the grid's bounds");
            let grid = refusal.grid.expect("and the grid's");
            assert_eq!(grid.modules, 21);
            // the outer corners of 21 modules of 6 px past the 4-module
            // quiet zone, mirrored or not
            let (lo, hi) = (24.0, 24.0 + 21.0 * 6.0);
            for corner in grid.outer {
                for v in [corner.x, corner.y] {
                    assert!((v - lo).abs() < 1.0 || (v - hi).abs() < 1.0, "{corner:?}");
                }
            }
        }
        // above the register: rxing's port signals a designator and reads
        // "abc" — the refusal names that content
        let data = test_symbols::stream(
            "0111 11001111 01000010 01000000 0100 00000011 01100001 01100010 01100011 0000",
        );
        let luma =
            test_symbols::from_codewords(qrcode::Version::Normal(1), qrcode::EcLevel::M, &data);
        let pass = decode(&luma);
        assert!(pass.found.is_empty());
        let [refusal] = &pass.refused[..] else {
            panic!("one refused stream: {:?}", pass.refused);
        };
        assert_eq!(
            refusal.port,
            Some(ContentKey {
                raw: b"abc".to_vec(),
                eci: EciEvidence::Signalled,
                fnc1: Fnc1::None,
            })
        );
    }

    #[test]
    fn a_grid_with_fnc1_is_read_or_refused_either_way_round() {
        let gs1 = |b: &mut qrcode::bits::Bits| {
            b.push_eci_designator(26)?;
            b.push_fnc1_first_position()?;
            b.push_numeric_data(b"0109506000134352")
        };
        let (v1, v3) = (qrcode::Version::Normal(1), qrcode::Version::Normal(3));
        let m = qrcode::EcLevel::M;
        let second_then_first = test_symbols::stream(
            "1001 00100101 0101 0100 00000011 01100001 01100010 01100011 0000",
        );
        for (luma, right) in [
            (
                test_symbols::from_segments(v3, m, gs1),
                Orientation::Sampled,
            ),
            (
                test_symbols::from_segments_mirrored(v3, m, gs1),
                Orientation::Transposed,
            ),
        ] {
            let pass = decode(&luma);
            let [read] = &pass.found[..] else {
                panic!("{right:?}: {:?}", pass.found);
            };
            assert_eq!(read.raw, b"0109506000134352", "{right:?}");
            let eci26 = EciMark {
                value: 26,
                start: 0,
            };
            assert_eq!(read.eci, EciEvidence::Located(vec![eci26]), "{right:?}");
            assert_eq!(read.fnc1, Fnc1::First, "{right:?}");
            let expected = grid_of(&luma).modules.read(right).unwrap().stream;
            assert_eq!(read.masked_stream, Some(expected), "{right:?}");
        }
        for luma in [
            test_symbols::from_codewords(v1, m, &second_then_first),
            test_symbols::from_codewords_mirrored(v1, m, &second_then_first),
        ] {
            let pass = decode(&luma);
            assert!(pass.found.is_empty() && pass.rescue.is_empty());
            let [refusal] = &pass.refused[..] else {
                panic!("one refused stream: {:?}", pass.refused);
            };
            assert_eq!(
                refusal.port,
                Some(ContentKey {
                    raw: b"37abc".to_vec(),
                    eci: EciEvidence::NoEci,
                    fnc1: Fnc1::First,
                })
            );
        }
    }

    #[test]
    fn a_grid_that_verifies_neither_way_round_is_the_rescue_input_as_sampled() {
        let luma = test_symbols::from_corrupted_codewords(
            qrcode::Version::Normal(1),
            qrcode::EcLevel::M,
            &test_symbols::stream("0101 0100 00000011 01100001 01100010 01100011 0000"),
            &[0, 2, 4, 6, 8, 10],
        );
        let pass = decode(&luma);
        assert!(pass.found.is_empty() && pass.refused.is_empty());
        let [candidate] = &pass.rescue[..] else {
            panic!("one rescue input: {:?}", pass.rescue);
        };
        assert!(!candidate.transposed && !candidate.inverted);
        let sampled = grid_of(&luma).modules.read(Orientation::Sampled).unwrap();
        assert_eq!(candidate.stream, sampled.stream);
        assert_eq!(
            (candidate.version, candidate.ec, candidate.mask),
            (sampled.version, sampled.ec, sampled.mask)
        );
    }

    fn symbol_grid(colors: &[qrcode::Color]) -> qr_grids::Grid {
        assert_eq!(colors.len(), 25 * 25);
        qr_grids::Grid {
            bounds: [(11, 13), (211, 17), (207, 219), (9, 215)]
                .map(|(x, y)| qr_grids::Point { x, y }),
            modules: Modules::sampled(25, |row, column| {
                colors[row * 25 + column] == qrcode::Color::Dark
            }),
            flat: true,
            open: false,
        }
    }

    /// Actual sampled/transposed codewords, with the L/1 -> L/4 format
    /// relation checked before imposing any syndrome or payload constraints:
    /// the transposed word of L/1 is three wrong bits from L/4, a format any
    /// decoder reads.
    fn dual_words(colors: &[qrcode::Color]) -> [Vec<u8>; 2] {
        let modules = symbol_grid(colors).modules;
        [(Orientation::Sampled, 1), (Orientation::Transposed, 4)].map(|(orientation, mask)| {
            let read = modules.read(orientation).unwrap();
            assert_eq!((read.version, read.ec, read.mask), (2, EcLevel::L, mask));
            let stream = read.stream;
            assert_eq!(stream.bit_len, 359);
            crate::matrix::zigzag::unmask_to_codewords(&stream.bits, stream.bit_len, 2, mask)
                .unwrap()
        })
    }

    fn bits_of(bytes: &[u8]) -> Vec<bool> {
        bytes
            .iter()
            .flat_map(|byte| (0..8).map(move |bit| byte & (0x80 >> bit) != 0))
            .collect()
    }

    /// Affine GF(2) constraints only construct a fixture. The tests below
    /// independently re-encode its parity and check both real readings.
    fn dual_constraints(colors: &[qrcode::Color], prefix_lengths: [usize; 2]) -> Vec<bool> {
        let mut constraints = Vec::new();
        for (i, word) in dual_words(colors).iter().enumerate() {
            let blocks = crate::matrix::deinterleave::deinterleave(word, 2, 1);
            let mut data = Vec::new();
            for block in blocks {
                constraints.extend(bits_of(&crate::matrix::gf256::syndromes(
                    &block.bytes,
                    block.npar,
                )));
                data.extend_from_slice(&block.bytes[..block.bytes.len() - block.npar]);
            }
            constraints.extend_from_slice(&bits_of(&data)[..prefix_lengths[i]]);
        }
        constraints
    }

    /// Solve one bounded binary system; free variables are zero. Inconsistent
    /// constraints fail the fixture, never skip the behavioral assertion.
    fn solve_fixture(mut rows: Vec<Vec<bool>>, variables: usize) -> Vec<bool> {
        let mut pivots = Vec::new();
        for column in 0..variables {
            let rank = pivots.len();
            let Some(pivot) = (rank..rows.len()).find(|&row| rows[row][column]) else {
                continue;
            };
            rows.swap(rank, pivot);
            let pivot_row = rows[rank].clone();
            for row in rows.iter_mut().skip(rank + 1) {
                if row[column] {
                    for (value, &pivot) in row.iter_mut().zip(&pivot_row).skip(column) {
                        *value ^= pivot;
                    }
                }
            }
            pivots.push(column);
        }
        assert!(
            rows.iter().skip(pivots.len()).all(|row| !row[variables]),
            "dual-orientation fixture constraints must have a solution"
        );
        let mut solution = vec![false; variables];
        for (row, &column) in rows.iter().zip(&pivots).rev() {
            solution[column] = row[variables]
                ^ row[..variables]
                    .iter()
                    .zip(&solution)
                    .skip(column + 1)
                    .fold(false, |sum, (&coefficient, &value)| {
                        sum ^ (coefficient & value)
                    });
        }
        solution
    }

    pub(in crate::engine) fn dual_symbol(prefixes: [&str; 2]) -> Vec<qrcode::Color> {
        let (mut colors, width) = test_symbols::masked_colors(
            qrcode::Version::Normal(2),
            qrcode::EcLevel::L,
            qrcode::canvas::MaskPattern::HorizontalLines,
            |bits| bits.push_byte_data(b"A"),
        );
        assert_eq!(width, 25);
        let positions = crate::matrix::zigzag::zigzag_positions(2);
        assert_eq!(positions.len(), 359);
        let prefixes = prefixes.map(|prefix| {
            prefix
                .bytes()
                .filter(|byte| !byte.is_ascii_whitespace())
                .map(|byte| {
                    assert!(matches!(byte, b'0' | b'1'));
                    byte == b'1'
                })
                .collect::<Vec<_>>()
        });
        let lengths = [prefixes[0].len(), prefixes[1].len()];
        // v2-L: one block with 10 parity bytes, both ways round.
        let target = [
            vec![false; 80],
            prefixes[0].clone(),
            vec![false; 80],
            prefixes[1].clone(),
        ]
        .concat();
        let initial = dual_constraints(&colors, lengths);
        assert_eq!(initial.len(), target.len());
        let mut rows: Vec<Vec<bool>> = initial
            .iter()
            .zip(&target)
            .map(|(&value, &wanted)| {
                let mut row = vec![false; positions.len() + 1];
                row[positions.len()] = value ^ wanted;
                row
            })
            .collect();
        for (column, &(y, x)) in positions.iter().enumerate() {
            colors[y * width + x] = !colors[y * width + x];
            let changed = dual_constraints(&colors, lengths);
            for ((row, &value), &original) in rows.iter_mut().zip(&changed).zip(&initial) {
                row[column] = value ^ original;
            }
            colors[y * width + x] = !colors[y * width + x];
        }
        let solution = solve_fixture(rows, positions.len());
        for (&toggle, &(y, x)) in solution.iter().zip(&positions) {
            if toggle {
                colors[y * width + x] = !colors[y * width + x];
            }
        }
        assert_eq!(dual_constraints(&colors, lengths), target);
        // An independent encoder checks both complete words. Syndrome zero
        // from the construction path alone is not a parity oracle.
        for (i, word) in dual_words(&colors).iter().enumerate() {
            let blocks = crate::matrix::deinterleave::deinterleave(word, 2, 1);
            let data: Vec<u8> = blocks
                .iter()
                .flat_map(|block| {
                    block.bytes[..block.bytes.len() - block.npar]
                        .iter()
                        .copied()
                })
                .collect();
            let ec = qrcode::EcLevel::L;
            let (data, parity) =
                qrcode::ec::construct_codewords(&data, qrcode::Version::Normal(2), ec).unwrap();
            assert_eq!([data, parity].concat(), *word, "orientation {i} parity");
        }
        colors
    }

    #[test]
    fn two_streams_of_one_grid_that_differ_decide_nothing() {
        // The two masks make sampled mode 0111 transpose to mode 0100.
        // An oversized byte count is malformed both ways; an empty byte
        // segment can instead precede a tolerant ECI or a terminator.
        let invalid_eci = "0111 111";
        let oversized_count = "0100 11111111";
        let above_register = "0100 00000000 0111 11001111 01000010 01000000 0000";
        let empty_byte_segment = Rederived::Parsed {
            parsed: Parsed {
                bytes: Vec::new(),
                eci: Vec::new(),
                fnc1: Fnc1::None,
                structured_append: false,
                segments: Vec::new(),
                byte_segments: std::iter::once(0..0).collect(),
            },
            margin: 4,
        };
        let nothing = || Held::Nothing(Some(Orientation::Sampled));
        for (prefix, other, expected) in [
            (oversized_count, malformed(), Held::Malformed(None)),
            (above_register, malformed_reading(b""), nothing()),
            ("0100 00000000 0000", empty_byte_segment, nothing()),
        ] {
            let colors = dual_symbol([invalid_eci, prefix]);
            let grid = symbol_grid(&colors);
            let sampled = grid.modules.read(Orientation::Sampled).unwrap();
            let transposed = grid.modules.read(Orientation::Transposed).unwrap();
            let format = |read: &Reading| (read.version, read.ec, read.mask);
            assert_eq!(format(&sampled), (2, EcLevel::L, 1));
            assert_eq!(format(&transposed), (2, EcLevel::L, 4));
            assert_eq!(sampled.rederived(), malformed());
            assert_eq!(transposed.rederived(), other);
            assert_eq!(held(decide(&grid.modules)), expected);
        }
    }

    #[test]
    fn a_drawn_grid_of_two_streams_that_differ_is_neither_read_nor_refused() {
        // as sampled "A" behind a designator ISO/IEC 18004 does not define,
        // transposed an empty byte segment: rqrr read "A" (the line `two
        // orientations` of `drawn.txt`)
        let colors = dual_symbol([
            "0111 11100000 0100 00000001 01000001 0000",
            "0100 00000000 0000",
        ]);
        let luma = test_symbols::render(&colors, 25);
        let pass = decode(&luma);
        assert!(pass.found.is_empty() && pass.refused.is_empty());
        let [candidate] = &pass.rescue[..] else {
            panic!("one rescue input: {:?}", pass.rescue);
        };
        assert!(!candidate.transposed);
        assert_eq!((candidate.version, candidate.ec), (2, EcLevel::L));
        assert_eq!(candidate.mask, 1);
        // S5 corrects both ways no better: the grid stays unread
        assert!(crate::rescue::attempt(&luma, candidate).is_none());
    }

    #[test]
    fn a_parse_as_sampled_stands_whatever_its_transpose_reads() {
        // ECI 4 then A1 as sampled, an empty byte segment transposed
        let colors = dual_symbol([
            "0111 00000100 0100 00000001 10100001 0000",
            "0100 00000000 0000",
        ]);
        let grid = symbol_grid(&colors);
        let transposed = grid.modules.read(Orientation::Transposed).unwrap();
        assert!(matches!(transposed.rederived(), Rederived::Parsed { .. }));
        assert_eq!(
            held(decide(&grid.modules)),
            Held::Read(Orientation::Sampled, vec![0xA1], 4)
        );
    }

    /// The modules of a symbol of no text whose blocks each hold `errors` of
    /// their parity codewords wrong, and the last one `more` of them.
    pub(in crate::engine) fn crowded(
        version: u8,
        ec: EcLevel,
        errors: impl Fn(usize) -> usize,
        more: usize,
    ) -> Modules {
        let (level, column) = match ec {
            EcLevel::L => (qrcode::EcLevel::L, 1),
            EcLevel::M => (qrcode::EcLevel::M, 0),
            EcLevel::Q => (qrcode::EcLevel::Q, 3),
            EcLevel::H => (qrcode::EcLevel::H, 2),
        };
        let blocks =
            crate::matrix::deinterleave::deinterleave(&[0; 3706], usize::from(version), column);
        let data: usize = blocks.iter().map(|b| b.bytes.len() - b.npar).sum();
        // the parity codewords are written a row of every block at a time
        let errors = errors(blocks[0].npar);
        let last = blocks.len() - 1;
        let corrupt: Vec<usize> = (0..errors)
            .flat_map(|row| (0..blocks.len()).map(move |block| (row, block)))
            .chain((errors..errors + more).map(|row| (row, last)))
            .map(|(row, block)| data + row * blocks.len() + block)
            .collect();
        let version = qrcode::Version::Normal(i16::from(version));
        let (colors, width) = test_symbols::codeword_colors(version, level, &[0], &corrupt);
        Modules::sampled(width, |row, column| {
            colors[row * width + column] == qrcode::Color::Dark
        })
    }

    /// The multiplications it takes to decide what a grid holds, and whether
    /// it holds a read.
    pub(in crate::engine) fn multiplications(modules: &Modules) -> (u64, bool) {
        use crate::matrix::gf256::MULTIPLICATIONS;
        MULTIPLICATIONS.set(0);
        let read = matches!(decide(modules), Decision::Read { .. });
        (MULTIPLICATIONS.get(), read)
    }

    #[test]
    fn the_last_block_fails() {
        // version 40: every block holds as many errors as it corrects, and
        // the last one more. All of them are corrected before the grid is
        // given up as sampled, then its transpose is tried, and that is the
        // end of it: a rescue input, for less work than two whole readings
        for ec in [EcLevel::L, EcLevel::M, EcLevel::Q, EcLevel::H] {
            let half = |npar| npar / 2;
            let (whole, read) = multiplications(&crowded(40, ec, half, 0));
            assert!(read, "{ec:?}: every block corrects");
            let refused = crowded(40, ec, half, 1);
            assert_eq!(
                held(decide(&refused)),
                Held::Nothing(Some(Orientation::Sampled)),
                "{ec:?}"
            );
            let (spent, _) = multiplications(&refused);
            assert!(spent > whole * 9 / 10, "{ec:?}: {spent} of {whole}");
            assert!(spent < 2 * whole, "{ec:?}: {spent} of twice {whole}");
        }
    }

    /// A plane of `width` × `height` pixels: runs, ramps and noise, so the
    /// two averages cross the pixels often.
    fn textured(width: u32, height: u32, seed: u32) -> LumaImage {
        let mut state = seed;
        let data = (0..width * height)
            .map(|i| {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let (x, y) = (i % width, i / width);
                let noise = (state >> 24) as u8;
                match (x / 5 + y / 3 + seed) % 4 {
                    0 => noise,
                    1 => 255 - (noise / 8),
                    2 => noise / 8,
                    _ => u8::try_from(x * 255 / width).unwrap(),
                }
            })
            .collect();
        LumaImage::new(data, width, height)
    }

    /// The planes the threshold is held on, each with its name in the record.
    fn planes() -> Vec<(String, LumaImage)> {
        // widths whose eighth is 1, a power of two and neither; one row,
        // several rows, an odd count of rows (the sweeps trade ends)
        let widths = [1, 2, 7, 8, 15, 16, 17, 24, 31, 32, 64, 100, 128, 200, 257];
        let small = (0..)
            .zip(widths)
            .flat_map(|(seed, width)| [1, 2, 3, 8].map(|height| (width, height, seed)));
        // the sizes the scanner works at
        let sizes = [(512, 3), (640, 5), (1024, 2), (1536, 2), (2048, 1)];
        let sizes = sizes.map(|(width, height)| (width, height, 9));
        // one row each: the reciprocal on the last span it serves, the
        // division on the next
        let spans = [416_670, 416_671].map(|span| (span * 8 + 5, 1, 3));
        let mut planes: Vec<_> = small
            .chain(sizes)
            .chain(spans)
            .map(|(width, height, seed)| {
                let name = format!("{width} by {height}, seed {seed}");
                (name, textured(width, height, seed))
            })
            .collect();
        let (symbol, _) = render(b"https://example.com/threshold", qrcode::EcLevel::M);
        planes.push(("a symbol".to_owned(), symbol));
        let blank = LumaImage::new(vec![255; 64 * 64], 64, 64);
        planes.push(("a blank".to_owned(), blank));
        planes
    }

    #[test]
    fn binarize_matches_rqrr() {
        let (planes, record) = (planes(), qr_record::bitmaps());
        assert_eq!(planes.len(), record.len());
        for ((name, luma), theirs) in planes.iter().zip(record) {
            let ours: Vec<u8> = binarize(luma).into_iter().map(u8::from).collect();
            assert_eq!(
                (name.as_str(), qr_record::hash(&ours)),
                (theirs.0.as_str(), theirs.1)
            );
        }
    }

    /// The square, counted pixel by pixel, in images smaller and larger than
    /// it.
    #[test]
    fn a_pixel_is_held_to_the_square_around_it() {
        let wide = |side: usize| u32::try_from(side).unwrap();
        let sides = [
            (1, 1),
            (1, 30),
            (30, 1),
            (9, 12),
            (NEAR, NEAR),
            (64, 33),
            (33, 64),
        ];
        for (seed, (width, height)) in (0..).zip(sides) {
            let luma = textured(wide(width), wide(height), seed);
            let reach = NEAR / 2;
            let around =
                |at: usize, side: usize| at.saturating_sub(reach)..(at + reach + 1).min(side);
            let counted: Vec<bool> = (0..width * height)
                .map(|at| {
                    let (mut sum, mut pixels) = (0, 0);
                    for y in around(at / width, height) {
                        for x in around(at % width, width) {
                            sum += usize::from(luma.data()[y * width + x]);
                            pixels += 1;
                        }
                    }
                    usize::from(luma.data()[at]) * pixels * 100 < sum * 95
                })
                .collect();
            assert_eq!(binarize_near(&luma), counted, "{width}×{height}");
        }
    }

    /// What each look at an image reads, the flat ones together with the bent
    /// ones, and the second one until `ends` ends it; `None` when the first
    /// one leaves no pattern to look at again.
    fn looks(
        luma: &LumaImage,
        ends: Ends<'_>,
    ) -> (Vec<RawDetection>, Option<(Vec<RawDetection>, bool)>) {
        let black = binarize(luma);
        let image = Bitmap::new(luma.width() as usize, &black);
        let (pass, left) = read_flat(image, Ends::NEVER);
        let mut first = pass.found;
        let (bent, rest) = read_bent(left, &[]);
        first.extend(bent);
        let read: Vec<_> = first.iter().filter_map(|read| read.location).collect();
        let second = (!rest.patterns.is_empty())
            .then(|| read_near(luma, rest.work(), &rest.patterns, &read, ends))
            .map(|(found, _, cut)| (found, cut));
        (first, second)
    }

    /// The light of a lamp takes a corner pattern from a code, and the second
    /// look finds it: a flat read like any other.
    #[test]
    fn a_code_beside_a_lamp_reads_at_the_second_look() {
        for version in [1, 2, 5, 10] {
            let text = format!("lit {version}").into_bytes();
            let luma = shaded(&[(&code_of(&text, version), true)]);
            let (first, second) = looks(&luma, Ends::NEVER);
            let (second, cut) = second.expect("a pattern no code holds");
            assert!(first.is_empty() && !cut, "version {version}");
            let [read] = &second[..] else {
                panic!("version {version}: {} reads", second.len());
            };
            assert_eq!(read.raw, text);
            assert_eq!(read.version, u8::try_from(version).ok());
            // a grid is framed one module past its last one
            let side = f32::from(18 + 4 * version) * MODULE as f32;
            let [corner, _, across, _] = read.corners.expect("the corners of a flat code");
            assert!((across.x - corner.x - side).abs() < 3.0, "{across:?}");
            assert!((across.y - corner.y - side).abs() < 3.0, "{across:?}");
        }
    }

    /// Codes one under the other, each with the pixels of its modules and the
    /// light of its paper, a third of that for its ink, and a tube of `light`
    /// as high as the image, two modules to the left of the first.
    fn beside_a_tube(codes: &[(&[qrcode::Color], usize, u8)], light: u8) -> LumaImage {
        let tube = codes[0].1;
        // four modules of the first to the left, four of its own elsewhere
        let edge = |code: &(&[qrcode::Color], usize, u8)| {
            let size = code.0.len().isqrt();
            (size, 4 * tube + (size + 4) * code.1)
        };
        let across = codes.iter().map(|code| edge(code).1).max().unwrap();
        let mut data = Vec::new();
        for own in codes {
            let (code, module, paper) = own;
            let size = edge(own).0;
            data.extend((0..(size + 8) * module * across).map(|at| {
                let (x, y) = (at % across, at / across);
                let u = x.checked_sub(4 * tube).map(|x| x / module);
                let v = (y / module).checked_sub(4).filter(|v| *v < size);
                let at = u.filter(|u| *u < size).zip(v).map(|(u, v)| v * size + u);
                match x / tube {
                    1 => light,
                    _ if at.is_some_and(|at| code[at] == qrcode::Color::Dark) => paper / 3,
                    _ => *paper,
                }
            }));
        }
        let (across, down) = (u32::try_from(across), u32::try_from(data.len() / across));
        LumaImage::new(data, across.unwrap(), down.unwrap())
    }

    /// What a pass over `black` reads within `most` pixels, and how often it
    /// asks whether the scan goes on.
    fn passed(luma: &LumaImage, black: &[bool], most: u64) -> (Vec<Vec<u8>>, u32) {
        let image = Bitmap::new(luma.width() as usize, black);
        let asked = std::cell::Cell::new(0);
        let cancelled = || {
            asked.set(asked.get() + 1);
            false
        };
        let ends = Ends {
            cancelled: &cancelled,
            ..Ends::NEVER
        };
        let mut raws = Vec::new();
        let _ = qr_grids::find_again(image, ends, most, &[], |grid| {
            let read = super::late_read(grid, None);
            let is_one = read.is_some();
            raws.extend(read.map(|read| read.raw));
            is_one
        });
        (raws, asked.get())
    }

    /// The patterns of the codes of [`beside_a_tube`], from the same page with
    /// its tube as light as the paper of the first.
    fn patterns_of(codes: &[(&[qrcode::Color], usize, u8)]) -> Vec<qr_grids::Stone> {
        let even = beside_a_tube(codes, codes[0].2);
        let black = binarize_near(&even);
        let near = Bitmap::new(even.width() as usize, &black);
        let row = binarize(&even);
        let row = Bitmap::new(even.width() as usize, &row);
        let all = [row, near].into_iter().flat_map(|image| {
            qr_grids::find_again(image, Ends::NEVER, u64::MAX, &[], |_| false).patterns
        });
        let mut found: Vec<qr_grids::Stone> = Vec::new();
        for one in all {
            let is_known = |own: &qr_grids::Stone| {
                own.center.x.abs_diff(one.center.x) + own.center.y.abs_diff(one.center.y) < 9
            };
            if !found.iter().any(is_known) {
                found.push(one);
            }
        }
        assert_eq!(found.len(), 3 * codes.len());
        found
    }

    /// The light of a tube paints the paper beside it black. Held to what is
    /// near, a pixel of small modules still has the tube beside it, and the
    /// patterns of wide ones are hollow: the code reads once the tube counts for
    /// no more than its paper. Some are read before, by the light rings of their
    /// patterns ([`Bitmap::with`]).
    #[test]
    fn a_code_right_beside_a_tube_of_light_reads_at_the_second_look() {
        for (version, module) in [(1, 3), (1, 20), (3, 4), (3, 20), (7, 3), (7, 20)] {
            let text = format!("tube {version}").into_bytes();
            let luma = beside_a_tube(&[(&code_of(&text, version), module, 60)], 255);
            let (near, _) = passed(&luma, &binarize_near(&luma), u64::MAX);
            assert!(near.is_empty(), "version {version}, held to what is near");
            let (first, second) = looks(&luma, Ends::NEVER);
            let (second, cut) = second.expect("a pattern no code holds");
            assert!(first.is_empty() && !cut, "version {version}");
            let raws: Vec<_> = second.iter().map(|read| &read.raw).collect();
            assert_eq!(raws, [&text], "version {version}");
            assert!(second[0].corners.is_some(), "a flat read like any other");
        }
    }

    /// Both ways of the second look read from one count of pixels, and end with
    /// the scan: at the first of them nothing is looked at after it.
    #[test]
    fn both_ways_of_the_second_look_share_its_pixels_and_its_end() {
        let code = code_of(b"tube", 1);
        let page = [(&code[..], 20, 60)];
        let luma = beside_a_tube(&page, 255);
        let patterns = patterns_of(&page);
        let even = without_the_lamp(&luma, patterns.iter()).expect("a lamp");
        let (near, even) = (binarize_near(&luma), binarize(&even));
        // some counts are enough for the second way alone, and not after the
        // first
        let counts = (1..=80).map(|share| share * luma.data().len() as u64 / 4);
        let reads = counts.map(|most| {
            let both = read_near(&luma, most, &patterns, &[], Ends::NEVER).0;
            (!passed(&luma, &even, most).0.is_empty(), !both.is_empty())
        });
        let reads: Vec<_> = reads.collect();
        assert!(reads.contains(&(true, false)), "{reads:?}");
        assert_eq!(reads.last(), Some(&(true, true)));

        let until = |luma: &LumaImage, times: u32| {
            let asked = std::cell::Cell::new(0);
            let cancelled = || {
                asked.set(asked.get() + 1);
                asked.get() > times
            };
            let ends = Ends {
                cancelled: &cancelled,
                ..Ends::NEVER
            };
            let (reads, _, cut) = read_near(luma, u64::MAX, &patterns, &[], ends);
            (reads.len(), cut)
        };
        assert_eq!(until(&luma, u32::MAX), (1, false));
        let (_, first) = passed(&luma, &near, u64::MAX);
        assert_eq!(until(&luma, first), (0, true), "the second way is cut");
        // without a lamp the first way is the only one
        let unlit = beside_a_tube(&page, 60);
        assert_eq!(until(&unlit, u32::MAX), (0, false));
        assert_eq!(until(&unlit, 0), (0, true));
    }

    /// A small code on pale paper reads where a pixel is held to what is near,
    /// and its paper says nothing of the large one on dark paper: of patterns
    /// left together, the lightest paper is the one that counts.
    #[test]
    fn the_paper_of_a_code_that_reads_does_not_count() {
        let (large, small) = (code_of(b"large", 1), code_of(b"small", 1));
        let page = [(&large[..], 20, 60), (&small[..], 6, 210)];
        let luma = beside_a_tube(&page, 255);
        let patterns = patterns_of(&page);
        let (near, _) = passed(&luma, &binarize_near(&luma), u64::MAX);
        assert_eq!(near, [b"small"]);
        assert!(without_the_lamp(&luma, patterns.iter()).is_none());
        let (reads, _, cut) = read_near(&luma, u64::MAX, &patterns, &[], Ends::NEVER);
        let mut raws: Vec<_> = reads.into_iter().map(|read| read.raw).collect();
        raws.sort();
        assert_eq!(
            (raws, cut),
            (vec![b"large".to_vec(), b"small".to_vec()], false)
        );
    }

    /// A lamp that hides a code hides its patterns with it, and the closer look
    /// reads all it was given: the paper of the code it read finds the other,
    /// and not the paper of a code that was read before.
    #[test]
    fn a_code_whose_patterns_nobody_saw_reads_beside_one_that_does() {
        let codes = [b"large", b"small", b"known"].map(|text| code_of(text, 1));
        let [large, small, known] = &codes;
        let page = [
            (&large[..], 20, 60),
            (&small[..], 6, 60),
            (&known[..], 6, 210),
        ];
        let luma = beside_a_tube(&page, 255);
        let raws = |patterns: &[qr_grids::Stone], read: &[[Point; 4]]| {
            let reads = read_near(&luma, u64::MAX, patterns, read, Ends::NEVER).0;
            let mut raws: Vec<_> = reads.into_iter().map(|read| read.raw).collect();
            raws.sort();
            raws
        };
        let near = read_near(&luma, u64::MAX, &[], &[], Ends::NEVER).0;
        let known = near.iter().find(|read| read.raw == b"known");
        let known = [known.and_then(|read| read.corners).expect("a flat code")];
        assert_eq!(raws(&[], &known), [b"small"], "no paper to go by");

        // each code with its margins is a band as wide as the image
        let within = |from: i32, to: i32| -> Vec<_> {
            let patterns = patterns_of(&page).into_iter();
            let own = patterns.filter(|pattern| (from..to).contains(&pattern.center.y));
            own.collect()
        };
        let small_on = 29 * 20;
        let known_on = small_on + 29 * 6;
        for seen in [
            within(small_on, known_on),
            within(small_on, i32::MAX),
            within(0, small_on),
        ] {
            assert_eq!(raws(&seen, &known), [b"large", b"small"], "{}", seen.len());
        }
        // the lightest paper counts where both were read just now
        assert_eq!(raws(&within(small_on, i32::MAX), &[]), [b"known", b"small"]);
    }

    /// The light of a pattern is the one of its ring, the lightest there is,
    /// however it is turned and whichever side of it is the lightest: not that
    /// of its middle, of its dark ring or of what stands around it.
    #[test]
    fn the_paper_of_a_pattern_is_the_lightest_of_its_ring() {
        for degrees in [0.0_f64, 15.0, 30.0, 45.0, 60.0, 75.0] {
            let (sin, cos) = degrees.to_radians().sin_cos();
            let (side, module) = (160_usize, 9.0);
            let at = |at: usize| ((at % side) as f64 - 79.5, (at / side) as f64 - 79.5);
            // how far from the middle, in modules, as the pattern lies
            let far = |(x, y): (f64, f64)| {
                (x * cos + y * sin).abs().max((y * cos - x * sin).abs()) / module
            };
            let black: Vec<bool> = (0..side * side)
                .map(|place| far(at(place)))
                .map(|far| !(1.5..2.5).contains(&far) && far < 3.5)
                .collect();
            let image = Bitmap::new(side, &black);
            let found = qr_grids::find_again(image, Ends::NEVER, u64::MAX, &[], |_| false);
            let [pattern] = &found.patterns[..] else {
                panic!("{degrees} degrees: {} patterns", found.patterns.len());
            };
            for (right, down) in [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)] {
                let light = (0..side * side).map(|place| match at(place) {
                    outside if far(outside) >= 3.5 => 250,
                    _ if black[place] => 20,
                    (x, y) if x * right + y * down > 0.8 * x.hypot(y) => 90,
                    _ => 70,
                });
                let luma = LumaImage::new(light.collect(), 160, 160);
                let case = format!("{degrees} degrees, lightest to {right}, {down}");
                assert_eq!(paper_of(&luma, pattern), Some(90), "{case}");
            }
        }
    }

    #[test]
    fn the_circle_goes_once_around_in_sixteen_even_turns() {
        for (at, (x, y)) in (0_u8..).zip(super::CIRCLE) {
            let turn = f32::from(at) * std::f32::consts::TAU / 16.0;
            assert!((x - turn.cos()).abs() < 1e-6 && (y - turn.sin()).abs() < 1e-6);
        }
    }

    /// The light of an image is cut a fifth above the lightest paper of its
    /// patterns, where something is more than a third lighter than it.
    #[test]
    fn nothing_is_much_lighter_than_paper_without_the_lamp() {
        let code = code_of(b"tube", 1);
        let page = [(&code[..], 12, 60)];
        let patterns = patterns_of(&page);
        let cut_at = |light: u8| {
            let luma = beside_a_tube(&page, light);
            let even = without_the_lamp(&luma, patterns.iter())?;
            let same = even.data().iter().zip(luma.data());
            assert!(same.clone().all(|(even, own)| *even == (*own).min(72)));
            even.data().iter().copied().max()
        };
        assert_eq!(cut_at(255), Some(72));
        assert_eq!(cut_at(81), Some(72));
        assert_eq!(cut_at(80), None);
        assert_eq!(cut_at(60), None);
        let luma = beside_a_tube(&page, 255);
        assert!(without_the_lamp(&luma, [].iter()).is_none());
    }

    /// An image whose patterns are all in codes that read is not looked at
    /// twice; one that has another code is, and gives each code once.
    #[test]
    fn a_second_look_is_for_the_patterns_no_code_holds() {
        let (one, other) = (code_of(b"in the shade", 2), code_of(b"beside a lamp", 3));
        for (lit, second_ones) in [(false, vec![]), (true, vec![b"beside a lamp".to_vec()])] {
            let luma = shaded(&[(&one, false), (&other, lit)]);
            let (first, second) = looks(&luma, Ends::NEVER);
            assert_eq!(second.is_some(), lit);
            assert_eq!(first.len(), 2 - second_ones.len());
            let second = second.into_iter().flat_map(|(read, _)| read);
            let raws: Vec<_> = second.map(|read| read.raw).collect();
            assert_eq!(raws, second_ones);
        }
    }

    /// What the general engine reads is not looked for again.
    #[cfg(feature = "engine-rxing")]
    #[test]
    fn a_code_that_rxing_reads_takes_no_second_look() {
        use crate::engine::{FormatFilter, decode_filtered};
        let luma = shaded(&[(&code_of(b"beside a lamp", 3), true)]);
        assert!(looks(&luma, Ends::NEVER).1.is_some());
        let pass = decode_filtered(&luma, FormatFilter::Only(Symbology::QrCode));
        let engines: Vec<_> = pass.detections.iter().map(|read| read.engine).collect();
        assert_eq!(engines, [EngineKind::Rxing]);
        assert!(pass.unread.is_none());
    }

    /// A read that spends all of the correction is not kept, and is no input
    /// of the rescue: nothing confirms it.
    #[test]
    fn a_second_look_keeps_no_read_that_spends_its_correction() {
        let (version, level) = (qrcode::Version::Normal(1), qrcode::EcLevel::L);
        let stream = [0x40, 0x36, 0xC6, 0x97, 0x40];
        for (wrong, reads) in [(0, 1), (2, 1), (3, 0)] {
            let wrong: Vec<usize> = (3..3 + wrong).collect();
            let (colors, _) = test_symbols::codeword_colors(version, level, &stream, &wrong);
            let (first, second) = looks(&shaded(&[(&colors, true)]), Ends::NEVER);
            let (second, _) = second.expect("a pattern no code holds");
            assert!(first.is_empty());
            assert_eq!(second.len(), reads, "{} wrong", wrong.len());
            assert!(second.iter().all(|read| read.raw == b"lit"));
        }
    }

    /// Noise between the patterns of a code beside a lamp gives no read.
    #[test]
    fn noise_beside_a_lamp_does_not_read() {
        let mut grain = 0x9E37_79B9_7F4A_7C15_u64;
        for round in 0..300 {
            let mut code = code_of(b"noise", [1, 1, 2, 3][round % 4]);
            let size = code.len().isqrt();
            for (at, color) in code.iter_mut().enumerate() {
                let (x, y) = (at % size, at / size);
                let held = (x < 8 || x >= size - 8) && y < 8 || x < 8 && y >= size - 8;
                grain ^= grain << 13;
                grain ^= grain >> 7;
                grain ^= grain << 17;
                if !held && x != 6 && y != 6 {
                    *color =
                        [qrcode::Color::Dark, qrcode::Color::Light][(grain >> 40 & 1) as usize];
                }
            }
            let (first, second) = looks(&shaded(&[(&code, true)]), Ends::NEVER);
            let (second, _) = second.expect("a pattern no code holds");
            assert_eq!((first.len(), second.len()), (0, 0), "round {round}");
        }
    }

    /// A second look ends with the scan, cancelled or past its deadline, and
    /// says so: no work is done whatever the time.
    #[test]
    fn a_second_look_ends_with_the_scan() {
        let luma = shaded(&[(&code_of(b"beside a lamp", 3), true)]);
        for ends in [
            Ends {
                cancelled: &|| true,
                ..Ends::NEVER
            },
            Ends {
                late: &|| true,
                ..Ends::NEVER
            },
        ] {
            let (_, second) = looks(&luma, ends);
            let (read, cut) = second.expect("a pattern no code holds");
            assert!(read.is_empty() && cut);
        }
    }

    #[test]
    fn the_reciprocal_divides_exactly_up_to_its_bound() {
        // 255 * span³ fits 64 bits up to a span of 416 670; the largest
        // product a sweep divides there is 255 * span * (span - 1)
        for span in [2_u64, 3, 5, 12, 25, 64, 75, 1_000, 4_103, 416_670] {
            let reciprocal = reciprocal(span);
            let top = 255 * span * (span - 1);
            let multiples = [1, 2, 254, 255 * (span - 1) - 1, 255 * (span - 1)];
            let around = multiples
                .iter()
                .flat_map(|k| [k * span - 1, k * span, k * span + 1]);
            for n in [0, 1, span - 1, top - 1, top].into_iter().chain(around) {
                assert_eq!(quotient(n, reciprocal), n / span, "{n} / {span}");
            }
        }
    }
}
