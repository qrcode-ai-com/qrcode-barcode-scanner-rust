//! Where a black and white image holds the grids of QR Codes: the search of
//! `rqrr` 0.11.0 (`detect.rs`, `identify/`, `geometry.rs`, `prepare.rs`;
//! quirc lineage), its work bounded by the image. Notices in
//! `THIRD-PARTY.md`.
//!
//! Three finder patterns, a timing pattern between them and, from version 2
//! on, an alignment pattern near the fourth corner make a grid. A scan may
//! have no deadline: what one image can cost here is the image's to bound.
//!
//! What this copy changes:
//!
//! 1. The spiral walked for the alignment pattern is as long as the module
//!    estimated there asks. It visits the pixels of the image alone, each
//!    once at most; it is not walked at all when no region of the image is
//!    large enough to end it, and it ends on a region already claimed.
//! 2. A black region is flooded when it is first met and stays known, and
//!    so are the light changes from one pattern to another; rqrr remembers
//!    251 regions, floods an older one again, and copies the whole image for
//!    each three shapes it tries.
//! 3. What the shapes tried cost is counted in pixels looked at, with what
//!    is still to be done for each grid they give: settling it, sampling
//!    it and reading it ([`charge`]). The search ends past
//!    [`WORK_A_PIXEL`] for each pixel of the image, with the grids it has.
//!    The bound is a count and not a clock: the same image gives the same
//!    grids on every machine.
//! 4. The pairs of patterns tried beside another are the most even
//!    [`PAIRS_KEPT`]; rqrr lists them all, as many as the square of the
//!    patterns of the image.
//! 5. A perspective that sends a point to infinity gives no grid, and the
//!    other grids of the image are kept.
//! 6. The modules of a grid are sampled once, as it is found; rqrr looks for
//!    them in the image again at each reading.
//! 7. What rqrr follows from one finder pattern to the far side of the code
//!    is looked for closer. The seven modules of a pattern, measured to a
//!    pixel, put a module a hundred modules away several modules off: from
//!    version 7 on, the fourth corner is looked for from one alignment
//!    pattern of the diagonal to the next as well, and the grid is laid where
//!    its own patterns lie best. The patterns no grid took are looked at a
//!    second time by their sides alone.
//! 8. Three patterns make a grid when they stand as far from each other as
//!    the size read between them says, and not when they belong to three
//!    codes of a sheet.
//! 9. A scan that is cancelled, or past its deadline, ends the search and the
//!    reading of the grids ([`Ends`]), which say that they were cut. The
//!    bound of point 3 stays the only end of a scan without either.
//!
//! What stays rqrr's is how a pattern is recognised, how the light changes
//! between two are counted and how a grid is settled. The tests hold the
//! codes read against those its own grids read, kept as text (`qr_record`).

use std::collections::{HashMap, HashSet};

use super::Ends;
use super::qr_modules::Modules;
use super::qr_surface::{Led, Surface, led};
use crate::matrix::version_db::alignment_centers;

mod hidden;
mod open;
pub(super) use hidden::{Hidden, look as look_past, solved};

/// Pixels the search may look at for each pixel of the image while it tries
/// three finder patterns together, and what the grids found count for
/// ([`charge`]; module doc). A photograph takes a few, a sheet of 361 codes
/// of three pixels a module 104 with eight modules between them, and 148
/// with four, the least a code asks; of two pixels a module, such a sheet
/// may end at the bound. The bound is there for a page covered with patterns,
/// of codes or of none: without it, the pixels looked at follow the pairs of
/// its patterns, and not its size.
const WORK_A_PIXEL: u64 = 288;

/// The work done before the clock of a scan is asked, eight looks for each
/// pixel of the largest image the engines are given, and how much more is
/// done before it is asked again. The pass was admitted: what an ordinary
/// image needs is done however late it is, and the grids found are read for
/// as much again. A cancellation is asked for from the start.
const WORK_ANYWAY: u64 = 8 * 2_048 * 2_048;
const WORK_A_QUESTION: u64 = 1 << 20;

/// Pixels a pair of patterns beside a third counts for, before any is looked
/// at for it, and what the three tried together count for: as many as the
/// time each takes.
const WORK_A_PAIR: u64 = 16;
const WORK_A_TRY: u64 = 128;

/// Pixels that following the modules of the grids that do not read may look at
/// for each pixel of the image, of those that finding and reading the others
/// leave ([`Surface`]). One code that fills its image takes a few.
const WORK_A_BENT_PIXEL: u64 = 72;

/// The most modules along the side of a code that is followed however small
/// they are, and the pixels one has to take in a larger code. Following takes
/// a step for each module, so many of them that small are left to a larger
/// picture: a photo shows larger the code that its small copy shows so.
const FOLLOWED_SMALL: usize = 57;
const PIXELS_A_MODULE: u64 = 3;

/// What one of the points a grid is settled by counts for ([`settling`]). The
/// perspective says first which pixel it is, by two divisions and two
/// roundings: more than a pixel, a pair or a three above takes for each it
/// counts.
pub(super) const WORK_A_POINT: u64 = 2;

/// What reading a grid counts for beside settling it, in as many points: so
/// many for each of its modules, and for each row of the image. Measured with
/// this crate's own reader ([`Modules::read`], [`Reading::rederived`]), the
/// modules sampled, then read both ways round with as many errors in every
/// block as it corrects: 4 points a module for a version 1, 10 for a version
/// 40. A row counts for each grid where the ladder asks whether an image
/// holds anything but codes.
///
/// [`Reading::rederived`]: super::qr_modules::Reading::rederived
const POINTS_A_MODULE: u64 = 10;
const POINTS_A_ROW: u64 = 3;

/// The pairs kept to be tried beside one pattern: 2 MB at most while they are
/// chosen. The patterns of a sheet of 361 codes have 11,254 at most, and an
/// image evenly filled with patterns meets [`WORK_A_PIXEL`] before one of
/// them has as many as this. The limit is there for the memory of a page
/// where millions of pairs stand beside one pattern.
const PAIRS_KEPT: usize = 65_536;

/// The modules a side from which a grid holds alignment patterns between its
/// corners, a version 7: from there its fourth corner is looked for by them
/// too.
const LARGE: usize = 45;

/// How well an alignment pattern must lie on the image to be one, of the 225
/// that one drawn alone does ([`Search::alignment`]): half of them. Modules
/// of any color come to 45 one way or the other.
const ALIGNED: i32 = 112;

/// The regions looked at for one alignment pattern, before it is left aside.
const REGIONS_SHOWN: usize = 8;

/// The modules a side of the largest QR Code, a version 40.
pub(super) const LARGEST: usize = 177;
/// How far from the first pixel a perspective may send a point, in pixels:
/// past it, the point is none.
const FAR: f64 = 1_048_576.0;
/// And the longest side of an image searched, in pixels: as many.
const LONGEST: usize = 1 << 20;

/// A pixel of an image, or the way from one to another.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Point {
    pub(super) x: i32,
    pub(super) y: i32,
}

/// A black and white image, `true` where it is black.
#[derive(Clone, Copy)]
pub(super) struct Bitmap<'b> {
    width: usize,
    height: usize,
    black: &'b [bool],
    /// The gray of each pixel, for the look at the light rings alone
    /// ([`Search::shown_open`]), which is not taken without them.
    luma: Option<&'b [u8]>,
}

impl<'b> Bitmap<'b> {
    /// The image of `width` pixels a row that `black` holds, row after row.
    pub(super) fn new(width: usize, black: &'b [bool]) -> Self {
        Self {
            width,
            height: black.len().checked_div(width).unwrap_or(0),
            black,
            luma: None,
        }
    }

    /// The same image with the grays that `black` was told from: the codes
    /// with no light margin on a dark ground are looked for too.
    pub(super) fn with(self, luma: &'b [u8]) -> Self {
        let luma = (luma.len() == self.black.len()).then_some(luma);
        Self { luma, ..self }
    }

    /// Whether the pixel nearest to `point` in the image is black.
    pub(super) fn nearest(&self, point: Point) -> bool {
        let held = |v: i32, length: usize| {
            usize::try_from(v).map_or(0, |v| v.min(length.saturating_sub(1)))
        };
        let at = held(point.y, self.height) * self.width + held(point.x, self.width);
        self.black.get(at).copied().unwrap_or(false)
    }

    /// Whether its positions fit the 32 bits they are kept in, and no side is
    /// longer than [`FAR`]: the products of three positions fit 64.
    fn is_searched(&self) -> bool {
        u32::try_from(self.black.len()).is_ok() && self.width.max(self.height) <= LONGEST
    }

    pub(super) fn width(&self) -> usize {
        self.width
    }

    pub(super) fn height(&self) -> usize {
        self.height
    }

    /// Whether pixel (`x`, `y`) is black, or past the last one of its row or
    /// its column that one.
    pub(super) fn dark(&self, x: usize, y: usize) -> bool {
        let at = y.min(self.height.saturating_sub(1)) * self.width + x.min(self.width - 1);
        self.black.get(at).copied().unwrap_or(false)
    }

    /// Whether `point` lies in the image.
    pub(super) fn holds(&self, point: Point) -> bool {
        let within = |v: i32, length: usize| usize::try_from(v).is_ok_and(|v| v < length);
        within(point.x, self.width) && within(point.y, self.height)
    }
}

/// A grid found in an image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Grid {
    /// Its corners in the image, clockwise from the first module's.
    pub(super) bounds: [Point; 4],
    /// Its modules, each the pixel nearest to its middle.
    pub(super) modules: Modules,
    /// Whether one perspective puts them all at their places. If not, each
    /// was followed on the surface it lies on ([`Surface`]).
    pub(super) flat: bool,
    /// Whether its patterns, one of them at least, were found by their light
    /// rings alone ([`Search::shown_open`]).
    pub(super) open: bool,
}

/// Shows `each` the flat grids `image` holds, with their corners in it, until
/// `ends` ends the search. It says whether a grid reads, and what does not is
/// left to be looked for as a bent code ([`Left::bent`]). None in an image
/// too large for it ([`Bitmap::is_searched`]).
pub(super) fn find<'b>(
    image: Bitmap<'b>,
    ends: Ends<'b>,
    each: impl FnMut(&Grid) -> bool,
) -> Left<'b> {
    let work = Work::of(image.black.len(), ends);
    if !image.is_searched() {
        return Left {
            image,
            work,
            late: false,
            unread: Vec::new(),
            stones: Vec::new(),
        };
    }
    let mut search = Search::of(image, ends);
    let stones = search.finder_patterns();
    let groups = search.groups(&stones);
    let cut = search.work.cut;
    // what was found is read, for as long again
    search.work = work;
    let mut left = search.shown(stones, groups, each);
    left.work.cut |= cut;
    left
}

/// What the flat grids of an image leave: the codes that lie on a surface
/// which is not flat, if any, and the work not done yet.
pub(super) struct Left<'b> {
    image: Bitmap<'b>,
    work: Work<'b>,
    /// Whether the scan ended the look for the codes with no margin on a dark
    /// ground. The others go on: they come before it, or take it for none.
    late: bool,
    /// The patterns of each grid that does not read, and its size.
    unread: Vec<([Stone; 3], usize)>,
    /// The patterns that no grid took.
    stones: Vec<Stone>,
}

impl Left<'_> {
    /// Whether the scan ended the search: grids may be missing.
    pub(super) fn is_cut(&self) -> bool {
        self.work.cut
    }

    /// Whether it ended the look for the codes with no margin on a dark ground.
    pub(super) fn is_late(&self) -> bool {
        self.late
    }

    /// Whether a pattern that no flat grid read lies in the code with these
    /// corners.
    pub(super) fn holds(&self, code: &[super::Point; 4]) -> bool {
        let groups = self.unread.iter().flat_map(|(group, _)| group);
        groups
            .chain(&self.stones)
            .any(|stone| is_within(code, stone.center))
    }

    /// Shows `each` the codes that are not flat: the grids that did not read,
    /// their modules followed one by one ([`Surface`]), then those that the
    /// timing patterns of the patterns no grid took lead to ([`led`]). They
    /// take what work is left, up to their share. A pattern inside a code of
    /// `read`, the corners of those read otherwise, has nothing left to say.
    /// Nothing is shown of a search that was cut: its patterns are not those
    /// no grid takes.
    pub(super) fn bent(
        mut self,
        read: &[[super::Point; 4]],
        mut each: impl FnMut(&Grid) -> bool,
    ) -> Rest {
        let mut patterns = Vec::new();
        if !self.is_cut() {
            let known = |stone: &Stone| is_read(read, stone.center);
            self.unread.retain(|(group, _)| !group.iter().any(known));
            self.stones.retain(|stone| !known(stone));
            let pixels = self.image.black.len() as u64;
            self.work.leave(WORK_A_BENT_PIXEL.saturating_mul(pixels));
            for (group, size) in std::mem::take(&mut self.unread) {
                let read = |grid| each(&grid);
                if !self.followed(&group, size).is_some_and(read) {
                    patterns.extend(group);
                }
            }
            patterns.extend(self.led(&mut each));
        }
        Rest {
            cut: self.work.cut,
            late: self.late,
            patterns,
            done: self.work.done,
            most: self.work.most,
        }
    }

    /// The grid of `group`, of `size` modules, each module where the surface
    /// it is printed on puts it.
    fn followed(&mut self, group: &[Stone; 3], size: usize) -> Option<Grid> {
        let Three {
            below,
            first,
            beside,
        } = Three::of(group)?;
        let least = PIXELS_A_MODULE * (size as u64).saturating_sub(7);
        let near = |other: &Stone| {
            let [x, y] = [
                other.center.x.abs_diff(first.center.x),
                other.center.y.abs_diff(first.center.y),
            ]
            .map(u64::from);
            x * x + y * y < least * least
        };
        if size > FOLLOWED_SMALL && near(&beside) && near(&below) {
            return None;
        }
        let corners = [first, beside, below].map(|stone| stone.corners);
        let surface = Surface::followed(self.image, corners, size, &mut self.work)?;
        let points = reading(size, self.image.height);
        self.work.add(WORK_A_POINT.saturating_mul(points));
        let modules = Modules::sampled(size, |row, column| {
            surface
                .middle(row, column)
                .is_some_and(|point| self.image.nearest(point))
        });
        Some(Grid {
            bounds: surface.bounds()?,
            modules,
            flat: false,
            open: false,
        })
    }

    /// Shows `each` the grids whose patterns do not stand as those of a flat
    /// code do, until it says that one reads: each pattern no grid took is
    /// tried as the first of a grid, whose others its timing patterns lead to.
    /// Gives the patterns that are in none of these.
    fn led(&mut self, mut each: impl FnMut(&Grid) -> bool) -> Vec<Stone> {
        let mut stones = std::mem::take(&mut self.stones);
        if stones.len() < 3 {
            return stones;
        }
        let middles: Vec<Point> = stones.iter().map(|stone| stone.center).collect();
        let mut used = vec![false; stones.len()];
        for first in 0..stones.len() {
            if self.work.is_past() {
                break;
            }
            if used[first] {
                continue;
            }
            let corners = &stones[first].corners;
            let Some(Led {
                size,
                beside,
                below,
            }) = led(self.image, corners, &middles, &mut self.work)
            else {
                continue;
            };
            let group = [below, first, beside];
            if group.iter().any(|&stone| used[stone]) {
                continue;
            }
            if let Some(grid) = self.followed(&group.map(|stone| stones[stone]), size)
                && each(&grid)
            {
                for stone in group {
                    used[stone] = true;
                }
            }
        }
        let mut used = used.into_iter();
        stones.retain(|_| used.next() == Some(false));
        stones
    }
}

/// What the looks for flat and bent codes leave of an image.
pub(super) struct Rest {
    /// Whether the scan ended the search: grids may be missing.
    pub(super) cut: bool,
    /// Whether it ended the look for the codes with no margin on a dark ground.
    pub(super) late: bool,
    /// The finder patterns that no code read holds.
    pub(super) patterns: Vec<Stone>,
    /// The pixels looked at, and how many might be.
    done: u64,
    most: u64,
}

impl Rest {
    /// The pixels that may still be looked at.
    pub(super) fn work(&self) -> u64 {
        self.most.saturating_sub(self.done)
    }
}

/// Shows `each` the grids of an image that [`find`] searched, black where
/// another threshold says: the flat ones first, then the bent ones, for `most`
/// pixels, until `ends` ends the scan: past its deadline no pixel is looked
/// at whatever the time. A pattern inside a code of `read` is passed over.
pub(super) fn find_again(
    image: Bitmap<'_>,
    ends: Ends<'_>,
    most: u64,
    read: &[[super::Point; 4]],
    mut each: impl FnMut(&Grid) -> bool,
) -> Rest {
    let mut search = Search::of(image, ends);
    search.work = Work {
        most,
        anyway: 0,
        ..Work::of(0, ends)
    };
    let mut stones = search.finder_patterns();
    stones.retain(|stone| !is_read(read, stone.center));
    let groups = search.groups(&stones);
    search.work.release();
    let left = search.shown(stones, groups, &mut each);
    left.bent(&[], each)
}

/// Whether a point lies inside a code of `read`, by its corners.
pub(super) fn is_read(read: &[[super::Point; 4]], at: Point) -> bool {
    read.iter().any(|code| is_within(code, at))
}

/// Whether a point lies inside a code with these corners in order, or past
/// its sides by a sixteenth of what they are from its middle: some readers
/// give the middles of the finder patterns for the corners.
fn is_within(code: &[super::Point; 4], at: Point) -> bool {
    let mean = |on: fn(&super::Point) -> f32| code.iter().map(|p| f64::from(on(p)) / 4.0).sum();
    let (x, y): (f64, f64) = (mean(|p| p.x), mean(|p| p.y));
    // from the middle, as far as the code is grown
    let (u, v) = (
        (f64::from(at.x) - x) / 1.0625,
        (f64::from(at.y) - y) / 1.0625,
    );
    let sides = [0, 1, 2, 3].map(|side| {
        let (from, to) = (code[side], code[(side + 1) % 4]);
        let (ex, ey) = (f64::from(to.x - from.x), f64::from(to.y - from.y));
        ex * (v - (f64::from(from.y) - y)) - ey * (u - (f64::from(from.x) - x))
    });
    sides.iter().all(|&side| side > 0.0) || sides.iter().all(|&side| side < 0.0)
}

