//! The outline of a printed copy of a QR Code, laid on the picture itself
//! (spec/01 § Occurrences).
//!
//! A reader measures a symbol in the image it reads: black and white, often a
//! smaller copy of the picture, its corners to a pixel of it. That is close
//! enough to read every square, and as far from the true corner as such a
//! pixel is wide.
//!
//! The function patterns say more. The three finders, the two timing lines and
//! the alignment patterns are drawn the same in every symbol of a version, so
//! where each of their edges should lie is known: a few hundred of them. Each
//! is looked for in the picture, across half a square on both sides, at a part
//! of a pixel, where the light is half way between the two squares it parts:
//! so an uneven light moves none. The outline goes where they lie together,
//! and they are looked for again from there.
//!
//! The timing lines repeat every two squares: an outline two squares off
//! agrees with half of what is looked at. So the edges do not vote together.
//! Each finder has to agree by itself, and so does the alignment pattern near
//! the fourth corner, which no finder holds. Where one does not, the outline
//! stays the reader's: a symbol that bends with what it is printed on, one
//! whose finders are drawn round, a corner that something hides.
//!
//! The two sides that meet at the fourth corner have no pattern of their own,
//! and they are not used to lay the outline. They judge it: where their dark
//! squares end farther from it than from the outline of the reader, that one
//! stays. A version 1 has no alignment pattern, so nothing but these two sides
//! says where its fourth corner is: far from where the reader has it, both have
//! to end on the outline.
//!
//! Nothing is read here, and nothing but the outline changes.

use crate::engine::occurrence::{Footprint, Kind};
use crate::input::LumaImage;
use crate::matrix::version_db::alignment_centers;
use crate::report::Point;
use crate::surface;

/// The edges looked for each time a report is made, for all of its copies: past
/// them, a copy keeps the outline of its reader. A copy is looked at twice at
/// least before it moves: 341 copies of a version 1 spend them, 32 of a version
/// 40 whose version no reader measured, and fewer in a picture that is blurred.
const MOST_EDGES: usize = 1 << 17;

/// How many of them are looked for whatever the time is, for the copies read
/// first: about five copies whatever their version, some thirty of a version 1
/// that a reader measured. A camera shows a few codes at once, it often reads
/// one without its version, and this outline is what frames them on its screen.
const EDGES_ANYWAY: usize = 1 << 14;

/// What finding the version of a copy counts for, in edges.
const EDGES_A_VERSION: usize = 1_500;

/// How often the edges of a copy are looked for, at most.
const ROUNDS: usize = 8;

/// The outline is laid once a round moves no corner by more, in squares.
const SETTLED: f64 = 0.02;

/// An edge lies on the outline when it is found this close, in squares.
const LIES: f64 = 0.25;

/// The edges closer than this, in squares, always count in the outline.
const CLOSE: f64 = 0.075;

/// The part of the edges of a finder that lie on the outline, at least.
const ON_A_FINDER: f64 = 0.85;

/// The part of those of the alignment pattern near the fourth corner, which
/// has fewer.
const ON_A_SMALL_MARK: f64 = 0.75;

/// How far the edges of a finder lie from the outline on the whole, at most, in
/// squares: twice as much for the alignment pattern near the fourth corner.
const EVEN: f64 = 0.05;

/// How far from its middle a pattern turned from the outline is as far from it
/// as one that lies beside it may be, in squares.
const TURN: f64 = 2.0;

/// The edges of a finder inside the picture, at least, of the sixty.
const FEWEST: f64 = 40.0;

/// The outline of the reader is kept when no corner of the one laid is farther
/// from it, in pixels: both then say the same.
const SAME: f64 = 1.0 / 32.0;

/// A corner is laid to one part of a pixel in so many: finer than what a
/// picture shows, and a corner on a whole pixel is on a whole pixel.
const PARTS: f64 = 64.0;

/// The farthest a corner may be from where the reader has it, in squares.
const FARTHEST: f64 = 4.0;

/// The last squares of the two sides that meet at the fourth corner, which say
/// where the symbol ends there.
const LAST: usize = 10;

/// The dark ones among them, at least, for a side to say it.
const DARK_ONES: usize = 3;

/// Fewest grey levels between the two tones of a finder.
const LEAST_CONTRAST: f64 = 16.0;

/// The part of the contrast of the finders that the light changes by at an
/// edge, at least, to be one.
const LEAST_STEP: f64 = 0.3;

/// The line across an edge is halved to this part of a pixel. The light is then
/// even enough along what is left to say where it is half way.
const HALVED_TO: f64 = 0.25;

/// What an edge belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mark {
    /// A finder pattern: the first, the one beside it, the one below.
    Finder(usize),
    Timing,
    Alignment,
    /// The alignment pattern nearest to the fourth corner.
    Fourth,
}

/// An edge between two squares of the function patterns, one square long.
#[derive(Debug, Clone, Copy)]
struct Edge {
    mark: Mark,
    /// Its middle, in squares from the first corner.
    u: f64,
    v: f64,
    /// It parts two squares of a row, and not two of a column.
    in_a_row: bool,
    /// How far it is from the middle of its pattern, along its own way.
    aside: f64,
    /// The square past it is drawn dark, and the one before it light.
    dark_past: bool,
}

/// Every edge between two squares of the function patterns of a symbol, `size`
/// squares a side. Around a finder, the squares past the symbol are light too.
fn edges(size: usize) -> Vec<Edge> {
    let mut all = Vec::with_capacity(512);
    let far = size - 7;
    for (finder, (left, top)) in [(0, 0), (far, 0), (0, far)].into_iter().enumerate() {
        for (from, to, dark_inside) in [(0, 7, true), (1, 6, false), (2, 5, true)] {
            square(
                &mut all,
                Mark::Finder(finder),
                (left, top),
                (from, to),
                dark_inside,
            );
        }
    }
    for at in 8..=size - 8 {
        let (at, dark_past) = (number(at), at % 2 == 0);
        for in_a_row in [true, false] {
            let (u, v) = if in_a_row { (at, 6.5) } else { (6.5, at) };
            all.push(Edge {
                mark: Mark::Timing,
                u,
                v,
                in_a_row,
                aside: 0.0,
                dark_past,
            });
        }
    }
    let centers = alignment_centers((size - 17) / 4);
    for &column in centers {
        for &row in centers {
            // the finders stand at three of the corners
            if [(6, 6), (6, far), (far, 6)].contains(&(column, row)) {
                continue;
            }
            let mark = if column.min(row) == size - 7 {
                Mark::Fourth
            } else {
                Mark::Alignment
            };
            let (left, top) = (column - 2, row - 2);
            square(&mut all, mark, (left, top), (1, 4), false);
            square(&mut all, mark, (left, top), (2, 3), true);
        }
    }
    all
}

/// The edges of the square drawn from `from` to `to` in both ways, from the
/// first corner of its pattern.
fn square(
    all: &mut Vec<Edge>,
    mark: Mark,
    (left, top): (usize, usize),
    (from, to): (usize, usize),
    dark_inside: bool,
) {
    for along in from..to {
        for (across, dark_past) in [(from, dark_inside), (to, !dark_inside)] {
            for in_a_row in [true, false] {
                let (column, row) = if in_a_row {
                    (number(left + across), number(top + along) + 0.5)
                } else {
                    (number(left + along) + 0.5, number(top + across))
                };
                all.push(Edge {
                    mark,
                    u: column,
                    v: row,
                    in_a_row,
                    aside: number(along) + 0.5 - number(from + to) / 2.0,
                    dark_past,
                });
            }
        }
    }
}

/// A number of squares: 177 at most, and one of pixels in an image.
#[expect(
    clippy::cast_precision_loss,
    reason = "a side of a symbol or of an image, far under 2^52"
)]
fn number(of: usize) -> f64 {
    of as f64
}

/// The projective map of a symbol onto a picture, from squares to pixels, by
/// its nine coefficients: the outline of the symbol goes to four corners.
#[derive(Debug, Clone, Copy)]
struct Place([[f64; 3]; 3]);

/// A point of a picture before its last coordinate divides the two others: a
/// step along a line of the symbol is a step along one of these.
type Before = [f64; 3];

