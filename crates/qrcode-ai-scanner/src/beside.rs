//! What stands beside the codes a small copy read (07-pipeline property 2).
//!
//! The copy a walk starts with reads the large codes of a page and erases
//! its fine ones. Before the walk stops at such a read, the plane at its
//! size is asked one question: does it show, outside the codes read,
//! something drawn as a code is? Two drawings answer, and nothing is read:
//!
//! - two finder patterns of a QR Code, as far from each other as two of one
//!   code stand. A line through the middle of one crosses 1, 1, 3, 1 and 1
//!   modules, however the code is turned;
//! - bars: many changes of light along a line, found again at the same
//!   places on the lines that follow. Print and texture change from one line
//!   to the next.
//!
//! One row in five and one line in eight are looked at, so the question
//! costs a small part of the read it can save. Either drawing has the plane
//! read for every symbology: a neighbor these lines miss, a QR Code of
//! modules under two pixels among them, can stand beside one they meet.

use std::ops::{ControlFlow, Range};

use crate::input::LumaImage;
use crate::report::Point;

/// Rows from one looked at for finder patterns to the next: the middle of a
/// pattern is three modules high, more when it is turned, and a row crosses
/// it from modules of two pixels on.
const ROWS: usize = 5;

/// The modules a row crosses of the middle of a finder pattern: three through
/// its center, and down to one near the corner of a turned one.
const THROUGH: f32 = 2.25;
pub(crate) const NEAR_A_CORNER: f32 = 1.0;

/// Rows, or columns, from one looked at for bars to the next.
const LINES: usize = 8;

/// The pixels of a line that share one level of grey.
const BLOCK: usize = 32;

/// The pixels of a line one word holds, a bit each.
const WORD: usize = 64;

/// The least contrast, over a block and its neighbors, with dark pixels.
const CONTRAST: u8 = 40;

/// The changes of light of the shortest symbol looked for.
const CHANGES: u32 = 25;

/// The lines that show the same bars, one after another.
const COHERENT: usize = 4;

/// The lines a glare or a crease hides of a code read: past them, what goes
/// on is another drawing.
const HIDDEN: isize = 2;

/// The codes read, and the finder patterns that go with no other, past which
/// a page is not looked at any further: it bounds the comparisons.
const MOST: usize = 64;

/// Whether `plane` shows two finder patterns of one QR Code outside the
/// codes read at `places`, of modules that a copy `copies` times smaller
/// cannot tell apart.
///
/// The points of a place, on `plane`, are the outline of a matrix code or the
/// line a linear one was read along.
pub(crate) fn shows_a_qr_code(plane: &LumaImage, places: &[Vec<Point>], copies: f32) -> bool {
    if places.len() > MOST {
        return false;
    }
    let areas: Vec<Area> = places.iter().filter_map(|place| Area::of(place)).collect();
    // the copy tells modules apart from two of its pixels on, and a row
    // crosses one over √2 of its side at most
    let largest = 3.0 * copies;
    let mut found: Vec<Finder> = Vec::new();
    finders(plane, ROWS, largest, |own| {
        if areas.iter().any(|area| area.holds(own.x, own.y))
            || found
                .iter()
                .any(|other| other.apart(own) < 3.5 * own.module)
        {
            return ControlFlow::Continue(());
        }
        if found.iter().any(|other| other.goes_with(own)) {
            return ControlFlow::Break(true);
        }
        if found.len() == MOST {
            return ControlFlow::Break(false);
        }
        found.push(own);
        ControlFlow::Continue(())
    })
    .unwrap_or(false)
}

/// Shows `each` the finder patterns that one row in `rows` of `plane` crosses,
/// with modules of `largest` pixels at most, as often as a row crosses them:
/// what it breaks with, if it does.
pub(crate) fn finders<T>(
    plane: &LumaImage,
    rows: usize,
    largest: f32,
    mut each: impl FnMut(Finder) -> ControlFlow<T>,
) -> Option<T> {
    let width = plane.width() as usize;
    let mut row = Line::default();
    for (y, pixels) in plane
        .data()
        .chunks_exact(width.max(1))
        .enumerate()
        .skip(rows / 2)
        .step_by(rows)
    {
        row.take(pixels);
        // the lengths of the last five runs, the last one dark
        let (mut runs, mut dark, mut from) = ([0usize; 5], false, 0usize);
        for at in row.turns() {
            runs = [runs[1], runs[2], runs[3], runs[4], at - from];
            (dark, from) = (!dark, at);
            // a dark run ends at a turn to light
            if dark || runs[0] == 0 {
                continue;
            }
            let Some(module) = pattern(runs, NEAR_A_CORNER).filter(|&module| module <= largest)
            else {
                continue;
            };
            let x = at - runs[4] - runs[3] - runs[2] / 2 - 1;
            let cut = Cut::below(row.levels[x / BLOCK]);
            let Some(own) = Finder::at(plane, (x, y), cut, module) else {
                continue;
            };
            if let ControlFlow::Break(with) = each(own) {
                return Some(with);
            }
        }
    }
    None
}

/// Whether `plane` shows, outside the codes read at `places`, the bars of a
/// linear symbol that a copy `copies` times smaller cannot tell apart.
///
/// The points are those [`shows_a_qr_code`] is given, one place at least for
/// each code read.
pub(crate) fn shows_bars(plane: &LumaImage, places: &[Vec<Point>], copies: f32) -> bool {
    if places.len() > MOST {
        return false;
    }
    // the copy tells bars apart from two of its pixels a module on
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "4 to 16"
    )]
    let fine = (16.0 / copies).clamp(4.0, 16.0) as u32;
    bars(plane, places, fine, |_, _| ControlFlow::Break(())).is_some()
}

/// Shows `each` where [`COHERENT`] lines in a row show the same bars, outside
/// the codes read at `places`, of `fine` changes of light in [`WORD`] pixels or
/// more: for each line that does, the pixels these lines cover along the rows
/// and along the columns, and whether they are columns. What it breaks with, if
/// it does.
pub(crate) fn bars<T>(
    plane: &LumaImage,
    places: &[Vec<Point>],
    fine: u32,
    mut each: impl FnMut([Range<usize>; 2], bool) -> ControlFlow<T>,
) -> Option<T> {
    [Lines::rows, Lines::columns].into_iter().find_map(|lines| {
        let mut lines = lines(plane);
        for place in places {
            lines.erase(place);
        }
        let columns = lines.columns;
        lines.show_bars(fine, |line, words| {
            let along = words.start * WORD..words.end * WORD;
            let across = (line + 1 - COHERENT) * LINES..(line + 1) * LINES;
            if columns {
                each([across, along], true)
            } else {
                each([along, across], false)
            }
        })
    })
}

/// The box around the outline of a matrix code, and a little ground.
pub(crate) struct Area {
    low: Point,
    high: Point,
}