/// One of the three corner patterns of a grid, as far as its shape says.
#[derive(Debug, Clone, Copy)]
pub(super) struct Stone {
    corners: [Point; 4],
    pub(super) center: Point,
    /// Seven modules a side, from the first corner.
    place: Perspective,
}

impl Stone {
    /// The middle of the pattern and the pixels of its modules: a seventh of
    /// what its sides are, taken together.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss,
        reason = "positions in an image of the engines' size"
    )]
    pub(super) fn measured(&self) -> (super::Point, f32) {
        let sides = [0, 1, 2, 3].map(|side| {
            let (from, to) = (self.corners[side], self.corners[(side + 1) % 4]);
            f64::from(to.x - from.x).hypot(f64::from(to.y - from.y))
        });
        let middle = super::Point {
            x: self.center.x as f32,
            y: self.center.y as f32,
        };
        (middle, (sides.iter().sum::<f64>() / 28.0) as f32)
    }
}

#[cfg(all(test, feature = "engine-rxing"))]
impl Stone {
    /// One of no size around `at`, for the tests of what only asks where it is.
    pub(super) fn around((x, y): (i32, i32)) -> Self {
        let center = Point { x, y };
        Self {
            corners: [center; 4],
            center,
            place: Perspective([0.0; 8]),
        }
    }
}

/// Where three finder patterns put a grid.
struct Fit {
    size: usize,
    place: Perspective,
    /// A pixel of the alignment pattern nearest to its fourth corner.
    alignment: Option<Point>,
}

/// Three finder patterns turned the way their grid is: the one at its corner,
/// the one beside it and the one below it, clockwise.
struct Three {
    below: Stone,
    first: Stone,
    beside: Stone,
}

/// How the patterns that stand around another are told from the rest.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Look {
    /// By the perspective of that pattern, as rqrr does.
    Near,
    /// By its sides alone, among the patterns no grid took.
    Far,
}

/// A region of black pixels that touch.
#[derive(Clone, Copy)]
struct Region {
    pixels: u32,
    /// A finder or an alignment pattern holds it.
    claimed: bool,
    /// It was looked at as the stone of a pattern whose ring is no region of
    /// its own ([`Search::open_stone`]).
    asked: bool,
}

/// The black pixels of one row that touch, both ends included.
#[derive(Clone, Copy)]
struct Run {
    left: i32,
    right: i32,
    y: i32,
}

/// Pixels looked at, and how many may be. Counted in 64 bits on every
/// machine, and never past what they hold: where a `usize` has 32, the pairs
/// of one page alone wrap it back under its bound.
#[derive(Clone, Copy)]
pub(super) struct Work<'e> {
    done: u64,
    most: u64,
    /// What the grids accepted count for until they are read, part of `done`.
    held: u64,
    /// What ends the scan, the work done whatever its time, the work after
    /// which it is asked next, and whether it did.
    ends: Ends<'e>,
    anyway: u64,
    next: u64,
    cut: bool,
}

impl<'e> Work<'e> {
    /// The work an image of so many pixels may take, until `ends` ends it.
    pub(super) fn of(pixels: usize, ends: Ends<'e>) -> Self {
        Self {
            done: 0,
            most: WORK_A_PIXEL.saturating_mul(pixels as u64),
            held: 0,
            ends,
            anyway: WORK_ANYWAY,
            next: 0,
            cut: false,
        }
    }

    pub(super) fn add(&mut self, pixels: u64) {
        self.done = self.done.saturating_add(pixels);
    }

    /// Counts what reading a grid will take, before it is read.
    fn hold(&mut self, pixels: u64) {
        self.held = self.held.saturating_add(pixels);
        self.add(pixels);
    }

    /// Gives back what was held for the grids that are read next.
    fn release(&mut self) {
        self.done = self.done.saturating_sub(std::mem::take(&mut self.held));
    }

    /// Counts no more what a grid took that reads: a page holds few of them.
    fn give_back(&mut self, pixels: u64) {
        self.done = self.done.saturating_sub(pixels);
    }

    /// The pairs of `one` patterns with `other` ones.
    fn add_pairs(&mut self, one: usize, other: usize) {
        self.add(
            WORK_A_PAIR
                .saturating_mul(one as u64)
                .saturating_mul(other as u64),
        );
    }

    /// Leaves no more than so many pixels to look at.
    fn leave(&mut self, pixels: u64) {
        self.most = self.most.min(self.done.saturating_add(pixels));
    }

    pub(super) fn is_past(&mut self) -> bool {
        self.done > self.most || self.is_cut()
    }

    /// Whether the scan ended, asked once for [`WORK_A_QUESTION`] at most.
    fn is_cut(&mut self) -> bool {
        if !self.cut && self.done >= self.next {
            self.next = self.done.saturating_add(WORK_A_QUESTION);
            self.cut =
                (self.ends.cancelled)() || self.done > self.anyway && self.ends.past_deadline();
        }
        self.cut
    }
}

/// The most even of the pairs shown to it, [`PAIRS_KEPT`] of them. It holds
/// twice as many at most, whatever the image shows it.
#[derive(Default)]
struct Pairs(Vec<(f64, u32, u32)>);

impl Pairs {
    fn push(&mut self, uneven: f64, one: u32, other: u32) {
        if self.0.len() >= 2 * PAIRS_KEPT {
            self.keep();
        }
        self.0.push((uneven, one, other));
    }

    fn keep(&mut self) {
        if self.0.len() > PAIRS_KEPT {
            self.0
                .select_nth_unstable_by(PAIRS_KEPT, |a, b| a.0.total_cmp(&b.0));
            self.0.truncate(PAIRS_KEPT);
        }
    }

    /// The pairs kept, the most even first, in rqrr's own order: a pair
    /// among equals is the one its sort leaves first.
    fn sorted(mut self) -> impl Iterator<Item = (usize, usize)> {
        self.keep();
        self.0.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        self.0
            .into_iter()
            .map(|(_, one, other)| (one as usize, other as usize))
    }
}

struct Search<'b> {
    image: Bitmap<'b>,
    /// The region each pixel is known to belong to, counted from one; zero
    /// for a white pixel and for one whose region was not met.
    of: Vec<u32>,
    regions: Vec<Region>,
    /// The number of a region flooded again, which no pixel has any more: the
    /// next flood takes it. An alignment pattern is flooded for each three
    /// patterns that lead to it, and has two numbers in all.
    spare: Option<u32>,
    /// The light changes counted on each way from the pattern being tried,
    /// by its two ends: every pair that shares a side walks it again.
    ways: HashMap<[i32; 4], usize>,
    /// The stones met whose dark ring is no region of its own, each once.
    open: Vec<open::Open>,
    /// What following these stones took, in the count of their own look.
    asked: u64,
    work: Work<'b>,
}

impl<'b> Search<'b> {
    fn of(image: Bitmap<'b>, ends: Ends<'b>) -> Self {
        let pixels = image.width * image.height;
        Self {
            image,
            of: vec![0; pixels],
            regions: Vec::new(),
            spare: None,
            ways: HashMap::new(),
            open: Vec::new(),
            asked: 0,
            work: Work::of(pixels, ends),
        }
    }

    // ---- the black regions ----

    /// The region of the black pixel (`x`, `y`), flooded when it is new;
    /// `None` for a white one.
    fn region(&mut self, x: usize, y: usize) -> Option<u32> {
        let at = y * self.image.width + x;
        if !*self.image.black.get(at)? {
            return None;
        }
        match *self.of.get(at)? {
            0 => {
                let mut pixels = 0;
                let region = self.flood(x, y, |run| {
                    pixels += (run.right - run.left + 1).unsigned_abs();
                })?;
                self.known_mut(region)?.pixels = pixels;
                Some(region)
            }
            region => Some(region),
        }
    }

    fn known(&self, region: u32) -> Option<Region> {
        self.regions.get(region as usize - 1).copied()
    }

    fn known_mut(&mut self, region: u32) -> Option<&mut Region> {
        self.regions.get_mut(region as usize - 1)
    }