impl Place {
    /// `None` when no such map goes through the corners.
    fn onto(corners: [(f64, f64); 4], size: f64) -> Option<Self> {
        let [first, second, third, fourth] = corners;
        let less = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0, a.1 - b.1);
        let across = |a: (f64, f64), b: (f64, f64)| a.0 * b.1 - a.1 * b.0;
        let (beside, below) = (less(second, third), less(fourth, third));
        let rest = less(less(first, second), less(fourth, third));
        let over = across(beside, below);
        if !over.is_finite() || over.abs() < 1e-9 {
            return None;
        }
        let shrinks = [across(rest, below) / over, across(beside, rest) / over];
        let row = |first: f64, second: f64, fourth: f64| {
            [
                (second - first + shrinks[0] * second) / size,
                (fourth - first + shrinks[1] * fourth) / size,
                first,
            ]
        };
        Some(Self([
            row(first.0, second.0, fourth.0),
            row(first.1, second.1, fourth.1),
            [shrinks[0] / size, shrinks[1] / size, 1.0],
        ]))
    }

    fn before(&self, u: f64, v: f64) -> Before {
        self.0
            .map(|[along, down, still]| along * u + down * v + still)
    }

    /// Where a point of the symbol lies; `None` past the horizon.
    fn at(&self, u: f64, v: f64) -> Option<(f64, f64)> {
        seen(self.before(u, v))
    }
}

/// The point itself.
fn seen([x, y, over]: Before) -> Option<(f64, f64)> {
    (over > 1e-9).then(|| (x / over, y / over))
}

/// What was found of an edge.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Look {
    /// A square beside it lies outside the picture.
    Outside,
    /// The light does not change as it is drawn to, within half a square.
    Nothing,
    /// It lies this far past where the outline has it, in squares.
    Off(f64),
}

/// The picture, and what the finders of a copy say of its light.
#[derive(Debug, Clone, Copy)]
struct Light<'a> {
    picture: &'a LumaImage,
    reversed: bool,
    /// The grey levels the light changes by at an edge, at least.
    least: f64,
}

/// The grey of a picture around a point, in pixel-edge coordinates: `None`
/// outside.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped to the sides of the picture"
)]
fn grey(picture: &LumaImage, (x, y): (f64, f64)) -> Option<f64> {
    let (wide, high) = (f64::from(picture.width()), f64::from(picture.height()));
    if !((0.0..=wide).contains(&x) && (0.0..=high).contains(&y)) {
        return None;
    }
    // from the edges of the pixels to their middles
    let (x, y) = ((x - 0.5).max(0.0), (y - 0.5).max(0.0));
    let (column, row) = (x as usize, y as usize);
    let (right, down) = (x - number(column), y - number(row));
    let width = picture.width() as usize;
    let last = (picture.height() as usize).saturating_sub(1);
    let line = |row: usize| {
        let from = row * width + column;
        let line = picture.data().get(from..(row + 1) * width)?;
        let here = f64::from(*line.first()?);
        let beside = line.get(1).map_or(here, |&beside| f64::from(beside));
        Some(here + (beside - here) * right)
    };
    let above = line(row)?;
    let below = line((row + 1).min(last))?;
    Some(above + (below - above) * down)
}

impl<'a> Light<'a> {
    /// What the three finders say of the light where the outline has them.
    /// `None` when they do not say the same, or show no contrast.
    fn of(picture: &'a LumaImage, place: &Place, size: usize) -> Option<Self> {
        let far = size - 7;
        let mut said: Option<(bool, f64)> = None;
        for (left, top) in [(0, 0), (far, 0), (0, far)] {
            let mut greys = Vec::with_capacity(49);
            for row in 0..7 {
                for column in 0..7 {
                    let (u, v) = (number(left + column) + 0.5, number(top + row) + 0.5);
                    greys.extend(place.at(u, v).and_then(|at| grey(picture, at)));
                }
            }
            let middle = place.at(number(left) + 3.5, number(top) + 3.5)?;
            let middle = grey(picture, middle)?;
            greys.sort_unstable_by(f64::total_cmp);
            let tenth = greys.len() / 10;
            let (dark, light) = (*greys.get(tenth)?, *greys.get(greys.len() - 1 - tenth)?);
            if light - dark < LEAST_CONTRAST {
                return None;
            }
            let reversed = middle > f64::midpoint(dark, light);
            let contrast = match said {
                Some((other, _)) if other != reversed => return None,
                Some((_, contrast)) => contrast.min(light - dark),
                None => light - dark,
            };
            said = Some((reversed, contrast));
        }
        let (reversed, contrast) = said?;
        Some(Self {
            picture,
            reversed,
            least: LEAST_STEP * contrast,
        })
    }

    /// Where an edge lies along the line across it, from the middle of the
    /// square before it to the middle of the one past it: where the light is
    /// half way between those of the two.
    fn look(&self, place: &Place, edge: &Edge) -> Look {
        let (across, down) = if edge.in_a_row {
            (0.5, 0.0)
        } else {
            (0.0, 0.5)
        };
        let from = place.before(edge.u - across, edge.v - down);
        let to = place.before(edge.u + across, edge.v + down);
        let at = |part: f64| {
            let between = |k: usize| from[k] + (to[k] - from[k]) * part;
            seen([between(0), between(1), between(2)])
        };
        let light = |part: f64| at(part).and_then(|at| grey(self.picture, at));
        let (Some(one), Some(other)) = (at(0.0), at(1.0)) else {
            return Look::Outside;
        };
        let (Some(before), Some(past)) = (light(0.0), light(1.0)) else {
            return Look::Outside;
        };
        let falls = edge.dark_past != self.reversed;
        let over = |light: f64, other: f64| if falls { light - other } else { other - light };
        if over(before, past) < self.least {
            return Look::Nothing;
        }
        // over the middle before the edge, under it past the edge
        let middle = f64::midpoint(before, past);
        let (mut near, mut far) = ((0.0, over(before, middle)), (1.0, over(past, middle)));
        let mut long = apart(one, other);
        while long > HALVED_TO {
            long /= 2.0;
            let half = f64::midpoint(near.0, far.0);
            let Some(light) = light(half) else {
                return Look::Outside;
            };
            let height = over(light, middle);
            if height > 0.0 {
                near = (half, height);
            } else {
                far = (half, height);
            }
        }
        Look::Off(near.0 + (far.0 - near.0) * near.1 / (near.1 - far.1) - 0.5)
    }
}

/// A small change of a symbol, in squares: what a projective map near the one
/// that changes nothing does to a point, by its eight terms.
#[derive(Debug, Clone, Copy)]
struct Change {
    terms: [f64; 8],
    size: f64,
}

impl Change {
    /// The five terms that move a point along a row, or down a column, and how
    /// much each counts for there. The point is given from the middle of the
    /// symbol, whose side is one.
    fn seen_by(u: f64, v: f64, in_a_row: bool) -> [(usize, f64); 5] {
        if in_a_row {
            [(0, 1.0), (1, u), (2, v), (6, u * u), (7, u * v)]
        } else {
            [(3, 1.0), (4, u), (5, v), (6, u * v), (7, v * v)]
        }
    }

    /// The change that brings the outline to where the edges were found, in
    /// the least squares, the ones three times farther than half of them left
    /// aside. `None` when they are too few to say.
    fn to(looks: &[(Edge, Look)], size: f64) -> Option<Self> {
        let found = || {
            looks.iter().filter_map(|(edge, look)| match look {
                Look::Off(off) => Some((edge, *off)),
                Look::Outside | Look::Nothing => None,
            })
        };
        let mut far: Vec<f64> = found().map(|(_, off)| off.abs()).collect();
        far.sort_unstable_by(f64::total_cmp);
        let farthest = (3.0 * far.get(far.len() / 2)?).max(CLOSE);
        let mut sums = [[0.0; 9]; 8];
        for (edge, off) in found().filter(|(_, off)| off.abs() <= farthest) {
            let (u, v) = (edge.u / size - 0.5, edge.v / size - 0.5);
            let terms = Self::seen_by(u, v, edge.in_a_row);
            for (row, by) in terms {
                for (column, with) in terms {
                    sums[row][column] += by * with;
                }
                sums[row][8] += by * off;
            }
        }
        Some(Self {
            terms: solved(sums)?,
            size,
        })
    }

