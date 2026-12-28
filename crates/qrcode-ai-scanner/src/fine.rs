//! Where a picture larger than its working plane may hold codes too fine for
//! that plane (07-pipeline property 12).
//!
//! The engines read a picture at the size of the working plane at most. A code
//! that covers a small part of a large photograph can have modules of a pixel
//! and a half there: the plane still shows that a code is drawn, by its finder
//! patterns or by its bars, and no longer what it says. The picture itself
//! does. Reading it whole takes as long as the walk that came before; the
//! places named here are a hundredth of it, in one large picture of six.
//!
//! Nothing is read here. Two drawings name a place, outside the codes read:
//!
//! - a finder pattern of modules of [`FINE`] pixels at most, one that the
//!   walk's own reader found and left in no code, or one a row crosses
//!   ([`crate::beside`]): what one QR Code can cover around it is looked at;
//! - bars, as [`crate::beside`] tells them from print, of [`CHANGES`] changes of
//!   light or more in 64 pixels.

use std::cmp::Ordering;
use std::ops::ControlFlow;

use crate::beside::{self, Area, Finder};
use crate::input::LumaImage;
use crate::report::Point;

/// The pixels of the plane that a module has at most: one of more reads there
/// as well as in the picture.
const FINE: f32 = 3.0;

/// The modules around the middle of a finder pattern that are looked at, on
/// each side: a QR Code of version 4 goes from one of its corner patterns 29.5
/// modules on. The place of a larger one is that of its three patterns
/// together, where they show and their places meet: the patterns of version
/// `v` are `4 v + 10` modules apart, so up to version 13. The places of a
/// larger code hold a part of it each, and it is rarely read there.
const AROUND: f32 = 32.0;

/// Rows from one looked at for finder patterns to the next: the middle of one
/// is three modules high, so three rows where a module takes a single pixel.
const ROWS: usize = 2;

/// The changes of light of bars too fine for the plane, in 64 of its pixels: a
/// bar or a space of five pixels and a third at most.
const CHANGES: u32 = 12;

/// The ground kept at both ends of bars, in pixels: a word of
/// [`crate::beside`]'s lines, which say no better where bars end.
const ALONG: f32 = 64.0;

/// A box of the plane, in its pixels, inside it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Place {
    pub(crate) low: Point,
    pub(crate) high: Point,
    /// Bars show there; else a finder pattern does.
    pub(crate) bars: bool,
}

impl Place {
    fn meets(&self, other: &Self) -> bool {
        self.bars == other.bars
            && self.low.x <= other.high.x
            && other.low.x <= self.high.x
            && self.low.y <= other.high.y
            && other.low.y <= self.high.y
    }

    fn joined(self, other: Self) -> Self {
        Self {
            low: Point {
                x: self.low.x.min(other.low.x),
                y: self.low.y.min(other.low.y),
            },
            high: Point {
                x: self.high.x.max(other.high.x),
                y: self.high.y.max(other.high.y),
            },
            bars: self.bars,
        }
    }

    fn area(&self) -> f32 {
        (self.high.x - self.low.x) * (self.high.y - self.low.y)
    }

    /// The order they are read in: finder patterns before bars, the smallest
    /// first, then from the top and from the left.
    fn order(&self, other: &Self) -> Ordering {
        (self.bars.cmp(&other.bars))
            .then(self.area().total_cmp(&other.area()))
            .then(self.low.y.total_cmp(&other.low.y))
            .then(self.low.x.total_cmp(&other.low.x))
    }
}

/// The places of `plane` that show a fine code outside those read at `read`,
/// each apart from the others of its kind. `left`: the finder patterns the
/// walk found and left in no code. `bars`: whether to look for bars too.
///
/// The points of `read`, on `plane`, are the outline of a matrix code or the
/// line a linear one was read along.
#[expect(
    clippy::cast_precision_loss,
    reason = "positions in an image of the engines' size"
)]
pub(crate) fn places(
    plane: &LumaImage,
    read: &[Vec<Point>],
    left: &[Finder],
    bars: bool,
) -> Vec<Place> {
    let areas: Vec<Area> = read.iter().filter_map(|place| Area::of(place)).collect();
    let end = (plane.width() as f32, plane.height() as f32);
    let mut found: Vec<Place> = Vec::new();
    let mut join = |low: (f32, f32), high: (f32, f32), bars| {
        let mut own = Place {
            low: Point {
                x: low.0.max(0.0),
                y: low.1.max(0.0),
            },
            high: Point {
                x: high.0.min(end.0),
                y: high.1.min(end.1),
            },
            bars,
        };
        while let Some(i) = found.iter().position(|other| other.meets(&own)) {
            own = own.joined(found.swap_remove(i));
        }
        found.push(own);
    };
    let mut around = |own: Finder| {
        if own.module <= FINE && !areas.iter().any(|area| area.holds(own.x, own.y)) {
            let far = AROUND * own.module;
            join(
                (own.x - far, own.y - far),
                (own.x + far, own.y + far),
                false,
            );
        }
    };
    left.iter().copied().for_each(&mut around);
    let _ = beside::finders(plane, ROWS, FINE, |own| {
        around(own);
        ControlFlow::<()>::Continue(())
    });
    if bars {
        let _ = beside::bars(plane, read, CHANGES, |[x, y], columns| {
            let (beside, above) = if columns { (0.0, ALONG) } else { (ALONG, 0.0) };
            join(
                (x.start as f32 - beside, y.start as f32 - above),
                (x.end as f32 + beside, y.end as f32 + above),
                true,
            );
            ControlFlow::<()>::Continue(())
        });
    }
    found.sort_by(Place::order);
    found
}