impl Area {
    /// `None` for a line: it says nothing of how high its bars are.
    pub(crate) fn of(place: &[Point]) -> Option<Self> {
        if place.len() < 3 {
            return None;
        }
        let side = |axis: fn(&Point) -> f32| {
            let low = place.iter().map(axis).fold(f32::INFINITY, f32::min);
            let high = place.iter().map(axis).fold(f32::NEG_INFINITY, f32::max);
            let ground = (high - low) * 0.1;
            (low - ground, high + ground)
        };
        let ((left, right), (top, bottom)) = (side(|p| p.x), side(|p| p.y));
        Some(Self {
            low: Point { x: left, y: top },
            high: Point {
                x: right,
                y: bottom,
            },
        })
    }

    pub(crate) fn holds(&self, x: f32, y: f32) -> bool {
        (self.low.x..=self.high.x).contains(&x) && (self.low.y..=self.high.y).contains(&y)
    }
}

/// The dark pixels of a line, one bit each: those under the middle grey of
/// their block and the two beside it.
#[derive(Default)]
pub(crate) struct Line {
    /// The middle grey of each block; 0, under which no pixel is, where
    /// there is no contrast.
    levels: Vec<u8>,
    dark: Vec<u64>,
    length: usize,
}

impl Line {
    pub(crate) fn take(&mut self, pixels: &[u8]) {
        let ends: Vec<(u8, u8)> = pixels
            .chunks(BLOCK)
            .map(|block| {
                block
                    .iter()
                    .fold((u8::MAX, 0), |(low, high), &p| (low.min(p), high.max(p)))
            })
            .collect();
        self.levels.clear();
        self.levels.extend((0..ends.len()).map(|i| {
            let near = &ends[i.saturating_sub(1)..ends.len().min(i + 2)];
            let low = near.iter().map(|end| end.0).min().unwrap_or(0);
            let high = near.iter().map(|end| end.1).max().unwrap_or(0);
            if high.saturating_sub(low) < CONTRAST {
                0
            } else {
                low + (high - low) / 2
            }
        }));
        self.length = pixels.len();
        self.dark.clear();
        self.dark.extend(
            pixels
                .chunks(WORD)
                .zip(self.levels.chunks(WORD / BLOCK))
                .map(|(word, levels)| {
                    word.chunks(BLOCK)
                        .zip(levels)
                        .rev()
                        .fold(0u64, |bits, (block, &level)| {
                            let own = block
                                .iter()
                                .rev()
                                .fold(0u64, |own, &p| own << 1 | u64::from(p < level));
                            bits << BLOCK | own
                        })
                }),
        );
    }

    /// The pixels where the line turns from light to dark and back, in order,
    /// starting from light.
    pub(crate) fn turns(&self) -> impl Iterator<Item = usize> + '_ {
        let mut before = 0u64;
        self.dark
            .iter()
            .enumerate()
            .flat_map(move |(i, &word)| {
                let mut turns = word ^ (word << 1 | before);
                before = word >> (WORD - 1);
                std::iter::from_fn(move || {
                    let at = (turns != 0).then(|| turns.trailing_zeros() as usize)?;
                    turns &= turns - 1;
                    Some(i * WORD + at)
                })
            })
            .take_while(|&at| at < self.length)
    }
}

/// What parts the ink of a code from its ground.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Cut {
    pub(crate) level: u8,
    /// The ink is the lighter of the two.
    pub(crate) light: bool,
}

impl Cut {
    /// Dark ink: what is under `level`.
    fn below(level: u8) -> Self {
        Self {
            level,
            light: false,
        }
    }

    pub(crate) fn is_ink(self, pixel: u8) -> bool {
        (pixel < self.level) != self.light
    }
}

/// A finder pattern: its center and its module along a row, in pixels.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Finder {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) module: f32,
}

impl Finder {
    /// The finder pattern a row crosses around `at`: the column, the two
    /// diagonals and the rows on either side of its center cross one too.
    #[expect(
        clippy::cast_precision_loss,
        reason = "positions in an image of the engines' size"
    )]
    pub(crate) fn at(
        plane: &LumaImage,
        (x, y): (usize, usize),
        cut: Cut,
        module: f32,
    ) -> Option<Self> {
        let cross = |x, y, step| across(plane, (x, y), step, cut, (module, THROUGH));
        let (up, column) = cross(x, y, (0, 1))?;
        let y = y.checked_add_signed(up)?;
        let (right, module) = cross(x, y, (1, 0))?;
        let x = x.checked_add_signed(right)?;
        // a line crosses a square over its side, or up to √2 of it; a step of
        // a diagonal is √2 pixels
        let diagonal = |step| cross(x, y, step).map(|(_, own)| own * std::f32::consts::SQRT_2);
        let modules = [module, column, diagonal((1, 1))?, diagonal((1, -1))?];
        let least = modules.into_iter().fold(f32::INFINITY, f32::min);
        let most = modules.into_iter().fold(0.0, f32::max);
        // grain draws one such cross, not the rows and the columns beside it
        let beside = |x: Option<usize>, y: Option<usize>, step| {
            x.zip(y).is_some_and(|(x, y)| cross(x, y, step).is_some())
        };
        let drawn = most <= least * 1.9
            && [-1, 1].into_iter().all(|off| {
                beside(Some(x), y.checked_add_signed(off), (1, 0))
                    && beside(x.checked_add_signed(off), Some(y), (0, 1))
            });
        drawn.then_some(Self {
            x: x as f32,
            y: y as f32,
            module,
        })
    }

    pub(crate) fn apart(self, other: Self) -> f32 {
        (self.x - other.x).hypot(self.y - other.y)
    }

    /// Whether the two stand as two of one QR Code: modules of about one
    /// size, and 14 of them (a version 1 side) to 241 (a version 40
    /// diagonal) between the centers.
    fn goes_with(self, other: Self) -> bool {
        let small = self.module.min(other.module);
        let large = self.module.max(other.module);
        large <= 1.5 * small && (10.0 * small..=250.0 * large).contains(&self.apart(other))
    }
}

/// The module of five runs that cross a finder pattern: 1, 1, 3, 1 and 1 of
/// them, within three quarters of one each; the middle one, `least` of them
/// or more.
#[expect(
    clippy::cast_precision_loss,
    reason = "runs of a line of the engines' size"
)]
fn pattern(runs: [usize; 5], least: f32) -> Option<f32> {
    let module = (runs[0] + runs[1] + runs[3] + runs[4]) as f32 / 4.0;
    runs.into_iter()
        .zip([0.25, 0.25, least, 0.25, 0.25])
        .zip([1.75, 1.75, 3.75, 1.75, 1.75])
        .all(|((run, least), most)| (least * module..=most * module).contains(&(run as f32)))
        .then_some(module)
}

