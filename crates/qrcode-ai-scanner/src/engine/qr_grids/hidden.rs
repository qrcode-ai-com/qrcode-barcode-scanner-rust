//! A code with one of its three finder patterns out of sight: under a finger
//! or a sticker, torn off, melted into a dark edge. The two others say where
//! it stands, up to the four ways a code can hold two patterns.
//!
//! The last thing a scan looks for, and only among the patterns that no read
//! holds: the grid of three patterns, and every reader, came first. A
//! grid laid here rests on two patterns and a guess, so it is held to more
//! than a grid of three: its two timing patterns must stand where it puts
//! them ([`Search::beats`]), and it is read by the marks that the pattern out
//! of sight leaves whole ([`Hidden::format_copy`]).

use std::array::from_fn;

use super::{
    ALIGNED, Bitmap, Ends, Grid, Perspective, Point, Search, Stone, WORK_A_PAIR, WORK_A_POINT,
    WORK_A_TRY, WORK_ANYWAY, Work, charge, size_of,
};
use crate::matrix::version_db::alignment_centers;

/// The patterns tried two by two, the largest of those no read holds: what a
/// picture is taken of is large in it, and the pairs of a page follow the
/// square of its patterns. These make 28 pairs, whatever the page.
const PATTERNS_TRIED: usize = 8;

/// Pixels the look may take in an image, counted as the search of three
/// patterns counts its own ([`super::WORK_A_PIXEL`]): some ten grids of a
/// small code settled, one of the largest. It tries as many patterns in a
/// large image as in a small one, and so has one bound for all.
const WORK_HIDDEN: u64 = 1 << 22;

/// What [`laid`] counts for with each place it is given: a hundred products
/// for its sums, and its share of their solution.
const WORK_A_PLACE: u64 = 128;

/// How much smaller than the other a pattern of a pair may be, side by side.
const UNLIKE: f64 = 1.5;

/// The share of its modules a timing pattern may hold in the wrong color, one
/// in so many: while a guess is only tried, and once its grid is settled.
const BEATS_TRIED: usize = 4;
const BEATS_SETTLED: usize = 7;

/// The perspective expected between two sides of a code, and how far from its
/// place the corner of a pattern may be, in pixels ([`laid`]).
const LEANS: f64 = 0.1;
const OFF: f64 = 0.7;

/// A place or a way, in pixels of the image or in modules of a grid.
type At = (f64, f64);

fn at(point: Point) -> At {
    (f64::from(point.x), f64::from(point.y))
}

fn less(one: At, other: At) -> At {
    (one.0 - other.0, one.1 - other.1)
}

fn cross(one: At, other: At) -> f64 {
    one.0 * other.1 - one.1 * other.0
}

/// The finder pattern of a grid that is out of sight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::engine) enum Hidden {
    /// The one at the corner, between the two others.
    First,
    Beside,
    Below,
}

impl Hidden {
    /// The copy of the format information that this pattern leaves whole:
    /// the first lies around the first pattern, the second beside the two
    /// others.
    pub(in crate::engine) fn format_copy(self) -> usize {
        usize::from(self == Self::First)
    }
}

/// A pattern seen, one way round: its corners from the one that is its first
/// in the grid.
#[derive(Clone, Copy)]
struct Seen {
    corners: [At; 4],
    middle: At,
}

impl Seen {
    fn of(stone: &Stone, turns: usize) -> Self {
        let mut corners = stone.corners.map(at);
        corners.rotate_left(turns);
        Self {
            corners,
            middle: at(stone.center),
        }
    }

    /// The ways along a row and down a column, a module each.
    fn steps(&self) -> (At, At) {
        let [first, beside, last, below] = self.corners;
        let mean = |one: At, other: At| ((one.0 + other.0) / 14.0, (one.1 + other.1) / 14.0);
        (
            mean(less(beside, first), less(last, below)),
            mean(less(below, first), less(last, beside)),
        )
    }

    /// The pixel in the corner of its ring that looks along the row by `along`
    /// and down the column by `down`, each one or minus one: where a timing
    /// pattern starts.
    #[expect(clippy::cast_possible_truncation, reason = "a pixel of the image")]
    fn inner(&self, along: f64, down: f64) -> Point {
        let (row, column) = self.steps();
        let on = |middle: f64, row: f64, column: f64| {
            (middle + 3.0 * (along * row + down * column)).round() as i32
        };
        Point {
            x: on(self.middle.0, row.0, column.0),
            y: on(self.middle.1, row.1, column.1),
        }
    }
}

/// Two patterns as those of one grid, the third out of sight.
struct Guess {
    hidden: Hidden,
    /// The first of the two in the reading order of the grid, and the other.
    seen: [Seen; 2],
    /// How far from each other they are along a side of the grid, in modules.
    apart: f64,
}

