//! The QR Codes that lie on a ground of their own (07-pipeline property 14).
//!
//! A reader cuts dark from light by the light around each pixel. Beside a label
//! darker than the paper it lies on, that light is the paper's: the margin of
//! the label comes out as dark as its ink, the finder patterns of its code melt
//! into it, and no reader finds one there. A light code on a label lighter than
//! a dark paper is lost the same way.
//!
//! A finder pattern says by itself what its ink and its ground are: the ring
//! between its middle and its frame is ground, whatever lies around the label.
//! [`codes`] asks a page for them that way, on one row in five, and [`page`]
//! draws the codes they show with the contrast each has on its own label, on
//! white, for the readers to read. Nothing is read here: what shows a code is
//! none until a reader reads it.

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::ops::Range;

use web_time::Instant;

use crate::beside::{self, Cut, Finder};
use crate::input::LumaImage;
use crate::ladder::CancelToken;
use crate::report::Point;

/// Rows from one looked at to the next: the middle of a finder pattern is three
/// modules high, and a row crosses it from modules of two pixels on.
const ROWS: usize = 5;

/// The least step of light between a code and its ground.
const STEP: u8 = 40;

/// The least pixels of a module: a finer code is lost for its size, whatever its
/// ground (07-pipeline property 12).
const FINEST: f32 = 2.0;

/// The pixels of a row that are passed over at once where they are even.
const EVEN: usize = 32;

/// The finder patterns outside the codes read past which a page is not looked at
/// any further.
const MOST: usize = 96;

/// The pixels looked at whatever the time, on the rows, from ring to ring of what
/// looks like a finder pattern there: what a page costs follows them.
const CHECKED: usize = 6 << 16;

/// The pixels that one such place counts for beside its own.
const PLACE: usize = 24;

/// The pixels from ring to ring of a finder pattern that one row in [`ROWS`] is
/// needed for: its modules are of five pixels, or of under four near a diagonal.
/// One of twice the size is as sure to be crossed with half the rows.
const SMALL: usize = 20;

/// The places looked at on the lines between finder patterns past which no other
/// line is asked.
const SAMPLES: usize = 1 << 16;

/// The modules drawn around a code: the margin it asks for.
const MARGIN: f32 = 4.0;

/// The modules along a side of the smallest QR Code.
const FEWEST: f32 = 21.0;

/// From the center of a finder pattern to the edge of its code, in modules.
const TO_THE_EDGE: f32 = 3.5;

/// A finder pattern, and the light of its ink and of its ground.
#[derive(Clone, Copy)]
struct Pattern {
    finder: Finder,
    ink: u8,
    ground: u8,
}

/// A QR Code that shows on a page.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Shown {
    /// The center of its corner pattern, and one module along each of its sides.
    at: Point,
    along: Point,
    down: Point,
    /// Its modules along a side.
    modules: f32,
    ink: u8,
    ground: u8,
}

/// The codes a page shows outside those read on it.
#[derive(Debug, Default)]
pub(crate) struct Codes {
    pub(crate) shown: Vec<Shown>,
    /// Whether it has more to compare than the bounds let.
    pub(crate) more: bool,
    /// Whether the deadline ended the question.
    pub(crate) is_cut: bool,
}

/// The QR Codes that `plane` shows outside the outlines `read` of those read on
/// it: three finder patterns at the corners of a square, of one ink on one
/// ground, with the changes of light of a timing pattern between two of them.
///
/// The comparisons are bounded by counts. A `deadline` that has passed ends the
/// question only past the first [`CHECKED`] pixels, a cancelled scan at once.
pub(crate) fn codes(
    plane: &LumaImage,
    read: &[Vec<Point>],
    cancel: &CancelToken,
    deadline: Option<Instant>,
) -> Codes {
    let (patterns, end) = patterns(plane, read, cancel, deadline);
    let (shown, is_whole) = grouped(plane, &patterns, read, cancel);
    Codes {
        shown,
        more: end == Some(End::Many) || !is_whole,
        is_cut: end == Some(End::Late),
    }
}

/// What ends the search for finder patterns before the last row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum End {
    /// There are more than [`MOST`].
    Many,
    /// The deadline has passed.
    Late,
    Cancelled,
}

/// The finder patterns of `plane` outside the outlines `read`, and what ended the
/// search for them.
fn patterns(
    plane: &LumaImage,
    read: &[Vec<Point>],
    cancel: &CancelToken,
    deadline: Option<Instant>,
) -> (Vec<Pattern>, Option<End>) {
    let mut patterns: Vec<Pattern> = Vec::new();
    let (mut checked, mut end) = (0usize, None);
    let width = plane.width() as usize;
    let rows = plane.data().chunks_exact(width.max(1)).enumerate();
    for (nth, (y, row)) in rows.skip(ROWS / 2).step_by(ROWS).enumerate() {
        if cancel.is_cancelled() {
            end = Some(End::Cancelled);
        } else if checked > CHECKED && deadline.is_some_and(|end| Instant::now() >= end) {
            end = Some(End::Late);
        }
        if end.is_some() {
            break;
        }
        let mut each = |five: &[Turn; 5]| {
            let Some((cut, about)) = stands_like_one(five) else {
                return;
            };
            let rings = five[3].at - five[1].at;
            if !nth.is_multiple_of((rings / SMALL).max(1)) {
                return;
            }
            checked += rings + PLACE;
            let Some(own) = crossed(plane, (five[2].at, y), cut, about) else {
                return;
            };
            let is_known =
                |other: &Pattern| other.finder.apart(own.finder) < 3.5 * own.finder.module;
            if patterns.iter().any(is_known) {
                return;
            }
            if patterns.len() == MOST {
                end = Some(End::Many);
            } else {
                patterns.push(own);
            }
        };
        for stretch in outside(read, middle_of_row(y), plane.width()) {
            let (from, to) = (stretch.start as usize, stretch.end as usize);
            turns(&row[from..to], from, &mut each);
        }
    }
    (patterns, end)
}

/// The darkest or the lightest pixel of a line between two changes of light.
#[derive(Clone, Copy, Default)]
struct Turn {
    at: usize,
    pixel: u8,
}

