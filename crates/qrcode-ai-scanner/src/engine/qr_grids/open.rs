//! A finder pattern whose dark ring is not a region of its own: a code
//! printed to the edge of a dark ground, with no light margin, melts its ring
//! into it. What stays whole is inside: the light ring, five modules a side,
//! around the stone.

use std::cmp::Reverse;

use super::{Bitmap, Crossed, Grid, Perspective, Point, Run, Search, Stone, Work, charge};

/// Pixels the look for such codes may take for each pixel of the image, past
/// those of the other looks: enough to find the patterns of the codes of an
/// image. A grid of theirs counts for more than that where it fills the image:
/// it is read all the same, and the others are looked for after it when it does
/// ([`Work::give_back`]). A page of light letters on a dark ground, where every
/// `o` looks like one of these patterns, takes them all.
const WORK_AN_OPEN_PIXEL: u64 = 5;

/// The modules of a pattern that may be of the wrong color, of its 49.
const WRONG: usize = 4;

/// Whether five runs are those of a pattern whose dark ring goes on: three
/// modules of stone and one of light on both sides, each within three
/// quarters of a module, then no less dark than a quarter of one.
pub(super) fn crossed([a, b, stone, c, d]: [usize; 5]) -> bool {
    let module = (b + stone + c) / 5;
    let off = module * 3 / 4;
    let like = |length: usize, modules: usize| {
        (modules * module - off..=modules * module + off).contains(&length)
    };
    module > 0 && like(b, 1) && like(stone, 3) && like(c, 1) && a.min(d) >= module - off
}

impl Bitmap<'_> {
    /// Whether a pixel of the image is lighter than `level`.
    fn is_light(&self, x: usize, y: usize, level: u8) -> bool {
        let at = y * self.width + x;
        self.luma.is_some_and(|luma| luma[at] > level)
    }

    /// The image with every pixel of `luma` no lighter than `dark` black: an
    /// even ground is what its gray says ([`Search::level`]).
    fn inked(&self, luma: &[u8], dark: u8) -> Vec<bool> {
        let pixels = self.black.iter().zip(luma);
        pixels
            .map(|(&black, &luma)| black || luma <= dark)
            .collect()
    }
}

/// A stone with a light ring around it, where a row crosses them.
pub(super) struct Open {
    left: u32,
    /// The middle of the stone on that row.
    middle: u32,
    /// The first pixel of the light ring past it.
    light: u32,
    right: u32,
    y: u32,
}