impl Guess {
    /// The ways two patterns, the larger one first, can be two of a grid's
    /// three: four when they share a side of it, two when they face each other
    /// across it.
    fn all(one: &Stone, other: &Stone) -> impl Iterator<Item = Self> {
        // the other one turned as the first is
        let (along, _) = Seen::of(one, 0).steps();
        let like = |turns: &usize| {
            let (x, _) = Seen::of(other, *turns).steps();
            x.0 * along.0 + x.1 * along.1
        };
        let turned = (0..4)
            .max_by(|a, b| like(a).total_cmp(&like(b)))
            .unwrap_or(0);
        let (one, other) = (*one, *other);
        (0..4).filter_map(move |turns| {
            Self::turned([
                Seen::of(&one, turns),
                Seen::of(&other, (turned + turns) % 4),
            ])
        })
    }

    /// The one way that two patterns turned as they are can be two of a
    /// grid's three, if any.
    fn turned([one, other]: [Seen; 2]) -> Option<Self> {
        let ((x, y), (u, v)) = (one.steps(), other.steps());
        let larger = cross(x, y) / cross(u, v);
        if !(0.0..UNLIKE * UNLIKE).contains(&larger) {
            return None;
        }
        let (along, down) = ((x.0 + u.0, x.1 + u.1), (y.0 + v.0, y.1 + v.1));
        let way = less(other.middle, one.middle);
        let module = cross(along, down) / 2.0;
        let (right, below) = (cross(way, down) / module, cross(along, way) / module);
        let (far, near) = (right.abs().max(below.abs()), right.abs().min(below.abs()));
        // `one` is the first of the two in the order the grid is read, unless
        // swapped
        let (hidden, apart, swapped) = if near < 0.2 * far {
            let hidden = if right.abs() > below.abs() {
                Hidden::Below
            } else {
                Hidden::Beside
            };
            (hidden, far, right + below < 0.0)
        } else if near > 0.65 * far && right * below < 0.0 {
            (Hidden::First, (near * far).sqrt(), right > 0.0)
        } else {
            return None;
        };
        let seen = if swapped { [other, one] } else { [one, other] };
        Some(Self {
            hidden,
            seen,
            apart,
        })
    }

    /// The columns and the rows of the first modules of the two patterns, in
    /// a grid of `size` modules.
    fn places(&self, size: usize) -> [(usize, usize); 2] {
        let far = size - 7;
        match self.hidden {
            Hidden::First => [(far, 0), (0, far)],
            Hidden::Beside => [(0, 0), (0, far)],
            Hidden::Below => [(0, 0), (far, 0)],
        }
    }

    /// The columns and the rows of the alignment patterns of a grid of `size`
    /// modules, by the module in their middle, the nearest to the two patterns
    /// first: each says where the next is.
    fn nearest_first(&self, size: usize) -> Vec<(usize, usize)> {
        let seen = self.places(size).map(|(column, row)| (column + 3, row + 3));
        let centers = alignment_centers((size - 17) / 4);
        let last = centers.last().copied().unwrap_or(0);
        let mut patterns: Vec<(usize, usize)> = centers
            .iter()
            .flat_map(|&v| centers.iter().map(move |&u| (u, v)))
            .filter(|&at| at != (6, 6) && at != (last, 6) && at != (6, last))
            .collect();
        patterns.sort_by_key(|&(u, v)| {
            let ways = seen.map(|(x, y)| u.abs_diff(x).pow(2) + v.abs_diff(y).pow(2));
            ways.into_iter().min()
        });
        patterns
    }

    /// Whether two patterns so far apart are those of a grid of `size`
    /// modules, within a quarter.
    #[expect(clippy::cast_precision_loss, reason = "a grid of 177 modules at most")]
    fn is_of(&self, size: usize) -> bool {
        size >= 21 && (0.8..1.25).contains(&(self.apart / (size - 7) as f64))
    }

    /// The corners of the two patterns, in modules of a grid of `size` and in
    /// pixels.
    #[expect(clippy::cast_precision_loss, reason = "a grid of 177 modules at most")]
    fn corners(&self, size: usize) -> Vec<(At, At)> {
        let square = [(0.0, 0.0), (7.0, 0.0), (7.0, 7.0), (0.0, 7.0)];
        let seen = self.places(size).into_iter().zip(&self.seen);
        seen.flat_map(|((column, row), seen)| {
            let on = square.map(|(u, v)| (column as f64 + u, row as f64 + v));
            on.into_iter().zip(seen.corners)
        })
        .collect()
    }
}

