//! The scanner's own QR grid detector: a port of rqrr 0.11.0's (quirc
//! lineage) that must find exactly the grids rqrr finds before it replaces
//! rqrr. Not wired yet: rqrr still detects every grid the scanner reads.
//!
//! - [`bitmap`]: the binarized plane and its regions, the 4-connected
//!   components of its black pixels, labelled when a question reaches them;
//! - [`finder`]: the finder patterns ("capstones") of a plane.
//!
//! Ported from rqrr 0.11.0: this file's [`Point`] and [`Perspective`] from
//! `src/identify/mod.rs` and `src/geometry.rs`. rqrr is (MIT OR Apache-2.0)
//! AND ISC, a Rust port of quirc (ISC); their notices are in
//! `THIRD-PARTY.md`. The port keeps rqrr's integer and `f64` operations in
//! rqrr's order, so that it computes the same values; where rqrr asserts (a
//! panic), it gives no value instead.

pub(crate) mod bitmap;
pub(crate) mod finder;
#[cfg(test)]
mod rqrr_reference;

/// A plane from rows of `#` (black) and anything else (white): its width,
/// height and pixels.
#[cfg(test)]
pub(crate) fn plane(rows: &[&str]) -> (usize, usize, Vec<bool>) {
    let width = rows.first().map_or(0, |row| row.len());
    assert!(rows.iter().all(|row| row.len() == width), "ragged plane");
    let black = rows
        .iter()
        .flat_map(|row| row.bytes().map(|b| b == b'#'))
        .collect();
    (width, rows.len(), black)
}

/// A pixel position, signed as rqrr's `Point`: perspective maps can land
/// outside the plane.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Point {
    /// Column.
    pub(crate) x: i32,
    /// Row.
    pub(crate) y: i32,
}

/// A perspective transform from a `w × h` rectangle of module coordinates
/// onto four points of the image: rqrr's `Perspective`, the eight
/// coefficients of a homography whose last one is 1.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Perspective(pub(crate) [f64; 8]);

impl Perspective {
    /// The transform taking `(0, 0)`, `(w, 0)`, `(w, h)` and `(0, h)` to
    /// `rect[0]` to `rect[3]`; `None` when either denominator is under
    /// `f64::EPSILON` (a quad folded over itself or flat).
    pub(crate) fn create(rect: &[Point; 4], w: f64, h: f64) -> Option<Self> {
        let x0 = f64::from(rect[0].x);
        let y0 = f64::from(rect[0].y);
        let x1 = f64::from(rect[1].x);
        let y1 = f64::from(rect[1].y);
        let x2 = f64::from(rect[2].x);
        let y2 = f64::from(rect[2].y);
        let x3 = f64::from(rect[3].x);
        let y3 = f64::from(rect[3].y);
        // rqrr's expressions term for term: a reassociation changes the last
        // bit, and a centre then rounds the other way
        let wden = w * (x2 * y3 - x3 * y2 + (x3 - x2) * y1 + x1 * (y2 - y3));
        let hden = h * (x2 * y3 + x1 * (y2 - y3) - x3 * y2 + (x3 - x2) * y1);

        if wden < f64::EPSILON || hden < f64::EPSILON {
            return None;
        }

        Some(Perspective([
            (x1 * (x2 * y3 - x3 * y2)
                + x0 * (-x2 * y3 + x3 * y2 + (x2 - x3) * y1)
                + x1 * (x3 - x2) * y0)
                / wden,
            -(x0 * (x2 * y3 + x1 * (y2 - y3) - x2 * y1) - x1 * x3 * y2
                + x2 * x3 * y1
                + (x1 * x3 - x2 * x3) * y0)
                / hden,
            x0,
            (y0 * (x1 * (y3 - y2) - x2 * y3 + x3 * y2)
                + y1 * (x2 * y3 - x3 * y2)
                + x0 * y1 * (y2 - y3))
                / wden,
            (x0 * (y1 * y3 - y2 * y3) + x1 * y2 * y3 - x2 * y1 * y3
                + y0 * (x3 * y2 - x1 * y2 + (x2 - x3) * y1))
                / hden,
            y0,
            (x1 * (y3 - y2) + x0 * (y2 - y3) + (x2 - x3) * y1 + (x3 - x2) * y0) / wden,
            (-x2 * y3 + x1 * y3 + x3 * y2 + x0 * (y1 - y2) - x3 * y1 + (x2 - x1) * y0) / hden,
        ]))
    }