    /// How far it moves a point, along a row or down a column.
    fn moves(&self, u: f64, v: f64, in_a_row: bool) -> f64 {
        let (u, v) = (u / self.size - 0.5, v / self.size - 0.5);
        let terms = Self::seen_by(u, v, in_a_row);
        terms.iter().map(|(term, by)| self.terms[*term] * by).sum()
    }
}

/// The answer of eight equations with eight unknowns, by elimination: each row
/// holds what counts for each unknown, then what they come to together.
fn solved(mut rows: [[f64; 9]; 8]) -> Option<[f64; 8]> {
    for step in 0..8 {
        let most = (step..8).max_by(|&one, &other| {
            let size = |row: usize| rows[row][step].abs();
            size(one).total_cmp(&size(other))
        })?;
        rows.swap(step, most);
        let lead = rows[step];
        if lead[step].abs() < 1e-9 {
            return None;
        }
        for (at, row) in rows.iter_mut().enumerate() {
            let part = row[step] / lead[step];
            if at != step && part != 0.0 {
                for (own, led) in row.iter_mut().zip(lead).skip(step) {
                    *own -= part * led;
                }
            }
        }
    }
    let mut answer = [0.0; 8];
    for (at, (unknown, row)) in answer.iter_mut().zip(rows).enumerate() {
        *unknown = row[8] / row[at];
    }
    Some(answer)
}

/// How the edges of a mark lie on the outline.
#[derive(Debug, Clone, Copy, Default)]
struct Lies {
    /// Those inside the picture.
    looked: f64,
    /// Those found, wherever they are.
    found: f64,
    /// Those found on the outline.
    on: f64,
    /// Down the columns, then along the rows.
    ways: [Way; 2],
}

/// How the edges of a mark that part squares one way lie on the outline, all
/// together.
#[derive(Debug, Clone, Copy, Default)]
struct Way {
    many: f64,
    /// How far they lie past it.
    past: f64,
    /// The same, each counted as far as it is from the middle of the mark, and
    /// what that comes to for one square: how the mark turns.
    turns: f64,
    lever: f64,
}

impl Lies {
    fn add(&mut self, edge: &Edge, look: Option<f64>) {
        self.looked += 1.0;
        if let Some(off) = look {
            self.found += 1.0;
            self.on += f64::from(u8::from(off.abs() < LIES));
            let way = &mut self.ways[usize::from(edge.in_a_row)];
            way.many += 1.0;
            way.past += off;
            way.turns += off * edge.aside;
            way.lever += edge.aside * edge.aside;
        }
    }

    /// Whether the outline lies on the mark: on nearly all of its edges, and
    /// it is neither beside the mark nor turned from it. What blurs a picture
    /// moves the edges of a pattern away from each other or towards each
    /// other, and the pattern stays where it is.
    fn agree(&self, part: f64, even: f64) -> bool {
        let straight = |way: &Way| {
            way.past.abs() <= way.many * even && way.turns.abs() * TURN <= way.lever * even
        };
        self.on >= self.looked * part && self.ways.iter().all(straight)
    }
}

/// Whether the outline lies on the picture once `change` moves it: on each
/// finder by itself, on the alignment pattern nearest to the fourth corner,
/// and on nearly every other edge that shows.
fn agree(looks: &[(Edge, Look)], change: &Change) -> bool {
    let mut finders = [Lies::default(); 3];
    let (mut fourth, mut others) = (Lies::default(), Lies::default());
    for (edge, look) in looks {
        let lies = match edge.mark {
            Mark::Finder(finder) => &mut finders[finder],
            Mark::Fourth => &mut fourth,
            Mark::Timing | Mark::Alignment => &mut others,
        };
        let left = |off: f64| off - change.moves(edge.u, edge.v, edge.in_a_row);
        match look {
            Look::Outside => {}
            Look::Nothing => lies.add(edge, None),
            Look::Off(off) => lies.add(edge, Some(left(*off))),
        }
    }
    let on = |finder: &Lies| finder.looked >= FEWEST && finder.agree(ON_A_FINDER, EVEN);
    finders.iter().all(on)
        && fourth.agree(ON_A_SMALL_MARK, 2.0 * EVEN)
        && others.on >= others.found * ON_A_FINDER
}

/// What lays the outlines of the copies that one report publishes, in their
/// order.
#[derive(Debug)]
pub(crate) struct Outlines<'a> {
    picture: &'a LumaImage,
    /// The edges that may still be looked for.
    left: usize,
}

impl<'a> Outlines<'a> {
    pub(crate) fn on(picture: &'a LumaImage) -> Self {
        Self {
            picture,
            left: MOST_EDGES,
        }
    }

    /// Whether the next copy is laid only in the time that is left: what is looked
    /// for whatever the time is has been.
    pub(crate) fn wait_for_time(&self) -> bool {
        MOST_EDGES - self.left >= EDGES_ANYWAY
    }

    /// Lays the outline of a copy of a QR Code on the picture. It stays as its
    /// reader measured it when it is none, and when what the picture shows
    /// there does not lie on one outline. The version is looked for when no
    /// reader measured it. One text printed in two versions has the version of
    /// one of them. To look for the version of each of its copies was tried: most
    /// of these are then laid, and a few copies of one version no longer are.
    pub(crate) fn lay(&mut self, copy: &mut Footprint, version: Option<u8>) {
        let Some(corners) = self.laid(copy, version) else {
            return;
        };
        let size = (self.picture.width(), self.picture.height());
        let laid = Footprint {
            points: corners.to_vec(),
            ..copy.clone()
        };
        let laid = laid.validated(size);
        if laid.kind == Kind::Quad {
            *copy = laid;
        }
    }

    fn laid(&mut self, footprint: &Footprint, version: Option<u8>) -> Option<[Point; 4]> {
        if footprint.kind != Kind::Quad {
            return None;
        }
        let points = <[Point; 4]>::try_from(footprint.points.as_slice()).ok()?;
        let version = if let Some(version) = version {
            version
        } else {
            self.left = self.left.checked_sub(EDGES_A_VERSION)?;
            surface::likely_version(self.picture, footprint)?
        };
        if !(1..=40).contains(&version) {
            return None;
        }
        let size = usize::from(version) * 4 + 17;
        let start = points.map(|p| (f64::from(p.x), f64::from(p.y)));
        let corners = self.settled(start, size)?;
        let far = |at: usize| apart(start[at], corners[at]);
        let farthest = (0..4).map(far).fold(0.0, f64::max);
        let squares = longest(start) / number(size) * FARTHEST;
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a place in a picture, as every place a report states"
        )]
        let part = |at: f64| ((at * PARTS).round() / PARTS) as f32;
        let point = |(x, y)| Point {
            x: part(x),
            y: part(y),
        };
        let is_better =
            farthest > SAME && farthest <= squares && !self.ends_farther(corners, start, size);
        is_better.then(|| corners.map(point))
    }

    /// Whether one of the two sides that meet at the fourth corner ends farther
    /// from the outline laid than from that of the reader. A sheet that bends a
    /// little may leave every pattern where it should be, and that corner, past
    /// the last of them, somewhere else. A version 1 has no pattern near it: the
    /// outline then follows the sheet as if it were flat, however far that
    /// corner lifts.
    fn ends_farther(&self, laid: [(f64, f64); 4], reader: [(f64, f64); 4], size: usize) -> bool {
        let now = self.ends(laid, size);
        // farther apart, the two do not look at the same squares: the alignment
        // pattern holds the corner, and in a version 1 its two sides have to
        if apart(laid[2], reader[2]) * 2.0 >= longest(reader) / number(size) {
            let ends_there = |end: Option<f64>| end.is_some_and(|end| end <= 2.0 * EVEN);
            return size == 21 && !now.into_iter().all(ends_there);
        }
        let before = self.ends(reader, size);
        now.into_iter().zip(before).any(|(now, before)| {
            now.zip(before)
                .is_some_and(|(now, before)| now > before + EVEN)
        })
    }

    /// How far the last dark squares of those two sides end from an outline, in
    /// squares, the middle one of each side.
    fn ends(&self, corners: [(f64, f64); 4], size: usize) -> [Option<f64>; 2] {
        let seen = Place::onto(corners, number(size))
            .and_then(|place| Some((place, Light::of(self.picture, &place, size)?)));
        [true, false].map(|in_a_row| {
            let (place, light) = seen?;
            let end = |at: usize| {
                let (along, across) = (number(at) + 0.5, number(size));
                let (u, v) = if in_a_row {
                    (across, along)
                } else {
                    (along, across)
                };
                let edge = Edge {
                    mark: Mark::Fourth,
                    u,
                    v,
                    in_a_row,
                    aside: 0.0,
                    dark_past: false,
                };
                match light.look(&place, &edge) {
                    Look::Off(off) => Some(off),
                    Look::Outside | Look::Nothing => None,
                }
            };
            let mut ends: Vec<f64> = (size - LAST..size).filter_map(end).collect();
            ends.sort_unstable_by(f64::total_cmp);
            let middle = ends.get(ends.len() / 2)?;
            (ends.len() >= DARK_ONES).then(|| middle.abs())
        })
    }

    /// The four corners where the edges of the function patterns lie together,
    /// from those of the reader.
    fn settled(&mut self, start: [(f64, f64); 4], size: usize) -> Option<[(f64, f64); 4]> {
        let across = number(size);
        let edges = edges(size);
        let mut corners = start;
        let light = Light::of(self.picture, &Place::onto(start, across)?, size)?;
        for _ in 0..ROUNDS {
            self.left = self.left.checked_sub(edges.len())?;
            let place = Place::onto(corners, across)?;
            let looks: Vec<(Edge, Look)> = edges
                .iter()
                .map(|edge| (*edge, light.look(&place, edge)))
                .collect();
            let change = Change::to(&looks, across)?;
            let mut farthest = 0.0_f64;
            for (corner, (u, v)) in
                corners
                    .iter_mut()
                    .zip([(0.0, 0.0), (across, 0.0), (across, across), (0.0, across)])
            {
                let (along, down) = (change.moves(u, v, true), change.moves(u, v, false));
                farthest = farthest.max(along.abs()).max(down.abs());
                *corner = place.at(u + along, v + down)?;
            }
            if farthest < SETTLED {
                return agree(&looks, &change).then_some(corners);
            }
        }
        None
    }
}