/// Shows `each` the last five turns of a line between light and dark, at each one
/// from the fifth on: dark and light in turn, [`STEP`] apart or more.
/// `from` is the place of its first pixel.
fn turns(line: &[u8], from: usize, mut each: impl FnMut(&[Turn; 5])) {
    let Some(&first) = line.first() else {
        return;
    };
    let mut last = [Turn::default(); 5];
    let mut count = 0usize;
    let mut own = Turn {
        at: from,
        pixel: first,
    };
    let mut rises = false;
    let mut turned = |own: Turn| {
        last = [last[1], last[2], last[3], last[4], own];
        count += 1;
        if count >= 5 {
            each(&last);
        }
    };
    for (nth, pixels) in line.chunks(EVEN).enumerate() {
        // most of a page is even: nothing goes on or back there
        let ends = pixels.iter().fold((u8::MAX, 0), |(low, high), &pixel| {
            (low.min(pixel), high.max(pixel))
        });
        let is_even = if rises {
            ends.1 <= own.pixel && own.pixel.saturating_sub(ends.0) < STEP
        } else {
            ends.0 >= own.pixel && ends.1.saturating_sub(own.pixel) < STEP
        };
        if is_even {
            continue;
        }
        for (at, &pixel) in (from + nth * EVEN..).zip(pixels) {
            let (goes_on, back) = if rises {
                (pixel > own.pixel, own.pixel.saturating_sub(pixel))
            } else {
                (pixel < own.pixel, pixel.saturating_sub(own.pixel))
            };
            if goes_on {
                own = Turn { at, pixel };
            } else if back >= STEP {
                turned(own);
                own = Turn { at, pixel };
                rises = !rises;
            }
        }
    }
    turned(own);
}

/// Whether five turns of a row can be the frame, the ring, the middle, the ring
/// and the frame of a finder pattern: the cut between its two lights, and its
/// module.
#[expect(clippy::cast_precision_loss, reason = "a part of a row of an image")]
fn stands_like_one(
    [frame, ring, middle, other_ring, other_frame]: &[Turn; 5],
) -> Option<(Cut, f32)> {
    let ground = ring.pixel.midpoint(other_ring.pixel);
    let cut = Cut {
        level: middle.pixel.midpoint(ground),
        light: middle.pixel > ground,
    };
    // from ring to ring there are four modules, from frame to frame six
    let (rings, frames) = (other_ring.at - ring.at, other_frame.at - frame.at);
    let is_one = [frame, other_frame].iter().all(|own| cut.is_ink(own.pixel))
        && [ring, other_ring].iter().all(|own| !cut.is_ink(own.pixel))
        && frames <= 3 * rings
        && rings as f32 >= 3.0 * FINEST;
    is_one.then_some((cut, rings as f32 / 4.0))
}

/// The finder pattern of about `about` pixels a module whose middle holds the
/// pixel `at`, on the row that crosses it there.
fn crossed(plane: &LumaImage, at: (usize, usize), cut: Cut, about: f32) -> Option<Pattern> {
    let through = (1.5 * about, beside::NEAR_A_CORNER);
    let (off, module) = beside::across(plane, at, (1, 0), cut, through)?;
    let x = at.0.checked_add_signed(off)?;
    let finder = Finder::at(plane, (x, at.1), cut, module)?;
    // this row can graze the middle, where a page made smaller mixes the two: they
    // are what they are on the row through its center
    let light = |modules: f32, lightest: bool| {
        let own = [-0.25, 0.0, 0.25]
            .map(|by| light_at(plane, (finder.x + (modules + by) * finder.module, finder.y)));
        let own = own.into_iter().flatten();
        if lightest { own.max() } else { own.min() }
    };
    let ink = light(0.0, cut.light)?;
    let ground = light(-2.0, !cut.light)?.midpoint(light(2.0, !cut.light)?);
    let is_one = finder.module >= FINEST && ink.abs_diff(ground) >= STEP;
    (is_one && (ink > ground) == cut.light).then_some(Pattern {
        finder,
        ink,
        ground,
    })
}

impl Pattern {
    fn at(&self) -> Point {
        Point {
            x: self.finder.x,
            y: self.finder.y,
        }
    }

    fn is_light(&self) -> bool {
        self.ink > self.ground
    }

    /// Whether the two can be of one code: modules of about one size, and both of
    /// a dark ink or both of a light one.
    fn is_like(&self, other: &Self) -> bool {
        let (own, its) = (self.finder.module, other.finder.module);
        own.max(its) <= 1.5 * own.min(its) && self.is_light() == other.is_light()
    }

    fn cut(&self, other: &Self) -> Cut {
        let (ink, ground) = (
            self.ink.midpoint(other.ink),
            self.ground.midpoint(other.ground),
        );
        Cut {
            level: ink.midpoint(ground),
            light: self.is_light(),
        }
    }
}

/// The codes whose three patterns these are, but those read at the outlines
/// `read`, and whether every three were looked at. A pattern is of one code: of
/// those that show both their timing patterns first, then of those that show one.
/// A row of a small code can change at each module by chance, and with a pattern of
/// the label it touches it looks like a code that shows one.
///
/// The smallest squares are asked first. The patterns of a code are nearer to one
/// another than to most of those of other labels, and once they are its own no
/// other square of theirs is asked.
fn grouped(
    plane: &LumaImage,
    patterns: &[Pattern],
    read: &[Vec<Point>],
    cancel: &CancelToken,
) -> (Vec<Shown>, bool) {
    let mut squares = Vec::new();
    for (corner, own) in patterns.iter().enumerate() {
        let others: Vec<(usize, Point, f32)> = patterns
            .iter()
            .enumerate()
            .filter(|(other, its)| *other != corner && its.is_like(own))
            .map(|(other, its)| (other, minus(its.at(), own.at())))
            .map(|(other, side)| (other, side, length(side)))
            .collect();
        for (nth, &(along, side, long)) in others.iter().enumerate() {
            for &(down, other, deep) in &others[nth + 1..] {
                let is_square = long.max(deep) <= 1.4 * long.min(deep)
                    && (side.x * other.x + side.y * other.y).abs() <= 0.35 * long * deep;
                if is_square {
                    // the bits of a length are in the order of the lengths
                    let size = long.max(deep).to_bits();
                    squares.push(Reverse((size, [corner, along, down])));
                }
            }
        }
    }
    let mut squares = BinaryHeap::from(squares);
    let mut used = vec![false; patterns.len()];
    let mut shown = Vec::new();
    let mut halves = Vec::new();
    let mut left = SAMPLES;
    let mut free = patterns.len();
    while let Some(Reverse((_, three))) = squares.pop() {
        if three.iter().any(|&own| used[own]) {
            continue;
        }
        if left == 0 || cancel.is_cancelled() {
            break;
        }
        let own = three.map(|own| patterns[own]);
        let [corner, along, down] = &own;
        let mut asked = |end, inward| timed(plane, corner, end, inward, &mut left);
        match [asked(along, down), asked(down, along)] {
            [Some(modules), Some(other)] if (modules - other).abs() < 1.0 => {
                for own in three {
                    used[own] = true;
                }
                shown.push(Shown::of(own, modules));
                free -= 3;
                if free < 3 {
                    break;
                }
            }
            [None, None] => {}
            [one, other] => halves.extend(one.or(other).map(|modules| (three, modules))),
        }
    }
    for (three, modules) in halves {
        if three.iter().all(|&own| !used[own]) {
            for own in three {
                used[own] = true;
            }
            shown.push(Shown::of(three.map(|own| patterns[own]), modules));
        }
    }
    shown.retain(|code| !code.is_one_of(read));
    (shown, left > 0 && !cancel.is_cancelled())
}