impl<'b> Search<'b> {
    /// Keeps the stone row `y` crosses at `crossed` for [`Search::shown_open`],
    /// once, when it is as large as it is wide there: a square of three
    /// modules, turned or seen from the side.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "`find` searches no image whose positions do not fit"
    )]
    pub(super) fn leave_open(&mut self, crossed: &Crossed, y: usize) {
        if self.image.luma.is_none() {
            return;
        }
        let across = (crossed.light - crossed.stone) as u64;
        let others = self.work.done;
        let stone = self.region(crossed.stone, y);
        self.asked += self.work.done - others;
        self.work.done = others;
        let Some(stone) = stone else {
            return;
        };
        let Some(stone) = self.known_mut(stone) else {
            return;
        };
        let pixels = u64::from(stone.pixels);
        let square = pixels * 4 >= across * across && pixels <= across * across * 6;
        if stone.claimed || !square || std::mem::replace(&mut stone.asked, true) {
            return;
        }
        self.open.push(Open {
            left: crossed.left as u32,
            middle: usize::midpoint(crossed.stone, crossed.light) as u32,
            light: crossed.light as u32,
            right: crossed.right as u32,
            y: y as u32,
        });
    }

    /// Shows `each` the grids that the kept stones make, with one another and
    /// with the patterns of `stones`, which no grid took. The patterns found here
    /// are given to no other look: a letter can look like one of them, and a page
    /// is full of letters. The largest are tried first, before the letters around
    /// a code. The looks that follow go on as if this one had not been made, with
    /// the same patterns and as many pixels: it has a count of its own, given
    /// back when there was something to look at.
    pub(super) fn shown_open(
        &mut self,
        stones: &[Stone],
        each: impl FnMut(&Grid) -> bool,
    ) -> Option<Work<'b>> {
        let open = std::mem::take(&mut self.open);
        let luma = self.image.luma?;
        if open.is_empty() || self.work.is_past() {
            return None;
        }
        let pixels = self.image.black.len() as u64;
        let own = Work {
            done: std::mem::take(&mut self.asked),
            most: WORK_AN_OPEN_PIXEL.saturating_mul(pixels),
            ..Work::of(0, self.work.ends)
        };
        let others = std::mem::replace(&mut self.work, own);
        let mut darkest = u8::MAX;
        let mut patterns = stones.to_vec();
        for at in open {
            if self.work.is_past() {
                break;
            }
            if let Some((stone, dark)) = self.open_stone(&at) {
                darkest = darkest.min(dark);
                patterns.push(stone);
            }
        }
        if darkest < u8::MAX && patterns.len() > 2 {
            patterns.sort_by_key(|stone| Reverse(spread(stone)));
            self.work.add(pixels);
            let black = self.image.inked(luma, darkest);
            let mut inked = Search::of(self.image, self.work.ends);
            inked.image.black = &black;
            inked.work = self.work;
            inked.shown_together(patterns, each);
            let Work { done, cut, .. } = inked.work;
            (self.work.done, self.work.cut) = (done, cut);
        }
        Some(std::mem::replace(&mut self.work, others))
    }

    /// Shows `each` the grids that `patterns` make, without those of what reads,
    /// until none of the grids they still make does.
    fn shown_together(&mut self, mut patterns: Vec<Stone>, mut each: impl FnMut(&Grid) -> bool) {
        let mut goes_on = true;
        while std::mem::take(&mut goes_on) {
            let groups = self.groups(&patterns);
            self.work.release();
            for group in groups {
                if self.work.is_cut() {
                    return;
                }
                let Some(grid) = self.grid(&group) else {
                    continue;
                };
                let grid = Grid { open: true, ..grid };
                let took = charge(grid.modules.size(), self.image.height);
                self.work.add(took);
                if each(&grid) {
                    self.work.give_back(took);
                    let read = group.map(|stone| place(&stone));
                    patterns.retain(|stone| !read.contains(&place(stone)));
                    goes_on = true;
                }
            }
        }
    }

    /// The finder pattern of a stone, by its light ring: one region closed
    /// around it, whose square laid out by a module on each side is a
    /// pattern, module by module.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap,
        reason = "positions in an image of the engines' size"
    )]
    fn open_stone(&mut self, at: &Open) -> Option<(Stone, u8)> {
        // the ring of a pattern that stands alone is that pattern's
        for ring in [at.left, at.right] {
            let ring = self.region(ring as usize, at.y as usize)?;
            if self.known(ring)?.claimed {
                return None;
            }
        }

        let (dark, level, light_at) = self.level(at)?;
        let runs = self.light_ring(at, light_at, level)?;
        let light: f64 = runs
            .iter()
            .map(|run| f64::from(run.right - run.left + 1))
            .sum();
        let from = Point {
            x: light_at as i32,
            y: at.y as i32,
        };
        let sides = sides(corners(from, &runs), &runs)?;
        // the stone is a region of its own, or in the dark one with the ring
        // around it, and then it is what the light holds. Blur and the
        // threshold take from it what they give to that light: it is as much
        // smaller as the light around it is wider
        let within = area(sides);
        let stone = self.region(at.middle as usize, at.y as usize)?;
        let stone = f64::from(self.known(stone)?.pixels).min(within - light);
        if light < stone || light > stone * 4.0 {
            return None;
        }
        let of_light = within.sqrt();
        let module = (of_light + stone.sqrt()) / 8.0;
        let more = (of_light / module - 5.0) / 2.0;
        let inner = Perspective::laid_on(sides, 5.0 + 2.0 * more)?;
        let (image, mut wrong) = (self.image, 0);
        for v in -1..6_i32 {
            for u in -1..6_i32 {
                let place = inner.map(f64::from(u) + 0.5 + more, f64::from(v) + 0.5 + more)?;
                let ring = (u - 2).abs().max((v - 2).abs());
                let dark = usize::try_from(place.x)
                    .ok()
                    .zip(usize::try_from(place.y).ok())
                    .is_some_and(|(x, y)| {
                        x < self.image.width
                            && y < self.image.height
                            && !image.is_light(x, y, level)
                    });
                wrong += usize::from(dark != (ring != 2));
            }
        }
        if wrong > WRONG {
            return None;
        }
        let outer = [(-1.0, -1.0), (6.0, -1.0), (6.0, 6.0), (-1.0, 6.0)];
        let mut corners = [Point::default(); 4];
        for (corner, (u, v)) in corners.iter_mut().zip(outer) {
            *corner = inner.map(u + more, v + more)?;
        }
        let place = Perspective::onto(&corners, 7.0)?;
        let center = place.map(3.5, 3.5)?;
        let stone = Stone {
            corners,
            center,
            place,
        };
        Some((stone, dark))
    }

    /// How dark the stone is, the gray halfway from it to the light ring where
    /// a row crosses them, past which a pixel is light, and the first of the
    /// lightest pixels of that ring. The threshold of the whole image holds
    /// a pixel to what is around it, and an even ground, black as it is, to
    /// itself: there it says that all is light.
    fn level(&self, at: &Open) -> Option<(u8, u8, usize)> {
        let row = self.image.luma?.get(at.y as usize * self.image.width..)?;
        let stone = 2 * at.middle - at.light;
        let dark = row.get(stone as usize..at.light as usize)?.iter().min()?;
        let ring = row.get(at.light as usize..at.right as usize)?;
        let light = ring.iter().max()?;
        let first = at.light as usize + ring.iter().position(|pixel| pixel == light)?;
        let level = dark.midpoint(*light);
        (light > dark).then(|| (dark.midpoint(level), level, first))
    }

    /// The runs of the light region that holds the pixel `first` of the row of
    /// `at`, lighter than `level`, as long as it stays off the edges of the
    /// image and within twice the width of that stone from its middle: six
    /// modules, where the ring ends 3.6 modules away, a corner of it turned to
    /// the row. The light beside a stone goes less far on that row
    /// ([`crossed`]).
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap,
        reason = "positions in an image of the engines' size"
    )]
    fn light_ring(&mut self, at: &Open, first: usize, level: u8) -> Option<Vec<Run>> {
        let (image, middle) = (self.image, (at.middle as usize, at.y as usize));
        let (width, height) = (image.width, image.height);
        let reach = 4 * (at.light - at.middle) as usize;
        let (left, top) = (
            middle.0.saturating_sub(reach),
            middle.1.saturating_sub(reach),
        );
        let (right, bottom) = (
            (middle.0 + reach).min(width - 1),
            (middle.1 + reach).min(height - 1),
        );
        let across = right - left + 1;
        let mut seen = vec![false; across * (bottom - top + 1)];
        let mut runs = Vec::new();
        let mut waiting = vec![(first, at.y as usize)];
        while let Some((x, y)) = waiting.pop() {
            let mine = |seen: &[bool], x: usize, y: usize| {
                image.is_light(x, y, level) && !seen[(y - top) * across + x - left]
            };
            if !mine(&seen, x, y) {
                continue;
            }
            let (mut from, mut to) = (x, x);
            while from > left && image.is_light(from - 1, y, level) {
                from -= 1;
            }
            while to < right && image.is_light(to + 1, y, level) {
                to += 1;
            }
            self.work.add((to - from + 1) as u64);
            if from == left || to == right || y == top || y == bottom {
                return None;
            }
            seen[(y - top) * across + from - left..=(y - top) * across + to - left].fill(true);
            runs.push(Run {
                left: from as i32,
                right: to as i32,
                y: y as i32,
            });
            for y in [y - 1, y + 1] {
                let mut touching = false;
                for x in from..=to {
                    let touches = mine(&seen, x, y);
                    if touches && !touching {
                        waiting.push((x, y));
                    }
                    touching = touches;
                }
            }
        }
        Some(runs)
    }
}

