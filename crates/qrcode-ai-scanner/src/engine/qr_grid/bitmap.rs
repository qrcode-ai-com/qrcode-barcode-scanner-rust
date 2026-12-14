//! The binarized plane the QR grid detector reads, and its regions: the
//! 4-connected components of its black pixels, each labelled, with its
//! exact pixel count, when a question first reaches it.
//!
//! Ported from rqrr 0.11.0 `src/prepare.rs` ((MIT OR Apache-2.0) AND ISC,
//! quirc lineage; notices in `THIRD-PARTY.md`). rqrr copies the bitmap
//! into one byte per pixel whose value is a colour, so it can name at most
//! 251 regions at once: when one more needs a name, it fills the least
//! recently used region back to black and reuses that name. A region filled
//! again counts the same pixels, so eviction never changes an answer, only
//! repeats work. Here the plane is the binarizer's own output, kept as it
//! is, and every region keeps its label in a plane beside it.
//!
//! The labels are `u16`, and widen once to `u32` when a plane names more
//! than 65 534 regions. At the engine's largest side (2048 × 2048) the
//! `u16` plane takes 8 MiB beside the bitmap's 4 MiB, where `u32` would
//! take 16 MiB; rqrr takes 4 MiB for its copy, plus 4 MiB for each image
//! clone it validates a candidate grid on. Measured (the `finder` tests):
//! no fixture plane, at 512 or 2048 pixels, upright or inverted, names more
//! than 75 regions, and a 2048 × 2048 plane of noise, half black, 21 422;
//! only a crafted texture of 1- and 3-pixel runs passed the narrow labels
//! (128 070 regions), at the cost of one copy of the plane.

/// The label of a pixel no region holds yet: white, or black that no
/// question reached.
const UNLABELLED: u32 = 0;
/// The label of every claimed finder ring: rqrr's `PixelColor::CapStone`.
const CAPSTONE: u32 = 1;
/// The label of the first region; the next ones follow.
const FIRST_REGION: u32 = 2;

/// A binarized plane and the regions of its black pixels.
pub(crate) struct Bitmap {
    width: usize,
    height: usize,
    /// The binarizer's output, row-major: `true` is black.
    black: Vec<bool>,
    /// Each pixel's label ([`UNLABELLED`], [`CAPSTONE`] or a region's).
    labels: Labels,
    /// The pixel count of region `FIRST_REGION + i`, at index `i`.
    pixels: Vec<usize>,
    /// The flood's pending seeds, kept between floods.
    stack: Vec<(usize, usize)>,
}

/// What [`Bitmap::region`] finds at a pixel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Region {
    /// A white pixel holds no region (rqrr panics on this question; no
    /// caller of rqrr's asks it).
    White,
    /// The pixel is on a claimed finder ring.
    CapStone,
    /// A region no finder claimed: its label and its pixel count.
    Unclaimed {
        /// The region's label, the same for every pixel of it.
        id: u32,
        /// The region's pixels.
        pixels: usize,
    },
}

/// One span of a flood fill: the black pixels `left..=right` of row `y`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Row {
    /// First column of the span.
    pub(crate) left: usize,
    /// Last column of the span (inclusive).
    pub(crate) right: usize,
    /// The span's row.
    pub(crate) y: usize,
}

/// The pixels a flood fills: black pixels no question reached, or the
/// pixels of one label.
#[derive(Debug, Clone, Copy)]
enum Key {
    Unlabelled,
    Label(u32),
}

/// The label plane, narrow until a label passes `u16::MAX`.
enum Labels {
    Narrow(Vec<u16>),
    Wide(Vec<u32>),
}

impl Labels {
    fn get(&self, at: usize) -> u32 {
        match self {
            Labels::Narrow(labels) => u32::from(labels[at]),
            Labels::Wide(labels) => labels[at],
        }
    }

    fn widen(&mut self) {
        if let Labels::Narrow(narrow) = self {
            let wide = narrow.iter().map(|&label| u32::from(label)).collect();
            *self = Labels::Wide(wide);
        }
    }
}

/// One cell of the label plane.
trait Label: Copy + PartialEq {
    fn of(label: u32) -> Self;
    fn get(self) -> u32;
}

