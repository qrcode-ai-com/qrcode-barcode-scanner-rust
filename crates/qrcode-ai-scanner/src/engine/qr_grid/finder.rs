//! The finder patterns ("capstones") of a binarized plane: rqrr's row scan
//! for black and white runs in the ratio 1:1:3:1:1, kept when the outer
//! ring and the inner stone are two distinct regions whose areas are in the
//! ratio of a finder, the ring's corners found by two flood passes, and the
//! 7 × 7 module perspective of each pattern (ISO/IEC 18004:2015 6.3.3).
//!
//! Ported from rqrr 0.11.0 `src/detect.rs` ((MIT OR Apache-2.0) AND ISC,
//! quirc lineage; notices in `THIRD-PARTY.md`), with the same decisions in
//! the same order, so that the same patterns are found with the same
//! corners, centres and perspectives, in the same order. What differs is
//! how, never what:
//!
//! - rqrr scans its own repainted image: each pixel takes the colour of
//!   the region it was found in. A repaint covers a whole region and only
//!   happens on a white pixel, so two black pixels side by side always
//!   share a colour and the runs are the bitmap's: the scan reads the
//!   bitmap itself;
//! - rqrr floods a ring twice, to find one corner and then the others. Both
//!   floods start at the same pixel and fill the same pixels, so they visit
//!   the same spans in the same order: one flood records them for both;
//! - where rqrr would panic mapping a centre (a perspective through the
//!   horizon), there is no pattern; and its integer arithmetic wraps on
//!   overflow, as rqrr's release build does, instead of panicking.

use super::bitmap::{Bitmap, Region, Row};
use super::{Perspective, Point};

/// One finder pattern: rqrr's `CapStone`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CapStone {
    /// The four corners of the outer ring, in the order rqrr finds them.
    pub(crate) corners: [Point; 4],
    /// The pattern's centre: module (3.5, 3.5) of [`CapStone::c`].
    pub(crate) center: Point,
    /// The pattern's perspective, from its 7 × 7 modules onto
    /// [`CapStone::corners`].
    pub(crate) c: Perspective,
}

/// Every finder pattern of the plane, row by row and left to right where
/// each is first crossed: rqrr's `capstones_from_image`. Each pattern's
/// ring is claimed in `bitmap`, also when its perspective fails and it is
/// not returned, as rqrr claims it.
pub(crate) fn find_capstones(bitmap: &mut Bitmap) -> Vec<CapStone> {
    let mut found = Vec::new();
    let mut spans = Vec::new();
    if bitmap.width() == 0 {
        return found;
    }
    for y in 0..bitmap.height() {
        let mut scanner = LineScanner::new(bitmap.is_black(0, y));
        for x in 1..bitmap.width() {
            if let Some(at) = scanner.advance(bitmap.is_black(x, y)) {
                found.extend(capstone_at(bitmap, at, y, &mut spans));
            }
        }
        // rqrr's virtual white pixel past the row: a pattern that ends on
        // the right edge is still seen
        if let Some(at) = scanner.advance(false) {
            found.extend(capstone_at(bitmap, at, y, &mut spans));
        }
    }
    found
}

/// The pattern crossed at `at` on row `y`, if it is one.
fn capstone_at(
    bitmap: &mut Bitmap,
    at: LinePosition,
    y: usize,
    spans: &mut Vec<Row>,
) -> Option<CapStone> {
    if is_capstone(bitmap, at, y) {
        create_capstone(bitmap, at, y, spans)
    } else {
        None
    }
}

/// Where a run pattern lies on its row: the first pixel of the left ring
/// band, of the stone, and of the right ring band.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct LinePosition {
    left: usize,
    stone: usize,
    right: usize,
}

/// rqrr's `LineScanner`: the last five runs of a row, tested for the
/// 1:1:3:1:1 ratio each time a black run ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct LineScanner {
    lookbehind: [usize; 5],
    last_black: bool,
    run_length: usize,
    color_changes: usize,
    position: usize,
}

impl LineScanner {
    /// A scanner whose row starts with a pixel of this colour.
    fn new(black: bool) -> Self {
        LineScanner {
            lookbehind: [0; 5],
            last_black: black,
            run_length: 1,
            color_changes: 0,
            position: 0,
        }
    }

    /// The next pixel of the row: the pattern this pixel completes, if any.
    fn advance(&mut self, black: bool) -> Option<LinePosition> {
        self.position += 1;
        if self.last_black == black {
            self.run_length += 1;
            return None;
        }
        self.last_black = black;
        self.lookbehind.rotate_left(1);
        self.lookbehind[4] = self.run_length;
        self.run_length = 1;
        self.color_changes += 1;

        self.is_finder_run().then(|| LinePosition {
            left: self.position - self.lookbehind.iter().sum::<usize>(),
            stone: self.position - self.lookbehind[2..].iter().sum::<usize>(),
            right: self.position - self.lookbehind[4],
        })
    }

    /// Whether the last five runs, the newest black, are a finder's: each
    /// within three quarters of the mean of the four thin runs (whole
    /// numbers, as rqrr divides) of 1, 1, 3, 1 and 1 times that mean.
    fn is_finder_run(&self) -> bool {
        const CHECK: [usize; 5] = [1, 1, 3, 1, 1];
        if self.last_black || self.color_changes < 5 {
            return false;
        }
        let runs = &self.lookbehind;
        let avg = (runs[0] + runs[1] + runs[3] + runs[4]) / 4;
        let err = avg * 3 / 4;
        runs.iter()
            .zip(CHECK)
            .all(|(&run, check)| run >= check * avg - err && run <= check * avg + err)
    }
}

