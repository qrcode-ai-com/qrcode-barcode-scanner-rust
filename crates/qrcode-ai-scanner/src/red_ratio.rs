//! The red a symbol sends back, estimated from the picture (spec/01
//! § Occurrences, `red_ratio`).
//!
//! One number per printed copy: the red of its dark part over the red of its
//! light part, in linear light. Both parts are read where a reader measured
//! the copy, on the pixels the caller gave, before any grey conversion of
//! their red. A ratio of two reflections cancels the exposure of the picture
//! and the colour of the lamp, which a difference of the two does not.
//!
//! It is an estimate from a picture, never a measure of ink: the red of a
//! picture is a wide band, and an ink can reflect the light at its far end
//! while the band as a whole stays dark. The module states no threshold and
//! nothing in the engine reads its number: detections, score and hints are
//! the same without it.

use crate::engine::occurrence::{Footprint, Kind};
use crate::report::Point;
use crate::transform::{SourcePlanes, otsu_level};

/// Points a side of a quad is sampled at, at most: 1,369 for a symbol. The
/// numbers taken from them are medians of a quarter of each part, which 64
/// points a side did not measure better on 1,368 drawn symbols. Prime, so
/// that no symbol has all its points on the edges of its modules, as 32
/// points on the 64 modules of a Data Matrix would be.
const QUAD_POINTS: u16 = 37;

/// Points a scan line is sampled at, at most, on each of its rows.
const LINE_POINTS: u16 = 512;

/// The rows read for a scan line: its own and two on each side, one pixel
/// apart, so that one scratched or noisy row does not decide.
const ROWS: [f32; 5] = [-2.0, -1.0, 0.0, 1.0, 2.0];

/// Fewest pixels the median of a part is taken over.
const LEAST_PIXELS: usize = 8;

/// Fewest grey levels between the two parts: under it the picture does not
/// say which pixels are the dark ones (a symbol read in one colour channel
/// can have two parts of the same grey).
const LEAST_CONTRAST: u8 = 16;

/// Least red of the light part, out of 255. Under it both parts are without
/// red and their ratio is the noise of the picture: of 81 synthetic symbols
/// for each red, saved as JPEG (quality 60 to 90, colour at half size), some
/// darker than their ground read over 0.5 at a red of 0 and of 2, and none
/// from 4 on.
const LEAST_RED: u8 = 8;

/// The linear light of each sRGB value, as 16-bit integers (IEC 61966-2-1).
/// A table, so that every platform gives the same bits.
#[rustfmt::skip]
const LINEAR: [u16; 256] = [
    0, 20, 40, 60, 80, 99, 119, 139,
    159, 179, 199, 219, 241, 264, 288, 313,
    340, 367, 396, 427, 458, 491, 526, 562,
    599, 637, 677, 718, 761, 805, 851, 898,
    947, 997, 1048, 1101, 1156, 1212, 1270, 1330,
    1391, 1453, 1517, 1583, 1651, 1720, 1790, 1863,
    1937, 2013, 2090, 2170, 2250, 2333, 2418, 2504,
    2592, 2681, 2773, 2866, 2961, 3058, 3157, 3258,
    3360, 3464, 3570, 3678, 3788, 3900, 4014, 4129,
    4247, 4366, 4488, 4611, 4736, 4864, 4993, 5124,
    5257, 5392, 5530, 5669, 5810, 5953, 6099, 6246,
    6395, 6547, 6700, 6856, 7014, 7174, 7335, 7500,
    7666, 7834, 8004, 8177, 8352, 8528, 8708, 8889,
    9072, 9258, 9445, 9635, 9828, 10022, 10219, 10417,
    10619, 10822, 11028, 11235, 11446, 11658, 11873, 12090,
    12309, 12530, 12754, 12980, 13209, 13440, 13673, 13909,
    14146, 14387, 14629, 14874, 15122, 15371, 15623, 15878,
    16135, 16394, 16656, 16920, 17187, 17456, 17727, 18001,
    18277, 18556, 18837, 19121, 19407, 19696, 19987, 20281,
    20577, 20876, 21177, 21481, 21787, 22096, 22407, 22721,
    23038, 23357, 23678, 24002, 24329, 24658, 24990, 25325,
    25662, 26001, 26344, 26688, 27036, 27386, 27739, 28094,
    28452, 28813, 29176, 29542, 29911, 30282, 30656, 31033,
    31412, 31794, 32179, 32567, 32957, 33350, 33745, 34143,
    34544, 34948, 35355, 35764, 36176, 36591, 37008, 37429,
    37852, 38278, 38706, 39138, 39572, 40009, 40449, 40891,
    41337, 41785, 42236, 42690, 43147, 43606, 44069, 44534,
    45002, 45473, 45947, 46423, 46903, 47385, 47871, 48359,
    48850, 49344, 49841, 50341, 50844, 51349, 51858, 52369,
    52884, 53401, 53921, 54445, 54971, 55500, 56032, 56567,
    57105, 57646, 58190, 58737, 59287, 59840, 60396, 60955,
    61517, 62082, 62650, 63221, 63795, 64372, 64952, 65535,
];