    /// Gives the region of the black pixel (`x`, `y`) a new number and shows
    /// its runs to `each`, in the order rqrr floods them: which of two
    /// corners as far as each other a finder keeps depends on it.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap,
        reason = "`find` searches no image whose positions do not fit"
    )]
    fn flood(&mut self, x: usize, y: usize, mut each: impl FnMut(Run)) -> Option<u32> {
        let (width, height) = (self.image.width, self.image.height);
        let old = *self.of.get(y * width + x)?;
        let region = match old {
            0 => Region {
                pixels: 0,
                claimed: false,
                asked: false,
            },
            old => self.known(old)?,
        };
        let new = if let Some(spare) = self.spare.take() {
            *self.known_mut(spare)? = region;
            spare
        } else {
            self.regions.push(region);
            self.regions.len() as u32
        };
        let black = self.image.black;
        let mut waiting = vec![(y * width + x) as u32];
        while let Some(at) = waiting.pop() {
            let (x, y) = (at as usize % width, at as usize / width);
            let row = y * width;
            let mine = |of: &[u32], at: usize| black[at] && of[at] == old;
            if !mine(&self.of, row + x) {
                continue;
            }
            let (mut left, mut right) = (x, x);
            while left > 0 && mine(&self.of, row + left - 1) {
                left -= 1;
            }
            while right + 1 < width && mine(&self.of, row + right + 1) {
                right += 1;
            }
            self.of[row + left..=row + right].fill(new);
            self.work.add((right - left + 1) as u64);
            each(Run {
                left: left as i32,
                right: right as i32,
                y: y as i32,
            });
            let next = [y.checked_sub(1), (y + 1 < height).then_some(y + 1)];
            for y in next.into_iter().flatten() {
                let mut touching = false;
                for x in left..=right {
                    let touches = mine(&self.of, y * width + x);
                    if touches && !touching {
                        waiting.push((y * width + x) as u32);
                    }
                    touching = touches;
                }
            }
        }
        self.spare = (old > 0).then_some(old);
        Some(new)
    }

    // ---- the finder patterns ----

    /// The shapes that cross a row as a finder pattern does: a dark ring, a
    /// light one and a dark stone. A stone in its light ring that is in no such
    /// shape is kept for later ([`Search::open`]).
    fn finder_patterns(&mut self) -> Vec<Stone> {
        let width = self.image.width;
        let mut stones = Vec::new();
        for (y, row) in self.image.black.chunks_exact(width.max(1)).enumerate() {
            let mut runs = Runs::from(row[0]);
            // a light pixel past the last one: a pattern may end the row
            for &black in row[1..].iter().chain([&false]) {
                match runs.push(black) {
                    Some(crossed) if crossed.whole => match self.stone(&crossed, y) {
                        Some(stone) => stones.push(stone),
                        None => self.leave_open(&crossed, y),
                    },
                    Some(crossed) => self.leave_open(&crossed, y),
                    None => {}
                }
            }
        }
        stones
    }

    /// The finder pattern row `y` crosses at `crossed`: the ring on both
    /// sides is one region and the stone another, of 10 to 70 % of its
    /// pixels, and no pattern holds either. The ring is claimed.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap,
        reason = "positions in an image of the engines' size"
    )]
    fn stone(&mut self, crossed: &Crossed, y: usize) -> Option<Stone> {
        let ring = self.region(crossed.right, y)?;
        let stone = self.region(crossed.stone, y)?;
        let left = self.of[y * self.image.width + crossed.left];
        let (of_ring, of_stone) = (self.known(ring)?, self.known(stone)?);
        if left != ring || ring == stone || of_ring.claimed || of_stone.claimed {
            return None;
        }
        let share = (u64::from(of_stone.pixels) * 100).checked_div(u64::from(of_ring.pixels))?;
        if share <= 10 || share >= 70 {
            return None;
        }

        // the corner farthest from the point the row crosses, then the
        // farthest ones on either side of the line to it and against it
        let from = Point {
            x: crossed.right as i32,
            y: y as i32,
        };
        let (mut far, mut corner) = (-1_i64, Point::default());
        self.flood(crossed.right, y, |run| {
            for x in [run.left, run.right] {
                let (dx, dy) = (i64::from(x - from.x), i64::from(run.y - from.y));
                let distance = dx * dx + dy * dy;
                if distance > far {
                    (far, corner) = (distance, Point { x, y: run.y });
                }
            }
        })?;
        let line = (i64::from(corner.x - from.x), i64::from(corner.y - from.y));
        let scores = |x: i32, y: i32| {
            let (x, y) = (i64::from(x), i64::from(y));
            let along = x * line.0 + y * line.1;
            let across = -x * line.1 + y * line.0;
            [along, across, -along, -across]
        };
        let (mut best, mut corners) = (scores(from.x, from.y), [from; 4]);
        let ring = self.flood(crossed.right, y, |run| {
            for x in [run.left, run.right] {
                for (k, score) in scores(x, run.y).into_iter().enumerate() {
                    if score > best[k] {
                        (best[k], corners[k]) = (score, Point { x, y: run.y });
                    }
                }
            }
        })?;
        self.known_mut(ring)?.claimed = true;
        let place = Perspective::onto(&corners, 7.0)?;
        Some(Stone {
            corners,
            center: place.map(3.5, 3.5)?,
            place,
        })
    }

    // ---- three patterns together ----

    /// The threes of `stones` that fit a grid. Each pattern no grid took is
    /// tried with the pairs of others that stand along its two sides, the
    /// most even pair first, all of them: rqrr too goes on past the pair
    /// that fits. A pattern a grid took asks for nothing, so that a search
    /// which took them all is over, and not cut.
    fn groups(&mut self, stones: &[Stone]) -> Vec<[Stone; 3]> {
        let mut used = vec![false; stones.len()];
        let mut groups = Vec::new();
        let looks = [Look::Near, Look::Far];
        let turns = looks.map(|look| (0..stones.len()).map(move |middle| (look, middle)));
        for (look, middle) in turns.into_iter().flatten() {
            if used[middle] {
                continue;
            }
            if self.work.is_past() {
                break;
            }
            self.work.add(stones.len() as u64);
            self.ways.clear();
            for (one, other) in self.neighbors(stones, middle, look, &used).sorted() {
                if used[one] || used[other] {
                    continue;
                }
                if self.work.is_past() {
                    return groups;
                }
                self.work.add(WORK_A_TRY);
                let group = [stones[one], stones[middle], stones[other]];
                if let Some(fit) = self.fit(&group) {
                    groups.push(group);
                    self.work.hold(charge(fit.size, self.image.height));
                    for stone in [one, middle, other] {
                        used[stone] = true;
                    }
                }
            }
        }
        groups
    }

    /// The pairs of `stones` that stand along the two sides of `middle`, as
    /// far from it as each other within a quarter; none when there are more
    /// than the search may still look at.
    fn neighbors(&mut self, stones: &[Stone], middle: usize, look: Look, used: &[bool]) -> Pairs {
        let (mut down, mut along) = (Vec::new(), Vec::new());
        for (index, stone) in (0_u32..).zip(stones) {
            if index as usize == middle || (look == Look::Far && used[index as usize]) {
                continue;
            }
            let (u, v) = match look {
                Look::Near => stones[middle].place.unmap(stone.center),
                Look::Far => stones[middle].by_its_sides(stone.center),
            };
            let (u, v) = ((u - 3.5).abs(), (v - 3.5).abs());
            if u < 0.2 * v {
                down.push((index, v));
            }
            if v < 0.2 * u {
                along.push((index, u));
            }
        }
        self.work.add_pairs(down.len(), along.len());
        let mut pairs = Pairs::default();
        if self.work.is_past() {
            return pairs;
        }
        for &(one, near) in &down {
            for &(other, far) in &along {
                let uneven = (1.0 - f64::min(near, far) / f64::max(near, far)).abs();
                if uneven < 0.25 {
                    pairs.push(uneven, one, other);
                }
            }
        }
        pairs
    }

    /// Shows `each` the grid of each of `groups`, and keeps what does not
    /// read and those of `stones` that no group took.
    fn shown(
        mut self,
        mut stones: Vec<Stone>,
        groups: Vec<[Stone; 3]>,
        mut each: impl FnMut(&Grid) -> bool,
    ) -> Left<'b> {
        let place = |stone: &Stone| (stone.center.x, stone.center.y);
        let taken: HashSet<_> = groups.iter().flatten().map(place).collect();
        stones.retain(|stone| !taken.contains(&place(stone)));
        let mut unread = Vec::new();
        for group in groups {
            if self.work.is_cut() {
                break;
            }
            if let Some(grid) = self.grid(&group) {
                let size = grid.modules.size();
                self.work.add(charge(size, self.image.height));
                if !each(&grid) {
                    unread.push((group, size));
                }
            }
        }
        let open = self.shown_open(&stones, each);
        Left {
            image: self.image,
            work: self.work,
            late: open.is_some_and(|open| open.cut),
            unread,
            stones,
        }
    }

    /// The grid of `group`, whose alignment pattern no later grid takes.
    fn grid(&mut self, group: &[Stone; 3]) -> Option<Grid> {
        let fit = self.fit(group)?;
        if let Some(at) = fit.alignment {
            let region = self.region(usize::try_from(at.x).ok()?, usize::try_from(at.y).ok()?)?;
            self.known_mut(region)?.claimed = true;
        }
        let place = self.settled(fit.place, fit.size, None);
        self.sampled(&place, fit.size)
    }

    /// The flat grid of `size` modules that lies at `place`.
    #[expect(clippy::cast_precision_loss, reason = "a grid of 177 modules at most")]
    fn sampled(&self, place: &Perspective, size: usize) -> Option<Grid> {
        let far = size as f64 + 1.0;
        let bounds = [
            place.map(0.0, 0.0)?,
            place.map(far, 0.0)?,
            place.map(far, far)?,
            place.map(0.0, far)?,
        ];
        let modules = Modules::sampled(size, |row, column| {
            place
                .map(column as f64 + 0.5, row as f64 + 0.5)
                .is_some_and(|point| self.image.nearest(point))
        });
        Some(Grid {
            bounds,
            modules,
            flat: true,
            open: false,
        })
    }

    /// Where the grid of three finder patterns lies, the second of them at
    /// its corner: its size from the timing patterns, its fourth corner from
    /// the alignment pattern or, in a version 1, from the sides.
    fn fit(&mut self, group: &[Stone; 3]) -> Option<Fit> {
        let three = Three::of(group)?;
        let (mut sizes, mut best) = (self.sizes_between(&three), None);
        sizes.dedup();
        for size in sizes {
            if !(21..=LARGEST).contains(&size) || !three.is_of(size) {
                continue;
            }
            let by_patterns = (size >= LARGE).then(|| self.fit_by_patterns(&three, size));
            let fits = [self.fit_by_sides(&three, size), by_patterns.flatten()];
            for fit in fits.into_iter().flatten() {
                self.work.add(WORK_A_POINT * looking(size));
                let centers = alignment_centers((size - 17) / 4);
                let lies = self.fitness(&fit.place, size, centers, None);
                if best.as_ref().is_none_or(|&(most, _)| lies > most) {
                    best = Some((lies, fit));
                }
            }
        }
        best.map(|(_, fit)| fit)
    }

    /// The grid of `three`, of `size` modules, with its fourth corner where
    /// the sides of two patterns meet, or on the first region there of about
    /// a module's pixels.
    fn fit_by_sides(&mut self, three: &Three, size: usize) -> Option<Fit> {
        let Three { below, beside, .. } = three;
        let mut corner = intersection(
            [below.corners[0], below.corners[1]],
            [beside.corners[0], beside.corners[3]],
        )?;
        let mut alignment = None;
        if size > 21 {
            let module = module_between(corner, below, beside)?;
            let at = self.alignment_pattern(corner, module, |_, at| Some(at))?;
            corner = self.corner_of(at, three)?;
            alignment = Some(at);
        }
        Some(Fit {
            size,
            place: three.onto(size, corner)?,
            alignment,
        })
    }

    /// The grid of `three`, of `size` modules, by the alignment patterns of
    /// its diagonal, each looked for where the ones before it put it. Where
    /// the sides of a finder pattern lead is off by as many modules as the
    /// grid is long: seven modules measured to a pixel say it. Its three
    /// patterns together, and one on the diagonal after another, say it to a
    /// part of a module. None when no pattern of the diagonal is found.
    #[expect(clippy::cast_precision_loss, reason = "a grid of 177 modules at most")]
    fn fit_by_patterns(&mut self, three: &Three, size: usize) -> Option<Fit> {
        let (mut place, apart) = (three.flat(size)?, size - 7);
        let (mut found, mut alignment) = (false, None);
        for &center in alignment_centers((size - 17) / 4).iter().skip(1) {
            // one on the line from the pattern below to the one beside stands
            // there in any perspective, and says nothing of this one
            if (2 * center).abs_diff(apart) * 10 < apart {
                continue;
            }
            let middle = center as f64 + 0.5;
            let guess = place.map(middle, middle)?;
            let module = place.pixels(middle, middle)?;
            let on = self.alignment_pattern(guess, module, |search, at| {
                let corner = search.corner_of(at, three)?;
                let at_center = center as f64;
                let place = Perspective::through(three.corners(), apart as f64, at_center, corner)?;
                search.work.add(WORK_A_POINT * 9 * 25);
                let center = i32::try_from(center).ok()?;
                (search.alignment(&place, center, center) > ALIGNED).then_some((place, at))
            });
            alignment = on.map(|(_, at)| at);
            if let Some((better, _)) = on {
                (place, found) = (better, true);
            }
        }
        found.then_some(Fit {
            size,
            place,
            alignment,
        })
    }

    /// The corner of the region of the black pixel `at` that is nearest to
    /// the first corner of the grid of `three`: the farthest to the left of
    /// the line from the pattern below to the one beside.
    fn corner_of(&mut self, at: Point, three: &Three) -> Option<Point> {
        let from = three.below.center;
        let line = Point {
            x: three.beside.center.x - from.x,
            y: three.beside.center.y - from.y,
        };
        let (mut least, mut corner) = (across(line, from, at), at);
        let (x, y) = (usize::try_from(at.x).ok()?, usize::try_from(at.y).ok()?);
        self.flood(x, y, |run| {
            for x in [run.left, run.right] {
                let end = Point { x, y: run.y };
                let score = across(line, from, end);
                if score < least {
                    (least, corner) = (score, end);
                }
            }
        })?;
        Some(corner)
    }

    /// The modules a side of the grid three patterns are the corners of: the
    /// size nearest to what the light changes count along each of its two
    /// timing patterns, the longer count first.
    fn sizes_between(&mut self, three: &Three) -> Vec<usize> {
        let from = three.first.place.map(6.5, 6.5);
        let ends = [
            three.beside.place.map(0.5, 6.5),
            three.below.place.map(6.5, 0.5),
        ];
        let mut sizes: Vec<usize> = ends
            .into_iter()
            .filter_map(|to| Some(self.changes(from?, to?)))
            .map(size_of)
            .collect();
        sizes.sort_unstable_by(|one, other| other.cmp(one));
        sizes
    }

    /// How often the light changes on the way from one point to another,
    /// counted up to one more than any grid has.
    fn changes(&mut self, from: Point, to: Point) -> usize {
        let ends = [from.x, from.y, to.x, to.y];
        if let Some(&changes) = self.ways.get(&ends) {
            return changes;
        }
        let mut last = None;
        let mut changes = 0;
        for point in Way::between(from, to) {
            self.work.add(1);
            let black = self.image.nearest(point);
            changes += usize::from(last.is_some_and(|last| last != black));
            last = Some(black);
            if changes > LARGEST {
                break;
            }
        }
        self.ways.insert(ends, changes);
        changes
    }

    /// What `taken` says of the alignment pattern nearest to `guess`, on a
    /// spiral out from it: the first black region of half to twice the pixels
    /// of a `module` that it takes, of [`REGIONS_SHOWN`] at most.
    fn alignment_pattern<T>(
        &mut self,
        guess: Point,
        module: u64,
        mut taken: impl FnMut(&mut Self, Point) -> Option<T>,
    ) -> Option<T> {
        let mut refused = Vec::new();
        if module / 2 > self.of.len() as u64 {
            return None;
        }
        let (mut x, mut y) = (i64::from(guess.x), i64::from(guess.y));
        let mut leg = 1_i64;
        let far = i64::try_from(module.checked_mul(100)?).ok()?;
        loop {
            for (dx, dy) in [(1, 0), (0, -1), (-1, 0), (0, 1)] {
                if leg * leg >= far {
                    return None;
                }
                let inside = steps_inside(x, dx, self.image.width, leg)
                    .zip(steps_inside(y, dy, self.image.height, leg))
                    .map_or(0..0, |(a, b)| a.start.max(b.start)..a.end.min(b.end));
                self.work.add(1);
                for step in inside {
                    self.work.add(1);
                    let at = (x + step * dx, y + step * dy);
                    let (px, py) = (usize::try_from(at.0).ok()?, usize::try_from(at.1).ok()?);
                    let Some(region) = self.region(px, py) else {
                        continue;
                    };
                    let known = self.known(region)?;
                    if known.claimed {
                        return None;
                    }
                    if (module / 2..=module * 2).contains(&u64::from(known.pixels))
                        && !refused.contains(&region)
                    {
                        let at = Point {
                            x: i32::try_from(at.0).ok()?,
                            y: i32::try_from(at.1).ok()?,
                        };
                        if let Some(taken) = taken(self, at) {
                            return Some(taken);
                        }
                        // flooded again, it has another number
                        refused.push(self.region(px, py)?);
                        if refused.len() >= REGIONS_SHOWN {
                            return None;
                        }
                    }
                }
                (x, y) = (x + leg * dx, y + leg * dy);
                // a leg is as long as the one before it, then a step longer
                leg += i64::from(dx == 0);
            }
        }
    }

    // ---- the perspective, settled on what a grid always holds ----

    /// `place` moved, one coefficient at a time and by smaller and smaller
    /// steps, to where the finder, timing and alignment patterns of a grid
    /// of `size` modules lie best on the image.
    fn settled(&self, mut place: Perspective, size: usize, hidden: Option<Hidden>) -> Perspective {
        let centers = alignment_centers((size - 17) / 4);
        let fitness = |place: &Perspective| self.fitness(place, size, centers, hidden);
        let mut best = fitness(&place);
        let mut steps = place.0.map(|term| term * 0.02);
        for _ in 0..5 {
            for (term, step) in steps.iter().enumerate() {
                for by in [-step, *step] {
                    let old = place.0[term];
                    place.0[term] = old + by;
                    let found = fitness(&place);
                    if found > best {
                        best = found;
                    } else {
                        place.0[term] = old;
                    }
                }
            }
            for step in &mut steps {
                *step *= 0.5;
            }
        }
        place
    }

    /// How well the patterns of a grid of `size` modules lie at `place`, the
    /// finder pattern that is out of sight left out.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap,
        reason = "a module of 177 at most"
    )]
    fn fitness(
        &self,
        place: &Perspective,
        size: usize,
        centers: &[usize],
        hidden: Option<Hidden>,
    ) -> i32 {
        let size = size as i32;
        let cell = |x, y| self.cell(place, x, y);
        let ring = |x, y, radius| self.ring(place, x, y, radius);
        let timing: i32 = (0..size - 14)
            .map(|i| {
                let dark = if i % 2 == 0 { -1 } else { 1 };
                (cell(i + 7, 6) + cell(6, i + 7)) * dark
            })
            .sum();
        let finder = |corner: Hidden, x: i32, y: i32| {
            if hidden == Some(corner) {
                return 0;
            }
            let (x, y) = (x + 3, y + 3);
            cell(x, y) + ring(x, y, 1) - ring(x, y, 2) + ring(x, y, 3)
        };
        let finders = finder(Hidden::First, 0, 0)
            + finder(Hidden::Beside, size - 7, 0)
            + finder(Hidden::Below, 0, size - 7);
        let alignment = |x: usize, y: usize| self.alignment(place, x as i32, y as i32);
        let Some((first, past)) = centers.split_first() else {
            return timing + finders;
        };
        let beside = past.split_last().map_or(&[][..], |(_, beside)| beside);
        let on_timing: i32 = beside
            .iter()
            .map(|&at| alignment(*first, at) + alignment(at, *first))
            .sum();
        let others: i32 = past
            .iter()
            .flat_map(|&x| past.iter().map(move |&y| (x, y)))
            .map(|(x, y)| alignment(x, y))
            .sum();
        timing + finders + on_timing + others
    }

    /// How well an alignment pattern lies around module (`x`, `y`): 225 on
    /// one, near zero on modules of any color.
    fn alignment(&self, place: &Perspective, x: i32, y: i32) -> i32 {
        self.cell(place, x, y) - self.ring(place, x, y, 1) + self.ring(place, x, y, 2)
    }

    /// The modules `radius` away from (`x`, `y`), summed.
    fn ring(&self, place: &Perspective, x: i32, y: i32, radius: i32) -> i32 {
        (0..radius * 2)
            .map(|i| {
                self.cell(place, x - radius + i, y - radius)
                    + self.cell(place, x - radius, y + radius - i)
                    + self.cell(place, x + radius, y - radius + i)
                    + self.cell(place, x + radius - i, y + radius)
            })
            .sum()
    }

    /// Nine points of module (`x`, `y`): one for each that is black, less
    /// one for each that is white, nothing for one outside the image.
    fn cell(&self, place: &Perspective, x: i32, y: i32) -> i32 {
        const POINTS: [f64; 3] = [0.3, 0.5, 0.7];
        let mut score = 0;
        for v in POINTS {
            for u in POINTS {
                if let Some(point) = place.map(f64::from(x) + u, f64::from(y) + v)
                    && self.image.holds(point)
                {
                    score += if self.image.nearest(point) { 1 } else { -1 };
                }
            }
        }
        score
    }
}

/// The modules a side of the grid whose timing pattern changes so often from
/// one finder pattern to the next: the size nearest to it.
fn size_of(changes: usize) -> usize {
    (changes + 13).saturating_sub(15) / 4 * 4 + 17
}

/// What a grid of `size` modules counts for once its three patterns are
/// accepted, in an image of `rows` rows: all that is still to be done for it.
fn charge(size: usize, rows: usize) -> u64 {
    WORK_A_POINT.saturating_mul(settling(size).saturating_add(reading(size, rows)))
}

/// What reading a grid of `size` modules counts for, in an image of `rows`
/// rows, in points ([`POINTS_A_MODULE`]).
fn reading(size: usize, rows: usize) -> u64 {
    let (size, rows) = (size as u64, rows as u64);
    (POINTS_A_MODULE * size * size).saturating_add(POINTS_A_ROW.saturating_mul(rows))
}

/// The points [`Search::settled`] looks at for a grid of `size` modules.
fn settling(size: usize) -> u64 {
    81 * looking(size)
}

/// The points [`Search::fitness`] looks at for a grid of `size` modules: the
/// timing patterns, the finder patterns and the alignment patterns.
fn looking(size: usize) -> u64 {
    let centers = alignment_centers((size - 17) / 4).len() as u64;
    9 * (2 * size as u64 + 3 * 49 + 25 * centers * centers)
}

/// The pixels of a module near `at`, by the sides of the two patterns it is
/// in line with.
fn module_between(at: Point, below: &Stone, beside: &Stone) -> Option<u64> {
    let (u, v) = below.place.unmap(at);
    let down = below.place.map(u, v + 1.0)?;
    let (u, v) = beside.place.unmap(at);
    let along = beside.place.map(u + 1.0, v)?;
    let less = |a: i32, b: i32| i64::from(a) - i64::from(b);
    let pixels = less(down.x, at.x)
        .checked_mul(-less(along.y, at.y))?
        .checked_add(less(down.y, at.y).checked_mul(less(along.x, at.x))?)?;
    Some(pixels.unsigned_abs())
}

impl Three {
    /// Three patterns, the second of them at the corner of their grid.
    fn of(group: &[Stone; 3]) -> Option<Self> {
        let [mut below, mut first, mut beside] = *group;
        let from = below.center;
        let mut line = Point {
            x: beside.center.x - from.x,
            y: beside.center.y - from.y,
        };
        // the three go clockwise
        if across(line, from, first.center) > 0 {
            std::mem::swap(&mut below, &mut beside);
            line = Point {
                x: -line.x,
                y: -line.y,
            };
        }
        for stone in [&mut below, &mut first, &mut beside] {
            stone.turn(from, line)?;
        }
        Some(Self {
            below,
            first,
            beside,
        })
    }

    /// The perspective of a grid of `size` modules on the three patterns,
    /// with the corner of the module where a fourth would start at `corner`.
    #[expect(clippy::cast_precision_loss, reason = "a grid of 177 modules at most")]
    fn onto(&self, size: usize, corner: Point) -> Option<Perspective> {
        let [first, beside, below] = self.corners();
        Perspective::onto(&[first, beside, corner, below], (size - 7) as f64)
    }

    /// The same with no perspective: the grid of a page seen from above.
    fn flat(&self, size: usize) -> Option<Perspective> {
        let [first, beside, below] = self.corners();
        let corner = Point {
            x: beside.x - first.x + below.x,
            y: beside.y - first.y + below.y,
        };
        self.onto(size, corner)
    }

    /// Whether the patterns stand as far from each other as in a grid of
    /// `size` modules, within a quarter. In a perspective, a length holds as
    /// many modules as the two ends of it say together: the geometric mean.
    #[expect(clippy::cast_precision_loss, reason = "a grid of 177 modules at most")]
    fn is_of(&self, size: usize) -> bool {
        let Self {
            below,
            first,
            beside,
        } = self;
        let steps = |one: &Stone, other: &Stone| {
            let (u, v) = one.by_its_sides(other.center);
            (u - 3.5, v - 3.5)
        };
        let along = steps(first, beside).0 * -steps(beside, first).0;
        let down = steps(first, below).1 * -steps(below, first).1;
        let apart = (size - 7) as f64;
        [along, down]
            .iter()
            .all(|squared| (0.8..1.25).contains(&(squared.max(0.0).sqrt() / apart)))
    }

    /// The first corner of the pattern at the corner, of the one beside it
    /// and of the one below it.
    fn corners(&self) -> [Point; 3] {
        [&self.first, &self.beside, &self.below].map(|stone| stone.corners[0])
    }
}

/// The steps of a leg of `length`, one pixel each, that lie from 0 to
/// `limit` along an axis: from `at`, by `by` a step. `None` when none does.
fn steps_inside(at: i64, by: i64, limit: usize, length: i64) -> Option<std::ops::Range<i64>> {
    let limit = i64::try_from(limit).ok()?;
    let steps = match by {
        0 if (0..limit).contains(&at) => 0..length,
        0 => return None,
        1 => (-at).max(0)..(limit - at).min(length),
        _ => (at - limit + 1).max(0)..(at + 1).min(length),
    };
    (!steps.is_empty()).then_some(steps)
}

/// Where a row crosses the ring of a finder pattern, its stone, and the ring
/// again.
struct Crossed {
    left: usize,
    stone: usize,
    /// The light ring past the stone, a pixel of it.
    light: usize,
    right: usize,
    /// The dark ring is one module on both sides, and not longer.
    whole: bool,
}