impl Codes {
    /// Whether some of them are in none of the outlines `read`, or were not all
    /// looked at. Nothing is said of one of 17 modules a side, which no QR Code
    /// has: a drawing with three eyes can have as many. It is read all the same,
    /// since blur can take four of the modules of a small code away.
    pub(crate) fn are_left(&self, read: &[Vec<Point>]) -> bool {
        let is_left = |own: &Shown| own.modules >= FEWEST && !own.is_one_of(read);
        self.more || self.shown.iter().any(is_left)
    }
}

impl Shown {
    /// The code of three finder patterns, the one at its corner first, with
    /// `modules` along a side.
    fn of([corner, along, down]: [Pattern; 3], modules: f32) -> Self {
        let step = |to: &Pattern| {
            let side = minus(to.at(), corner.at());
            Point {
                x: side.x / (modules - 7.0),
                y: side.y / (modules - 7.0),
            }
        };
        // the light falls across a label: its darkest ink and its lightest ground
        let lightest = |own: [u8; 3]| own.into_iter().fold(0, u8::max);
        let darkest = |own: [u8; 3]| own.into_iter().fold(u8::MAX, u8::min);
        let three = [corner, along, down];
        let (inks, grounds) = (three.map(|own| own.ink), three.map(|own| own.ground));
        let (ink, ground) = if corner.is_light() {
            (lightest(inks), darkest(grounds))
        } else {
            (darkest(inks), lightest(grounds))
        };
        let middle = corner.at();
        Self {
            // of its pixel
            at: Point {
                x: middle.x + 0.5,
                y: middle.y + 0.5,
            },
            along: step(&along),
            down: step(&down),
            modules,
            ink,
            ground,
        }
    }

    /// Its corners, `margin` modules around it.
    fn outline(&self, margin: f32) -> [Point; 4] {
        let low = -TO_THE_EDGE - margin;
        let high = self.modules - TO_THE_EDGE + margin;
        [(low, low), (high, low), (high, high), (low, high)].map(|(u, v)| Point {
            x: self.at.x + u * self.along.x + v * self.down.x,
            y: self.at.y + u * self.along.y + v * self.down.y,
        })
    }

    /// Whether it is a code read at one of these outlines, whose place may be a
    /// few modules off: the middle of either lies in the other.
    fn is_one_of(&self, read: &[Vec<Point>]) -> bool {
        let own = self.outline(0.0);
        let middle = middle_of(&own);
        read.iter().any(|place| {
            let its = middle_of(place);
            holds(place, middle.x, middle.y) || holds(&own, its.x, its.y)
        })
    }

    pub(crate) fn is_light(&self) -> bool {
        self.ink > self.ground
    }

    /// `pixel` on this label, as it would be in black on white.
    fn seen(&self, pixel: u8) -> u8 {
        let step = u32::from(self.ink.abs_diff(self.ground)).max(1);
        let from_the_ink = if self.is_light() {
            self.ink.saturating_sub(pixel)
        } else {
            pixel.saturating_sub(self.ink)
        };
        u8::try_from(u32::from(from_the_ink) * 255 / step).unwrap_or(u8::MAX)
    }
}

/// The modules of a code along a side, counted on the timing pattern from its
/// finder pattern `corner` to `end`, `inward` being the third: every module there
/// is another color than the one before. `left` is how many places can still be
/// asked for their light.
fn timed(
    plane: &LumaImage,
    corner: &Pattern,
    end: &Pattern,
    inward: &Pattern,
    left: &mut usize,
) -> Option<f32> {
    let side = minus(end.at(), corner.at());
    let into = minus(inward.at(), corner.at());
    let (long, deep) = (length(side), length(into));
    // a row crosses the squares of a turned pattern over more than their side,
    // and the circles of a round one over what they are
    let turned = (side.x.abs().max(side.y.abs()) / long).min(into.x.abs().max(into.y.abs()) / deep);
    [turned, 1.0].into_iter().find_map(|times| {
        let sizes = [corner, end].map(|own| own.finder.module * times);
        let module = f32::midpoint(sizes[0], sizes[1]);
        let about = long / module + 7.0;
        if !(18.0..=200.0).contains(&about) {
            return None;
        }
        // the line is one module high, and a module measured on seven is not that
        // sure: it is the one of a side that a code can have
        let nearest = 17.0 + 4.0 * ((about - 17.0) / 4.0).round().max(1.0);
        [nearest, nearest - 4.0, nearest + 4.0]
            .into_iter()
            .find_map(|modules| {
                let times = long / (modules - 7.0) / module;
                let inside = |own: &Pattern, size: f32| Point {
                    x: own.finder.x + into.x / deep * 3.0 * size * times,
                    y: own.finder.y + into.y / deep * 3.0 * size * times,
                };
                let ends = (inside(corner, sizes[0]), inside(end, sizes[1]));
                let between = changing(plane, ends, corner.cut(end), (module, about), left)?;
                let modules = between + 14.0;
                ((modules - about).abs() <= 2.0 + about / 6.0).then_some(modules)
            })
    })
}