/// The finder pattern of about `module` crossed around `at` along `step`, its
/// middle `least` modules or more: how many steps from `at` that middle lies, and
/// its module, in steps.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    reason = "a side of the engines' size"
)]
pub(crate) fn across(
    plane: &LumaImage,
    at: (usize, usize),
    step: (isize, isize),
    cut: Cut,
    (module, least): (f32, f32),
) -> Option<(isize, f32)> {
    let (width, height) = (plane.width() as usize, plane.height() as usize);
    let ink = |far: isize| -> Option<bool> {
        let x = at.0.checked_add_signed(step.0 * far)?;
        let y = at.1.checked_add_signed(step.1 * far)?;
        (x < width && y < height).then(|| cut.is_ink(plane.data()[y * width + x]))
    };
    // the middle, on one side of a point near its edge, on a diagonal
    let longest = (module * 6.0) as usize + 2;
    // the runs of the middle, of the light ring and of the dark one
    let side = |way: isize| -> Option<[usize; 3]> {
        let (mut runs, mut own, mut far) = ([0usize; 3], 0usize, way);
        loop {
            match ink(far) {
                Some(is) if is == (own % 2 == 0) => runs[own] += 1,
                _ if own == 2 => return Some(runs),
                Some(_) => {
                    own += 1;
                    runs[own] = 1;
                }
                None => return None,
            }
            if runs[own] > longest {
                return None;
            }
            far += way;
        }
    };
    if ink(0) != Some(true) {
        return None;
    }
    let (back, on) = (side(-1)?, side(1)?);
    let module = pattern([back[2], back[1], back[0] + 1 + on[0], on[1], on[2]], least)?;
    Some(((on[0] as isize - back[0] as isize) / 2, module))
}

/// One row in [`LINES`] of a plane, or one column.
struct Lines {
    /// The dark pixels of each.
    dark: Vec<Vec<u64>>,
    length: usize,
    columns: bool,
}

impl Lines {
    fn rows(plane: &LumaImage) -> Self {
        let width = plane.width() as usize;
        Self::of(
            plane
                .data()
                .chunks_exact(width.max(1))
                .skip(LINES / 2)
                .step_by(LINES),
            width,
            false,
        )
    }

    fn columns(plane: &LumaImage) -> Self {
        let (width, height) = (plane.width() as usize, plane.height() as usize);
        let count = width.saturating_sub(LINES / 2).div_ceil(LINES);
        let mut turned = vec![0u8; count * height];
        for (y, row) in plane.data().chunks_exact(width.max(1)).enumerate() {
            for (k, &p) in row.iter().skip(LINES / 2).step_by(LINES).enumerate() {
                turned[k * height + y] = p;
            }
        }
        Self::of(turned.chunks_exact(height.max(1)), height, true)
    }

    fn of<'a>(pixels: impl Iterator<Item = &'a [u8]>, length: usize, columns: bool) -> Self {
        let mut line = Line::default();
        let dark = pixels
            .map(|own| {
                line.take(own);
                line.dark.clone()
            })
            .collect();
        Self {
            dark,
            length,
            columns,
        }
    }

    /// Shows `each` the last of [`COHERENT`] lines in a row, and every line
    /// after it, that show the same bars, of `fine` changes of light a word or
    /// more, with the words of these bars: what it breaks with, if it does.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap,
        reason = "a side of the engines' size"
    )]
    fn show_bars<T>(
        &self,
        fine: u32,
        mut each: impl FnMut(usize, Range<usize>) -> ControlFlow<T>,
    ) -> Option<T> {
        // for each word, the lines in a row that showed the same bars there
        let mut seen = vec![1usize; self.length.div_ceil(WORD)];
        for (line, pair) in (1..).zip(self.dark.windows(2)) {
            let (own, next) = (&pair[0], &pair[1]);
            let changes: Vec<u32> = (0..own.len())
                .map(|i| (own[i] ^ window(own, (i * WORD) as isize - 1)).count_ones())
                .collect();
            let mut start = 0;
            for stretch in changes.split_inclusive(|&count| count < fine) {
                let words = start..start + stretch.iter().filter(|&&count| count >= fine).count();
                let bits = (words.len() * WORD) as u32;
                let same = changes[words.clone()].iter().sum::<u32>() >= CHANGES
                    && nearest(&own[words.clone()], next, (start * WORD) as isize, 3).0 * 5 <= bits;
                let mut coherent = false;
                for (word, seen) in seen.iter_mut().enumerate().skip(start).take(stretch.len()) {
                    *seen = if same && words.contains(&word) {
                        *seen + 1
                    } else {
                        1
                    };
                    coherent |= *seen >= COHERENT;
                }
                if coherent && let ControlFlow::Break(with) = each(line, words) {
                    return Some(with);
                }
                start += stretch.len();
            }
        }
        None
    }

    /// Take the code read at `place` away: the pixels of its outline, or the
    /// line it was read along and, one after another on either side, those
    /// that show the same bars.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss,
        clippy::cast_sign_loss,
        reason = "places about an image of the engines' size, clamped to its lines"
    )]
    fn erase(&mut self, place: &[Point]) {
        // (along the lines, across them)
        let turned = |p: &Point| {
            if self.columns { (p.y, p.x) } else { (p.x, p.y) }
        };
        if let Some(area) = Area::of(place) {
            let ((from, low), (to, high)) = (turned(&area.low), turned(&area.high));
            for k in 0..self.dark.len() {
                if (low..=high).contains(&((LINES / 2 + k * LINES) as f32)) {
                    self.lighten(k, from as isize, to as isize);
                }
            }
            return;
        }
        let ([a, b], Some(last)) = (place, self.dark.len().checked_sub(1)) else {
            return;
        };
        let (a, b) = (turned(a), turned(b));
        if (a.1 - b.1).abs() > (a.0 - b.0).abs() {
            return;
        }
        let ground = ((a.0 - b.0).abs() * 0.05).max(8.0);
        let from = ((a.0.min(b.0) - ground) as isize).max(0);
        let to = ((a.0.max(b.0) + ground) as isize).min(self.length.cast_signed() - 1);
        if to < from {
            return;
        }
        let words = (to.abs_diff(from) + 1).div_ceil(WORD);
        // it may have been read along the edge of the bars: of the lines
        // nearest to it, the one that shows most of them stands for the code
        let middle = f32::midpoint(a.1, b.1) as usize / LINES;
        let turns = |own: &[u64]| -> u32 { own.iter().map(|w| (w ^ (w << 1)).count_ones()).sum() };
        let Some((k, first)) = (middle.saturating_sub(1)..=(middle + 1).min(last))
            .map(|k| (k, cut(&self.dark[k], from, words)))
            .max_by_key(|(_, own)| turns(own))
        else {
            return;
        };
        for way in [1isize, -1] {
            let (mut own, mut at, mut hidden) = (first.clone(), from, 0);
            let mut line = k;
            while hidden <= HIDDEN
                && let Some(next) = line.checked_add_signed(way).filter(|&next| next <= last)
            {
                line = next;
                let (differ, shift) = nearest(&own, &self.dark[line], at, 4 * (hidden + 1));
                // two sevenths of the pixels: half of them are those of
                // another code
                if differ * 7 > (words * WORD) as u32 * 2 {
                    hidden += 1;
                    continue;
                }
                hidden = 0;
                at += shift;
                own = cut(&self.dark[line], at, words);
                self.lighten(line, at, at + (to - from));
            }
        }
        self.lighten(k, from, to);
    }

    /// Make the pixels `from..=to` of line `k` light.
    #[expect(clippy::cast_possible_wrap, reason = "a side of the engines' size")]
    fn lighten(&mut self, k: usize, from: isize, to: isize) {
        for (i, word) in self.dark[k].iter_mut().enumerate() {
            let start = (i * WORD) as isize;
            let end = start + WORD as isize - 1;
            if from <= end && start <= to && from <= to {
                let (low, high) = (from.max(start) - start, to.min(end) - start);
                *word &= !((u64::MAX >> (end - start - (high - low))) << low);
            }
        }
    }
}