/// The last five runs of a row, as it is walked.
struct Runs {
    lengths: [usize; 5],
    black: bool,
    length: usize,
    changes: usize,
    at: usize,
}

impl Runs {
    fn from(black: bool) -> Self {
        Self {
            lengths: [0; 5],
            black,
            length: 1,
            changes: 0,
            at: 0,
        }
    }

    /// The next pixel of the row; what it ends, when the five runs before it
    /// are those of a finder pattern: one, one, three, one and one modules,
    /// each within three quarters of one.
    fn push(&mut self, black: bool) -> Option<Crossed> {
        self.at += 1;
        if self.black == black {
            self.length += 1;
            return None;
        }
        self.black = black;
        self.lengths.rotate_left(1);
        self.lengths[4] = self.length;
        self.length = 1;
        self.changes += 1;
        if black || self.changes < 5 {
            return None;
        }
        let [a, b, stone, c, d] = self.lengths;
        let module = (a + b + c + d) / 4;
        let off = module * 3 / 4;
        let like = |length: usize, modules: usize| {
            (modules * module - off..=modules * module + off).contains(&length)
        };
        let whole = like(a, 1) && like(b, 1) && like(stone, 3) && like(c, 1) && like(d, 1);
        (whole || open::crossed(self.lengths)).then(|| Crossed {
            left: self.at - (a + b + stone + c + d),
            stone: self.at - (stone + c + d),
            light: self.at - (c + d),
            right: self.at - d,
            whole,
        })
    }
}

impl Stone {
    /// Where `at` stands from the pattern's first corner, in modules along
    /// its sides: as its perspective says of a pixel near it, and as well for
    /// one far from it, where seven modules measured to a pixel say little of
    /// a perspective.
    fn by_its_sides(&self, at: Point) -> (f64, f64) {
        let from = |one: Point, other: Point| {
            let less = |a: i32, b: i32| f64::from(a) - f64::from(b);
            (less(one.x, other.x), less(one.y, other.y))
        };
        // the two sides that face each other, seven modules each
        let both = |one: (f64, f64), other: (f64, f64)| (one.0 + other.0, one.1 + other.1);
        let [first, beside, last, below] = self.corners;
        let along = both(from(beside, first), from(last, below));
        let down = both(from(below, first), from(last, beside));
        let cross = |one: (f64, f64), other: (f64, f64)| one.0 * other.1 - one.1 * other.0;
        let (way, module) = (from(at, self.center), cross(along, down) / 14.0);
        (
            cross(way, down) / module + 3.5,
            cross(along, way) / module + 3.5,
        )
    }

    /// The pattern with its first corner the one farthest to the left of the
    /// line from `from` along `line`.
    fn turn(&mut self, from: Point, line: Point) -> Option<()> {
        let (first, _) = self
            .corners
            .iter()
            .enumerate()
            .min_by_key(|(_, at)| across(line, from, **at))?;
        self.corners.rotate_left(first);
        self.place = Perspective::onto(&self.corners, 7.0)?;
        Some(())
    }
}

/// How far `at` lies to the right of the line from `from` along `line`, in
/// lengths of `line`: less than zero to its left.
fn across(line: Point, from: Point, at: Point) -> i64 {
    let (x, y) = (at.x - from.x, at.y - from.y);
    i64::from(y) * i64::from(line.x) - i64::from(x) * i64::from(line.y)
}

/// Where two lines cross, each given by two of its points.
fn intersection(p: [Point; 2], q: [Point; 2]) -> Option<Point> {
    // each line as x * down + y * along = at
    let line = |[from, to]: [Point; 2]| {
        let (down, along) = (i64::from(from.y - to.y), i64::from(to.x - from.x));
        let at = down * i64::from(to.x) + along * i64::from(to.y);
        (down, along, at)
    };
    let ((p_down, p_along, p_at), (q_down, q_along, q_at)) = (line(p), line(q));
    let det = p_down * q_along - p_along * q_down;
    Some(Point {
        x: i32::try_from((q_along * p_at - p_along * q_at).checked_div(det)?).ok()?,
        y: i32::try_from((p_down * q_at - q_down * p_at).checked_div(det)?).ok()?,
    })
}

/// The pixels of the straight way from one point to another, both included
/// (Bresenham).
struct Way {
    at: Point,
    /// A step along the longer side, and one along the shorter.
    long: Point,
    short: Point,
    /// The two sides, in steps.
    length: i32,
    width: i32,
    left: i32,
    off: i32,
}

impl Way {
    fn between(from: Point, to: Point) -> Self {
        let (dx, dy) = (to.x - from.x, to.y - from.y);
        let toward = |v: i32| if v < 0 { -1 } else { 1 };
        let (along, down) = (
            Point {
                x: toward(dx),
                y: 0,
            },
            Point {
                x: 0,
                y: toward(dy),
            },
        );
        let (long, short, length, width) = if dx.abs() > dy.abs() {
            (along, down, dx.abs(), dy.abs())
        } else {
            (down, along, dy.abs(), dx.abs())
        };
        Self {
            at: from,
            long,
            short,
            length,
            width,
            left: length + 1,
            off: width,
        }
    }
}

impl Iterator for Way {
    type Item = Point;

    fn next(&mut self) -> Option<Point> {
        if self.left <= 0 {
            return None;
        }
        self.left -= 1;
        let here = self.at;
        self.off += self.width;
        self.at.x += self.long.x;
        self.at.y += self.long.y;
        if self.off >= self.length {
            self.at.x += self.short.x;
            self.at.y += self.short.y;
            self.off -= self.length;
        }
        Some(here)
    }
}

#[cfg(test)]
thread_local! {
    /// Test-only: the points [`Perspective::map`] was asked for on this
    /// thread.
    static MAPPED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// A perspective, by its eight coefficients (Heckbert's square to
/// quadrilateral).
#[derive(Debug, Clone, Copy)]
struct Perspective([f64; 8]);

impl Perspective {
    /// The perspective that lays a square of `side`, from the origin, on
    /// four corners.
    fn onto(corners: &[Point; 4], side: f64) -> Option<Self> {
        Self::laid_on(
            corners.map(|corner| [f64::from(corner.x), f64::from(corner.y)]),
            side,
        )
    }

    /// The same on corners that lie between pixels.
    fn laid_on(corners: [[f64; 2]; 4], side: f64) -> Option<Self> {
        let [[x0, y0], [x1, y1], [x2, y2], [x3, y3]] = corners;
        let over = side * (x2 * y3 - x3 * y2 + (x3 - x2) * y1 + x1 * (y2 - y3));
        if over < f64::EPSILON {
            return None;
        }
        Some(Self([
            (x1 * (x2 * y3 - x3 * y2)
                + x0 * (-x2 * y3 + x3 * y2 + (x2 - x3) * y1)
                + x1 * (x3 - x2) * y0)
                / over,
            -(x0 * (x2 * y3 + x1 * (y2 - y3) - x2 * y1) - x1 * x3 * y2
                + x2 * x3 * y1
                + (x1 * x3 - x2 * x3) * y0)
                / over,
            x0,
            (y0 * (x1 * (y3 - y2) - x2 * y3 + x3 * y2)
                + y1 * (x2 * y3 - x3 * y2)
                + x0 * y1 * (y2 - y3))
                / over,
            (x0 * (y1 * y3 - y2 * y3) + x1 * y2 * y3 - x2 * y1 * y3
                + y0 * (x3 * y2 - x1 * y2 + (x2 - x3) * y1))
                / over,
            y0,
            (x1 * (y3 - y2) + x0 * (y2 - y3) + (x2 - x3) * y1 + (x3 - x2) * y0) / over,
            (-x2 * y3 + x1 * y3 + x3 * y2 + x0 * (y1 - y2) - x3 * y1 + (x2 - x1) * y0) / over,
        ]))
    }

    /// The perspective that lays the corners (0, 0), (`side`, 0) and
    /// (0, `side`) of a square on `corners`, and its point (`at`, `at`) on
    /// `point`.
    fn through(corners: [Point; 3], side: f64, at: f64, point: Point) -> Option<Self> {
        let [[x0, y0], [x1, y1], [x3, y3]] =
            corners.map(|corner| [f64::from(corner.x), f64::from(corner.y)]);
        let (x, y) = (f64::from(point.x), f64::from(point.y));
        // how the two sides shrink, from what they make of that point
        let far = at / side;
        let of_x = far * (x1 + x3 - 2.0 * x0) + x0 - x;
        let of_y = far * (y1 + y3 - 2.0 * y0) + y0 - y;
        let over = at * ((x - x1) * (y - y3) - (x - x3) * (y - y1));
        if over.abs() < f64::EPSILON {
            return None;
        }
        let along = (of_x * (y - y3) - (x - x3) * of_y) / over;
        let down = ((x - x1) * of_y - of_x * (y - y1)) / over;
        let (beside, below) = (along + 1.0 / side, down + 1.0 / side);
        Some(Self([
            x1 * beside - x0 / side,
            x3 * below - x0 / side,
            x0,
            y1 * beside - y0 / side,
            y3 * below - y0 / side,
            y0,
            along,
            down,
        ]))
    }

    /// The pixels of a module around a point of the square, one at least.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a number of pixels from one to FAR squared"
    )]
    fn pixels(&self, u: f64, v: f64) -> Option<u64> {
        let at = |u: f64, v: f64| {
            let Self(c) = self;
            let over = c[6] * u + c[7] * v + 1.0;
            (
                (c[0] * u + c[1] * v + c[2]) / over,
                (c[3] * u + c[4] * v + c[5]) / over,
            )
        };
        let (here, along, down) = (at(u, v), at(u + 1.0, v), at(u, v + 1.0));
        let pixels = ((along.0 - here.0) * (down.1 - here.1)
            - (along.1 - here.1) * (down.0 - here.0))
            .abs()
            .round();
        (pixels <= FAR * FAR).then_some(pixels.max(1.0) as u64)
    }

    /// The pixel a point of the square falls on; `None` when that is none,
    /// or farther than [`FAR`].
    #[expect(
        clippy::many_single_char_names,
        reason = "the names of Heckbert's formula"
    )]
    fn map(&self, u: f64, v: f64) -> Option<Point> {
        #[cfg(test)]
        MAPPED.set(MAPPED.get() + 1);
        let Self(c) = self;
        let over = c[6] * u + c[7] * v + 1.0;
        let x = whole((c[0] * u + c[1] * v + c[2]) / over);
        let y = whole((c[3] * u + c[4] * v + c[5]) / over);
        x.zip(y).map(|(x, y)| Point { x, y })
    }

    /// The point of the square that falls on a pixel.
    #[expect(
        clippy::many_single_char_names,
        reason = "the names of Heckbert's formula"
    )]
    fn unmap(&self, at: Point) -> (f64, f64) {
        let c = &self.0;
        let (x, y) = (f64::from(at.x), f64::from(at.y));
        let over =
            -c[0] * c[7] * y + c[1] * c[6] * y + (c[3] * c[7] - c[4] * c[6]) * x + c[0] * c[4]
                - c[1] * c[3];
        let u =
            -(c[1] * (y - c[5]) - c[2] * c[7] * y + (c[5] * c[7] - c[4]) * x + c[2] * c[4]) / over;
        let v =
            (c[0] * (y - c[5]) - c[2] * c[6] * y + (c[5] * c[6] - c[3]) * x + c[2] * c[3]) / over;
        (u, v)
    }
}

/// Fuzz-only (`--cfg fuzzing`): what a search counts.
#[cfg(fuzzing)]
pub(super) mod fuzz_api {
    use super::{Bitmap, Ends, Search, charge};

    /// Searches `image` and holds its count to its bound: all the grids
    /// accepted before the last one count together for no more than the
    /// image may take.
    pub(in crate::engine) fn count(image: Bitmap<'_>) {
        let mut search = Search::of(image, Ends::NEVER);
        let stones = search.finder_patterns();
        let groups = search.groups(&stones);
        let charges: Vec<u64> = groups
            .iter()
            .filter_map(|group| search.fit(group))
            .map(|fit| charge(fit.size, image.height))
            .collect();
        assert_eq!(charges.len(), groups.len(), "a group fits its grid again");
        if let Some((_, before)) = charges.split_last() {
            assert!(before.iter().sum::<u64>() <= search.work.most);
        }
    }

    /// The image drawn in black on white.
    pub(in crate::engine) fn drawn(image: Bitmap<'_>) -> crate::input::LumaImage {
        let light = |&black: &bool| if black { 0 } else { 255 };
        let light = image.black[..image.width * image.height].iter().map(light);
        let side = |v: usize| u32::try_from(v).unwrap_or(0);
        crate::input::LumaImage::new(light.collect(), side(image.width), side(image.height))
    }
}