/// The modules between two finder patterns on the line `from` one `to` the other, if
/// they are those of a timing pattern: they are of about `module` pixels, `about`
/// of them on a side of the code.
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "positions held to an image of the engines' size"
)]
fn changing(
    plane: &LumaImage,
    (from, to): (Point, Point),
    cut: Cut,
    (module, about): (f32, f32),
    left: &mut usize,
) -> Option<f32> {
    let line = minus(to, from);
    let steps = (length(line) * (4.0 / module).clamp(1.0, 2.0)).ceil();
    // the longest and the shortest module of the counts that `timed` takes: a line
    // with a run far from both is no timing pattern, whatever comes after
    let longest = steps / (about * 5.0 / 6.0 - 9.0);
    let shortest = steps / (about * 7.0 / 6.0 - 5.0);
    let mut runs: Vec<usize> = Vec::new();
    let mut before = None;
    for step in 0..=steps as usize {
        let part = step as f32 / steps;
        let (x, y) = (from.x + part * line.x, from.y + part * line.y);
        *left = left.saturating_sub(1);
        let is_ink = cut.is_ink(light_at(plane, (x, y))?);
        match runs.last_mut() {
            Some(run) if before == Some(is_ink) => {
                *run += 1;
                // well past what is taken below, and past a frame at an end
                if *run as f32 > 6.0 * longest {
                    return None;
                }
            }
            last => {
                let is_short = last.is_some_and(|run| (*run as f32) < 0.35 * shortest);
                if is_short && runs.len() > 1 {
                    return None;
                }
                runs.push(1);
            }
        }
        before = Some(is_ink);
    }
    // the frames of the two patterns are at the ends
    let [_, between @ .., _] = runs.as_slice() else {
        return None;
    };
    let count = between.len() as f32;
    let each = steps / (count + 7.0);
    let last = between.len().saturating_sub(1);
    let is_one = between.len() % 4 == 3
        && between.iter().enumerate().all(|(at, &run)| {
            // the ground beside a round pattern is wider on this line
            let most = if at == 0 || at == last { 3.0 } else { 2.0 };
            (0.35 * each..=most * each).contains(&(run as f32))
        });
    is_one.then_some(count)
}

/// The light of `plane` at a place between the middles of its pixels; `None` past
/// them.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    reason = "positions held to an image of the engines' size, and a mean of pixels"
)]
fn light_at(plane: &LumaImage, (x, y): (f32, f32)) -> Option<u8> {
    let width = plane.width() as usize;
    if x < 0.0 || y < 0.0 {
        return None;
    }
    let (left, top) = (x as usize, y as usize);
    let (across, down) = (x - left as f32, y - top as f32);
    let row = |y: usize| {
        let own = plane.data().get(y * width..(y + 1) * width)?;
        let (a, b) = (f32::from(*own.get(left)?), f32::from(*own.get(left + 1)?));
        Some(a + (b - a) * across)
    };
    let (a, b) = (row(top)?, row(top + 1)?);
    Some((a + (b - a) * down + 0.5) as u8)
}

/// The part of a plane that holds the codes `shown` with the margins they ask for:
/// its columns and its rows.
pub(crate) fn around(plane: &LumaImage, shown: &[&Shown]) -> [Range<u32>; 2] {
    let corners: Vec<Point> = shown.iter().flat_map(|code| code.outline(MARGIN)).collect();
    [
        within(corners.iter().map(|p| p.x), plane.width()),
        within(corners.iter().map(|p| p.y), plane.height()),
    ]
}

/// The pixels of a side of `length` that these places cover.
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "held to a side of an image"
)]
fn within(places: impl Iterator<Item = f32> + Clone, length: u32) -> Range<u32> {
    let low = places.clone().fold(f32::INFINITY, f32::min);
    let high = places.fold(f32::NEG_INFINITY, f32::max);
    let held = |place: f32| place.clamp(0.0, length as f32) as u32;
    held(low.floor())..held(high.ceil())
}

/// The `part` of `plane` ([`around`]) with each code `shown` in black on white, at
/// the contrast it has on its own label, and nothing else.
#[expect(
    clippy::cast_precision_loss,
    reason = "positions in an image of the engines' size"
)]
pub(crate) fn page(
    plane: &LumaImage,
    [columns, rows]: &[Range<u32>; 2],
    shown: &[&Shown],
) -> LumaImage {
    let (width, height) = (columns.len(), rows.len());
    let mut data = vec![u8::MAX; width * height];
    // a code first as far as its margin goes, then as far as itself: the margin
    // of one can reach into another
    for margin in [MARGIN, 1.0] {
        for code in shown {
            let seen: [u8; 256] =
                std::array::from_fn(|pixel| code.seen(u8::try_from(pixel).unwrap_or(u8::MAX)));
            let outline = code.outline(margin);
            let down = within(outline.iter().map(|p| p.y), plane.height());
            for y in down.start.max(rows.start)..down.end.min(rows.end) {
                let across = span(&outline, y as f32 + 0.5, plane.width());
                let across = across.start.max(columns.start)..across.end.min(columns.end);
                if across.is_empty() {
                    continue;
                }
                let from = y as usize * plane.width() as usize;
                let to = (y - rows.start) as usize * width;
                let own = &plane.data()[from + across.start as usize..from + across.end as usize];
                let start = to + (across.start - columns.start) as usize;
                for (pixel, &its) in data[start..].iter_mut().zip(own) {
                    *pixel = seen[usize::from(its)];
                }
            }
        }
    }
    LumaImage::new(data, columns.end - columns.start, rows.end - rows.start)
}

/// The middle of row `y` of an image.
#[expect(clippy::cast_precision_loss, reason = "a row of an image")]
fn middle_of_row(y: usize) -> f32 {
    y as f32 + 0.5
}

/// The stretches of row `y`, on an image `width` wide, outside these outlines.
fn outside(read: &[Vec<Point>], y: f32, width: u32) -> Vec<Range<u32>> {
    let inside = read.iter().map(|place| span(place, y, width));
    let mut inside: Vec<Range<u32>> = inside.filter(|own| !own.is_empty()).collect();
    inside.sort_unstable_by_key(|own| own.start);
    let mut from = 0;
    let mut left = Vec::with_capacity(inside.len() + 1);
    for own in inside.into_iter().chain(std::iter::once(width..width)) {
        if from < own.start {
            left.push(from..own.start);
        }
        from = from.max(own.end);
    }
    left
}

/// The pixels of row `y` inside `outline`, on an image `width` wide: none of a
/// line.
fn span(outline: &[Point], y: f32, width: u32) -> Range<u32> {
    let sides = outline.iter().zip(outline.iter().cycle().skip(1));
    let crossings = sides.filter(|_| outline.len() > 2).filter_map(|(a, b)| {
        let is_crossed = (a.y <= y) != (b.y <= y);
        is_crossed.then(|| a.x + (y - a.y) / (b.y - a.y) * (b.x - a.x))
    });
    let crossings: Vec<f32> = crossings.collect();
    if crossings.is_empty() {
        return 0..0;
    }
    within(crossings.into_iter(), width)
}

/// Whether a convex outline holds a place.
fn holds(outline: &[Point], x: f32, y: f32) -> bool {
    let sides = outline.iter().zip(outline.iter().cycle().skip(1));
    let mut turns = sides.map(|(a, b)| (b.x - a.x) * (y - a.y) - (b.y - a.y) * (x - a.x));
    outline.len() > 2 && (turns.clone().all(|turn| turn >= 0.0) || turns.all(|turn| turn <= 0.0))
}

