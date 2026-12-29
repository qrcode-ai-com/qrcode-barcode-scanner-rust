//! Where a picture shows bars on a slant (07-pipeline property 13).
//!
//! The linear readers follow the rows and the columns of an image. Bars turned
//! away from both are read while one of these lines still crosses all of them,
//! which the height of the bars decides: past that turn no row holds the whole
//! symbol, however sharp it is.
//!
//! The bars say themselves which way they are laid: over a small square of
//! them the light changes along one direction and in no other. The plane is cut
//! in such squares. Those that change one way, and lie near others that change
//! the same way, are one place. It is read as any part of a picture is, once its
//! pixels are laid along that direction ([`Laid::of`]), and its reads come back
//! where they lie in the picture.
//!
//! Nothing is read here. What the rows and the columns cross is left to them
//! ([`NEAR`]), and so is a place where a code was read. Boards, blinds, cloth
//! and print change one way too: a place is worth reading when two of its rows
//! cross the same bars, narrow and wide, with ground on their sides
//! ([`module`]).

#![expect(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    reason = "places and lengths in an image of the engines' size"
)]

use crate::beside::Line;
use crate::input::LumaImage;
use crate::laid::Laid;
use crate::report::Point;

/// The side of the squares the plane is cut in, in pixels.
const TILE: usize = 16;

/// Rows from one looked at to the next.
const ROWS: usize = 2;

/// What a pixel and the two beside it weigh in a difference of light: with
/// these the way of an edge is told to a degree, whatever its angle. Two times
/// them all is what a change of one level counts for ([`SCALE`]).
const BESIDE_IT: i16 = 3;
const ITSELF: i16 = 10;
const SCALE: f32 = 16.0;

/// The least change of light of a square that counts: the mean, over the
/// pixels looked at, of the squares of the differences along the rows and the
/// columns. An edge of forty levels through the square gives twice as much.
const LEAST: f32 = 100.0;

/// The part of the changes of a square that goes one way.
const ONE_WAY: f32 = 0.55;

/// How alike the ways of two squares side by side are: the cosine of twice the
/// angle between them, fifteen degrees.
const ALIKE: f32 = 0.866;

/// The squares a place holds at least, and those looked past between two of
/// them: the light ground of a wide space, or of wide bars.
const SQUARES: usize = 4;
const APART: isize = 2;

/// The sines of the turns that the rows and the columns still follow: two
/// degrees whatever the bars, and six, the turn their second lines take
/// themselves (07-pipeline § Acceptance, rule 3), for bars so high that a row
/// goes down half of them at most.
const LEVEL: f32 = 0.035;
const NEAR: f32 = 0.105;

/// The ground kept past the first and the last bar, as a part of the length
/// between them: twelve modules or so of the shortest symbols.
const GROUND: f32 = 0.2;

/// The changes of light of the shortest symbol looked for, along one line.
const CHANGES: usize = 20;

/// The least height of a place laid out, in pixels: what the threshold of the
/// readers takes its light from.
const HIGH: f32 = 48.0;

/// Places looked at, the largest first.
const MOST: usize = 32;

/// The rows of a place looked at before it is read.
const LOOKED_AT: u32 = 7;

/// How many times half the mean of the [`BESIDE`] bars and spaces that stand
/// beside it a space is when it is ground: no symbol has a space of six modules
/// in it, and each has seven of them or more beside it.
const ALONE: usize = 7;
const BESIDE: usize = 12;

/// The modules of the mean bar or space of a symbol.
const MODULES: f32 = 1.7;

/// How the light of a square changes: the sums over its pixels of the squares
/// of the differences along the rows and down the columns, and of their
/// products.
#[derive(Debug, Clone, Copy, Default)]
struct Light {
    along: f32,
    down: f32,
    both: f32,
}

impl Light {
    /// Twice the angle of the way it changes most, as a vector as long as what
    /// changes that way more than across it.
    fn way(self) -> (f32, f32) {
        (self.along - self.down, 2.0 * self.both)
    }

    /// That vector one long, when the square changes enough and one way.
    fn one_way(self, pixels: f32) -> Option<(f32, f32)> {
        let (x, y) = self.way();
        let (length, all) = ((x * x + y * y).sqrt(), self.along + self.down);
        (all >= LEAST * SCALE * SCALE * pixels && length >= ONE_WAY * all)
            .then(|| (x / length, y / length))
    }