/// One sampled pixel: its grey, as the readers saw it, and its red.
type Sample = (u8, u8);

/// The red of the dark part of the copy `footprint` over the red of its light
/// part, rounded to a thousandth. `None` when the picture has no colour, when
/// the footprint gives no line and no outline, when its pixels are too few or
/// too even to be parted, or when the light part has no red to compare with.
pub(crate) fn ratio(planes: &SourcePlanes, footprint: &Footprint) -> Option<f32> {
    let rgb = planes.rgb()?;
    let luma = planes.luma.data();
    let (width, height) = (planes.luma.width(), planes.luma.height());
    let mut samples: Vec<Sample> = Vec::with_capacity(ROWS.len() * usize::from(LINE_POINTS));
    let mut take = |x: f32, y: f32| {
        if let Some(at) = pixel(x, y, width, height)
            && let (Some(&grey), Some(&red)) = (luma.get(at), rgb.get(at * 3))
        {
            samples.push((grey, red));
        }
    };
    match (footprint.kind, footprint.points.as_slice()) {
        (Kind::Segment, &[from, to]) => along(from, to, &mut take),
        (Kind::Quad, &[first, second, third, fourth]) => {
            inside([first, second, third, fourth], &mut take);
        }
        _ => return None,
    }
    of_samples(&samples)
}

/// The index of the pixel that holds a point, when the image has one there.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "inside the image, whose sides Limits::max_dimension keeps exact in f32"
)]
fn pixel(x: f32, y: f32, width: u32, height: u32) -> Option<usize> {
    let within = x >= 0.0 && y >= 0.0 && x < width as f32 && y < height as f32;
    within.then(|| y as usize * width as usize + x as usize)
}

/// How many points to read over `length` pixels: one a pixel, at most `most`.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped to 1..=most before the cast"
)]
fn points_over(length: f32, most: u16) -> u16 {
    length.ceil().clamp(1.0, f32::from(most)) as u16
}

/// Reads the scan line from `from` to `to` and the rows beside it.
fn along(from: Point, to: Point, take: &mut dyn FnMut(f32, f32)) {
    let (dx, dy) = (to.x - from.x, to.y - from.y);
    let length = dx.hypot(dy);
    if length <= 0.0 {
        return;
    }
    let (across_x, across_y) = (-dy / length, dx / length);
    let points = points_over(length, LINE_POINTS);
    for row in ROWS {
        for step in 0..points {
            let t = (f32::from(step) + 0.5) / f32::from(points);
            take(
                from.x + dx * t + across_x * row,
                from.y + dy * t + across_y * row,
            );
        }
    }
}

/// Reads an even grid of points inside four corners, clockwise. The grid only
/// has to cover the symbol, so it follows the sides and not the perspective.
fn inside(corners: [Point; 4], take: &mut dyn FnMut(f32, f32)) {
    let [first, second, third, fourth] = corners;
    let side = |from: Point, to: Point| (to.x - from.x).hypot(to.y - from.y);
    let across = points_over(side(first, second).max(side(fourth, third)), QUAD_POINTS);
    let down = points_over(side(first, fourth).max(side(second, third)), QUAD_POINTS);
    // the middle of step `at` of `steps`, between two points
    let between = |from: Point, to: Point, at: u16, steps: u16| {
        let part = (f32::from(at) + 0.5) / f32::from(steps);
        Point {
            x: from.x + (to.x - from.x) * part,
            y: from.y + (to.y - from.y) * part,
        }
    };
    for row in 0..down {
        let left = between(first, fourth, row, down);
        let right = between(second, third, row, down);
        for column in 0..across {
            let at = between(left, right, column, across);
            take(at.x, at.y);
        }
    }
}

