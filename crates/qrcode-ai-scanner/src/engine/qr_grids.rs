//! Where a black and white image holds the grids of QR Codes: the search of
//! `rqrr` 0.11.0 (`detect.rs`, `identify/`, `geometry.rs`, `prepare.rs`;
//! quirc lineage), its work bounded by the image. Notices in
//! `THIRD-PARTY.md`.
//!
//! Three finder patterns, a timing pattern between them and, from version 2
//! on, an alignment pattern near the fourth corner make a grid. The deadline
//! of a scan is looked at between two attempts and never inside an engine:
//! what one image can cost here is the image's to bound.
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
//! 3. What the shapes tried cost is counted in pixels looked at, and the
//!    search ends past [`WORK_A_PIXEL`] for each pixel of the image, with
//!    the grids it has. The bound is a count and not a clock: the same
//!    image gives the same grids on every machine.
//! 4. The pairs of patterns tried beside another are the most even
//!    [`PAIRS_KEPT`]; rqrr lists them all, as many as the square of the
//!    patterns of the image.
//! 5. A perspective that sends a point to infinity gives no grid, and the
//!    other grids of the image are kept.
//!
//! The grids are otherwise rqrr's, in its order, to the last bit of their
//! perspective: the tests hold them against its own.

use std::collections::HashMap;

use rqrr::Point;

use crate::matrix::version_db::alignment_centers;

/// Pixels the search may look at for each pixel of the image while it tries
/// three finder patterns together (module doc). A photograph takes a few, a
/// sheet of 361 codes 174 at most. The bound is there for a page covered
/// with patterns that belong to no code: 2,048 pixels a side of them end in
/// two to three seconds.
const WORK_A_PIXEL: u64 = 256;

/// Pixels a pair of patterns beside a third counts for, before any is looked
/// at for it, and what the three tried together count for: as many as the
/// time each takes.
const WORK_A_PAIR: u64 = 16;
const WORK_A_TRY: u64 = 128;

/// The pairs kept to be tried beside one pattern: 2 MB at most while they are
/// chosen. The patterns of a sheet of 361 codes have 11,254 at most, and an
/// image evenly filled with patterns meets [`WORK_A_PIXEL`] before one of
/// them has as many as this. The limit is there for the memory of a page
/// where millions of pairs stand beside one pattern.
const PAIRS_KEPT: usize = 65_536;

/// The modules a side of the largest QR Code, a version 40.
const LARGEST: usize = 177;
/// How far from the first pixel a perspective may send a point, in pixels:
/// past it, the point is none.
const FAR: f64 = 1_048_576.0;
/// And the longest side of an image searched, in pixels: as many.
const LONGEST: usize = 1 << 20;

/// A black and white image, `true` where it is black.
#[derive(Clone, Copy)]
pub(super) struct Bitmap<'b> {
    width: usize,
    height: usize,
    black: &'b [bool],
}

impl<'b> Bitmap<'b> {
    /// The image of `width` pixels a row that `black` holds, row after row.
    pub(super) fn new(width: usize, black: &'b [bool]) -> Self {
        Self {
            width,
            height: black.len().checked_div(width).unwrap_or(0),
            black,
        }
    }

    /// Whether the pixel nearest to `point` in the image is black.
    fn nearest(&self, point: Point) -> bool {
        let held = |v: i32, length: usize| {
            usize::try_from(v).map_or(0, |v| v.min(length.saturating_sub(1)))
        };
        let at = held(point.y, self.height) * self.width + held(point.x, self.width);
        self.black.get(at).copied().unwrap_or(false)
    }

    /// Whether `point` lies in the image.
    fn holds(&self, point: Point) -> bool {
        let within = |v: i32, length: usize| usize::try_from(v).is_ok_and(|v| v < length);
        within(point.x, self.width) && within(point.y, self.height)
    }
}

/// A grid found in an image: what `rqrr` decodes.
pub(super) struct ImageGrid<'b> {
    image: Bitmap<'b>,
    size: usize,
    place: Perspective,
}

impl rqrr::BitGrid for ImageGrid<'_> {
    fn size(&self) -> usize {
        self.size
    }

    #[expect(clippy::cast_precision_loss, reason = "a module of 177 at most")]
    fn bit(&self, y: usize, x: usize) -> bool {
        self.place
            .map(x as f64 + 0.5, y as f64 + 0.5)
            .is_some_and(|point| self.image.nearest(point))
    }
}