/// The four corners of the region of `runs`, as [`Search::stone`] takes those
/// of a ring: the farthest point from the pixel `from` of it, then the
/// farthest ones along the line between them and across it.
fn corners(from: Point, runs: &[Run]) -> [Point; 4] {
    let ends = || {
        runs.iter()
            .flat_map(|run| [run.left, run.right].map(|x| Point { x, y: run.y }))
    };
    let (mut far, mut corner) = (-1_i64, from);
    for at in ends() {
        let (dx, dy) = (i64::from(at.x - from.x), i64::from(at.y - from.y));
        let distance = dx * dx + dy * dy;
        if distance > far {
            (far, corner) = (distance, at);
        }
    }
    let line = (i64::from(corner.x - from.x), i64::from(corner.y - from.y));
    let scores = |at: Point| {
        let (x, y) = (i64::from(at.x), i64::from(at.y));
        let along = x * line.0 + y * line.1;
        let across = -x * line.1 + y * line.0;
        [along, across, -along, -across]
    };
    let (mut best, mut corners) = (scores(from), [from; 4]);
    for at in ends() {
        for (k, score) in scores(at).into_iter().enumerate() {
            if score > best[k] {
                (best[k], corners[k]) = (score, at);
            }
        }
    }
    corners
}

/// The middle of a pattern, which tells it from the others.
fn place(stone: &Stone) -> (i32, i32) {
    (stone.center.x, stone.center.y)
}

