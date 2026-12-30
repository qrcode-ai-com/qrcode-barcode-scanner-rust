//! Where the modules of a QR Code lie on a surface that is not flat: a
//! bottle, a bag, a shirt.
//!
//! One perspective puts every module of a flat code at its place, and those
//! of a bent one on their neighbors. Here a module is put beside the ones
//! already placed, from the three finder patterns outward, then pulled to
//! where the edges around it lie on the lines between modules: the module
//! whose edges agree best goes first, so that a stain or a logo is walked
//! around and not through. Nothing is assumed of the shape of the surface
//! but that it is smooth over a few modules.
//!
//! Only edges are looked at, never what the modules say: the walk ends on
//! one grid, right or wrong, and does not choose among many the one that
//! reads.
//!
//! The same way, the two timing patterns of a finder pattern lead to the two
//! others of its code where a bent one puts them ([`led`]). They end with the
//! code, so they lead to no pattern of the next one.
//!
//! What it looks at is counted with the rest of the search
//! ([`Work`]) and ends with it. Additions, products, divisions and square
//! roots alone: the same image gives the same places on every machine.

use std::collections::BinaryHeap;

use super::qr_grids::{Bitmap, LARGEST, Point, WORK_A_POINT, Work};

/// How far around the middle of a module its edges are looked at, in
/// modules: the lines of the module itself and those of the next ones.
const REACH: f64 = 2.3;

/// How many places along the side of a module its edges are looked at, at
/// the least: the sides of a large module are lines of many pixels, and say
/// no more than a few of them do.
const A_SIDE: f64 = 4.0;

/// How many times a module is pulled to its edges.
const PULLS: usize = 2;

/// How far from a finder pattern its timing patterns are followed at first,
/// in modules, and how much farther each time they go on.
const STRIP: f64 = 20.0;
const FARTHER: f64 = 2.5;

/// What keeps a module where its neighbors put it, in edges: for its place,
/// and for the way to the next modules, which few edges say little about.
const STAY: [f64; 3] = [0.3, 6.0, 6.0];

/// A place in the image, in pixels, or the way from one to another.
type At = (f64, f64);

/// The middle of a module, and the way to the next one along a row of
/// modules and down a column.
#[derive(Debug, Clone, Copy, Default)]
struct Module {
    middle: At,
    along: At,
    down: At,
    /// How well the edges around it lie on its lines, from 0 to 1.
    sure: f64,
}

impl Module {
    /// The place `u` modules along and `v` modules down from its middle.
    fn at(&self, u: f64, v: f64) -> At {
        let on = |middle, along, down| middle + along * u + down * v;
        (
            on(self.middle.0, self.along.0, self.down.0),
            on(self.middle.1, self.along.1, self.down.1),
        )
    }

    /// The module seen from other ways: `of` says where its next module along
    /// and its next one down are, in the present ways.
    fn seen(&self, middle: At, of: [[f64; 2]; 2]) -> Self {
        let way = |u: f64, v: f64| {
            (
                self.along.0 * u + self.down.0 * v,
                self.along.1 * u + self.down.1 * v,
            )
        };
        Self {
            middle,
            along: way(of[0][0], of[1][0]),
            down: way(of[0][1], of[1][1]),
            sure: self.sure,
        }
    }
}

/// The inverse of a two by two table, `None` when it folds the plane.
fn inverse([[a, b], [c, d]]: [[f64; 2]; 2], least: f64) -> Option<[[f64; 2]; 2]> {
    let det = a * d - b * c;
    (det.abs() > least).then(|| [[d / det, -b / det], [-c / det, a / det]])
}

/// Where a dark and a light pixel touch, and the way from the light side to
/// the dark one.
#[derive(Clone, Copy)]
struct Edge {
    /// Twice its place along the row: odd on the left side of a pixel, even
    /// on its upper side.
    twice: u16,
    toward: (i8, i8),
}

/// The edges of a part of an image, row after row.
struct Edges {
    left: usize,
    top: usize,
    /// Where the edges of each row start, and where the last ones end.
    rows: Vec<u32>,
    list: Vec<Edge>,
}

impl Edges {
    /// The edges between `from` and `to`, along one row and one column of
    /// pixels in `every`. `None` when their places do not fit the numbers
    /// they are kept in.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the size of the part is checked first, and a slope is 8 at most"
    )]
    fn of(
        image: Bitmap<'_>,
        from: (usize, usize),
        to: (usize, usize),
        every: usize,
    ) -> Option<Self> {
        let (width, height) = (to.0.checked_sub(from.0)?, to.1.checked_sub(from.1)?);
        u16::try_from(width.checked_mul(2)?).ok()?;
        u32::try_from(width.checked_mul(height)?.checked_mul(2)?).ok()?;
        let dark = |x: usize, y: usize| i8::from(image.dark(x, y));
        // how the light changes around a pixel, by Sobel's weights
        let slope = |x: usize, y: usize| {
            let (left, up) = (x.saturating_sub(1), y.saturating_sub(1));
            let corners = [
                dark(left, up),
                dark(x + 1, up),
                dark(left, y + 1),
                dark(x + 1, y + 1),
            ];
            (
                corners[1] + corners[3] - corners[0] - corners[2]
                    + 2 * (dark(x + 1, y) - dark(left, y)),
                corners[2] + corners[3] - corners[0] - corners[1]
                    + 2 * (dark(x, y + 1) - dark(x, up)),
            )
        };
        let both = |one: (i8, i8), other: (i8, i8)| (one.0 + other.0, one.1 + other.1);
        let mut edges = Self {
            left: from.0,
            top: from.1,
            rows: Vec::with_capacity(height + 1),
            list: Vec::new(),
        };
        for y in from.1..to.1 {
            edges.rows.push(edges.list.len() as u32);
            let along = (y - from.1).is_multiple_of(every);
            for x in (from.0..to.0).step_by(if along { 1 } else { every }) {
                let here = image.dark(x, y);
                let twice = 2 * (x - from.0) as u16;
                if along && x > from.0 && image.dark(x - 1, y) != here {
                    let toward = both(slope(x, y), slope(x - 1, y));
                    edges.list.push(Edge {
                        twice: twice - 1,
                        toward,
                    });
                }
                let down = (x - from.0).is_multiple_of(every);
                if down && y > from.1 && image.dark(x, y - 1) != here {
                    let toward = both(slope(x, y), slope(x, y - 1));
                    edges.list.push(Edge { twice, toward });
                }
            }
        }
        edges.rows.push(edges.list.len() as u32);
        Some(edges)
    }

    /// Shows `each` the edges from one corner of a box to the other, with the
    /// way they face, and gives how many were looked at.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "the box is cut to the part of the image the edges are of"
    )]
    fn between(&self, from: At, to: At, mut each: impl FnMut(At, At)) -> u64 {
        let (left, top) = (self.left as f64, self.top as f64);
        let rows = (from.1 - top).max(0.0) as usize
            ..((to.1 - top).max(0.0) as usize)
                .saturating_add(1)
                .min(self.rows.len() - 1);
        let first = (2.0 * (from.0 - left)).clamp(0.0, f64::from(u16::MAX)) as u16;
        let last = (2.0 * (to.0 - left)).clamp(0.0, f64::from(u16::MAX)) as u16;
        let mut looked = 0;
        for row in rows {
            let of_row = &self.list[self.rows[row] as usize..self.rows[row + 1] as usize];
            let start = of_row.partition_point(|edge| edge.twice < first);
            let within = of_row[start..].iter().take_while(|edge| edge.twice <= last);
            looked += 1;
            for edge in within {
                looked += 1;
                let up = if edge.twice % 2 == 0 { 0.5 } else { 0.0 };
                each(
                    (left + f64::from(edge.twice) / 2.0, top + row as f64 - up),
                    (f64::from(edge.toward.0), f64::from(edge.toward.1)),
                );
            }
        }
        looked
    }
}