/// The ratio of the pixels read on one copy. The greys part them in two
/// (Otsu); the darkest quarter of the dark pixels and the lightest quarter of
/// the light ones are kept, the middle of the wide bars and modules, away from
/// the edges a blur mixes; the median red of each is compared.
fn of_samples(samples: &[Sample]) -> Option<f32> {
    let mut greys = [0u64; 256];
    for &(grey, _) in samples {
        greys[usize::from(grey)] += 1;
    }
    let level = otsu_level(&greys);
    let dark: u64 = greys[..=usize::from(level)].iter().sum();
    let light: u64 = greys[usize::from(level) + 1..].iter().sum();
    // the grey that a quarter of each part, at least, does not pass
    let darkest = (0..=level).find({
        let mut seen = 0;
        move |&grey| {
            seen += greys[usize::from(grey)];
            seen * 4 >= dark
        }
    })?;
    let lightest = (level.checked_add(1)?..=u8::MAX).rev().find({
        let mut seen = 0;
        move |&grey| {
            seen += greys[usize::from(grey)];
            seen * 4 >= light
        }
    })?;
    if lightest - darkest < LEAST_CONTRAST {
        return None;
    }
    let of_dark = median(samples.iter().filter(|s| s.0 <= darkest).map(|s| s.1))?;
    let of_light = median(samples.iter().filter(|s| s.0 >= lightest).map(|s| s.1))?;
    if of_light < LEAST_RED {
        return None;
    }
    let ratio = f32::from(LINEAR[usize::from(of_dark)]) / f32::from(LINEAR[usize::from(of_light)]);
    Some((ratio * 1000.0).round() / 1000.0)
}