/// Twice the pixels between the corners of a pattern.
fn spread(stone: &Stone) -> i64 {
    let [first, beside, last, below] = stone.corners;
    let way = |from: Point, to: Point| {
        (
            i64::from(to.x) - i64::from(from.x),
            i64::from(to.y) - i64::from(from.y),
        )
    };
    let (one, other) = (way(first, last), way(beside, below));
    (one.0 * other.1 - one.1 * other.0).abs()
}

/// The area of a shape with these corners in order.
fn area(corners: [[f64; 2]; 4]) -> f64 {
    let [[x0, y0], [x1, y1], [x2, y2], [x3, y3]] = corners;
    ((x2 - x0) * (y3 - y1) - (x3 - x1) * (y2 - y0)) / 2.0
}

/// The first and the last pixel of a shape on each line of an image that it
/// crosses, a row or a column.
struct Lines {
    /// The first of those lines.
    from: i32,
    ends: Vec<(i32, i32)>,
}

impl Lines {
    /// Of a shape that lies on the lines from `from` to `to`.
    fn over((from, to): (i32, i32)) -> Self {
        let lines = usize::try_from(to - from + 1).unwrap_or(0);
        Self {
            from,
            ends: vec![(i32::MAX, i32::MIN); lines],
        }
    }

    /// Adds the pixels from `first` to `last` of a line.
    fn add(&mut self, line: i32, first: i32, last: i32) {
        let at = usize::try_from(line - self.from).ok();
        if let Some(ends) = at.and_then(|at| self.ends.get_mut(at)) {
            *ends = (ends.0.min(first), ends.1.max(last));
        }
    }

    fn of(&self, line: i32) -> Option<(i32, i32)> {
        let at = usize::try_from(line - self.from).ok()?;
        let ends = self.ends.get(at).copied();
        ends.filter(|(first, last)| first <= last)
    }
}