/// What the edges on the lines of one way say of a module: the plane that
/// lies best on how far each is from its line, by least squares.
#[derive(Default)]
struct Plane {
    /// The products of (1, u, v) with itself, above the diagonal, and with
    /// the distances.
    products: [f64; 6],
    off: [f64; 3],
}

impl Plane {
    fn add(&mut self, weight: f64, (u, v): At, off: f64) {
        let terms = [1.0, u, v, u * u, u * v, v * v];
        for (sum, term) in self.products.iter_mut().zip(terms) {
            *sum += weight * term;
        }
        for (sum, term) in self.off.iter_mut().zip([1.0, u, v]) {
            *sum += weight * term * off;
        }
    }

    /// The plane at (0, 0), and its slope along `u` and `v`.
    #[expect(clippy::many_single_char_names, reason = "the names of a table")]
    fn solved(&self) -> [f64; 3] {
        let [a, b, c, d, e, f] = self.products;
        let (a, d, f) = (a + STAY[0], d + STAY[1], f + STAY[2]);
        // a symmetric table, inverted by its minors: what is added to its
        // diagonal keeps its determinant above zero
        let minors = [
            [d * f - e * e, c * e - b * f, b * e - c * d],
            [c * e - b * f, a * f - c * c, b * c - a * e],
            [b * e - c * d, b * c - a * e, a * d - b * b],
        ];
        let det = a * minors[0][0] + b * minors[0][1] + c * minors[0][2];
        minors.map(|[p, q, r]| (p * self.off[0] + q * self.off[1] + r * self.off[2]) / det)
    }
}

/// Where a place goes by the two rows of `ways`.
fn by(ways: [[f64; 2]; 2], (u, v): At) -> At {
    let [x, y] = ways.map(|[along, down]| along * u + down * v);
    (x, y)
}

/// `module` pulled to where the edges around it lie on the lines between
/// modules. `None` where its ways fold on each other.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "an edge within reach is less than BEFORE modules away"
)]
fn pulled(edges: &Edges, mut module: Module, work: &mut Work<'_>) -> Option<Module> {
    const NEAR: f64 = 1.0 / (REACH * REACH);
    /// Whole modules, more than an edge within reach is before the middle.
    const BEFORE: f64 = 3.0;
    for _ in 0..PULLS {
        let Module {
            middle,
            along,
            down,
            ..
        } = module;
        let back = inverse([[along.0, down.0], [along.1, down.1]], 0.3)?;
        let wide = REACH * (along.0.abs() + down.0.abs());
        let high = REACH * (along.1.abs() + down.1.abs());
        let mut planes = [Plane::default(), Plane::default()];
        let (mut agree, mut all) = (0.0, 0.0);
        let looked = edges.between(
            (middle.0 - wide, middle.1 - high),
            (middle.0 + wide, middle.1 + high),
            |at, toward| {
                let (u, v) = by(back, (at.0 - middle.0, at.1 - middle.1));
                if u.abs() >= REACH || v.abs() >= REACH {
                    return;
                }
                let near = |way: f64| 1.0 - way * way * NEAR;
                let near = near(u) * near(v);
                // an edge lies on a line of the way it faces
                let faces = |way: At| (toward.0 * way.0 + toward.1 * way.1).abs();
                let (plane, on) = if faces(along) > faces(down) {
                    (0, u)
                } else {
                    (1, v)
                };
                // from the middle of a module, whose lines are half of one away
                let off = on + BEFORE - f64::from((on + BEFORE) as u8) - 0.5;
                let like = 1.0 - 4.0 * off * off;
                let weight = near * like * like;
                planes[plane].add(weight, (u, v), off);
                agree += weight;
                all += near;
            },
        );
        work.add(WORK_A_POINT * looked);
        let [u, v] = planes.map(|plane| plane.solved());
        // what the lines say of a place: (u, v) less how far off it is
        let ways = inverse([[1.0 - u[1], -u[2]], [-v[1], 1.0 - v[2]]], 0.2)?;
        let (along, down) = by(ways, (u[0], v[0]));
        let middle = module.at(along, down);
        module = module.seen(middle, ways);
        module.sure = agree / (all + 2.0);
    }
    Some(module)
}

#[cfg(test)]
thread_local! {
    /// Test-only: the grids followed on this thread.
    pub(super) static FOLLOWED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// Test-only: the finder patterns whose timing patterns were looked for
    /// on this thread.
    pub(super) static LED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Every module of a grid, each at its own place in the image.
pub(super) struct Surface {
    size: usize,
    modules: Vec<Module>,
}

impl Surface {
    /// The grid of `size` modules a side whose finder patterns have their
    /// `corners` there, clockwise from the grid's first one, and the patterns
    /// from the first beside it to the one below. `None` when a module has no
    /// place, or when the search has no work left.
    pub(super) fn followed(
        image: Bitmap<'_>,
        corners: [[Point; 4]; 3],
        size: usize,
        work: &mut Work<'_>,
    ) -> Option<Self> {
        #[cfg(test)]
        FOLLOWED.set(FOLLOWED.get() + 1);
        let edges = around(image, &corners, work)?;
        let mut walk = Walk {
            size,
            placed: vec![None; size * size],
            next: BinaryHeap::new(),
        };
        let far = size - 4;
        for (pattern, at) in corners.iter().zip([(3, 3), (far, 3), (3, far)]) {
            walk.place(&edges, at, middle_of(pattern), work);
        }
        while let Some((_, at)) = walk.next.pop() {
            if walk.placed[at].is_some() {
                continue;
            }
            if work.is_past() {
                return None;
            }
            let at = (at % size, at / size);
            if let Some(module) = walk.beside(at) {
                walk.place(&edges, at, module, work);
            }
        }
        let modules = walk.placed.into_iter().collect::<Option<_>>()?;
        Some(Self { size, modules })
    }

    /// The pixel in the middle of a module.
    pub(super) fn middle(&self, row: usize, column: usize) -> Option<Point> {
        pixel(self.modules.get(row * self.size + column)?.middle)
    }

    /// The corners of the grid as `Grid::bounds` has them.
    pub(super) fn bounds(&self) -> Option<[Point; 4]> {
        let last = self.size - 1;
        let corner = |column: usize, row: usize, u: f64, v: f64| {
            pixel(self.modules.get(row * self.size + column)?.at(u, v))
        };
        Some([
            corner(0, 0, -0.5, -0.5)?,
            corner(last, 0, 1.5, -0.5)?,
            corner(last, last, 1.5, 1.5)?,
            corner(0, last, -0.5, 1.5)?,
        ])
    }
}

/// The modules placed so far, and those beside them.
struct Walk {
    size: usize,
    placed: Vec<Option<Module>>,
    /// The next modules to place, by how sure the one that leads to each is.
    next: BinaryHeap<(u32, usize)>,
}

impl Walk {
    /// Puts the module at column and row `at` where its edges pull it.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "how sure a module is goes from 0 to 1"
    )]
    fn place(&mut self, edges: &Edges, at: (usize, usize), module: Module, work: &mut Work<'_>) {
        let Some(module) = pulled(edges, module, work) else {
            return;
        };
        let size = self.size;
        self.placed[at.1 * size + at.0] = Some(module);
        let sure = (module.sure * 1024.0) as u32;
        let beside = [
            (at.0 > 0).then(|| (at.0 - 1, at.1)),
            (at.0 + 1 < size).then(|| (at.0 + 1, at.1)),
            (at.1 > 0).then(|| (at.0, at.1 - 1)),
            (at.1 + 1 < size).then(|| (at.0, at.1 + 1)),
        ];
        for (column, row) in beside.into_iter().flatten() {
            let at = row * size + column;
            if self.placed[at].is_none() {
                self.next.push((sure, at));
            }
        }
    }

    /// The module at column and row `at` where those placed around it lead.
    #[expect(clippy::cast_precision_loss, reason = "a grid of 177 modules at most")]
    fn beside(&self, at: (usize, usize)) -> Option<Module> {
        let within = |at: usize| at.saturating_sub(1)..(at + 2).min(self.size);
        let around = within(at.1).flat_map(|row| within(at.0).map(move |column| (column, row)));
        mean(around.filter_map(|(column, row)| {
            let module = self.placed[row * self.size + column].as_ref()?;
            let way = (at.0 as f64 - column as f64, at.1 as f64 - row as f64);
            Some((module, way))
        }))
    }
}