/// Shows `each` the grids of `image` with a pattern out of sight, looked for
/// among `stones`, those no read holds. `each` says whether a grid reads: its
/// two patterns are then spoken for. `true` when `ends` ended the look first.
pub(in crate::engine) fn look(
    image: Bitmap<'_>,
    stones: Vec<Stone>,
    ends: Ends<'_>,
    each: impl FnMut(&Grid, Hidden) -> bool,
) -> bool {
    let mut search = Search::of(image, ends);
    // what every image needs is done: this look asks the clock from its start
    search.work = Work {
        done: WORK_ANYWAY + 1,
        most: WORK_ANYWAY + WORK_HIDDEN,
        ..search.work
    };
    search.look(stones, each);
    search.work.cut
}

impl Search<'_> {
    /// [`look`]: every two of the largest `stones`, until the work is done.
    fn look(&mut self, mut stones: Vec<Stone>, mut each: impl FnMut(&Grid, Hidden) -> bool) {
        let size = |stone: &Stone| {
            let (along, down) = Seen::of(stone, 0).steps();
            cross(along, down)
        };
        stones.sort_by(|one, other| size(other).total_cmp(&size(one)));
        stones.truncate(PATTERNS_TRIED);
        let mut held = Vec::new();
        for other in 1..stones.len() {
            for one in 0..other {
                let pair = [stones[one].center, stones[other].center];
                if pair.iter().any(|stone| held.contains(stone)) {
                    continue;
                }
                self.work.add(WORK_A_PAIR);
                for guess in Guess::all(&stones[one], &stones[other]) {
                    if self.work.is_past() {
                        return;
                    }
                    let grid = self.laid(&guess);
                    if grid.is_some_and(|grid| each(&grid, guess.hidden)) {
                        held.extend(pair);
                        break;
                    }
                }
            }
        }
    }

    /// The grid of two patterns, settled, when its timing patterns stand
    /// where it puts them.
    fn laid(&mut self, guess: &Guess) -> Option<Grid> {
        self.work.add(WORK_A_TRY);
        let (size, place) = match guess.hidden {
            Hidden::First => self.size_across(guess)?,
            Hidden::Beside | Hidden::Below => self.size_along(guess)?,
        };
        let place = self.aligned(guess, size, place);
        self.work.add(WORK_A_POINT * 4 * size as u64);
        if !self.beats(&place, size, BEATS_TRIED) {
            return None;
        }
        self.work.add(charge(size, self.image.height));
        let place = self.settled(place, size, Some(guess.hidden));
        if !self.beats(&place, size, BEATS_SETTLED) {
            return None;
        }
        self.sampled(&place, size)
    }

    /// The size of the grid of two patterns that share a side, and where it
    /// lies by them: what the light changes count from one to the other, when
    /// that timing pattern stands where the grid puts it.
    fn size_along(&mut self, guess: &Guess) -> Option<(usize, Perspective)> {
        let [one, other] = &guess.seen;
        let ends = match guess.hidden {
            Hidden::Below => [one.inner(1.0, 1.0), other.inner(-1.0, 1.0)],
            _ => [one.inner(1.0, 1.0), other.inner(1.0, -1.0)],
        };
        let size = size_of(self.changes(ends[0], ends[1]));
        if !guess.is_of(size) {
            return None;
        }
        let place = self.laid_on(&guess.corners(size))?;
        let row = usize::from(guess.hidden == Hidden::Beside);
        let wrong = self.off_beat(&place, size, 7..size - 7)[row];
        (wrong * BEATS_TRIED <= size - 14).then_some((size, place))
    }

    /// The size of the grid of two patterns that face each other across it,
    /// and where it lies by them: the one whose timing patterns stand best
    /// where it puts them, by the half of each that leads to a pattern seen.
    fn size_across(&mut self, guess: &Guess) -> Option<(usize, Perspective)> {
        let sizes = (21..=177).step_by(4).filter(|&size| guess.is_of(size));
        let tried = sizes.filter_map(|size| {
            self.work.add(WORK_A_POINT * 2 * size as u64);
            let place = self.laid_on(&guess.corners(size))?;
            let half = size / 2..size - 7;
            let [row, column] = self.off_beat(&place, size, half.clone());
            // of a hundred, whatever the size
            let wrong = 50 * (row + column) / half.len();
            Some((wrong, size, place))
        });
        // the smallest of those that stand as well
        let (wrong, size, place) = tried.min_by_key(|&(wrong, ..)| wrong)?;
        (wrong * BEATS_TRIED <= 100).then_some((size, place))
    }

    /// `place` laid again on the alignment patterns found where it puts them
    /// ([`Guess::nearest_first`]).
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap,
        clippy::cast_precision_loss,
        reason = "a module of 177 at most"
    )]
    fn aligned(&mut self, guess: &Guess, size: usize, mut place: Perspective) -> Perspective {
        let mut known = guess.corners(size);
        for (u, v) in guess.nearest_first(size) {
            let middle = (u as f64 + 0.5, v as f64 + 0.5);
            let (Some(near), Some(module)) = (
                place.map(middle.0, middle.1),
                place.pixels(middle.0, middle.1),
            ) else {
                continue;
            };
            let found = self.alignment_pattern(near, module, |search, at| {
                let on = search.middle_of(at)?;
                known.push((middle, on));
                let place = search.laid_on(&known);
                search.work.add(WORK_A_POINT * 9 * 25);
                let lies = place
                    .is_some_and(|place| search.alignment(&place, u as i32, v as i32) > ALIGNED);
                if !lies {
                    known.pop();
                }
                place.filter(|_| lies)
            });
            place = found.unwrap_or(place);
        }
        place
    }

    /// The middle of the region of the black pixel `at`.
    fn middle_of(&mut self, at: Point) -> Option<At> {
        let (x, y) = (usize::try_from(at.x).ok()?, usize::try_from(at.y).ok()?);
        let (mut least, mut most) = (at, at);
        self.flood(x, y, |run| {
            least = Point {
                x: least.x.min(run.left),
                y: least.y.min(run.y),
            };
            most = Point {
                x: most.x.max(run.right),
                y: most.y.max(run.y),
            };
        })?;
        let mean = |one: i32, other: i32| f64::midpoint(f64::from(one), f64::from(other));
        Some((mean(least.x, most.x), mean(least.y, most.y)))
    }

    /// [`laid`], counted.
    fn laid_on(&mut self, known: &[(At, At)]) -> Option<Perspective> {
        self.work.add(WORK_A_PLACE * known.len() as u64);
        laid(known)
    }

    /// Whether both timing patterns of a grid of `size` modules stand at
    /// `place`, one module in `share` of the wrong color at most in each.
    fn beats(&self, place: &Perspective, size: usize, share: usize) -> bool {
        let wrong = self.off_beat(place, size, 7..size - 7);
        wrong.iter().all(|wrong| wrong * share <= size - 14)
    }

    /// The modules of the wrong color among `those` of the timing pattern of
    /// row 6, and of that of column 6.
    #[expect(clippy::cast_precision_loss, reason = "a module of 177 at most")]
    fn off_beat(
        &self,
        place: &Perspective,
        size: usize,
        those: std::ops::Range<usize>,
    ) -> [usize; 2] {
        debug_assert!(those.end <= size);
        let off = |u: f64, v: f64, dark: bool| {
            place
                .map(u, v)
                .is_none_or(|at| !self.image.holds(at) || self.image.nearest(at) != dark)
        };
        let mut wrong = [0, 0];
        for module in those {
            let (on, dark) = (module as f64 + 0.5, module % 2 == 0);
            wrong[0] += usize::from(off(on, 6.5, dark));
            wrong[1] += usize::from(off(6.5, on, dark));
        }
        wrong
    }
}