/// rqrr's `is_capstone`: the run pattern's outer bands are one region (the
/// ring), its middle another (the stone), neither claimed, and the stone
/// is between 10 % and 70 % of the ring's area, exclusive (a finder's is
/// 9 / 24, 37.5 %).
fn is_capstone(bitmap: &mut Bitmap, at: LinePosition, y: usize) -> bool {
    let ring = bitmap.region(at.right, y);
    let stone = bitmap.region(at.stone, y);
    if bitmap.colour(at.left, y) != bitmap.colour(at.right, y) {
        return false;
    }
    match (ring, stone) {
        (
            Region::Unclaimed {
                id: ring,
                pixels: ring_pixels,
            },
            Region::Unclaimed {
                id: stone,
                pixels: stone_pixels,
            },
        ) => {
            // rqrr's `usize` product, wrapping as its release build does
            // (only a 32-bit target with a stone over 42.9 M pixels wraps)
            let ratio = stone_pixels.wrapping_mul(100) / ring_pixels;
            ring != stone && 10 < ratio && ratio < 70
        }
        _ => false,
    }
}

/// rqrr's `create_capstone`: claim the ring, find its corners from its
/// spans, and map the pattern's centre through its 7 × 7 perspective.
fn create_capstone(
    bitmap: &mut Bitmap,
    at: LinePosition,
    y: usize,
    spans: &mut Vec<Row>,
) -> Option<CapStone> {
    let start = Point {
        x: coordinate(at.right),
        y: coordinate(y),
    };
    spans.clear();
    bitmap.claim_capstone(at.right, y, |row| spans.push(row));
    let first = farthest_point(start, spans);
    let corners = corners(start, first, spans);
    let c = Perspective::create(&corners, 7.0, 7.0)?;
    let center = c.map(3.5, 3.5)?;
    Some(CapStone { corners, center, c })
}

/// A pixel coordinate as rqrr's `as i32` takes it.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    reason = "rqrr's `as i32`, kept for identical values on any plane"
)]
fn coordinate(value: usize) -> i32 {
    value as i32
}

/// rqrr's `FirstCornerFinder`: the span end farthest from `initial`, the
/// first one visited on a tie. One corner of the ring.
fn farthest_point(initial: Point, spans: &[Row]) -> Point {
    let mut best = Point::default();
    let mut score = -1_i32;
    for row in spans {
        let y = coordinate(row.y);
        let dy = y.wrapping_sub(initial.y);
        for x in [coordinate(row.left), coordinate(row.right)] {
            let dx = x.wrapping_sub(initial.x);
            let dist = dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy));
            if dist > score {
                score = dist;
                best = Point { x, y };
            }
        }
    }
    best
}