    fn with(self, other: Self) -> Self {
        Self {
            along: self.along + other.along,
            down: self.down + other.down,
            both: self.both + other.both,
        }
    }
}

/// The squares of a plane, those cut by its right and lower edges left out.
struct Squares {
    lights: Vec<Light>,
    columns: usize,
    rows: usize,
}

impl Squares {
    fn of(plane: &LumaImage) -> Self {
        /// The pixels of a row that a square looks at.
        fn part(row: &[u8], column: usize) -> &[u8] {
            &row[column * TILE..][..TILE + 2]
        }
        let (width, height) = (plane.width() as usize, plane.height() as usize);
        // a square reads two pixels past its right and its lower edge
        let columns = width.saturating_sub(2) / TILE;
        let rows = height.saturating_sub(2) / TILE;
        let mut sums = vec![[0i32; 3]; columns * rows];
        let pixels = plane.data();
        for (row, sums) in sums.chunks_exact_mut(columns.max(1)).enumerate() {
            for y in (row * TILE..(row + 1) * TILE).step_by(ROWS) {
                let row = |y: usize| &pixels[y * width..][..columns * TILE + 2];
                let (upper, middle, lower) = (row(y), row(y + 1), row(y + 2));
                for (column, sum) in sums.iter_mut().enumerate() {
                    let [upper, middle, lower] =
                        [upper, middle, lower].map(|row| part(row, column));
                    let less = |a: u8, b: u8| i16::from(a) - i16::from(b);
                    let along: [i16; TILE] = std::array::from_fn(|x| {
                        BESIDE_IT * (less(upper[x + 2], upper[x]) + less(lower[x + 2], lower[x]))
                            + ITSELF * less(middle[x + 2], middle[x])
                    });
                    let down: [i16; TILE] = std::array::from_fn(|x| {
                        BESIDE_IT * (less(lower[x], upper[x]) + less(lower[x + 2], upper[x + 2]))
                            + ITSELF * less(lower[x + 1], upper[x + 1])
                    });
                    // a square sums 128 of these at most, of 16 times 255 each
                    let of = |a: &[i16; TILE], b: &[i16; TILE]| -> i32 {
                        a.iter()
                            .zip(b)
                            .map(|(&a, &b)| i32::from(a) * i32::from(b))
                            .sum()
                    };
                    let own = [of(&along, &along), of(&down, &down), of(&along, &down)];
                    for (sum, own) in sum.iter_mut().zip(own) {
                        *sum += own;
                    }
                }
            }
        }
        let lights = sums.into_iter().map(|[along, down, both]| Light {
            along: along as f32,
            down: down as f32,
            both: both as f32,
        });
        Self {
            lights: lights.collect(),
            columns,
            rows,
        }
    }
}

/// The places of `plane` that show bars on a slant, outside those read at
/// `read`: the largest first, [`MOST`] at most.
///
/// The points of `read`, on `plane`, are the outline of a matrix code or the
/// line a linear one was read along.
pub(crate) fn places(plane: &LumaImage, read: &[Vec<Point>]) -> Vec<Laid> {
    let squares = Squares::of(plane);
    let pixels = (TILE * TILE / ROWS) as f32;
    let mut ways: Vec<Option<(f32, f32)>> = squares
        .lights
        .iter()
        .map(|light| light.one_way(pixels))
        .collect();
    let mut found: Vec<(usize, Laid)> = Vec::new();
    let mut open = Vec::new();
    let mut own: Vec<usize> = Vec::new();
    for first in 0..ways.len() {
        let Some(way) = ways[first].take() else {
            continue;
        };
        own.clear();
        open.push((first, way));
        while let Some((at, (x, y))) = open.pop() {
            own.push(at);
            let (column, row) = (
                (at % squares.columns) as isize,
                (at / squares.columns) as isize,
            );
            for down in -APART..=APART {
                for right in -APART..=APART {
                    let (column, row) = (column + right, row + down);
                    if column < 0
                        || row < 0
                        || column >= squares.columns as isize
                        || row >= squares.rows as isize
                    {
                        continue;
                    }
                    let next = row as usize * squares.columns + column as usize;
                    if let Some(other) = ways[next].take_if(|(u, v)| x * *u + y * *v >= ALIKE) {
                        open.push((next, other));
                    }
                }
            }
        }
        if own.len() < SQUARES {
            continue;
        }
        if let Some(place) = laid(&squares, &own)
            && !read.iter().any(|points| is_read(&place, points))
        {
            found.push((own.len(), place));
        }
    }
    found.sort_by_key(|(squares, _)| std::cmp::Reverse(*squares));
    found.truncate(MOST);
    found.into_iter().map(|(_, place)| place).collect()
}