/// The perspective nearest to laying places of a grid on places of the
/// image, given each: by least squares, and with no more lean than they ask
/// for. Two patterns say well where a grid is along the line between them,
/// and poorly how it leans across it.
#[expect(clippy::many_single_char_names, reason = "the terms of a perspective")]
fn laid(known: &[(At, At)]) -> Option<Perspective> {
    let (first, last) = (known.first()?.1, known.last()?.1);
    // both sides are brought to about one, and back
    let grid = known
        .iter()
        .map(|(at, _)| at.0.max(at.1))
        .fold(1.0, f64::max);
    let spread = less(first, last);
    let image = spread.0.hypot(spread.1).max(1.0);
    let lean = OFF / (LEANS * image);
    let mut rows = vec![
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, lean, 0.0, 0.0],
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, lean, 0.0],
    ];
    for &((u, v), at) in known {
        let (x, y) = less(at, first);
        let (u, v, x, y) = (u / grid, v / grid, x / image, y / image);
        rows.push([u, v, 1.0, 0.0, 0.0, 0.0, -u * x, -v * x, x]);
        rows.push([0.0, 0.0, 0.0, u, v, 1.0, -u * y, -v * y, y]);
    }
    let sum = |one: usize, other: usize| rows.iter().map(|row| row[one] * row[other]).sum();
    let sums: [[f64; 9]; 8] = from_fn(|one| from_fn(|other| sum(one, other)));
    let [a, b, c, d, e, f, g, h] = solved(sums)?;
    let (x0, y0) = first;
    Some(Perspective([
        (x0 * g + image * a) / grid,
        (x0 * h + image * b) / grid,
        x0 + image * c,
        (y0 * g + image * d) / grid,
        (y0 * h + image * e) / grid,
        y0 + image * f,
        g / grid,
        h / grid,
    ]))
}