/// The 64 pixels of `line` from pixel `at` on; those outside it are light.
#[expect(clippy::cast_possible_wrap, reason = "a word of 64 pixels")]
fn window(line: &[u64], at: isize) -> u64 {
    let word = |i: isize| {
        usize::try_from(i)
            .ok()
            .and_then(|i| line.get(i))
            .copied()
            .unwrap_or(0)
    };
    let side = WORD as isize;
    let (i, shift) = (at.div_euclid(side), at.rem_euclid(side));
    if shift == 0 {
        word(i)
    } else {
        word(i) >> shift | word(i + 1) << (side - shift)
    }
}

/// The `words` words of `line` from pixel `at` on.
#[expect(clippy::cast_possible_wrap, reason = "a side of the engines' size")]
fn cut(line: &[u64], at: isize, words: usize) -> Vec<u64> {
    (0..words)
        .map(|i| window(line, at + (i * WORD) as isize))
        .collect()
}

/// How many pixels of `own` differ from those of `line` around pixel `at`,
/// at the shift of `most` pixels or less that leaves the fewest, and that
/// shift.
#[expect(clippy::cast_possible_wrap, reason = "a side of the engines' size")]
fn nearest(own: &[u64], line: &[u64], at: isize, most: isize) -> (u32, isize) {
    (-most..=most)
        .map(|shift| {
            let differ = own
                .iter()
                .enumerate()
                .map(|(i, word)| {
                    (word ^ window(line, at + shift + (i * WORD) as isize)).count_ones()
                })
                .sum();
            (differ, shift)
        })
        .min_by_key(|&(differ, shift)| (differ, shift.abs()))
        .unwrap_or((0, 0))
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

    const SIDE: u32 = 640;

    /// A light page with the dark pixels `drawn` names.
    fn page(drawn: impl Fn(u32, u32) -> bool) -> LumaImage {
        let data = (0..SIDE * SIDE)
            .map(|i| if drawn(i % SIDE, i / SIDE) { 40 } else { 235 })
            .collect();
        LumaImage::new(data, SIDE, SIDE)
    }

    fn at(x: f32, y: f32) -> Point {
        Point { x, y }
    }

    /// Whether the pixel (`x`, `y`) is dark in a QR Code of `module` pixels a
    /// module centered on (`cx`, `cy`) and turned by `degrees`.
    fn qr(cx: f32, cy: f32, module: f32, degrees: f32) -> impl Fn(u32, u32) -> bool {
        let code = qrcode::QrCode::new(b"https://qrcode-ai.com/beside").unwrap();
        let (side, colors) = (code.width() as f32, code.to_colors());
        let (sin, cos) = degrees.to_radians().sin_cos();
        move |x, y| {
            let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            let u = (dx * cos + dy * sin) / module + side / 2.0;
            let v = (dy * cos - dx * sin) / module + side / 2.0;
            (0.0..side).contains(&u)
                && (0.0..side).contains(&v)
                && colors[v as usize * side as usize + u as usize] == qrcode::Color::Dark
        }
    }

    /// Bars of two pixels a module from `left`, 192 pixels wide, over `rows`;
    /// `seed` draws them.
    fn bars(left: u32, rows: std::ops::Range<u32>, seed: u64) -> impl Fn(u32, u32) -> bool {
        // no run longer than three modules, as in a symbol
        let mut state = seed;
        let mut modules = Vec::new();
        while modules.len() < 96 {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            let dark = modules.last().is_none_or(|&last: &bool| !last);
            modules.extend(std::iter::repeat_n(dark, 1 + (state >> 33) as usize % 3));
        }
        move |x, y| {
            rows.contains(&y) && (left..left + 192).contains(&x) && modules[(x - left) as usize / 2]
        }
    }

    #[test]
    fn a_qr_code_shows_however_it_is_turned() {
        for degrees in [0.0, 12.0, 30.0, 45.0, 90.0, 135.0] {
            let plane = page(qr(400.0, 300.0, 3.0, degrees));
            assert!(shows_a_qr_code(&plane, &[], 2.0), "{degrees}°");
            // the copy reads modules this large itself
            assert!(!shows_a_qr_code(&plane, &[], 0.75), "{degrees}°");
        }
    }

    #[test]
    fn a_qr_code_does_not_show_where_it_was_read() {
        let one = qr(200.0, 200.0, 4.0, 0.0);
        let half = 4.0 * 29.0 / 2.0;
        let around = |x: f32, y: f32| {
            vec![
                at(x - half, y - half),
                at(x + half, y - half),
                at(x + half, y + half),
                at(x - half, y + half),
            ]
        };
        let plane = page(&one);
        assert!(!shows_a_qr_code(&plane, &[around(200.0, 200.0)], 2.0));
        assert!(shows_a_qr_code(&plane, &[around(450.0, 450.0)], 2.0));
        let other = qr(480.0, 420.0, 3.0, 0.0);
        let plane = page(|x, y| one(x, y) || other(x, y));
        assert!(shows_a_qr_code(&plane, &[around(200.0, 200.0)], 2.0));
        // past the count of codes a page is asked about
        let many = vec![around(200.0, 200.0); MOST];
        assert!(shows_a_qr_code(&plane, &many, 2.0));
        let more = vec![around(200.0, 200.0); MOST + 1];
        assert!(!shows_a_qr_code(&plane, &more, 2.0));
    }

    #[test]
    fn one_finder_pattern_is_no_qr_code() {
        let square = |x: u32, y: u32, cx: u32, cy: u32, module: u32| {
            let far = (x + module / 2)
                .abs_diff(cx)
                .max((y + module / 2).abs_diff(cy))
                * 2
                / module;
            far <= 3 || (5..=7).contains(&far)
        };
        let one = |x, y| square(x, y, 200, 200, 4);
        assert!(!shows_a_qr_code(&page(one), &[], 2.0));
        // two of one size, as far from each other as in a code
        let two = page(|x, y| one(x, y) || square(x, y, 270, 200, 4));
        assert!(shows_a_qr_code(&two, &[], 2.0));
        // closer than in the smallest code, or of modules of another size
        let near = page(|x, y| one(x, y) || square(x, y, 236, 200, 4));
        assert!(!shows_a_qr_code(&near, &[], 2.0));
        let unlike = page(|x, y| one(x, y) || square(x, y, 300, 200, 8));
        assert!(!shows_a_qr_code(&unlike, &[], 4.0));
    }

    #[test]
    fn grain_shows_no_code() {
        for seed in 1..=12u64 {
            let mut state = seed;
            let data = (0..SIDE * SIDE)
                .map(|_| {
                    state = state
                        .wrapping_mul(6_364_136_223_846_793_005)
                        .wrapping_add(1_442_695_040_888_963_407);
                    100 + (state >> 57) as u8
                })
                .collect();
            let plane = LumaImage::new(data, SIDE, SIDE);
            assert!(!shows_a_qr_code(&plane, &[], 4.0), "grain {seed}");
            assert!(!shows_bars(&plane, &[], 4.0), "seed {seed}");
        }
    }

    #[test]
    fn bars_show_along_the_rows_and_the_columns() {
        let own = bars(100, 200..240, 7);
        assert!(shows_bars(&page(&own), &[], 2.0));
        assert!(shows_bars(&page(|x, y| own(y, x)), &[], 2.0));
        // three rows in eight show bars this low
        let low = bars(100, 200..224, 7);
        assert!(!shows_bars(&page(low), &[], 2.0));
        // and bars this few are no symbol
        let few = page(|x, y| own(x, y) && x < 130);
        assert!(!shows_bars(&few, &[], 2.0));
        assert!(!shows_bars(&page(|_, _| false), &[], 2.0));
    }

    #[test]
    fn bars_do_not_show_where_they_were_read() {
        let read = |row: f32| vec![at(100.0, row), at(292.0, row)];
        let own = bars(100, 200..360, 7);
        let across = |row: f32| vec![at(row, 100.0), at(row, 292.0)];
        // read in their middle, along an edge, or between two rows looked at
        for row in [280.0, 201.0, 358.0, 283.7] {
            assert!(!shows_bars(&page(&own), &[read(row)], 2.0), "row {row}");
            assert!(
                !shows_bars(&page(|x, y| own(y, x)), &[across(row)], 2.0),
                "column {row}"
            );
        }
        // bars that lean by a pixel in four rows are followed
        let leaning = page(|x, y| own((x + y / 4).saturating_sub(70), y));
        let line = vec![at(100.0, 280.0), at(292.0, 280.0)];
        assert!(!shows_bars(&leaning, &[line], 2.0));
        // and so are those a glare hides over two rows looked at
        let glare = page(|x, y| own(x, y) && !(300..316).contains(&y));
        assert!(!shows_bars(&glare, &[read(240.0)], 2.0));
        // another code under it is not, nor the bars of a wider one
        let under = bars(100, 370..450, 11);
        let two = page(|x, y| own(x, y) || under(x, y));
        assert!(shows_bars(&two, &[read(280.0)], 2.0));
        assert!(!shows_bars(&two, &[read(280.0), read(410.0)], 2.0));
        // past the count of codes a page is asked about
        let mut many = vec![read(280.0); MOST];
        assert!(shows_bars(&two, &many, 2.0));
        many.push(read(280.0));
        assert!(!shows_bars(&two, &many, 2.0));
    }

    #[test]
    fn the_outline_of_a_matrix_code_hides_its_modules() {
        let own = bars(100, 200..360, 7);
        let outline = vec![
            at(100.0, 200.0),
            at(292.0, 200.0),
            at(292.0, 360.0),
            at(100.0, 360.0),
        ];
        assert!(!shows_bars(
            &page(&own),
            std::slice::from_ref(&outline),
            2.0
        ));
        let other = bars(400, 200..360, 11);
        let two = page(|x, y| own(x, y) || other(x, y));
        assert!(shows_bars(&two, &[outline], 2.0));
    }

    #[test]
    fn bars_the_copy_reads_do_not_show() {
        // eight pixels a module: at most eight changes in a word
        let own = bars(0, 0..200, 7);
        let wide = page(|x, y| own(x / 4, y / 4 + 20));
        assert!(!shows_bars(&wide, &[], 1.25));
        assert!(shows_bars(&page(|x, y| own(x, y / 4)), &[], 1.25));
    }

    #[test]
    fn a_place_outside_the_page_is_no_harm() {
        let plane = page(|_, _| false);
        for place in [
            vec![],
            vec![at(5.0, 5.0)],
            vec![at(-900.0, -40.0), at(-700.0, -40.0)],
            vec![at(9_000.0, 9_000.0), at(9_900.0, 9_000.0)],
            vec![at(f32::NAN, 4.0), at(80.0, f32::INFINITY)],
            vec![at(f32::NAN, 4.0), at(80.0, 9.0), at(1e30, 7.0)],
        ] {
            assert!(!shows_bars(&plane, std::slice::from_ref(&place), 2.0));
            assert!(!shows_a_qr_code(&plane, &[place], 2.0));
        }
        let tiny = LumaImage::new(vec![0; 12], 4, 3);
        assert!(!shows_bars(&tiny, &[], 2.0) && !shows_a_qr_code(&tiny, &[], 2.0));
    }

    #[test]
    fn the_turns_of_a_line_are_those_of_its_pixels() {
        let mut pixels = vec![200u8; 150];
        for x in [0, 1, 2, 63, 64, 65, 100, 127, 128, 149] {
            pixels[x] = 20;
        }
        let mut line = Line::default();
        line.take(&pixels);
        let turns: Vec<usize> = line.turns().collect();
        assert_eq!(turns, [0, 3, 63, 66, 100, 101, 127, 129, 149]);
    }

    /// Whether the pixel (`x`, `y`) is dark in a finder pattern of `wide` by
    /// `high` pixels a module, its corner at (`left`, `top`).
    fn finder(left: u32, top: u32, (wide, high): (u32, u32)) -> impl Fn(u32, u32) -> bool {
        move |x, y| {
            let (Some(x), Some(y)) = (x.checked_sub(left), y.checked_sub(top)) else {
                return false;
            };
            let far = (x / wide).abs_diff(3).max((y / high).abs_diff(3));
            far < 2 || far == 3
        }
    }

    /// Whether the pixel `x` of a line is dark: runs of `runs` pixels from
    /// `left` on, dark and light in turn.
    fn runs(left: u32, runs: [u32; 5]) -> impl Fn(u32) -> bool {
        move |x| {
            let mut from = left;
            runs.iter().enumerate().any(|(i, run)| {
                let own = (from..from + run).contains(&x);
                from += run;
                own && i % 2 == 0
            })
        }
    }

    /// Lines of `length` pixels, dark where `drawn` says so of (pixel, line).
    fn lines(length: usize, count: usize, drawn: impl Fn(isize, usize) -> bool) -> Lines {
        let dark = (0..count)
            .map(|k| {
                let mut words = vec![0u64; length.div_ceil(WORD)];
                for x in (0..length).filter(|&x| drawn(x.cast_signed(), k)) {
                    words[x / WORD] |= 1 << (x % WORD);
                }
                words
            })
            .collect();
        Lines {
            dark,
            length,
            columns: false,
        }
    }

    /// Bars that repeat nowhere: runs of `most` pixels at most.
    fn uneven(seed: u64, most: usize) -> Vec<bool> {
        let (mut state, mut pixels) = (seed, Vec::new());
        while pixels.len() < 1024 {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            let dark = pixels.last().is_none_or(|&last: &bool| !last);
            pixels.extend(std::iter::repeat_n(dark, 1 + (state >> 33) as usize % most));
        }
        pixels
    }

    #[test]
    fn a_finder_pattern_is_placed_at_its_center() {
        let plane = page(finder(200, 100, (4, 4)));
        let found = |plane: &LumaImage, from, module| {
            Finder::at(plane, from, Cut::below(137), module).map(|own| (own.x, own.y, own.module))
        };
        // from any pixel of its middle, 12 pixels a side
        for (from, center) in [
            ((213, 113), (213.0, 113.0, 4.0)),
            ((208, 108), (213.0, 113.0, 4.0)),
            ((219, 108), (214.0, 113.0, 4.0)),
            ((208, 119), (213.0, 114.0, 4.0)),
        ] {
            assert_eq!(found(&plane, from, 4.0), Some(center), "{from:?}");
        }
        // of modules of one pixel, and a half higher than wide, but not twice
        let small = page(finder(200, 100, (1, 1)));
        assert_eq!(found(&small, (203, 103), 1.0), Some((203.0, 103.0, 1.0)));
        let high = page(finder(200, 100, (4, 6)));
        assert_eq!(found(&high, (213, 120), 4.0), Some((213.0, 120.0, 4.0)));
        let twice = page(finder(200, 100, (4, 8)));
        assert_eq!(found(&twice, (213, 127), 4.0), None);
        // each diagonal crosses it, and the rows on either side of its center
        let own = finder(200, 100, (4, 4));
        for blot in [
            (200..204, 100..104),
            (222..228, 100..105),
            (200..204, 112..113),
            (200..204, 114..115),
        ] {
            let spoiled = page(|x, y| own(x, y) && !(blot.0.contains(&x) && blot.1.contains(&y)));
            assert_eq!(found(&spoiled, (213, 113), 4.0), None, "{blot:?}");
        }
    }

    #[test]
    fn two_finder_patterns_go_together_by_their_size_and_their_distance() {
        let of = |x: f32, module: f32| Finder { x, y: 0.0, module };
        for (distance, module, together) in [
            (30.0, 4.0, false),
            (39.0, 4.0, false),
            (41.0, 4.0, true),
            (900.0, 4.0, true),
            (1001.0, 4.0, false),
            (100.0, 6.0, true),
            (100.0, 6.5, false),
        ] {
            let (own, other) = (of(0.0, 4.0), of(distance, module));
            assert_eq!(own.goes_with(other), together, "{distance} {module}");
            assert_eq!(other.goes_with(own), together, "{distance} {module}");
        }
    }

    #[test]
    fn a_line_crosses_a_finder_pattern_along_its_own_step() {
        let one = |own: &dyn Fn(u32) -> bool| (page(|x, y| y == 300 && own(x)), 300usize);
        // a single row, then a single column
        let own = runs(100, [4, 4, 12, 4, 4]);
        let (row, y) = one(&own);
        assert_eq!(
            across(&row, (108, y), (1, 0), Cut::below(137), (4.0, THROUGH)),
            Some((5, 4.0))
        );
        assert_eq!(
            across(&row, (108, y), (0, 1), Cut::below(137), (4.0, THROUGH)),
            None
        );
        let column = page(|x, y| x == 300 && own(y));
        assert_eq!(
            across(&column, (y, 108), (0, 1), Cut::below(137), (4.0, THROUGH)),
            Some((5, 4.0))
        );
        assert_eq!(
            across(&column, (y, 108), (1, 0), Cut::below(137), (4.0, THROUGH)),
            None
        );
        // a pixel of the level itself is light
        assert_eq!(
            across(&row, (108, y), (1, 0), Cut::below(235), (4.0, THROUGH)),
            Some((5, 4.0))
        );
        // up to the edge of the plane, where the next row begins
        let edge = runs(SIDE - 28, [4, 4, 12, 4, 4]);
        let next = page(|x, y| y == 300 && edge(x) || y == 301 && x < 8);
        let from = (SIDE as usize - 20, 300);
        assert_eq!(
            across(&next, from, (1, 0), Cut::below(137), (4.0, THROUGH)),
            Some((5, 4.0))
        );
        // the middle, from its edge: six modules and two pixels, no more
        let wide = runs(100, [9, 9, 27, 9, 9]);
        let (row, y) = one(&wide);
        assert_eq!(
            across(&row, (118, y), (1, 0), Cut::below(137), (4.0, THROUGH)),
            Some((13, 9.0))
        );
        assert_eq!(
            across(&row, (118, y), (1, 0), Cut::below(137), (3.9, THROUGH)),
            None
        );
    }

    #[test]
    fn a_finder_pattern_of_one_pixel_a_module_shows_on_one_row_looked_at() {
        // of the five rows from one looked at to the next, the third
        let two = page(|x, y| finder(100, 200, (1, 1))(x, y) || finder(140, 200, (1, 1))(x, y));
        assert!(shows_a_qr_code(&two, &[], 2.0));
        let lower = page(|x, y| finder(100, 202, (1, 1))(x, y) || finder(140, 202, (1, 1))(x, y));
        assert!(!shows_a_qr_code(&lower, &[], 2.0));
    }

    #[test]
    fn a_turned_finder_pattern_shows_wherever_the_rows_fall() {
        // modules of two pixels: a row may cross the middle near its corner
        // alone, on one pixel
        for angle in [24.0f32, 27.0, 33.0, 57.0, 63.0, 66.0] {
            let (sin, cos) = angle.to_radians().sin_cos();
            for y in 200..205 {
                let turned = |x: u32, row: u32, center: u32| {
                    let (dx, dy) = (x as f32 - center as f32, row as f32 - y as f32);
                    let (u, v) = (dx * cos + dy * sin, dy * cos - dx * sin);
                    let far = u.abs().max(v.abs()) / 2.0;
                    far < 1.5 || (2.5..3.5).contains(&far)
                };
                let two = page(|x, row| turned(x, row, 100) || turned(x, row, 160));
                assert!(shows_a_qr_code(&two, &[], 2.0), "{angle} degrees, row {y}");
            }
        }
    }

    #[test]
    fn the_rows_that_cross_one_finder_pattern_count_it_once() {
        // three patterns of no common size, which 67 rows cross, then two
        // that go together
        let (one, two, three) = (
            finder(0, 0, (56, 56)),
            finder(400, 0, (33, 33)),
            finder(400, 240, (21, 21)),
        );
        let small = |x, y| finder(20, 500, (4, 4))(x, y) || finder(120, 500, (4, 4))(x, y);
        let plane = page(|x, y| one(x, y) || two(x, y) || three(x, y) || small(x, y));
        assert!(shows_a_qr_code(&plane, &[], 20.0));
        let alone = page(|x, y| one(x, y) || two(x, y) || three(x, y));
        assert!(!shows_a_qr_code(&alone, &[], 20.0));
    }

    #[test]
    fn the_box_of_an_outline_has_a_tenth_of_ground() {
        let area = Area::of(&[at(100.0, 200.0), at(300.0, 200.0), at(300.0, 240.0)]).unwrap();
        assert_eq!((area.low, area.high), (at(80.0, 196.0), at(320.0, 244.0)));
        assert!(area.holds(80.0, 244.0) && area.holds(200.0, 220.0));
        assert!(!area.holds(79.0, 220.0) && !area.holds(200.0, 245.0));
        assert!(Area::of(&[at(100.0, 200.0), at(300.0, 200.0)]).is_none());
    }

    #[test]
    fn a_pixel_is_dark_under_the_middle_grey_of_its_block_and_the_two_beside_it() {
        let mut pixels = vec![139u8; 160];
        for (x, p) in [
            (0, 100),
            (40, 100),
            (41, 120),
            (42, 119),
            (70, 140),
            (71, 119),
        ] {
            pixels[x] = p;
        }
        let mut line = Line::default();
        line.take(&pixels);
        // 39 apart in the first block and the second: no contrast
        assert_eq!(line.levels, [0, 120, 120, 0, 0]);
        assert_eq!(line.dark, [1 << 40 | 1 << 42, 1 << 7, 0]);
        assert_eq!(line.length, 160);
    }

    #[test]
    fn one_row_and_one_column_in_eight_are_looked_at_from_the_fifth_on() {
        let dark = |lines: &Lines| -> Vec<usize> {
            (0..lines.dark.len())
                .filter(|&k| lines.dark[k].iter().any(|&word| word != 0))
                .collect()
        };
        let own = |x: u32, y: u32| y == 12 && x.is_multiple_of(2);
        assert_eq!(dark(&Lines::rows(&page(own))), [1]);
        assert_eq!(dark(&Lines::columns(&page(|x, y| own(y, x)))), [1]);
        let narrow = LumaImage::new(vec![0; 120], 12, 10);
        assert_eq!(Lines::columns(&narrow).dark, [[0]]);
        assert_eq!(Lines::rows(&narrow).dark, [[0]]);
    }

    #[test]
    fn bars_the_copy_tells_apart_are_left_to_it() {
        // eight changes a word are too fine for a copy half the size, and
        // for one a quarter of it six are
        let bars = |wide: u32| page(move |x, _| (x / wide).is_multiple_of(2));
        for (wide, copies, shown) in [(8, 2.0, true), (11, 2.0, false), (11, 4.0, true)] {
            assert_eq!(
                shows_bars(&bars(wide), &[], copies),
                shown,
                "{wide} {copies}"
            );
        }
    }

    #[test]
    fn four_lines_of_the_same_bars_show_them() {
        let shows = |drawn: &dyn Fn(usize, usize) -> bool| {
            lines(256, 4, |x, k| drawn(x as usize, k))
                .show_bars(16, |_, _| ControlFlow::Break(()))
                .is_some()
        };
        // 25 changes in the first word, that of its first pixel with them
        let first = |x: usize, _| x < 24 && x.is_multiple_of(2) || (24..74).contains(&x);
        assert!(shows(&first));
        assert!(!shows(&|x, k| x > 0 && first(x, k)));
        // 16 changes in each of two words, as few as a word may have
        let two = |x: usize, _: usize| x < 128 && x % 64 < 32 && x % 4 < 2;
        assert!(shows(&two) && !shows(&|x, k| x < 64 && two(x, k)));
        // a fifth of the pixels may differ from one line to the next
        let bars = uneven(7, 5);
        for (pixels, same) in [(25, true), (26, false)] {
            let drawn = |x: usize, k: usize| {
                x < 128 && bars[x] != (k % 2 == 1 && x % 4 == 1 && x / 4 < pixels)
            };
            let own = lines(256, 2, |x, k| drawn(x as usize, k));
            assert_eq!(
                nearest(&own.dark[0][..2], &own.dark[1], 0, 3),
                (pixels as u32, 0)
            );
            assert_eq!(shows(&drawn), same, "{pixels}");
        }
    }

    #[test]
    fn the_words_of_a_line_answer_as_its_pixels() {
        let (own, other) = (uneven(3, 6), uneven(4, 6));
        let words = |pixels: &[bool]| lines(300, 1, |x, _| pixels[x as usize]).dark.remove(0);
        let (line, next) = (words(&own), words(&other));
        let dark = |pixels: &[bool], x: isize| (0..300).contains(&x) && pixels[x as usize];
        for from in [-70isize, -64, -3, 0, 5, 63, 64, 130, 250, 299, 320] {
            for x in 0..64 {
                let bit = window(&line, from) >> x & 1 == 1;
                assert_eq!(bit, dark(&own, from + x), "{from} {x}");
            }
            let part = cut(&line, from, 3);
            let differ = |shift: isize| -> u32 {
                (0..192)
                    .map(|x| u32::from(dark(&own, from + x) != dark(&other, from + shift + x)))
                    .sum()
            };
            let least = (-5..=5).map(differ).min().unwrap();
            let (found, shift) = nearest(&part, &next, from, 5);
            assert_eq!((found, differ(shift)), (least, least), "{from}");
            for to in [from - 1, from, from + 1, from + 63, from + 64, from + 200] {
                let mut lit = lines(300, 2, |x, _| own[x as usize]);
                lit.lighten(1, from, to);
                let left = lines(300, 2, |x, k| {
                    own[x as usize] && (k == 0 || !(from..=to).contains(&x))
                });
                assert_eq!(lit.dark, left.dark, "{from} to {to}");
            }
        }
    }

    /// What is left of `count` lines of `length` pixels once the code read
    /// between the points `a` and `b` is taken away.
    fn left(
        length: usize,
        count: usize,
        drawn: impl Fn(isize, usize) -> bool,
        (a, b): ((f32, f32), (f32, f32)),
    ) -> Vec<Vec<u64>> {
        let mut own = lines(length, count, drawn);
        own.erase(&[at(a.0, a.1), at(b.0, b.1)]);
        own.dark
    }

    #[test]
    fn a_code_is_taken_away_with_a_little_ground_on_either_side() {
        let bars = uneven(5, 6);
        let drawn = |x: isize, _: usize| bars[x as usize];
        // 200 pixels long: 10 of ground
        let without = |from: isize, to: isize| {
            lines(400, 9, |x, k| drawn(x, k) && !(from..=to).contains(&x)).dark
        };
        for (a, b) in [
            ((100.0, 36.0), (300.0, 36.0)),
            ((300.0, 38.0), (100.0, 34.0)),
        ] {
            assert_eq!(left(400, 9, drawn, (a, b)), without(90, 310), "{a:?}");
        }
        // short: 8 pixels at least, even where it leans by as much as it is
        // long; and no further than the line goes
        for (a, b) in [
            ((200.0, 36.0), (260.0, 36.0)),
            ((200.0, 6.0), (260.0, 66.0)),
        ] {
            assert_eq!(left(400, 9, drawn, (a, b)), without(192, 268), "{a:?}");
        }
        let last = left(400, 9, drawn, ((190.0, 36.0), (390.0, 36.0)));
        assert_eq!(last, without(180, 399));
        // one pixel of it on the plane, none, and a line across the lines
        let all = lines(400, 9, drawn).dark;
        assert_eq!(
            left(400, 9, drawn, ((-30.0, 36.0), (-8.0, 36.0))),
            without(0, 0)
        );
        assert_eq!(left(400, 9, drawn, ((-30.0, 36.0), (-9.0, 36.0))), all);
        assert_eq!(left(400, 9, drawn, ((100.0, 0.0), (200.0, 150.0))), all);
    }

    #[test]
    fn an_outline_takes_away_the_lines_it_covers() {
        let drawn = |x: isize, _: usize| x % 5 < 3;
        // rows 12 to 24 with its ground: lines 1 and 2, on rows 12 and 20
        let outline = [at(100.0, 13.0), at(200.0, 13.0), at(200.0, 23.0)];
        let mut own = lines(400, 9, drawn);
        own.erase(&outline);
        let without = lines(400, 9, |x, k| {
            drawn(x, k) && !((1..=2).contains(&k) && (90..=210).contains(&x))
        });
        assert_eq!(own.dark, without.dark);
    }

    #[test]
    fn a_code_read_along_its_edge_is_taken_away_whole() {
        let bars = uneven(5, 6);
        let place = ((100.0, 36.0), (300.0, 36.0));
        // of the lines 3 to 5, the one of most changes stands for the code:
        // not the darkest one, and the one below with the others
        for (first, dark) in [(5, false), (4, true), (4, false)] {
            let drawn =
                |x: isize, k: usize| k >= first && bars[x as usize] || dark && k < first && x < 350;
            let without = lines(400, 9, |x, k| {
                drawn(x, k) && !(k >= first && (90..=310).contains(&x))
            });
            assert_eq!(left(400, 9, drawn, place), without.dark, "{first} {dark}");
        }
        // a line that begins dark changes there, one that ends dark does not
        let begins = |x: isize| (x - 90) % 16 < 8;
        let ends = |x: isize| (x - 90) % 64 >= 40 && (x - 90) % 8 >= 4;
        let drawn = |x: isize, k: usize| {
            (90..346).contains(&x) && (k == 3 && begins(x) || k == 4 && ends(x))
        };
        let without = lines(400, 9, |x, k| {
            drawn(x, k) && !(k == 3 && (90..=310).contains(&x))
        });
        assert_eq!(left(400, 9, drawn, place), without.dark);
    }

    #[test]
    fn a_code_is_followed_where_it_leans_and_past_a_glare() {
        let bars = uneven(5, 6);
        let own = |x: isize| x >= 0 && bars[x as usize];
        let place = ((200.0, 36.0), (400.0, 36.0));
        // two pixels a line to the right, below as above: of the lines 3 to
        // 5, the last shows the most changes there
        let leaning = |x: isize, k: usize| own(x - 2 * k.cast_signed());
        let without = lines(600, 9, |x, k| {
            let from = 190 + 2 * k.cast_signed() - 10;
            leaning(x, k) && !(from..=from + 220).contains(&x)
        });
        assert_eq!(left(600, 9, leaning, place), without.dark);
        // a line under a glare, then the bars 7 pixels further; two, and 11
        for (hidden, shift) in [(1usize, 7isize), (2, 11)] {
            let past = |k: usize| k > 4 + hidden;
            let glare = |x: isize, k: usize| {
                !(5..=4 + hidden).contains(&k) && own(if past(k) { x - shift } else { x })
            };
            let without = lines(600, 9, |x, k| {
                let from = if past(k) { 190 + shift } else { 190 };
                glare(x, k) && !(from..=from + 220).contains(&x)
            });
            assert_eq!(left(600, 9, glare, place), without.dark, "{hidden}");
        }
        // three lines hide it no more: what goes on is another code
        let three = |x: isize, k: usize| !(5..=7).contains(&k) && own(x);
        let without = lines(600, 12, |x, k| {
            three(x, k) && !(k < 5 && (190..=410).contains(&x))
        });
        assert_eq!(left(600, 12, three, place), without.dark);
    }

    #[test]
    fn two_sevenths_of_the_pixels_may_differ_from_one_line_to_the_next() {
        // 448 pixels compared, seven words, then 129: three words, then the
        // last 128 of the line: two words
        for (from, length, pixels) in [(50.0, 406.0, 128), (100.0, 112.0, 54), (580.0, 140.0, 36)] {
            let (a, b) = ((from, 36.0), (from + length, 36.0));
            let ground = f32::max(length * 0.05, 8.0);
            let first = (from - ground) as isize;
            let last = ((from + length + ground) as isize).min(699);
            let wide = uneven(9, 40);
            for (more, same) in [(0, true), (1, false)] {
                // the lines under those it was read on differ by so many pixels
                let drawn = |x: isize, k: usize| {
                    let far = x - first;
                    wide[x as usize]
                        != (k > 5 && far >= 0 && far % 2 == 1 && far / 2 < pixels + more)
                };
                let all = lines(700, 7, drawn);
                let words = ((last - first + 1) as usize).div_ceil(WORD);
                let own = cut(&all.dark[5], first, words);
                let differ = nearest(&own, &all.dark[6], first, 4);
                assert_eq!(differ, ((pixels + more) as u32, 0));
                let without = lines(700, 7, |x, k| {
                    drawn(x, k) && !((k <= 5 || same) && (first..=last).contains(&x))
                });
                assert_eq!(left(700, 7, drawn, (a, b)), without.dark, "{pixels} {more}");
            }
        }
    }
}
