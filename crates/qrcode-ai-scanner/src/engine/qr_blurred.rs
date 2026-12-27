//! The reader of small and blurred QR Codes: the last look of a scan that read
//! nothing.
//!
//! Every other reader paints an image black and white, then looks for a code
//! in it. Where a module takes a pixel or two, or its light runs into the
//! modules around it, many modules have no pixel of their own color left, and
//! no threshold gives it back. This reader keeps the light, and never cuts it:
//!
//! 1. A finder pattern is where the light of a row turns at distances of about
//!    1:1:3:1:1, and that of the column through its middle too, each turn
//!    placed in fractions of a pixel ([`Plane::marks`]).
//! 2. Three of them alike, two as far from the third and at a right angle, are
//!    the corners of a code ([`threes`]).
//! 3. What every code of a size shows at the same places says which size this
//!    one has and where it lies: first its timing patterns
//!    ([`Plane::beats`]), then all its patterns ([`Plane::settled`]).
//! 4. The modules whose color is known that way say what the blur did to the
//!    light, so how to undo it: the weights that give each of them its color
//!    back, from its light and the light around it, give their color to the
//!    others ([`Lights::weights`]).
//! 5. The grid is read as any other, and its codewords verify or nothing does.
//!
//! A large code is blurred as much as a small one when it is out of focus: the
//! same is looked for in the image half as large, and in the half of that.
//!
//! What the look costs is a count and not a clock: a pass over the pixels, then
//! [`MARKS`], [`THREES`], [`TRIED`] and [`WEIGHED`] in each size of the image,
//! whatever it shows.

use std::borrow::Cow;
use std::ops::{Range, RangeInclusive};

use super::Ends;
use super::qr_grids::{LARGEST, solved};
use super::qr_modules::Modules;
use crate::input::LumaImage;
use crate::matrix::version_db::alignment_centers;
use crate::report::Point;

/// How far the light has to turn back for a turn to be one, in the 256 levels
/// of a pixel: over the noise of a photograph. Measured on small and blurred
/// codes: 4 reads as many and takes twice the time, 9 loses one in twenty.
const TURN: u8 = 6;

/// The pixels of a module, in a finder pattern looked for: one of more is
/// found in the image half as large. A blur widens a pattern by a tenth or so,
/// and with it what is measured here.
const MODULE: RangeInclusive<f64> = 0.8..=4.0;

/// How far from its length a run of a finder pattern may be, in shares of a
/// module, and in the middle one for each of its three modules a little less
/// than half of that. A blur as wide as a module takes from the light ones what
/// it gives to the middle.
const OFF: f64 = 0.9;
const OFF_MIDDLE: f64 = 1.26;

/// How much larger than the other a module may be, in two patterns of a code or
/// along the row and the column of one.
const UNLIKE: f64 = 1.45;

/// How far the third pattern of a code may be from a quarter turn of the second
/// around the first, in shares of the distance between these two.
const ASKEW: f64 = 0.4;

/// The finder patterns kept in an image of one size, the threes of them that
/// are tried on their timing patterns, the most even first, and how many of
/// these are looked at closer and give no code: with all they show, then with
/// the weights of the light. A photograph of a code shows some ten patterns,
/// and its three are among the first two or three tried.
const MARKS: usize = 64;
const THREES: usize = 64;
const TRIED: usize = 8;
const WEIGHED: usize = 4;

/// The share of the modules of the timing patterns that stand out from the two
/// beside them the way they should: half of them do by chance.
const BEATS: f64 = 0.6;

/// How well the light of the modules of a known color must follow it: 1 when
/// it says nothing else, 0 by chance. The codes read lie over 0.6, what is no
/// code under 0.4 nearly always.
const FOLLOWS: f64 = 0.5;

/// The modules across that the weights reach, so many of them on each side of
/// one, and how many weights that makes, with the one that is for no light.
const ACROSS: usize = 5;
const REACH: usize = ACROSS / 2;
const WEIGHTS: usize = ACROSS * ACROSS + 1;

/// What holds the weights together where the modules known say little: so much
/// for each of them, beside a light that varies by one. More blurs the code
/// again, less follows the noise: 0.002 to 0.01 read as many.
const HELD: f64 = 0.005;

/// The shorter side of the smallest image that may hold a code: 21 modules of
/// the least of [`MODULE`], and the light around them.
const SMALLEST: usize = 20;

/// The rows between two questions to the clock of the scan.
const ROWS_A_QUESTION: usize = 64;

/// A place or a way: in an image, in pixels from the middle of the first one,
/// or in a grid, in modules from its corner.
type At = (f64, f64);

fn less(one: At, other: At) -> At {
    (one.0 - other.0, one.1 - other.1)
}

fn length(way: At) -> f64 {
    (way.0 * way.0 + way.1 * way.1).sqrt()
}

/// Whether two modules may be those of one code ([`UNLIKE`]).
fn is_like(one: f64, other: f64) -> bool {
    one.max(other) < UNLIKE * one.min(other)
}

/// Shows `each` the modules of the small and blurred codes of an image, and
/// their corners as the other grids have them ([`super::MatrixRegion`]), until
/// it says that one reads, in the image or in a smaller copy of it. The other
/// codes of the same copy are shown too. `true` when `ends` ended the scan
/// first.
pub(super) fn look(
    luma: &LumaImage,
    ends: Ends<'_>,
    mut each: impl FnMut(&Modules, [Point; 4]) -> bool,
) -> bool {
    let mut plane = Plane::of(luma);
    let mut pixel = 1.0;
    while plane.width.min(plane.height) >= SMALLEST {
        let Some(marks) = plane.marks(ends) else {
            return true;
        };
        let mut read: Vec<At> = Vec::new();
        let (mut tried, mut weighed) = (0, 0);
        for guess in plane.guesses(&marks) {
            if guess.marks.iter().any(|mark| read.contains(mark)) {
                continue;
            }
            if tried == TRIED || weighed == WEIGHED {
                break;
            }
            if is_ended(ends) {
                return true;
            }
            let known = known(guess.size);
            let grid = plane.settled(&guess, &known);
            let lights = Lights::of(&plane, &grid, guess.size);
            if lights.follows(&known) >= FOLLOWS {
                let bounds = grid.bounds(guess.size, pixel);
                if lights.is_read(&known, |modules| each(modules, bounds)) {
                    read.extend(guess.marks);
                } else {
                    weighed += 1;
                }
            } else {
                tried += 1;
            }
        }
        if !read.is_empty() {
            return false;
        }
        plane = plane.halved();
        pixel *= 2.0;
    }
    false
}

/// Whether the scan was cancelled, or its deadline has passed.
fn is_ended(ends: Ends<'_>) -> bool {
    (ends.cancelled)() || ends.past_deadline()
}

/// The light of an image, or of a smaller copy of it.
struct Plane<'l> {
    width: usize,
    height: usize,
    light: Cow<'l, [u8]>,
}

/// A finder pattern: its middle, and the pixels of its modules.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Mark {
    middle: At,
    module: f64,
}

impl Mark {
    fn is_like(&self, other: &Self) -> bool {
        is_like(self.module, other.module)
    }

    /// Whether a place lies in the pattern: within two modules of its middle.
    fn holds(&self, at: At) -> bool {
        let way = less(self.middle, at);
        way.0.abs().max(way.1.abs()) < 2.0 * self.module
    }
}

/// Three finder patterns as those of a code, and the modules it has a side by
/// them.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Three {
    /// The one at the corner, then the ones beside it and below it.
    marks: [At; 3],
    size: f64,
    /// How far they are from a right angle with even sides ([`ASKEW`]).
    askew: f64,
}

/// A code of `size` modules a side by its finder patterns.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Guess {
    marks: [At; 3],
    size: usize,
    laid: Laid,
    /// The share of its timing patterns that stands ([`Plane::beats`]).
    beats: f64,
}

impl<'l> Plane<'l> {
    fn of(luma: &'l LumaImage) -> Self {
        Self {
            width: luma.width() as usize,
            height: luma.height() as usize,
            light: Cow::Borrowed(luma.data()),
        }
    }

