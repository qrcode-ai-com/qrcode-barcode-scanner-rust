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

use crate::input::LumaImage;
use crate::report::Point;

/// Rows from one looked at for finder patterns to the next: the middle of a
/// pattern is three modules high, more when it is turned, and a row crosses
/// it from modules of two pixels on.
const ROWS: usize = 5;

/// The modules a row crosses of the middle of a finder pattern: three through
/// its center, and down to one near the corner of a turned one.
const THROUGH: f32 = 2.25;
const NEAR_A_CORNER: f32 = 1.0;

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
    let width = plane.width() as usize;
    // the copy tells modules apart from two of its pixels on, and a row
    // crosses one over √2 of its side at most
    let largest = 3.0 * copies;
    let mut found: Vec<Finder> = Vec::new();
    let mut row = Line::default();
    for (y, pixels) in plane
        .data()
        .chunks_exact(width.max(1))
        .enumerate()
        .skip(ROWS / 2)
        .step_by(ROWS)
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
            let Some(own) = Finder::at(plane, (x, y), row.levels[x / BLOCK], module) else {
                continue;
            };
            if areas.iter().any(|area| area.holds(own.x, own.y))
                || found
                    .iter()
                    .any(|other| other.apart(own) < 3.5 * own.module)
            {
                continue;
            }
            if found.iter().any(|other| other.goes_with(own)) {
                return true;
            }
            if found.len() == MOST {
                return false;
            }
            found.push(own);
        }
    }
    false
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
    [Lines::rows(plane), Lines::columns(plane)]
        .into_iter()
        .any(|mut lines| {
            for place in places {
                lines.erase(place);
            }
            lines.show_bars(fine)
        })
}

/// The box around the outline of a matrix code, and a little ground.
struct Area {
    low: Point,
    high: Point,
}

impl Area {
    /// `None` for a line: it says nothing of how high its bars are.
    fn of(place: &[Point]) -> Option<Self> {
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

    fn holds(&self, x: f32, y: f32) -> bool {
        (self.low.x..=self.high.x).contains(&x) && (self.low.y..=self.high.y).contains(&y)
    }
}

/// The dark pixels of a line, one bit each: those under the middle grey of
/// their block and the two beside it.
#[derive(Default)]
struct Line {
    /// The middle grey of each block; 0, under which no pixel is, where
    /// there is no contrast.
    levels: Vec<u8>,
    dark: Vec<u64>,
    length: usize,
}

impl Line {
    fn take(&mut self, pixels: &[u8]) {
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
    fn turns(&self) -> impl Iterator<Item = usize> + '_ {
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

/// A finder pattern: its center and its module along a row, in pixels.
#[derive(Clone, Copy)]
struct Finder {
    x: f32,
    y: f32,
    module: f32,
}

impl Finder {
    /// The finder pattern a row crosses around `at`: the column, the two
    /// diagonals and the rows on either side of its center cross one too.
    #[expect(
        clippy::cast_precision_loss,
        reason = "positions in an image of the engines' size"
    )]
    fn at(plane: &LumaImage, (x, y): (usize, usize), level: u8, module: f32) -> Option<Self> {
        let cross = |x: usize, y: usize, step| across(plane, (x, y), step, level, module);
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

    fn apart(self, other: Self) -> f32 {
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

/// The finder pattern of about `module` crossed around `at` along `step`: how
/// many steps from `at` its middle lies, and its module, in steps.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    reason = "a side of the engines' size"
)]
fn across(
    plane: &LumaImage,
    at: (usize, usize),
    step: (isize, isize),
    level: u8,
    module: f32,
) -> Option<(isize, f32)> {
    let (width, height) = (plane.width() as usize, plane.height() as usize);
    let dark = |far: isize| -> Option<bool> {
        let x = at.0.checked_add_signed(step.0 * far)?;
        let y = at.1.checked_add_signed(step.1 * far)?;
        (x < width && y < height).then(|| plane.data()[y * width + x] < level)
    };
    // the middle, on one side of a point near its edge, on a diagonal
    let longest = (module * 6.0) as usize + 2;
    // the runs of the middle, of the light ring and of the dark one
    let side = |way: isize| -> Option<[usize; 3]> {
        let (mut runs, mut own, mut far) = ([0usize; 3], 0usize, way);
        loop {
            match dark(far) {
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
    if dark(0) != Some(true) {
        return None;
    }
    let (back, on) = (side(-1)?, side(1)?);
    let module = pattern(
        [back[2], back[1], back[0] + 1 + on[0], on[1], on[2]],
        THROUGH,
    )?;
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

    /// Whether [`COHERENT`] lines in a row show the same bars, of `fine`
    /// changes of light a word or more.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap,
        reason = "a side of the engines' size"
    )]
    fn show_bars(&self, fine: u32) -> bool {
        // for each word, the lines in a row that showed the same bars there
        let mut seen = vec![1usize; self.length.div_ceil(WORD)];
        for pair in self.dark.windows(2) {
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
                for (word, seen) in seen.iter_mut().enumerate().skip(start).take(stretch.len()) {
                    *seen = if same && words.contains(&word) {
                        *seen + 1
                    } else {
                        1
                    };
                    if *seen == COHERENT {
                        return true;
                    }
                }
                start += stretch.len();
            }
        }
        false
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
}