impl Label for u16 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the plane widens before a label passes u16::MAX"
    )]
    fn of(label: u32) -> Self {
        label as u16
    }

    fn get(self) -> u32 {
        u32::from(self)
    }
}

impl Label for u32 {
    fn of(label: u32) -> Self {
        label
    }

    fn get(self) -> u32 {
        self
    }
}

impl Bitmap {
    /// The plane of `black` (row-major, `true` is black), which the bitmap
    /// keeps without copying. `None` when `black` does not hold
    /// `width × height` pixels, or holds more than `u32::MAX`: a plane has
    /// at most one region for every two pixels, so its labels then fit.
    pub(crate) fn new(width: usize, height: usize, black: Vec<bool>) -> Option<Self> {
        let area = width.checked_mul(height)?;
        if black.len() != area {
            return None;
        }
        u32::try_from(area).ok()?;
        Some(Bitmap {
            width,
            height,
            black,
            labels: Labels::Narrow(vec![0; area]),
            pixels: Vec::new(),
            stack: Vec::new(),
        })
    }

    /// Columns.
    pub(crate) fn width(&self) -> usize {
        self.width
    }

    /// Rows.
    pub(crate) fn height(&self) -> usize {
        self.height
    }

    /// Whether the pixel at `(x, y)` is black.
    pub(crate) fn is_black(&self, x: usize, y: usize) -> bool {
        self.black[y * self.width + x]
    }

    /// The pixel's colour as rqrr compares colours: `None` for white,
    /// otherwise its label. Two pixels of one region compare equal, and so
    /// do two pixels of claimed rings, or of regions no question reached
    /// yet (rqrr's black), as their colours do in rqrr.
    pub(crate) fn colour(&self, x: usize, y: usize) -> Option<u32> {
        let at = y * self.width + x;
        self.black[at].then(|| self.labels.get(at))
    }

    /// The region holding the pixel at `(x, y)`, labelled now if no
    /// question reached it before: rqrr's `get_region`.
    pub(crate) fn region(&mut self, x: usize, y: usize) -> Region {
        let at = y * self.width + x;
        if !self.black[at] {
            return Region::White;
        }
        match self.labels.get(at) {
            CAPSTONE => Region::CapStone,
            UNLABELLED => {
                let id = self.next_label();
                let mut pixels = 0;
                self.flood((x, y), Key::Unlabelled, id, |row| {
                    pixels += row.right - row.left + 1;
                });
                self.pixels.push(pixels);
                Region::Unclaimed { id, pixels }
            }
            id => Region::Unclaimed {
                id,
                pixels: self.pixels[(id - FIRST_REGION) as usize],
            },
        }
    }

    /// Claim the region holding the pixel at `(x, y)` as a finder ring,
    /// calling `visit` on each of its spans in rqrr's flood order, the
    /// order its corner finders depend on. A white pixel or a claimed ring
    /// has nothing to claim (rqrr panics there; no caller of rqrr's does
    /// it).
    pub(crate) fn claim_capstone(&mut self, x: usize, y: usize, visit: impl FnMut(Row)) {
        let at = y * self.width + x;
        if !self.black[at] {
            return;
        }
        let from = match self.labels.get(at) {
            CAPSTONE => return,
            UNLABELLED => Key::Unlabelled,
            id => Key::Label(id),
        };
        self.flood((x, y), from, CAPSTONE, visit);
    }