    /// Half as large, each pixel the mean of four.
    #[expect(clippy::cast_possible_truncation, reason = "a mean of pixels")]
    fn halved(&self) -> Plane<'static> {
        let (width, height) = (self.width / 2, self.height / 2);
        let pair = |two: &[u8; 2]| two.iter().map(|&light| u16::from(light)).sum::<u16>();
        let light = (0..height).flat_map(|y| {
            let (above, below) = (self.row(2 * y), self.row(2 * y + 1));
            let pairs = above
                .as_chunks::<2>()
                .0
                .iter()
                .zip(below.as_chunks::<2>().0);
            pairs.map(move |(above, below)| ((pair(above) + pair(below) + 2) / 4) as u8)
        });
        Plane {
            width,
            height,
            light: light.collect(),
        }
    }

    fn row(&self, y: usize) -> &[u8] {
        &self.light[y * self.width..][..self.width]
    }

    /// The light at a place between four pixels, or at the nearest place that
    /// is.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss,
        clippy::cast_sign_loss,
        reason = "a place held in the image"
    )]
    fn at(&self, (x, y): At) -> f64 {
        let (x, y) = (
            x.clamp(0.0, (self.width - 1) as f64),
            y.clamp(0.0, (self.height - 1) as f64),
        );
        let (left, top) = (
            (x as usize).min(self.width - 2),
            (y as usize).min(self.height - 2),
        );
        let (along, down) = (x - left as f64, y - top as f64);
        let across = |y: usize| {
            let at = y * self.width + left;
            let (one, other) = (f64::from(self.light[at]), f64::from(self.light[at + 1]));
            one + (other - one) * along
        };
        let (above, below) = (across(top), across(top + 1));
        above + (below - above) * down
    }

    /// The finder patterns of the image, the first [`MARKS`] met from its top;
    /// `None` when `ends` ended the scan first.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss,
        clippy::cast_sign_loss,
        reason = "a place held in the image, and the light of a pixel"
    )]
    fn marks(&self, ends: Ends<'_>) -> Option<Vec<Mark>> {
        let mut marks: Vec<Mark> = Vec::new();
        let mut met = Vec::new();
        let mut column = Vec::new();
        for y in 0..self.height {
            if y % ROWS_A_QUESTION == 0 && is_ended(ends) {
                return None;
            }
            met.clear();
            runs(self.row(y), |ends| met.extend(pattern(ends)));
            for &(x, along) in &met {
                let row = y as f64;
                // a pattern is met by several rows, but by one or two when it
                // is turned by half a quarter: the first one tells
                if marks.iter().rev().any(|mark| mark.holds((x, row))) {
                    continue;
                }
                let rows = self.rows(y, along);
                let top = rows.start as f64;
                column.clear();
                column.extend(rows.map(|y| self.at((x, y as f64)).round() as u8));
                let here = row - top;
                let mut down = None;
                runs(&column, |ends| {
                    if ends[2] <= here && here <= ends[3] {
                        down = pattern(ends);
                    }
                });
                let Some((middle, down)) = down else {
                    continue;
                };
                let mark = Mark {
                    middle: (x, top + middle),
                    module: f64::midpoint(along, down),
                };
                if is_like(along, down) && self.is_ringed(&mark) {
                    marks.push(mark);
                    if marks.len() == MARKS {
                        return Some(marks);
                    }
                }
            }
        }
        Some(marks)
    }

    /// The rows on which to read the column through a pattern met at the row
    /// `y`, with modules of `along` pixels: a pattern's length on both sides.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a module of 4 pixels at most"
    )]
    fn rows(&self, y: usize, along: f64) -> Range<usize> {
        let far = (7.0 * along) as usize + 2;
        y.saturating_sub(far)..(y + far + 1).min(self.height)
    }

    /// Whether the light line around the middle of a finder pattern is lighter
    /// than that middle, in seven of eight ways at least: a pattern is one all
    /// around, letters and bars are one along a row and a column.
    fn is_ringed(&self, mark: &Mark) -> bool {
        const HALF: f64 = std::f64::consts::FRAC_1_SQRT_2;
        const WAYS: [At; 8] = [
            (1.0, 0.0),
            (HALF, HALF),
            (0.0, 1.0),
            (-HALF, HALF),
            (-1.0, 0.0),
            (-HALF, -HALF),
            (0.0, -1.0),
            (HALF, -HALF),
        ];
        let around = |far: f64| {
            let far = far * mark.module;
            WAYS.map(|(along, down)| self.at(less(mark.middle, (far * along, far * down))))
        };
        let dark = around(1.0).into_iter().fold(0.0, f64::max);
        // in the middle of that line, along the sides of the pattern: a larger
        // circle leaves it in one turned by half a quarter
        let light = around(2.0).into_iter().filter(|&light| light > dark);
        light.count() >= WAYS.len() - 1
    }

    /// The codes that three of the `marks` may be the corners of, each of the
    /// size whose timing patterns stand best, the best first.
    fn guesses(&self, marks: &[Mark]) -> Vec<Guess> {
        let guess = |three: Three| {
            let guesses = sizes(three.size).filter_map(|size| {
                let laid = Laid::on(corners(three.marks, size), size)?;
                Some(Guess {
                    marks: three.marks,
                    size,
                    laid,
                    beats: self.beats(&laid.place, size),
                })
            });
            let best = guesses.max_by(|one, other| one.beats.total_cmp(&other.beats));
            best.filter(|guess| guess.beats >= BEATS)
        };
        let mut guesses: Vec<Guess> = threes(marks).into_iter().filter_map(guess).collect();
        guesses.sort_by(|one, other| other.beats.total_cmp(&one.beats));
        guesses
    }

    /// The share of the modules of the two timing patterns of a grid that stand
    /// out from the two beside them the way they should.
    #[expect(clippy::cast_precision_loss, reason = "a grid of 177 modules at most")]
    fn beats(&self, place: &Perspective, size: usize) -> f64 {
        let those = 8..size - 8;
        let row = |module: usize| self.at(place.at((module as f64 + 0.5, 6.5)));
        let column = |module: usize| self.at(place.at((6.5, module as f64 + 0.5)));
        let stands = |light: &dyn Fn(usize) -> f64| {
            let over = |module: usize| 2.0 * light(module) - light(module - 1) - light(module + 1);
            let is_right = |&module: &usize| {
                if module % 2 == 0 {
                    over(module) < 0.0
                } else {
                    over(module) > 0.0
                }
            };
            those.clone().filter(is_right).count()
        };
        (stands(&row) + stands(&column)) as f64 / (2 * those.len()) as f64
    }

    /// How light the light modules of a grid at `place` are over the dark ones,
    /// in all, of those `known`.
    fn lies(&self, place: &Perspective, known: &[Known]) -> f64 {
        let over = known.iter().map(|module| {
            let light = self.at(place.at(module.middle()));
            if module.dark { -light } else { light }
        });
        over.sum()
    }

    /// Where the grid of a guess lies: where the modules `known` in it stand
    /// best. Its fourth corner, which no finder pattern holds, is looked for
    /// first, by the alignment pattern nearest to it and within three modules;
    /// then each of the four is moved a little for as long as it helps.
    #[expect(clippy::cast_precision_loss, reason = "a grid of 177 modules at most")]
    fn settled(&self, guess: &Guess, known: &[Known]) -> Perspective {
        const WITHIN: i32 = 6;
        const STEPS: [f64; 4] = [0.6, 0.3, 0.15, 0.075];
        let (size, mut laid) = (guess.size, guess.laid);
        let [first, beside, _, below] = laid.corners;
        let (row, column) = (less(beside, first), less(below, first));
        let last: Vec<Known> = known
            .iter()
            .filter(|it| it.is_last(size))
            .copied()
            .collect();
        if !last.is_empty() {
            let halves = 2.0 * size as f64;
            let (mut there, mut most) = (laid, f64::MIN);
            for down in -WITHIN..=WITHIN {
                for along in -WITHIN..=WITHIN {
                    let (along, down) = (f64::from(along) / halves, f64::from(down) / halves);
                    let way = (
                        along * row.0 + down * column.0,
                        along * row.1 + down * column.1,
                    );
                    self.lay(&mut there, &mut most, laid.moved(2, way, size), &last);
                }
            }
            let mut lies = self.lies(&laid.place, known);
            self.lay(&mut laid, &mut lies, Some(there), known);
        }
        let mut lies = self.lies(&laid.place, known);
        let module = length(row) / size as f64;
        for step in STEPS.map(|step| step * module) {
            for corner in 0..4 {
                for way in [(step, 0.0), (-step, 0.0), (0.0, step), (0.0, -step)] {
                    let moved = laid.moved(corner, way, size);
                    self.lay(&mut laid, &mut lies, moved, known);
                }
            }
        }
        laid.place
    }

    /// Lays a grid elsewhere, when the modules `known` stand better there than
    /// they do now (`lies`).
    fn lay(&self, laid: &mut Laid, lies: &mut f64, there: Option<Laid>, known: &[Known]) {
        if let Some(there) = there {
            let now = self.lies(&there.place, known);
            if now > *lies {
                (*laid, *lies) = (there, now);
            }
        }
    }
}

/// A grid laid on four corners, clockwise from its first module's.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Laid {
    corners: [At; 4],
    place: Perspective,
}

impl Laid {
    fn on(corners: [At; 4], size: usize) -> Option<Self> {
        let place = Perspective::onto(&corners, size)?;
        Some(Self { corners, place })
    }

    /// The same with one of its corners elsewhere.
    fn moved(&self, corner: usize, way: At, size: usize) -> Option<Self> {
        let mut corners = self.corners;
        corners[corner].0 += way.0;
        corners[corner].1 += way.1;
        Self::on(corners, size)
    }
}

/// Tells the six ends of the last five runs of a line of light, each time a
/// dark one ends: the places where the light passes halfway from one turn to
/// the next. The line ends the runs at its own ends, before its first pixel and
/// after its last.
#[expect(clippy::cast_precision_loss, reason = "a pixel of the row of an image")]
fn runs(line: &[u8], mut tell: impl FnMut([f64; 6])) {
    let mut ends = [-0.5; 6];
    let mut end = |at: f64| {
        ends.rotate_left(1);
        ends[5] = at;
        ends
    };
    // the last turn, and the farthest from it since, on the way up or down
    let (mut turn, mut far) = (0, 0);
    let mut most = line.first().copied().unwrap_or(0);
    let mut falls = false;
    for (at, &light) in line.iter().enumerate() {
        let (low, high) = if falls { (most, light) } else { (light, most) };
        if high <= low {
            (far, most) = (at, light);
        } else if high - low >= TURN {
            let ends = end(halfway(line, turn, far));
            if !falls {
                tell(ends);
            }
            (turn, far, most, falls) = (far, at, light, !falls);
        }
    }
    let mut ends = end(halfway(line, turn, far));
    if falls {
        ends = end(line.len() as f64 - 0.5);
    }
    tell(ends);
}

/// Where the light of a line passes halfway from that of the pixel `from` to
/// that of the pixel `to`, the last time it does.
#[expect(clippy::cast_precision_loss, reason = "a pixel of the row of an image")]
fn halfway(line: &[u8], from: usize, to: usize) -> f64 {
    let light = |at: usize| line.get(at).map_or(0.0, |&light| f64::from(light));
    let half = f64::midpoint(light(from), light(to));
    let crossed = (from..to).rev().find(|&at| {
        if light(to) < half {
            light(at) > half
        } else {
            light(at) < half
        }
    });
    crossed.map_or(from as f64, |at| {
        at as f64 + (light(at) - half) / (light(at) - light(at + 1))
    })
}

/// The middle and the module of a finder pattern whose runs have these ends, if
/// they are as long as those of one.
fn pattern(ends: [f64; 6]) -> Option<(f64, f64)> {
    let module = (ends[5] - ends[0]) / 7.0;
    let is_one = [1.0, 1.0, 3.0, 1.0, 1.0]
        .into_iter()
        .zip(ends.windows(2))
        .all(|(modules, run)| {
            let off = if modules > 1.0 { OFF_MIDDLE } else { OFF };
            (run[1] - run[0] - modules * module).abs() < off * module
        });
    (is_one && MODULE.contains(&module)).then(|| (f64::midpoint(ends[2], ends[3]), module))
}