/// What solves as many equations as each has terms, with their sum after them
/// (Gauss, no row exchanged: these are sums of squares).
pub(in crate::engine) fn solved<const TERMS: usize, const ROW: usize>(
    mut rows: [[f64; ROW]; TERMS],
) -> Option<[f64; TERMS]> {
    for step in 0..TERMS {
        let pivot = rows[step];
        if pivot[step].abs() < f64::EPSILON {
            return None;
        }
        for (at, row) in rows.iter_mut().enumerate() {
            if at != step {
                let times = row[step] / pivot[step];
                for (term, other) in row.iter_mut().zip(pivot) {
                    *term -= times * other;
                }
            }
        }
    }
    let mut on = 0;
    Some(rows.map(|row| {
        on += 1;
        row[TERMS] / row[on - 1]
    }))
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]

    use std::cell::Cell;

    use super::super::super::qr_grid_engine;
    use super::{
        At, Bitmap, Ends, Grid, Guess, Hidden, Search, Seen, Stone, WORK_HIDDEN, charge, laid,
    };

    /// The modules a side of a square page, and those that are black.
    type Modules = (usize, Vec<bool>);

    /// A code of `version` on a page with four light modules around it, the
    /// pattern `hidden` left white.
    fn code(version: i16, hidden: Hidden) -> Modules {
        let version = qrcode::Version::Normal(version);
        let code = qrcode::QrCode::with_version(b"hidden", version, qrcode::EcLevel::H).unwrap();
        let (size, colors) = (code.width(), code.to_colors());
        let (row, column) = match hidden {
            Hidden::First => (0, 0),
            Hidden::Beside => (0, size - 7),
            Hidden::Below => (size - 7, 0),
        };
        let covered =
            |y: usize, x: usize| (row..row + 7).contains(&y) && (column..column + 7).contains(&x);
        let across = size + 8;
        let mut black = vec![false; across * across];
        for (at, color) in colors.iter().enumerate() {
            let (y, x) = (at / size, at % size);
            black[(y + 4) * across + x + 4] = *color == qrcode::Color::Dark && !covered(y, x);
        }
        (across, black)
    }

    /// `many` rows of as many finder patterns, each at the side of the next
    /// as in a grid of `size` modules, a timing pattern on both sides between
    /// them.
    fn patterns(many: usize, size: usize) -> Modules {
        let step = size - 7;
        let across = step * (many - 1) + 15;
        let dark = |y: usize, x: usize| {
            let (row, column) = (y % step, x % step);
            if row < 7 && column < 7 {
                let from = row.abs_diff(3).max(column.abs_diff(3));
                from != 2
            } else {
                matches!(row, 0 | 6) && column % 2 == 0 || matches!(column, 0 | 6) && row % 2 == 0
            }
        };
        let page = across - 8;
        let black = (0..across * across).map(|at| {
            let (y, x) = (at / across, at % across);
            let inside = |v: usize| (4..4 + page).contains(&v);
            inside(y) && inside(x) && dark(y - 4, x - 4)
        });
        (across, black.collect())
    }

    /// The page with each module `scale` pixels a side.
    fn drawn((across, modules): &Modules, scale: usize) -> (usize, Vec<bool>) {
        let side = across * scale;
        let at = |at: usize| modules[at / side / scale * across + at % side / scale];
        (side, (0..side * side).map(at).collect())
    }

    /// What the look shows of a page until `ends` ends it, none of it read:
    /// the grids, what it looked at and whether it was cut.
    fn shown((side, black): &(usize, Vec<bool>), ends: Ends<'_>) -> (Vec<Shown>, bool) {
        let image = Bitmap::new(*side, black);
        let stones = Search::of(image, Ends::NEVER).finder_patterns();
        let mut grids = Vec::new();
        let cut = super::look(image, stones, ends, |grid, hidden| {
            grids.push((hidden, grid.clone()));
            false
        });
        (grids, cut)
    }

    type Shown = (Hidden, Grid);

    #[test]
    fn the_two_patterns_seen_say_where_the_third_is() {
        for hidden in [Hidden::First, Hidden::Beside, Hidden::Below] {
            for version in [1, 2, 6, 7, 14] {
                let size = 17 + 4 * version as usize;
                let (grids, cut) = shown(&drawn(&code(version, hidden), 4), Ends::NEVER);
                assert!(!cut);
                let whole = |(which, grid): &&Shown| {
                    let corners = grid.bounds.map(|at| (at.x, at.y));
                    // a module past the last one, as the grids of three
                    let (from, to) = (4 * 4, (5 + 17 + 4 * i32::from(version)) * 4);
                    let near = |one: i32, other: i32| one.abs_diff(other) <= 3;
                    let square = [(from, from), (to, from), (to, to), (from, to)];
                    let at_place = |(one, other): (&(i32, i32), (i32, i32))| {
                        near(one.0, other.0) && near(one.1, other.1)
                    };
                    *which == hidden
                        && grid.modules.size() == size
                        && corners.iter().zip(square).all(at_place)
                };
                let found = grids.iter().filter(whole).count();
                assert_eq!(found, 1, "version {version} without {hidden:?}");
            }
        }
    }

    /// A search meets the corners of a pattern in an order of its own: from any
    /// of them, two patterns are those of the same grids.
    #[test]
    fn two_patterns_are_of_the_same_grids_from_any_corner() {
        for hidden in [Hidden::First, Hidden::Beside, Hidden::Below] {
            let (side, black) = drawn(&code(2, hidden), 4);
            let stones = Search::of(Bitmap::new(side, &black), Ends::NEVER).finder_patterns();
            let [one, other] = stones[..] else {
                panic!("{} patterns", stones.len());
            };
            let turned = |stone: Stone, turns: usize| {
                let mut stone = stone;
                stone.corners.rotate_left(turns);
                stone
            };
            let grids = |one: Stone, other: Stone| {
                let grids = Guess::all(&one, &other).map(|guess| {
                    let seen = guess
                        .seen
                        .map(|seen| seen.corners.map(|at| (at.0 as i32, at.1 as i32)));
                    (format!("{:?}", guess.hidden), seen)
                });
                let mut grids: Vec<_> = grids.collect();
                grids.sort();
                grids
            };
            let own = grids(one, other);
            assert_eq!(
                own.len(),
                if hidden == Hidden::First { 2 } else { 4 },
                "{hidden:?}"
            );
            for turns in 0..16 {
                let (one, other) = (turned(one, turns % 4), turned(other, turns / 4));
                assert_eq!(grids(one, other), own, "{hidden:?}, turned {turns}");
            }
        }
    }

    #[test]
    fn a_grid_that_reads_takes_its_two_patterns() {
        // four patterns, each two of them a side of a grid of 25 or its middle
        let (side, black) = drawn(&patterns(2, 25), 3);
        let image = Bitmap::new(side, &black);
        let stones = || Search::of(image, Ends::NEVER).finder_patterns();
        assert_eq!(stones().len(), 4);
        let looked = |reads: bool| {
            let mut grids = 0;
            super::look(image, stones(), Ends::NEVER, |_, _| {
                grids += 1;
                reads
            });
            grids
        };
        // two and two of them, then none is left
        assert_eq!(looked(true), 2);
        assert!(looked(false) > 2);
    }

    /// A code reads by the two patterns it shows. One of them alone says
    /// nothing, and a scan that was cancelled reads nothing more.
    #[test]
    fn a_code_reads_by_the_two_patterns_left_in_sight() {
        for hidden in [Hidden::First, Hidden::Beside, Hidden::Below] {
            let (side, black) = drawn(&code(5, hidden), 4);
            let image = Bitmap::new(side, &black);
            let looked = |stones: Vec<Stone>, ends: Ends<'_>| {
                let (found, cut) = qr_grid_engine::read_past(image, stones, ends);
                (found.into_iter().map(|read| read.raw).collect(), cut)
            };
            let stones = Search::of(image, Ends::NEVER).finder_patterns();
            assert_eq!(stones.len(), 2);
            let read: (Vec<Vec<u8>>, bool) = looked(stones.clone(), Ends::NEVER);
            assert_eq!(read, (vec![b"hidden".to_vec()], false), "{hidden:?}");
            assert_eq!(looked(stones[..1].to_vec(), Ends::NEVER), (vec![], false));
            let cancelled = Ends {
                cancelled: &|| true,
                ..Ends::NEVER
            };
            assert_eq!(looked(stones, cancelled), (vec![], true));
        }
    }

    /// The patterns of a grid of 45 modules, from the two that are seen on:
    /// those as near as each other row by row.
    #[test]
    fn the_nearest_alignment_patterns_come_first() {
        let nowhere = Seen {
            corners: [(0.0, 0.0); 4],
            middle: (0.0, 0.0),
        };
        let order = |hidden: Hidden, size: usize| {
            let guess = Guess {
                hidden,
                seen: [nowhere; 2],
                apart: 0.0,
            };
            guess.nearest_first(size)
        };
        let (near, far) = ([(22, 6), (6, 22)], (22, 22));
        for (hidden, others) in [
            (Hidden::First, [(38, 22), (22, 38), far, (38, 38)]),
            (Hidden::Beside, [(22, 38), far, (38, 38), (38, 22)]),
            (Hidden::Below, [(38, 22), far, (38, 38), (22, 38)]),
        ] {
            assert_eq!(
                order(hidden, 45),
                [&near[..], &others].concat(),
                "{hidden:?}"
            );
            assert_eq!(order(hidden, 25), [(18, 18)]);
            assert!(order(hidden, 21).is_empty(), "version 1 has none");
        }
    }

    /// The size of two patterns across a grid is the one whose two timing
    /// patterns both stand: one of them wrong all along is enough for none.
    #[test]
    fn a_size_across_is_held_to_both_timing_patterns() {
        let (across, whole) = code(2, Hidden::First);
        let size = |black: Vec<bool>| {
            let (side, black) = drawn(&(across, black), 4);
            let mut search = Search::of(Bitmap::new(side, &black), Ends::NEVER);
            let stones = search.finder_patterns();
            assert_eq!(stones.len(), 2);
            // the way round of the drawing: the one at the end of its first row
            // is the first of the two
            let guess = Guess::all(&stones[0], &stones[1])
                .find(|guess| guess.seen[0].middle.0 > guess.seen[1].middle.0)
                .unwrap();
            assert_eq!(guess.hidden, Hidden::First);
            search.size_across(&guess).map(|(size, _)| size)
        };
        assert_eq!(size(whole.clone()), Some(25));
        // the modules of row 6, or of column 6, between the two patterns
        for is_row in [true, false] {
            let mut wrong = whole.clone();
            for along in 8..17 {
                let (y, x) = if is_row { (6, along) } else { (along, 6) };
                wrong[(y + 4) * across + x + 4] ^= true;
            }
            assert_eq!(size(wrong), None, "row: {is_row}");
        }
    }

    /// Two equations that say the same thing have no one answer: none is made
    /// up. The answer of two others is theirs.
    #[test]
    fn equations_that_repeat_have_no_answer() {
        assert_eq!(super::solved([[1.0, 2.0, 5.0], [2.0, 4.0, 10.0]]), None);
        assert_eq!(super::solved([[0.0, 1.0, 5.0], [1.0, 0.0, 2.0]]), None);
        assert_eq!(
            super::solved([[2.0, 1.0, 5.0], [1.0, 1.0, 3.0]]),
            Some([2.0, 1.0])
        );
        // a pivot of one step of rounding still answers, half of one does not
        let least = f64::EPSILON;
        assert_eq!(super::solved([[least, 3.0 * least]]), Some([3.0]));
        assert_eq!(super::solved([[least / 2.0, 1.0]]), None);
    }

    #[test]
    fn two_patterns_are_of_the_sizes_a_quarter_around_how_far_apart_they_are() {
        let nowhere = Seen {
            corners: [(0.0, 0.0); 4],
            middle: (0.0, 0.0),
        };
        let sizes = |apart: f64| {
            let guess = Guess {
                hidden: Hidden::Beside,
                seen: [nowhere; 2],
                apart,
            };
            let sizes = (17..=177).step_by(4).filter(|&size| guess.is_of(size));
            sizes.collect::<Vec<_>>()
        };
        assert_eq!(sizes(18.0), [25, 29]);
        assert_eq!(sizes(38.0), [41, 45, 49, 53]);
        assert_eq!(sizes(10.0), Vec::<usize>::new());
    }

    /// The size of two patterns beside each other is what the timing pattern
    /// between them counts, when its modules stand where that size puts them:
    /// one that is stretched counts the same, and does not.
    #[test]
    fn a_size_along_is_held_to_the_places_of_its_timing_pattern() {
        let (across, whole) = drawn(&code(2, Hidden::Beside), 8);
        let size = |most: f64| {
            let mut black = whole.clone();
            // column 6 from row 7 to row 18, pulled down by `most` modules in
            // its middle
            for y in 11 * 8..22 * 8 {
                let row = (y as f64 + 0.5) / 8.0 - 4.0;
                let pulled = row + most * ((row - 7.0) / 11.0 * std::f64::consts::PI).sin();
                black[y * across + 10 * 8..y * across + 11 * 8]
                    .fill((pulled as usize).is_multiple_of(2));
            }
            let mut search = Search::of(Bitmap::new(across, &black), Ends::NEVER);
            let stones = search.finder_patterns();
            assert_eq!(stones.len(), 2);
            let guess = Guess::all(&stones[0], &stones[1])
                .find(|guess| {
                    let [one, other] = &guess.seen;
                    guess.hidden == Hidden::Beside && one.middle.1 < other.middle.1
                })
                .unwrap();
            search.size_along(&guess).map(|(size, _)| size)
        };
        assert_eq!(size(0.0), Some(25));
        assert_eq!(size(0.4), Some(25));
        assert_eq!(size(1.0), None);
    }

    /// What a look takes is counted in the pixels that its bound is given in
    /// (spec/07 property 10): the laying of a grid on its places, and the
    /// looks at its alignment pattern among them.
    #[test]
    fn what_a_look_takes_is_counted() {
        let counted = |version: i16, hidden: Hidden| {
            let (side, black) = drawn(&code(version, hidden), 4);
            let mut search = Search::of(Bitmap::new(side, &black), Ends::NEVER);
            let stones = search.finder_patterns();
            (search.work.done, search.work.most) = (0, WORK_HIDDEN);
            search.look(stones, |_, _| true);
            search.work.done
        };
        let along = [1, 2, 7].map(|version| counted(version, Hidden::Beside));
        assert_eq!(along, [287_800, 457_490, 1_461_452]);
        let across = [1, 2, 7].map(|version| counted(version, Hidden::First));
        assert_eq!(across, [287_622, 450_562, 732_456]);
    }

    #[test]
    fn a_page_of_patterns_ends_at_the_bound() {
        let page = drawn(&patterns(4, 25), 4);
        let (side, black) = &page;
        let image = Bitmap::new(*side, black);
        let mut search = Search::of(image, Ends::NEVER);
        let stones = search.finder_patterns();
        assert_eq!(stones.len(), 16);
        let mut looked = |most: u64| {
            let mut grids = 0;
            (search.work.done, search.work.most) = (0, most);
            search.look(stones.clone(), |_, _| {
                grids += 1;
                false
            });
            assert!(!search.work.cut);
            (grids, search.work.done)
        };
        let (grids, done) = looked(WORK_HIDDEN);
        let end = WORK_HIDDEN + 2 * charge(25, *side);
        assert!((WORK_HIDDEN..end).contains(&done), "{done}");
        assert!((8..16).contains(&grids), "{grids}");
        // there was more to look at
        let (more, _) = looked(4 * WORK_HIDDEN);
        assert!(more > grids + grids / 2, "{more}");
    }

    #[test]
    fn the_look_ends_with_its_scan() {
        let page = drawn(&patterns(4, 25), 4);
        assert!(shown(&page, Ends::NEVER).0.len() > 3);
        // past the deadline, no grid is looked for: every reader came first
        let late = Ends {
            late: &|| true,
            ..Ends::NEVER
        };
        assert_eq!(shown(&page, late).0.len(), 0);
        assert!(shown(&page, late).1);
        let cancelled = Ends {
            cancelled: &|| true,
            ..Ends::NEVER
        };
        assert_eq!(shown(&page, cancelled).0.len(), 0);
        assert!(shown(&page, cancelled).1);
        // a count of pixels in the place of the clock
        let left = Cell::new(0);
        let counted = Ends {
            shared: Some(&left),
            ..late
        };
        let (grids, cut) = shown(&page, counted);
        assert_eq!(grids.len(), shown(&page, Ends::NEVER).0.len());
        assert!(!cut);
        // and asked again on the way, once for many pixels
        let asked = Cell::new(0_u64);
        let soon = Ends {
            late: &|| {
                asked.set(asked.get() + 1);
                asked.get() > 1
            },
            ..Ends::NEVER
        };
        let large = drawn(&patterns(4, 25), 24);
        let (some, cut) = shown(&large, soon);
        let all = shown(&large, Ends::NEVER).0.len();
        assert!(
            cut && (1..all).contains(&some.len()),
            "{} of {all}",
            some.len()
        );
        assert_eq!(asked.get(), 2);
    }

    #[test]
    fn a_perspective_is_laid_on_the_places_it_is_given() {
        let through = |(u, v): At| {
            let over = 1.0 + 0.002 * u - 0.001 * v;
            ((90.0 + 8.0 * u + v) / over, (40.0 - u + 9.0 * v) / over)
        };
        let grid = [
            (0.0, 0.0),
            (45.0, 0.0),
            (45.0, 45.0),
            (0.0, 45.0),
            (20.0, 30.0),
        ];
        let known: Vec<(At, At)> = grid.iter().map(|&at| (at, through(at))).collect();
        let place = laid(&known).unwrap();
        for at in grid.into_iter().chain([(10.0, 37.0), (38.0, 6.0)]) {
            let (laid, on) = (place.map(at.0, at.1).unwrap(), through(at));
            let off = (f64::from(laid.x) - on.0).hypot(f64::from(laid.y) - on.1);
            assert!(off < 1.5, "{off} pixels away at {at:?}");
        }
        assert!(laid(&[]).is_none());
    }
}