/// rqrr's `AllCornerFinder`: the span ends farthest along the line from
/// `initial` to `corner`, across it, against it and back across it, each
/// starting from `initial`'s own score, the first visited on a tie.
fn corners(initial: Point, corner: Point, spans: &[Row]) -> [Point; 4] {
    let base = Point {
        x: corner.x.wrapping_sub(initial.x),
        y: corner.y.wrapping_sub(initial.y),
    };
    let scores_at = |p: Point| {
        let parallel =
            p.x.wrapping_mul(base.x)
                .wrapping_add(p.y.wrapping_mul(base.y));
        let orthogonal =
            p.x.wrapping_neg()
                .wrapping_mul(base.y)
                .wrapping_add(p.y.wrapping_mul(base.x));
        [
            parallel,
            orthogonal,
            parallel.wrapping_neg(),
            orthogonal.wrapping_neg(),
        ]
    };
    let mut best = [initial; 4];
    let mut scores = scores_at(initial);
    for row in spans {
        let y = coordinate(row.y);
        let ends = [coordinate(row.left), coordinate(row.right)].map(|x| Point { x, y });
        let [left, right] = ends.map(scores_at);
        for j in 0..4 {
            // left end before right end, as rqrr compares them
            for (end, score) in [(ends[0], left[j]), (ends[1], right[j])] {
                if score > scores[j] {
                    scores[j] = score;
                    best[j] = end;
                }
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        clippy::many_single_char_names,
        clippy::unnecessary_wraps
    )]

    use super::{LinePosition, LineScanner, corners, farthest_point, find_capstones};
    use crate::engine::qr_grid::bitmap::{Bitmap, Row};
    use crate::engine::qr_grid::rqrr_reference::PreparedImage;
    use crate::engine::qr_grid::{Point, plane};

    fn bitmap(rows: &[&str]) -> Bitmap {
        let (width, height, black) = plane(rows);
        Bitmap::new(width, height, black).unwrap()
    }

    /// The patterns a scanner reports along one row, from its first pixel.
    fn scan(row: &[u8]) -> Vec<Option<LinePosition>> {
        let mut scanner = LineScanner::new(row[0] == 1);
        row[1..]
            .iter()
            .map(|&px| scanner.advance(px == 1))
            .collect()
    }

    fn at(left: usize, stone: usize, right: usize) -> Option<LinePosition> {
        Some(LinePosition { left, stone, right })
    }

    // rqrr 0.11.0's own tests of the row scanner (`src/detect.rs`), on the
    // same rows: the first pixel starts the scanner, each next one advances
    // it (`1` black, `0` white).

    #[test]
    fn rqrr_capstone_finder_small() {
        // rqrr starts this scanner on a white pixel before the row
        let mut scanner = LineScanner::new(false);
        let found: Vec<_> = [1, 0, 1, 1, 1, 0, 1, 0]
            .iter()
            .map(|&px| scanner.advance(px == 1))
            .collect();
        assert_eq!(found[..7], [None; 7]);
        assert_eq!(found[7], at(1, 3, 7));
    }

    #[test]
    fn rqrr_capstone_finder_start() {
        let mut scanner = LineScanner::new(true);
        let found: Vec<_> = [0, 1, 1, 1, 0, 1, 0]
            .iter()
            .map(|&px| scanner.advance(px == 1))
            .collect();
        assert_eq!(found[..6], [None; 6]);
        assert_eq!(found[6], at(0, 2, 6));
    }

    #[test]
    fn rqrr_capstone_finder_multiple() {
        let mut scanner = LineScanner::new(true);
        let found: Vec<_> = [0, 1, 1, 1, 0, 1, 0, 1, 1, 1, 0, 1, 0]
            .iter()
            .map(|&px| scanner.advance(px == 1))
            .collect();
        let expected: Vec<_> = (0..13)
            .map(|i| match i {
                6 => at(0, 2, 6),
                12 => at(6, 8, 12),
                _ => None,
            })
            .collect();
        assert_eq!(found, expected);
    }

    #[test]
    fn rqrr_capstone_finder_variance() {
        let mut scanner = LineScanner::new(false);
        let found: Vec<_> = [1, 1, 1, 0, 0, 1, 1, 1, 1, 1, 1, 0, 1, 1, 0]
            .iter()
            .map(|&px| scanner.advance(px == 1))
            .collect();
        assert_eq!(found[..14], [None; 14]);
        assert_eq!(found[14], at(1, 6, 13));
    }

    /// A row of white, then black and white runs of these lengths (black
    /// first), then white.
    fn runs(lengths: &[usize]) -> Vec<u8> {
        let mut row = vec![0];
        for (i, &n) in lengths.iter().enumerate() {
            row.extend(std::iter::repeat_n(u8::from(i % 2 == 0), n));
        }
        row.push(0);
        row
    }

    #[test]
    fn the_tolerance_is_three_quarters_of_the_mean_thin_run() {
        // mean thin run 4 (tolerance 3): thin runs within 1..=7, the stone
        // within 9..=15; mean 5 (tolerance 15 / 4 = 3): 2..=8 and 12..=18
        let cases: [(&[usize], bool); 14] = [
            (&[4, 4, 12, 4, 4], true),
            (&[4, 4, 15, 4, 4], true),
            (&[4, 4, 16, 4, 4], false),
            (&[4, 4, 9, 4, 4], true),
            (&[4, 4, 8, 4, 4], false),
            (&[7, 1, 12, 4, 4], true),
            (&[1, 7, 12, 7, 1], true),
            (&[8, 1, 12, 4, 3], false),
            (&[4, 4, 12, 1, 7], true),
            (&[5, 5, 18, 5, 5], true),
            (&[5, 5, 19, 5, 5], false),
            (&[5, 5, 12, 5, 5], true),
            (&[5, 5, 11, 5, 5], false),
            (&[2, 8, 15, 8, 2], true),
        ];
        for (lengths, finder) in cases {
            let row = runs(lengths);
            let found = scan(&row);
            let width: usize = lengths.iter().sum();
            let expected = finder.then(|| LinePosition {
                left: 1,
                stone: 1 + lengths[0] + lengths[1],
                right: width + 1 - lengths[4],
            });
            assert_eq!(*found.last().unwrap(), expected, "{lengths:?}");
            assert!(
                found[..found.len() - 1].iter().all(Option::is_none),
                "{lengths:?}"
            );
        }
        // a pattern is seen when the white after it arrives, not before
        assert!(scan(&[0, 1, 0, 1, 1, 1, 0, 1]).iter().all(Option::is_none));
        assert_eq!(
            scan(&[0, 1, 0, 1, 1, 1, 0, 1, 0]).last(),
            Some(&at(1, 3, 7))
        );
        // the same runs with white and black swapped are no finder: the
        // test runs only when a black run ends
        assert!(
            scan(&[1, 0, 1, 0, 0, 0, 1, 0, 1])
                .iter()
                .all(Option::is_none)
        );
        assert!(
            scan(&[1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 1, 1])
                .iter()
                .all(Option::is_none)
        );
    }

    #[test]
    fn rqrr_one_corner_finder() {
        // rqrr's `test_one_corner_finder`: the U shape, seeded at its top
        // left
        let mut u = bitmap(&["#.#", "#.#", "###"]);
        let mut spans = Vec::new();
        u.claim_capstone(0, 0, |row| spans.push(row));
        assert_eq!(
            farthest_point(Point { x: 0, y: 0 }, &spans),
            Point { x: 2, y: 2 }
        );
    }

    #[test]
    fn rqrr_all_corner_finder() {
        // rqrr's `test_all_corner_finder`
        let mut u = bitmap(&["#.#", "#.#", "###"]);
        let mut spans = Vec::new();
        u.claim_capstone(0, 0, |row| spans.push(row));
        let found = corners(Point { x: 0, y: 0 }, Point { x: 2, y: 2 }, &spans);
        let expected = [(2, 2), (0, 2), (0, 0), (2, 0)].map(|(x, y)| Point { x, y });
        assert_eq!(found, expected);
    }

    #[test]
    fn rqrr_minimal_capstone() {
        let mut finder = bitmap(&[
            "#######", "#.....#", "#.###.#", "#.###.#", "#.###.#", "#.....#", "#######",
        ]);
        let caps = find_capstones(&mut finder);
        assert_eq!(caps.len(), 1);
        assert_eq!(caps[0].center, Point { x: 3, y: 3 });
    }

    #[test]
    fn ties_go_to_the_first_span_end_visited() {
        // from the middle of a bar both ends are as far: the left one,
        // visited first, wins; then every corner but the two ends ties with
        // the seed's own score and stays the seed
        let mut bar = bitmap(&["#####"]);
        let mut spans = Vec::new();
        bar.claim_capstone(2, 0, |row| spans.push(row));
        assert_eq!(
            spans,
            [Row {
                left: 0,
                right: 4,
                y: 0
            }]
        );
        let seed = Point { x: 2, y: 0 };
        let first = farthest_point(seed, &spans);
        assert_eq!(first, Point { x: 0, y: 0 });
        let found = corners(seed, first, &spans);
        let expected = [(0, 0), (2, 0), (4, 0), (2, 0)].map(|(x, y)| Point { x, y });
        assert_eq!(found, expected);
        // a later span end as far as an earlier one does not replace it
        let column = [
            Row {
                left: 1,
                right: 1,
                y: 0,
            },
            Row {
                left: 1,
                right: 1,
                y: 2,
            },
        ];
        let middle = Point { x: 1, y: 1 };
        assert_eq!(farthest_point(middle, &column), Point { x: 1, y: 0 });
        // nothing visited: no corner beyond the default
        assert_eq!(farthest_point(middle, &[]), Point::default());
    }

    #[test]
    fn corners_project_both_ends_of_every_span() {
        // a diamond's spans: each extreme is the left or right end of a span
        let spans = [
            Row {
                left: 3,
                right: 3,
                y: 0,
            },
            Row {
                left: 1,
                right: 5,
                y: 2,
            },
            Row {
                left: 0,
                right: 6,
                y: 3,
            },
            Row {
                left: 2,
                right: 4,
                y: 5,
            },
            Row {
                left: 3,
                right: 3,
                y: 6,
            },
        ];
        let initial = Point { x: 3, y: 3 };
        let first = farthest_point(initial, &spans);
        assert_eq!(first, Point { x: 3, y: 0 }, "distance 9: the top, first");
        let found = corners(initial, first, &spans);
        // along (0, -3) the top, across it the right (a right end), against
        // it the bottom, back across it the left (a left end)
        let expected = [(3, 0), (6, 3), (3, 6), (0, 3)].map(|(x, y)| Point { x, y });
        assert_eq!(found, expected);
    }

    // ---- the ring and stone test ----

    /// A ring arched over the stone (11 pixels plus `tail` above it) and a
    /// stone of three columns and `stone_rows` rows, crossed by the run
    /// pattern 1:1:3:1:1 on one row only; `joined` ties the stone to the
    /// ring, `broken` cuts the arch.
    fn arch(tail: usize, stone_rows: usize, joined: bool, broken: bool) -> (Bitmap, usize) {
        let y = tail + 3;
        let height = y + stone_rows + 1;
        let mut black = vec![false; 9 * height];
        let mut set = |x: usize, y: usize| black[y * 9 + x] = true;
        for t in 1..=tail {
            set(1, t);
        }
        for x in 1..=7 {
            set(x, y - 2);
        }
        for dy in 0..2 {
            set(1, y - dy);
            set(7, y - dy);
        }
        for row in y..y + stone_rows {
            for x in 3..=5 {
                set(x, row);
            }
        }
        if joined {
            set(2, y + 1);
            set(1, y + 1);
        }
        if broken {
            black[(y - 2) * 9 + 4] = false;
        }
        (Bitmap::new(9, height, black).unwrap(), y)
    }

    #[test]
    fn the_stone_is_between_10_and_70_percent_of_the_ring() {
        // stone · ring pixels → ratio (whole percent) → a finder?
        let cases = [
            (1, 16, 11, true),  // 3 · 27
            (1, 17, 10, false), // 3 · 28
            (9, 28, 69, true),  // 27 · 39
            (7, 19, 70, false), // 21 · 30
            (3, 11, 40, true),  // 9 · 22
        ];
        for (stone_rows, tail, ratio, finder) in cases {
            let (mut b, y) = arch(tail, stone_rows, false, false);
            assert_eq!(3 * stone_rows * 100 / (11 + tail), ratio);
            find_capstones(&mut b);
            assert_eq!(b.is_claimed(7, y), finder, "ratio {ratio}");
            assert_eq!(b.is_claimed(1, y), finder, "ratio {ratio}");
            assert!(!b.is_claimed(3, y), "the stone is never claimed");
            same_as_rqrr(b.width(), b.height(), b.black(), &format!("ratio {ratio}"));
        }
        // the ring and the stone one region, or the ring cut in two: no
        // pattern however good the ratio
        for (joined, broken) in [(true, false), (false, true)] {
            let (mut b, y) = arch(11, 3, joined, broken);
            find_capstones(&mut b);
            assert!(!b.is_claimed(7, y), "joined {joined}, broken {broken}");
            let what = format!("joined {joined}, broken {broken}");
            same_as_rqrr(b.width(), b.height(), b.black(), &what);
        }
    }

    // ---- synthetic finders ----

    /// The eight symmetries of a square of `n` cells: where cell `(x, y)`
    /// goes.
    fn symmetry(t: usize, n: usize, (x, y): (usize, usize)) -> (usize, usize) {
        let m = n - 1;
        match t {
            0 => (x, y),
            1 => (m - y, x),
            2 => (m - x, m - y),
            3 => (y, m - x),
            4 => (m - x, y),
            5 => (x, m - y),
            6 => (y, x),
            _ => (m - y, m - x),
        }
    }

    /// A square of `n` × `n` modules at `scale` pixels each, symmetry `t`
    /// applied to the modules.
    fn render(dark: &[bool], n: usize, scale: usize, t: usize) -> (usize, Vec<bool>) {
        let side = n * scale;
        let mut black = vec![false; side * side];
        for my in 0..n {
            for mx in 0..n {
                if dark[my * n + mx] {
                    let (tx, ty) = symmetry(t, n, (mx, my));
                    for py in ty * scale..(ty + 1) * scale {
                        black[py * side + tx * scale..py * side + (tx + 1) * scale].fill(true);
                    }
                }
            }
        }
        (side, black)
    }

    /// Three finder patterns at the corners of a symbol: the top-left
    /// module of each, and the modules of the square.
    fn three_finders() -> (usize, [(usize, usize); 3], Vec<bool>) {
        const N: usize = 22;
        let origins = [(2, 2), (13, 2), (2, 13)];
        let mut dark = vec![false; N * N];
        for (ox, oy) in origins {
            for dy in 0..7 {
                for dx in 0..7 {
                    let ring = dx == 0 || dy == 0 || dx == 6 || dy == 6;
                    let stone = (2..5).contains(&dx) && (2..5).contains(&dy);
                    dark[(oy + dy) * N + ox + dx] = ring || stone;
                }
            }
        }
        (N, origins, dark)
    }

    #[test]
    fn three_finders_at_every_scale_turn_and_mirror() {
        let (n, origins, dark) = three_finders();
        for scale in 1..=20 {
            for t in 0..8 {
                let (side, black) = render(&dark, n, scale, t);
                let mut b = Bitmap::new(side, side, black.clone()).unwrap();
                let caps = find_capstones(&mut b);
                let what = format!("scale {scale}, symmetry {t}");
                assert_eq!(caps.len(), 3, "{what}");
                let mut ring_pixels = 0;
                for (ox, oy) in origins {
                    // the pattern's square in pixels, after the symmetry
                    let a = symmetry(t, n, (ox, oy));
                    let b6 = symmetry(t, n, (ox + 6, oy + 6));
                    let (x0, x1) = (a.0.min(b6.0) * scale, (a.0.max(b6.0) + 1) * scale - 1);
                    let (y0, y1) = (a.1.min(b6.1) * scale, (a.1.max(b6.1) + 1) * scale - 1);
                    let centre = ((x0 + x1) as f64 / 2.0, (y0 + y1) as f64 / 2.0);
                    let cap = caps
                        .iter()
                        .find(|c| {
                            (f64::from(c.center.x) - centre.0).abs() <= 0.5
                                && (f64::from(c.center.y) - centre.1).abs() <= 0.5
                        })
                        .unwrap_or_else(|| panic!("{what}: no pattern at {centre:?}: {caps:?}"));
                    // its corners are the square's, in some order
                    let mut found: Vec<_> = cap.corners.iter().map(|p| (p.x, p.y)).collect();
                    found.sort_unstable();
                    let (x0, x1, y0, y1) = (x0 as i32, x1 as i32, y0 as i32, y1 as i32);
                    assert_eq!(found, [(x0, y0), (x0, y1), (x1, y0), (x1, y1)], "{what}");
                    // the ring, every pixel of it and nothing more, is claimed
                    for y in y0..=y1 {
                        for x in x0..=x1 {
                            let (mx, my) = ((x - x0) / scale as i32, (y - y0) / scale as i32);
                            let ring = mx == 0 || my == 0 || mx == 6 || my == 6;
                            let claimed = b.is_claimed(x as usize, y as usize);
                            assert_eq!(claimed, ring, "{what}: pixel {x},{y}");
                            ring_pixels += usize::from(claimed);
                        }
                    }
                }
                let claimed = (0..side * side)
                    .filter(|&i| b.is_claimed(i % side, i / side))
                    .count();
                assert_eq!(claimed, ring_pixels, "{what}: a claim outside the rings");
                assert_eq!(claimed, 3 * 24 * scale * scale, "{what}");
                same_as_rqrr(side, side, &black, &what);
            }
        }
    }

    #[test]
    fn one_value_planes_have_no_finder() {
        let sizes = [
            (1, 1),
            (1, 7),
            (7, 1),
            (2, 2),
            (7, 7),
            (64, 64),
            (1, 2048),
            (2048, 1),
            (333, 2048),
            (2048, 2048),
        ];
        for (width, height) in sizes {
            for black in [false, true] {
                let mut b = Bitmap::new(width, height, vec![black; width * height]).unwrap();
                assert_eq!(find_capstones(&mut b), [], "{width}×{height} {black}");
                // nothing was asked: a uniform row has a single run
                assert_eq!(b.regions(), 0, "{width}×{height} {black}");
            }
        }
        // planes without a pixel
        for (width, height) in [(0, 0), (0, 5), (5, 0)] {
            let mut b = Bitmap::new(width, height, Vec::new()).unwrap();
            assert_eq!(find_capstones(&mut b), []);
        }
    }

    // ---- against rqrr ----

    /// The plane's finders, compared three ways.
    ///
    /// 1. The port against the reference copy of rqrr's code: the same
    ///    patterns in the same order, with the same corners and centres and
    ///    the same bits in every perspective coefficient; the same rings
    ///    claimed, pixel for pixel.
    /// 2. The reference copy against the rqrr dependency, through what rqrr
    ///    exposes: its plane after `detect_grids`. Its claimed rings
    ///    (colour 2) must be the copy's; and when rqrr found no grid, its
    ///    grid stage never touched the plane (it validates candidate groups
    ///    on clones), so every byte must be the copy's, the region labels
    ///    and the 251-entry cache's evictions included.
    /// 3. The port's claimed rings against the dependency's colour 2,
    ///    directly.
    ///
    /// Returns the number of patterns, and how rqrr's grid stage ended:
    /// `Some(grids)`, or `None` where it panicked (after the finders).
    fn same_as_rqrr(
        width: usize,
        height: usize,
        black: &[bool],
        what: &str,
    ) -> (usize, Option<usize>) {
        let mut port_plane = Bitmap::new(width, height, black.to_vec()).unwrap();
        let port = find_capstones(&mut port_plane);
        let mut reference = PreparedImage::from_bitmap(width, height, black);
        let expected = reference.capstones();
        assert_eq!(port.len(), expected.len(), "{what}: pattern count");
        for (i, (p, e)) in port.iter().zip(&expected).enumerate() {
            let pair = |p: Point| (p.x, p.y);
            let corners = e.corners.map(|c| (c.x, c.y));
            assert_eq!(p.corners.map(pair), corners, "{what}: pattern {i} corners");
            assert_eq!(
                pair(p.center),
                (e.center.x, e.center.y),
                "{what}: pattern {i} centre"
            );
            let bits = e.c.0.map(f64::to_bits);
            assert_eq!(
                p.c.0.map(f64::to_bits),
                bits,
                "{what}: pattern {i} perspective"
            );
        }
        let rqrr = rqrr_plane(width, height, black);
        for y in 0..height {
            for x in 0..width {
                let colour = reference.pixel(x, y);
                let claimed = port_plane.is_claimed(x, y);
                assert_eq!(claimed, colour == 2, "{what}: claimed at {x},{y}");
                if let Some((pixels, grids)) = &rqrr {
                    let theirs = pixels[y * width + x];
                    assert_eq!(theirs == 2, claimed, "{what}: rqrr's claim at {x},{y}");
                    if *grids == Some(0) {
                        assert_eq!(theirs, colour, "{what}: rqrr's colour at {x},{y}");
                    }
                }
            }
        }
        (port.len(), rqrr.and_then(|(_, grids)| grids))
    }

    /// The rqrr dependency's plane after `detect_grids`, and its grid count
    /// (`None` where it panicked).
    #[cfg(feature = "engine-rqrr")]
    #[allow(clippy::type_complexity)]
    fn rqrr_plane(width: usize, height: usize, black: &[bool]) -> Option<(Vec<u8>, Option<usize>)> {
        use std::panic::{AssertUnwindSafe, catch_unwind};
        let mut prepared =
            rqrr::PreparedImage::prepare_from_bitmap(width, height, |x, y| black[y * width + x]);
        let grids = catch_unwind(AssertUnwindSafe(|| prepared.detect_grids().len())).ok();
        let pixels = (0..height)
            .flat_map(|y| (0..width).map(move |x| (x, y)))
            .map(|(x, y)| u8::from(prepared.get_pixel_at(x, y)))
            .collect();
        Some((pixels, grids))
    }

    #[cfg(not(feature = "engine-rqrr"))]
    #[allow(clippy::type_complexity)]
    fn rqrr_plane(_: usize, _: usize, _: &[bool]) -> Option<(Vec<u8>, Option<usize>)> {
        None
    }

    /// A QR Code's modules (`qrcode` crate) with a four-module quiet zone.
    fn symbol(payload: &[u8], version: i16, ec: qrcode::EcLevel) -> (usize, Vec<bool>) {
        let code =
            qrcode::QrCode::with_version(payload, qrcode::Version::Normal(version), ec).unwrap();
        let width = code.width();
        let n = width + 8;
        let mut dark = vec![false; n * n];
        for (i, color) in code.to_colors().iter().enumerate() {
            dark[(i / width + 4) * n + i % width + 4] = *color == qrcode::Color::Dark;
        }
        (n, dark)
    }

    #[test]
    fn qr_symbols_find_rqrrs_patterns() {
        let mut patterns = 0;
        let mut planes = 0;
        for (version, payload) in [
            (1, &b"rqrr"[..]),
            (2, b"https://example.com/v2"),
            (7, b"QR grid port: seven"),
            (20, b"a larger symbol with many alignment patterns"),
        ] {
            let (n, dark) = symbol(payload, version, qrcode::EcLevel::M);
            for scale in [1, 2, 3, 5] {
                for t in 0..8 {
                    let (side, black) = render(&dark, n, scale, t);
                    let what = format!("v{version} at {scale} px, symmetry {t}");
                    let (found, _) = same_as_rqrr(side, side, &black, &what);
                    assert!(found >= 3, "{what}: {found} patterns");
                    patterns += found;
                    planes += 1;
                }
            }
        }
        assert_eq!(planes, 128);
        assert!(patterns >= 3 * 128, "{patterns}");
    }

    /// A texture of runs: black and white runs of `base` pixels, or of
    /// three times that one time in four, give or take a pixel once `base`
    /// passes 1; each row repeated 1 to `base` times. Rich in candidate
    /// patterns, and in rings and stones that are not one.
    fn runs_texture(width: usize, height: usize, base: usize, seed: u64) -> Vec<bool> {
        let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        let mut next = move |n: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state % n as u64) as usize
        };
        let mut black = Vec::with_capacity(width * height);
        while black.len() < width * height {
            let mut row = Vec::with_capacity(width);
            let mut colour = next(2) == 0;
            while row.len() < width {
                let run = if next(4) == 0 { 3 * base } else { base };
                let run = if base > 1 { run + next(3) - 1 } else { run };
                row.extend(std::iter::repeat_n(colour, run));
                colour = !colour;
            }
            row.truncate(width);
            for _ in 0..=next(base) {
                black.extend_from_slice(&row);
            }
        }
        black.truncate(width * height);
        black
    }

    #[test]
    fn textures_find_rqrrs_patterns_and_evict_as_rqrr_does() {
        // runs of 1 to 3 pixels: many candidate patterns, hundreds of
        // regions labelled, so rqrr's 251-entry cache evicts and relabels
        let mut patterns = 0;
        let mut regions = 0;
        for seed in 0..12_u64 {
            let (width, height) = (97 + 31 * seed as usize, 61 + 17 * seed as usize);
            let base = 1 + seed as usize % 3;
            let black = runs_texture(width, height, base, seed);
            let what = format!("blocks {width}×{height} seed {seed}");
            patterns += same_as_rqrr(width, height, &black, &what).0;
            let mut b = Bitmap::new(width, height, black).unwrap();
            find_capstones(&mut b);
            regions = regions.max(b.regions());
        }
        assert!(patterns > 0, "no pattern in any texture");
        assert!(
            regions > 251,
            "rqrr's cache never filled: {regions} regions"
        );
    }

    #[test]
    fn many_regions_widen_the_labels_mid_scan() {
        // isolated 1:1:3:1:1 runs (white rows between them): each crossing
        // labels its right band and its stone (256 labels a row), and no
        // ring is whole, so the 65 534 narrow labels run out before the
        // last rows, where a real finder pattern is still found as rqrr
        // finds it
        let width = 1_024;
        let motif = [true, false, true, true, true, false, true, false];
        let rows: usize = 260;
        let mut black = Vec::new();
        for _ in 0..rows {
            black.extend((0..width).map(|x| motif[x % 8]));
            black.extend(std::iter::repeat_n(false, width));
        }
        let finder = [
            "#######", "#.....#", "#.###.#", "#.###.#", "#.###.#", "#.....#", "#######",
        ];
        for line in finder {
            let mut row = vec![false; width];
            for (x, px) in line.bytes().enumerate() {
                row[500 + x] = px == b'#';
            }
            black.extend(row);
        }
        black.extend(std::iter::repeat_n(false, width));
        let height = black.len() / width;
        let mut b = Bitmap::new(width, height, black.clone()).unwrap();
        let caps = find_capstones(&mut b);
        assert_eq!(b.label_bytes(), 4, "{} regions", b.regions());
        assert_eq!(caps.len(), 1);
        let top = i32::try_from(2 * rows).unwrap();
        assert_eq!(caps[0].center, Point { x: 503, y: top + 3 });
        same_as_rqrr(width, height, &black, "widened mid-scan");
    }

    /// rqrr's four finder test images (`src/test_data/cap*.png`, 18 × 18,
    /// black on white), as text.
    const CAP: [&str; 18] = [
        "..................",
        "..................",
        "..#######.........",
        "..###########.....",
        "..##...########...",
        "..##........###...",
        "..##..##.....##...",
        "..##..#####..##...",
        "..##..#####..##...",
        "..##..#####..##...",
        "..##..#####..##...",
        "..##..##.....##...",
        "..##........###...",
        "..##...########...",
        "..###########.....",
        "..#######.........",
        "..................",
        "..................",
    ];

    /// `CAP` with the rows that differ in `cap_connect.png`,
    /// `cap_disconnect.png` and `cap_size.png` replaced.
    fn cap_variant(name: &str) -> Vec<&'static str> {
        let mut rows = CAP.to_vec();
        let changes: &[(usize, &'static str)] = match name {
            "cap_connect" => &[(11, "..##..#####..##..."), (12, "..##...####.###...")],
            "cap_disconnect" => &[
                (2, "..######.........."),
                (3, "..######.####....."),
                (4, "..##...#.######..."),
                (13, "..##...##.#####..."),
                (14, "..#######.###....."),
                (15, "..#######........."),
            ],
            "cap_size" => &[
                (8, "..##.........##..."),
                (9, "..##.........##..."),
                (10, "..##.........##..."),
                (11, "..##.........##..."),
                (12, "..##.........##..."),
                (13, "..##..#########..."),
                (14, "..#############..."),
                (15, "..#########......."),
            ],
            _ => &[],
        };
        for &(row, line) in changes {
            rows[row] = line;
        }
        rows
    }

    #[cfg(feature = "engine-rqrr")]
    fn greyscale_capstones(rows: &[&str]) -> Vec<super::CapStone> {
        // rqrr's tests threshold the image (`prepare_from_greyscale`); the
        // adapter's `binarize` is that threshold, bit for bit
        use crate::engine::rqrr_engine::binarize;
        use crate::input::LumaImage;
        let (width, height, black) = plane(rows);
        let luma = black.iter().map(|&b| if b { 0 } else { 255 }).collect();
        let luma = LumaImage::new(luma, width as u32, height as u32);
        let black = binarize(&luma);
        same_as_rqrr(width, height, &black, "rqrr test image");
        let mut b = Bitmap::new(width, height, black).unwrap();
        find_capstones(&mut b)
    }

    #[cfg(feature = "engine-rqrr")]
    #[test]
    fn rqrr_cap_images() {
        // rqrr's `test_cap`, `test_cap_connected`, `test_cap_disconnected`
        // and `test_cap_size`: one finder, then the stone joined to the
        // ring, the ring cut, and a stone too large
        assert_eq!(greyscale_capstones(&CAP).len(), 1);
        for name in ["cap_connect", "cap_disconnect", "cap_size"] {
            assert_eq!(greyscale_capstones(&cap_variant(name)).len(), 0, "{name}");
        }
    }

    /// A fixture's luma plane at most `side` pixels on its longer side, as
    /// the ladder hands it to the engines (`inverted`: its negative, as the
    /// ladder also does), binarized by the adapter.
    #[cfg(feature = "engine-rqrr")]
    fn fixture_plane(path: &str, side: u32, inverted: bool) -> (usize, usize, Vec<bool>) {
        use crate::engine::rqrr_engine::binarize;
        use crate::input::{ImageInput, Limits};
        use crate::transform::{downscale_to, invert, normalize};
        let file = format!("{}/../../fixtures/{path}", env!("CARGO_MANIFEST_DIR"));
        let bytes = std::fs::read(&file).unwrap();
        let planes = normalize(&ImageInput::encoded(&bytes), &Limits::default()).unwrap();
        let mut luma = downscale_to(&planes.luma, side);
        if inverted {
            luma = invert(&luma);
        }
        let (width, height) = (luma.width() as usize, luma.height() as usize);
        (width, height, binarize(&luma))
    }

    #[cfg(feature = "engine-rqrr")]
    #[test]
    fn fixtures_find_rqrrs_patterns() {
        // a spread of the corpus at the pyramid's side: clean, styled,
        // damaged, photographed, rotated, two symbols in one image
        let fixtures = [
            "clean/gen_v10_h.png",
            "clean/builder-default-rounded-1024.png",
            "artistic/OK_1069ms_85_8b6a54b3.png",
            "artistic/builder-template-hearts-web-1024.png",
            "degraded/logo-occluded-rescue.png",
            "degraded/exif6-rotated-qr.jpg",
            "degraded/FAIL_1491ms_0_584c998c.png",
            "retail/r34-ean13-qr-dl-qr-url.png",
        ];
        let found: Vec<usize> = fixtures
            .iter()
            .map(|path| {
                let (width, height, black) = fixture_plane(path, 512, false);
                same_as_rqrr(width, height, &black, path).0
            })
            .collect();
        // the comparison is the contract; the counts only show it compared
        // patterns, three or more where a whole symbol is plain to see
        println!("{found:?}");
        assert!(found.iter().filter(|&&n| n >= 3).count() >= 4, "{found:?}");
        assert!(found.iter().sum::<usize>() >= 12, "{found:?}");
    }

    /// The label plane on the engines' largest planes (2048 × 2048): how
    /// many regions a scan labels on run textures and on noise, and whether
    /// the narrow labels hold them. A measurement: it prints.
    #[test]
    #[ignore = "a measurement at 2048 px: prints what it saw"]
    fn label_plane_at_the_engines_side() {
        let side = 2_048;
        let mut planes: Vec<(String, Vec<bool>)> = (1..=3)
            .map(|base| {
                (
                    format!("runs of {base} and {}", 3 * base),
                    runs_texture(side, side, base, 7),
                )
            })
            .collect();
        for density in [3_u64, 5, 7] {
            let mut state = 0x2545_F491_4F6C_DD1D_u64;
            let noise = (0..side * side)
                .map(|_| {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    state % 10 < density
                })
                .collect();
            planes.push((format!("noise {density}0 % black"), noise));
        }
        for (name, black) in planes {
            let mut b = Bitmap::new(side, side, black).unwrap();
            let found = find_capstones(&mut b).len();
            println!(
                "{name}: {} regions labelled, {found} patterns, {} bytes a label",
                b.regions(),
                b.label_bytes()
            );
        }
    }

    /// Every image fixture, at the pyramid's side and at the engines' side,
    /// as it is and inverted, against rqrr; prints what it saw.
    #[cfg(feature = "engine-rqrr")]
    #[test]
    #[ignore = "the whole corpus at 2048 px: run locally and at release"]
    fn every_fixture_finds_rqrrs_patterns() {
        let root = format!("{}/../../fixtures", env!("CARGO_MANIFEST_DIR"));
        let mut paths = Vec::new();
        let mut dirs = vec![std::path::PathBuf::from(&root)];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    dirs.push(path);
                } else if path.extension().is_some_and(|e| {
                    ["png", "jpg", "jpeg", "webp", "gif"].contains(&e.to_str().unwrap_or(""))
                }) {
                    paths.push(
                        path.strip_prefix(&root)
                            .unwrap()
                            .to_string_lossy()
                            .into_owned(),
                    );
                }
            }
        }
        paths.sort();
        let (mut planes, mut patterns, mut panics, mut widened) = (0, 0, 0, 0);
        let mut most_regions = (0, String::new());
        for path in &paths {
            for (side, inverted) in [(512, false), (2_048, false), (512, true), (2_048, true)] {
                let (width, height, black) = fixture_plane(path, side, inverted);
                let what = format!("{path} at {side}, inverted {inverted}");
                let (found, grids) = same_as_rqrr(width, height, &black, &what);
                planes += 1;
                patterns += found;
                panics += usize::from(grids.is_none());
                let mut b = Bitmap::new(width, height, black).unwrap();
                find_capstones(&mut b);
                widened += usize::from(b.label_bytes() == 4);
                if b.regions() > most_regions.0 {
                    most_regions = (b.regions(), what);
                }
            }
        }
        println!(
            "{} fixtures, {planes} planes, {patterns} patterns, {panics} rqrr grid-stage \
             panics, {widened} planes widened, most regions {} ({})",
            paths.len(),
            most_regions.0,
            most_regions.1
        );
    }
}