/// The grids `image` holds, with their corners in it. None in an image whose
/// positions do not fit the 32 bits they are kept in, or with a side longer
/// than [`FAR`]: the products of three positions would not fit 64.
pub(super) fn find(image: Bitmap<'_>) -> Vec<rqrr::Grid<ImageGrid<'_>>> {
    if u32::try_from(image.black.len()).is_err() || image.width.max(image.height) > LONGEST {
        return Vec::new();
    }
    let mut search = Search::of(image);
    let stones = search.finder_patterns();
    let groups = search.groups(&stones);
    groups
        .into_iter()
        .filter_map(|group| search.grid(&group))
        .collect()
}

/// One of the three corner patterns of a grid, as far as its shape says.
#[derive(Debug, Clone, Copy)]
struct Stone {
    corners: [Point; 4],
    center: Point,
    /// Seven modules a side, from the first corner.
    place: Perspective,
}

/// Where three finder patterns put a grid.
struct Fit {
    size: usize,
    place: Perspective,
    /// The region of its alignment pattern.
    alignment: Option<u32>,
}

/// A region of black pixels that touch.
#[derive(Clone, Copy)]
struct Region {
    pixels: u32,
    /// A finder or an alignment pattern holds it.
    claimed: bool,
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
struct Work {
    done: u64,
    most: u64,
}

impl Work {
    /// The work an image of so many pixels may take.
    fn of(pixels: usize) -> Self {
        Self {
            done: 0,
            most: WORK_A_PIXEL.saturating_mul(pixels as u64),
        }
    }

    fn add(&mut self, pixels: u64) {
        self.done = self.done.saturating_add(pixels);
    }

    /// The pairs of `one` patterns with `other` ones.
    fn add_pairs(&mut self, one: usize, other: usize) {
        self.add(
            WORK_A_PAIR
                .saturating_mul(one as u64)
                .saturating_mul(other as u64),
        );
    }

    fn is_past(&self) -> bool {
        self.done > self.most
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
    work: Work,
}

impl<'b> Search<'b> {
    fn of(image: Bitmap<'b>) -> Self {
        let pixels = image.width * image.height;
        Self {
            image,
            of: vec![0; pixels],
            regions: Vec::new(),
            spare: None,
            ways: HashMap::new(),
            work: Work::of(pixels),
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
    /// light one and a dark stone.
    fn finder_patterns(&mut self) -> Vec<Stone> {
        let width = self.image.width;
        let mut stones = Vec::new();
        for (y, row) in self.image.black.chunks_exact(width.max(1)).enumerate() {
            let mut runs = Runs::from(row[0]);
            // a light pixel past the last one: a pattern may end the row
            for &black in row[1..].iter().chain([&false]) {
                if let Some(crossed) = runs.push(black) {
                    stones.extend(self.stone(&crossed, y));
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

    /// The threes of `stones` that fit a grid. Each pattern is tried with
    /// the pairs of others that stand along its two sides, the most even
    /// pair first, and one that fits a grid is not tried again.
    fn groups(&mut self, stones: &[Stone]) -> Vec<[Stone; 3]> {
        let mut used = vec![false; stones.len()];
        let mut groups = Vec::new();
        for middle in 0..stones.len() {
            if self.work.is_past() {
                break;
            }
            if used[middle] {
                continue;
            }
            self.work.add(stones.len() as u64);
            self.ways.clear();
            for (one, other) in self.neighbors(stones, middle).sorted() {
                if self.work.is_past() {
                    return groups;
                }
                if used[one] || used[other] {
                    continue;
                }
                self.work.add(WORK_A_TRY);
                let group = [stones[one], stones[middle], stones[other]];
                if let Some(fit) = self.fit(&group) {
                    groups.push(group);
                    self.work.add(settling(fit.size));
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
    fn neighbors(&mut self, stones: &[Stone], middle: usize) -> Pairs {
        let (mut down, mut along) = (Vec::new(), Vec::new());
        for (index, stone) in (0_u32..).zip(stones) {
            if index as usize == middle {
                continue;
            }
            let (u, v) = stones[middle].place.unmap(stone.center);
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

    /// The grid of `group`, whose alignment pattern no later grid takes.
    #[expect(clippy::cast_precision_loss, reason = "a grid of 177 modules at most")]
    fn grid(&mut self, group: &[Stone; 3]) -> Option<rqrr::Grid<ImageGrid<'b>>> {
        let fit = self.fit(group)?;
        if let Some(region) = fit.alignment {
            self.known_mut(region)?.claimed = true;
        }
        let place = self.settled(fit.place, fit.size);
        let far = fit.size as f64 + 1.0;
        let bounds = [
            place.map(0.0, 0.0)?,
            place.map(far, 0.0)?,
            place.map(far, far)?,
            place.map(0.0, far)?,
        ];
        Some(rqrr::Grid {
            grid: ImageGrid {
                image: self.image,
                size: fit.size,
                place,
            },
            bounds,
        })
    }

    /// Where the grid of three finder patterns lies, the second of them at
    /// its corner: its size from the timing patterns, its fourth corner from
    /// the alignment pattern or, in a version 1, from the sides.
    #[expect(clippy::cast_precision_loss, reason = "a grid of 177 modules at most")]
    fn fit(&mut self, group: &[Stone; 3]) -> Option<Fit> {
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
        let size = self.size_between(&below, &first, &beside)?;
        // no such grid; rqrr looks for its alignment pattern all the same
        if size > LARGEST {
            return None;
        }
        let mut corner = intersection(
            [below.corners[0], below.corners[1]],
            [beside.corners[0], beside.corners[3]],
        )?;
        let mut alignment = None;
        if size > 21 {
            let at = self.alignment_pattern(corner, &below, &beside)?;
            corner = at;
            // its corner farthest to the left of the line
            let mut least = across(line, from, at);
            let (x, y) = (usize::try_from(at.x).ok()?, usize::try_from(at.y).ok()?);
            alignment = self.flood(x, y, |run| {
                for x in [run.left, run.right] {
                    let end = Point { x, y: run.y };
                    let score = across(line, from, end);
                    if score < least {
                        (least, corner) = (score, end);
                    }
                }
            });
        }
        let corners = [
            first.corners[0],
            beside.corners[0],
            corner,
            below.corners[0],
        ];
        Some(Fit {
            size,
            place: Perspective::onto(&corners, (size - 7) as f64)?,
            alignment,
        })
    }

    /// The modules a side of the grid three patterns are the corners of: the
    /// size nearest to what the light changes count along its two timing
    /// patterns, the longer count of the two.
    fn size_between(&mut self, below: &Stone, first: &Stone, beside: &Stone) -> Option<usize> {
        let from = first.place.map(6.5, 6.5)?;
        let changes = self
            .changes(from, beside.place.map(0.5, 6.5)?)
            .max(self.changes(from, below.place.map(6.5, 0.5)?));
        (changes > 0).then(|| (changes + 13).saturating_sub(15) / 4 * 4 + 17)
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

    /// The alignment pattern nearest to `guess`, on a spiral out from it: the
    /// first black region of half to twice the pixels a module holds there.
    fn alignment_pattern(&mut self, guess: Point, below: &Stone, beside: &Stone) -> Option<Point> {
        let module = {
            let (u, v) = below.place.unmap(guess);
            let down = below.place.map(u, v + 1.0)?;
            let (u, v) = beside.place.unmap(guess);
            let along = beside.place.map(u + 1.0, v)?;
            let less = |a: i32, b: i32| i64::from(a) - i64::from(b);
            less(down.x, guess.x)
                .checked_mul(-less(along.y, guess.y))?
                .checked_add(less(down.y, guess.y).checked_mul(less(along.x, guess.x))?)?
                .unsigned_abs()
        };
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
                    if (module / 2..=module * 2).contains(&u64::from(known.pixels)) {
                        return Some(Point {
                            x: i32::try_from(at.0).ok()?,
                            y: i32::try_from(at.1).ok()?,
                        });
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
    fn settled(&self, mut place: Perspective, size: usize) -> Perspective {
        let centers = alignment_centers((size - 17) / 4);
        let mut best = self.fitness(&place, size, centers);
        let mut steps = place.0.map(|term| term * 0.02);
        for _ in 0..5 {
            for (term, step) in steps.iter().enumerate() {
                for by in [-step, *step] {
                    let old = place.0[term];
                    place.0[term] = old + by;
                    let found = self.fitness(&place, size, centers);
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

    /// How well the patterns of a grid of `size` modules lie at `place`.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap,
        reason = "a module of 177 at most"
    )]
    fn fitness(&self, place: &Perspective, size: usize, centers: &[usize]) -> i32 {
        let size = size as i32;
        let cell = |x, y| self.cell(place, x, y);
        let ring = |x, y, radius| self.ring(place, x, y, radius);
        let timing: i32 = (0..size - 14)
            .map(|i| {
                let dark = if i % 2 == 0 { -1 } else { 1 };
                (cell(i + 7, 6) + cell(6, i + 7)) * dark
            })
            .sum();
        let finder = |x: i32, y: i32| {
            let (x, y) = (x + 3, y + 3);
            cell(x, y) + ring(x, y, 1) - ring(x, y, 2) + ring(x, y, 3)
        };
        let finders = finder(0, 0) + finder(size - 7, 0) + finder(0, size - 7);
        let alignment = |x: usize, y: usize| {
            let (x, y) = (x as i32, y as i32);
            cell(x, y) - ring(x, y, 1) + ring(x, y, 2)
        };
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

/// The points [`Search::settled`] looks at for a grid of `size` modules.
fn settling(size: usize) -> u64 {
    let centers = alignment_centers((size - 17) / 4).len() as u64;
    // the timing patterns, the finder patterns and the alignment patterns
    81 * 9 * (2 * size as u64 + 3 * 49 + 25 * centers * centers)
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
    right: usize,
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
        (like(a, 1) && like(b, 1) && like(stone, 3) && like(c, 1) && like(d, 1)).then(|| Crossed {
            left: self.at - (a + b + stone + c + d),
            stone: self.at - (stone + c + d),
            right: self.at - d,
        })
    }
}

impl Stone {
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

/// A perspective, by its eight coefficients (Heckbert's square to
/// quadrilateral).
#[derive(Debug, Clone, Copy)]
struct Perspective([f64; 8]);

impl Perspective {
    /// The perspective that lays a square of `side`, from the origin, on
    /// four corners.
    fn onto(corners: &[Point; 4], side: f64) -> Option<Self> {
        let [[x0, y0], [x1, y1], [x2, y2], [x3, y3]] =
            corners.map(|corner| [f64::from(corner.x), f64::from(corner.y)]);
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

    /// The pixel a point of the square falls on; `None` when that is none,
    /// or farther than [`FAR`].
    #[expect(
        clippy::cast_possible_truncation,
        clippy::many_single_char_names,
        reason = "a whole number, checked to fit; the names of Heckbert's formula"
    )]
    fn map(&self, u: f64, v: f64) -> Option<Point> {
        let Self(c) = self;
        let over = c[6] * u + c[7] * v + 1.0;
        let x = ((c[0] * u + c[1] * v + c[2]) / over).round();
        let y = ((c[3] * u + c[4] * v + c[5]) / over).round();
        let fits = |v: f64| (-FAR..=FAR).contains(&v);
        (fits(x) && fits(y)).then_some(Point {
            x: x as i32,
            y: y as i32,
        })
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

    use super::{
        Bitmap, LARGEST, LONGEST, PAIRS_KEPT, Pairs, Search, WORK_A_PAIR, WORK_A_PIXEL, Work, find,
        steps_inside,
    };

    /// A page of black and white pixels, white at first.
    struct Page {
        width: usize,
        height: usize,
        black: Vec<bool>,
        /// The state of its grain (xorshift): the same page every time.
        grain: u64,
    }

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
            for y in 0..self.height {
                for x in 0..self.width {
                    let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
                    let of = |c: usize| minor(0, c) * px + minor(1, c) * py + minor(2, c);
                    let (u, v) = (of(0) / of(2), of(1) / of(2));
                    if (0.0..1.0).contains(&u) && (0.0..1.0).contains(&v) {
                        self.black[y * self.width + x] = dark(u, v);
                    }
                }
            }
        }

        /// A QR Code of `version` on `corners`.
        fn code(&mut self, version: i16, corners: [At; 4]) {
            let text = format!("drawn {version} {}", self.next());
            let code = qrcode::QrCode::with_version(
                text,
                qrcode::Version::Normal(version),
                qrcode::EcLevel::L,
            )
            .unwrap();
            let side = code.width();
            let cells = code.into_colors();
            self.paint(corners, |u, v| {
                let (x, y) = ((u * side as f64) as usize, (v * side as f64) as usize);
                cells[y * side + x] == qrcode::Color::Dark
            });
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
    type Held = (usize, [(i32, i32); 4], Vec<bool>);

    fn held<G: rqrr::BitGrid>(grid: &rqrr::Grid<G>) -> Held {
        let size = grid.grid.size();
        let bits = (0..size * size)
            .map(|at| grid.grid.bit(at / size, at % size))
            .collect();
        (size, grid.bounds.map(|at| (at.x, at.y)), bits)
    }

    fn ours(page: &Page) -> Vec<Held> {
        find(Bitmap::new(page.width, &page.black))
            .iter()
            .map(held)
            .collect()
    }

    fn rqrrs(page: &Page) -> Vec<Held> {
        let mut image =
            rqrr::PreparedImage::prepare_from_bitmap(page.width, page.height, |x, y| {
                page.black[y * page.width + x]
            });
        image.detect_grids().iter().map(held).collect()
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
        let mut search = Search::of(Bitmap::new(page.width, &page.black));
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

    /// Patterns side by side, which belong to no code: any three of them on
    /// a right angle are tried together, more than the search may.
    #[test]
    fn a_page_of_patterns_ends_at_the_bound() {
        let mut one = Page::new(18, 18, 1);
        one.finder([(0.0, 0.0), (18.0, 0.0), (18.0, 18.0), (0.0, 18.0)]);
        let mut page = Page::new(720, 720, 1);
        for (at, black) in page.black.iter_mut().enumerate() {
            let (x, y) = (at % 720 % 18, at / 720 % 18);
            *black = one.black[y * 18 + x];
        }
        let mut search = Search::of(Bitmap::new(page.width, &page.black));
        let stones = search.finder_patterns();
        assert_eq!(stones.len(), 40 * 40);
        search.groups(&stones);
        // one more three, and one more pattern's pairs, past the bound
        let (done, most) = (search.work.done, 720 * 720 * WORK_A_PIXEL);
        assert!(done > most, "{done}");
        assert!(done < most + most / 8, "{done}");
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
        let mut search = Search::of(Bitmap::new(page.width, &page.black));
        let stones = search.finder_patterns();
        assert_eq!(stones.len(), drawn);
        let before = search.work.done;
        let pairs = search.neighbors(&stones, 0);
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
        let mut search = Search::of(Bitmap::new(page.width, &page.black));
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
        let mut work = Work::of(2_048 * 2_048);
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
        assert!(Work::of(usize::MAX).most >= Work::of(2_048 * 2_048).most);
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
        assert_eq!(find(Bitmap::new(LONGEST + 1, &long)).len(), 0);
    }

    /// A sheet of codes, as a page of labels is: far from the bound.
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
        let mut search = Search::of(Bitmap::new(page.width, &page.black));
        let stones = search.finder_patterns();
        assert_eq!(stones.len(), 3 * 36);
        search.groups(&stones);
        let Work { done, most } = search.work;
        assert!(done < most / 4, "{done}");
        assert_eq!(ours(&page), rqrrs(&page));
    }

    #[test]
    fn the_grids_are_those_of_rqrr() {
        let mut found = [0_usize; 4];
        for seed in 1..=400_u64 {
            let mut page = Page::new(420, 380, seed);
            let codes = seed as usize % 4;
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
                page.code(version, corners);
            }
            if seed.is_multiple_of(3) {
                page.noise(400);
            }
            if codes == 0 {
                page = bent_patterns(seed, 0.04 * (seed % 5) as f64);
            }
            let (ours, rqrrs) = (ours(&page), rqrrs(&page));
            found[codes] += rqrrs.len();
            assert!(
                ours == rqrrs,
                "page {seed}: {} and {}",
                ours.len(),
                rqrrs.len()
            );
        }
        println!("grids by codes drawn: {found:?}");
        assert!(
            found[1] > 60 && found[2] > 100 && found[3] > 150,
            "{found:?}"
        );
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