/// Whether `points` are those of a code read in `place`: its outline there, or a
/// line over two thirds of the bars. A row that leaves the bars by their side
/// can read less of them for another symbol, and a line of one label says
/// nothing of the others beside it. The middle of either lies between the first
/// and the last bar: in the ground kept past them is another code.
fn is_read(place: &Laid, points: &[Point]) -> bool {
    let length = place.size.0 as f32 / (1.0 + 2.0 * GROUND);
    let bars = Laid {
        from: place.out(Point {
            x: GROUND * length,
            y: 0.0,
        }),
        size: (length.ceil() as u32, place.size.1),
        ..*place
    };
    let is_whole = match points {
        [from, to] => 3.0 * (bars.inside(*from).x - bars.inside(*to).x).abs() >= 2.0 * length,
        _ => true,
    };
    is_whole && bars.holds_the_middle_of(points)
}

/// The box of the squares `own` along the way their light changes; `None` for
/// one that the rows or the columns follow, or too short to hold a symbol.
fn laid(squares: &Squares, own: &[usize]) -> Option<Laid> {
    let light = own
        .iter()
        .fold(Light::default(), |all, &at| all.with(squares.lights[at]));
    // the way itself, from twice its angle: by roots alone, which every
    // platform rounds alike
    let (x, y) = light.way();
    let twice = x / (x * x + y * y).sqrt();
    let cos = f32::midpoint(1.0, twice).sqrt();
    let sin = f32::midpoint(1.0, -twice).sqrt().copysign(y);
    // from the rows or from the columns, the nearer of the two
    let turn = cos.min(sin.abs());
    if turn.is_nan() || turn < LEVEL {
        return None;
    }
    // the rows run from left to right
    let along = Point { x: cos, y: sin };
    let (mut low, mut high) = ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
    for &at in own {
        let middle = |k: usize| (k as f32 + 0.5) * TILE as f32;
        let (x, y) = (middle(at % squares.columns), middle(at / squares.columns));
        let place = [x * along.x + y * along.y, y * along.x - x * along.y];
        for k in 0..2 {
            low[k] = low[k].min(place[k]);
            high[k] = high[k].max(place[k]);
        }
    }
    // a square holds bars from its middle on, up to its corner
    let half = TILE as f32 / 2.0;
    let length = high[0] - low[0] + 2.0 * half;
    if length < 3.0 * TILE as f32 {
        return None;
    }
    let ground = half + GROUND * length;
    let tall = high[1] - low[1] + 2.0 * half;
    if turn < NEAR && 2.0 * turn * length <= high[1] - low[1] {
        return None;
    }
    let above = half + (HIGH - tall).max(0.0) / 2.0;
    let start = (low[0] - ground, low[1] - above);
    Some(Laid {
        from: Point {
            x: start.0 * along.x - start.1 * along.y,
            y: start.0 * along.y + start.1 * along.x,
        },
        along,
        size: (
            (length - 2.0 * half + 2.0 * ground).ceil() as u32,
            (tall - 2.0 * half + 2.0 * above).ceil() as u32,
        ),
    })
}

/// The bars that two rows of a place cross alike.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Crossed {
    /// The module of the first of them, in pixels of the size it was asked at.
    pub(crate) module: f32,
    /// Where they start and end, as parts of the width of the place: none lies
    /// within another.
    spans: Vec<[f32; 2]>,
}

impl Crossed {
    /// Whether a line from `from` to `to`, parts of that width, runs over all the
    /// bars there are, `near` more or less at each end.
    pub(crate) fn holds(&self, [from, to]: [f32; 2], near: f32) -> bool {
        self.spans
            .iter()
            .any(|[first, last]| (first - from).abs() <= near && (last - to).abs() <= near)
    }