/// How far one point is from another.
fn apart(one: (f64, f64), other: (f64, f64)) -> f64 {
    let (x, y) = (one.0 - other.0, one.1 - other.1);
    (x * x + y * y).sqrt()
}

/// The longest side of an outline.
fn longest(corners: [(f64, f64); 4]) -> f64 {
    (0..4)
        .map(|at| apart(corners[at], corners[(at + 1) % 4]))
        .fold(0.0, f64::max)
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]

    use super::*;
    use crate::report::EngineKind;

    type Corners = [(f64, f64); 4];

    /// What is drawn over the squares of a symbol, or in place of them.
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Drawn {
        Square,
        /// Its finders as rings around a disc.
        RoundFinders,
        /// The right half of its second finder left out.
        HalfAFinder,
        /// Its second finder this many squares lower than it should be.
        AFinderLower(f64),
        /// Bent like a label on a bottle, by this many squares in the middle.
        Bent(f64),
        /// The last corner of its sheet lifts by this many squares, from the
        /// middle of the sheet on.
        Lifted(f64),
        /// A disc of the light over its fourth corner.
        ALogo,
        /// The dark squares of its right side this many squares longer, those
        /// of the finder left as they are.
        PastItsSide(f64),
        /// Those of its lower side.
        PastItsFoot(f64),
    }

    /// A page `wide` pixels a side with a symbol of `version` on it: its function
    /// patterns, and squares of no meaning for the rest.
    fn page(version: usize, corners: Corners, wide: usize, drawn: Drawn) -> LumaImage {
        let size = version * 4 + 17;
        let mut dark = vec![false; size * size];
        let mut seed = 7_u32;
        for square in &mut dark {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            *square = seed >> 31 == 1;
        }
        let mut pattern = |left: usize, top: usize, rings: &[bool]| {
            let rows = rings.len() * 2 - 1;
            for row in 0..rows {
                for column in 0..rows {
                    let middle = rings.len() - 1;
                    let ring = row.abs_diff(middle).max(column.abs_diff(middle));
                    let at = (left + column)
                        .checked_sub(1)
                        .zip((top + row).checked_sub(1));
                    if let Some((column, row)) = at.filter(|at| at.0.max(at.1) < size) {
                        dark[row * size + column] = rings[ring];
                    }
                }
            }
        };
        // each starts one square before the pattern: the finders with the
        // light around them, the others without
        for (left, top) in [(0, 0), (size - 7, 0), (0, size - 7)] {
            pattern(left, top, &[true, true, false, true, false]);
        }
        let centers = alignment_centers(version);
        for &column in centers {
            for &row in centers {
                if ![(6, 6), (6, size - 7), (size - 7, 6)].contains(&(column, row)) {
                    pattern(column - 1, row - 1, &[true, false, true]);
                }
            }
        }
        for at in 8..size - 8 {
            dark[6 * size + at] = at % 2 == 0;
            dark[at * size + 6] = at % 2 == 0;
        }
        let far = number(size);
        let onto = Place::onto(corners, far).unwrap();
        let from = inverse(&onto);
        let ink = |x: f64, y: f64| {
            let (u, v) = from.at(x, y)?;
            let (u, v) = match drawn {
                Drawn::Lifted(by) => {
                    let past = ((u + v) / far - 1.0).max(0.0);
                    (u + by * past * past, v + by * past * past)
                }
                _ => (u, v),
            };
            let v = match drawn {
                Drawn::Bent(by) => v + by * (1.0 - (2.0 * u / far - 1.0).powi(2)),
                Drawn::AFinderLower(by) if u > far - 7.5 && v < 8.5 => v - by,
                Drawn::PastItsFoot(by) if u > 8.0 && (far..far + by).contains(&v) => far - 0.5,
                _ => v,
            };
            let u = match drawn {
                Drawn::PastItsSide(by) if v > 8.0 && (far..far + by).contains(&u) => far - 0.5,
                _ => u,
            };
            if !((0.0..far).contains(&u) && (0.0..far).contains(&v)) {
                return None;
            }
            let from = |x: f64, y: f64| apart((u, v), (x, y));
            match drawn {
                Drawn::HalfAFinder if u > far - 3.5 && v < 7.0 => return None,
                Drawn::ALogo if from(far - 6.5, far - 6.5) < 4.5 => return None,
                Drawn::RoundFinders => {
                    for middle in [(3.5, 3.5), (far - 3.5, 3.5), (3.5, far - 3.5)] {
                        let away = from(middle.0, middle.1);
                        if (u - middle.0).abs().max((v - middle.1).abs()) < 3.5 {
                            return (away < 1.5 || (2.5..3.5).contains(&away)).then_some(());
                        }
                    }
                }
                _ => {}
            }
            dark[v as usize * size + u as usize].then_some(())
        };
        let mut data = Vec::with_capacity(wide * wide);
        for row in 0..wide {
            for column in 0..wide {
                let mut inked = 0_u8;
                for part in 0..16 {
                    let (x, y) = (f64::from(part % 4), f64::from(part / 4));
                    let (x, y) = ((x + 0.5) / 4.0, (y + 0.5) / 4.0);
                    inked += u8::from(ink(number(column) + x, number(row) + y).is_some());
                }
                data.push(240 - inked * 13);
            }
        }
        let wide = u32::try_from(wide).unwrap();
        LumaImage::new(data, wide, wide)
    }

    /// The map back, up to its scale.
    fn inverse(Place([a, b, c]): &Place) -> Place {
        let cross = |one: &[f64; 3], other: &[f64; 3], at: usize| {
            let (next, last) = ((at + 1) % 3, (at + 2) % 3);
            one[next] * other[last] - one[last] * other[next]
        };
        let row = |at| [cross(b, c, at), cross(c, a, at), cross(a, b, at)];
        let rows = [row(0), row(1), row(2)];
        let whole = a[0] * rows[0][0] + a[1] * rows[1][0] + a[2] * rows[2][0];
        Place(rows.map(|row| row.map(|one| one / whole)))
    }

    /// The corners of a square `side` pixels a side, turned about the middle of
    /// a page `page` pixels a side: `turn` is what a step to the right goes down.
    fn turned(page: f64, side: f64, turn: f64) -> Corners {
        let long = (1.0 + turn * turn).sqrt();
        let (right, down) = (side / 2.0 / long, side / 2.0 * turn / long);
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, y)| {
            let middle = page / 2.0 + 0.25;
            (middle + x * right - y * down, middle + x * down + y * right)
        })
    }

    fn outline(corners: Corners) -> Footprint {
        let points = corners.map(|(x, y)| Point {
            x: x as f32,
            y: y as f32,
        });
        Footprint {
            kind: Kind::Quad,
            points: points.to_vec(),
            detector: Some(EngineKind::Rxing),
        }
    }

    fn corners(outline: &Footprint) -> Corners {
        let points = <[Point; 4]>::try_from(&outline.points[..]).unwrap();
        points.map(|p| (f64::from(p.x), f64::from(p.y)))
    }

    /// The outline laid from `start`; `None` when it stays where it was.
    fn laid(picture: &LumaImage, start: Corners, version: usize) -> Option<Corners> {
        let start = outline(start);
        let mut copy = start.clone();
        let version = u8::try_from(version).unwrap();
        Outlines::on(picture).lay(&mut copy, Some(version));
        assert_eq!((copy.kind, copy.detector), (start.kind, start.detector));
        (copy != start).then(|| corners(&copy))
    }

    /// How far the worst corner is from where it is drawn, in pixels.
    fn worst(found: Corners, drawn: Corners) -> f64 {
        let far = found.into_iter().zip(drawn);
        far.map(|(one, other)| apart(one, other))
            .fold(0.0, f64::max)
    }

    fn moved(corners: Corners, by: [(f64, f64); 4]) -> Corners {
        let mut moved = corners;
        for (corner, by) in moved.iter_mut().zip(by) {
            *corner = (corner.0 + by.0, corner.1 + by.1);
        }
        moved
    }

    const OFF: [(f64, f64); 4] = [(1.5, -1.0), (-0.5, 1.75), (6.0, 4.5), (0.75, 1.25)];

    #[test]
    fn a_code_drawn_on_whole_pixels_comes_out_on_whole_pixels() {
        for (version, pitch) in [(1, 4.0), (2, 3.0), (5, 5.0), (7, 2.0), (10, 3.0)] {
            let side = pitch * number(version * 4 + 17);
            let (left, top) = (13.0, 17.0);
            let drawn = [
                (left, top),
                (left + side, top),
                (left + side, top + side),
                (left, top + side),
            ];
            let picture = page(version, drawn, 220, Drawn::Square);
            let start = moved(drawn, OFF.map(|(x, y)| (x * pitch / 4.0, y * pitch / 4.0)));
            let found = laid(&picture, start, version).unwrap();
            assert_eq!(found, drawn, "version {version}");
        }
    }

    #[test]
    fn a_turned_code_is_laid_on_its_own_corners() {
        for version in 1..=10 {
            for (turn, tilt) in [(0.0, 0.0), (0.3, 3.0), (0.7, -4.0), (1.0, 2.0), (2.0, 5.0)] {
                let side = 4.0 * number(version * 4 + 17);
                let mut drawn = turned(360.0, side, turn);
                drawn[2].0 += tilt;
                drawn[1].1 -= tilt;
                let picture = page(version, drawn, 360, Drawn::Square);
                let found = laid(&picture, moved(drawn, OFF), version);
                let found = found.unwrap_or_else(|| panic!("version {version} turned {turn}"));
                let far = worst(found, drawn);
                assert!(far < 0.5, "version {version} turned {turn}: {far} pixels");
            }
        }
    }

    /// The timing lines say the same every two squares.
    #[test]
    fn an_outline_squares_off_never_lands_on_other_squares() {
        let (mut landed, mut left) = (0, 0);
        for version in 1..=10 {
            let drawn = turned(260.0, 3.0 * number(version * 4 + 17), 0.2);
            let picture = page(version, drawn, 260, Drawn::Square);
            for quarter in 2..=16 {
                for (x, y) in [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0), (0.7, 0.7)] {
                    let by = 0.75 * f64::from(quarter);
                    let (x, y) = (x * by, y * by);
                    let still = (0.0, 0.0);
                    for by in [
                        [(x, y); 4],
                        [still, still, (x, y), still],
                        [still, (x, y), (x, y), still],
                    ] {
                        match laid(&picture, moved(drawn, by), version) {
                            None => left += 1,
                            Some(found) => {
                                let far = worst(found, drawn);
                                assert!(far < 0.3, "version {version} from {by:?}: {far}");
                                landed += 1;
                            }
                        }
                    }
                }
            }
        }
        assert!(landed > 500 && left > 500, "{landed} landed, {left} left");
    }

    #[test]
    fn a_light_code_and_one_seen_in_a_mirror_are_laid_as_any_other() {
        let drawn = turned(200.0, 150.0, 0.4);
        let picture = page(2, drawn, 200, Drawn::Square);
        let swapped = picture.data().iter().map(|&grey| 255 - grey).collect();
        let light = LumaImage::new(swapped, 200, 200);
        assert!(worst(laid(&light, moved(drawn, OFF), 2).unwrap(), drawn) < 0.2);

        // the first corner stays the first, and the way round is clockwise still
        let [first, second, third, fourth] = drawn.map(|(x, y)| (200.0 - x, y));
        let seen = [first, fourth, third, second];
        let rows = picture.data().chunks(200);
        let mirrored = rows.flat_map(|row| row.iter().rev().copied()).collect();
        let mirrored = LumaImage::new(mirrored, 200, 200);
        assert!(worst(laid(&mirrored, moved(seen, OFF), 2).unwrap(), seen) < 0.2);
    }

    #[test]
    fn a_light_that_fades_moves_no_edge() {
        let drawn = turned(200.0, 150.0, 0.4);
        let picture = page(4, drawn, 200, Drawn::Square);
        let dimmed = |(at, &grey): (usize, &u8)| {
            let light = 100 - at % 200 * 3 / 10;
            u8::try_from(usize::from(grey) * light / 100).unwrap()
        };
        let data = picture.data().iter().enumerate().map(dimmed).collect();
        let picture = LumaImage::new(data, 200, 200);
        assert!(worst(laid(&picture, moved(drawn, OFF), 4).unwrap(), drawn) < 0.2);
    }

    #[test]
    fn what_is_no_flat_symbol_of_squares_keeps_the_outline_of_its_reader() {
        for version in [2, 4, 7] {
            let drawn = turned(300.0, 5.0 * number(version * 4 + 17), 0.3);
            let start = moved(drawn, OFF.map(|(x, y)| (x / 2.0, y / 2.0)));
            let found = |what| laid(&page(version, drawn, 300, what), start, version);
            assert!(found(Drawn::Square).is_some());
            for what in [
                Drawn::RoundFinders,
                Drawn::HalfAFinder,
                Drawn::AFinderLower(0.5),
                Drawn::Bent(1.0),
                Drawn::Bent(2.0),
                Drawn::ALogo,
            ] {
                assert_eq!(found(what), None, "version {version}: {what:?}");
            }
        }
    }

    /// A version 1 has no pattern near its fourth corner. Where that corner
    /// lifts, the outline of a flat sheet goes past it by squares, with every
    /// pattern where it should be: the two sides say so.
    #[test]
    fn a_version_1_whose_last_corner_lifts_keeps_the_outline_of_its_reader() {
        let drawn = turned(260.0, 8.0 * 21.0, 0.3);
        let found = |by: f64, start| laid(&page(1, drawn, 260, Drawn::Lifted(by)), start, 1);
        // as far along the diagonal, the flat sheet is the one that is drawn
        let along = |part: f64| {
            let (from, to) = (drawn[0], drawn[2]);
            let mut lifted = drawn;
            lifted[2] = (
                from.0 + part * (to.0 - from.0),
                from.1 + part * (to.1 - from.1),
            );
            lifted
        };
        let mut laid_past_it = Vec::new();
        for by in [-1.5, -1.0, 1.0, 1.5, 2.0] {
            // where the last corner of the symbol is on the sheet: the part of
            // the diagonal with part + by * (2 * part - 1)^2 / 21 = 1
            let mut part = 1.0_f64;
            for _ in 0..100 {
                part = 1.0 - by * (2.0 * part - 1.0).powi(2) / 21.0;
            }
            laid_past_it.extend(found(by, along(part)).map(|_| by));
            // from there, the outline of a flat sheet is found all the same
            let flat = found(0.0, along(part)).unwrap();
            assert!(worst(flat, drawn) < 0.2, "{flat:?}");
        }
        assert!(laid_past_it.is_empty(), "lifted by {laid_past_it:?}");
    }

    #[test]
    fn an_outline_farther_from_the_end_of_a_side_than_the_readers_is_not_laid() {
        for version in [1, 2, 7] {
            let side = 8.0 * number(version * 4 + 17);
            let drawn = turned(side + 80.0, side, 0.0);
            let wide = side as usize + 80;
            let found = |what, by: f64| {
                let start = moved(drawn, [(0.0, 0.0), (0.0, 0.0), (by, by), (0.0, 0.0)]);
                laid(&page(version, drawn, wide, what), start, version)
            };
            for longer in [Drawn::PastItsSide, Drawn::PastItsFoot] {
                // the squares end 0.3 of a square out, and so does the reader
                assert_eq!(found(longer(0.3), 2.4), None, "version {version}");
                // as far on the other side of it, the outline is no farther
                assert!(found(longer(0.3), -2.4).is_some(), "version {version}");
                // a twentieth of a square is no reason to stay
                assert!(found(longer(0.04), 0.32).is_some(), "version {version}");
                // a tenth of a square farther is one
                assert_eq!(found(longer(0.15), 1.2), None, "version {version}");
                // farther off, the reader looks at other squares. The alignment
                // pattern holds the corner there. A version 1 has none, so its
                // two sides have to end on the outline, to a tenth of a square
                let laid = found(longer(0.45), 4.0).is_some();
                assert_eq!(laid, version > 1, "version {version}");
                let laid = found(longer(0.13), 4.0).is_some();
                assert_eq!(laid, version > 1, "version {version}");
                assert!(found(longer(0.07), 4.0).is_some(), "version {version}");
            }
        }
    }

    #[test]
    fn a_side_says_where_it_ends_by_three_dark_squares_at_least() {
        // one row of light, then the squares of the last ten that are dark, each
        // second one from the corner so many pixels longer than the two before
        let sides = |dark: usize, past: f64, longer: usize| {
            let drawn = [(40.0, 40.0), (250.0, 40.0), (250.0, 250.0), (40.0, 250.0)];
            let mut picture = page(1, drawn, 300, Drawn::Square).data().to_vec();
            for row in 110..260 {
                picture[row * 300 + 240..row * 300 + 260].fill(240);
            }
            for square in 0..dark {
                for row in 0..10 {
                    let from = (240 - square * 10 + row) * 300 + 230;
                    picture[from..from + 20 + square / 2 * longer].fill(32);
                }
            }
            let picture = LumaImage::new(picture, 300, 300);
            let start = moved(drawn, [(0.0, 0.0), (past, 0.0), (past, 0.0), (0.0, 0.0)]);
            Outlines::on(&picture).ends(start, 21)[0]
        };
        let ends = |dark, past| sides(dark, past, 0);
        assert_eq!((ends(2, 0.0), ends(3, 0.0)), (None, Some(0.0)));
        let off = ends(10, 3.0).unwrap();
        assert!((off - 3.0 / 10.14).abs() < 0.01, "{off}");
        // the eleventh square from the corner is not asked
        assert_eq!(ends(11, 0.0), Some(0.0));
        // of nine that end from 0 to 4 pixels out, the middle one says it
        let off = sides(9, 0.0, 1).unwrap();
        assert!((off - 0.2).abs() < 0.01, "{off}");
    }

    #[test]
    fn an_outline_that_already_lies_there_stays_to_the_bit() {
        let drawn = [(20.0, 30.0), (170.0, 30.0), (170.0, 180.0), (20.0, 180.0)];
        let picture = page(2, drawn, 200, Drawn::Square);
        assert_eq!(laid(&picture, drawn, 2), None);
    }

    #[test]
    fn a_version_that_no_reader_measured_is_looked_for() {
        let drawn = turned(200.0, 5.0 * 33.0, 0.3);
        let picture = page(4, drawn, 200, Drawn::Square);
        let mut copy = outline(moved(drawn, [(0.5, 0.5); 4]));
        let mut outlines = Outlines::on(&picture);
        outlines.lay(&mut copy, None);
        assert!(worst(corners(&copy), drawn) < 0.2, "{copy:?}");
        assert!(outlines.left < MOST_EDGES - EDGES_A_VERSION);
        // and no more once what it takes is spent
        let start = outline(moved(drawn, [(0.5, 0.5); 4]));
        let mut last = start.clone();
        outlines.left = EDGES_A_VERSION - 1;
        outlines.lay(&mut last, None);
        assert_eq!((last, outlines.left), (start, EDGES_A_VERSION - 1));
    }

    #[test]
    fn the_first_edges_are_looked_for_whatever_the_time_is() {
        let picture = LumaImage::new(vec![255; 4], 2, 2);
        let mut outlines = Outlines::on(&picture);
        assert!(!outlines.wait_for_time());
        outlines.left = MOST_EDGES - EDGES_ANYWAY + 1;
        assert!(!outlines.wait_for_time());
        outlines.left -= 1;
        assert!(outlines.wait_for_time());
        // they are the outlines of five codes of the largest version, when no
        // reader measured it and each is looked at twice
        assert!(4 * (EDGES_A_VERSION + 2 * edges(177).len()) < EDGES_ANYWAY);
    }

    #[test]
    fn only_the_outline_of_a_version_there_is_is_laid() {
        let drawn = turned(200.0, 5.0 * 33.0, 0.3);
        let picture = page(4, drawn, 200, Drawn::Square);
        let start = moved(drawn, OFF);
        for version in [0, 3, 5, 41, 255] {
            assert_eq!(laid(&picture, start, version), None, "version {version}");
        }
        let mut partial = outline(start);
        partial.kind = Kind::Partial;
        let as_it_was = partial.clone();
        Outlines::on(&picture).lay(&mut partial, Some(4));
        assert_eq!(partial, as_it_was);
    }

    #[test]
    fn past_the_edges_a_scan_may_look_for_a_copy_keeps_its_outline() {
        let drawn = turned(200.0, 5.0 * 33.0, 0.3);
        let picture = page(4, drawn, 200, Drawn::Square);
        let start = outline(moved(drawn, OFF));
        let mut outlines = Outlines::on(&picture);
        let mut copies = 0;
        loop {
            let mut copy = start.clone();
            outlines.lay(&mut copy, Some(4));
            if copy == start {
                break;
            }
            copies += 1;
        }
        let edges = edges(33).len();
        assert!(outlines.left < edges, "{} left", outlines.left);
        assert!((60..500).contains(&copies), "{copies} copies");
    }

    #[test]
    fn each_edge_parts_the_two_squares_that_it_says() {
        for version in [1, 2, 7] {
            let size = version * 4 + 17;
            // where each function pattern is dark, square by square
            let drawn = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
            let drawn = drawn.map(|(x, y)| (x * number(size), y * number(size)));
            let picture = page(version, drawn, size, Drawn::Square);
            let mut marks = std::collections::BTreeMap::<_, (f64, f64)>::new();
            for edge in edges(size) {
                let by = if edge.in_a_row {
                    (0.5, 0.0)
                } else {
                    (0.0, 0.5)
                };
                let beside = |way: f64| {
                    let at = (edge.u + way * by.0, edge.v + way * by.1);
                    grey(&picture, at).is_some_and(|grey| grey < 128.0)
                };
                assert_eq!(beside(1.0), edge.dark_past, "{version}: {edge:?}");
                assert_eq!(beside(-1.0), !edge.dark_past, "{version}: {edge:?}");
                // the edges of a pattern are as far on one side of its middle
                // as on the other, and the farthest three squares away
                let name = format!("{:?} {}", edge.mark, edge.in_a_row);
                let (sum, most) = marks.entry(name).or_default();
                *sum += edge.aside;
                *most = edge.aside.abs().max(*most);
            }
            for (name, (sum, most)) in marks {
                let finder = name.starts_with("Finder");
                let far = if finder { 3.0 } else { 1.0 };
                let far = if name.starts_with("Timing") { 0.0 } else { far };
                assert_eq!((sum, most), (0.0, far), "{version}: {name}");
            }
        }
    }

    #[test]
    fn the_grey_of_a_point_is_that_of_the_pixels_around_it() {
        let picture = LumaImage::new(vec![10, 20, 40, 50, 60, 80], 3, 2);
        let at = |x, y| grey(&picture, (x, y));
        // the middle of a pixel is its own grey, and an edge half way
        assert_eq!((at(0.5, 0.5), at(2.5, 1.5)), (Some(10.0), Some(80.0)));
        assert_eq!((at(1.0, 0.5), at(2.0, 1.5)), (Some(15.0), Some(70.0)));
        assert_eq!((at(0.5, 1.0), at(1.75, 0.75)), (Some(30.0), Some(35.0)));
        // the border goes on to the end of its pixel, and nothing past it
        assert_eq!((at(0.0, 0.0), at(3.0, 2.0)), (Some(10.0), Some(80.0)));
        assert_eq!((at(3.0, 0.5), at(0.5, 2.0)), (Some(40.0), Some(50.0)));
        for outside in [(-0.01, 1.0), (3.01, 1.0), (1.0, -0.01), (1.0, 2.01)] {
            assert_eq!(grey(&picture, outside), None);
        }
        let nothing = LumaImage::new(Vec::new(), 0, 0);
        assert_eq!(grey(&nothing, (0.0, 0.0)), None);
    }

    #[test]
    fn a_map_goes_through_four_corners_and_through_no_three_on_a_line() {
        let corners = [(10.0, 12.0), (52.0, 8.0), (60.0, 61.0), (5.0, 47.0)];
        let place = Place::onto(corners, 21.0).unwrap();
        let squares = [(0.0, 0.0), (21.0, 0.0), (21.0, 21.0), (0.0, 21.0)];
        for ((u, v), corner) in squares.into_iter().zip(corners) {
            assert!(apart(place.at(u, v).unwrap(), corner) < 1e-9);
        }
        let line = [(0.0, 0.0), (10.0, 0.0), (20.0, 0.0), (30.0, 0.0)];
        assert!(Place::onto(line, 21.0).is_none());
        let nowhere = [(f64::INFINITY, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)];
        let nowhere = Place::onto(nowhere, 21.0);
        assert!(nowhere.is_none_or(|place| place.at(1.0, 1.0).is_none()));
        // past the horizon there is nothing to see
        assert_eq!(seen([1e-9, 1e-9, 1e-9]), None);
        assert_eq!(seen([4.0, 6.0, 2.0]), Some((2.0, 3.0)));
        assert_eq!(
            (seen([4.0, 6.0, 0.0]), seen([4.0, 6.0, -2.0])),
            (None, None)
        );
    }

    /// Two greys on a page, `at` pixels from its left, seen by squares of eight.
    fn two_greys(at: f64, left: f64, right: f64) -> (LumaImage, Place) {
        let mut data = Vec::new();
        for _ in 0..168 {
            for x in 0..168 {
                let part = (at - number(x)).clamp(0.0, 1.0);
                data.push((right + (left - right) * part).round() as u8);
            }
        }
        let corners = [(0.0, 0.0), (168.0, 0.0), (168.0, 168.0), (0.0, 168.0)];
        let place = Place::onto(corners, 21.0).unwrap();
        (LumaImage::new(data, 168, 168), place)
    }

    #[test]
    fn an_edge_is_found_where_the_light_is_half_way() {
        let edge = Edge {
            mark: Mark::Timing,
            u: 10.0,
            v: 6.5,
            in_a_row: true,
            aside: 0.0,
            dark_past: true,
        };
        let look = |at, (left, right), reversed, edge: &Edge| {
            let (picture, place) = two_greys(at, left, right);
            let light = Light {
                picture: &picture,
                reversed,
                least: 40.0,
            };
            light.look(&place, edge)
        };
        let near = |look: Look, off: f64| match look {
            Look::Off(found) => assert!((found - off).abs() < 0.0125, "{found} for {off}"),
            other => panic!("{other:?} for {off}"),
        };
        let ink = (200.0, 40.0);
        assert_eq!(look(80.0, ink, false, &edge), Look::Off(0.0));
        assert_eq!(look(83.0, ink, false, &edge), Look::Off(0.375));
        for pixels in [80.0, 80.25, 81.5, 83.0, 78.75, 77.0] {
            near(look(pixels, ink, false, &edge), (pixels - 80.0) / 8.0);
            // the same edge drawn the other way round, in the other light
            near(
                look(pixels, (40.0, 200.0), true, &edge),
                (pixels - 80.0) / 8.0,
            );
            let back = Edge {
                dark_past: false,
                ..edge
            };
            near(
                look(pixels, (40.0, 200.0), false, &back),
                (pixels - 80.0) / 8.0,
            );
            assert_eq!(look(pixels, ink, true, &edge), Look::Nothing);
        }
        // as much light as asked for is an edge, and less is none
        near(look(80.0, (100.0, 60.0), false, &edge), 0.0);
        assert_eq!(look(80.0, (100.0, 61.0), false, &edge), Look::Nothing);
        // half a square farther, both squares are of one grey
        assert_eq!(look(86.0, ink, false, &edge), Look::Nothing);
        let border = Edge { u: 0.0, ..edge };
        assert_eq!(look(80.0, ink, false, &border), Look::Outside);
    }

    #[test]
    fn the_finders_say_which_tone_is_drawn_and_how_far_it_is_from_the_other() {
        let drawn = turned(200.0, 147.0, 0.3);
        let place = Place::onto(drawn, 21.0).unwrap();
        let of = |picture: &LumaImage| {
            let light = Light::of(picture, &place, 21);
            light.map(|light| (light.reversed, light.least / LEAST_STEP))
        };
        let picture = page(1, drawn, 200, Drawn::Square);
        assert_eq!(of(&picture), Some((false, 208.0)));
        let changed = |to: &dyn Fn(usize, u8) -> u8| {
            let data = picture.data().iter().enumerate();
            LumaImage::new(data.map(|(at, &grey)| to(at, grey)).collect(), 200, 200)
        };
        assert_eq!(of(&changed(&|_, grey| 255 - grey)), Some((true, 208.0)));
        // the palest of the three says how much an edge changes
        let half = |at: usize| (at % 200 > 100, at / 200 > 100);
        for palest in [(false, false), (true, false), (false, true)] {
            let pale = |at, grey: u8| {
                if half(at) == palest {
                    120 + grey / 2
                } else {
                    grey
                }
            };
            assert_eq!(of(&changed(&pale)), Some((false, 104.0)), "{palest:?}");
        }
        // two finders of one light and one of the other are no symbol
        let mixed = |at, grey: u8| if half(at).0 { 255 - grey } else { grey };
        assert_eq!(of(&changed(&mixed)), None);
        // sixteen levels are enough, and fifteen are not
        let step = |to: u8| changed(&|_, grey| if grey > 136 { 100 + to } else { 100 });
        assert_eq!(of(&step(16)), Some((false, 16.0)));
        assert_eq!(of(&step(15)), None);
    }

    /// Every square of a finder counts, but the tenth that is the darkest and
    /// the tenth that is the lightest.
    #[test]
    fn a_few_squares_of_a_finder_do_not_say_its_light() {
        let corners = [(0.0, 0.0), (84.0, 0.0), (84.0, 84.0), (0.0, 84.0)];
        let place = Place::onto(corners, 21.0).unwrap();
        let of = |grey: &dyn Fn(usize, usize) -> u8| {
            // the same finder in the three corners
            let own = |at: usize| if at < 7 { at } else { at.saturating_sub(14) };
            let mut data = Vec::new();
            for y in 0..84 {
                for x in 0..84 {
                    let finder = [x / 4, y / 4].map(|at| (own(at), !(7..=13).contains(&at)));
                    let [(column, there), (row, too)] = finder;
                    data.push(if there && too { grey(column, row) } else { 100 });
                }
            }
            let picture = LumaImage::new(data, 84, 84);
            let light = Light::of(&picture, &place, 21);
            light.map(|light| (light.reversed, light.least / LEAST_STEP))
        };
        let only = |light: bool| if light { 200 } else { 100 };
        for side in [0, 6] {
            assert_eq!(of(&|column, _| only(column == side)), Some((false, 100.0)));
            assert_eq!(of(&|_, row| only(row == side)), Some((false, 100.0)));
        }
        let first = |many: usize| move |column: usize, row: usize| row * 7 + column < many;
        let (four, five) = (first(4), first(5));
        assert_eq!(of(&|column, row| only(four(column, row))), None);
        assert_eq!(
            of(&|column, row| only(five(column, row))),
            Some((false, 100.0))
        );
        assert_eq!(of(&|column, row| only(!four(column, row))), None);
        assert_eq!(
            of(&|column, row| only(!five(column, row))),
            Some((true, 100.0))
        );
        // a middle that is neither is on the side of the dark
        let middle = |column, row| {
            if (column, row) == (3, 3) {
                150
            } else {
                only(column == 0)
            }
        };
        assert_eq!(of(&middle), Some((false, 100.0)));
    }

    fn found(off: impl Fn(&Edge) -> f64) -> Vec<(Edge, Look)> {
        let edges = edges(25).into_iter();
        edges.map(|edge| (edge, Look::Off(off(&edge)))).collect()
    }

    const STILL: Change = Change {
        terms: [0.0; 8],
        size: 25.0,
    };

    #[test]
    fn a_change_is_what_moves_every_edge_to_where_it_is() {
        let terms = [0.02, -0.05, 0.01, 0.03, 0.04, -0.02, 0.06, -0.03];
        let moved = Change { terms, size: 25.0 };
        let mut looks = found(|edge| moved.moves(edge.u, edge.v, edge.in_a_row));
        // some lie elsewhere: they are left aside
        for (_, look) in looks.iter_mut().step_by(9) {
            *look = Look::Off(0.45);
        }
        for (_, look) in looks.iter_mut().skip(4).step_by(9) {
            *look = Look::Nothing;
        }
        let change = Change::to(&looks, 25.0).unwrap();
        for (one, other) in change.terms.into_iter().zip(terms) {
            assert!((one - other).abs() < 1e-9, "{change:?}");
        }
        // and the outline lies there once it is moved, not before
        let looks = found(|edge| moved.moves(edge.u, edge.v, edge.in_a_row) * 4.0);
        let moved = Change::to(&looks, 25.0).unwrap();
        assert!(agree(&looks, &moved) && !agree(&looks, &STILL));
        assert!(Change::to(&looks[..3], 25.0).is_none(), "too few to say");
        assert!(Change::to(&[], 25.0).is_none());
        // equations that say too little of an unknown have no answer
        let equations = |least: f64| {
            let mut rows = [[0.0; 9]; 8];
            for (at, row) in rows.iter_mut().enumerate() {
                row[at] = if at == 5 { least } else { 2.0 };
                row[8] = 3.0 * row[at];
            }
            solved(rows)
        };
        assert_eq!(equations(1e-9), Some([3.0; 8]));
        assert_eq!(equations(0.9e-9), None);
    }

    /// What makes an outline agree, one mark at a time.
    #[test]
    fn each_finder_has_to_agree_by_itself() {
        let on = |off: &dyn Fn(&Edge) -> f64| agree(&found(off), &STILL);
        assert!(on(&|_| 0.0));
        for finder in 0..3 {
            let mark = Mark::Finder(finder);
            let only = |edge: &Edge, off: f64| if edge.mark == mark { off } else { 0.0 };
            for in_a_row in [true, false] {
                let way = |edge: &Edge, off| if edge.in_a_row == in_a_row { off } else { 0.0 };
                // beside it, on either side
                for (by, is_on) in [(0.045, true), (0.055, false)] {
                    assert_eq!(on(&|edge| only(edge, way(edge, by))), is_on, "{mark:?}");
                    assert_eq!(on(&|edge| only(edge, way(edge, -by))), is_on, "{mark:?}");
                }
                // turned from it, either way: two squares from its middle
                for (by, is_on) in [(0.022, true), (0.028, false)] {
                    let turned = |edge: &Edge, by: f64| only(edge, way(edge, by * edge.aside));
                    assert_eq!(on(&|edge| turned(edge, by)), is_on, "{mark:?}");
                    assert_eq!(on(&|edge| turned(edge, -by)), is_on, "{mark:?}");
                }
            }
            // its edges apart from each other, as a blur moves them
            let out = |edge: &Edge| if edge.dark_past { 1.0 } else { -1.0 };
            assert!(on(&|edge| only(edge, 0.249 * out(edge))));
            assert!(!on(&|edge| only(edge, 0.25 * out(edge))));
        }
    }

    /// The mark that holds the fourth corner may lie twice as far.
    #[test]
    fn the_mark_near_the_fourth_corner_has_to_agree_too() {
        for by in [0.09, -0.09, 0.11, -0.11] {
            let fourth = |edge: &Edge| if edge.mark == Mark::Fourth { by } else { 0.0 };
            assert_eq!(agree(&found(fourth), &STILL), by.abs() < 0.1, "{by}");
        }
        // the others hold no corner, and may lie as far as an edge may
        let others = |edge: &Edge| if edge.mark == Mark::Timing { 0.2 } else { 0.0 };
        assert!(agree(&found(others), &STILL));
    }

    #[test]
    fn a_mark_agrees_by_the_part_of_its_edges_that_lie_there() {
        // so many of the edges of a mark not found, or outside the picture
        let without = |mark: Mark, many: usize, look: Look| {
            let mut looks = found(|_| 0.0);
            let of = looks.iter_mut().filter(|(edge, _)| edge.mark == mark);
            of.take(many).for_each(|(_, own)| *own = look);
            agree(&looks, &STILL)
        };
        for (mark, most) in [(Mark::Finder(1), 9), (Mark::Fourth, 4)] {
            assert!(without(mark, most, Look::Nothing), "{mark:?}");
            assert!(!without(mark, most + 1, Look::Nothing), "{mark:?}");
        }
        assert!(without(Mark::Finder(1), 20, Look::Outside));
        assert!(!without(Mark::Finder(1), 21, Look::Outside));
        assert!(without(Mark::Fourth, 16, Look::Outside));
        // the timing lines count where they show: of twenty edges, three may
        // lie elsewhere
        assert!(without(Mark::Timing, 20, Look::Nothing));
        assert!(without(Mark::Timing, 3, Look::Off(0.4)));
        assert!(!without(Mark::Timing, 4, Look::Off(0.4)));
    }

    #[test]
    fn a_corner_farther_than_four_squares_is_another_symbol() {
        let drawn = turned(260.0, 25.0 * 8.0, 0.2);
        let picture = page(2, drawn, 260, Drawn::Square);
        let off = |x: f64| [(0.0, 0.0), (0.0, 0.0), (x, x), (0.0, 0.0)];
        assert!(laid(&picture, moved(drawn, off(20.0)), 2).is_some());
        assert!(laid(&picture, moved(drawn, off(28.0)), 2).is_none());
    }

    /// A finder has sixty edges, an alignment pattern sixteen.
    #[test]
    fn the_edges_of_a_symbol_are_those_of_its_function_patterns() {
        for (version, patterns) in [(1, 0), (2, 1), (6, 1), (7, 6), (14, 13), (40, 46)] {
            let size = version * 4 + 17;
            let edges = edges(size);
            let of = |mark| edges.iter().filter(|edge| edge.mark == mark).count();
            assert_eq!([0, 1, 2].map(|k| of(Mark::Finder(k))), [60; 3]);
            assert_eq!(of(Mark::Timing), 2 * (size - 15));
            assert_eq!(of(Mark::Fourth), if patterns > 0 { 16 } else { 0 });
            let others = if patterns > 0 { 16 * (patterns - 1) } else { 0 };
            assert_eq!(of(Mark::Alignment), others, "version {version}");
        }
    }
}