/// The threes of `marks` that may be those of a code, the most even first and
/// [`THREES`] at most.
fn threes(marks: &[Mark]) -> Vec<Three> {
    let mut threes: Vec<Three> = Vec::new();
    for first in marks {
        for beside in marks {
            let row = less(beside.middle, first.middle);
            let along = length(row);
            // a code has 14 modules or more between two patterns
            if along < 9.0 * first.module || !beside.is_like(first) {
                continue;
            }
            // a row of the image goes a longer way through a pattern that is
            // turned, up to its diagonal less the corners that a blur rounds
            let turned = (row.0.abs().max(row.1.abs()) / along).max(0.75);
            for below in marks {
                let column = less(below.middle, first.middle);
                let askew = length((column.0 + row.1, column.1 - row.0)) / along;
                if askew > ASKEW || !below.is_like(first) || !below.is_like(beside) {
                    continue;
                }
                let module = turned * (first.module + beside.module + below.module) / 3.0;
                let size = f64::midpoint(along, length(column)) / module + 7.0;
                if (18.0..190.0).contains(&size) {
                    threes.push(Three {
                        marks: [first, beside, below].map(|mark| mark.middle),
                        size,
                        askew,
                    });
                }
            }
        }
        // no more than one pattern can add are held at a time
        threes.sort_by(|one, other| one.askew.total_cmp(&other.askew));
        threes.truncate(THREES);
    }
    threes
}

/// The sizes of a code whose finder patterns say `by_them`. A blur widens the
/// patterns by a tenth or so, and they say a size too small for it: that one is
/// looked at, and the two after it.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a size of 18 to 190 modules"
)]
fn sizes(by_them: f64) -> impl Iterator<Item = usize> {
    let version = ((by_them - 17.0) / 4.0).max(1.0) as usize;
    let sizes = (version..version + 3).map(|version| 17 + 4 * version);
    sizes.filter(|&size| size <= LARGEST)
}

/// The corners of a code of `size` modules a side by the middles of its finder
/// patterns, as if seen from right above.
#[expect(clippy::cast_precision_loss, reason = "a grid of 177 modules at most")]
fn corners([first, beside, below]: [At; 3], size: usize) -> [At; 4] {
    let apart = size as f64 - 7.0;
    let (row, column) = (less(beside, first), less(below, first));
    let (near, far) = (-3.5 / apart, (apart + 3.5) / apart);
    [(near, near), (far, near), (far, far), (near, far)].map(|(along, down)| {
        (
            first.0 + along * row.0 + down * column.0,
            first.1 + along * row.1 + down * column.1,
        )
    })
}

/// Where a grid lies in an image.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Perspective([f64; 8]);

impl Perspective {
    /// The one that lays a grid of `size` modules on four corners, clockwise
    /// from its first module's; none on corners in a line.
    #[expect(clippy::cast_precision_loss, reason = "a grid of 177 modules at most")]
    fn onto(corners: &[At; 4], size: usize) -> Option<Self> {
        let [first, beside, last, below] = *corners;
        let (right, bottom) = (less(beside, last), less(below, last));
        let off = less(less(first, beside), less(below, last));
        let over = right.0 * bottom.1 - bottom.0 * right.1;
        if over.abs() < f64::EPSILON {
            return None;
        }
        let size = size as f64;
        let along = (off.0 * bottom.1 - bottom.0 * off.1) / over;
        let down = (right.0 * off.1 - off.0 * right.1) / over;
        Some(Self([
            (beside.0 - first.0 + along * beside.0) / size,
            (below.0 - first.0 + down * below.0) / size,
            first.0,
            (beside.1 - first.1 + along * beside.1) / size,
            (below.1 - first.1 + down * below.1) / size,
            first.1,
            along / size,
            down / size,
        ]))
    }

    /// The place in the image of a place of the grid.
    fn at(&self, (along, down): At) -> At {
        let on = &self.0;
        let over = on[6] * along + on[7] * down + 1.0;
        (
            (on[0] * along + on[1] * down + on[2]) / over,
            (on[3] * along + on[4] * down + on[5]) / over,
        )
    }

    /// The corners of the grid as `qr_grid` publishes them, in an image whose
    /// pixels are `pixel` times smaller: one module past its last row and
    /// column, and off its own corners by what the report takes back
    /// ([`super::occurrence::grid_footprint`]).
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss,
        reason = "a place around an image of 10,000 pixels a side at most"
    )]
    fn bounds(&self, size: usize, pixel: f64) -> [Point; 4] {
        let far = size as f64 + 1.0;
        let bounds = [(0.0, 0.0), (far, 0.0), (far, far), (0.0, far)].map(|at| {
            let at = self.at(at);
            ((at.0 + 0.5) * pixel, (at.1 + 0.5) * pixel)
        });
        let unit = |to: At| {
            let way = less(to, bounds[0]);
            let long = length(way).max(f64::EPSILON);
            (way.0 / long, way.1 / long)
        };
        let (row, column) = (unit(bounds[1]), unit(bounds[3]));
        bounds.map(|(x, y)| Point {
            x: (x - (1.0 - row.0 - column.0) / 2.0) as f32,
            y: (y - (1.0 - row.1 - column.1) / 2.0) as f32,
        })
    }
}

/// A module with the same color in every code of its size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Known {
    row: usize,
    column: usize,
    dark: bool,
}

impl Known {
    #[expect(clippy::cast_precision_loss, reason = "a grid of 177 modules at most")]
    fn middle(&self) -> At {
        (self.column as f64 + 0.5, self.row as f64 + 0.5)
    }

    /// Whether it lies in the alignment pattern nearest to the corner that no
    /// finder pattern holds: nothing else is known there.
    fn is_last(&self, size: usize) -> bool {
        self.row.min(self.column) >= size - 9
    }
}

/// The modules with the same color in every code of `size` modules a side: its
/// finder patterns with the light line around them, its timing patterns and its
/// alignment patterns, row after row.
fn known(size: usize) -> Vec<Known> {
    let centers = alignment_centers((size - 17) / 4);
    let near = |module: usize| centers.iter().position(|it| it.abs_diff(module) <= 2);
    let color = |row: usize, column: usize| {
        // as in the first finder pattern
        let (down, across) = (row.min(size - 1 - row), column.min(size - 1 - column));
        if down < 8 && across < 8 && (row == down || column == across) {
            return Some(!matches!(down.abs_diff(3).max(across.abs_diff(3)), 2 | 4));
        }
        if row == 6 || column == 6 {
            return Some((row + column).is_multiple_of(2));
        }
        let (one, other) = (near(row)?, near(column)?);
        let last = centers.len() - 1;
        let is_finder = [(0, 0), (0, last), (last, 0)].contains(&(one, other));
        let far = row
            .abs_diff(centers[one])
            .max(column.abs_diff(centers[other]));
        (!is_finder).then_some(far != 1)
    };
    (0..size * size)
        .filter_map(|at| {
            let (row, column) = (at / size, at % size);
            color(row, column).map(|dark| Known { row, column, dark })
        })
        .collect()
}

/// Every module of a grid, with its color there, or its own when it is `known`.
fn all(modules: &Modules, known: &[Known]) -> Vec<Known> {
    let size = modules.size();
    let mut all: Vec<Known> = (0..size * size)
        .map(|at| Known {
            row: at / size,
            column: at % size,
            dark: modules.dark(at / size, at % size),
        })
        .collect();
    for it in known {
        all[it.row * size + it.column] = *it;
    }
    all
}

/// The light of the modules of a grid, and of [`REACH`] more around it, about
/// their mean and in units of what they vary by.
struct Lights {
    size: usize,
    light: Vec<f64>,
}

impl Lights {
    #[expect(clippy::cast_precision_loss, reason = "a grid of 181 modules at most")]
    fn of(plane: &Plane<'_>, grid: &Perspective, size: usize) -> Self {
        let across = size + ACROSS - 1;
        let on = |module: usize| module as f64 + 0.5 - REACH as f64;
        let mut light: Vec<f64> = (0..across * across)
            .map(|at| plane.at(grid.at((on(at % across), on(at / across)))))
            .collect();
        let mean = light.iter().sum::<f64>() / light.len() as f64;
        for light in &mut light {
            *light -= mean;
        }
        let varies = light.iter().map(|light| light * light).sum::<f64>() / light.len() as f64;
        let by = varies.sqrt().max(1.0);
        for light in &mut light {
            *light /= by;
        }
        Self { size, light }
    }

    /// The light of a module and of those around it, row after row, and one for
    /// what is the same everywhere.
    fn around(&self, row: usize, column: usize) -> [f64; WEIGHTS] {
        let across = self.size + ACROSS - 1;
        let mut around = [1.0; WEIGHTS];
        for (at, light) in around.as_chunks_mut::<ACROSS>().0.iter_mut().enumerate() {
            light.copy_from_slice(&self.light[(row + at) * across + column..][..ACROSS]);
        }
        around
    }

    /// How well the light of the modules `known` follows their color, from -1
    /// to 1 (the correlation of the two).
    #[expect(clippy::cast_precision_loss, reason = "a grid of 177 modules at most")]
    fn follows(&self, known: &[Known]) -> f64 {
        let across = self.size + ACROSS - 1;
        let pairs = known.iter().map(|it| {
            let light = self.light[(it.row + REACH) * across + it.column + REACH];
            (light, if it.dark { -1.0 } else { 1.0 })
        });
        let count = known.len() as f64;
        let mean = |of: &dyn Fn((f64, f64)) -> f64| pairs.clone().map(of).sum::<f64>() / count;
        let (light, color) = (mean(&|it| it.0), mean(&|it| it.1));
        let both = mean(&|it| it.1 * it.0) - light * color;
        let lights = mean(&|it| it.0 * it.0) - light * light;
        // the square of a color is 1
        let colors = 1.0 - color * color;
        both / (lights * colors).sqrt().max(f64::EPSILON)
    }