    /// Whether such a line lies in bars that go on past one of its ends, by more
    /// than `near`: what it reads is a part of another symbol. Bars that no two
    /// rows crossed say nothing.
    pub(crate) fn run_past(&self, [from, to]: [f32; 2], near: f32) -> bool {
        let lies_in = |[first, last]: &[f32; 2]| first - near <= from && to <= last + near;
        !self.holds([from, to], near) && self.spans.iter().any(lies_in)
    }
}

/// The bars that two rows of `place` cross alike, `place` a box of `img` read at
/// the size `size`; `None` when no two do.
pub(crate) fn crossed(place: &Laid, img: &LumaImage, size: (u32, u32)) -> Option<Crossed> {
    let mut line = Line::default();
    let (mut pixels, mut turns) = (Vec::new(), Vec::new());
    let mut seen: Vec<Bars> = Vec::new();
    let mut alike: Vec<Bars> = Vec::new();
    for part in 1..=LOOKED_AT {
        let row = size.1 * part / (LOOKED_AT + 1);
        // the part of the row that the picture holds
        let held = place.held((img.width(), img.height()), size, row);
        pixels.clear();
        let own = place.row(img, size, row);
        pixels.extend(own.skip(held.start).take(held.len()));
        line.take(&pixels);
        let start = turns.len();
        turns.push(held.start);
        turns.extend(line.turns().map(|at| held.start + at));
        turns.push(held.end);
        let before = seen.len();
        symbols(&turns, start, &mut seen);
        let (before, own) = seen.split_at(before);
        let twice = own
            .iter()
            .filter(|own| before.iter().any(|other| other.are(own, &turns)));
        alike.extend(twice);
    }
    let first = alike.first()?;
    let module = (first.to - first.from) as f32 / (first.changes as f32 * MODULES);
    alike.sort_by_key(|own| (own.from, own.to));
    alike.dedup_by_key(|own| (own.from, own.to));
    // two rows can leave the bars by the same side
    let is_whole = |own: &&Bars| {
        let holds = |other: &Bars| other.from <= own.from && own.to <= other.to;
        !alike.iter().any(|other| other != *own && holds(other))
    };
    let of = |at: usize| at as f32 / size.0 as f32;
    let whole = alike.iter().filter(is_whole);
    Some(Crossed {
        module,
        spans: whole.map(|own| [of(own.from), of(own.to)]).collect(),
    })
}

/// Bars between two grounds of a row: where they start and end, and the changes
/// of light in them, from the number `first` of those of every row on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Bars {
    from: usize,
    to: usize,
    first: usize,
    changes: usize,
}

impl Bars {
    /// Whether `other`, on another row, are the same: they start and end within
    /// a wide bar of these, change as often but for one time in five, and two
    /// times in three at the same place, light to dark or dark to light as there.
    /// `turns`: the changes of every row.
    fn are(&self, other: &Self, turns: &[usize]) -> bool {
        let wide = 4 * (self.to - self.from) / self.changes;
        if self.from.abs_diff(other.from) > wide
            || self.to.abs_diff(other.to) > wide
            || 5 * self.changes.abs_diff(other.changes) > self.changes
        {
            return false;
        }
        let (own, others) = (self.of(turns), other.of(turns));
        let long = |bars: &Self| (bars.to - bars.from) as f32;
        let (scale, near) = (
            long(other) / long(self),
            (long(other) / other.changes as f32 / 4.0).max(1.0),
        );
        let is_there = |&(at, turn): &(usize, &usize)| {
            let place = other.from as f32 + (turn - self.from) as f32 * scale;
            // of the two before it and the two after, one of each changes as it does
            let next = others.partition_point(|&turn| (turn as f32) < place);
            (next.saturating_sub(2)..(next + 2).min(others.len()))
                .any(|beside| beside % 2 == at % 2 && (others[beside] as f32 - place).abs() <= near)
        };
        3 * own.iter().enumerate().filter(is_there).count() >= 2 * own.len()
    }

    /// Its own among the changes of every row.
    fn of<'t>(&self, turns: &'t [usize]) -> &'t [usize] {
        &turns[self.first..][..self.changes]
    }
}