#[expect(clippy::cast_precision_loss, reason = "a few points")]
fn middle_of(outline: &[Point]) -> Point {
    let mean =
        |axis: fn(&Point) -> f32| outline.iter().map(axis).sum::<f32>() / outline.len() as f32;
    Point {
        x: mean(|p| p.x),
        y: mean(|p| p.y),
    }
}

fn minus(to: Point, from: Point) -> Point {
    Point {
        x: to.x - from.x,
        y: to.y - from.y,
    }
}

fn length(side: Point) -> f32 {
    side.x.hypot(side.y)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    reason = "small drawn pages"
)]
mod tests {
    use super::*;

    /// [`super::codes`] of a scan that nothing ends.
    fn codes(plane: &LumaImage, read: &[Vec<Point>]) -> Codes {
        super::codes(plane, read, &CancelToken::new(), None)
    }

    const WIDTH: u32 = 700;
    const HEIGHT: u32 = 420;

    /// A code of `modules` drawn around `at`, turned by `degrees`.
    struct Drawn {
        cells: Vec<bool>,
        side: f32,
        at: (f32, f32),
        module: f32,
        degrees: f32,
        /// Whether a point of it, in modules from its first corner, is ink, for a
        /// style that is not plain squares.
        style: Style,
    }

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Style {
        Plain,
        RoundEyes,
        Logo,
    }

    impl Drawn {
        fn new(version: i16, at: (f32, f32), module: f32, degrees: f32) -> Self {
            let version = qrcode::Version::Normal(version);
            let code =
                qrcode::QrCode::with_version(b"A LABEL", version, qrcode::EcLevel::L).unwrap();
            let cells = code.to_colors().into_iter();
            let cells = cells.map(|own| own == qrcode::Color::Dark);
            Self {
                side: code.width() as f32,
                cells: cells.collect(),
                at,
                module,
                degrees,
                style: Style::Plain,
            }
        }

        /// Where a place lies in the code, in modules from its first corner.
        fn inside(&self, x: f32, y: f32) -> (f32, f32) {
            let (sin, cos) = self.degrees.to_radians().sin_cos();
            let (dx, dy) = (x - self.at.0, y - self.at.1);
            let along = |far: f32| far / self.module + self.side / 2.0;
            (along(dx * cos + dy * sin), along(dy * cos - dx * sin))
        }

        /// The outline around it, moved by `off` modules both ways.
        fn outline(&self, off: f32) -> Vec<Point> {
            let (sin, cos) = self.degrees.to_radians().sin_cos();
            let half = self.side / 2.0;
            let corners = [(-half, -half), (half, -half), (half, half), (-half, half)];
            let place = |(u, v): (f32, f32)| {
                let (u, v) = ((u + off) * self.module, (v + off) * self.module);
                Point {
                    x: self.at.0 + u * cos - v * sin,
                    y: self.at.1 + u * sin + v * cos,
                }
            };
            corners.map(place).to_vec()
        }

        fn is_ink(&self, (u, v): (f32, f32)) -> bool {
            let far = self.side - 3.5;
            let eyes = [(3.5, 3.5), (far, 3.5), (3.5, far)];
            let eye = eyes
                .iter()
                .map(|eye| (u - eye.0).hypot(v - eye.1))
                .fold(9.0, f32::min);
            let middle = (u - self.side / 2.0).hypot(v - self.side / 2.0);
            let square = eyes
                .iter()
                .any(|eye| (u - eye.0).abs().max((v - eye.1).abs()) < 3.5);
            match self.style {
                Style::RoundEyes if square => eye < 1.5 || (2.5..3.5).contains(&eye),
                Style::Logo if middle < 4.0 => middle < 3.0,
                _ => self.cells[v as usize * self.side as usize + u as usize],
            }
        }
    }