/// The module where others lead, each with how many modules along and down
/// from it: the nearest and the surest ones most.
fn mean<'m>(others: impl Iterator<Item = (&'m Module, At)>) -> Option<Module> {
    let mut sum = Module::default();
    let mut weights = 0.0;
    for (module, (u, v)) in others {
        let weight = (module.sure + 0.02) / (u * u + v * v);
        let add = |sum: &mut At, way: At| {
            sum.0 += weight * way.0;
            sum.1 += weight * way.1;
        };
        add(&mut sum.middle, module.at(u, v));
        add(&mut sum.along, module.along);
        add(&mut sum.down, module.down);
        weights += weight;
    }
    let of = |sum: At| (sum.0 / weights, sum.1 / weights);
    (weights > 0.0).then(|| Module {
        middle: of(sum.middle),
        along: of(sum.along),
        down: of(sum.down),
        sure: 0.0,
    })
}

/// How much farther than a module the next column looks at the most, across or
/// down: `along` and `down` are what the two ways of the module are there.
fn farther(along: f64, down: f64) -> f64 {
    4.0 * (along.abs() + down.abs())
}

/// The modules of the column before that lead to the one of `row` in the next,
/// each with how many modules along and down from it: its own row's and those
/// of the rows beside it.
fn leading(last: &[Option<Module>; 5], row: u8) -> impl Iterator<Item = (&Module, At)> {
    (0..5_u8).zip(last).filter_map(move |(other, module)| {
        let module = module.as_ref().filter(|_| other.abs_diff(row) < 2)?;
        Some((module, (1.0, f64::from(row) - f64::from(other))))
    })
}

/// The middle module of a finder pattern, by its four corners.
fn middle_of(corners: &[Point; 4]) -> Module {
    let of = |weights: [f64; 4], over: f64| {
        let sum = |part: fn(&Point) -> i32| {
            let parts = corners.iter().zip(weights);
            parts
                .map(|(at, weight)| f64::from(part(at)) * weight)
                .sum::<f64>()
                / over
        };
        (sum(|at| at.x), sum(|at| at.y))
    };
    Module {
        middle: of([1.0; 4], 4.0),
        along: of([-1.0, 1.0, 1.0, -1.0], 14.0),
        down: of([-1.0, -1.0, 1.0, 1.0], 14.0),
        sure: 0.0,
    }
}

/// The edges of the part of `image` where the grid of three finder patterns
/// may lie: the box of their corners and of the fourth, a quarter wider.
fn around(image: Bitmap<'_>, corners: &[[Point; 4]; 3], work: &mut Work<'_>) -> Option<Edges> {
    let [first, beside, below] = corners;
    let fourth = Point {
        x: beside[2]
            .x
            .checked_add(below[2].x)?
            .checked_sub(first[2].x)?,
        y: beside[2]
            .y
            .checked_add(below[2].y)?
            .checked_sub(first[2].y)?,
    };
    let all = || corners.iter().flatten().chain([&fourth]);
    let side = |of: fn(&Point) -> i32, length: usize| {
        let (least, most) = (all().map(of).min()?, all().map(of).max()?);
        let more = (most - least) / 4;
        let held = |at: i32| usize::try_from(at.max(0)).ok().map(|at| at.min(length));
        Some((held(least - more)?, held(most.checked_add(more)?)?))
    };
    let (left, right) = side(|at| at.x, image.width())?;
    let (top, bottom) = side(|at| at.y, image.height())?;
    edges_in(image, (left, top), (right, bottom), apart(corners), work)
}

/// The edges between `from` and `to` ([`Edges::of`]), counted. `None` when the
/// search has no work left for them.
fn edges_in(
    image: Bitmap<'_>,
    from: (usize, usize),
    to: (usize, usize),
    every: usize,
    work: &mut Work<'_>,
) -> Option<Edges> {
    // one row in `every` whole, and of the others one pixel in `every`
    let area = to.0.checked_sub(from.0)? * to.1.checked_sub(from.1)?;
    work.add((area / every * (2 * every - 1) / every) as u64);
    if work.is_past() {
        return None;
    }
    let edges = Edges::of(image, from, to, every)?;
    work.add(WORK_A_POINT * edges.list.len() as u64);
    Some(edges)
}

/// The grid of a finder pattern, by the two others its timing patterns lead to.
pub(super) struct Led {
    /// The modules along a side of it.
    pub(super) size: usize,
    /// Which of the others is beside the first, and which below.
    pub(super) beside: usize,
    pub(super) below: usize,
}

/// What a timing pattern leads to.
enum End {
    /// One of the other finder patterns, and the modules along a side of the
    /// grid they share.
    At(usize, usize),
    Nowhere,
    /// Out of the part of the image whose edges are known.
    Out,
}

/// The grid the finder pattern with these `corners` is the first of, by where
/// its timing patterns end: both at one of the patterns whose middles are
/// `others`, as many modules away. `None` when it is the first of none.
pub(super) fn led(
    image: Bitmap<'_>,
    corners: &[Point; 4],
    others: &[Point],
    work: &mut Work<'_>,
) -> Option<Led> {
    #[cfg(test)]
    LED.set(LED.get() + 1);
    let mut part = Part::around(image, corners, STRIP, work)?;
    (0..4).find_map(|turn| {
        let mut corners = *corners;
        corners.rotate_left(turn);
        let [first, second, third, fourth] = corners;
        let (beside, size) = part.end(image, &corners, others, work)?;
        // the other way round, what is below is beside
        let turned = [first, fourth, third, second];
        let (below, same) = part.end(image, &turned, others, work)?;
        (size == same && beside != below).then_some(Led {
            size,
            beside,
            below,
        })
    })
}