/// The lower median of red values, `None` under [`LEAST_PIXELS`].
fn median(reds: impl Iterator<Item = u8>) -> Option<u8> {
    let mut counts = [0usize; 256];
    let mut total = 0;
    for red in reds {
        counts[usize::from(red)] += 1;
        total += 1;
    }
    if total < LEAST_PIXELS {
        return None;
    }
    let mut seen = 0;
    (0..=u8::MAX).find(|&red| {
        seen += counts[usize::from(red)];
        seen * 2 >= total
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    /// `count` pixels of one grey and one red.
    fn of(grey: u8, red: u8, count: usize) -> Vec<Sample> {
        vec![(grey, red); count]
    }

    fn joined(parts: &[Vec<Sample>]) -> Option<f32> {
        of_samples(&parts.concat())
    }

    /// The points a walk reads.
    fn read(walk: impl FnOnce(&mut dyn FnMut(f32, f32))) -> Vec<(f32, f32)> {
        let mut points = Vec::new();
        walk(&mut |x, y| points.push((x, y)));
        points
    }

    #[test]
    fn the_table_is_the_srgb_curve() {
        for (value, &linear) in LINEAR.iter().enumerate() {
            let coded = f64::from(u8::try_from(value).unwrap()) / 255.0;
            let exact = if coded <= 0.04045 {
                coded / 12.92
            } else {
                ((coded + 0.055) / 1.055).powf(2.4)
            };
            assert!(
                (f64::from(linear) - exact * 65535.0).abs() <= 0.5,
                "{value}: {linear}"
            );
        }
    }

    #[test]
    fn the_ratio_is_dark_over_light_in_linear_light() {
        assert_eq!(joined(&[of(20, 0, 40), of(240, 255, 40)]), Some(0.0));
        // 208 of 255 is 0.816 of the code and 0.631 of the light
        assert_eq!(joined(&[of(62, 208, 40), of(255, 255, 40)]), Some(0.631));
        // more red in the dark part than in the light one
        assert_eq!(joined(&[of(60, 255, 40), of(200, 208, 40)]), Some(1.585));
    }

    #[test]
    fn each_part_answers_by_the_quarter_farthest_from_the_other() {
        // a quarter of each part is ink or ground; the rest is their blur
        let dark = [of(10, 0, 10), of(60, 90, 30)].concat();
        let light = [of(250, 255, 10), of(200, 160, 30)].concat();
        assert_eq!(joined(&[dark, light]), Some(0.0));
        // one pixel fewer than a quarter: the next grey is read too
        let dark = [of(10, 0, 9), of(60, 208, 31)].concat();
        let light = [of(250, 9, 9), of(200, 255, 31)].concat();
        assert_eq!(joined(&[dark, light]), Some(0.631));
    }

    #[test]
    fn the_quarter_of_the_light_part_counts_no_dark_pixel() {
        // the threshold is the grey of the dark part itself: counted with the
        // light one, a quarter of both would reach the blur, whose red is 160
        let light = [of(250, 255, 10), of(200, 160, 30)].concat();
        assert_eq!(joined(&[of(10, 90, 40), light]), Some(0.102));
    }

    #[test]
    fn a_part_of_few_pixels_has_no_ratio() {
        assert_eq!(joined(&[]), None);
        assert_eq!(joined(&[of(0, 0, 40)]), None);
        assert_eq!(joined(&[of(0, 0, 8), of(255, 255, 8)]), Some(0.0));
        assert_eq!(joined(&[of(0, 0, 7), of(255, 255, 8)]), None);
        assert_eq!(joined(&[of(0, 0, 8), of(255, 255, 7)]), None);
    }

    #[test]
    fn parts_of_nearly_one_grey_have_no_ratio() {
        assert_eq!(joined(&[of(100, 0, 40), of(116, 255, 40)]), Some(0.0));
        assert_eq!(joined(&[of(100, 0, 40), of(115, 255, 40)]), None);
    }

    #[test]
    fn a_light_part_without_red_has_no_ratio() {
        assert_eq!(joined(&[of(20, 0, 40), of(150, 8, 40)]), Some(0.0));
        assert_eq!(joined(&[of(20, 0, 40), of(150, 7, 40)]), None);
    }

    #[test]
    fn the_median_of_an_even_count_is_the_lower_one() {
        assert_eq!(median([1, 1, 1, 1, 9, 9, 9, 9].into_iter()), Some(1));
        assert_eq!(median([1, 1, 1, 9, 9, 9, 9, 9].into_iter()), Some(9));
        assert_eq!(median([0; 7].into_iter()), None);
    }

    #[test]
    fn a_scan_line_is_read_on_its_row_and_two_on_each_side() {
        let points = read(|take| {
            along(Point { x: 10.0, y: 5.5 }, Point { x: 13.0, y: 5.5 }, take);
        });
        assert_eq!(points.len(), 15, "three pixels on five rows");
        assert_eq!(points[0], (10.5, 3.5));
        assert_eq!(points[2], (12.5, 3.5));
        assert_eq!(points[7], (11.5, 5.5));
        assert_eq!(points[14], (12.5, 7.5));
        // turned a quarter, the rows beside it are columns
        let turned = read(|take| {
            along(Point { x: 5.5, y: 10.0 }, Point { x: 5.5, y: 13.0 }, take);
        });
        assert_eq!(turned[0], (7.5, 10.5));
        assert_eq!(turned[14], (3.5, 12.5));
        // no line between two equal points
        let one = Point { x: 5.5, y: 5.5 };
        assert_eq!(read(|take| along(one, one, take)), []);
    }

    #[test]
    fn a_quad_is_read_on_an_even_grid_inside_its_corners() {
        let corner = |x, y| Point { x, y };
        let points = read(|take| {
            inside(
                [
                    corner(10.0, 20.0),
                    corner(14.0, 20.0),
                    corner(14.0, 22.0),
                    corner(10.0, 22.0),
                ],
                take,
            );
        });
        assert_eq!(points.len(), 8, "four across, two down");
        assert_eq!(points[0], (10.5, 20.5));
        assert_eq!(points[3], (13.5, 20.5));
        assert_eq!(points[7], (13.5, 21.5));
        // the longer of two opposite sides counts, whichever it is
        for quad in [
            [(0.0, 0.0), (4.0, 0.0), (2.0, 3.0), (0.0, 3.0)],
            [(0.0, 0.0), (2.0, 0.0), (4.0, 3.0), (0.0, 3.0)],
        ] {
            let quad = quad.map(|(x, y)| corner(x, y));
            assert_eq!(read(|take| inside(quad, take)).len(), 16);
        }
    }

    #[test]
    fn a_copy_of_any_size_is_read_at_a_bounded_number_of_points() {
        let corner = |x, y| Point { x, y };
        let line = read(|take| {
            along(corner(0.0, 9.5), corner(9000.0, 9.5), take);
        });
        assert_eq!(line.len(), 5 * 512);
        let quad = [
            corner(0.0, 0.0),
            corner(9000.0, 0.0),
            corner(9000.0, 9000.0),
            corner(0.0, 9000.0),
        ];
        assert_eq!(read(|take| inside(quad, take)).len(), 37 * 37);
        assert_eq!(points_over(0.2, 37), 1);
        assert_eq!(points_over(2.1, 37), 3);
    }

    #[test]
    fn a_point_outside_the_image_is_not_read() {
        assert_eq!(pixel(0.0, 0.0, 4, 3), Some(0));
        assert_eq!(pixel(3.9, 2.9, 4, 3), Some(11));
        assert_eq!(pixel(1.5, 1.5, 4, 3), Some(5));
        for (x, y) in [(-0.1, 1.0), (1.0, -0.1), (4.0, 1.0), (1.0, 3.0)] {
            assert_eq!(pixel(x, y, 4, 3), None, "{x}, {y}");
        }
        assert_eq!(pixel(f32::NAN, 1.0, 4, 3), None);
    }
}