    /// The pixel the module coordinate `(u, v)` maps to, rounded half away
    /// from zero. `None` where rqrr asserts: a coordinate outside `i32`, or
    /// not a number (a point mapped through the horizon).
    #[expect(
        clippy::cast_possible_truncation,
        reason = "both coordinates are whole and within i32 once checked"
    )]
    #[expect(
        clippy::many_single_char_names,
        reason = "rqrr's names, for a side-by-side reading"
    )]
    pub(crate) fn map(&self, u: f64, v: f64) -> Option<Point> {
        let c = &self.0;
        let den = c[6] * u + c[7] * v + 1.0;
        let x = ((c[0] * u + c[1] * v + c[2]) / den).round();
        let y = ((c[3] * u + c[4] * v + c[5]) / den).round();
        // rqrr's four assertions; a NaN fails them as it fails theirs
        let fits = |z: f64| z <= f64::from(i32::MAX) && z >= f64::from(i32::MIN);
        (fits(x) && fits(y)).then_some(Point {
            x: x as i32,
            y: y as i32,
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::rqrr_reference;
    use super::{Perspective, Point};

    fn quad(points: [(i32, i32); 4]) -> [Point; 4] {
        points.map(|(x, y)| Point { x, y })
    }

    #[test]
    fn a_square_maps_its_corners_and_centre() {
        let c =
            Perspective::create(&quad([(10, 20), (16, 20), (16, 26), (10, 26)]), 7.0, 7.0).unwrap();
        // the corners land on (0, 0)…(7, 7) scaled by 6 / 7
        assert_eq!(c.map(0.0, 0.0), Some(Point { x: 10, y: 20 }));
        assert_eq!(c.map(7.0, 0.0), Some(Point { x: 16, y: 20 }));
        assert_eq!(c.map(7.0, 7.0), Some(Point { x: 16, y: 26 }));
        assert_eq!(c.map(0.0, 7.0), Some(Point { x: 10, y: 26 }));
        assert_eq!(c.map(3.5, 3.5), Some(Point { x: 13, y: 23 }));
        // an affine map: no perspective terms
        assert_eq!((c.0[6], c.0[7]), (0.0, 0.0));
        assert_eq!((c.0[2], c.0[5]), (10.0, 20.0));
    }

    #[test]
    fn half_coordinates_round_away_from_zero() {
        // a 7-pixel square: module 3.5 is pixel 3.5 exactly
        let c = Perspective::create(&quad([(0, 0), (7, 0), (7, 7), (0, 7)]), 7.0, 7.0).unwrap();
        assert_eq!(c.map(3.5, 3.5), Some(Point { x: 4, y: 4 }));
        assert_eq!(c.map(-3.5, -3.5), Some(Point { x: -4, y: -4 }));
        assert_eq!(c.map(2.5, -0.5), Some(Point { x: 3, y: -1 }));
    }

    #[test]
    fn flat_and_folded_quads_have_no_perspective() {
        // every corner on one line, or the quad listed counter-clockwise
        // (both denominators negative): rqrr refuses both
        for rect in [
            quad([(0, 0), (5, 0), (10, 0), (15, 0)]),
            quad([(0, 0), (0, 7), (7, 7), (7, 0)]),
            quad([(3, 3); 4]),
        ] {
            assert_eq!(Perspective::create(&rect, 7.0, 7.0), None, "{rect:?}");
        }
        // a zero-width target rectangle has a zero denominator too
        let square = quad([(0, 0), (7, 0), (7, 7), (0, 7)]);
        assert_eq!(Perspective::create(&square, 0.0, 7.0), None);
        assert_eq!(Perspective::create(&square, 7.0, 0.0), None);
    }

    #[test]
    fn a_denominator_of_exactly_epsilon_is_kept() {
        // rqrr refuses a denominator under f64::EPSILON, not one equal to
        // it: on the unit square both denominators are the target's sides
        let unit = quad([(0, 0), (1, 0), (1, 1), (0, 1)]);
        let at_epsilon = [(f64::EPSILON, 7.0), (7.0, f64::EPSILON)];
        for (w, h) in at_epsilon {
            assert!(Perspective::create(&unit, w, h).is_some(), "{w} × {h}");
            assert!(rqrr_reference::Perspective::create(&in_reference(unit), w, h).is_some());
        }
        let under = f64::EPSILON / 2.0;
        assert_eq!(Perspective::create(&unit, under, 7.0), None);
        assert_eq!(Perspective::create(&unit, 7.0, under), None);
    }

    fn in_reference(rect: [Point; 4]) -> [rqrr_reference::Point; 4] {
        rect.map(|p| rqrr_reference::Point { x: p.x, y: p.y })
    }

    #[test]
    fn a_map_out_of_range_or_through_the_horizon_has_no_point() {
        // where rqrr asserts, the port gives no point
        let c = Perspective::create(&quad([(0, 0), (7, 0), (7, 7), (0, 7)]), 7.0, 7.0).unwrap();
        assert_eq!(c.map(f64::NAN, 0.0), None);
        assert_eq!(c.map(0.0, f64::INFINITY), None);
        assert_eq!(c.map(3e9, 0.0), None, "past i32::MAX");
        assert_eq!(c.map(-3e9, 0.0), None, "past i32::MIN");
        assert_eq!(c.map(0.0, 3e9), None, "y past i32::MAX");
        assert_eq!(c.map(0.0, -3e9), None, "y past i32::MIN");
        // the bounds themselves are kept: i32::MAX and i32::MIN are whole
        let wide = Perspective([1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0]);
        let (max, min) = (f64::from(i32::MAX), f64::from(i32::MIN));
        assert_eq!(
            wide.map(max, min),
            Some(Point {
                x: i32::MAX,
                y: i32::MIN
            })
        );
        assert_eq!(
            wide.map(min, max),
            Some(Point {
                x: i32::MIN,
                y: i32::MAX
            })
        );
        // a point on the horizon: the denominator is zero, the map infinite
        let tilted = Perspective([1.0, 0.0, 0.0, 0.0, 1.0, 0.0, -1.0, 0.0]);
        assert_eq!(tilted.map(1.0, 1.0), None);
        assert_eq!(tilted.map(0.5, 1.0), Some(Point { x: 1, y: 2 }));
    }

    /// A deterministic spread of quads: convex, skewed, folded and flat.
    fn quads() -> Vec<[Point; 4]> {
        let mut state = 0x9E37_79B9_u32;
        let mut next = move |span: i32| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            i32::try_from(state >> 8).unwrap() % span
        };
        let mut quads = Vec::new();
        for _ in 0..4_000 {
            let (cx, cy, r) = (next(4_000), next(4_000), 1 + next(300));
            quads.push([
                Point {
                    x: cx - r + next(r + 1),
                    y: cy - r + next(r + 1),
                },
                Point {
                    x: cx + r - next(r + 1),
                    y: cy - r + next(r + 1),
                },
                Point {
                    x: cx + r - next(r + 1),
                    y: cy + r - next(r + 1),
                },
                Point {
                    x: cx - r + next(r + 1),
                    y: cy + r - next(r + 1),
                },
            ]);
            quads.push([0, 1, 2, 3].map(|_| Point {
                x: next(64),
                y: next(64),
            }));
        }
        quads
    }

    #[test]
    fn create_and_map_equal_rqrrs_bit_for_bit() {
        // the reference copy runs rqrr's own expressions: every coefficient
        // must carry the same bits, every mapped point the same pixel
        let (mut created, mut refused) = (0, 0);
        for rect in quads() {
            let reference = rqrr_reference::Perspective::create(&in_reference(rect), 7.0, 7.0);
            let port = Perspective::create(&rect, 7.0, 7.0);
            match (port, reference) {
                (Some(port), Some(reference)) => {
                    created += 1;
                    assert_eq!(port.0.map(f64::to_bits), reference.0.map(f64::to_bits));
                    for (u, v) in [(3.5, 3.5), (0.0, 0.0), (7.0, 7.0), (6.5, 0.5), (0.5, 6.5)] {
                        let expected = std::panic::catch_unwind(|| reference.map(u, v)).ok();
                        let mapped = port.map(u, v);
                        assert_eq!(
                            mapped.map(|p| (p.x, p.y)),
                            expected.map(|p| (p.x, p.y)),
                            "{rect:?} at ({u}, {v})"
                        );
                    }
                }
                (None, None) => refused += 1,
                (port, reference) => panic!("{rect:?}: {port:?} against {reference:?}"),
            }
        }
        assert!(
            created > 3_000 && refused > 1_000,
            "{created} created, {refused} refused"
        );
    }
}