/// The part of an image around a finder pattern, as far as it was looked at.
struct Part {
    edges: Edges,
    middle: At,
    /// How far from the middle it goes, in modules and in pixels.
    modules: f64,
    pixels: f64,
}

impl Part {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "cut to the image, whose sides are exact"
    )]
    fn around(
        image: Bitmap<'_>,
        corners: &[Point; 4],
        modules: f64,
        work: &mut Work<'_>,
    ) -> Option<Self> {
        let module = middle_of(corners);
        let ways = [module.along, module.down];
        let side = ways.map(|way| way.0.abs().max(way.1.abs()));
        let pixels = modules * f64::max(side[0], side[1]);
        let part = |at: f64, length: usize| {
            let held = |at: f64| at.clamp(0.0, length as f64) as usize;
            (held(at - pixels), held(at + pixels))
        };
        let (left, right) = part(module.middle.0, image.width());
        let (top, bottom) = part(module.middle.1, image.height());
        let every = apart(std::slice::from_ref(corners));
        Some(Self {
            edges: edges_in(image, (left, top), (right, bottom), every, work)?,
            middle: module.middle,
            modules,
            pixels,
        })
    }

    /// Where the timing pattern ends that starts at the third corner of a
    /// finder pattern and goes the way of its first side ([`End::At`]).
    fn end(
        &mut self,
        image: Bitmap<'_>,
        corners: &[Point; 4],
        others: &[Point],
        work: &mut Work<'_>,
    ) -> Option<(usize, usize)> {
        loop {
            match self.follow(image, corners, others, work) {
                End::At(other, size) => return Some((other, size)),
                End::Nowhere => return None,
                End::Out => *self = Self::around(image, corners, FARTHER * self.modules, work)?,
            }
        }
    }

    /// Follows the timing pattern of [`Part::end`] with the two rows of
    /// modules on each side of it, one column after the other.
    fn follow(
        &self,
        image: Bitmap<'_>,
        corners: &[Point; 4],
        others: &[Point],
        work: &mut Work<'_>,
    ) -> End {
        let Some(start) = pulled(&self.edges, middle_of(corners), work) else {
            return End::Nowhere;
        };
        let (mut last, mut wrong) = ([None; 5], 0);
        for column in 4..=LARGEST - 7 {
            let mut here: [Option<Module>; 5] = [None; 5];
            for row in 0..5_u8 {
                let before = leading(&last, row);
                let above = here[..usize::from(row)].last().and_then(Option::as_ref);
                let first = (column == 4 && row == 0).then_some((&start, (1.0, 1.0)));
                let leads = before.chain(above.map(|module| (module, (0.0, 1.0))));
                let module = mean(leads.chain(first));
                here[usize::from(row)] =
                    module.and_then(|module| pulled(&self.edges, module, work));
            }
            let Some(on) = here[2] else {
                return End::Nowhere;
            };
            let Some(at) = pixel(on.middle).filter(|&at| image.holds(at)) else {
                return End::Nowhere;
            };
            if (on.middle.0 - self.middle.0).abs() + farther(on.along.0, on.down.0) > self.pixels
                || (on.middle.1 - self.middle.1).abs() + farther(on.along.1, on.down.1)
                    > self.pixels
            {
                return End::Out;
            }
            if column >= 7 {
                wrong += usize::from(image.nearest(at) != (column % 2 == 0));
                if wrong > 1 + (column - 7) / 8 {
                    return End::Nowhere;
                }
            }
            // where the first column of another finder pattern may be
            if column >= 14 && column % 4 == 2 {
                work.add(others.len() as u64);
                let (x, y) = on.at(3.0, -3.0);
                let near = 2.25 * (on.along.0 * on.along.0 + on.along.1 * on.along.1);
                let there = others.iter().position(|other| {
                    let (x, y) = (f64::from(other.x) - x, f64::from(other.y) - y);
                    x * x + y * y < near
                });
                if let Some(other) = there {
                    return End::At(other, column + 7);
                }
            }
            last = here;
        }
        End::Nowhere
    }
}

/// How far apart the rows and columns of pixels are that hold [`A_SIDE`]
/// edges along each side of the smallest module of some finder patterns.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a module is smaller than the image"
)]
fn apart(corners: &[[Point; 4]]) -> usize {
    let sides = corners.iter().map(middle_of).flat_map(|module| {
        let length = |way: At| way.0.abs().max(way.1.abs());
        [module.along, module.down].map(length)
    });
    ((sides.fold(f64::MAX, f64::min) / A_SIDE) as usize).max(1)
}