/// The corners of the light region of `runs` to a part of a pixel, from the
/// pixels at its four: where the lines along its sides cross, each laid on
/// the pixels that end the light there, those near a corner left out.
fn sides(rough: [Point; 4], runs: &[Run]) -> Option<[[f64; 2]; 4]> {
    let first = runs.first()?;
    let (mut across, mut down) = ((first.left, first.right), (first.y, first.y));
    for run in runs {
        across = (across.0.min(run.left), across.1.max(run.right));
        down = (down.0.min(run.y), down.1.max(run.y));
    }
    let (mut rows, mut columns) = (Lines::over(down), Lines::over(across));
    for run in runs {
        rows.add(run.y, run.left, run.right);
        for x in run.left..=run.right {
            columns.add(x, run.y, run.y);
        }
    }
    let mut lines = [[0.0; 3]; 4];
    for (k, line) in lines.iter_mut().enumerate() {
        let (from, to) = (rough[k], rough[(k + 1) % 4]);
        let (dx, dy) = (to.x - from.x, to.y - from.y);
        let flat = dx.abs() > dy.abs();
        // the light lies to the right of its sides, as they follow each other
        let (ends, start, end, first) = if flat {
            (&columns, from.x, to.x, dx > 0)
        } else {
            (&rows, from.y, to.y, dy < 0)
        };
        let margin = (end - start).abs() / 6;
        let (low, high) = (start.min(end) + margin, start.max(end) - margin);
        let mut sums = [0.0; 5];
        for at in low..=high {
            let Some((one, other)) = ends.of(at) else {
                continue;
            };
            let edge = if first {
                f64::from(one) - 0.5
            } else {
                f64::from(other) + 0.5
            };
            let at = f64::from(at - low);
            for (sum, more) in sums.iter_mut().zip([1.0, at, edge, at * at, at * edge]) {
                *sum += more;
            }
        }
        let [n, x, y, xx, xy] = sums;
        let over = n * xx - x * x;
        if over <= 0.0 {
            return None;
        }
        let slope = (n * xy - x * y) / over;
        let level = (y - slope * x) / n - slope * f64::from(low);
        *line = if flat {
            [slope, -1.0, level]
        } else {
            [-1.0, slope, level]
        };
    }
    let mut corners = [[0.0; 2]; 4];
    for (k, corner) in corners.iter_mut().enumerate() {
        let (one, other) = (lines[(k + 3) % 4], lines[k]);
        let over = one[0] * other[1] - one[1] * other[0];
        if over.abs() < 0.1 {
            return None;
        }
        *corner = [
            (one[1] * other[2] - one[2] * other[1]) / over,
            (one[2] * other[0] - one[0] * other[2]) / over,
        ];
    }
    Some(corners)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::super::{Bitmap, Search, WORK_A_QUESTION};
    use super::{WORK_AN_OPEN_PIXEL, crossed};
    use crate::engine::Ends;

    #[test]
    fn a_row_crosses_a_stone_with_a_module_of_light_on_both_sides() {
        for (lengths, is_crossed) in [
            ([10, 10, 30, 10, 10], true),
            // the ground goes on, on both sides
            ([400, 10, 30, 10, 900], true),
            // a quarter of a module of dark is enough, less is not
            ([3, 10, 30, 10, 400], true),
            ([2, 10, 30, 10, 400], false),
            ([400, 10, 30, 10, 2], false),
            // three quarters of a module more or less
            ([400, 17, 30, 10, 400], true),
            ([400, 24, 30, 10, 400], false),
            ([400, 10, 30, 1, 400], false),
            ([400, 10, 38, 10, 400], true),
            ([400, 10, 80, 10, 400], false),
            ([400, 10, 8, 10, 400], false),
            ([1, 0, 1, 0, 1], false),
        ] {
            assert_eq!(crossed(lengths), is_crossed, "{lengths:?}");
        }
    }

    /// Light rings of one pixel a module on black, eight pixels apart, in rows:
    /// their stones are all looked at, and make no grid.
    fn page_of_rings(side: usize) -> Vec<u8> {
        (0..side * side)
            .map(|at| {
                let from = |at: usize| (at % 8).abs_diff(3);
                let from = from(at % side).max(from(at / side));
                if from == 2 { 255 } else { 0 }
            })
            .collect()
    }

    #[test]
    fn a_page_of_light_rings_ends_at_its_share() {
        let side = 480;
        let luma = page_of_rings(side);
        let black: Vec<bool> = luma.iter().map(|&pixel| pixel == 0).collect();
        let mut search = Search::of(Bitmap::new(side, &black).with(&luma), Ends::NEVER);
        assert!(search.finder_patterns().is_empty());
        assert_eq!(search.open.len(), 60 * 60);
        let (before, most) = (search.work.done, search.work.most);
        let mut own = search.shown_open(&[], |_| false).unwrap();
        assert_eq!(own.most, WORK_AN_OPEN_PIXEL * (side * side) as u64);
        assert!(own.is_past() && !own.cut, "{} of {}", own.done, own.most);
        // what comes after has as much as without it, and is asked for its time
        // as then
        assert_eq!((search.work.done, search.work.most), (before, most));
        assert!(search.work.next <= before + WORK_A_QUESTION);
    }

    /// How far a light ring is looked for is said by the width of the stone on
    /// its row, and the light beside it is never farther: here one column of it,
    /// high, at the far end of a stone low for its width.
    #[test]
    fn the_light_beside_a_low_stone_is_in_the_window() {
        let side = 220;
        let mut luma = vec![10_u8; side * side];
        for (rows, columns, gray) in [
            (90..110, 60..160, 120),
            (94..106, 80..125, 10),
            (40..160, 159..160, 255),
        ] {
            for y in rows {
                luma[y * side..][columns.clone()].fill(gray);
            }
        }
        let black: Vec<bool> = luma.iter().map(|&pixel| pixel < 100).collect();
        let mut search = Search::of(Bitmap::new(side, &black).with(&luma), Ends::NEVER);
        assert!(search.finder_patterns().is_empty());
        let [open] = &search.open[..] else { panic!() };
        assert_eq!((open.middle, open.light, open.right), (102, 125, 160));
        let open = search.open.pop().unwrap();
        assert_eq!(search.level(&open).unwrap().2, 159);
        assert!(search.open_stone(&open).is_none());
    }

    /// Light where `light` says so of a module, four pixels each, black elsewhere.
    fn drawn(side: usize, light: impl Fn(usize, usize) -> bool) -> (Vec<u8>, Vec<bool>) {
        let luma: Vec<u8> = (0..side * side)
            .map(|at| {
                let is_light = light(at % side / 4, at / side / 4);
                if is_light { 200 } else { 30 }
            })
            .collect();
        let black = luma.iter().map(|&pixel| pixel < 100).collect();
        (luma, black)
    }

    /// The light ring around the module at (4, 4).
    fn is_ring(x: usize, y: usize) -> bool {
        x.abs_diff(4).max(y.abs_diff(4)) == 2
    }

    /// The look needs the grays of the image: the probes of the score, which
    /// are given none, count what they counted without it.
    #[test]
    fn a_stone_is_kept_and_placed_where_the_grays_are_known() {
        let side = 40;
        let (luma, black) = drawn(side, is_ring);
        let mut search = Search::of(Bitmap::new(side, &black), Ends::NEVER);
        assert!(search.finder_patterns().is_empty());
        assert!(search.open.is_empty());

        let mut search = Search::of(Bitmap::new(side, &black).with(&luma), Ends::NEVER);
        assert!(search.finder_patterns().is_empty());
        let [open] = &search.open[..] else { panic!() };
        assert_eq!((open.left, open.light, open.right), (0, 24, 28));
        let open = search.open.pop().unwrap();
        let (stone, dark) = search.open_stone(&open).unwrap();
        assert_eq!(
            stone.corners.map(|at| (at.x, at.y)),
            [(4, 32), (4, 4), (32, 4), (32, 32)]
        );
        assert_eq!((stone.center.x, stone.center.y), (18, 18));
        assert_eq!(dark, 72);
    }

    /// Four of the 49 modules may be of the wrong color, as those of a ring
    /// with round corners, and not five.
    #[test]
    fn a_pattern_with_five_wrong_modules_is_none() {
        let side = 40;
        let corners = [(1, 1), (7, 1), (7, 7), (1, 7)];
        for wrong in 0..=4 {
            for hollow in [false, true] {
                let (luma, black) = drawn(side, |x, y| {
                    is_ring(x, y)
                        || corners[..wrong].contains(&(x, y))
                        || hollow && (x, y) == (4, 4)
                });
                let mut search = Search::of(Bitmap::new(side, &black).with(&luma), Ends::NEVER);
                assert!(search.finder_patterns().is_empty());
                let open = search.open.pop().unwrap();
                let is_pattern = search.open_stone(&open).is_some();
                let of_all = wrong + usize::from(hollow);
                assert_eq!(is_pattern, of_all <= 4, "{of_all}");
            }
        }
    }
}