    /// The label the next region gets.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "`new` keeps a plane within u32::MAX pixels, so within \
                  u32::MAX / 2 regions"
    )]
    fn next_label(&mut self) -> u32 {
        let id = FIRST_REGION + self.pixels.len() as u32;
        if id > u32::from(u16::MAX) {
            self.labels.widen();
        }
        id
    }

    /// Fill the pixels of `from` connected to `seed` with the label `to`.
    fn flood(&mut self, seed: (usize, usize), from: Key, to: u32, mut visit: impl FnMut(Row)) {
        let plane = Plane {
            black: &self.black,
            width: self.width,
            height: self.height,
        };
        match &mut self.labels {
            Labels::Narrow(labels) => {
                plane.flood(labels, &mut self.stack, seed, from, to, &mut visit);
            }
            Labels::Wide(labels) => {
                plane.flood(labels, &mut self.stack, seed, from, to, &mut visit);
            }
        }
    }

    /// Whether the pixel at `(x, y)` is on a claimed finder ring.
    #[cfg(test)]
    pub(crate) fn is_claimed(&self, x: usize, y: usize) -> bool {
        self.colour(x, y) == Some(CAPSTONE)
    }

    /// The plane's pixels, row-major (`true` is black).
    #[cfg(test)]
    pub(crate) fn black(&self) -> &[bool] {
        &self.black
    }

    /// How many regions the plane has labelled.
    #[cfg(test)]
    pub(crate) fn regions(&self) -> usize {
        self.pixels.len()
    }

    /// Bytes per pixel of the label plane.
    #[cfg(test)]
    pub(crate) fn label_bytes(&self) -> usize {
        match self.labels {
            Labels::Narrow(_) => 2,
            Labels::Wide(_) => 4,
        }
    }
}

/// The bitmap's dimensions and pixels, beside its labels during a flood.
struct Plane<'a> {
    black: &'a [bool],
    width: usize,
    height: usize,
}