    /// A paper with codes on it, each on a label four modules wider than itself on
    /// each side: its light and that of its ink. A pixel is the mean of four places.
    fn page_of(paper: u8, labels: &[(&Drawn, u8, u8)]) -> LumaImage {
        let light = |x: f32, y: f32| {
            labels.iter().fold(paper, |under, (code, ground, ink)| {
                let reach = (code.side / 2.0 + 4.0) * code.module * std::f32::consts::SQRT_2;
                if (x - code.at.0).hypot(y - code.at.1) > reach {
                    return under;
                }
                let (u, v) = code.inside(x, y);
                let holds = |margin: f32| {
                    (-margin..code.side + margin).contains(&u)
                        && (-margin..code.side + margin).contains(&v)
                };
                match (holds(0.0), holds(4.0)) {
                    (true, _) if code.is_ink((u, v)) => *ink,
                    (_, true) => *ground,
                    _ => under,
                }
            })
        };
        let pixel = |i: u32| {
            let (x, y) = ((i % WIDTH) as f32, (i / WIDTH) as f32);
            let four = [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)];
            let four = four.map(|(right, down)| u32::from(light(x + right, y + down)));
            (four.iter().sum::<u32>() / 4) as u8
        };
        LumaImage::new((0..WIDTH * HEIGHT).map(pixel).collect(), WIDTH, HEIGHT)
    }

    /// How far each corner of `own` is from the outline `truth`, whichever comes
    /// first, in pixels, the farthest.
    fn off(own: [Point; 4], truth: &[Point]) -> f32 {
        let from = |start: usize, way: usize| {
            let far = |at: usize| {
                let truth = truth[(start + way * at) % 4];
                (own[at].x - truth.x).hypot(own[at].y - truth.y)
            };
            (0..4).map(far).fold(0.0, f32::max)
        };
        (0..4)
            .flat_map(|start| [from(start, 1), from(start, 3)])
            .fold(f32::INFINITY, f32::min)
    }

    /// Fewer rows are asked for a large pattern, and it is crossed wherever they fall.
    #[test]
    fn a_large_code_shows_wherever_the_rows_fall() {
        for module in [7.0, 8.0, 10.0, 12.0] {
            for degrees in [0.0, 20.0, 33.0, 43.0] {
                for down in 0..20u8 {
                    let at = (350.0, 200.0 + f32::from(down));
                    let code = Drawn::new(1, at, module, degrees);
                    let shown = codes(&page_of(255, &[(&code, 64, 0)]), &[]).shown;
                    assert_eq!(shown.len(), 1, "{module} px, {degrees}°, {down}");
                }
            }
        }
    }

    #[test]
    fn a_code_shows_on_any_ground_at_any_angle() {
        for degrees in [0.0, 12.0, 30.0, 43.0, 45.0, 90.0, 200.0] {
            for (version, module) in [(1, 5.0), (3, 4.0), (3, 7.0), (6, 4.0)] {
                for (paper, ground, ink) in [
                    (255, 200, 0),
                    (255, 112, 0),
                    (255, 60, 10),
                    (112, 112, 0),
                    (10, 120, 250),
                    (10, 60, 200),
                ] {
                    let code = Drawn::new(version, (350.0, 210.0), module, degrees);
                    let plane = page_of(paper, &[(&code, ground, ink)]);
                    let context = format!("{degrees}°, {version}, {module} px, {ground}, {ink}");
                    let codes = codes(&plane, &[]);
                    assert_eq!(codes.shown.len(), 1, "{context}");
                    assert!(!codes.more, "{context}");
                    let shown = &codes.shown[0];
                    assert_eq!(shown.modules, code.side, "{context}");
                    let far = shown.ink.abs_diff(ink).max(shown.ground.abs_diff(ground));
                    assert!(far <= ink.abs_diff(ground) / 8, "{context}: {shown:?}");
                    assert_eq!(shown.is_light(), ink > ground, "{context}");
                    let far = off(shown.outline(0.0), &code.outline(0.0));
                    assert!(far < 1.5 * module, "{context}: {far} px");
                }
            }
        }
    }

    /// Where a code was read, its own patterns say nothing: a large one, one
    /// turned, one with a logo or round eyes, one whose place is a few modules off.
    #[test]
    fn a_code_read_does_not_show() {
        for style in [Style::Plain, Style::RoundEyes, Style::Logo] {
            for (version, module) in [(2, 4.0), (2, 12.0), (7, 5.0)] {
                for degrees in [0.0, 20.0, 43.0] {
                    let mut code = Drawn::new(version, (350.0, 210.0), module, degrees);
                    code.style = style;
                    let plane = page_of(255, &[(&code, 120, 0)]);
                    let context = format!("{style:?}, {version}, {module} px, {degrees}°");
                    assert_eq!(codes(&plane, &[]).shown.len(), 1, "{context}");
                    for off in [0.0, -3.0, 5.0] {
                        let read = [code.outline(off)];
                        assert_eq!(codes(&plane, &read).shown.len(), 0, "{context}, {off} off");
                    }
                    // nor one whose outline is a part of what it is
                    let mut part = Drawn::new(version, code.at, module / 3.0, degrees);
                    part.at.1 += code.side * module / 4.0;
                    let read = [part.outline(0.0)];
                    assert_eq!(codes(&plane, &read).shown.len(), 0, "{context}, a part");
                }
            }
        }
    }

    /// A drawing with three eyes and one mark between two of them counts as 17
    /// modules a side. It is given to the readers, since blur can leave no more of
    /// a small code, and no code is said to be left there.
    #[test]
    fn a_square_of_17_modules_is_read_and_not_said() {
        let code = Drawn::new(1, (350.0, 210.0), 6.0, 0.0);
        let mut drawing = Drawn::new(1, (350.0, 210.0), 6.0, 0.0);
        let is_ink = |(x, y): (usize, usize)| {
            let eye = |u: usize, v: usize| u.abs_diff(3).max(v.abs_diff(3)) != 2;
            match (x, y) {
                (0..7, 0..7) => eye(x, y),
                (13.., 0..7) => eye(x - 13, y),
                (0..7, 13..) => eye(x, y - 13),
                _ => (x == 6 && (9..11).contains(&y)) || (y == 6 && (9..11).contains(&x)),
            }
        };
        drawing.side = 20.0;
        drawing.cells = (0..400).map(|at| is_ink((at % 20, at / 20))).collect();
        for (own, modules, is_said) in [(drawing, 17.0, false), (code, 21.0, true)] {
            let seen = codes(&page_of(255, &[(&own, 112, 0)]), &[]);
            assert_eq!(seen.shown.len(), 1, "{modules} modules");
            assert_eq!(seen.shown[0].modules, modules);
            assert_eq!(seen.are_left(&[]), is_said, "{modules} modules");
            assert!(!seen.are_left(&[own.outline(0.0)]));
            // what was not looked at is said, whatever shows
            let seen = Codes { more: true, ..seen };
            assert!(seen.are_left(&[own.outline(0.0)]));
        }
    }

    /// The module of a finder pattern is measured on seven of them. An eighth less
    /// or more is one version more or less, and the timing pattern is then looked
    /// for beside where it is: the next sizes are asked too.
    #[test]
    fn a_side_is_counted_where_the_module_is_measured_a_little_wrong() {
        let code = Drawn::new(3, (350.0, 210.0), 8.0, 0.0);
        let plane = page_of(255, &[(&code, 112, 0)]);
        let (mut found, end) = super::patterns(&plane, &[], &CancelToken::new(), None);
        assert_eq!((found.len(), end), (3, None));
        // the one at the corner, the one beside it and the one below
        found.sort_by_key(|own| (own.finder.y as u32 / 50, own.finder.x as u32));
        for times in [0.86, 1.0, 1.14] {
            let own = |nth: usize| {
                let mut own = found[nth];
                own.finder.module *= times;
                own
            };
            let (mut left, [corner, along, down]) = (SAMPLES, [0, 1, 2].map(own));
            let counted = timed(&plane, &corner, &along, &down, &mut left);
            assert_eq!(counted, Some(29.0), "{times} times");
        }
    }

    /// A label beside the code read shows, and so do two beside each other: no
    /// three patterns of two labels stand for a code between them.
    #[test]
    fn each_label_shows_once() {
        let places = [
            (120.0, 110.0),
            (330.0, 110.0),
            (120.0, 310.0),
            (330.0, 310.0),
        ];
        let labels = places.map(|at| Drawn::new(1, at, 6.0, 0.0));
        let grounds = [255u8, 112, 112, 80];
        let drawn: Vec<_> = labels
            .iter()
            .zip(grounds)
            .map(|(own, ground)| (own, ground, 0))
            .collect();
        let plane = page_of(255, &drawn);
        let read = [labels[0].outline(0.0)];
        let codes = codes(&plane, &read);
        let mut middles: Vec<_> = codes
            .shown
            .iter()
            .map(|own| middle_of(&own.outline(0.0)))
            .map(|own| (own.x.round() as u32 / 10, own.y.round() as u32 / 10))
            .collect();
        middles.sort_unstable();
        assert_eq!(middles, [(12, 31), (33, 11), (33, 31)]);
    }

    /// On labels that touch, each turned its own way, patterns of two of them stand
    /// in a square, and a row of data between them can look like a timing pattern:
    /// each label shows, and nothing else.
    #[test]
    fn labels_that_touch_show_once_each() {
        // each with its own margin, or one margin for two
        for (nth, apart) in (0..32u32).flat_map(|nth| [(nth, 29.0), (nth, 25.0)]) {
            let module = 5.0 + (nth % 8) as f32 / 8.0;
            let step = apart * module;
            let labels: Vec<Drawn> = (0..6u32)
                .map(|own| {
                    let at = (own % 3, own / 3);
                    let place = |at: u32| 10.0 + (at as f32 + 0.5) * step;
                    let quarters = nth.wrapping_mul(2_654_435_761) >> (2 * own) & 3;
                    Drawn::new(
                        1,
                        (place(at.0), place(at.1)),
                        module,
                        quarters as f32 * 90.0,
                    )
                })
                .collect();
            let drawn: Vec<_> = labels.iter().map(|own| (own, 112, 0)).collect();
            let shown = codes(&page_of(255, &drawn), &[]).shown;
            let is_there = |label: &Drawn| {
                let truth = label.outline(0.0);
                let is_it = |own: &Shown| off(own.outline(0.0), &truth) < 1.5 * module;
                shown.iter().any(is_it)
            };
            let all = labels.iter().filter(|label| is_there(label)).count();
            assert_eq!((all, shown.len()), (6, 6), "{nth}, {apart} modules apart");
        }
    }

    /// Two patterns are of one code when their modules are of about one size and
    /// their inks both dark or both light, whatever the light on each.
    #[test]
    fn patterns_of_one_code_are_alike() {
        let of = |module: f32, ink: u8, ground: u8| Pattern {
            finder: Finder {
                x: 10.0,
                y: 10.0,
                module,
            },
            ink,
            ground,
        };
        let own = of(4.0, 20, 120);
        for (other, is_like) in [
            (of(4.0, 20, 120), true),
            (of(6.0, 90, 200), true),
            (of(2.7, 20, 120), true),
            (of(6.1, 20, 120), false),
            (of(2.6, 20, 120), false),
            (of(4.0, 120, 20), false),
        ] {
            assert_eq!(
                own.is_like(&other),
                is_like,
                "{}, {}",
                other.finder.module,
                other.ink
            );
        }
    }

    /// A code of modules under two pixels is lost for its size.
    #[test]
    fn a_fine_code_does_not_show() {
        for (module, count) in [(1.75, 0), (2.25, 1)] {
            let code = Drawn::new(1, (350.0, 210.0), module, 0.0);
            let shown = codes(&page_of(255, &[(&code, 112, 0)]), &[]).shown;
            assert_eq!(shown.len(), count, "{module} px");
        }
    }

    /// Three finder patterns alone, as a logo or an ornament can have them, are no
    /// code: nothing changes from module to module between them.
    #[test]
    fn three_patterns_without_a_timing_pattern_are_no_code() {
        let mut code = Drawn::new(3, (350.0, 210.0), 6.0, 0.0);
        let plane = page_of(255, &[(&code, 112, 0)]);
        assert_eq!(codes(&plane, &[]).shown.len(), 1);
        let side = code.side as usize;
        let cells = code.cells.clone();
        // one of the two is enough
        (8..side - 8).for_each(|at| code.cells[6 * side + at] = false);
        let plane = page_of(255, &[(&code, 112, 0)]);
        assert_eq!(codes(&plane, &[]).shown.len(), 1);
        (8..side - 8).for_each(|at| code.cells[at * side + 6] = false);
        let plane = page_of(255, &[(&code, 112, 0)]);
        assert_eq!(codes(&plane, &[]).shown.len(), 0);
        // nor are two patterns with one between them
        code.cells = cells;
        for row in 0..7 {
            code.cells[row * side..row * side + 7].fill(false);
        }
        let plane = page_of(255, &[(&code, 112, 0)]);
        assert_eq!(codes(&plane, &[]).shown.len(), 0);
    }

    #[test]
    fn grain_and_bars_show_no_code() {
        let mut state = 7u64;
        let mut next = || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 56) as u8
        };
        let grain = (0..WIDTH * HEIGHT).map(|_| next()).collect();
        let bars: Vec<u8> = (0..WIDTH).map(|_| next()).collect();
        let bars = (0..WIDTH * HEIGHT)
            .map(|i| bars[(i % WIDTH) as usize])
            .collect();
        for data in [grain, bars] {
            let codes = codes(&LumaImage::new(data, WIDTH, HEIGHT), &[]);
            assert!(codes.shown.is_empty() && !codes.more);
        }
    }

    /// Past [`MOST`] finder patterns the page is not looked at any further, and
    /// that is said.
    #[test]
    fn a_page_of_too_many_patterns_says_so() {
        let square = |x: u32, y: u32| {
            let far = |at: u32| (at % 40).abs_diff(20) / 2;
            let far = far(x).max(far(y));
            far <= 1 || far == 3
        };
        let nothing = CancelToken::new();
        for (rows, count, end) in [(5, 85, None), (6, 96, Some(End::Many))] {
            let pixel = |i: u32| {
                let (x, y) = (i % WIDTH, i / WIDTH);
                if y < rows * 40 && square(x, y) {
                    0
                } else {
                    112
                }
            };
            let data = (0..WIDTH * HEIGHT).map(pixel).collect();
            let plane = LumaImage::new(data, WIDTH, HEIGHT);
            let (own, ended) = patterns(&plane, &[], &nothing, None);
            assert_eq!((own.len(), ended), (count, end));
            // those of a code read are not counted
            let corners = [(0.0, 0.0), (700.0, 0.0), (700.0, 50.0), (0.0, 50.0)];
            let read = corners.map(|(x, y)| Point { x, y }).to_vec();
            let (own, ended) = patterns(&plane, &[read], &nothing, None);
            assert_eq!((own.len(), ended), ((rows as usize - 1) * 17, None));
        }
        // on one line no three of them stand in a square: none is compared
        for (count, more) in [(50, false), (120, true)] {
            let width = count * 40;
            let pixel = |i: u32| if square(i % width, i / width) { 0 } else { 112 };
            let data = (0..width * 40).map(pixel).collect();
            let own = codes(&LumaImage::new(data, width, 40), &[]);
            assert_eq!((own.shown.len(), own.more), (0, more), "{count}");
        }
        let some = |more| Codes {
            more,
            ..Codes::default()
        };
        assert!(some(true).are_left(&[]) && !some(false).are_left(&[]));
    }

    /// Past the bound no line is asked, so a code further down is not looked for,
    /// and that is said.
    #[test]
    fn the_comparisons_are_bounded() {
        let code = Drawn::new(1, (350.0, 350.0), 5.0, 0.0);
        let below = page_of(255, &[(&code, 112, 0)]);
        // above it, patterns that are those of no code
        let page = |(across, down): (u32, u32)| {
            let pixel = |own: u32| {
                let (x, y) = (own % WIDTH, own / WIDTH);
                if y >= 280 {
                    return below.data()[own as usize];
                }
                let far = |at: u32| (at % 39 / 3).abs_diff(4);
                let far = far(x).max(far(y));
                let is_there = x / 39 < across && y / 39 < down;
                if is_there && (far <= 1 || far == 3) {
                    0
                } else {
                    112
                }
            };
            let data = (0..WIDTH * HEIGHT).map(pixel).collect();
            LumaImage::new(data, WIDTH, HEIGHT)
        };
        for (size, shown, more) in [((4, 3), 1, false), ((12, 7), 0, true)] {
            let page = page(size);
            let (own, end) = patterns(&page, &[], &CancelToken::new(), None);
            assert_eq!((own.len() as u32, end), (size.0 * size.1 + 3, None));
            let own = codes(&page, &[]);
            let found = (own.shown.len(), own.more, own.is_cut);
            assert_eq!(found, (shown, more, false), "{size:?}");
        }
    }

    /// A scan cancelled asks nothing more, neither of the rows nor of the patterns.
    #[test]
    fn a_cancelled_scan_ends_the_question() {
        let code = Drawn::new(3, (350.0, 210.0), 6.0, 0.0);
        let plane = page_of(255, &[(&code, 112, 0)]);
        assert_eq!(codes(&plane, &[]).shown.len(), 1);
        let cancel = CancelToken::new();
        cancel.cancel();
        let own = super::codes(&plane, &[], &cancel, None);
        assert_eq!((own.shown.len(), own.is_cut), (0, false));
        let (own, end) = patterns(&plane, &[], &cancel, None);
        assert_eq!((own.len(), end), (0, Some(End::Cancelled)));
        let side = (code.side - 7.0) * 6.0;
        let at = |x: f32, y: f32| Pattern {
            finder: Finder {
                x: 350.0 - side / 2.0 + x,
                y: 210.0 - side / 2.0 + y,
                module: 6.0,
            },
            ink: 0,
            ground: 112,
        };
        let three = [at(0.0, 0.0), at(side, 0.0), at(0.0, side)];
        let (shown, is_whole) = grouped(&plane, &three, &[], &CancelToken::new());
        assert_eq!((shown.len(), is_whole), (1, true));
        let (shown, is_whole) = grouped(&plane, &three, &[], &cancel);
        assert_eq!((shown.len(), is_whole), (0, false));
    }

    /// A deadline that has passed ends the question of a page with much to look at,
    /// and it is that which is said. Any other page is asked whole.
    #[test]
    fn a_deadline_ends_a_long_question_only() {
        let code = Drawn::new(1, (80.0, 80.0), 4.0, 0.0);
        let plane = page_of(255, &[(&code, 112, 0)]);
        let passed = Some(Instant::now());
        let own = super::codes(&plane, &[], &CancelToken::new(), passed);
        assert_eq!((own.shown.len(), own.more, own.is_cut), (1, false, false));
        // around it, much that is no finder pattern
        let mut data = plane.data().to_vec();
        for (own, pixel) in data.iter_mut().enumerate() {
            let (x, y) = (own % WIDTH as usize, own / WIDTH as usize);
            if x > 140 || y > 140 {
                *pixel = if x / 3 % 2 == 0 { 0 } else { 112 };
            }
        }
        let plane = LumaImage::new(data, WIDTH, HEIGHT);
        let own = super::codes(&plane, &[], &CancelToken::new(), passed);
        assert_eq!((own.shown.len(), own.more, own.is_cut), (1, false, true));
        let own = codes(&plane, &[]);
        assert_eq!((own.shown.len(), own.more, own.is_cut), (1, false, false));
    }

    /// On a page made smaller a row can fall between two modules: the ink is not
    /// what is found there.
    #[test]
    fn the_ink_is_that_of_the_middle_of_a_pattern() {
        for down in 0..10u8 {
            let code = Drawn::new(1, (350.0, 200.0 + f32::from(down)), 11.0, 0.0);
            let page = page_of(255, &[(&code, 112, 0)]);
            let at = |x: u32, y: u32| u32::from(page.data()[(y * WIDTH + x) as usize]);
            let pixel = |i: u32| {
                let (x, y) = (i % (WIDTH / 2) * 2, i / (WIDTH / 2) * 2);
                ((at(x, y) + at(x + 1, y) + at(x, y + 1) + at(x + 1, y + 1)) / 4) as u8
            };
            let half = (0..WIDTH * HEIGHT / 4).map(pixel).collect();
            let shown = codes(&LumaImage::new(half, WIDTH / 2, HEIGHT / 2), &[]).shown;
            let inks: Vec<_> = shown.iter().map(|own| (own.ink, own.ground)).collect();
            assert_eq!(inks, [(0, 112)], "{down} px down");
        }
    }

    /// The page has the code in black on white, and white where the paper and the
    /// other labels were.
    #[test]
    fn a_page_is_black_on_white() {
        for (paper, ground, ink) in [(255, 112, 0), (10, 120, 250)] {
            let code = Drawn::new(2, (200.0, 200.0), 6.0, 20.0);
            let other = Drawn::new(2, (520.0, 200.0), 6.0, 0.0);
            let plane = page_of(paper, &[(&code, ground, ink), (&other, 200, 0)]);
            let read = [other.outline(0.0)];
            let shown = codes(&plane, &read).shown;
            assert_eq!(shown.len(), 1);
            let shown: Vec<&Shown> = shown.iter().collect();
            let part = around(&plane, &shown);
            let page = page(&plane, &part, &shown);
            let [columns, rows] = part;
            assert_eq!(
                (page.width(), page.height()),
                (columns.end - columns.start, rows.end - rows.start)
            );
            assert!(columns.end < 420, "{columns:?}");
            for y in rows.clone() {
                for x in columns.clone() {
                    let its = code.inside(x as f32 + 0.5, y as f32 + 0.5);
                    let holds = |at: f32| (0.0..code.side).contains(&at);
                    let is_ink = holds(its.0) && holds(its.1) && code.is_ink(its);
                    let own = plane.data()[(y * WIDTH + x) as usize];
                    if ![paper, ground, ink].contains(&own) {
                        continue; // an edge
                    }
                    let at = (y - rows.start) * page.width() + x - columns.start;
                    let want = if is_ink { 0 } else { 255 };
                    assert_eq!(page.data()[at as usize], want, "({x}, {y})");
                }
            }
        }
    }
}