#[cfg(test)]
#[expect(clippy::cast_precision_loss, reason = "small drawn pages")]
mod tests {
    use super::*;

    const SIDE: u32 = 1024;

    /// A light page with the dark pixels `drawn` names.
    fn page(drawn: impl Fn(u32, u32) -> bool) -> LumaImage {
        let data = (0..SIDE * SIDE)
            .map(|i| if drawn(i % SIDE, i / SIDE) { 40 } else { 235 })
            .collect();
        LumaImage::new(data, SIDE, SIDE)
    }

    /// Whether the pixel (`x`, `y`) is dark in a finder pattern of `module`
    /// pixels a module, its corner at (`left`, `top`).
    fn finder(left: u32, top: u32, module: u32) -> impl Fn(u32, u32) -> bool {
        move |x, y| {
            let (Some(x), Some(y)) = (x.checked_sub(left), y.checked_sub(top)) else {
                return false;
            };
            let far = (x / module).abs_diff(3).max((y / module).abs_diff(3));
            far < 2 || far == 3
        }
    }

    /// Bars of `module` pixels a module over 192 modules from `left`, on `rows`.
    fn bars(left: u32, rows: std::ops::Range<u32>, module: u32) -> impl Fn(u32, u32) -> bool {
        // no run longer than three modules, as in a symbol
        let (mut state, mut modules) = (7u64, Vec::new());
        while modules.len() < 192 {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            let dark = modules.last().is_none_or(|&last: &bool| !last);
            modules.extend(std::iter::repeat_n(dark, 1 + (state >> 33) as usize % 3));
        }
        move |x, y| {
            rows.contains(&y)
                && (left..left + 192 * module).contains(&x)
                && modules[((x - left) / module) as usize]
        }
    }

    fn at(x: f32, y: f32) -> Point {
        Point { x, y }
    }

    fn left(x: f32, y: f32, module: f32) -> Finder {
        Finder { x, y, module }
    }

    /// The box of a place, and whether bars show there.
    fn boxes(places: &[Place]) -> Vec<([f32; 4], bool)> {
        let of = |own: &Place| ([own.low.x, own.low.y, own.high.x, own.high.y], own.bars);
        places.iter().map(of).collect()
    }

    /// What a page shows where nothing was read and nothing left.
    fn shown(plane: &LumaImage) -> Vec<([f32; 4], bool)> {
        boxes(&places(plane, &[], &[], true))
    }

    #[test]
    fn a_fine_finder_pattern_names_the_place_around_it() {
        // every row that crosses the middle puts it within a pixel
        let around = |found: &[([f32; 4], bool)], x: f32, y: f32, far: f32| {
            let [(place, false)] = found else {
                return false;
            };
            let sides = [x - far, y - far, x + far, y + far];
            place
                .iter()
                .zip(sides)
                .all(|(own, side)| (own - side).abs() <= 1.0)
        };
        // one row in two is looked at
        for top in [400, 401] {
            let found = shown(&page(finder(500, top, 2)));
            assert!(around(&found, 507.0, top as f32 + 7.0, 64.0), "{found:?}");
        }
        // and none is lost between them where a module takes a single pixel
        for top in 400..404 {
            let found = shown(&page(finder(500, top, 1)));
            assert!(around(&found, 503.5, top as f32 + 3.5, 32.0), "{found:?}");
        }
        // three pixels a module are fine and four are not
        let found = shown(&page(finder(500, 400, 3)));
        assert!(around(&found, 510.5, 410.5, 96.0), "{found:?}");
        assert_eq!(shown(&page(finder(500, 400, 4))), []);
        assert_eq!(shown(&page(|_, _| false)), []);
        // the place ends with the plane
        let found = shown(&page(finder(2, 1008, 2)));
        assert!(
            matches!(found[..], [([0.0, _, _, 1024.0], false)]),
            "{found:?}"
        );
    }