impl Plane<'_> {
    /// Whether the pixel at `at` belongs to the pixels `from` names.
    fn is_from<L: Label>(&self, labels: &[L], at: usize, from: Key) -> bool {
        match from {
            Key::Unlabelled => self.black[at] && labels[at].get() == UNLABELLED,
            Key::Label(label) => labels[at].get() == label,
        }
    }

    /// rqrr's `flood_fill`, step for step: a stack of seeds; each seed
    /// popped grows into its row's span, which is filled, visited, and
    /// seeds the first pixel of each run of `from` pixels above it, then
    /// below it. The visiting order is rqrr's, so the corners found from
    /// it are rqrr's, ties included.
    fn flood<L: Label>(
        &self,
        labels: &mut [L],
        stack: &mut Vec<(usize, usize)>,
        seed: (usize, usize),
        from: Key,
        to: u32,
        visit: &mut impl FnMut(Row),
    ) {
        let to = L::of(to);
        stack.clear();
        stack.push(seed);
        while let Some((x, y)) = stack.pop() {
            let row = y * self.width;
            // filled since it was seeded (rqrr: the pixel is already `to`)
            if !self.is_from(labels, row + x, from) {
                continue;
            }
            let (mut left, mut right) = (x, x);
            while left > 0 && self.is_from(labels, row + left - 1, from) {
                left -= 1;
            }
            while right + 1 < self.width && self.is_from(labels, row + right + 1, from) {
                right += 1;
            }
            labels[row + left..=row + right].fill(to);
            visit(Row { left, right, y });

            let above = y.checked_sub(1);
            let below = (y + 1 < self.height).then_some(y + 1);
            for next in [above, below].into_iter().flatten() {
                let mut seeded_previous = false;
                for x in left..=right {
                    if self.is_from(labels, next * self.width + x, from) {
                        if !seeded_previous {
                            stack.push((x, next));
                        }
                        seeded_previous = true;
                    } else {
                        seeded_previous = false;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::cast_possible_truncation
    )]

    use proptest::prelude::*;

    use super::{Bitmap, Region, Row};
    use crate::engine::qr_grid::{plane, rqrr_reference};

    fn bitmap(rows: &[&str]) -> Bitmap {
        let (width, height, black) = plane(rows);
        Bitmap::new(width, height, black).unwrap()
    }

    /// Each pixel's component (`usize::MAX` for white) and each component's
    /// size, by a breadth-first search over 4-neighbours: independent of
    /// the flood under test.
    fn components(width: usize, height: usize, black: &[bool]) -> (Vec<usize>, Vec<usize>) {
        let mut component = vec![usize::MAX; black.len()];
        let mut sizes = Vec::new();
        for start in 0..black.len() {
            if !black[start] || component[start] != usize::MAX {
                continue;
            }
            let id = sizes.len();
            let mut queue = std::collections::VecDeque::from([start]);
            component[start] = id;
            let mut size = 0;
            while let Some(at) = queue.pop_front() {
                size += 1;
                let (x, y) = (at % width, at / width);
                let neighbours = [
                    (x > 0).then(|| at - 1),
                    (x + 1 < width).then(|| at + 1),
                    (y > 0).then(|| at - width),
                    (y + 1 < height).then(|| at + width),
                ];
                for next in neighbours.into_iter().flatten() {
                    if black[next] && component[next] == usize::MAX {
                        component[next] = id;
                        queue.push_back(next);
                    }
                }
            }
            sizes.push(size);
        }
        (component, sizes)
    }

    /// Asks every pixel of a plane for its region, in `order`, and checks
    /// each answer against [`components`]: white is white, a region counts
    /// its component's pixels, and two pixels share a label exactly when
    /// they share a component.
    fn check_regions(width: usize, height: usize, black: &[bool], order: &[usize]) {
        let (component, sizes) = components(width, height, black);
        let mut bitmap = Bitmap::new(width, height, black.to_vec()).unwrap();
        let mut label_of = vec![None; sizes.len()];
        for &at in order {
            let (x, y) = (at % width, at / width);
            match bitmap.region(x, y) {
                Region::White => assert!(!black[at], "{x},{y} is black"),
                Region::Unclaimed { id, pixels } => {
                    let c = component[at];
                    assert_eq!(pixels, sizes[c], "{x},{y}: {black:?}");
                    assert_eq!(*label_of[c].get_or_insert(id), id, "{x},{y}");
                }
                Region::CapStone => panic!("nothing was claimed"),
            }
        }
        let labels: Vec<_> = label_of.iter().flatten().collect();
        let mut distinct = labels.clone();
        distinct.sort_unstable();
        distinct.dedup();
        assert_eq!(distinct.len(), labels.len(), "two components share a label");
        assert_eq!(bitmap.regions(), labels.len(), "a region labelled twice");
    }

    // rqrr 0.11.0's own tests of `flood_fill` and `get_region`
    // (`src/prepare.rs`), on the same 3 × 3 planes.

    #[test]
    fn rqrr_flood_fill_full() {
        let mut full = bitmap(&["###", "###", "###"]);
        assert_eq!(full.region(0, 0), Region::Unclaimed { id: 2, pixels: 9 });
        full.claim_capstone(0, 0, |_| ());
        assert!((0..9).all(|at| full.is_claimed(at % 3, at / 3)));
    }

    #[test]
    fn rqrr_flood_fill_single() {
        let mut single = bitmap(&["#.#", ".#.", "#.#"]);
        assert_eq!(single.region(1, 1), Region::Unclaimed { id: 2, pixels: 1 });
        single.claim_capstone(1, 1, |_| ());
        for at in 0..9 {
            let (x, y) = (at % 3, at / 3);
            assert_eq!(single.is_claimed(x, y), (x, y) == (1, 1), "{x},{y}");
            assert_eq!(single.is_black(x, y), (x + y) % 2 == 0, "{x},{y}");
        }
        // the corners were never reached: still unlabelled
        assert_eq!(single.colour(0, 0), Some(0));
    }

    #[test]
    fn rqrr_flood_fill_ring() {
        let mut ring = bitmap(&["###", "#.#", "###"]);
        assert_eq!(ring.region(0, 0), Region::Unclaimed { id: 2, pixels: 8 });
        ring.claim_capstone(0, 0, |_| ());
        for at in 0..9 {
            let (x, y) = (at % 3, at / 3);
            assert_eq!(ring.is_claimed(x, y), (x, y) != (1, 1), "{x},{y}");
        }
        assert_eq!(ring.colour(1, 1), None);
    }

    #[test]
    fn rqrr_flood_fill_u() {
        let mut u = bitmap(&["#.#", "#.#", "###"]);
        u.claim_capstone(0, 0, |_| ());
        for at in 0..9 {
            let (x, y) = (at % 3, at / 3);
            assert_eq!(u.is_claimed(x, y), x != 1 || y == 2, "{x},{y}");
        }
    }

    #[test]
    fn rqrr_flood_fill_empty() {
        let mut empty = bitmap(&["...", "...", "..."]);
        let mut visited = 0;
        empty.claim_capstone(1, 1, |_| visited += 1);
        assert_eq!(visited, 0);
        assert_eq!(empty.region(1, 1), Region::White);
        assert!((0..9).all(|at| empty.colour(at % 3, at / 3).is_none()));
    }

    #[test]
    fn rqrr_get_region() {
        let mut u = bitmap(&["#.#", "#.#", "###"]);
        let region = u.region(0, 0);
        assert_eq!(region, Region::Unclaimed { id: 2, pixels: 7 });
        for at in 0..9 {
            let (x, y) = (at % 3, at / 3);
            let expected = if x == 1 && y < 2 { None } else { Some(2) };
            assert_eq!(u.colour(x, y), expected, "{x},{y}");
        }
        // asked again, from another pixel: the same region, not a new one
        assert_eq!(u.region(2, 0), region);
        assert_eq!(u.regions(), 1);
    }

    #[test]
    fn regions_count_exactly_and_label_lazily() {
        let mut b = bitmap(&["##.#", "....", "###.", "..#."]);
        // nothing labelled before a question
        assert_eq!(b.regions(), 0);
        assert_eq!(b.colour(3, 0), Some(0));
        assert_eq!(b.region(3, 0), Region::Unclaimed { id: 2, pixels: 1 });
        assert_eq!(b.region(2, 3), Region::Unclaimed { id: 3, pixels: 4 });
        assert_eq!(b.region(1, 0), Region::Unclaimed { id: 4, pixels: 2 });
        assert_eq!(b.region(0, 2), Region::Unclaimed { id: 3, pixels: 4 });
        assert_eq!(b.region(2, 0), Region::White);
        assert_eq!(b.regions(), 3);
        // claimed: every pixel of the ring answers CapStone, the others keep
        // their region and count
        b.claim_capstone(0, 2, |_| ());
        assert_eq!(b.region(2, 3), Region::CapStone);
        assert_eq!(b.colour(2, 3), Some(1));
        assert_eq!(b.region(0, 0), Region::Unclaimed { id: 4, pixels: 2 });
        // claiming a claimed ring again visits nothing
        let mut visited = Vec::new();
        b.claim_capstone(1, 2, |row| visited.push(row));
        assert_eq!(visited, []);
        // an unlabelled region can be claimed directly
        let mut fresh = bitmap(&[".##", "...", "#.."]);
        fresh.claim_capstone(2, 0, |row| visited.push(row));
        assert_eq!(
            visited,
            [Row {
                left: 1,
                right: 2,
                y: 0
            }]
        );
        assert_eq!(fresh.region(1, 0), Region::CapStone);
        assert_eq!(fresh.region(0, 2), Region::Unclaimed { id: 2, pixels: 1 });
        assert_eq!(fresh.regions(), 1, "a direct claim takes no label");
    }

    #[test]
    fn a_plane_must_hold_its_pixels() {
        assert!(Bitmap::new(3, 2, vec![false; 5]).is_none());
        assert!(Bitmap::new(3, 2, vec![false; 7]).is_none());
        assert!(Bitmap::new(usize::MAX, 2, Vec::new()).is_none(), "overflow");
        let b = Bitmap::new(3, 2, vec![true; 6]).unwrap();
        assert_eq!((b.width(), b.height(), b.label_bytes()), (3, 2, 2));
        let empty = Bitmap::new(0, 0, Vec::new()).unwrap();
        assert_eq!((empty.width(), empty.height()), (0, 0));
    }

    #[test]
    fn every_small_plane_counts_its_regions_exactly() {
        // every plane of up to 12 pixels in every shape, and every 4 × 4
        // plane, asked in reading order and in reverse
        let mut shapes: Vec<(usize, usize)> = (1..=12)
            .flat_map(|w| (1..=12 / w).map(move |h| (w, h)))
            .collect();
        shapes.push((4, 4));
        let mut planes = 0;
        for (width, height) in shapes {
            let area = width * height;
            let forward: Vec<usize> = (0..area).collect();
            let backward: Vec<usize> = (0..area).rev().collect();
            for bits in 0..1_u32 << area {
                let black: Vec<bool> = (0..area).map(|i| (bits >> i) & 1 == 1).collect();
                check_regions(width, height, &black, &forward);
                check_regions(width, height, &black, &backward);
                planes += 1;
            }
        }
        // Σ d(a)·2^a for a ≤ 12 (d: the shapes of area a), and 2^16
        assert_eq!(planes, 35_978 + 65_536);
    }

    /// The spans rqrr's `flood_fill` visits from `seed`, recorded by the
    /// reference copy of rqrr.
    fn rqrr_spans(width: usize, height: usize, black: &[bool], seed: (usize, usize)) -> Vec<Row> {
        let mut reference = rqrr_reference::PreparedImage::from_bitmap(width, height, black);
        reference
            .spans(seed)
            .into_iter()
            .map(|(left, right, y)| Row { left, right, y })
            .collect()
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 400, ..ProptestConfig::default() })]

        /// Region answers, claims and colours against the components of the
        /// plane, over any interleaving of questions and claims.
        #[test]
        fn questions_and_claims_agree_with_the_components(
            width in 1_usize..40,
            height in 1_usize..40,
            density in 1_u32..10,
            seed in any::<u64>(),
            steps in proptest::collection::vec((any::<u16>(), any::<u16>(), 0_u8..4), 1..80),
        ) {
            let mut state = seed | 1;
            let black: Vec<bool> = (0..width * height)
                .map(|_| {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    state % 10 < u64::from(density)
                })
                .collect();
            let (component, sizes) = components(width, height, &black);
            let mut bitmap = Bitmap::new(width, height, black.clone()).unwrap();
            let mut claimed = vec![false; sizes.len()];
            let mut label_of: Vec<Option<u32>> = vec![None; sizes.len()];
            for (sx, sy, op) in steps {
                let (x, y) = (usize::from(sx) % width, usize::from(sy) % height);
                let at = y * width + x;
                let c = component[at];
                if op == 0 {
                    let mut covered = vec![false; black.len()];
                    let mut spans = Vec::new();
                    bitmap.claim_capstone(x, y, |row| spans.push(row));
                    if black[at] && !claimed[c] {
                        // the spans cover the component, each pixel once, in
                        // rqrr's order
                        for row in &spans {
                            for px in row.left..=row.right {
                                let i = row.y * width + px;
                                prop_assert!(!covered[i] && component[i] == c);
                                covered[i] = true;
                            }
                        }
                        let count = covered.iter().filter(|&&v| v).count();
                        prop_assert_eq!(count, sizes[c]);
                        claimed[c] = true;
                    } else {
                        prop_assert!(spans.is_empty());
                    }
                    continue;
                }
                let region = bitmap.region(x, y);
                if !black[at] {
                    prop_assert_eq!(region, Region::White);
                } else if claimed[c] {
                    prop_assert_eq!(region, Region::CapStone);
                } else {
                    let Region::Unclaimed { id, pixels } = region else {
                        return Err(TestCaseError::fail(format!("{region:?} at {x},{y}")));
                    };
                    prop_assert_eq!(pixels, sizes[c]);
                    prop_assert_eq!(*label_of[c].get_or_insert(id), id);
                }
                // colours: equal for two pixels exactly as rqrr's would be
                let (ox, oy) = (usize::from(sy) % width, usize::from(sx) % height);
                let other = oy * width + ox;
                let colour = |i: usize| {
                    (black[i]).then(|| {
                        let c = component[i];
                        if claimed[c] { Some(1) } else { label_of[c] }
                    })
                };
                prop_assert_eq!(
                    bitmap.colour(x, y) == bitmap.colour(ox, oy),
                    colour(at) == colour(other),
                    "{},{} against {},{}", x, y, ox, oy
                );
            }
        }

        /// A claim visits rqrr's spans in rqrr's order, whether the region
        /// was labelled first or not.
        #[test]
        fn a_claim_visits_rqrrs_spans_in_rqrrs_order(
            width in 1_usize..48,
            height in 1_usize..48,
            seed in any::<u64>(),
            label_first in any::<bool>(),
            at in any::<u32>(),
        ) {
            // about 60 % black: mazes with holes and branches, where the
            // order of the spans depends most on the order of the seeds
            let mut state = seed | 1;
            let black: Vec<bool> = (0..width * height)
                .map(|_| {
                    state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                    (state >> 33) % 10 < 6
                })
                .collect();
            let Some(start) = (0..black.len())
                .map(|i| (i + at as usize) % black.len())
                .find(|&i| black[i])
            else {
                return Ok(());
            };
            let seed_px = (start % width, start / width);
            let mut bitmap = Bitmap::new(width, height, black.clone()).unwrap();
            if label_first {
                bitmap.region(seed_px.0, seed_px.1);
            }
            let mut spans = Vec::new();
            bitmap.claim_capstone(seed_px.0, seed_px.1, |row| spans.push(row));
            prop_assert_eq!(spans, rqrr_spans(width, height, &black, seed_px));
        }
    }

    #[test]
    fn labels_widen_past_u16_and_keep_every_region() {
        // isolated black pixels on every other row and column: 65 536
        // regions of one pixel, more than a u16 plane can name
        let side = 512;
        let black: Vec<bool> = (0..side * side)
            .map(|i| (i % side) % 2 == 0 && (i / side) % 2 == 0)
            .collect();
        let mut bitmap = Bitmap::new(side, side, black).unwrap();
        let mut last = 0;
        for y in (0..side).step_by(2) {
            for x in (0..side).step_by(2) {
                let Region::Unclaimed { id, pixels } = bitmap.region(x, y) else {
                    panic!("{x},{y} has no region");
                };
                assert_eq!((pixels, id), (1, last.max(1) + 1), "{x},{y}");
                last = id;
                assert_eq!(
                    bitmap.label_bytes(),
                    if id > 65_535 { 4 } else { 2 },
                    "{id}"
                );
            }
        }
        assert_eq!((last, bitmap.regions()), (65_537, 65_536));
        // every label survived the widening, the narrow ones included
        assert_eq!(bitmap.region(0, 0), Region::Unclaimed { id: 2, pixels: 1 });
        assert_eq!(bitmap.colour(510, 510), Some(65_537));
        assert_eq!(bitmap.colour(508, 510), Some(65_536));
        // claims work on the wide plane, from a narrow label and a wide one
        bitmap.claim_capstone(0, 0, |_| ());
        bitmap.claim_capstone(510, 510, |_| ());
        assert_eq!(bitmap.region(0, 0), Region::CapStone);
        assert_eq!(bitmap.region(510, 510), Region::CapStone);
        assert_eq!(
            bitmap.region(508, 510),
            Region::Unclaimed {
                id: 65_536,
                pixels: 1
            }
        );
    }

    #[test]
    fn a_wide_plane_floods_as_a_narrow_one() {
        // the same plane above a margin of 65 534 one-pixel regions, which
        // take every narrow label: its region answers and its claim spans
        // are the narrow plane's
        let rows = ["#.##.#", "##..##", ".####.", "#....#"];
        let (width, height, black) = plane(&rows);
        let mut wide_black = black.clone();
        let mut isolated = 0;
        while isolated < 65_534 {
            // a white row, then black pixels on even columns
            wide_black.extend(std::iter::repeat_n(false, width));
            for x in 0..width {
                let put = x % 2 == 0 && isolated < 65_534;
                isolated += usize::from(put);
                wide_black.push(put);
            }
        }
        let wide_height = wide_black.len() / width;
        let mut narrow = Bitmap::new(width, height, black).unwrap();
        let mut wide = Bitmap::new(width, wide_height, wide_black).unwrap();
        for y in height..wide_height {
            for x in 0..width {
                wide.region(x, y);
            }
        }
        assert_eq!((wide.regions(), wide.label_bytes()), (65_534, 2));
        wide.region(0, 0);
        assert_eq!(wide.label_bytes(), 4, "the 65 535th region widens");
        for y in 0..height {
            for x in 0..width {
                let (n, w) = (narrow.region(x, y), wide.region(x, y));
                match (n, w) {
                    (Region::Unclaimed { pixels: a, .. }, Region::Unclaimed { pixels: b, .. }) => {
                        assert_eq!(a, b, "{x},{y}");
                    }
                    _ => assert_eq!(n, w, "{x},{y}"),
                }
            }
        }
        let (mut a, mut b) = (Vec::new(), Vec::new());
        narrow.claim_capstone(2, 2, |row| a.push(row));
        wide.claim_capstone(2, 2, |row| b.push(row));
        assert_eq!(a, b);
        assert!(a.len() > 2, "{a:?}");
    }
}