    /// Whether the grid reads (`each`), by the weights that the modules `known`
    /// give, or else by those that all of its modules give, with the colors
    /// that the first ones said.
    fn is_read(&self, known: &[Known], mut each: impl FnMut(&Modules) -> bool) -> bool {
        let Some(modules) = self.colored(known) else {
            return false;
        };
        if each(&modules) {
            return true;
        }
        self.colored(&all(&modules, known))
            .is_some_and(|modules| each(&modules))
    }

    /// The modules, each dark where its light and the light around it come
    /// under zero by the weights that the modules `known` give.
    fn colored(&self, known: &[Known]) -> Option<Modules> {
        let weights = self.weights(known)?;
        Some(Modules::sampled(self.size, |row, column| {
            let around = self.around(row, column);
            let light = around.iter().zip(&weights).map(|(light, by)| light * by);
            light.sum::<f64>() < 0.0
        }))
    }

    /// The weights of the light of a module and of those around it that come
    /// nearest to its color, 1 where it is light and -1 where it is dark, over
    /// the modules `known` (least squares).
    #[expect(clippy::cast_precision_loss, reason = "a grid of 177 modules at most")]
    fn weights(&self, known: &[Known]) -> Option<[f64; WEIGHTS]> {
        let mut sums = [[0.0; WEIGHTS + 1]; WEIGHTS];
        for it in known {
            let around = self.around(it.row, it.column);
            let mut terms = [if it.dark { -1.0 } else { 1.0 }; WEIGHTS + 1];
            terms[..WEIGHTS].copy_from_slice(&around);
            for (sums, one) in sums.iter_mut().zip(around) {
                for (sum, term) in sums.iter_mut().zip(terms) {
                    *sum += one * term;
                }
            }
        }
        // the weight that is for no light is free
        for (at, sums) in sums.iter_mut().take(WEIGHTS - 1).enumerate() {
            sums[at] += HELD * known.len() as f64;
        }
        solved(sums)
    }
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap,
        clippy::cast_sign_loss,
        clippy::float_cmp,
        clippy::many_single_char_names
    )]

    use std::cell::Cell;

    use super::super::occurrence::{UNIT_PIXEL, grid_symbol};
    use super::super::qr_grid_engine::{Decision, decide, read_blurred};
    use super::super::{FormatFilter, decode_filtered};
    use super::*;

    const TEXT: &[u8] = b"small and blurred";
    const INK: f64 = 30.0;
    const PAPER: f64 = 225.0;

    /// The modules of a page, `true` where they are dark.
    #[derive(Clone)]
    struct Page {
        size: usize,
        dark: Vec<bool>,
    }

    impl Page {
        /// A code that holds `text`, right at the edges of the page.
        fn holding(text: &[u8], version: i16) -> Self {
            let version = qrcode::Version::Normal(version);
            let code = qrcode::QrCode::with_version(text, version, qrcode::EcLevel::M).unwrap();
            let dark = |color| color == qrcode::Color::Dark;
            Self {
                size: code.width(),
                dark: code.into_colors().into_iter().map(dark).collect(),
            }
        }

        fn code(version: i16) -> Self {
            Self::holding(TEXT, version)
        }

        /// Rows of finder patterns, each at the side of the next as in a code
        /// of `size` modules, a timing pattern on both sides between them.
        fn patterns(many: usize, size: usize) -> Self {
            let apart = size - 7;
            let size = (many - 1) * apart + 7;
            let dark = |at: usize| {
                let (row, column) = (at / size % apart, at % size % apart);
                if row < 7 && column < 7 {
                    return row.abs_diff(3).max(column.abs_diff(3)) != 2;
                }
                matches!(row, 0 | 6) && column % 2 == 0 || matches!(column, 0 | 6) && row % 2 == 0
            };
            Self {
                size,
                dark: (0..size * size).map(dark).collect(),
            }
        }

        fn with(mut self, change: impl Fn(usize, usize, bool) -> bool) -> Self {
            for (at, dark) in self.dark.iter_mut().enumerate() {
                *dark = change(at / self.size, at % self.size, *dark);
            }
            self
        }

        /// The page seen with its corners at these places of an image, through
        /// a lens that spreads each point over about `blur` pixels.
        fn seen(&self, corners: [At; 4], (width, height): (usize, usize), blur: f64) -> LumaImage {
            let [a, b, c, d, e, f, g, h] = Perspective::onto(&corners, self.size).unwrap().0;
            // the page's own place under a place of the image
            let on = |(x, y): At| {
                let over = (d * h - e * g) * x + (b * g - a * h) * y + a * e - b * d;
                (
                    ((e - f * h) * x + (c * h - b) * y + b * f - c * e) / over,
                    ((f * g - d) * x + (a - c * g) * y + c * d - a * f) / over,
                )
            };
            let inside = |v: f64| (0.0..self.size as f64).contains(&v);
            let light = |at: usize| {
                let (x, y) = ((at % width) as f64, (at / width) as f64);
                let parts = (0..64).map(|part| {
                    let part = (f64::from(part % 8), f64::from(part / 8));
                    let (along, down) = on((x + part.0 / 8.0 - 0.4375, y + part.1 / 8.0 - 0.4375));
                    let is_dark = inside(along)
                        && inside(down)
                        && self.dark[down as usize * self.size + along as usize];
                    if is_dark { INK } else { PAPER }
                });
                parts.sum::<f64>() / 64.0
            };
            let sharp: Vec<f64> = (0..width * height).map(light).collect();
            let far = (3.0 * blur).ceil() as usize;
            let part = |off: usize| (-0.5 * (off as f64 / blur.max(1e-9)).powi(2)).exp();
            let blurred = |light: &[f64], step: usize, many: usize, place: usize, line: usize| {
                let around = (0..=2 * far).filter_map(|off| {
                    let to = (place + off).checked_sub(far)?.min(many - 1);
                    Some((light[line + to * step], part(off.abs_diff(far))))
                });
                let (sum, all) = around.fold((0.0, 0.0), |(sum, all), (light, share)| {
                    (sum + light * share, all + share)
                });
                sum / all
            };
            let rows: Vec<f64> = (0..width * height)
                .map(|at| blurred(&sharp, 1, width, at % width, at - at % width))
                .collect();
            let light = (0..width * height)
                .map(|at| blurred(&rows, width, height, at / width, at % width).round() as u8);
            LumaImage::new(light.collect(), width as u32, height as u32)
        }

        /// The page seen from right above, each module `module` pixels, with
        /// four light modules around it.
        fn flat(&self, module: f64, blur: f64) -> LumaImage {
            let side = ((self.size + 8) as f64 * module).ceil() as usize;
            self.seen(self.corners(module), (side, side), blur)
        }

        /// Where its corners are then.
        fn corners(&self, module: f64) -> [At; 4] {
            let (near, far) = (4.0 * module, (self.size + 4) as f64 * module);
            let corners = [(near, near), (far, near), (far, far), (near, far)];
            corners.map(|(x, y)| (x - 0.5, y - 0.5))
        }
    }

    fn texts(luma: &LumaImage) -> Vec<Vec<u8>> {
        let (found, cut) = read_blurred(luma, Ends::NEVER);
        assert!(!cut);
        found.into_iter().map(|read| read.raw).collect()
    }

    /// What the readers of black and white images read of one.
    fn others(luma: &LumaImage) -> Vec<Vec<u8>> {
        let found = decode_filtered(luma, FormatFilter::All).detections;
        found.into_iter().map(|read| read.raw).collect()
    }

    /// The grids a look shows until `ends` ends it, none of them read, and
    /// whether it was cut.
    fn shown(luma: &LumaImage, ends: Ends<'_>) -> (Vec<(usize, [Point; 4])>, bool) {
        let mut grids = Vec::new();
        let cut = look(luma, ends, |modules, bounds| {
            grids.push((modules.size(), bounds));
            false
        });
        (grids, cut)
    }

    fn off(one: At, other: At) -> f64 {
        length(less(one, other))
    }

    /// One of them, of version 7, reads by the weights of all of its modules
    /// alone.
    #[test]
    fn a_code_reads_that_no_threshold_gives_back() {
        // the pixels of a module, and how far the light runs in modules
        for (version, module, blur) in [
            (2, 1.2, 0.5),
            (2, 2.2, 0.7),
            (4, 1.2, 0.6),
            (4, 1.8, 0.7),
            (7, 1.5, 0.7),
            (7, 2.6, 0.7),
            (10, 1.5, 0.7),
            (10, 2.2, 0.7),
        ] {
            let luma = Page::code(version).flat(module, blur * module);
            let what = format!("version {version}, {module} pixels a module, blur {blur}");
            assert_eq!(others(&luma), [b""; 0], "{what}");
            assert_eq!(texts(&luma), [TEXT], "{what}");
        }
    }

    #[test]
    fn a_large_code_reads_in_a_smaller_copy() {
        for module in [6.0, 12.0] {
            let luma = Page::code(7).flat(module, 0.6 * module);
            assert_eq!(others(&luma), [b""; 0]);
            let marks = Plane::of(&luma).marks(Ends::NEVER);
            assert_eq!(marks, Some(vec![]), "its patterns are too large here");
            assert_eq!(texts(&luma), [TEXT]);
        }
    }

    #[test]
    fn a_code_reads_turned_leaning_mirrored_and_at_the_edge() {
        let page = Page::code(4);
        // the last corner is where no quarter turn puts it
        let leaning = [(12.0, 30.0), (74.0, 8.0), (90.0, 67.0), (30.0, 86.0)];
        let mirrored = [0, 3, 2, 1].map(|at| leaning[at]);
        for corners in [leaning, mirrored] {
            assert_eq!(texts(&page.seen(corners, (104, 100), 0.9)), [TEXT]);
        }
        let side = 66.0;
        let edges = [(0.0, 0.0), (side, 0.0), (side, side), (0.0, side)];
        let luma = page.seen(edges.map(|(x, y)| (x - 0.5, y - 0.5)), (66, 66), 1.0);
        assert_eq!(texts(&luma), [TEXT], "no light around it");
    }

    #[test]
    fn a_grid_lies_where_its_code_does() {
        let page = Page::code(4);
        let size = page.size as f64;
        for scale in [1.0, 2.0, 4.0] {
            let corners = [(12.0, 30.0), (74.0, 8.0), (90.0, 67.0), (30.0, 86.0)];
            let corners = corners.map(|(x, y)| (x * scale, y * scale));
            let (wide, high) = (104 * scale as usize, 100 * scale as usize);
            let luma = page.seen(corners, (wide, high), 0.9 * scale);
            let (found, _) = read_blurred(&luma, Ends::NEVER);
            let [read] = &found[..] else {
                panic!("{} reads at {scale}", found.len());
            };
            // one module past the last ones, as the report takes them back
            let laid = Perspective::onto(&corners, page.size).unwrap();
            let far = size + 1.0;
            let want = [(0.0, 0.0), (far, 0.0), (far, far), (0.0, far)].map(|at| laid.at(at));
            for (at, want) in read.corners.unwrap().iter().zip(want) {
                let at = (f64::from(at.x), f64::from(at.y));
                assert!(off(at, want) < 1.5 * scale, "{at:?} for {want:?}");
            }
        }
    }

    /// The other codes of an image are read with the first one: those of the
    /// same size in it, no pattern of one in the grid of another.
    #[test]
    fn codes_side_by_side_read_together() {
        let (one, other) = (Page::code(2), Page::holding(b"beside", 1));
        let size = one.size + 8 + other.size;
        let dark = |at: usize| {
            let (row, column) = (at / size, at % size);
            if column < one.size {
                row < one.size && one.dark[row * one.size + column]
            } else {
                let from = one.size + 8;
                (column >= from && row < other.size) && other.dark[row * other.size + column - from]
            }
        };
        let page = Page {
            size,
            dark: (0..size * size).map(dark).collect(),
        };
        let mut read = texts(&page.flat(2.2, 1.1));
        read.sort();
        assert_eq!(read, [&b"beside"[..], TEXT]);
    }

    /// Four patterns at the corners of a square are four threes; one that
    /// reads takes its patterns, and leaves none to the three others.
    #[test]
    fn a_pattern_is_in_one_code_only() {
        let luma = Page::patterns(2, 25).flat(2.0, 0.6);
        let looked = |reads: bool| {
            let mut grids = 0;
            look(&luma, Ends::NEVER, |_, _| {
                grids += 1;
                reads
            });
            grids
        };
        assert_eq!(looked(true), 1);
        assert!(looked(false) > 2, "{}", looked(false));
    }

    /// A grid that shows the patterns of a code and holds nothing gives no
    /// text.
    #[test]
    fn a_grid_that_does_not_verify_gives_nothing() {
        let page = Page::code(4);
        let size = page.size;
        let known = known(size);
        let is_known = |row, column| {
            let at = |it: &Known| (it.row, it.column) == (row, column);
            known.iter().any(at)
        };
        // one module of two of its data turned over
        let spoiled = page.clone().with(|row, column, dark| {
            dark ^ (!is_known(row, column) && (row * 7 + column * 3) % 4 < 2)
        });
        assert_eq!(texts(&page.flat(2.2, 1.1)), [TEXT]);
        let luma = spoiled.flat(2.2, 1.1);
        assert!(!shown(&luma, Ends::NEVER).0.is_empty(), "it is looked at");
        assert_eq!(texts(&luma), [b""; 0]);
    }

    /// An image as large as `rows`, from their light.
    fn plane<const WIDE: usize>(rows: &[[u8; WIDE]]) -> Plane<'static> {
        Plane {
            width: WIDE,
            height: rows.len(),
            light: Cow::Owned(rows.concat()),
        }
    }

    #[test]
    fn a_smaller_copy_has_the_mean_of_each_four_pixels() {
        let copy = plane(&[
            [10, 20, 30, 41, 9],
            [11, 22, 30, 41, 9],
            [0, 0, 255, 255, 9],
            [1, 1, 255, 255, 9],
            [9, 9, 9, 9, 9],
        ])
        .halved();
        assert_eq!((copy.width, copy.height), (2, 2));
        assert_eq!(copy.light[..], [16, 36, 1, 255]);
    }

    #[test]
    fn the_light_is_told_between_pixels_and_never_past_the_last_ones() {
        let plane = plane(&[[0, 100, 200], [40, 140, 240]]);
        for (at, light) in [
            ((0.5, 0.0), 50.0),
            ((1.0, 0.5), 120.0),
            ((1.25, 0.25), 135.0),
            ((2.0, 1.0), 240.0),
            ((-3.0, -3.0), 0.0),
            ((9.0, -9.0), 200.0),
            ((9.0, 9.0), 240.0),
        ] {
            assert_eq!(plane.at(at), light, "{at:?}");
        }
    }

    // ---- finder patterns ----

    #[test]
    fn the_turns_of_a_line_are_placed_in_fractions_of_a_pixel() {
        assert_eq!(halfway(&[200, 200, 100, 0, 0], 0, 3), 2.0);
        assert_eq!(halfway(&[200, 160, 0], 0, 2), 1.375);
        assert_eq!(halfway(&[0, 40, 200], 0, 2), 1.375);
        // the last time that it passes there
        assert_eq!(halfway(&[200, 90, 110, 0], 0, 3), 2.0 + 10.0 / 110.0);
        assert_eq!(halfway(&[200, 100, 100, 0], 0, 3), 1.0);
        assert_eq!(halfway(&[0, 100, 100, 200], 0, 3), 1.0);
        assert_eq!(halfway(&[7, 3, 7], 0, 2), 2.0);
        assert_eq!(halfway(&[7, 7], 0, 0), 0.0);

        let told = |line: &[u8]| {
            let mut told = Vec::new();
            runs(line, |ends| told.push(ends));
            told
        };
        // the line ends the runs that it cuts, at its own ends
        let line = [0, 0, 200, 200, 0, 0, 200, 0];
        let want = [
            [-0.5, -0.5, -0.5, -0.5, -0.5, 1.5],
            [-0.5, -0.5, -0.5, 1.5, 3.5, 5.5],
            [-0.5, 1.5, 3.5, 5.5, 6.5, 7.5],
        ];
        assert_eq!(told(&line)[..], want);
        assert_eq!(told(&[]).len(), 1);
    }

    /// The light has to turn back by [`TURN`] levels for a run to end.
    #[test]
    fn noise_ends_no_run() {
        let dip = |by: u8| [200, 200 - by, 200, 200 - by, 200, 0, 200];
        let told = |line: &[u8]| {
            let mut dark = 0;
            runs(line, |_| dark += 1);
            dark
        };
        let last = 1;
        assert_eq!(told(&dip(TURN - 1)), 1 + last);
        assert_eq!(told(&dip(TURN)), 3 + last);
    }

    #[test]
    fn a_pattern_has_the_runs_of_one() {
        let ends = |runs: [f64; 5]| {
            let mut at = 10.0;
            let mut ends = [at; 6];
            for (end, run) in ends[1..].iter_mut().zip(runs) {
                at += run;
                *end = at;
            }
            ends
        };
        let (middle, module) = pattern(ends([2.0, 2.0, 6.0, 2.0, 2.0])).unwrap();
        assert!((middle - 17.0).abs() < 1e-9 && (module - 2.0).abs() < 1e-9);
        // a blur takes from the light runs what it gives to the middle
        assert!(pattern(ends([2.6, 0.5, 7.8, 0.5, 2.6])).is_some());
        assert!(
            pattern(ends([2.0, 0.1, 9.8, 0.1, 2.0])).is_none(),
            "no light"
        );
        assert!(
            pattern(ends([2.8, 2.8, 2.8, 2.8, 2.8])).is_none(),
            "even bars"
        );
        assert!(pattern(ends([4.0, 2.0, 6.0, 1.0, 1.0])).is_none());
        // a run right as far from its length as it may not be
        let (module, long) = (0.828_125, 1.573_437_5);
        assert_eq!(long - module, OFF * module);
        for (long, is_one) in [(1.573, true), (long, false)] {
            let ends = [0.0, long, 2.2, 4.2, 5.0, 7.0 * module];
            assert_eq!(pattern(ends).is_some(), is_one, "{long}");
        }
        // the pixels of a module
        for (module, is_one) in [(0.7, false), (0.9, true), (2.9, true), (4.1, false)] {
            let runs = [1.0, 1.0, 3.0, 1.0, 1.0].map(|run| run * module);
            assert_eq!(pattern(ends(runs)).is_some(), is_one, "{module}");
        }
    }

    #[test]
    fn finder_patterns_are_found_in_their_middle() {
        for module in [1.3, 1.7, 2.6] {
            let luma = Page::patterns(3, 25).flat(module, 0.4 * module);
            let marks = Plane::of(&luma).marks(Ends::NEVER).unwrap();
            assert_eq!(marks.len(), 9, "{module} pixels a module");
            for (at, mark) in marks.iter().enumerate() {
                let middle = |step: usize| (step as f64 * 18.0 + 7.5) * module - 0.5;
                let want = (middle(at % 3), middle(at / 3));
                assert!(off(mark.middle, want) < 0.15 * module, "{mark:?}, {want:?}");
                let wide = mark.module / module;
                assert!((0.95..1.2).contains(&wide), "{wide} at {module}");
            }
        }
    }

    #[test]
    fn a_pattern_holds_what_is_within_two_modules_of_its_middle() {
        let mark = mark(10.0, 10.0, 3.0);
        assert!(mark.holds((15.9, 4.1)) && mark.holds((4.1, 15.9)));
        assert!(!mark.holds((16.0, 10.0)) && !mark.holds((10.0, 4.0)));
    }

    #[test]
    fn a_column_is_read_as_far_on_both_sides() {
        let plane = plane(&[[0_u8; 2]; 100]);
        for (y, along, rows) in [
            (50, 2.0, 34..67),
            (50, 3.9, 21..80),
            (3, 2.0, 0..20),
            (95, 2.0, 79..100),
        ] {
            assert_eq!(plane.rows(y, along), rows);
        }
    }

    /// The light around a pattern may be hidden in one way of eight.
    #[test]
    fn a_pattern_has_light_all_around() {
        let mark = mark(10.0, 10.0, 2.0);
        // its middle, and the light around it but `hidden` that way
        let is_ringed = |hidden: &[usize]| {
            let mut rows = [[200_u8; 21]; 21];
            for row in &mut rows[8..13] {
                row[8..13].fill(30);
            }
            for &way in hidden {
                let (down, along) = (way as f64 * std::f64::consts::FRAC_PI_4).sin_cos();
                let (x, y) = ((10.0 + 4.0 * along) as usize, (10.0 + 4.0 * down) as usize);
                for row in &mut rows[y..y + 2] {
                    row[x..x + 2].fill(30);
                }
            }
            plane(&rows).is_ringed(&mark)
        };
        assert!(is_ringed(&[]));
        for one in 0..8 {
            assert!(is_ringed(&[one]), "{one}");
            for other in 0..one {
                assert!(!is_ringed(&[one, other]), "{one} and {other}");
            }
        }
        assert!(!plane(&[[90; 21]; 21]).is_ringed(&mark), "an even light");
    }

    /// What has the runs of a finder pattern along a row, or along a row and a
    /// column, and is none.
    #[test]
    fn bars_and_crosses_are_no_finder_patterns() {
        let is_dark = |away: usize| matches!(away, 0 | 1 | 3);
        let square = |row: usize, column: usize, _| {
            row.abs_diff(10).max(column.abs_diff(10)) != 2
                && row.abs_diff(10).max(column.abs_diff(10)) < 4
        };
        let bars = |_: usize, column: usize, _| is_dark(column.abs_diff(10));
        // the runs of one in the middle row and in the middle column, and dark
        // where its light line has its corners
        let cross = |row: usize, column: usize, dark| {
            let (down, across) = (row.abs_diff(10), column.abs_diff(10));
            square(row, column, dark)
                || down == 2 && across == 2
                || down == 2 && across == 1
                || down == 1 && across == 2
        };
        let blank = Page {
            size: 21,
            dark: vec![false; 21 * 21],
        };
        let found = |change: &dyn Fn(usize, usize, bool) -> bool| {
            let luma = blank.clone().with(change).flat(2.4, 0.8);
            Plane::of(&luma).marks(Ends::NEVER).unwrap().len()
        };
        assert_eq!(found(&square), 1);
        assert_eq!(found(&bars), 0, "no column says so");
        assert_eq!(found(&cross), 0, "it is not light all around");
    }

    /// A pattern is as high as it is wide, but for a code that leans.
    #[test]
    fn a_stretched_pattern_is_no_finder_pattern() {
        let page = Page::patterns(1, 25);
        let found = |wide: f64, high: f64| {
            let (left, top) = (4.0 * wide - 0.5, 4.0 * high - 0.5);
            let (right, bottom) = (left + 7.0 * wide, top + 7.0 * high);
            let corners = [(left, top), (right, top), (right, bottom), (left, bottom)];
            let side = |module: f64| (15.0 * module).ceil() as usize;
            let luma = page.seen(corners, (side(wide), side(high)), 0.6);
            Plane::of(&luma).marks(Ends::NEVER).unwrap().len()
        };
        assert_eq!([found(2.0, 2.0), found(2.0, 2.6), found(2.6, 2.0)], [1; 3]);
        assert_eq!([found(2.0, 3.1), found(3.1, 2.0)], [0; 2]);
    }

    // ---- three of them ----

    fn mark(x: f64, y: f64, module: f64) -> Mark {
        Mark {
            middle: (x, y),
            module,
        }
    }

    #[test]
    fn three_patterns_at_a_right_angle_are_a_code() {
        // a code of 25 modules of 2 pixels
        let [first, beside, below] = [
            mark(10.0, 10.0, 2.0),
            mark(46.0, 10.0, 2.0),
            mark(10.0, 46.0, 2.0),
        ];
        let found = |marks: &[Mark]| threes(marks);
        for marks in [[first, beside, below], [below, first, beside]] {
            let three = found(&marks);
            assert_eq!(three.len(), 1);
            assert_eq!(three[0].marks, [(10.0, 10.0), (46.0, 10.0), (10.0, 46.0)]);
            assert_eq!((three[0].size, three[0].askew), (25.0, 0.0));
        }
        let with_below = |below: Mark| found(&[first, beside, below]).len();
        assert_eq!(with_below(mark(22.0, 46.0, 2.0)), 1, "it leans");
        assert_eq!(with_below(mark(26.0, 46.0, 2.0)), 0, "too much");
        assert_eq!(with_below(mark(10.0, 46.0, 2.8)), 1);
        assert_eq!(with_below(mark(10.0, 46.0, 3.0)), 0, "larger modules");
        assert_eq!(found(&[first, beside]), []);
        // 14 modules between two patterns are the smallest code, 170 the largest
        let apart = |far: f64| {
            let far = far * 2.0;
            found(&[
                mark(0.0, 0.0, 2.0),
                mark(far, 0.0, 2.0),
                mark(0.0, far, 2.0),
            ])
            .len()
        };
        assert_eq!([10.0, 14.0, 170.0, 184.0].map(apart), [0, 1, 1, 0]);
    }

    /// How many threes `marks` make: a pattern, the one beside it and the one
    /// below it, of these modules.
    fn made(beside: At, below: At, modules: [f64; 3]) -> usize {
        let middles = [(0.0, 0.0), beside, below];
        let marks = middles.iter().zip(modules);
        let marks: Vec<Mark> = marks.map(|(at, module)| mark(at.0, at.1, module)).collect();
        threes(&marks).len()
    }

    #[test]
    fn three_patterns_too_close_are_no_code() {
        // on a diagonal, where a module looks a third larger than it is
        let close = 8.5 * 5.0 * std::f64::consts::FRAC_1_SQRT_2;
        assert_eq!(made((close, close), (-close, close), [5.0; 3]), 0);
        // nine modules away
        assert_eq!(made((27.0, 36.0), (-36.0, 27.0), [5.0; 3]), 1);
    }

    #[test]
    fn each_pattern_of_a_code_is_like_the_two_others() {
        assert!(is_like(1.4, 1.0) && is_like(1.0, 1.4));
        assert!(!is_like(UNLIKE, 1.0));
        let of = |modules| made((72.0, 0.0), (0.0, 72.0), modules);
        assert_eq!(of([2.5, 2.0, 2.5]), 1);
        for unlike in [[2.0, 3.0, 2.5], [2.0, 2.5, 3.0], [2.5, 2.0, 3.0]] {
            assert_eq!(of(unlike), 0, "{unlike:?}");
        }
    }

    #[test]
    fn a_third_pattern_may_be_askew_by_so_much() {
        let of = |x: f64| made((36.0, 0.0), (x, 36.0), [2.0; 3]);
        assert_eq!([0.0, ASKEW * 36.0, 14.5].map(of), [1, 1, 0]);
    }

    /// The most even threes are kept, [`THREES`] at most.
    #[test]
    fn a_wall_of_patterns_gives_so_many_threes() {
        let marks: Vec<Mark> = (0..MARKS)
            .map(|at| mark((at % 8 * 40) as f64, (at / 8 * 40) as f64, 2.0))
            .collect();
        let threes = threes(&marks);
        assert_eq!(threes.len(), THREES);
        assert!(threes.iter().all(|three| three.askew == 0.0));
    }

    /// The contract (07-pipeline property 11) and the look count alike.
    #[test]
    fn the_contract_states_the_bounds_of_the_look() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../spec/07-pipeline.md");
        let contract = std::fs::read_to_string(path).unwrap();
        let words: Vec<&str> = contract.split_whitespace().collect();
        let contract = words.join(" ");
        let nth = |many: usize| ["fourth", "eighth"][many / 4 - 1];
        for stated in [
            format!("*finder patterns*, {MARKS} at most"),
            format!("*codes*, {THREES} at most"),
            format!(
                "A module takes {} to {} pixels",
                MODULE.start(),
                MODULE.end()
            ),
            format!("At least {} % of their modules", (100.0 * BEATS).round()),
            format!("(a correlation of {FOLLOWS} or more)"),
            format!("ends with the {} grid that does not", nth(TRIED)),
            format!(
                "ends with the {} grid that reads neither time",
                nth(WEIGHED)
            ),
            format!("down to {SMALLEST} pixels"),
        ] {
            assert!(contract.contains(&stated), "{stated}");
        }
    }

    // ---- the grid ----

    /// The modules said to be the same in every code of a size are so in the
    /// codes of another encoder, and none of their patterns is left out.
    #[test]
    fn the_modules_known_are_those_of_every_code() {
        // the modules of its alignment patterns that no timing pattern holds
        for (version, aligned) in [
            (1, 0),
            (2, 25),
            (6, 25),
            (7, 6 * 25 - 2 * 5),
            (14, 13 * 25 - 4 * 5),
            (40, 46 * 25 - 10 * 5),
        ] {
            let codes = [b'a', b'5', 0xC3].map(|byte| Page::holding(&[byte; 10], version));
            let size = codes[0].size;
            let known = known(size);
            for it in &known {
                let color = |code: &Page| code.dark[it.row * size + it.column];
                assert_eq!(codes.each_ref().map(color), [it.dark; 3], "{it:?}");
            }
            let (finder, timing) = (3 * 8 * 8, 2 * (size - 16));
            assert_eq!(known.len(), finder + timing + aligned, "version {version}");
        }
    }

    /// The alignment pattern nearest to the last corner is all that is known
    /// around it.
    #[test]
    fn the_last_pattern_known_is_near_the_last_corner() {
        for (size, many) in [(21, 0), (25, 25), (45, 25), (177, 25)] {
            let last: Vec<Known> = known(size)
                .into_iter()
                .filter(|it| it.is_last(size))
                .collect();
            assert_eq!(last.len(), many);
            let pattern = size - 9..size - 4;
            assert!(
                last.iter()
                    .all(|it| pattern.contains(&it.row) && pattern.contains(&it.column))
            );
        }
    }

    #[test]
    fn the_size_that_the_patterns_say_is_tried_and_the_two_after_it() {
        let tried = |by_them: f64| sizes(by_them).collect::<Vec<_>>();
        assert_eq!(tried(18.0), [21, 25, 29]);
        assert_eq!(tried(24.9), [21, 25, 29]);
        assert_eq!(tried(25.0), [25, 29, 33]);
        assert_eq!(tried(174.0), [173, 177]);
        assert_eq!(tried(189.9), [0; 0]);
    }

    #[test]
    fn timing_patterns_stand_all_or_not_at_all() {
        let page = Page::code(4);
        let place = Perspective::onto(&page.corners(3.0), page.size).unwrap();
        let luma = page.flat(3.0, 0.3);
        assert_eq!(Plane::of(&luma).beats(&place, page.size), 1.0);
        let even = plane(&[[90; 128]; 128]);
        assert_eq!(even.beats(&place, page.size), 0.0);
    }

    /// A blur widens the patterns, and a row that goes through one along its
    /// diagonal too: the timing patterns say how many modules there are
    /// between them.
    #[test]
    fn the_timing_patterns_say_the_size() {
        for version in [1, 6, 8, 10, 14, 20, 25] {
            let page = Page::holding(b"small", version);
            let half = page.size as f64 / 2.0 * 2.2;
            let side = (3.2 * half) as usize;
            for turned in [0.0_f64, 30.0, 45.0, 131.0] {
                let (sin, cos) = turned.to_radians().sin_cos();
                let around = [(-half, -half), (half, -half), (half, half), (-half, half)];
                let middle = 1.6 * half;
                let corners =
                    around.map(|(x, y)| (middle + x * cos - y * sin, middle + x * sin + y * cos));
                let luma = page.seen(corners, (side, side), 1.3);
                let plane = Plane::of(&luma);
                let guesses = plane.guesses(&plane.marks(Ends::NEVER).unwrap());
                let sizes: Vec<usize> = guesses.iter().map(|guess| guess.size).collect();
                assert_eq!(sizes.first(), Some(&page.size), "turned by {turned}");
                assert!(guesses[0].beats > 0.9, "{}", guesses[0].beats);
            }
        }
    }

    #[test]
    fn a_grid_settles_where_its_patterns_stand() {
        let page = Page::code(4);
        // a last corner two modules away from where three patterns put it
        let corners = [(8.0, 8.0), (80.0, 10.0), (85.0, 86.0), (9.0, 82.0)];
        let luma = page.seen(corners, (94, 94), 0.8);
        let plane = Plane::of(&luma);
        let marks = plane.marks(Ends::NEVER).unwrap();
        let guess = &plane.guesses(&marks)[0];
        assert_eq!(guess.size, page.size);
        let known = known(page.size);
        let settled = plane.settled(guess, &known);
        let truth = Perspective::onto(&corners, page.size).unwrap();
        let far = page.size as f64;
        for at in [(0.0, 0.0), (far, 0.0), (far, far), (0.0, far), (16.0, 20.0)] {
            let away = off(settled.at(at), truth.at(at));
            assert!(away < 0.6, "{away} pixels away at {at:?}");
        }
        let away = off(guess.laid.place.at((far, far)), truth.at((far, far)));
        assert!(away > 2.0, "{away}");
    }

    /// The corner that no finder pattern holds is found three modules away from
    /// where they put it, on any side, and those they hold half a module away.
    #[test]
    fn a_grid_settles_from_as_far_as_it_is_looked_for() {
        let page = Page::code(4);
        let (row, column) = ((2.9, 0.7), (-0.5, 2.8));
        let on = |along: f64, down: f64| {
            (
                32.0 + along * row.0 + down * column.0,
                12.0 + along * row.1 + down * column.1,
            )
        };
        let far = page.size as f64;
        let known = known(page.size);
        for (along, down) in [(3.3, 3.3), (3.3, -3.3), (-3.3, 3.3), (-3.3, -3.3)] {
            let corners = [
                on(0.0, 0.0),
                on(far, 0.0),
                on(far + along, far + down),
                on(0.0, far),
            ];
            let luma = page.seen(corners, (150, 150), 0.8);
            let off_by = [
                on(0.4, -0.3),
                on(far - 0.3, 0.4),
                on(far, far),
                on(0.3, far + 0.4),
            ];
            let guess = Guess {
                marks: [(0.0, 0.0); 3],
                size: page.size,
                laid: Laid::on(off_by, page.size).unwrap(),
                beats: 1.0,
            };
            let settled = Plane::of(&luma).settled(&guess, &known);
            for (at, corner) in [(0.0, 0.0), (far, 0.0), (far, far), (0.0, far)]
                .into_iter()
                .zip(corners)
            {
                let away = off(settled.at(at), corner);
                assert!(away < 0.5, "{away} pixels at {at:?}, {along}, {down}");
            }
        }
    }

    /// Nor does a grid move where the light says nothing.
    #[test]
    fn a_grid_stays_where_the_light_is_even() {
        let corners = [(8.0, 8.0), (80.0, 10.0), (85.0, 86.0), (9.0, 82.0)];
        let guess = Guess {
            marks: [(0.0, 0.0); 3],
            size: 25,
            laid: Laid::on(corners, 25).unwrap(),
            beats: 1.0,
        };
        let settled = plane(&[[90; 94]; 94]).settled(&guess, &known(25));
        assert_eq!(settled, guess.laid.place);
    }

    #[test]
    fn a_grid_lies_on_its_corners() {
        let corners = [(12.0, 30.0), (74.0, 8.0), (90.0, 67.0), (30.0, 86.0)];
        let laid = Perspective::onto(&corners, 21).unwrap();
        for (at, corner) in [(0.0, 0.0), (21.0, 0.0), (21.0, 21.0), (0.0, 21.0)]
            .into_iter()
            .zip(corners)
        {
            assert!(off(laid.at(at), corner) < 1e-9, "{:?}", laid.at(at));
        }
    }

    #[test]
    fn corners_in_a_line_hold_no_grid() {
        let line = [(0.0, 0.0), (10.0, 10.0), (20.0, 20.0), (5.0, 5.0)];
        assert_eq!(Perspective::onto(&line, 21), None);
        // the least that the two sides of the last corner may span
        let thin = |wide: f64| [(9.0, 9.0), (wide, 0.0), (0.0, 0.0), (0.0, 1.0)];
        assert!(Perspective::onto(&thin(f64::EPSILON), 21).is_some());
        assert!(Perspective::onto(&thin(f64::EPSILON / 2.0), 21).is_none());
    }

    /// The report takes the corners of a grid from its bounds, as it does with
    /// those of the other grids.
    #[test]
    fn the_bounds_of_a_grid_give_its_corners_back() {
        let upright = [(12.0, 30.0), (74.0, 20.0), (90.0, 67.0), (30.0, 86.0)];
        for turned in 0..4 {
            let mut corners = upright;
            corners.rotate_left(turned);
            let mirrored = [0, 3, 2, 1].map(|at| corners[at]);
            for corners in [corners, mirrored] {
                let laid = Perspective::onto(&corners, 25).unwrap();
                for pixel in [1.0, 4.0] {
                    let symbol = grid_symbol(laid.bounds(25, pixel), 25, UNIT_PIXEL).unwrap();
                    for (at, corner) in symbol.iter().zip(corners) {
                        let at = (f64::from(at.x), f64::from(at.y));
                        let want = ((corner.0 + 0.5) * pixel, (corner.1 + 0.5) * pixel);
                        assert!(off(at, want) < 1e-3, "{at:?} for {want:?}");
                    }
                }
            }
        }
    }

    // ---- the light ----

    /// The color of a module so many rows and columns away: 1 or -1.
    type Colors<'c> = dyn Fn(i32, i32) -> f64 + 'c;

    /// The light of the modules of a page, what `of` makes of the colors around
    /// each.
    fn lights(page: &Page, of: impl Fn(&Colors<'_>) -> f64) -> Lights {
        let across = page.size + 2 * REACH;
        let color = |row: i32, column: i32| {
            let inside = |v: i32| (0..page.size as i32).contains(&v);
            let dark = inside(row)
                && inside(column)
                && page.dark[row as usize * page.size + column as usize];
            if dark { -1.0 } else { 1.0 }
        };
        let light = (0..across * across).map(|at| {
            let (row, column) = (
                (at / across) as i32 - REACH as i32,
                (at % across) as i32 - REACH as i32,
            );
            of(&|down, along| color(row + down, column + along))
        });
        Lights {
            size: page.size,
            light: light.collect(),
        }
    }

    /// Light that runs to the modules beside by three quarters of what each
    /// keeps, and to the ones across from them by half: a light module among
    /// dark ones is darker than a dark one among light ones.
    #[test]
    fn the_modules_known_give_the_others_their_color_back() {
        let page = Page::code(4);
        let known = known(page.size);
        let run = |color: &Colors<'_>| {
            let beside = color(0, 1) + color(1, 0) + color(0, -1) + color(-1, 0);
            let across = color(1, 1) + color(1, -1) + color(-1, 1) + color(-1, -1);
            0.4 * color(0, 0) + 0.09 * beside + 0.04 * across
        };
        let lights = lights(&page, run);
        let wrong = |dark: &dyn Fn(usize, usize) -> bool| {
            let modules = page.dark.iter().enumerate();
            let is_wrong =
                |&(at, &is_dark): &(usize, &bool)| dark(at / page.size, at % page.size) != is_dark;
            modules.filter(is_wrong).count()
        };
        let across = page.size + 2 * REACH;
        let dark = |row, column| lights.light[(row + REACH) * across + column + REACH] < 0.0;
        assert_eq!(wrong(&dark), 26, "by a threshold");
        // by the modules known, then by all of them, with the colors these said
        let mut grids = Vec::new();
        assert!(!lights.is_read(&known, |modules| {
            grids.push(wrong(&|row, column| modules.dark(row, column)));
            false
        }));
        assert_eq!(grids, [0, 0]);
        let mut tried = 0;
        assert!(lights.is_read(&known, |_| {
            tried += 1;
            true
        }));
        assert_eq!(tried, 1, "nothing after one that reads");
    }

    #[test]
    fn light_follows_the_colors_or_not() {
        let page = Page::code(4);
        let known = known(page.size);
        let follows = |of: &dyn Fn(&Colors<'_>) -> f64| lights(&page, of).follows(&known);
        assert!((follows(&|color| color(0, 0)) - 1.0).abs() < 1e-9);
        assert!((follows(&|color| -3.0 * color(0, 0) + 7.0) + 1.0).abs() < 1e-9);
        assert!(follows(&|color| color(0, 0) + color(0, 1)) < 0.9);
        assert_eq!(follows(&|_| 1.0), 0.0, "an even light says nothing");
    }

    /// About its mean, and as varied as any other: a faint code shows the light
    /// of a clear one.
    #[test]
    fn the_light_is_told_in_units_of_what_it_varies_by() {
        let page = Page::code(4);
        let place = Perspective::onto(&page.corners(3.0), page.size).unwrap();
        let luma = page.flat(3.0, 0.3);
        let faint = luma.data().iter().map(|&light| 100 + light / 5).collect();
        let faint = LumaImage::new(faint, luma.width(), luma.height());
        let [one, other] = [&luma, &faint].map(|luma| {
            let lights = Lights::of(&Plane::of(luma), &place, page.size);
            let mean = |of: &dyn Fn(f64) -> f64| {
                lights.light.iter().map(|&light| of(light)).sum::<f64>() / lights.light.len() as f64
            };
            assert!(mean(&|light| light).abs() < 1e-9);
            assert!((mean(&|light| light * light) - 1.0).abs() < 1e-9);
            lights.light
        });
        let off = one
            .iter()
            .zip(&other)
            .map(|(one, other)| (one - other).abs());
        assert!(off.fold(0.0, f64::max) < 0.05);
    }

    /// Two modules far from each other, a light one and a dark one, and no
    /// light but theirs.
    fn two_modules() -> ([Known; 2], Lights) {
        let size = 21;
        let known = [(3, 4, false), (15, 12, true)];
        let known = known.map(|(row, column, dark)| Known { row, column, dark });
        let across = size + 2 * REACH;
        let mut light = vec![0.0; across * across];
        for it in &known {
            let at = (it.row + REACH) * across + it.column + REACH;
            light[at] = if it.dark { -1.0 } else { 1.0 };
        }
        (known, Lights { size, light })
    }

    #[test]
    fn the_weights_are_held_as_much_by_few_modules_as_by_many() {
        let (known, lights) = two_modules();
        let middle = ACROSS * REACH + REACH;
        for many in [1, 50] {
            let weights = lights.weights(&known.repeat(many)).unwrap();
            for (at, weight) in weights.into_iter().enumerate() {
                let want = if at == middle {
                    1.0 / (1.0 + HELD)
                } else {
                    0.0
                };
                assert!((weight - want).abs() < 1e-12, "{weight} at {at}");
            }
        }
        // where all is dark, the weight for no light says so by itself
        let dark = Lights {
            light: vec![0.0; lights.light.len()],
            ..lights
        };
        let weights = dark.weights(&known[1..].repeat(4)).unwrap();
        assert_eq!(weights[..WEIGHTS - 1], [0.0; WEIGHTS - 1]);
        assert_eq!(weights[WEIGHTS - 1], -1.0);
    }

    #[test]
    fn a_module_is_light_where_its_light_says_nothing() {
        let (known, lights) = two_modules();
        let modules = lights.colored(&known).unwrap();
        let dark = (0..21 * 21).filter(|at| modules.dark(at / 21, at % 21));
        assert_eq!(dark.collect::<Vec<_>>(), [15 * 21 + 12]);
    }

    #[test]
    fn a_module_known_keeps_its_color() {
        let modules = Modules::sampled(21, |row, _| row < 9);
        let known = [(3, 4, false), (15, 12, true)];
        let known = known.map(|(row, column, dark)| Known { row, column, dark });
        let all = all(&modules, &known);
        assert_eq!(all.len(), 21 * 21);
        for (at, it) in all.iter().enumerate() {
            let place = (at / 21, at % 21);
            assert_eq!((it.row, it.column), place);
            let is_known = matches!(place, (3, 4) | (15, 12));
            assert_eq!(it.dark, (it.row < 9) ^ is_known, "{it:?}");
        }
    }

    // ---- the bounds ----

    /// A code that holds no byte is not given: codewords that say nothing are
    /// what a picture of something else comes nearest to.
    #[test]
    fn a_code_that_holds_nothing_is_not_given() {
        let sure = |text: &[u8]| {
            let mut verifies = false;
            let luma = Page::holding(text, 2).flat(2.0, 0.6);
            look(&luma, Ends::NEVER, |modules, _| {
                verifies |= matches!(decide(modules), Decision::Read { margin: 0.., .. });
                verifies
            });
            (verifies, texts(&luma).len())
        };
        assert_eq!(sure(b"."), (true, 1));
        assert_eq!(sure(b""), (true, 0));
    }

    /// Three patterns where those of a code would be make no code without the
    /// timing patterns between them, and nothing is tried on them.
    #[test]
    fn patterns_without_timing_patterns_are_no_code() {
        let with = Page::patterns(2, 29);
        let mut without = with.clone();
        let is_pattern = |at: usize| at % 22 < 7;
        for (at, dark) in without.dark.iter_mut().enumerate() {
            *dark &= is_pattern(at / with.size) && is_pattern(at % with.size);
        }
        for (page, codes) in [(with, 4), (without, 0)] {
            let luma = page.flat(2.0, 0.6);
            let plane = Plane::of(&luma);
            let marks = plane.marks(Ends::NEVER).unwrap();
            assert_eq!((marks.len(), threes(&marks).len()), (4, 4));
            assert_eq!(plane.guesses(&marks).len(), codes);
        }
    }

    /// The codes that three patterns make in each size of an image, and the
    /// questions a look asks on the rows and before each of them it tries.
    fn asked(luma: &LumaImage) -> (Vec<usize>, usize) {
        let asked = Cell::new(0);
        let ends = Ends {
            late: &|| {
                asked.set(asked.get() + 1);
                false
            },
            ..Ends::NEVER
        };
        let (mut plane, mut guesses) = (Plane::of(luma), Vec::new());
        while plane.width.min(plane.height) >= SMALLEST {
            let marks = plane.marks(ends).unwrap();
            guesses.push(plane.guesses(&marks).len());
            plane = plane.halved();
        }
        let rows = asked.take();
        assert!(!shown(luma, ends).1);
        (guesses, asked.get() - rows)
    }

    /// What a look tries is counted, whatever the image shows.
    #[test]
    fn a_wall_of_patterns_ends_at_the_bounds() {
        let page = Page::patterns(10, 25);
        let wall = page.flat(2.0, 0.6);
        let marks = Plane::of(&wall).marks(Ends::NEVER).unwrap();
        assert_eq!(marks.len(), MARKS, "of a hundred");
        let (guesses, tried) = asked(&wall);
        let at_most = |many: usize| guesses.iter().map(|&one| one.min(many)).sum::<usize>();
        assert!(guesses[0] > TRIED, "{guesses:?}");
        // each looks like a code, and is weighed twice
        assert_eq!(tried, at_most(WEIGHED));
        assert_eq!(shown(&wall, Ends::NEVER).0.len(), 2 * at_most(WEIGHED));

        // a pattern along its middle row and column alone: its other modules
        // have the wrong color, and nothing is weighed
        let wrong = page.with(|row, column, dark| {
            let (down, across) = (row % 18, column % 18);
            let away = down.abs_diff(3).max(across.abs_diff(3));
            // three modules of its dark line on each side, one of its light one
            let is_line = |at: usize| at.abs_diff(3) + away < 5;
            if down < 8 && across < 8 && away > 2 {
                return dark ^ !(is_line(down) || is_line(across));
            }
            dark
        });
        let wall = wrong.flat(2.0, 0.6);
        let (guesses, tried) = asked(&wall);
        assert!(guesses[0] > TRIED, "{guesses:?}");
        assert_eq!(
            tried,
            guesses.iter().map(|&many| many.min(TRIED)).sum::<usize>()
        );
        assert_eq!(shown(&wall, Ends::NEVER).0, []);
    }

    #[test]
    fn the_look_ends_with_its_scan() {
        let luma = Page::code(4).flat(2.2, 1.1);
        let late = Ends {
            late: &|| true,
            ..Ends::NEVER
        };
        let cancelled = Ends {
            cancelled: &|| true,
            ..Ends::NEVER
        };
        for ends in [late, cancelled] {
            let (found, cut) = read_blurred(&luma, ends);
            assert!(found.is_empty() && cut);
        }
        // asked on the way too: on the rows, and before each code tried
        let rows = (luma.height() as usize).div_ceil(ROWS_A_QUESTION);
        for (many, reads) in [(rows, 0), (rows + 1, 1)] {
            let asked = Cell::new(0);
            let soon = Ends {
                cancelled: &|| {
                    asked.set(asked.get() + 1);
                    asked.get() > many
                },
                ..Ends::NEVER
            };
            let (found, cut) = read_blurred(&luma, soon);
            assert_eq!((found.len(), cut), (reads, reads == 0));
            assert_eq!(asked.get(), rows + 1);
        }
    }

    #[test]
    fn an_image_without_a_code_gives_nothing() {
        for (width, height) in [(1, 1), (19, 400), (20, 20), (64, 21)] {
            let light = (0..width * height).map(|at| (at * 7919 % 251) as u8);
            let luma = LumaImage::new(light.collect(), width as u32, height as u32);
            assert_eq!(texts(&luma), [b""; 0]);
        }
    }
}