    #[test]
    fn a_pattern_the_walk_left_names_one_too() {
        let blank = page(|_, _| false);
        let own = |left: &[Finder]| boxes(&places(&blank, &[], left, true));
        let place = ([436.0, 236.0, 564.0, 364.0], false);
        assert_eq!(own(&[left(500.0, 300.0, 2.0)]), [place]);
        assert_eq!(own(&[left(500.0, 300.0, 3.0)]).len(), 1);
        assert_eq!(own(&[left(500.0, 300.0, 3.01)]), []);
    }

    #[test]
    fn what_was_read_names_none() {
        let outline = |x: f32, y: f32, side: f32| {
            vec![
                at(x, y),
                at(x + side, y),
                at(x + side, y + side),
                at(x, y + side),
            ]
        };
        let one = page(finder(500, 400, 2));
        let read = outline(500.0, 400.0, 100.0);
        let own = left(560.0, 460.0, 2.0);
        assert_eq!(places(&one, std::slice::from_ref(&read), &[own], true), []);
        let other = outline(700.0, 400.0, 100.0);
        assert_eq!(places(&one, &[other], &[], true).len(), 1);
        // bars read along a line are no bars left
        let own = page(bars(100, 200..360, 2));
        let line = vec![at(100.0, 280.0), at(484.0, 280.0)];
        assert_eq!(places(&own, &[line], &[], true), []);
    }

    #[test]
    fn fine_bars_name_the_place_that_shows_them() {
        let own = bars(192, 200..260, 2);
        let place = shown(&page(&own));
        // the words 3 to 8, on the lines that cross them, and a word more at
        // both ends
        assert_eq!(place, [([128.0, 200.0, 640.0, 256.0], true)]);
        let columns = shown(&page(|x, y| own(y, x)));
        assert_eq!(columns, [([200.0, 128.0, 256.0, 640.0], true)]);
        // no bars are asked for where one read has no place
        assert_eq!(places(&page(&own), &[], &[], false), []);
        // of five pixels a module, a word holds six changes or seven
        assert_eq!(shown(&page(bars(10, 200..260, 5))), []);
    }

    #[test]
    fn places_that_meet_are_one_and_the_smallest_comes_first() {
        let blank = page(|_, _| false);
        let own = |left: &[Finder]| boxes(&places(&blank, &[], left, true));
        // the third joins the two others, 140 pixels apart
        let (one, two) = (left(200.0, 200.0, 2.0), left(340.0, 200.0, 2.0));
        let apart = own(&[two, one]);
        let place = |x: f32| ([x - 64.0, 136.0, x + 64.0, 264.0], false);
        assert_eq!(apart, [place(200.0), place(340.0)]);
        let third = left(270.0, 200.0, 2.0);
        let all = ([136.0, 136.0, 404.0, 264.0], false);
        assert_eq!(own(&[one, two, third]), [all]);
        // a side in common is enough
        let near = left(328.0, 200.0, 2.0);
        assert_eq!(own(&[one, near]), [([136.0, 136.0, 392.0, 264.0], false)]);
        // the smallest first, whatever their order
        let small = left(700.0, 700.0, 1.0);
        let sizes: Vec<f32> = own(&[one, small])
            .iter()
            .map(|(b, _)| b[2] - b[0])
            .collect();
        assert_eq!(sizes, [64.0, 128.0]);
        // by their pixels, not by their sides: 192 by 64, then 115 by 115
        let row = [200.0, 264.0, 328.0].map(|x| left(x, 200.0, 1.0));
        let long = own(&[left(700.0, 700.0, 1.8), row[0], row[1], row[2]]);
        assert_eq!(long[0], ([168.0, 168.0, 360.0, 232.0], false));
        assert_eq!(long.len(), 2);
        // and the bars after them, which are of another kind where they meet
        let lines = page(bars(192, 200..260, 2));
        let both = places(&lines, &[], &[left(300.0, 230.0, 3.0)], true);
        assert_eq!(
            both.iter().map(|own| own.bars).collect::<Vec<_>>(),
            [false, true]
        );
    }

    #[test]
    fn places_of_one_size_come_from_the_top_and_from_the_left() {
        let blank = page(|_, _| false);
        let left = [(700.0, 300.0), (300.0, 700.0), (200.0, 300.0)];
        let own = left.map(|(x, y)| Finder { x, y, module: 1.0 });
        let found = places(&blank, &[], &own, true);
        let first = found.iter().map(|own| (own.low.x + 32.0, own.low.y + 32.0));
        assert!(first.eq([(200.0, 300.0), (700.0, 300.0), (300.0, 700.0)]));
    }
}