/// Adds to `found` what stands between two grounds of a row that changes at
/// `turns`, from the number `start` of them on, from light to dark and back, the
/// first of them where it starts, light, and the last where it ends: [`CHANGES`]
/// changes at least, of unlike widths. One of the two grounds may be cut by the
/// edge of the picture.
fn symbols(turns: &[usize], start: usize, found: &mut Vec<Bars>) {
    let turns = &turns[start..];
    let Some(last) = turns.len().checked_sub(2) else {
        return;
    };
    let width = |at: usize| turns[at + 1] - turns[at];
    let mut open: Option<(usize, bool)> = None;
    // the light ones
    for at in (0..=last).step_by(2) {
        let ground =
            |beside: Option<usize>| beside.is_some_and(|own| 2 * BESIDE * width(at) > ALONE * own);
        let before = at.checked_sub(BESIDE).map(|from| turns[at] - turns[from]);
        let after = turns.get(at + 1 + BESIDE).map(|to| to - turns[at + 1]);
        let (closes, opens) = (ground(before), ground(after));
        if let Some((from, whole)) = open
            && (closes || at == last)
        {
            let own = &turns[from + 1..=at];
            if (whole || closes) && own.len() >= CHANGES && are_unlike(own) {
                found.push(Bars {
                    from: own[0],
                    to: turns[at],
                    first: start + from + 1,
                    changes: own.len(),
                });
            }
            open = None;
        }
        if opens || at == 0 {
            open = Some((at, opens));
        }
    }
}