/// The whole number nearest to `v`, a half going away from zero as with
/// `f64::round`; `None` when `v` is none, or its nearest is past [`FAR`].
///
/// `Perspective::map` asks for two of them for every module it looks at.
/// `f64::round` is a call into a library on x86-64 and in WebAssembly, while a
/// cast there and back is a few instructions everywhere.
#[expect(
    clippy::cast_possible_truncation,
    reason = "checked to fit, and the rest is what is wanted"
)]
fn whole(v: f64) -> Option<i32> {
    let fits = -FAR - 0.5 < v && v < FAR + 0.5;
    fits.then(|| {
        let cut = v as i32;
        let rest = v - f64::from(cut);
        cut + i32::from(rest >= 0.5) - i32::from(rest <= -0.5)
    })
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap,
        clippy::cast_sign_loss,
        clippy::many_single_char_names
    )]

    use std::cell::Cell;
    use std::collections::BTreeSet;

    use super::{
        Bitmap, FAR, FOLLOWED_SMALL, Grid, LARGEST, LONGEST, Left, Look, MAPPED, PAIRS_KEPT, Pairs,
        Point, Search, Stone, Three, WORK_A_BENT_PIXEL, WORK_A_PAIR, WORK_A_PIXEL, WORK_A_QUESTION,
        WORK_ANYWAY, Work, charge, find, find_again, is_within, reading, settling, steps_inside,
        whole,
    };
    use crate::engine::qr_modules::Modules;
    use crate::engine::qr_surface::{FOLLOWED, LED, Surface};
    use crate::engine::reconcile::MAX_DETECTIONS;
    use crate::engine::{Ends, qr_grid_engine, qr_record};
    use crate::rescue::test_symbols;

    /// What `map` did before: the library's rounding, then the look at how far.
    fn rounded(v: f64) -> Option<i32> {
        let v = v.round();
        (-FAR..=FAR).contains(&v).then_some(v as i32)
    }

    #[test]
    fn a_point_is_in_an_image_by_both_its_places() {
        let black = [false; 6];
        let image = Bitmap::new(3, &black);
        for (x, y, held) in [
            (0, 0, true),
            (2, 1, true),
            (3, 1, false),
            (2, 2, false),
            (-1, 0, false),
            (0, -1, false),
        ] {
            assert_eq!(image.holds(Point { x, y }), held, "{x} {y}");
        }
    }

    #[test]
    fn a_place_goes_to_the_nearest_whole_number() {
        assert_eq!(whole(2.5), Some(3));
        assert_eq!(whole(-2.5), Some(-3));
        assert_eq!(whole(0.499_999_999_999_999_94), Some(0));
        assert_eq!(whole(FAR + 0.25), Some(1_048_576));
        assert_eq!(whole(FAR + 0.5), None);
        assert_eq!(whole(-FAR - 0.5), None);
        for none in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1e300] {
            assert_eq!(whole(none), None);
        }
        // Every half a scan can meet with its two neighbours, and places
        // between them, from a fixed seed.
        let mut seed = 0x2026_1226_u64;
        for step in 0..=1_048_577_u32 {
            let half = f64::from(step) - 0.5;
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let between = f64::from(step) + (seed >> 11) as f64 / (1_u64 << 53) as f64;
            for v in [half.next_down(), half, half.next_up(), between] {
                assert_eq!(whole(v), rounded(v), "{v:e}");
                assert_eq!(whole(-v), rounded(-v), "-{v:e}");
            }
        }
    }

    /// A page of black and white pixels, white at first.
    #[derive(Clone)]
    struct Page {
        width: usize,
        height: usize,
        black: Vec<bool>,
        /// The state of its grain (xorshift): the same page every time.
        grain: u64,
    }

    /// The random pages of a run ([`random_page`]).
    const RANDOM_PAGES: u64 = 400;
    const FIRST_RANDOM_PAGE: u64 = 1;

    /// A corner of a drawing, in pixels.
    type At = (f64, f64);

    impl Page {
        fn new(width: usize, height: usize, seed: u64) -> Self {
            Self {
                width,
                height,
                black: vec![false; width * height],
                grain: seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1,
            }
        }

        fn next(&mut self) -> u64 {
            self.grain ^= self.grain << 13;
            self.grain ^= self.grain >> 7;
            self.grain ^= self.grain << 17;
            self.grain >> 11
        }

        /// A number from `low` to `high`.
        fn between(&mut self, low: f64, high: f64) -> f64 {
            low + (self.next() % 10_000) as f64 / 10_000.0 * (high - low)
        }

        /// Paints every pixel of the four-sided shape `corners`, in turn, by
        /// what `dark` says of its place in it, from (0, 0) to (1, 1).
        fn paint(&mut self, corners: [At; 4], dark: impl Fn(f64, f64) -> bool) {
            let [a, b, c, d] = corners;
            // the square laid on the four corners (Heckbert)
            let (sx, sy) = (a.0 - b.0 + c.0 - d.0, a.1 - b.1 + c.1 - d.1);
            let (dx1, dy1) = (b.0 - c.0, b.1 - c.1);
            let (dx2, dy2) = (d.0 - c.0, d.1 - c.1);
            let det = dx1 * dy2 - dx2 * dy1;
            let (g, h) = ((sx * dy2 - dx2 * sy) / det, (dx1 * sy - sx * dy1) / det);
            let m = [
                [b.0 - a.0 + g * b.0, d.0 - a.0 + h * d.0, a.0],
                [b.1 - a.1 + g * b.1, d.1 - a.1 + h * d.1, a.1],
                [g, h, 1.0],
            ];
            // and back
            let minor = |r: usize, c: usize| {
                let (r0, r1) = ((r + 1) % 3, (r + 2) % 3);
                let (c0, c1) = ((c + 1) % 3, (c + 2) % 3);
                m[r0][c0] * m[r1][c1] - m[r0][c1] * m[r1][c0]
            };
            // no pixel outside the box the corners stand in
            let least = |of: fn(At) -> f64| corners.map(of).into_iter().fold(f64::MAX, f64::min);
            let most = |of: fn(At) -> f64| corners.map(of).into_iter().fold(f64::MIN, f64::max);
            let rows = least(|at| at.1).max(0.0) as usize
                ..self.height.min(most(|at| at.1).max(0.0).ceil() as usize);
            let columns = least(|at| at.0).max(0.0) as usize
                ..self.width.min(most(|at| at.0).max(0.0).ceil() as usize);
            for y in rows {
                for x in columns.clone() {
                    let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
                    let of = |c: usize| minor(0, c) * px + minor(1, c) * py + minor(2, c);
                    let (u, v) = (of(0) / of(2), of(1) / of(2));
                    if (0.0..1.0).contains(&u) && (0.0..1.0).contains(&v) {
                        self.black[y * self.width + x] = dark(u, v);
                    }
                }
            }
        }

        /// A QR Code of `version` on `corners`: its text.
        fn code(&mut self, version: i16, corners: [At; 4]) -> String {
            let text = format!("drawn {version} {}", self.next());
            let code = code_of(version, text.as_bytes());
            let side = code.width();
            let cells = code.into_colors();
            self.paint(corners, |u, v| {
                let (x, y) = ((u * side as f64) as usize, (v * side as f64) as usize);
                cells[y * side + x] == qrcode::Color::Dark
            });
            text
        }

        /// The modules of a code, `scale` pixels each, from the pixel (`left`,
        /// `top`).
        fn modules(&mut self, (left, top): (usize, usize), scale: usize, cells: &[bool]) {
            let side = cells.len().isqrt() * scale;
            for (y, x) in (0..side).flat_map(|y| (0..side).map(move |x| (y, x))) {
                self.black[(top + y) * self.width + left + x] =
                    cells[y / scale * (side / scale) + x / scale];
            }
        }

        /// Cells of `side` pixels, black or white.
        fn texture(&mut self, side: usize) {
            let across = self.width.div_ceil(side);
            let cells: Vec<bool> = (0..across * self.height.div_ceil(side))
                .map(|_| self.next().is_multiple_of(2))
                .collect();
            for (at, black) in self.black.iter_mut().enumerate() {
                let (x, y) = (at % self.width / side, at / self.width / side);
                *black = cells[y * across + x];
            }
        }

        /// A finder pattern alone on `corners`, and the light module around
        /// it.
        fn finder(&mut self, corners: [At; 4]) {
            self.paint(corners, |u, v| {
                let ring = |at: f64| (at * 9.0 - 4.5).abs();
                let from = ring(u).max(ring(v));
                from < 1.5 || (2.5..3.5).contains(&from)
            });
        }

        /// One pixel in `every` turned to the other color.
        fn noise(&mut self, every: u64) {
            for at in 0..self.black.len() {
                if self.next().is_multiple_of(every) {
                    self.black[at] = !self.black[at];
                }
            }
        }
    }

    fn code_of(version: i16, text: &[u8]) -> qrcode::QrCode {
        let version = qrcode::Version::Normal(version);
        qrcode::QrCode::with_version(text, version, qrcode::EcLevel::L).unwrap()
    }

    /// The four corners of a square of `side` turned by `degrees` around
    /// `center`, each moved by up to `bend` of the side.
    fn square(page: &mut Page, center: At, side: f64, degrees: f64, bend: f64) -> [At; 4] {
        let (sin, cos) = degrees.to_radians().sin_cos();
        [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].map(|(x, y): At| {
            let (x, y) = (x + page.between(-bend, bend), y + page.between(-bend, bend));
            (
                center.0 + (x * cos - y * sin) * side,
                center.1 + (x * sin + y * cos) * side,
            )
        })
    }

    /// What a grid is held to: its size, its corners and its modules.
    type Held = (usize, [(i32, i32); 4], Modules);

    fn ours(page: &Page) -> Vec<Held> {
        let (held, cut) = ours_until(page, Ends::NEVER);
        assert!(!cut);
        held
    }

    /// The grids found until `ends` ends the search, and whether it did.
    fn ours_until(page: &Page, ends: Ends<'_>) -> (Vec<Held>, bool) {
        let mut held = Vec::new();
        let left = find(Bitmap::new(page.width, &page.black), ends, |grid| {
            let bounds = grid.bounds.map(|at| (at.x, at.y));
            held.push((grid.modules.size(), bounds, grid.modules.clone()));
            true
        });
        let cut = left.is_cut();
        (held, cut)
    }

    /// The modules of a version 1 that verifies neither way round: more of its
    /// codewords are wrong than its level corrects.
    fn refused() -> Vec<bool> {
        let wrong: Vec<usize> = (0..13).collect();
        let (version, level) = (qrcode::Version::Normal(1), qrcode::EcLevel::H);
        let (colors, _) = test_symbols::codeword_colors(version, level, b"refused", &wrong);
        dark(&colors)
    }

    fn dark(colors: &[qrcode::Color]) -> Vec<bool> {
        let dark = |&color| color == qrcode::Color::Dark;
        colors.iter().map(dark).collect()
    }

    /// A page of `side` pixels a side with [`refused`] codes one pixel a
    /// module, along its diagonal: each row of them starts five pixels
    /// further than the one above.
    fn refused_codes(side: usize) -> (Page, usize) {
        let mut page = Page::new(side, side, 1);
        let (cells, mut drawn) = (refused(), 0);
        for (row, top) in (4..side - 25).step_by(23).enumerate() {
            for left in (4 + row * 5 % 23..side - 25).step_by(23) {
                if left.abs_diff(top) < side / 10 {
                    page.modules((left, top), 1, &cells);
                    drawn += 1;
                }
            }
        }
        (page, drawn)
    }

    /// Three finder patterns bent by up to `bend` of their side, on a page
    /// of 200 pixels a side textured between them.
    fn bent_patterns(seed: u64, bend: f64) -> Page {
        let mut page = Page::new(200, 200, seed);
        page.texture(6);
        for center in [(55.0, 55.0), (145.0, 55.0), (55.0, 145.0)] {
            let side = page.between(36.0, 60.0);
            let turn = page.between(-25.0, 25.0);
            let corners = square(&mut page, center, side, turn, bend);
            page.finder(corners);
        }
        page
    }

    /// The page the scanner reads.
    fn luma(page: &Page) -> crate::input::LumaImage {
        let light = page.black.iter().map(|&black| if black { 0 } else { 255 });
        crate::input::LumaImage::new(light.collect(), page.width as u32, page.height as u32)
    }

    /// The perspective of these bent patterns says that a module near the
    /// fourth corner is larger than the page.
    #[test]
    fn a_search_does_not_leave_the_image() {
        let page = bent_patterns(11_351_870, 0.36);
        let mut search = Search::of(Bitmap::new(page.width, &page.black), Ends::NEVER);
        let stones = search.finder_patterns();
        assert_eq!(stones.len(), 3);
        assert_eq!(search.groups(&stones).len(), 0);
        assert!(
            search.work.done < 40_000,
            "{} pixels looked at",
            search.work.done
        );
    }

    #[test]
    fn a_scan_of_bent_patterns_ends_near_its_budget() {
        let page = luma(&bent_patterns(11_351_870, 0.36));
        let scanner = crate::Scanner::builder()
            .profile(crate::ScanProfile::Full)
            .budget_ms(Some(2_000))
            .build();
        let input = crate::ImageInput::luma8(page.data(), page.width(), page.height());
        let started = std::time::Instant::now();
        let report = scanner.scan(input).unwrap();
        let took = started.elapsed();
        assert_eq!(report.detections.len(), 0);
        // the budget, then what a slow machine adds
        assert!(took.as_secs() < 8, "{took:?} on a budget of 2 s");
    }

    /// The perspective of a pattern of the left half sends a point to
    /// infinity; the code on the right is read all the same.
    #[test]
    fn a_perspective_without_an_answer_loses_no_other_grid() {
        let bent = bent_patterns(3_942_806, 0.28);
        let mut page = Page::new(420, 200, 7);
        for (y, row) in bent.black.chunks(200).enumerate() {
            page.black[y * 420..y * 420 + 200].copy_from_slice(row);
        }
        let mut alone = Page::new(420, 200, 7);
        for page in [&mut page, &mut alone] {
            page.code(
                2,
                [(220.0, 20.0), (370.0, 20.0), (370.0, 170.0), (220.0, 170.0)],
            );
        }
        let read = ours(&alone);
        assert_eq!(read.len(), 1);
        assert_eq!(read[0].0, 25);
        assert_eq!(ours(&page), read);
    }

    /// Patterns side by side, which belong to no code.
    fn page_of_patterns() -> Page {
        let mut one = Page::new(18, 18, 1);
        one.finder([(0.0, 0.0), (18.0, 0.0), (18.0, 18.0), (0.0, 18.0)]);
        let mut page = Page::new(720, 720, 1);
        for (at, black) in page.black.iter_mut().enumerate() {
            let (x, y) = (at % 720 % 18, at / 720 % 18);
            *black = one.black[y * 18 + x];
        }
        page
    }

    /// Any three of the patterns on a right angle are tried together, more
    /// than the search may.
    #[test]
    fn a_page_of_patterns_ends_at_the_bound() {
        let page = page_of_patterns();
        let mut search = Search::of(Bitmap::new(page.width, &page.black), Ends::NEVER);
        let stones = search.finder_patterns();
        assert_eq!(stones.len(), 40 * 40);
        search.groups(&stones);
        // one more three, and one more pattern's pairs, past the bound
        let (done, most) = (search.work.done, 720 * 720 * WORK_A_PIXEL);
        assert!(done > most, "{done}");
        assert!(done < most + most / 8, "{done}");
    }

    /// What the search of a page for the patterns that go together looks at
    /// until `ends` ends it, and whether it did.
    fn searched(page: &Page, ends: Ends<'_>) -> (u64, bool) {
        let mut search = Search::of(Bitmap::new(page.width, &page.black), ends);
        let stones = search.finder_patterns();
        search.groups(&stones);
        (search.work.done, search.work.cut)
    }

    /// A scan past its deadline ends the search once the work of an ordinary
    /// image is done, and a cancelled one at the next question. Counted in
    /// pixels looked at: the same on every machine.
    #[test]
    fn a_search_ends_with_its_scan() {
        let page = page_of_patterns();
        let most = 720 * 720 * WORK_A_PIXEL;
        let (whole, cut) = searched(&page, Ends::NEVER);
        assert!(whole > most && !cut, "{whole} of {most}");
        let asked = Cell::new(0_u64);
        let count = || asked.set(asked.get() + 1);
        let late = Ends {
            late: &|| {
                count();
                true
            },
            ..Ends::NEVER
        };
        let (done, cut) = searched(&page, late);
        assert!(cut, "the search went on past the deadline");
        let anyway = WORK_ANYWAY..WORK_ANYWAY + 2 * WORK_A_QUESTION;
        assert!(anyway.contains(&done), "{done}");
        assert_eq!(asked.get(), 1, "the clock is not asked before");
        for question in [1, 4] {
            asked.set(0);
            let cancelled = Ends {
                cancelled: &|| {
                    count();
                    asked.get() >= question
                },
                ..Ends::NEVER
            };
            let (done, cut) = searched(&page, cancelled);
            assert!(cut, "the search went on once cancelled");
            assert!(done < question * WORK_A_QUESTION + 720 * 720, "{done}");
            assert_eq!(asked.get(), question);
        }
        // a count of pixels in the place of the clock: the bound alone ends it
        let shared = Cell::new(0);
        let counted = Ends {
            shared: Some(&shared),
            ..late
        };
        assert_eq!(searched(&page, counted), (whole, false));
    }

    /// The clock is a call to the system: one for many pixels looked at.
    #[test]
    fn the_clock_of_a_scan_is_rarely_asked() {
        let page = page_of_patterns();
        let asked = Cell::new(0_u64);
        let ends = Ends {
            late: &|| {
                asked.set(asked.get() + 1);
                false
            },
            ..Ends::NEVER
        };
        let (done, cut) = searched(&page, ends);
        assert!(!cut);
        let most = (done - WORK_ANYWAY) / WORK_A_QUESTION + 1;
        assert!((most / 2..=most).contains(&asked.get()), "{}", asked.get());
    }

    /// The grids found before the scan ended are read, as many as an ordinary
    /// image holds however late it is; and between two of them it is asked
    /// again.
    #[test]
    fn a_scan_that_ends_keeps_the_grids_read() {
        let page = sheet_of_361_codes();
        let all = texts(&ours(&page));
        assert_eq!(all.len(), 361);
        let asked = Cell::new(0_u64);
        // late from its `question`th question on
        let read = |question: u64| {
            asked.set(0);
            let late = || {
                asked.set(asked.get() + 1);
                asked.get() >= question
            };
            let ends = Ends {
                late: &late,
                ..Ends::NEVER
            };
            let (held, cut) = ours_until(&page, ends);
            let read = texts(&held);
            assert!(read.iter().all(|text| all.contains(text)));
            (read.len(), cut)
        };
        // more than a report holds
        let (late, cut) = read(1);
        let some = MAX_DETECTIONS..361;
        assert!(cut && some.contains(&late), "{late} codes, cut: {cut}");
        assert_eq!(read(u64::MAX), (361, false));
        let cancelled = Ends {
            cancelled: &|| true,
            ..Ends::NEVER
        };
        assert_eq!(ours_until(&page, cancelled), (Vec::new(), true));
        // cancelled once a grid is read, where the search is over
        let shown = Cell::new(0_usize);
        let cancelled = Ends {
            cancelled: &|| shown.get() > 0,
            ..Ends::NEVER
        };
        let image = Bitmap::new(page.width, &page.black);
        let left = find(image, cancelled, |_| {
            shown.set(shown.get() + 1);
            true
        });
        let shown = shown.get();
        assert!(left.is_cut() && (1..361).contains(&shown), "{shown}");
    }

    /// A search whose every pattern is in a grid has nothing left to do: a
    /// scan that ends then was not cut.
    #[test]
    fn a_search_that_took_every_pattern_is_not_cut() {
        let mut page = Page::new(480, 162, 1);
        for code in 0..3 {
            let cells = dark(&code_of(14, format!("code {code}").as_bytes()).into_colors());
            page.modules((8 + 158 * code, 8), 2, &cells);
        }
        let mut search = Search::of(Bitmap::new(page.width, &page.black), Ends::NEVER);
        assert_eq!(search.finder_patterns().len(), 3 * 3);
        let all = ours(&page).len();
        assert_eq!(all, 3);
        let asked = Cell::new(0_u64);
        // cancelled for its `question`th question alone
        let until = |question: u64| {
            asked.set(0);
            let cancelled = || {
                asked.set(asked.get() + 1);
                asked.get() == question
            };
            let ends = Ends {
                cancelled: &cancelled,
                ..Ends::NEVER
            };
            let (held, cut) = ours_until(&page, ends);
            (held.len(), cut)
        };
        assert_eq!(until(u64::MAX), (all, false));
        let questions = asked.get();
        assert!(questions > 4, "{questions} questions");
        for question in 1..=questions {
            let (held, cut) = until(question);
            assert_eq!(held < all, cut, "{held} grids, cut at question {question}");
        }
    }

    /// The bent codes are looked for last, so a scan that ends drops them
    /// first: what it shows is the beginning of what it shows with no end,
    /// all the flat grids before the first bent one.
    #[test]
    fn a_scan_that_ends_drops_the_bent_codes_first() {
        let page = waved(&sheet_of_361_codes(), 12.0);
        let asked = Cell::new(0_u64);
        // late from its `question`th question on
        let shown = |question: u64| {
            asked.set(0);
            let late = || {
                asked.set(asked.get() + 1);
                asked.get() >= question
            };
            let ends = Ends {
                late: &late,
                ..Ends::NEVER
            };
            let mut grids = Vec::new();
            let mut each = |grid: &Grid| {
                grids.push(grid.clone());
                let read = qr_grid_engine::decide(&grid.modules);
                matches!(read, qr_grid_engine::Decision::Read { .. })
            };
            let left = find(Bitmap::new(page.width, &page.black), ends, &mut each);
            let cut = left.bent(&[], each).cut;
            (grids, cut)
        };
        let (all, cut) = shown(u64::MAX);
        assert!(!cut);
        let last = asked.get();
        let flat = all.iter().take_while(|grid| grid.flat).count();
        assert!(all[flat..].iter().all(|grid| !grid.flat));
        assert!((300..all.len()).contains(&flat), "{flat}");
        // among the flat grids, among the bent ones, after the last of them
        for (question, shows) in [
            (last - 100, 1..flat),
            (last - 40, flat + 1..all.len()),
            (last, all.len()..all.len() + 1),
        ] {
            let (some, cut) = shown(question);
            assert!(cut, "question {question}");
            assert!(shows.contains(&some.len()), "{} of {shows:?}", some.len());
            assert!(some[..] == all[..some.len()], "question {question}");
        }
        // one that ends in the search itself looks for none
        let (some, cut) = shown(1);
        assert!(cut && !some.is_empty());
        assert!(some.iter().all(|grid| grid.flat));
    }

    /// And the pass says so: once the scan told it to end, a code it did not
    /// read is unknown, not absent, wherever it stood.
    #[test]
    fn a_pass_that_ends_among_the_bent_codes_says_it_was_cut() {
        let page = luma(&waved(&sheet_of_361_codes(), 12.0));
        let asked = Cell::new(0_u64);
        let until = |question: u64| {
            asked.set(0);
            let late = || {
                asked.set(asked.get() + 1);
                asked.get() >= question
            };
            let ends = Ends {
                late: &late,
                ..Ends::NEVER
            };
            let only = super::super::FormatFilter::Only(crate::report::Symbology::QrCode);
            let pass = super::super::decode_narrowed(&page, only, ends, |_| None);
            (pass.detections.len(), pass.cut, pass.unread.is_some())
        };
        let (all, cut, _) = until(u64::MAX);
        assert!(!cut);
        let last = asked.get();
        // among the bent grids, then after the last of them
        for question in [last - 40, last] {
            let (some, cut, unread) = until(question);
            assert!(cut && !unread, "question {question} of {last}");
            assert_eq!(some < all, question < last, "{some} of {all} codes");
        }
    }

    /// A region that is refused, flooded or not while it was looked at, is
    /// left aside, and the walk goes on to the next one.
    #[test]
    fn a_walk_goes_on_past_a_refused_region() {
        let mut page = Page::new(40, 40, 1);
        for (left, top) in [(20, 20), (26, 20), (20, 27)] {
            for at in 0..9 {
                page.black[(top + at / 3) * 40 + left + at % 3] = true;
            }
        }
        let guess = Point { x: 18, y: 18 };
        for flooded in [false, true] {
            let mut search = Search::of(Bitmap::new(40, &page.black), Ends::NEVER);
            let mut shown = Vec::new();
            let none = search.alignment_pattern(guess, 9, |search, at| {
                let (x, y) = (at.x as usize, at.y as usize);
                if flooded {
                    search.flood(x, y, |_| {}).unwrap();
                }
                shown.push((x / 5, y / 5));
                None::<()>
            });
            assert_eq!(none, None);
            shown.sort_unstable();
            assert_eq!(shown, [(4, 4), (4, 5), (5, 4)], "flooded: {flooded}");
        }
    }

    /// A module of more pixels than the image has two of is nowhere in it: the
    /// walk does not start.
    #[test]
    fn a_module_larger_than_the_image_is_not_looked_for() {
        let page = Page::new(40, 40, 1);
        let guess = Point { x: 18, y: 18 };
        let looked_at = |module: u64| {
            let mut search = Search::of(Bitmap::new(40, &page.black), Ends::NEVER);
            let none = search.alignment_pattern(guess, module, |_, at| Some(at));
            assert_eq!(none, None);
            search.work.done
        };
        assert_eq!(looked_at(2 * 40 * 40 + 2), 0);
        assert!(looked_at(2 * 40 * 40) > 0);
    }

    /// Codes side by side that verify neither way round, each found by its
    /// own three patterns: they count for what settling and reading them
    /// takes, more than the search may.
    #[test]
    fn a_page_of_grids_that_do_not_read_ends_at_the_bound() {
        let mut page = Page::new(144, 149, 1);
        for code in 0..25 {
            page.modules((4 + 28 * (code % 5), 4 + 29 * (code / 5)), 1, &refused());
        }
        let mut search = Search::of(Bitmap::new(page.width, &page.black), Ends::NEVER);
        let stones = search.finder_patterns();
        assert_eq!(stones.len(), 3 * 25);
        let groups = search.groups(&stones);
        // one more grid past the bound
        let Work { done, most, .. } = search.work;
        assert!(done > most, "{done} of {most} for {} grids", groups.len());
        assert!(done < most + most / 8, "{done} of {most}");
        assert!((12..25).contains(&groups.len()), "{} grids", groups.len());
        let pass = qr_grid_engine::read(Bitmap::new(page.width, &page.black));
        assert_eq!(pass.found.len(), 0);
    }

    /// What reading a grid may take, counted in the multiplications its
    /// correction makes: three for each point it is charged, whatever its
    /// version and its level, both ways round corrected to the end.
    #[test]
    fn the_work_of_a_grid_is_never_more_than_its_charge() {
        use crate::report::EcLevel::{H, L, M, Q};
        for version in 1..=40 {
            for ec in [L, M, Q, H] {
                let grid = qr_grid_engine::tests::crowded(version, ec, |npar| npar / 2, 0);
                let (one_way, read) = qr_grid_engine::tests::multiplications(&grid);
                assert!(read, "{version}-{ec:?}: every block corrects");
                let charged = reading(grid.size(), 0);
                assert!(
                    2 * one_way <= 3 * charged,
                    "{version}-{ec:?}: twice {one_way} for {charged} points"
                );
            }
        }
    }

    /// The same codes on a whole page: the scan ends soon after its budget.
    #[test]
    fn a_page_of_grids_ends_near_its_budget() {
        let (page, drawn) = refused_codes(1_448);
        assert_eq!(drawn, 734);
        let page = luma(&page);
        let scanner = crate::Scanner::builder()
            .profile(crate::ScanProfile::Full)
            .budget_ms(Some(2_000))
            .build();
        let input = crate::ImageInput::luma8(page.data(), page.width(), page.height());
        let started = std::time::Instant::now();
        let report = scanner.scan(input).unwrap();
        let took = started.elapsed();
        assert_eq!(report.detections.len(), 0);
        // the budget, then what a slow machine adds
        assert!(took.as_secs() < 8, "{took:?} on a budget of 2 s");
    }

    /// A page of 2,048 pixels a side with one finder pattern in its corner
    /// and, as far from it as each other, the smallest shapes a row takes for
    /// one: a stone in a ring open at the top, seven pixels by three.
    fn smallest_patterns() -> (Page, usize) {
        let mut page = Page::new(2_048, 2_048, 1);
        let mut draw = |left: usize, top: usize, shape: &[&[u8; 7]]| {
            for (y, row) in shape.iter().enumerate() {
                for (x, dark) in row.iter().enumerate() {
                    page.black[(top + y) * 2_048 + left + x] = *dark == b'#';
                }
            }
        };
        let (edge, ring, stone) = (b"#######", b"#     #", b"# ### #");
        draw(0, 0, &[edge, ring, stone, stone, stone, ring, edge]);
        let mut drawn = 1;
        for top in (8..2_044_usize).step_by(4) {
            for left in (8..2_040_usize).step_by(8) {
                // from the middle of the one in the corner to the middle of this one
                let (u, v) = (left as f64, top as f64 - 2.0);
                if (u < 0.2 * v && v > 1_600.0) || (v < 0.2 * u && u > 1_600.0) {
                    draw(left, top, &[stone, ring, edge]);
                    drawn += 1;
                }
            }
        }
        (page, drawn)
    }

    /// The pattern in the corner stands beside millions of pairs, all of them
    /// even: the most even are kept, and no more memory is taken.
    #[test]
    fn a_page_of_the_smallest_patterns_keeps_a_bounded_list_of_pairs() {
        let (page, drawn) = smallest_patterns();
        let mut search = Search::of(Bitmap::new(page.width, &page.black), Ends::NEVER);
        let stones = search.finder_patterns();
        assert_eq!(stones.len(), drawn);
        let before = search.work.done;
        let pairs = search.neighbors(&stones, 0, Look::Near, &[]);
        let looked_at = (search.work.done - before) / WORK_A_PAIR;
        assert!(looked_at > 10_000_000, "{looked_at} pairs");
        assert!(!search.work.is_past());
        assert!(
            (PAIRS_KEPT..=2 * PAIRS_KEPT).contains(&pairs.0.len()),
            "{} pairs held",
            pairs.0.len()
        );
        assert!(
            pairs.0.capacity() <= 2 * PAIRS_KEPT,
            "room for {} pairs",
            pairs.0.capacity()
        );
        assert_eq!(pairs.sorted().count(), PAIRS_KEPT);
    }

    /// The pairs kept are the most even ones, whatever their order, and all
    /// of them when they are few.
    #[test]
    fn the_most_even_pairs_are_kept() {
        let most = PAIRS_KEPT as u64;
        for shown in [1_000, most, 5 * most + 7] {
            let mut pairs = Pairs::default();
            for at in 0..shown {
                // each number below `shown` once, in no order
                let rank = (at * 1_000_003 % shown) as u32;
                pairs.push(f64::from(rank), rank, 0);
                assert!(pairs.0.len() <= 2 * PAIRS_KEPT);
            }
            let kept: Vec<usize> = pairs.sorted().map(|(one, _)| one).collect();
            assert_eq!(kept, (0..shown.min(most) as usize).collect::<Vec<_>>());
        }
    }

    /// A region flooded again and again keeps what is known of it, and the
    /// list of regions does not grow.
    #[test]
    fn a_region_flooded_again_takes_no_new_place() {
        let mut page = Page::new(20, 10, 1);
        for at in [22, 23, 42, 43, 44, 68] {
            page.black[at] = true;
        }
        let mut search = Search::of(Bitmap::new(page.width, &page.black), Ends::NEVER);
        let first = search.region(2, 1).unwrap();
        search.known_mut(first).unwrap().claimed = true;
        let other = search.region(8, 3).unwrap();
        for _ in 0..1_000 {
            let again = search.flood(3, 2, |_| {}).unwrap();
            let known = search.known(again).unwrap();
            assert_eq!((known.pixels, known.claimed), (5, true));
            assert_eq!(search.region(4, 2), Some(again));
        }
        assert_eq!(search.region(8, 3), Some(other));
        assert_eq!(search.known(other).unwrap().pixels, 1);
        assert_eq!(search.regions.len(), 3);
    }

    /// The work of a page is counted past what 32 bits hold, and stays past
    /// its bound however much is added.
    #[test]
    fn the_work_is_counted_in_64_bits_and_does_not_wrap() {
        let mut work = Work::of(2_048 * 2_048, Ends::NEVER);
        // the pairs of one pattern among 85,000 of the smallest ones
        work.add_pairs(17_000, 17_000);
        let counted: u64 = work.done;
        assert_eq!(counted, 4_624_000_000);
        assert!(counted > u64::from(u32::MAX));
        assert!(work.is_past());
        work.add_pairs(usize::MAX, usize::MAX);
        assert_eq!(work.done, u64::MAX);
        work.add(1);
        assert_eq!(work.done, u64::MAX);
        assert!(work.is_past());
        // no image asks for more than the count holds
        assert!(
            Work::of(usize::MAX, Ends::NEVER).most >= Work::of(2_048 * 2_048, Ends::NEVER).most
        );
    }

    /// The same code in the same rows, longer than the positions of a search
    /// may be: it is not looked for.
    #[test]
    fn an_image_longer_than_its_positions_may_be_is_not_searched() {
        let mut page = Page::new(50, 50, 3);
        page.code(1, [(4.0, 4.0), (46.0, 4.0), (46.0, 46.0), (4.0, 46.0)]);
        assert_eq!(ours(&page).len(), 1);
        let mut long = vec![false; 50 * (LONGEST + 1)];
        for (y, row) in page.black.chunks(50).enumerate() {
            long[y * (LONGEST + 1)..][..50].copy_from_slice(row);
        }
        let none = |_: &Grid| panic!("a grid in an image that is not searched");
        let left = find(Bitmap::new(LONGEST + 1, &long), Ends::NEVER, none);
        assert!(!left.bent(&[], none).cut);
    }

    /// A sheet of codes, as a page of labels is: far from the bound. Each
    /// code gives its grid; seven do not read, for a version 1 holds no
    /// alignment pattern, and its sides alone say where its fourth corner is.
    #[test]
    fn a_sheet_of_codes_does_not_meet_the_bound() {
        let mut page = Page::new(660, 660, 5);
        for code in 0..36 {
            let (x, y) = (f64::from(code % 6), f64::from(code / 6));
            let (left, top) = (25.0 + 104.0 * x, 25.0 + 104.0 * y);
            let corners = [(0.0, 0.0), (84.0, 1.0), (83.0, 85.0), (-1.0, 84.0)]
                .map(|(x, y): At| (left + x, top + y));
            page.code(1, corners);
        }
        let mut search = Search::of(Bitmap::new(page.width, &page.black), Ends::NEVER);
        let stones = search.finder_patterns();
        assert_eq!(stones.len(), 3 * 36);
        search.groups(&stones);
        let Work { done, most, .. } = search.work;
        assert!(done < most / 4, "{done}");
        assert_eq!(ours(&page).len(), 36);
        assert_eq!(texts(&ours(&page)).len(), 29);
    }

    fn sheet_of_361_codes() -> Page {
        let mut page = Page::new(1_735, 1_735, 5);
        for code in 0..361 {
            let cells = dark(&code_of(1, format!("label {code}").as_bytes()).into_colors());
            page.modules((53 + 87 * (code % 19), 53 + 87 * (code / 19)), 3, &cells);
        }
        page
    }

    /// A sheet of 361 codes with eight modules between them: every code is
    /// read, and the grids are those of a search without a bound.
    #[test]
    fn a_sheet_of_361_codes_does_not_meet_the_bound() {
        let page = sheet_of_361_codes();
        let mut search = Search::of(Bitmap::new(page.width, &page.black), Ends::NEVER);
        let stones = search.finder_patterns();
        assert_eq!(stones.len(), 3 * 361);
        let bounded = search.groups(&stones);
        let Work { done, most, .. } = search.work;
        assert!(done < most, "{done} of {most}");
        assert_eq!(done / (1_735 * 1_735), 104);
        let mut search = Search::of(Bitmap::new(page.width, &page.black), Ends::NEVER);
        search.work.most = u64::MAX;
        let stones = search.finder_patterns();
        let centers = |groups: Vec<[Stone; 3]>| -> Vec<[Point; 3]> {
            let center = |stone: Stone| stone.center;
            groups.into_iter().map(|group| group.map(center)).collect()
        };
        assert_eq!(centers(bounded), centers(search.groups(&stones)));
        assert_eq!(texts(&ours(&page)).len(), 361);
    }

    /// A code of `version`, `scale` pixels a module, alone on its page.
    fn alone(version: i16, scale: usize) -> Page {
        let cells = dark(&code_of(version, b"alone on its page").into_colors());
        let side = (cells.len().isqrt() + 8) * scale;
        let mut page = Page::new(side, side, 1);
        page.modules((4 * scale, 4 * scale), scale, &cells);
        page
    }

    /// The ground is black around the left half of a code: one of its patterns is
    /// whole and two are light rings. The whole one is left for the looks that
    /// follow, and no light ring, whether the code reads or not.
    #[test]
    fn a_light_ring_is_left_to_no_other_look() {
        let mut page = alone(2, 4);
        let (width, code) = (page.width, 16..page.width - 16);
        for (at, black) in page.black.iter_mut().enumerate() {
            let (x, y) = (at % width, at / width);
            *black |= x < width / 2 && !(code.contains(&x) && code.contains(&y));
        }
        let luma: Vec<u8> = page
            .black
            .iter()
            .map(|&black| 255 * u8::from(!black))
            .collect();
        for reads in [false, true] {
            let image = Bitmap::new(width, &page.black).with(&luma);
            let mut shown = Vec::new();
            let left = find(image, Ends::NEVER, |grid| {
                shown.push(grid.open);
                reads
            });
            assert_eq!(shown, [true], "{reads}");
            let mut whole = left.stones.iter().map(|stone| stone.center.x > 70);
            assert_eq!((whole.next(), whole.next()), (Some(true), None), "{reads}");
        }
    }

    /// The count of a search, to the unit. A line that no longer counts what
    /// it looks at changes nothing else a test could see: the bound and the
    /// clock would only come later than they should.
    #[test]
    fn the_work_of_a_search_is_counted_to_the_unit() {
        let mut patterns = Page::new(120, 120, 1);
        for at in 0..25 {
            let (left, top) = (f64::from(3 + 23 * (at % 5)), f64::from(3 + 23 * (at / 5)));
            let (right, bottom) = (left + 18.0, top + 18.0);
            patterns.finder([(left, top), (right, top), (right, bottom), (left, bottom)]);
        }
        // a code, a pattern under one of its own, and one in line with that:
        // the second look leaves out the pattern that the code took
        let mut beside = Page::new(216, 162, 1);
        beside.modules((12, 12), 3, &dark(&code_of(2, b"taken").into_colors()));
        for (x, y) in [(21.5, 45.0), (63.0, 45.0)] {
            let (left, top) = (3.0 * (x - 0.5), 3.0 * (y - 0.5));
            let (right, bottom) = (left + 27.0, top + 27.0);
            beside.finder([(left, top), (right, top), (right, bottom), (left, bottom)]);
        }
        let pages = [patterns, alone(1, 3), alone(7, 3), beside];
        let counts = pages.map(|page| searched(&page, Ends::NEVER));
        let expected = [67_822, 290_690, 740_174, 456_570];
        assert_eq!(counts, expected.map(|done| (done, false)));
    }

    /// Two codes cannot hold one alignment pattern: here three patterns, and
    /// three more turned half a turn around the pattern that both would take.
    #[test]
    fn an_alignment_pattern_belongs_to_one_grid() {
        const SCALE: usize = 3;
        let cells = dark(&code_of(2, b"shared").into_colors());
        // what stands alone in a code of version 2: its corners, its timing
        // patterns and its alignment pattern
        let stands = |x: usize, y: usize| {
            let corner = |x: usize, y: usize| x < 8 && y < 8;
            let timing = (x == 6 && y < 18) || (y == 6 && x < 18);
            let aligned = x.abs_diff(18) < 3 && y.abs_diff(18) < 3;
            corner(x, y) || corner(24 - x, y) || corner(x, 24 - y) || timing || aligned
        };
        let one = |turned: bool| {
            let mut page = Page::new(45 * SCALE, 45 * SCALE, 1);
            for (at, black) in page.black.iter_mut().enumerate() {
                let (x, y) = (at % (45 * SCALE) / SCALE, at / (45 * SCALE) / SCALE);
                // half a turn around the middle of the page is one around
                // the module 18, 18 of the code
                let (x, y) = if turned { (44 - x, 44 - y) } else { (x, y) };
                let (x, y) = (x.wrapping_sub(4), y.wrapping_sub(4));
                *black = x < 25 && y < 25 && stands(x, y) && cells[y * 25 + x];
            }
            page
        };
        let (first, second) = (one(false), one(true));
        let mut both = first.clone();
        for (black, &other) in both.black.iter_mut().zip(&second.black) {
            *black |= other;
        }
        for (page, patterns) in [(&first, 3), (&second, 3), (&both, 6)] {
            let mut search = Search::of(Bitmap::new(page.width, &page.black), Ends::NEVER);
            let stones = search.finder_patterns();
            assert_eq!(stones.len(), patterns);
            assert_eq!(search.groups(&stones).len(), patterns / 3);
            let sizes: Vec<usize> = ours(page).into_iter().map(|held| held.0).collect();
            assert_eq!(sizes, [25], "{patterns} patterns");
        }
    }

    /// The page as a cloth with waves `high` pixels high shows it.
    fn waved(page: &Page, high: f64) -> Page {
        let mut bent = Page::new(page.width, page.height, 1);
        let wave = |at: usize| high * (at as f64 / 500.0 * std::f64::consts::TAU).sin();
        for (at, black) in bent.black.iter_mut().enumerate() {
            let (x, y) = (at % page.width, at / page.width);
            let from = (x as f64 + wave(y), y as f64 + wave(x));
            let within = |at: f64, length: usize| (0.0..length as f64).contains(&at);
            *black = within(from.0, page.width)
                && within(from.1, page.height)
                && page.black[from.1 as usize * page.width + from.0 as usize];
        }
        bent
    }

    /// All the patterns of a page as if no flat grid had taken one, with the
    /// work an image leaves at the most.
    fn left_of(page: &Page) -> Left<'_> {
        let image = Bitmap::new(page.width, &page.black);
        Left {
            image,
            work: Work::of(page.black.len(), Ends::NEVER),
            late: false,
            unread: Vec::new(),
            stones: Search::of(image, Ends::NEVER).finder_patterns(),
        }
    }

    /// The grids of these patterns: where the timing patterns of each lead.
    fn ours_led(page: &Page) -> Vec<Held> {
        let mut left = left_of(page);
        let mut held = Vec::new();
        left.led(|grid| {
            let bounds = grid.bounds.map(|at| (at.x, at.y));
            held.push((grid.modules.size(), bounds, grid.modules.clone()));
            matches!(
                qr_grid_engine::decide(&grid.modules),
                qr_grid_engine::Decision::Read { .. }
            )
        });
        assert!(!left.work.is_past(), "{} looked at", left.work.done);
        held
    }

    /// The timing patterns of a code end with it, so the patterns of a sheet
    /// of labels lead to those of their own code and never to the next one's:
    /// with no flat grid to take any of them, every label gives one grid,
    /// which reads, and none lies across two. The same on a sheet that bends.
    #[test]
    fn the_patterns_of_a_sheet_lead_to_those_of_their_own_code() {
        let sheet = sheet_of_361_codes();
        for (name, page) in [("flat", waved(&sheet, 0.0)), ("bent", waved(&sheet, 12.0))] {
            let held = ours_led(&page);
            assert_eq!(held.len(), 361, "{name}");
            let mut labels = texts(&held);
            labels.dedup();
            assert_eq!(labels.len(), 361, "{name}");
        }
    }

    /// Nor does the look for bent codes cost a sheet one of its labels: all
    /// that read without it read with it, and no read is of two labels. Some
    /// labels of a bent sheet stay unread: a flat grid lies across two of
    /// them, and what it took is not looked at again.
    #[test]
    fn a_sheet_loses_no_code_to_a_bent_one() {
        let sheet = sheet_of_361_codes();
        for (high, flat_ones, all_of_them) in [(0.0, 361, 361), (6.0, 135, 317), (12.0, 60, 275)] {
            let page = waved(&sheet, high);
            let image = Bitmap::new(page.width, &page.black);
            let texts = |pass: qr_grid_engine::Pass| -> BTreeSet<Vec<u8>> {
                pass.found.into_iter().map(|read| read.raw).collect()
            };
            let flat = texts(qr_grid_engine::read_flat(image, Ends::NEVER).0);
            let all = texts(qr_grid_engine::read(image));
            assert!(flat.is_subset(&all), "{high} pixels high");
            assert!(all.iter().all(|text| text.starts_with(b"label ")));
            assert_eq!((flat.len(), all.len()), (flat_ones, all_of_them), "{high}");
        }
    }

    /// What a page takes with its bent codes looked for, and its image's
    /// pixels.
    fn bent_work(page: &Page) -> (u64, u64) {
        let mut left = left_of(page);
        left.work.leave(WORK_A_BENT_PIXEL * page.black.len() as u64);
        left.led(|_| false);
        (left.work.done, page.black.len() as u64)
    }

    /// Pages where every pattern leads to others, or to none after a long
    /// way: their share of the work ends the look. Counted, not timed.
    #[test]
    fn the_look_for_bent_codes_ends_at_its_share() {
        let sheet = |high| waved(&sheet_of_361_codes(), high);
        for (name, page) in [
            ("patterns", page_of_patterns()),
            ("codes that do not read", refused_codes(720).0),
            ("a sheet", sheet(0.0)),
            ("a bent sheet", sheet(12.0)),
        ] {
            let (done, pixels) = bent_work(&page);
            let most = WORK_A_BENT_PIXEL * pixels;
            // the last part looked at may pass it
            assert!(done < most + 2 * pixels, "{name}: {done} of {most}");
        }
    }

    /// So a page that took its whole share leaves nothing to look at again,
    /// for all the patterns it still shows.
    #[test]
    fn a_page_that_took_its_share_is_not_looked_at_again() {
        let page = page_of_patterns();
        let image = Bitmap::new(page.width, &page.black);
        let (_, left) = qr_grid_engine::read_flat(image, Ends::NEVER);
        let (_, rest) = qr_grid_engine::read_bent(left, &[]);
        assert_eq!((rest.cut, rest.work()), (false, 0));
        assert!(!rest.patterns.is_empty());
        let only = super::super::FormatFilter::Only(crate::report::Symbology::QrCode);
        let pass = super::super::decode_narrowed(&luma(&page), only, Ends::NEVER, |_| None);
        assert!(!pass.cut && pass.unread.is_none());
    }

    /// A second look at a page takes what the look for bent codes left of its
    /// share, and no more, whatever the page holds.
    #[test]
    fn a_second_look_keeps_to_the_same_share() {
        for (name, page) in [
            ("patterns", page_of_patterns()),
            ("codes that do not read", refused_codes(720).0),
            ("a sheet", sheet_of_361_codes()),
        ] {
            let image = Bitmap::new(page.width, &page.black);
            let mut left = left_of(&page);
            let pixels = page.black.len() as u64;
            // the search and the reading of the flat grids took this much
            left.work.add(3 * pixels);
            let first = left.bent(&[], |_| false);
            let second = find_again(image, Ends::NEVER, first.work(), &[], |_| false);
            let done = first.done + second.done;
            let most = (3 + WORK_A_BENT_PIXEL) * pixels;
            // the last part looked at may pass it, each time
            assert!(done < most + 4 * pixels, "{name}: {done} of {most}");
        }
    }

    /// What a grid counts for is what was measured, in points and rows.
    #[test]
    fn a_grid_counts_for_its_settling_and_its_reading() {
        for (size, points) in [
            (21, 137_781),
            (45, 336_798),
            (97, 540_189),
            (177, 1_258_254),
        ] {
            assert_eq!(settling(size), points);
        }
        assert_eq!(reading(21, 0), 4_410);
        assert_eq!(reading(177, 0), 313_290);
        assert_eq!(reading(21, 2_048), 4_410 + 6_144);
        assert_eq!(charge(21, 2_048), 2 * (137_781 + 4_410 + 6_144));
        assert_eq!(charge(177, 2_048), 2 * (1_258_254 + 313_290 + 6_144));
        // no image has so many rows; the count holds them all the same,
        // three points a row, or the most it can
        let rows = usize::MAX as u64;
        assert!(charge(177, usize::MAX) >= rows.saturating_mul(6));
    }

    /// The texts of the grids that read.
    fn texts<'g>(grids: impl IntoIterator<Item = &'g Held>) -> Vec<Vec<u8>> {
        let mut texts: Vec<_> = grids
            .into_iter()
            .filter_map(|(_, _, modules)| match qr_grid_engine::decide(modules) {
                qr_grid_engine::Decision::Read { parsed, .. } => Some(parsed.bytes),
                _ => None,
            })
            .collect();
        texts.sort();
        texts
    }

    /// Three squares of seven modules, each of its own size, turn and bend,
    /// anywhere on the page.
    fn three_squares(page: &mut Page) -> [[At; 4]; 3] {
        let sides = (page.width as f64, page.height as f64);
        let largest = (sides.0.min(sides.1) / 3.0).min(60.0);
        std::array::from_fn(|_| {
            let side = page.between(7.0, largest);
            let center = (page.between(0.0, sides.0), page.between(0.0, sides.1));
            let inside = |at: f64, length: f64| at.clamp(0.7 * side, length - 0.7 * side);
            let center = (inside(center.0, sides.0), inside(center.1, sides.1));
            let (turn, bend) = (page.between(0.0, 360.0), page.between(0.0, 0.15));
            square(page, center, side, turn, bend)
        })
    }

    /// A page nobody drew a whole code on, of one of four kinds in turn:
    /// noise, one pixel in two to one in forty; stripes one to seven pixels
    /// wide, at several slopes; three finder patterns anywhere, with a broken
    /// timing pattern from the first to each of the others; and the patterns
    /// of a code at their places on a square bent far, with noise for its
    /// modules and its timing patterns broken here and there.
    fn random_page(seed: u64) -> Page {
        let sides = (40 + seed * 37 % 300, 40 + seed * 53 % 260);
        let mut page = Page::new(sides.0 as usize, sides.1 as usize, seed);
        match seed % 4 {
            0 => page.noise([2, 3, 5, 10, 40][seed as usize / 4 % 5]),
            1 => {
                let (wide, slope) = (1 + page.next() % 7, page.next() % 4);
                for (at, black) in page.black.iter_mut().enumerate() {
                    let (x, y) = (at as u64 % sides.0, at as u64 / sides.0);
                    *black = ((x * slope + y * (3 - slope)) / wide).is_multiple_of(2);
                }
                if page.next().is_multiple_of(2) {
                    page.noise(200);
                }
            }
            2 => {
                let squares = three_squares(&mut page);
                for other in [1, 2] {
                    // along the row or the column between the two patterns
                    let [_, from, below, _] = squares[0];
                    let [to, _, _, under] = squares[other];
                    let (cells, broken) = (2 + page.next() % 40, page.next());
                    page.paint([from, to, under, below], |u, v| {
                        let cell = (u * cells as f64) as u64;
                        v > 0.8 && cell.is_multiple_of(2) != (broken >> cell).is_multiple_of(4)
                    });
                }
                for corners in squares {
                    // seven modules of the nine a drawn pattern takes
                    let middle = |on: fn(At) -> f64| corners.map(on).into_iter().sum::<f64>() / 4.0;
                    let (x, y) = (middle(|at| at.0), middle(|at| at.1));
                    let out = |at: At| (x + (at.0 - x) * 9.0 / 7.0, y + (at.1 - y) * 9.0 / 7.0);
                    page.finder(corners.map(out));
                }
            }
            _ => {
                let size = 17 + 4 * (1 + page.next() as usize % 8);
                let cells: Vec<bool> = (0..size * size)
                    .map(|at| {
                        let (x, y) = (at % size, at / size);
                        let grain = page.next();
                        let near = |at: usize| at.min(size - 1 - at);
                        if near(x) < 8 && near(y) < 8 && (x < 8 || y < 8) {
                            let ring = |at: usize| near(at).abs_diff(3);
                            let from = ring(x).max(ring(y));
                            from < 2 || from == 3
                        } else if x == 6 || y == 6 {
                            (x + y).is_multiple_of(2) != grain.is_multiple_of(6)
                        } else {
                            grain.is_multiple_of(2)
                        }
                    })
                    .collect();
                let across = size as f64 * page.between(1.5, 7.0);
                let (turn, bend) = (page.between(0.0, 360.0), page.between(0.0, 0.3));
                let center = (page.width as f64 / 2.0, page.height as f64 / 2.0);
                let corners = square(&mut page, center, across, turn, bend);
                page.paint(corners, |u, v| {
                    let (x, y) = ((u * size as f64) as usize, (v * size as f64) as usize);
                    cells[y.min(size - 1) * size + x.min(size - 1)]
                });
            }
        }
        page
    }

    /// Three finder patterns said to be on a page, whatever it holds there.
    fn said_patterns(page: &mut Page) -> Vec<Stone> {
        let squares = three_squares(page);
        let patterns = squares.iter().filter_map(|corners| {
            let corners = corners.map(|(x, y)| Point {
                x: x.clamp(0.0, page.width as f64 - 1.0) as i32,
                y: y.clamp(0.0, page.height as f64 - 1.0) as i32,
            });
            let place = super::Perspective::onto(&corners, 7.0)?;
            Some(Stone {
                corners,
                center: place.map(3.5, 3.5)?,
                place,
            })
        });
        patterns.collect()
    }

    #[test]
    #[cfg(feature = "engine-rxing")]
    fn a_pattern_gives_its_middle_and_a_seventh_of_its_mean_side() {
        // sides of 35, 52 and 39 pixels, and the one that closes the shape
        let corners = [(100, 100), (128, 121), (108, 169), (72, 154)];
        let corners = corners.map(|(x, y)| Point { x, y });
        let stone = Stone {
            corners,
            center: Point { x: 103, y: 137 },
            place: super::Perspective::onto(&corners, 7.0).unwrap(),
        };
        let (middle, module) = stone.measured();
        assert_eq!((middle.x, middle.y), (103.0, 137.0));
        let last = 28.0_f32.hypot(54.0);
        assert!(
            (module - (35.0 + 52.0 + 39.0 + last) / 28.0).abs() < 1e-4,
            "{module}"
        );
    }

    /// A module far from the eye takes fewer pixels than a near one: as many as
    /// the shape its three corners make on the image.
    #[test]
    #[cfg(feature = "engine-rxing")]
    fn a_module_takes_the_pixels_its_corners_hold_between_them() {
        let corners = [(100, 100), (700, 220), (560, 500), (140, 640)];
        let corners = corners.map(|(x, y)| Point { x, y });
        let place = super::Perspective::onto(&corners, 7.0).unwrap();
        let mut sizes = Vec::new();
        for (u, v) in [(0.5, 0.5), (3.5, 3.5), (5.5, 0.5), (0.5, 5.5)] {
            let at = |u, v| place.map(u, v).map(|at| (f64::from(at.x), f64::from(at.y)));
            let (here, along, down) = (
                at(u, v).unwrap(),
                at(u + 1.0, v).unwrap(),
                at(u, v + 1.0).unwrap(),
            );
            let held = (along.0 - here.0) * (down.1 - here.1);
            let held = (held - (along.1 - here.1) * (down.0 - here.0)).abs();
            let said = place.pixels(u, v).unwrap() as f64;
            // the corners stand on whole pixels
            assert!(
                (said - held).abs() < 0.06 * held,
                "({u}, {v}): {said} {held}"
            );
            sizes.push(said);
        }
        assert!(sizes[0] > 1.5 * sizes[1], "{sizes:?}");
    }

    /// Both looks for bent codes go over any page to their end: the walks of
    /// the grids that do not read, and the timing patterns of the finder
    /// patterns no grid took. First as a reader goes over the page, then each
    /// look by itself on patterns said to be there, for sizes that are not
    /// theirs, so that noise and stripes are walked too. These tests are built
    /// with overflow checks. Nothing is read of a page without a code.
    #[test]
    fn random_pages_go_through_both_looks() {
        let mut reached = [[0; 4]; 4];
        for seed in FIRST_RANDOM_PAGE..FIRST_RANDOM_PAGE + RANDOM_PAGES {
            let mut page = random_page(seed);
            let count = &mut reached[seed as usize % 4];
            let mut counted = |at: usize| {
                count[at] += FOLLOWED.replace(0);
                count[at + 1] += LED.replace(0);
            };
            FOLLOWED.set(0);
            LED.set(0);
            let pass = qr_grid_engine::read(Bitmap::new(page.width, &page.black));
            assert!(pass.found.is_empty(), "page {seed}");
            counted(0);
            let said = said_patterns(&mut page);
            let mut left = left_of(&page);
            left.stones.extend(&said);
            left.led(|_| false);
            if let [one, two, three] = said[..] {
                let size = [21, 25, 57, 177][seed as usize / 4 % 4];
                let mut left = left_of(&page);
                // the largest codes never stand far enough apart on a page
                // this small: they are walked all the same
                if size > FOLLOWED_SMALL {
                    let corners = [two, three, one].map(|stone| stone.corners);
                    let _ = Surface::followed(left.image, corners, size, &mut left.work);
                } else {
                    let _ = left.followed(&[one, two, three], size);
                }
            }
            counted(2);
        }
        // as a reader goes, then by themselves: walks and timing patterns
        let least = [
            [0, 0, 100, 300],
            [0, 0, 100, 300],
            [0, 70, 100, 300],
            [10, 20, 100, 300],
        ];
        for (kind, (reached, least)) in reached.iter().zip(&least).enumerate() {
            let enough = reached.iter().zip(least).all(|(got, least)| got >= least);
            assert!(enough, "kind {kind}: {reached:?}");
        }
    }

    /// A large grid whose modules take less than three pixels both ways is not
    /// walked: it costs a step a module. A small one is, and so is a large one
    /// seen from the side. Counted, not timed.
    #[test]
    fn a_large_grid_of_tiny_modules_is_not_walked() {
        let page = Page::new(600, 600, 1);
        for (size, along, down, walks) in [
            (57, 1.5, 1.5, 1),
            (61, 2.9, 2.9, 0),
            (61, 3.0, 3.0, 1),
            (177, 2.9, 2.9, 0),
            (177, 1.5, 3.1, 1),
            (177, 3.1, 1.5, 1),
        ] {
            let stone = |column: usize, row: usize| {
                let corners = [(0, 0), (7, 0), (7, 7), (0, 7)].map(|(x, y)| Point {
                    x: (10.0 + (column + x) as f64 * along) as i32,
                    y: (10.0 + (row + y) as f64 * down) as i32,
                });
                let place = super::Perspective::onto(&corners, 7.0).unwrap();
                Stone {
                    corners,
                    center: place.map(3.5, 3.5).unwrap(),
                    place,
                }
            };
            let group = [stone(0, size - 7), stone(0, 0), stone(size - 7, 0)];
            FOLLOWED.set(0);
            let _ = left_of(&page).followed(&group, size);
            assert_eq!(FOLLOWED.get(), walks, "{size} modules, {along} by {down}");
        }
    }

    /// Codes turned and bent as a photograph holds them, none to three on a
    /// page, some of the pages with noise on them: the page of `seed`, and the
    /// text of each code.
    fn photographed(seed: u64) -> (Page, Vec<Vec<u8>>) {
        let mut page = Page::new(420, 380, seed);
        let codes = seed as usize % 4;
        let mut held = Vec::new();
        for k in 0..codes {
            let version = 1 + (page.next() % if codes == 1 { 14 } else { 6 }) as i16;
            let modules = f64::from(17 + 4 * version);
            let most = if codes == 1 { 300.0 } else { 150.0 };
            let side = (modules * page.between(2.2, 6.0)).min(most);
            let center = if codes == 1 {
                (210.0, 190.0)
            } else {
                (
                    110.0 + 200.0 * (k % 2) as f64,
                    100.0 + 180.0 * (k / 2) as f64,
                )
            };
            let turn = page.between(0.0, 360.0);
            let bend = page.between(0.0, 0.08);
            let corners = square(&mut page, center, side, turn, bend);
            held.push(page.code(version, corners).into_bytes());
        }
        if seed.is_multiple_of(3) {
            page.noise(400);
        }
        if codes == 0 {
            page = bent_patterns(seed, 0.04 * (seed % 5) as f64);
        }
        (page, held)
    }

    /// Every code of the first 400 of these pages that a grid of rqrr read is
    /// read, and no text is read that was not drawn.
    #[test]
    fn the_codes_rqrr_reads_are_read() {
        let (mut drawn, mut read, mut by_rqrr) = ([0_usize; 4], [0_usize; 4], [0_usize; 4]);
        let record = qr_record::reads_on_the_pages();
        assert_eq!(record.len(), 400);
        for (seed, read_there) in (1..).zip(record) {
            let (page, held) = photographed(seed);
            let codes = held.len();
            let ours = texts(&ours(&page));
            let rqrrs: Vec<_> = (0..codes)
                .filter(|code| read_there >> code & 1 == 1)
                .map(|code| &held[code])
                .collect();
            let lost: Vec<_> = rqrrs.iter().filter(|text| !ours.contains(text)).collect();
            assert!(lost.is_empty(), "page {seed}: {lost:?}");
            let added: Vec<_> = ours.iter().filter(|text| !held.contains(text)).collect();
            assert!(added.is_empty(), "page {seed}: {added:?}");
            drawn[codes] += held.len();
            read[codes] += ours.len();
            by_rqrr[codes] += rqrrs.len();
        }
        assert_eq!(
            (drawn, read, by_rqrr),
            ([0, 100, 200, 300], [0, 76, 161, 244], [0, 52, 131, 207])
        );
    }

    /// A code of each version, six pixels a module, on the copy of 512 pixels
    /// a side a scan looks at first: from version 16 on a module takes less
    /// than six pixels there, under three in a version 40.
    #[test]
    fn a_code_of_every_version_reads_on_the_smaller_copy() {
        let lost: Vec<i16> = (2..=40)
            .filter(|&version| {
                let text = format!("version {version}");
                let version = qrcode::Version::Normal(version);
                let code =
                    qrcode::QrCode::with_version(&text, version, qrcode::EcLevel::H).unwrap();
                let side = (code.width() + 8) * 6;
                let mut page = Page::new(side, side, 1);
                page.modules((24, 24), 6, &dark(&code.into_colors()));
                let small = crate::transform::downscale_to(&luma(&page), 512);
                let found = qr_grid_engine::decode(&small).found;
                found.len() != 1 || found[0].raw != text.as_bytes()
            })
            .collect();
        assert_eq!(lost, [0_i16; 0]);
    }

    /// Codes from version 7 on, turned and bent, four pixels a module: 135 of
    /// 136 are read. The last holds a grid laid on patterns that are not its
    /// own.
    #[test]
    fn large_codes_read_turned_and_bent() {
        let mut lost = Vec::new();
        for version in 7..=40_i16 {
            for (seed, turn) in [(1, 0.0), (2, 17.0), (3, 128.0), (4, 251.0)] {
                let side = f64::from(17 + 4 * version) * 4.0;
                let width = (side * 1.6) as usize;
                let mut page = Page::new(width, width, seed);
                let center = (width as f64 / 2.0, width as f64 / 2.0);
                let corners = square(&mut page, center, side, turn, 0.04);
                let text = page.code(version, corners).into_bytes();
                if texts(&ours(&page)) != [text] {
                    lost.push((version, turn));
                }
            }
        }
        assert_eq!(lost, [(24, 0.0)]);
    }

    /// Following the modules of a grid spends what the search has left and no
    /// more: wherever that ends, the walk ends there, with no grid. Counted
    /// in pixels looked at: the same on every machine.
    #[test]
    fn a_grid_is_followed_within_the_work_left() {
        let mut page = Page::new(190, 190, 1);
        page.modules((11, 11), 8, &refused());
        let mut search = Search::of(Bitmap::new(page.width, &page.black), Ends::NEVER);
        let stones = search.finder_patterns();
        let groups = search.groups(&stones);
        assert_eq!(groups.len(), 1);
        let mut left = left_of(&page);
        assert!(left.followed(&groups[0], 21).is_some());
        let whole = left.work.done;
        let pixels = 190 * 190;
        assert!((pixels..12 * pixels).contains(&whole), "{whole}");
        // the last thing counted may pass the bound: the edges of the part
        // looked at, or those of one module
        for most in [
            0,
            1,
            pixels / 2,
            pixels,
            2 * pixels,
            whole / 2,
            whole / 10 * 9,
        ] {
            left.work = Work::of(0, Ends::NEVER);
            left.work.most = most;
            assert!(left.followed(&groups[0], 21).is_none(), "{most} left");
            let done = left.work.done;
            assert!(done <= most + pixels, "{done} with {most} left");
        }
        left.work = Work::of(0, Ends::NEVER);
        left.work.most = whole;
        assert!(left.followed(&groups[0], 21).is_some());
    }

    /// A code that another reader read is not looked for again, whether a
    /// flat grid took its patterns or none did: not a pixel is looked at, and
    /// a bent code beside it is still found.
    #[test]
    fn a_code_read_otherwise_is_not_looked_for_again() {
        let corner = |x: f32, y: f32| crate::report::Point { x, y };
        let around = |x: f32, y: f32, side: f32| {
            let (right, below) = (x + side, y + side);
            [
                corner(x, y),
                corner(right, y),
                corner(right, below),
                corner(x, below),
            ]
        };
        // one whose grid does not read, and its patterns
        let mut page = Page::new(420, 210, 1);
        page.modules((21, 21), 8, &refused());
        page.modules((221, 21), 8, &refused());
        let image = Bitmap::new(page.width, &page.black);
        let looked = |read: &[[super::super::Point; 4]], flat: bool| {
            let mut left = if flat {
                find(image, Ends::NEVER, |_| false)
            } else {
                left_of(&page)
            };
            assert_eq!(
                (left.unread.len(), left.stones.len()),
                if flat { (2, 0) } else { (0, 6) }
            );
            // what is looked at is counted from here
            left.work = Work::of(image.black.len(), Ends::NEVER);
            let (mut shown, asked) = (Vec::new(), Cell::new(0_u32));
            let cancelled = || {
                asked.set(asked.get() + 1);
                false
            };
            left.work.ends = Ends {
                cancelled: &cancelled,
                ..Ends::NEVER
            };
            let rest = left.bent(read, |grid| {
                shown.push(grid.bounds[0].x / 210);
                false
            });
            assert!(!rest.cut);
            shown.dedup();
            (shown, asked.get())
        };
        let (one, other) = (around(21.0, 21.0, 168.0), around(221.0, 21.0, 168.0));
        for flat in [true, false] {
            assert_eq!(looked(&[], flat).0, [0, 1], "flat: {flat}");
            assert_eq!(looked(&[one], flat).0, [1], "flat: {flat}");
            assert_eq!(looked(&[other], flat).0, [0], "flat: {flat}");
            assert_eq!(looked(&[one, other], flat), (vec![], 0), "flat: {flat}");
        }
    }

    /// The patterns of a grid that did not read flat are given back when
    /// nothing read it bent, and are those of a code read when it did.
    #[test]
    fn the_patterns_of_a_code_read_bent_are_not_given_back() {
        let mut page = Page::new(210, 210, 1);
        page.modules((21, 21), 8, &refused());
        let image = Bitmap::new(page.width, &page.black);
        for reads in [false, true] {
            let left = find(image, Ends::NEVER, |_| false);
            assert_eq!((left.unread.len(), left.stones.len()), (1, 0));
            let rest = left.bent(&[], |_| reads);
            let given_back = if reads { 0 } else { 3 };
            assert_eq!((rest.cut, rest.patterns.len()), (false, given_back));
        }
    }

    /// Whichever way round a reader gives the corners, and where it gives the
    /// middles of the finder patterns: a code beside this one is another.
    #[test]
    fn a_pattern_of_a_code_read_is_within_its_corners() {
        // a version 1 of ten pixels a module, its pattern three and a half in
        let quad = |from: f32, to: f32| {
            [(from, from), (to, from), (to, to), (from, to)]
                .map(|(x, y)| crate::report::Point { x, y })
        };
        let patterns = [(35, 35), (175, 35), (35, 175)].map(|(x, y)| Point { x, y });
        let (outline, middles) = (quad(0.0, 210.0), quad(35.0, 175.0));
        for code in [outline, middles] {
            let mirrored = [code[0], code[3], code[2], code[1]];
            for code in [code, mirrored] {
                assert!(patterns.iter().all(|&at| is_within(&code, at)));
                // past the four light modules that end each of the two codes
                assert!(!is_within(&code, Point { x: 285, y: 35 }));
                assert!(!is_within(&code, Point { x: 35, y: -75 }));
            }
        }
        // corners that hold nothing, or cross, hold no pattern
        assert!(!is_within(&quad(35.0, 35.0), patterns[0]));
        let [a, b, c, d] = outline;
        assert!(!is_within(&[a, c, b, d], Point { x: 105, y: 35 }));
        assert!(!is_within(
            &[
                a,
                b,
                c,
                crate::report::Point {
                    x: f32::NAN,
                    y: 0.0
                }
            ],
            patterns[0]
        ));
    }

    /// Whatever a grid holds and whichever way round it reads, a pass looks
    /// for each of its modules in the image once.
    #[test]
    fn a_grid_is_sampled_once() {
        let (version, level) = (qrcode::Version::Normal(3), qrcode::EcLevel::M);
        let text = |bits: &mut qrcode::bits::Bits| bits.push_byte_data(b"sampled once");
        for (name, page) in [
            (
                "read as sampled",
                test_symbols::from_segments(version, level, text),
            ),
            (
                "read transposed",
                test_symbols::from_segments_mirrored(version, level, text),
            ),
            (
                "read with an FNC1 mode",
                test_symbols::from_segments_mirrored(version, level, |bits| {
                    bits.push_fnc1_first_position()?;
                    text(bits)
                }),
            ),
            (
                "too damaged to read",
                test_symbols::from_corrupted_codewords(
                    version,
                    level,
                    b"",
                    &(0..40).collect::<Vec<_>>(),
                ),
            ),
        ] {
            let black = qr_grid_engine::binarize(&page);
            let image = Bitmap::new(page.width() as usize, &black).with(page.data());
            let mut search = Search::of(image, Ends::NEVER);
            MAPPED.set(0);
            let stones = search.finder_patterns();
            let groups = search.groups(&stones);
            assert_eq!(groups.len(), 1, "{name}");
            let fit = search.fit(&groups[0]).unwrap();
            search.settled(fit.place, fit.size, None);
            search.shown_open(&[], |_| false);
            // and the four corners
            let placed = MAPPED.replace(0) + 4;
            let pass = qr_grid_engine::decode(&page);
            assert_eq!(pass.found.len() + pass.rescue.len(), 1, "{name}");
            assert_eq!(MAPPED.get() - placed, fit.size * fit.size, "{name}");
        }
    }

    /// Of two grids on the same three patterns, the one whose alignment
    /// patterns lie better is taken, where the finder and the timing patterns
    /// say nothing between them or say the other.
    #[test]
    fn the_alignment_patterns_say_which_grid_lies_best() {
        for (seed, by_sides) in [(1_809, false), (3_237, true)] {
            let mut page = Page::new(400, 400, seed);
            let side = 49.0 * page.between(2.5, 4.0);
            let mut near = |x: f64, y: f64| {
                let mut off = || page.between(-side / 9.0, side / 9.0).max(-28.0);
                (30.0 + x * side + off(), 30.0 + y * side + off())
            };
            let corners = [
                near(0.0, 0.0),
                near(1.0, 0.0),
                near(1.0, 1.0),
                near(0.0, 1.0),
            ];
            page.code(8, corners);
            let mut search = Search::of(Bitmap::new(page.width, &page.black), Ends::NEVER);
            let stones = search.finder_patterns();
            let groups = search.groups(&stones);
            assert_eq!(groups.len(), 1, "{seed}");
            let three = Three::of(&groups[0]).unwrap();
            let sides = search.fit_by_sides(&three, 49).unwrap().place;
            let patterns = search.fit_by_patterns(&three, 49).unwrap().place;
            let (best, other) = if by_sides {
                (sides, patterns)
            } else {
                (patterns, sides)
            };
            let lies = |place, centers| search.fitness(place, 49, centers, None);
            assert!(lies(&best, &[]) <= lies(&other, &[]), "{seed}");
            assert!(lies(&best, &[6, 24, 42]) > lies(&other, &[6, 24, 42]));
            assert_eq!(search.fit(&groups[0]).unwrap().place.0, best.0, "{seed}");
        }
    }

    /// Two sizes answer to these three patterns, 69 and 61 modules a side: the
    /// alignment patterns of each are looked for where that size has them.
    #[test]
    fn each_size_is_judged_by_its_own_alignment_patterns() {
        let mut page = Page::new(400, 400, 29);
        let side = 65.0 * page.between(2.5, 4.0);
        let mut near = |x: f64, y: f64| {
            let mut off = || page.between(-side / 9.0, side / 9.0).max(-28.0);
            (30.0 + x * side + off(), 30.0 + y * side + off())
        };
        let corners = [
            near(0.0, 0.0),
            near(1.0, 0.0),
            near(1.0, 1.0),
            near(0.0, 1.0),
        ];
        page.code(12, corners);
        let mut search = Search::of(Bitmap::new(page.width, &page.black), Ends::NEVER);
        let stones = search.finder_patterns();
        let groups = search.groups(&stones);
        let three = Three::of(&groups[0]).unwrap();
        assert_eq!(search.sizes_between(&three), [69, 61]);
        assert_eq!(search.fit(&groups[0]).unwrap().size, 69);
    }

    /// Of two grids that lie as well, the first is kept: the one the sides
    /// give. The same image gives the same places in every version.
    #[test]
    fn of_two_grids_that_lie_as_well_the_first_is_kept() {
        let page = alone(7, 2);
        let mut search = Search::of(Bitmap::new(page.width, &page.black), Ends::NEVER);
        let stones = search.finder_patterns();
        let groups = search.groups(&stones);
        let three = Three::of(&groups[0]).unwrap();
        let sides = search.fit_by_sides(&three, 45).unwrap().place;
        let patterns = search.fit_by_patterns(&three, 45).unwrap().place;
        let lies = |place| search.fitness(place, 45, &[6, 22, 38], None);
        assert_eq!(lies(&sides), lies(&patterns));
        assert_ne!(sides.0, patterns.0);
        assert_eq!(search.fit(&groups[0]).unwrap().place.0, sides.0);
    }

    #[test]
    fn a_leg_walks_the_pixels_of_the_image_alone() {
        assert_eq!(steps_inside(-3, 1, 10, 20), Some(3..13));
        assert_eq!(steps_inside(-3, 1, 10, 3), None);
        assert_eq!(steps_inside(12, -1, 10, 20), Some(3..13));
        assert_eq!(steps_inside(12, -1, 10, 3), None);
        assert_eq!(steps_inside(4, 0, 10, 7), Some(0..7));
        assert_eq!(steps_inside(10, 0, 10, 7), None);
        assert_eq!(
            steps_inside(-9_730, 1, 758, 1_000_000_000),
            Some(9_730..10_488)
        );
        assert_eq!(LARGEST, 17 + 4 * 40);
    }
}