/// The pixel at a place, `None` far out of any image.
#[expect(clippy::cast_possible_truncation, reason = "checked to fit")]
fn pixel(at: At) -> Option<Point> {
    let fits = |v: f64| (-1e6..=1e6).contains(&v);
    (fits(at.0) && fits(at.1)).then(|| Point {
        x: at.0.round() as i32,
        y: at.1.round() as i32,
    })
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]

    use super::{
        At, Bitmap, Edge, Edges, FOLLOWED, LARGEST, Module, Plane, Point, STAY, Work, by, farther,
        leading, led,
    };
    use crate::engine::qr_grid_engine::{self, Decision, decide};
    use crate::engine::{Ends, qr_grids};
    use crate::input::LumaImage;
    use crate::rescue::test_symbols;

    /// The edges looked at are counted, and the rows they were looked for on.
    #[test]
    fn the_edges_between_two_places_are_counted_with_their_rows() {
        let edge = |twice: u16| Edge {
            twice,
            toward: (1, 0),
        };
        let edges = Edges {
            left: 10,
            top: 20,
            rows: vec![0, 3, 3, 5],
            list: [1, 4, 9, 2, 3].map(edge).to_vec(),
        };
        let seen = |from: At, to: At| {
            let mut places = Vec::new();
            let looked = edges.between(from, to, |at, _| places.push(at));
            (looked, places)
        };
        let (looked, places) = seen((10.0, 20.0), (12.0, 22.0));
        assert_eq!(
            places,
            [(10.5, 20.0), (12.0, 19.5), (11.0, 21.5), (11.5, 22.0)]
        );
        assert_eq!(looked, 3 + 4);
        assert_eq!(seen((12.5, 21.0), (13.0, 21.0)), (1, vec![]));
    }

    #[test]
    fn a_place_goes_by_both_ways() {
        let ways = [[1.0, 2.0], [3.0, 4.0]];
        assert_eq!(by(ways, (10.0, 100.0)), (210.0, 430.0));
    }

    /// The plane is the one its table asks for: put back in the table, it
    /// gives the distances.
    #[test]
    fn a_plane_solves_its_table() {
        let mut plane = Plane::default();
        for (weight, at, off) in [
            (1.0, (-2.0, 1.0), 0.5),
            (0.5, (3.0, -1.0), -0.25),
            (2.0, (1.0, 4.0), 1.5),
            (0.25, (-1.0, -3.0), 0.75),
        ] {
            plane.add(weight, at, off);
        }
        let known = plane.products;
        let table = [
            [known[0] + STAY[0], known[1], known[2]],
            [known[1], known[3] + STAY[1], known[4]],
            [known[2], known[4], known[5] + STAY[2]],
        ];
        let solved = plane.solved();
        for (row, off) in table.iter().zip(plane.off) {
            let back: f64 = row.iter().zip(solved).map(|(one, other)| one * other).sum();
            assert!((back - off).abs() < 1e-9, "{back} for {off}");
        }
    }

    /// A page seen as black and white pixels.
    struct Page {
        width: usize,
        black: Vec<bool>,
    }

    impl Page {
        /// Its pixels as bytes of light, and its two sides.
        fn light(&self) -> (Vec<u8>, u32, u32) {
            let light = self.black.iter().map(|&black| if black { 0 } else { 255 });
            let height = self.black.len() / self.width;
            (light.collect(), self.width as u32, height as u32)
        }
    }

    /// The modules of a code, a side of them, and its text.
    struct Code {
        size: usize,
        dark: Vec<bool>,
        text: Vec<u8>,
    }

    fn code_of(version: i16, level: qrcode::EcLevel) -> Code {
        code_saying(
            format!("bent, version {version}").as_bytes(),
            version,
            level,
        )
    }

    fn code_saying(text: &[u8], version: i16, level: qrcode::EcLevel) -> Code {
        let version = qrcode::Version::Normal(version);
        let code = qrcode::QrCode::with_version(text, version, level).unwrap();
        let dark = |&color: &qrcode::Color| color == qrcode::Color::Dark;
        Code {
            size: code.width(),
            dark: code.to_colors().iter().map(dark).collect(),
            text: text.to_vec(),
        }
    }

    /// The code on a page of `width` pixels a side: `at` says which place of
    /// it, in modules, a pixel shows, from the middle of both.
    fn page_of(code: &Code, width: usize, at: impl Fn(f64, f64) -> Option<At>) -> Page {
        let half = (code.size as f64 / 2.0, width as f64 / 2.0);
        let dark = |x: usize, y: usize| {
            let (u, v) = at(x as f64 + 0.5 - half.1, y as f64 + 0.5 - half.1)?;
            let held = |at: f64| {
                let at = (at + half.0).floor();
                (0.0..code.size as f64).contains(&at).then_some(at as usize)
            };
            code.dark.get(held(v)? * code.size + held(u)?).copied()
        };
        let black = (0..width * width)
            .map(|pixel| dark(pixel % width, pixel / width).unwrap_or(false))
            .collect();
        Page { width, black }
    }

    /// A code around a bottle, `module` pixels a module where it faces the
    /// eye. It covers `arc` radians of the bottle, and its rows go down on
    /// both sides by `fall` of how far the surface goes away.
    fn around_a_bottle(code: &Code, module: f64, arc: f64, fall: f64) -> Page {
        let radius = code.size as f64 * module / arc;
        let width = (code.size as f64 * module * 1.3) as usize;
        page_of(code, width, |x, y| {
            let away = 1.0 - (x / radius) * (x / radius);
            (away > 0.0).then(|| {
                let away = radius * (1.0 - away.sqrt());
                (
                    radius * (x / radius).asin() / module,
                    (y - fall * away) / module,
                )
            })
        })
    }

    /// A code on a cloth with waves of `high` modules, `waves` of them along
    /// each side.
    fn on_a_wave(code: &Code, module: f64, high: f64, waves: f64) -> Page {
        let side = code.size as f64 * module;
        page_of(code, (side * 1.3) as usize, |x, y| {
            let wave = |at: f64| high * (at / side * waves * std::f64::consts::TAU).sin();
            Some((x / module + wave(y), y / module + wave(x)))
        })
    }

    /// The pictures of a code the tests below hold the reader to: how much of
    /// the bottle it covers, how far its rows fall, or the waves it is on.
    enum Bend {
        Bottle { arc: f64, fall: f64 },
        Wave { high: f64, waves: f64 },
    }

    impl Bend {
        fn page(&self, code: &Code, module: f64) -> Page {
            match *self {
                Self::Bottle { arc, fall } => around_a_bottle(code, module, arc, fall),
                Self::Wave { high, waves } => on_a_wave(code, module, high, waves),
            }
        }
    }

    /// Codes of versions 2, 5 and 10 around a bottle, seen from the front and
    /// from above, and on a wave. No perspective lies on any of them.
    fn bent() -> Vec<(i16, Bend)> {
        let bottle = |arc, fall| Bend::Bottle { arc, fall };
        let wave = |high, waves| Bend::Wave { high, waves };
        vec![
            (2, bottle(1.8, 0.0)),
            (2, bottle(0.9, 0.4)),
            (2, bottle(1.5, 0.4)),
            (2, wave(0.9, 1.0)),
            (2, wave(1.2, 1.0)),
            (5, bottle(1.2, 0.0)),
            (5, bottle(1.8, 0.0)),
            (5, bottle(1.2, 0.4)),
            (5, wave(0.6, 1.0)),
            (5, wave(1.2, 1.0)),
            (10, bottle(1.2, 0.0)),
            (10, bottle(1.5, 0.0)),
            (10, bottle(1.2, 0.4)),
            (10, wave(0.6, 1.0)),
        ]
    }

    /// Codes that lie flat, or as flat as one perspective allows.
    fn flat() -> Vec<(i16, Bend)> {
        let flat = || Bend::Wave {
            high: 0.0,
            waves: 1.0,
        };
        vec![(1, flat()), (2, flat()), (5, flat()), (10, flat())]
    }

    fn texts(page: &Page) -> Vec<Vec<u8>> {
        let found = qr_grid_engine::read(Bitmap::new(page.width, &page.black)).found;
        found.into_iter().map(|read| read.raw).collect()
    }

    /// The grid of the one code of a page as one perspective puts it, and the
    /// same with its modules followed one by one.
    fn grids(page: &Page) -> (qr_grids::Grid, Option<qr_grids::Grid>) {
        let mut grids = Vec::new();
        let image = Bitmap::new(page.width, &page.black);
        let mut each = |grid: &qr_grids::Grid| {
            grids.push(grid.clone());
            !grid.flat
        };
        qr_grids::find(image, Ends::NEVER, &mut each).bent(&[], each);
        let mut grids = grids.into_iter();
        let (plain, followed) = (grids.next().unwrap(), grids.next());
        assert!(plain.flat && grids.next().is_none());
        (plain, followed)
    }

    fn reads(grid: &qr_grids::Grid) -> bool {
        matches!(decide(&grid.modules), Decision::Read { .. })
    }

    /// The walk alone reads these: the grid of one perspective does not.
    #[test]
    fn a_bent_code_reads() {
        for (at, (version, bend)) in bent().into_iter().enumerate() {
            let code = code_of(version, qrcode::EcLevel::L);
            let page = bend.page(&code, 6.0);
            let (plain, _) = grids(&page);
            assert!(!reads(&plain), "case {at}: one perspective reads it");
            assert_eq!(texts(&page), [code.text], "case {at}, version {version}");
        }
    }

    /// Codes bent so far that their three patterns do not stand as those of a
    /// flat one do: the look for flat codes gives no grid at all.
    fn far_bent() -> Vec<(i16, Bend)> {
        let bottle = |arc, fall| Bend::Bottle { arc, fall };
        let wave = |high, waves| Bend::Wave { high, waves };
        vec![
            (1, bottle(1.2, 0.8)),
            (2, bottle(0.6, 1.2)),
            (2, bottle(1.2, 1.2)),
            (2, bottle(1.8, 0.8)),
            (2, wave(0.6, 1.0)),
            (5, bottle(1.2, 1.2)),
            (5, bottle(2.1, 0.8)),
            (5, wave(2.4, 1.0)),
            (10, bottle(1.2, 0.8)),
            (10, bottle(2.1, 0.8)),
            (10, wave(3.0, 1.0)),
            (10, wave(3.0, 1.5)),
            (20, bottle(1.5, 0.8)),
            (20, wave(4.0, 1.5)),
        ]
    }

    /// A bent code that reads where a pixel is held to what is near is a code
    /// read: a lamp at the edge of the page has none of it read again.
    #[test]
    fn a_bent_code_beside_a_lamp_reads_once() {
        for (version, bend) in [bent().swap_remove(0), bent().swap_remove(6)] {
            let code = code_of(version, qrcode::EcLevel::L);
            let page = bend.page(&code, 6.0);
            let light = page.black.iter().enumerate().map(|(at, &black)| {
                let paper = if at % page.width < 6 { 255 } else { 60 };
                if black { 20 } else { paper }
            });
            let height = page.black.len() / page.width;
            let luma = LumaImage::new(light.collect(), page.width as u32, height as u32);
            let image = Bitmap::new(page.width, &page.black);
            let left = qr_grids::find_again(image, Ends::NEVER, u64::MAX, &[], |_| false);
            assert_eq!(left.patterns.len(), 3, "version {version}");
            let (reads, _, cut) =
                qr_grid_engine::read_near(&luma, u64::MAX, &left.patterns, &[], Ends::NEVER);
            let raws: Vec<_> = reads.iter().map(|read| &read.raw).collect();
            assert_eq!((raws, cut), (vec![&code.text], false), "version {version}");
            assert!(
                reads[0].corners.is_none(),
                "a read of a grid that is not flat"
            );
        }
    }

    /// The timing patterns lead from one pattern to the two others, and the
    /// walk reads what lies between: one grid, laid once.
    #[test]
    fn a_code_bent_far_is_found_by_its_timing_patterns() {
        for (at, (version, bend)) in far_bent().into_iter().enumerate() {
            let code = code_of(version, qrcode::EcLevel::L);
            let page = bend.page(&code, 6.0);
            let mut grids = Vec::new();
            let mut each = |grid: &qr_grids::Grid| {
                grids.push(grid.flat);
                reads(grid)
            };
            let image = Bitmap::new(page.width, &page.black);
            qr_grids::find(image, Ends::NEVER, &mut each).bent(&[], each);
            assert_eq!(grids, [false], "case {at}, version {version}");
            assert_eq!(texts(&page), [code.text], "case {at}, version {version}");
        }
    }

    /// The next column goes by the one before, by the same row and the two
    /// beside it: a row farther away says less of where a bent one goes.
    #[test]
    fn a_module_is_led_to_by_the_three_nearest_of_the_column_before() {
        let module = |row: u8| Module {
            middle: (0.0, f64::from(row)),
            ..Module::default()
        };
        let mut last = [0, 1, 2, 3, 4].map(|row| Some(module(row)));
        let ways = |last: &[Option<Module>; 5], row: u8| -> Vec<(f64, At)> {
            let leads = leading(last, row);
            leads.map(|(module, way)| (module.middle.1, way)).collect()
        };
        assert_eq!(ways(&last, 0), [(0.0, (1.0, 0.0)), (1.0, (1.0, -1.0))]);
        assert_eq!(
            ways(&last, 2),
            [(1.0, (1.0, 1.0)), (2.0, (1.0, 0.0)), (3.0, (1.0, -1.0))]
        );
        assert_eq!(ways(&last, 4), [(3.0, (1.0, 1.0)), (4.0, (1.0, 0.0))]);
        last[2] = None;
        assert_eq!(ways(&last, 3), [(3.0, (1.0, 0.0)), (4.0, (1.0, -1.0))]);
    }

    /// Where the timing patterns of a grid of `size` modules lead, each of them
    /// so wide and so high, turned by so many degrees and drawn with nothing but
    /// them and its finder patterns: the modules a side, and which of the two
    /// others each of them ends at.
    fn led_of(size: usize, (wide, high): At, degrees: f64) -> Option<(usize, usize, usize)> {
        let far = size - 7;
        let dark = |at: usize| {
            let (x, y) = (at % size, at / size);
            let pattern = |left: usize, top: usize| {
                let (x, y) = (x.checked_sub(left)?, y.checked_sub(top)?);
                let ring = x.abs_diff(3).max(y.abs_diff(3));
                (ring <= 4).then_some(ring != 2 && ring != 4)
            };
            let patterns = pattern(0, 0).or(pattern(far, 0)).or(pattern(0, far));
            patterns.unwrap_or((x == 6 && y % 2 == 0) || (y == 6 && x % 2 == 0))
        };
        let code = Code {
            size,
            dark: (0..size * size).map(dark).collect(),
            text: Vec::new(),
        };
        let (sin, cos) = degrees.to_radians().sin_cos();
        let width = ((size + 8) as f64 * wide.max(high) * 1.5) as usize;
        let page = page_of(&code, width, |x, y| {
            Some(((x * cos + y * sin) / wide, (y * cos - x * sin) / high))
        });
        // so many modules from the first corner of the grid
        let at = |x: f64, y: f64| {
            let half = (size as f64 / 2.0, width as f64 / 2.0);
            let (u, v) = ((x - half.0) * wide, (y - half.0) * high);
            Point {
                x: (half.1 + u * cos - v * sin).round() as i32,
                y: (half.1 + u * sin + v * cos).round() as i32,
            }
        };
        let corners = [at(0.0, 0.0), at(7.0, 0.0), at(7.0, 7.0), at(0.0, 7.0)];
        let middle = far as f64 + 3.5;
        let others = [at(middle, 3.5), at(3.5, middle)];
        let image = Bitmap::new(page.width, &page.black);
        let mut work = Work::of(width * width, Ends::NEVER);
        let led = led(image, &corners, &others, &mut work)?;
        Some((led.size, led.beside, led.below))
    }

    /// The largest code is version 40, of 177 modules a side: a timing pattern
    /// that goes on past them leads nowhere.
    #[test]
    fn a_timing_pattern_leads_no_farther_than_the_largest_code_is_long() {
        assert_eq!(led_of(LARGEST, (4.0, 4.0), 0.0), Some((LARGEST, 0, 1)));
        assert_eq!(led_of(LARGEST + 4, (4.0, 4.0), 0.0), None);
    }

    /// The part around a pattern that is looked at first ends at twenty modules
    /// of its middle, across as well as down: a timing pattern that goes on past
    /// it is followed in a larger one, whichever way it runs, and whichever of
    /// the two of a grid is the longer one.
    #[test]
    fn a_timing_pattern_is_followed_past_the_first_part_at_any_turn() {
        for degrees in [
            0.0, 30.0, 45.0, 60.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0,
        ] {
            for size in [45, 97] {
                for module in [(6.0, 6.0), (5.0, 10.0), (10.0, 5.0)] {
                    let led = led_of(size, module, degrees);
                    let case = format!("{size} modules of {module:?}, {degrees} degrees");
                    assert_eq!(led, Some((size, 0, 1)), "{case}");
                }
            }
        }
        // four modules, however the two ways of one lie
        assert_eq!(farther(3.0, -2.0), 20.0);
        assert_eq!(farther(-1.0, 2.0), 12.0);
    }

    /// The timing pattern of a printed code has its stains: one module in
    /// eight may be of the wrong colour past the first ones, and one more.
    #[test]
    fn a_stained_timing_pattern_still_leads_to_the_other_patterns() {
        let mut code = code_of(5, qrcode::EcLevel::L);
        for column in [18, 22] {
            for at in [6 * code.size + column, column * code.size + 6] {
                code.dark[at] = !code.dark[at];
            }
        }
        let page = around_a_bottle(&code, 6.0, 1.2, 1.2);
        assert_eq!(texts(&page), [code.text]);
    }

    /// Its read says where the code is and what it is, and gives the score no
    /// corners to measure the patterns of a flat code from, nor the errors of
    /// its walk for those of the code. A score cell does not ask for it at all.
    #[test]
    fn a_bent_read_frames_no_flat_grid() {
        let code = code_of(5, qrcode::EcLevel::L);
        let page = around_a_bottle(&code, 6.0, 1.2, 0.4);
        let image = Bitmap::new(page.width, &page.black);
        let found = qr_grid_engine::read(image).found;
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].corners, None);
        assert!(found[0].masked_stream.is_none() && found[0].mask.is_some());
        assert_eq!(
            (found[0].version, found[0].ec),
            (Some(5), Some(crate::report::EcLevel::L))
        );
        assert!(found[0].location.is_some() && found[0].matrix_region.is_some());
        let (flat, _) = qr_grid_engine::read_flat(image, Ends::NEVER);
        assert!(flat.found.is_empty());
    }

    /// And not by the error correction: every module it follows is the one
    /// drawn there, and the corners it gives are those of the code.
    #[test]
    fn every_module_of_a_bent_code_is_found_at_its_place() {
        for (at, (version, bend)) in bent().into_iter().enumerate() {
            let code = code_of(version, qrcode::EcLevel::L);
            let (_, followed) = grids(&bend.page(&code, 6.0));
            let modules = followed.unwrap().modules;
            let wrong = (0..code.size * code.size)
                .filter(|&at| modules.dark(at / code.size, at % code.size) != code.dark[at])
                .count();
            assert_eq!(wrong, 0, "case {at}, version {version}");
        }
    }

    /// The corners of a code around a bottle, one module past its last ones
    /// as [`Grid::bounds`] has them, where the bottle puts them.
    ///
    /// [`Grid::bounds`]: qr_grids::Grid
    #[test]
    fn the_corners_of_a_bent_code_are_its_own() {
        let (module, arc, fall) = (6.0, 1.2, 0.4);
        let code = code_of(5, qrcode::EcLevel::L);
        let page = around_a_bottle(&code, module, arc, fall);
        let (_, followed) = grids(&page);
        let half = code.size as f64 / 2.0;
        let radius = code.size as f64 * module / arc;
        let place = |u: f64, v: f64| {
            let turn = u * module / radius;
            let away = radius * (1.0 - turn.cos());
            let middle = page.width as f64 / 2.0;
            (
                middle + radius * turn.sin(),
                middle + v * module + fall * away,
            )
        };
        let far = half + 1.0;
        let corners = [(-half, -half), (far, -half), (far, far), (-half, far)];
        for (at, (u, v)) in followed.unwrap().bounds.into_iter().zip(corners) {
            let (x, y) = place(u, v);
            let off = (f64::from(at.x) - x).abs().max((f64::from(at.y) - y).abs());
            assert!(off < 0.7 * module, "{off} pixels");
        }
    }

    /// A code that reads where one perspective puts it costs no walk at all;
    /// a bent one costs one. Counted, not timed.
    #[test]
    fn a_flat_code_is_not_followed() {
        for (cases, walks) in [(flat(), 0), (bent(), 1)] {
            for (version, bend) in cases {
                let code = code_of(version, qrcode::EcLevel::L);
                let page = bend.page(&code, 6.0);
                FOLLOWED.set(0);
                assert_eq!(texts(&page), [code.text], "version {version}");
                assert_eq!(FOLLOWED.get(), walks, "version {version}");
            }
        }
    }

    /// Nor does a pass of both engines follow a bent code that the other one
    /// read: each code is read once, and the walks are for those that rxing
    /// does not read. Counted, not timed.
    #[cfg(feature = "engine-rxing")]
    #[test]
    fn a_bent_code_that_rxing_reads_is_not_followed() {
        use crate::engine::{FormatFilter, decode_filtered};
        use crate::report::{EngineKind, Symbology};
        let mut by_rxing = 0;
        let cases: Vec<_> = bent().into_iter().chain(far_bent()).collect();
        for (at, (version, bend)) in cases.iter().enumerate() {
            let code = code_of(*version, qrcode::EcLevel::L);
            let page = bend.page(&code, 6.0);
            let (light, width, height) = page.light();
            let luma = crate::input::LumaImage::new(light, width, height);
            FOLLOWED.set(0);
            let pass = decode_filtered(&luma, FormatFilter::Only(Symbology::QrCode));
            let walks = FOLLOWED.get();
            assert_eq!(pass.detections.len(), 1, "case {at}");
            assert_eq!(pass.detections[0].raw, code.text, "case {at}");
            let ours = pass.detections[0].engine == EngineKind::QrGrid;
            assert_eq!(walks, usize::from(ours), "case {at}");
            by_rxing += usize::from(!ours);
        }
        assert_eq!((by_rxing, cases.len()), (3, 28));
    }

    /// The edges of large modules are looked for along one row and one column
    /// in a few, and count for that much of the search's work: with one in
    /// four, a row whole and a pixel in four of the three others, 7 in 16.
    #[test]
    fn edges_looked_for_one_row_in_four_take_that_much_of_the_work() {
        let black = vec![false; 256 * 256];
        // the pixels of the smallest image whose share of the work is enough
        let least = |every: usize| {
            (1..=black.len()).find(|&pixels| {
                let work = &mut super::Work::of(pixels, Ends::NEVER);
                let image = Bitmap::new(256, &black);
                super::edges_in(image, (0, 0), (256, 256), every, work).is_some()
            })
        };
        let (all, one_in_four) = (least(1).unwrap(), least(4).unwrap());
        assert!(
            (16 * one_in_four).abs_diff(7 * all) <= 16,
            "{one_in_four} pixels, {all} for every row"
        );
    }

    /// A box that goes far out of the image holds the edges of all of it,
    /// however far.
    #[test]
    fn a_box_far_out_of_the_image_holds_its_edges() {
        let black: Vec<bool> = (0..64)
            .map(|at| (2..6).contains(&(at % 8)) && (2..6).contains(&(at / 8)))
            .collect();
        let edges = super::Edges::of(Bitmap::new(8, &black), (0, 0), (8, 8), 1).unwrap();
        let held = |to: f64| {
            let mut places = Vec::new();
            let looked = edges.between((-to, -to), (to, to), |at, _| places.push(at));
            (looked, places)
        };
        let all = held(8.0);
        assert_eq!(all.1.len(), 16);
        for far in [1e6, 1e19, 1e300, f64::INFINITY] {
            assert_eq!(held(far), all, "{far}");
        }
    }

    /// But a bent code is followed when what rxing read of it spends the
    /// correction, which a scan does not publish: with each module at its
    /// place, it reads inside the reserve. Counted, not timed.
    #[cfg(feature = "engine-rxing")]
    #[test]
    fn a_bent_code_whose_other_read_is_refused_is_followed() {
        use crate::engine::{FormatFilter, decode_filtered};
        use crate::report::{EngineKind, Symbology};
        use crate::rescue::Margin;
        let bottle = |arc, fall| Bend::Bottle { arc, fall };
        for (version, level, bend) in [
            (1, qrcode::EcLevel::L, bottle(1.6, 0.2)),
            (1, qrcode::EcLevel::M, bottle(0.6, 0.6)),
            (2, qrcode::EcLevel::L, bottle(1.2, 0.2)),
        ] {
            let code = code_saying(b"bent page", version, level);
            let (light, width, height) = bend.page(&code, 6.0).light();
            let luma = crate::input::LumaImage::new(light.clone(), width, height);
            FOLLOWED.set(0);
            let pass = decode_filtered(&luma, FormatFilter::Only(Symbology::QrCode));
            assert_eq!(FOLLOWED.get(), 1, "version {version}, {level:?}");
            let [other, ours] = &pass.detections[..] else {
                panic!("version {version}, {level:?}: {:?}", pass.detections);
            };
            assert_eq!(
                (other.engine, other.margin),
                (EngineKind::Rxing, Margin::Known(-1))
            );
            assert_eq!(ours.engine, EngineKind::QrGrid);
            assert!(ours.margin.within_reserve());
            assert_eq!((&other.raw, &ours.raw), (&code.text, &code.text));
            // so the scan publishes it, with what both readers read
            let input = crate::ImageInput::luma8(&light, width, height);
            let report = crate::Scanner::default().scan(input).unwrap();
            assert_eq!(report.detections.len(), 1);
            assert_eq!(report.detections[0].content.raw, code.text);
        }
    }

    /// The modules of a version 1 at level L with `wrong` wrong codewords:
    /// it has room for three, one of them held back to tell a wrong read.
    fn damaged(wrong: usize) -> Code {
        let (version, level) = (qrcode::Version::Normal(1), qrcode::EcLevel::L);
        let wrong: Vec<usize> = (3..3 + wrong).collect();
        // byte mode, four bytes, then "bent" and the end of the stream
        let stream = [0x40, 0x46, 0x26, 0x56, 0xE7, 0x40];
        let (colors, _) = test_symbols::codeword_colors(version, level, &stream, &wrong);
        Code {
            size: 21,
            dark: colors.iter().map(|&at| at == qrcode::Color::Dark).collect(),
            text: b"bent".to_vec(),
        }
    }

    /// The deep stage of a scan follows no code: the attempts before it have.
    /// Counted, not timed, on a bent code too damaged for any of them.
    #[test]
    fn the_deep_stage_follows_no_code() {
        let bend = Bend::Bottle {
            arc: 1.5,
            fall: 0.4,
        };
        let (light, width, height) = bend.page(&damaged(12), 6.0).light();
        let walks = |deep| {
            let mut config = crate::ScanConfig::full();
            (config.budget_ms, config.deep) = (None, deep);
            let scanner = crate::Scanner::builder().profile(crate::ScanProfile::Custom(config));
            FOLLOWED.set(0);
            let input = crate::ImageInput::luma8(&light, width, height);
            let report = scanner.build().scan(input).unwrap();
            assert_eq!(report.detections.len(), 0);
            let tried = |name: &str| {
                let stage = report.trace.stages.iter().find(|stage| stage.stage == name);
                stage.map_or(0, |stage| stage.transforms_tried)
            };
            (FOLLOWED.get(), tried("enhance"), tried("deep"))
        };
        let (shallow, enhanced, none) = walks(false);
        assert!(shallow > 0 && enhanced > 0 && none == 0, "{shallow} walks");
        let (whole, _, deep) = walks(true);
        assert!(deep > 0);
        assert_eq!(whole, shallow);
    }

    /// A walk that leaves as many wrong codewords as the correction has room
    /// for gives no read, and no candidate for another one: what the margin
    /// of a small code protects from is not waited for here.
    #[test]
    fn a_bent_code_that_spends_its_correction_is_not_read() {
        let bend = Bend::Bottle {
            arc: 1.5,
            fall: 0.4,
        };
        for (wrong, margin) in [(0, 2), (2, 0), (3, -1)] {
            let code = damaged(wrong);
            let page = bend.page(&code, 6.0);
            let (plain, followed) = grids(&page);
            assert!(!reads(&plain), "{wrong} wrong: one perspective reads it");
            match decide(&followed.unwrap().modules) {
                Decision::Read { margin: known, .. } => assert_eq!(known, margin),
                other => panic!("{wrong} wrong: {other:?}"),
            }
            let read: Vec<Vec<u8>> = (margin >= 0).then_some(code.text).into_iter().collect();
            assert_eq!(texts(&page), read, "{wrong} wrong");
        }
    }

    /// Three finder patterns and their timing patterns with nothing but noise
    /// between them, on a flat page and on two bent ones: a grid is laid and
    /// followed on nearly all, and none reads.
    #[test]
    fn noise_between_three_patterns_does_not_read() {
        let mut grain = 0x9E37_79B9_7F4A_7C15_u64;
        let mut walks = [0; 3];
        for round in 0..600 {
            let mut code = code_of([1, 1, 2, 3][round % 4], qrcode::EcLevel::L);
            let size = code.size;
            for at in 0..size * size {
                let (x, y) = (at % size, at / size);
                let held = (x < 8 || x >= size - 8) && y < 8 || x < 8 && y >= size - 8;
                if held || x == 6 || y == 6 {
                    continue;
                }
                grain ^= grain << 13;
                grain ^= grain >> 7;
                grain ^= grain << 17;
                code.dark[at] = grain >> 40 & 1 == 1;
            }
            // the last one so far that no flat grid is laid
            let kind = round / 4 % 3;
            let (arc, fall) = [(0.01, 0.4), (1.2, 0.4), (0.9, 1.2)][kind];
            let page = Bend::Bottle { arc, fall }.page(&code, 5.0);
            FOLLOWED.set(0);
            assert_eq!(texts(&page), Vec::<Vec<u8>>::new());
            walks[kind] += FOLLOWED.get();
        }
        assert!(walks.iter().all(|&walks| walks > 150), "{walks:?} walks");
    }
}