/// Whether the bars, or the spaces, between `turns` are narrow and wide: the
/// wide ones half as wide again, a pixel more or less left out.
fn are_unlike(turns: &[usize]) -> bool {
    [0, 1].into_iter().any(|first| {
        let mut widths: Vec<usize> = turns
            .windows(2)
            .skip(first)
            .step_by(2)
            .map(|pair| pair[1] - pair[0])
            .collect();
        widths.sort_unstable();
        let at = |part: usize| widths.get(part * widths.len() / 8).copied().unwrap_or(0);
        2 * at(6) > 3 * at(2)
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    /// The widths of the bars and spaces of the EAN-13 9506000134352.
    const EAN13: &str = "11112311123411132111123321111111222114111132141112312122111";

    /// The modules of these widths: `true` in a bar.
    fn bars(widths: &str) -> Vec<bool> {
        let widths = widths.bytes().enumerate();
        widths
            .flat_map(|(at, width)| std::iter::repeat_n(at % 2 == 0, usize::from(width - b'0')))
            .collect()
    }

    /// A plane of `size`, light, with bars of `modules` around `middle`, `module`
    /// pixels each and `tall` high, turned `degrees`; a pixel is as dark as the
    /// part of it that bars cover.
    fn plane(
        size: (u32, u32),
        modules: &[bool],
        middle: (f32, f32),
        (module, tall): (f32, f32),
        degrees: f32,
    ) -> LumaImage {
        let (sin, cos) = degrees.to_radians().sin_cos();
        let half = modules.len() as f32 / 2.0;
        let data = (0..size.0 * size.1).map(|at| {
            let inked = |part: u32| {
                let x = (at % size.0) as f32 + (part % 4) as f32 / 4.0 + 0.125 - middle.0;
                let y = (at / size.0) as f32 + (part / 4) as f32 / 4.0 + 0.125 - middle.1;
                let u = ((x * cos + y * sin) / module + half).floor();
                let is_in = (y * cos - x * sin).abs() <= tall / 2.0 && u >= 0.0;
                is_in && modules.get(u as usize) == Some(&true)
            };
            let bars = (0..16).filter(|part| inked(*part)).count();
            230 - (bars * 200 / 16) as u8
        });
        LumaImage::new(data.collect(), size.0, size.1)
    }

    /// An EAN-13 of 3 pixels a module and 90 high in the middle of a plane.
    fn turned(degrees: f32) -> LumaImage {
        plane(
            (500, 500),
            &bars(EAN13),
            (250.0, 250.0),
            (3.0, 90.0),
            degrees,
        )
    }

    #[test]
    fn bars_on_a_slant_are_one_place_along_them() {
        for degrees in [10.0_f32, 25.0, 45.0, 70.0, 80.0, 100.0, 135.0, 170.0] {
            let places = places(&turned(degrees), &[]);
            assert_eq!(places.len(), 1, "{degrees}");
            let place = places[0];
            // from left to right, along the slant to a degree
            let angle = place.along.y.atan2(place.along.x).to_degrees();
            let own = if degrees > 90.0 {
                degrees - 180.0
            } else {
                degrees
            };
            assert!((angle - own).abs() < 1.0, "{degrees}: {angle}");
            assert!((place.along.x.hypot(place.along.y) - 1.0).abs() < 1e-5);
            // around the symbol, and light on both its sides
            let middle = place.inside(Point { x: 250.0, y: 250.0 });
            let (long, high) = (place.size.0 as f32, place.size.1 as f32);
            assert!(
                (middle.x - long / 2.0).abs() < 16.0,
                "{degrees}: {middle:?}"
            );
            assert!(
                (middle.y - high / 2.0).abs() < 16.0,
                "{degrees}: {middle:?}"
            );
            assert!((285.0 + 60.0..285.0 + 170.0).contains(&long), "{long}");
            assert!((60.0..140.0).contains(&high), "{high}");
        }
    }

    #[test]
    fn what_rows_and_columns_follow_is_left_to_them() {
        for degrees in [0.0, 3.0, 87.0, 90.0, 93.0, 177.0] {
            assert_eq!(places(&turned(degrees), &[]), [], "{degrees}");
        }
    }

    #[test]
    fn low_bars_leave_the_rows_sooner() {
        // at five degrees a row goes down 25 pixels along 285
        for (tall, found) in [(90.0, 0), (20.0, 1)] {
            let bars = bars(EAN13);
            let plane = plane((500, 500), &bars, (250.0, 250.0), (3.0, tall), 5.0);
            assert_eq!(places(&plane, &[]).len(), found, "{tall} high");
        }
    }

    #[test]
    fn a_place_where_a_code_was_read_is_left_out() {
        let at = |x: f32, y: f32| Point { x, y };
        let plane = turned(45.0);
        let square = |x: f32, y: f32| vec![at(x, y), at(x + 90.0, y), at(x + 90.0, y + 90.0)];
        // the line of a symbol along its bars, and the outline of a code there
        let line = vec![at(150.0, 150.0), at(350.0, 350.0)];
        assert_eq!(places(&plane, &[square(0.0, 0.0), line]), []);
        assert_eq!(places(&plane, &[square(200.0, 200.0)]), []);
        // the outline of a code elsewhere, and a row that leaves these bars by
        // their side
        assert_eq!(places(&plane, &[square(0.0, 0.0)]).len(), 1);
        let part = vec![at(200.0, 260.0), at(300.0, 260.0)];
        assert_eq!(places(&plane, &[part]).len(), 1);
        // the outline of a code past the last bar, which stands 101 pixels right
        // of and below the middle: in the ground kept there, and on that bar
        let outline = |by: f32| {
            let (x, y) = (250.0 + by, 250.0 + by);
            vec![
                at(x - 9.0, y),
                at(x, y - 9.0),
                at(x + 9.0, y),
                at(x, y + 9.0),
            ]
        };
        for (by, left) in [(125.0, 1), (-125.0, 1), (85.0, 0), (-85.0, 0)] {
            assert_eq!(places(&plane, &[outline(by)]).len(), left, "{by}");
        }
    }

    #[test]
    fn a_plane_without_bars_has_no_place() {
        let of = |light: fn(u32, u32) -> u8| {
            let data = (0..300 * 300).map(|at| light(at % 300, at / 300));
            places(&LumaImage::new(data.collect(), 300, 300), &[])
        };
        assert_eq!(of(|_, _| 255), []);
        // a light that turns slowly, a chessboard, and dots of chance
        assert_eq!(of(|x, y| ((x + y) / 4) as u8), []);
        assert_eq!(
            of(|x, y| if (x / 5 + y / 5) % 2 == 0 { 0 } else { 255 }),
            []
        );
        assert_eq!(
            of(
                |x, y| (x.wrapping_mul(2_654_435_761) ^ y.wrapping_mul(0x9E37_79B9)).to_le_bytes()
                    [3]
            ),
            []
        );
        // no square whole
        for (width, height) in [(1, 1), (16, 400), (400, 16), (17, 17)] {
            let dark = vec![0; width as usize * height as usize];
            assert_eq!(places(&LumaImage::new(dark, width, height), &[]), []);
        }
    }

    #[test]
    fn the_largest_places_come_first_and_a_count_bounds_them() {
        // thirty-six labels of the same slant, too far apart to be one place, and
        // the last of them larger
        let modules = bars("11213121131211312113");
        let mut data = vec![230u8; 1300 * 1300];
        for at in 0..36u32 {
            let middle = ((at % 6 * 200 + 120) as f32, (at / 6 * 200 + 120) as f32);
            let tall = if at == 35 { 90.0 } else { 50.0 };
            let one = plane((1300, 1300), &modules, middle, (3.0, tall), 45.0);
            for (pixel, own) in data.iter_mut().zip(one.data()) {
                *pixel = (*pixel).min(*own);
            }
        }
        let places = places(&LumaImage::new(data, 1300, 1300), &[]);
        assert_eq!(places.len(), MOST);
        let last = Point {
            x: 1120.0,
            y: 1120.0,
        };
        assert!(places[0].holds_the_middle_of(&[last]), "{:?}", places[0]);
    }

    /// The module of the bars of `widths`, laid at 45 degrees.
    fn told(widths: &str, module: f32) -> Option<f32> {
        let plane = plane(
            (700, 700),
            &bars(widths),
            (350.0, 350.0),
            (module, 100.0),
            45.0,
        );
        let places = places(&plane, &[]);
        assert_eq!(places.len(), 1);
        crossed(&places[0], &plane, places[0].size).map(|own| own.module)
    }

    #[test]
    fn a_place_is_worth_reading_when_two_rows_cross_the_bars_of_a_symbol() {
        for module in [2.0, 3.0, 5.0] {
            let own = told(EAN13, module).unwrap();
            assert!((own / module - 1.0).abs() < 0.15, "{module}: {own}");
        }
        // stripes all alike, too few bars, and none with ground beside it
        assert_eq!(told(&"2".repeat(41), 3.0), None);
        assert_eq!(told("1123112", 6.0), None);
        let mut cut = turned(45.0);
        let place = places(&cut, &[])[0];
        assert!(crossed(&place, &cut, place.size).is_some());
        cut = LumaImage::new(vec![230; 500 * 500], 500, 500);
        assert_eq!(crossed(&place, &cut, place.size), None);
    }

    #[test]
    fn one_row_of_bars_and_fewer_than_twenty_changes_are_no_symbol() {
        // the rows looked at are an eighth of the place apart: bars lower than
        // that hold one of them
        let place = places(&turned(45.0), &[])[0];
        for (tall, is_crossed) in [(40.0, true), (12.0, false)] {
            let bars = bars(EAN13);
            let drawn = plane((500, 500), &bars, (250.0, 250.0), (3.0, tall), 45.0);
            let own = crossed(&place, &drawn, place.size);
            assert_eq!(own.is_some(), is_crossed, "{tall} high");
        }
        // nine bars, then ten
        assert_eq!(told("11231122112311221", 6.0), None);
        assert!(told("1123112211231122112", 6.0).is_some());
    }

    /// A light plane where the squares `own` alone, by column and row, hold fine
    /// lines at 45 degrees.
    fn squares(own: &[(usize, usize)]) -> LumaImage {
        let data = (0..400 * 400usize).map(|at| {
            let (x, y) = (at % 400, at / 400);
            let is_dark = own.contains(&(x / TILE, y / TILE)) && (x + y) / 3 % 2 == 0;
            if is_dark { 40 } else { 230 }
        });
        LumaImage::new(data.collect(), 400, 400)
    }

    #[test]
    fn a_place_holds_four_squares_no_more_than_two_apart() {
        let on = |from: usize, count: usize| (from..from + count).map(|at| (at, at));
        let found = |own: Vec<(usize, usize)>| places(&squares(&own), &[]).len();
        assert_eq!(found(on(5, 3).collect()), 0);
        assert_eq!(found(on(5, 4).collect()), 1);
        // four and four more, with one square of light between them, then two
        assert_eq!(found(on(5, 4).chain(on(10, 4)).collect()), 1);
        assert_eq!(found(on(5, 4).chain(on(11, 4)).collect()), 2);
    }

    /// Bars half as high go on after those of an EAN-13: two rows see the first
    /// ones alone, and it is the others that say where the bars end.
    #[test]
    fn the_bars_run_from_the_first_to_the_last_of_them() {
        let more = EAN13.to_owned() + "2" + EAN13;
        let (short, long) = (bars(EAN13), bars(&more));
        let size = (900, 900);
        let whole = plane(size, &long, (450.0, 450.0), (3.0, 50.0), 45.0);
        // the first bars again, where they stand in the long ones
        let back = (long.len() - short.len()) as f32 * 1.5 / 2.0_f32.sqrt();
        let high = plane(
            size,
            &short,
            (450.0 - back, 450.0 - back),
            (3.0, 120.0),
            45.0,
        );
        let both = whole.data().iter().zip(high.data());
        let plane = LumaImage::new(both.map(|(a, b)| *a.min(b)).collect(), size.0, size.1);
        let laid = places(&plane, &[])[0];
        let own = crossed(&laid, &plane, laid.size).unwrap();
        assert_eq!(own.spans.len(), 1, "{own:?}");
        let [first, last] = own.spans[0];
        let long = (last - first) * laid.size.0 as f32;
        assert!(
            (long - 3.0 * bars(&more).len() as f32).abs() < 12.0,
            "{long}"
        );
        // a line over all of them, a digit more or less
        let near = 0.03;
        for (line, is_whole) in [
            ([first + 0.02, last - 0.02], true),
            ([first - 0.02, last + 0.02], true),
            ([first, f32::midpoint(first, last)], false),
            ([f32::midpoint(first, last), last], false),
        ] {
            assert_eq!(own.holds(line, near), is_whole, "{line:?}");
            assert_eq!(own.run_past(line, near), !is_whole, "{line:?}");
        }
        // nor is it said of other bars
        let beside = [last + 0.1, last + 0.2];
        assert!(!own.holds(beside, near) && !own.run_past(beside, near));
    }

    #[test]
    fn a_symbol_stands_between_two_grounds() {
        // from light to dark at each number: the ground before, 24 changes with
        // spaces of one and two, the ground after
        let turns = |before: usize, after: usize| {
            let mut turns = vec![0, before];
            for at in 0..23 {
                let last = turns[turns.len() - 1];
                turns.push(last + 3 * (1 + at % 3));
            }
            let last = turns[turns.len() - 1];
            turns.push(last + after);
            turns
        };
        let found = |turns: &[usize]| {
            let mut found = Vec::new();
            symbols(turns, 0, &mut found);
            found
        };
        // the twelve beside a ground are six pixels wide in the mean: it takes
        // more than twenty-one
        let both = turns(22, 22);
        let own = Bars {
            from: 22,
            to: both[24],
            first: 1,
            changes: 24,
        };
        assert_eq!(found(&both), [own]);
        // one of the two can be cut by the edge of the picture, not both
        assert_eq!(found(&turns(2, 22)).len(), 1);
        assert_eq!(found(&turns(22, 2)).len(), 1);
        assert_eq!(found(&turns(2, 2)), []);
        assert_eq!(found(&turns(21, 21)), []);
        // nothing on a row that changes nowhere
        assert_eq!(found(&[0, 90]), []);
        assert_eq!(found(&[0]), []);
        assert_eq!(found(&[]), []);
    }

    #[test]
    fn the_same_bars_start_and_end_alike() {
        let row = |from: usize, to: usize| (0..60).map(move |at| from + at * (to - from) / 59);
        let own = Bars {
            from: 100,
            to: 400,
            first: 0,
            changes: 60,
        };
        // on another row, but for some pairs of changes, and one in two moved
        let with = |from: usize, to: usize, unseen: usize, moved: usize| {
            let other = row(from, to).enumerate();
            let other = other.filter(|(at, _)| !(20..20 + 2 * unseen).contains(at));
            let mut turns: Vec<usize> = row(100, 400).collect();
            turns.extend(other.map(|(at, turn)| turn + at % 2 * moved));
            let other = Bars {
                from,
                to,
                first: 60,
                changes: 60 - 2 * unseen,
            };
            own.are(&other, &turns)
        };
        assert!(with(100, 400, 0, 0) && with(120, 380, 0, 0) && with(100, 400, 6, 0));
        assert!(!with(121, 400, 0, 0) && !with(100, 379, 0, 0) && !with(100, 400, 7, 0));
        // bars as many and as far are not the same when they stand elsewhere
        assert!(with(100, 400, 0, 1) && !with(100, 400, 0, 3));
    }
}
