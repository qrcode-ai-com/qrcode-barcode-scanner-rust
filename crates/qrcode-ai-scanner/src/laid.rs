//! A part of a picture that an attempt reads: a box along its rows, or along a
//! direction of its own.

#[cfg(feature = "engine-rxing")]
use std::ops::Range;

#[cfg(feature = "engine-rxing")]
use crate::input::LumaImage;
use crate::report::Point;

/// A box of a picture laid along a direction of its own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Laid {
    /// Its first corner, in the pixels of the picture.
    pub(crate) from: Point,
    /// One pixel along its rows, and down its columns the same turned a quarter.
    pub(crate) along: Point,
    /// Its length and its height.
    pub(crate) size: (u32, u32),
}

impl Laid {
    /// The point of the picture at `p`, in the pixels of the box.
    pub(crate) fn out(&self, p: Point) -> Point {
        Point {
            x: self.from.x + p.x * self.along.x - p.y * self.along.y,
            y: self.from.y + p.x * self.along.y + p.y * self.along.x,
        }
    }

    /// The point of the box at `p`, in the pixels of the picture.
    pub(crate) fn inside(&self, p: Point) -> Point {
        let (x, y) = (p.x - self.from.x, p.y - self.from.y);
        Point {
            x: x * self.along.x + y * self.along.y,
            y: y * self.along.x - x * self.along.y,
        }
    }

    /// Whether the middle of `points`, in the pixels of the picture, lies in the
    /// box.
    #[cfg(feature = "engine-rxing")]
    #[expect(
        clippy::cast_precision_loss,
        reason = "few points, and sides that Limits::max_dimension bounds"
    )]
    pub(crate) fn holds_the_middle_of(&self, points: &[Point]) -> bool {
        let mean = |axis: fn(&Point) -> f32| {
            points.iter().map(axis).sum::<f32>() / points.len().max(1) as f32
        };
        let middle = self.inside(Point {
            x: mean(|p| p.x),
            y: mean(|p| p.y),
        });
        (0.0..=self.size.0 as f32).contains(&middle.x)
            && (0.0..=self.size.1 as f32).contains(&middle.y)
    }

    /// Its pixels in `img`, `size` of them, each the mean of the four around its
    /// place. Past the edge of the picture stands the darkest of them: light
    /// there would close a symbol that the edge cuts in one of its spaces.
    #[cfg(feature = "engine-rxing")]
    pub(crate) fn of(&self, img: &LumaImage, size: (u32, u32)) -> LumaImage {
        let width = size.0 as usize;
        let mut data = Vec::with_capacity(width * size.1 as usize);
        for row in 0..size.1 {
            data.extend(self.row(img, size, row));
        }
        let in_the_picture: Vec<_> = (0..size.1)
            .map(|row| self.held((img.width(), img.height()), size, row))
            .collect();
        let held = |(row, held): (&[u8], &Range<usize>)| row[held.clone()].iter().copied().min();
        let rows = data.chunks_exact(width.max(1)).zip(&in_the_picture);
        let darkest = rows.filter_map(held).min().unwrap_or(0);
        for (row, held) in data.chunks_exact_mut(width.max(1)).zip(in_the_picture) {
            row[..held.start].fill(darkest);
            row[held.end..].fill(darkest);
        }
        LumaImage::new(data, size.0, size.1)
    }

    /// [`Laid::of`], each pixel the mean of the `rows` of its column around it:
    /// along the bars, where it takes the noise and leaves the edges.
    #[cfg(feature = "engine-rxing")]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a mean of pixels of one byte"
    )]
    pub(crate) fn along_the_bars(&self, img: &LumaImage, size: (u32, u32), rows: u32) -> LumaImage {
        let laid = self.of(img, size);
        let (width, height) = (size.0 as usize, size.1 as usize);
        let half = (rows / 2) as usize;
        if half == 0 || height < 2 {
            return laid;
        }
        let pixels = laid.data();
        let row = |row: usize| &pixels[row * width..][..width];
        let mut sums = vec![0u32; width];
        let mut held = 0;
        let mut data = Vec::with_capacity(pixels.len());
        for y in 0..height + half {
            if y < height {
                sums.iter_mut()
                    .zip(row(y))
                    .for_each(|(sum, &own)| *sum += u32::from(own));
                held += 1;
            }
            if y > 2 * half {
                sums.iter_mut()
                    .zip(row(y - 2 * half - 1))
                    .for_each(|(sum, &own)| *sum -= u32::from(own));
                held -= 1;
            }
            if y >= half {
                data.extend(sums.iter().map(|sum| ((sum + held / 2) / held) as u8));
            }
        }
        LumaImage::new(data, size.0, size.1)
    }

    /// One row of these pixels ([`Laid::of`]), what lies past the edge of the
    /// picture being what stands at that edge.
    #[cfg(feature = "engine-rxing")]
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "places held inside an image whose sides Limits::max_dimension bounds"
    )]
    pub(crate) fn row<'i>(
        &self,
        img: &'i LumaImage,
        size: (u32, u32),
        row: u32,
    ) -> impl Iterator<Item = u8> + use<'i> {
        let ((mut x, mut y), (right, down)) = self.steps(size, row);
        let last = last_of((img.width(), img.height()));
        let width = img.width() as usize;
        let pixels = img.data();
        (0..size.0).map(move |_| {
            let (at, to) = (x.clamp(0, last.0), y.clamp(0, last.1));
            (x, y) = (x + right, y + down);
            let (part, below) = ((at & (ONE - 1)) >> 8, (to & (ONE - 1)) >> 8);
            let corner = (to >> 16) as usize * width + (at >> 16) as usize;
            // a part of nothing is no pixel past the last one
            let beside = usize::from(part > 0);
            let under = if below > 0 { width } else { 0 };
            let value = |at: usize| i64::from(pixels[at]);
            let upper = value(corner) * (256 - part) + value(corner + beside) * part;
            let lower =
                value(corner + under) * (256 - part) + value(corner + under + beside) * part;
            ((upper * (256 - below) + lower * below + (1 << 15)) >> 16) as u8
        })
    }

    /// The pixels of that row that lie in a picture of the size `of`, one after
    /// the other in its middle.
    #[cfg(feature = "engine-rxing")]
    pub(crate) fn held(&self, of: (u32, u32), size: (u32, u32), row: u32) -> Range<usize> {
        let ((x, y), (right, down)) = self.steps(size, row);
        let last = last_of(of);
        // from half a pixel before the middle of the first to half one past that
        // of the last
        let holds = |at: i64, last: i64| (-ONE / 2..=last + ONE / 2).contains(&at);
        let is_in = |at: &u32| {
            let at = i64::from(*at);
            holds(x + at * right, last.0) && holds(y + at * down, last.1)
        };
        let Some(first) = (0..size.0).find(is_in) else {
            return 0..0;
        };
        let end = (first..size.0).rfind(is_in).unwrap_or(first);
        first as usize..end as usize + 1
    }

    /// Where the row `row` of `size` pixels starts, and from one of its pixels to
    /// the next, in parts of a pixel of the picture ([`ONE`]).
    #[cfg(feature = "engine-rxing")]
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss,
        reason = "places held inside an image whose sides Limits::max_dimension bounds"
    )]
    fn steps(&self, size: (u32, u32), row: u32) -> ((i64, i64), (i64, i64)) {
        let fixed = |v: f32| (f64::from(v) * ONE as f64).round() as i64;
        let step = |own: u32, read: u32| own as f32 / read as f32;
        let (step, down) = (step(self.size.0, size.0), step(self.size.1, size.1));
        let first = self.out(Point {
            x: 0.5 * step,
            y: (row as f32 + 0.5) * down,
        });
        (
            (fixed(first.x - 0.5), fixed(first.y - 0.5)),
            (fixed(self.along.x * step), fixed(self.along.y * step)),
        )
    }
}

/// Sixteen bits of a pixel, the last eight of them left out of a mean.
#[cfg(feature = "engine-rxing")]
const ONE: i64 = 1 << 16;

/// The middle of the last pixel of a picture of the size `of`.
#[cfg(feature = "engine-rxing")]
fn last_of(of: (u32, u32)) -> (i64, i64) {
    ((i64::from(of.0) - 1) * ONE, (i64::from(of.1) - 1) * ONE)
}

#[cfg(test)]
#[cfg(feature = "engine-rxing")]
mod tests {
    #![allow(
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss,
        clippy::cast_sign_loss
    )]

    use super::*;

    fn p(x: f32, y: f32) -> Point {
        Point { x, y }
    }

    /// A box of 40 by 20 from (30, 10), turned so that five pixels along it are
    /// four to the right and three down.
    fn turned() -> Laid {
        Laid {
            from: p(30.0, 10.0),
            along: p(0.8, 0.6),
            size: (40, 20),
        }
    }

    #[test]
    fn a_point_comes_back_where_it_was() {
        let own = turned();
        assert_eq!(own.out(p(0.0, 0.0)), p(30.0, 10.0));
        assert_eq!(own.out(p(10.0, 0.0)), p(38.0, 16.0));
        assert_eq!(own.out(p(0.0, 10.0)), p(24.0, 18.0));
        for at in [p(0.0, 0.0), p(40.0, 20.0), p(-3.0, 7.5)] {
            let back = own.inside(own.out(at));
            assert!((back.x - at.x).abs() < 1e-4 && (back.y - at.y).abs() < 1e-4);
        }
    }

    #[test]
    fn it_holds_what_lies_in_it() {
        let own = turned();
        let holds = |points: &[Point]| own.holds_the_middle_of(points);
        // the ends of a line can lie outside: its middle counts
        assert!(holds(&[own.out(p(-20.0, 10.0)), own.out(p(60.0, 10.0))]));
        assert!(!holds(&[own.out(p(30.0, 10.0)), own.out(p(60.0, 10.0))]));
        assert!(!holds(&[own.out(p(20.0, -1.0))]));
        assert!(!holds(&[own.out(p(20.0, 21.0))]));
    }

    /// A light that grows by 2 to the right and by 1 down.
    fn slope() -> LumaImage {
        let data = (0..40 * 60).map(|at| (at % 60) * 2 + at / 60);
        LumaImage::new(data.map(|v| v as u8).collect(), 60, 40)
    }

    #[test]
    fn its_pixels_are_those_of_the_picture_at_their_place() {
        let (own, img) = (turned(), slope());
        let laid = own.of(&img, own.size);
        assert_eq!((laid.width(), laid.height()), own.size);
        for (x, y) in [(0, 0), (20, 0), (25, 5), (12, 12)] {
            let at = own.out(p(x as f32 + 0.5, y as f32 + 0.5));
            let light = 2.0 * (at.x - 0.5) + (at.y - 0.5);
            let read = f32::from(laid.data()[(y * own.size.0 + x) as usize]);
            assert!((read - light).abs() <= 1.0, "({x}, {y}): {read} {light}");
        }
        // twice as many of them stand twice as close
        let finer = own.of(&img, (80, 40));
        let (one, two) = (laid.data()[10 * 40 + 20], finer.data()[21 * 80 + 41]);
        assert!(one.abs_diff(two) <= 2, "{one} {two}");
    }

    #[test]
    fn past_the_edge_stands_the_darkest_of_what_it_holds() {
        let img = LumaImage::new(vec![20, 50, 30, 40], 2, 2);
        let own = Laid {
            from: p(-3.0, -2.0),
            along: p(1.0, 0.0),
            size: (8, 6),
        };
        let laid = own.of(&img, own.size);
        assert_eq!(laid.data()[..16], [20; 16]);
        assert_eq!(laid.data()[16..24], [20, 20, 20, 20, 50, 20, 20, 20]);
        assert_eq!(laid.data()[24..32], [20, 20, 20, 30, 40, 20, 20, 20]);
        assert_eq!(laid.data()[32..], [20; 16]);
        // a box that holds nothing of the picture
        let away = Laid {
            from: p(-30.0, 0.0),
            ..own
        };
        assert_eq!(away.of(&img, own.size).data(), [0; 48]);
    }

    #[test]
    fn a_column_is_the_mean_of_the_rows_around_each() {
        let own = Laid {
            from: p(0.0, 0.0),
            along: p(1.0, 0.0),
            size: (2, 5),
        };
        let img = LumaImage::new(vec![0, 100, 30, 100, 60, 100, 90, 0, 120, 0], 2, 5);
        // no more than the row alone
        for rows in [0, 1] {
            assert_eq!(own.along_the_bars(&img, own.size, rows).data(), img.data());
        }
        // one on each side, those there are
        let mean = own.along_the_bars(&img, own.size, 2);
        assert_eq!(mean.data(), [15, 100, 30, 100, 60, 67, 90, 33, 105, 0]);
        // a box lower than the rows asked for is the mean of all it has
        let mean = own.along_the_bars(&img, own.size, 40);
        assert_eq!(mean.data(), [60; 10]);
        assert_eq!(mean.height(), 5);
    }

    #[test]
    fn the_part_of_a_row_in_the_picture_is_told() {
        let own = turned();
        // the row starts at (30, 10) and leaves the picture on its right, at 58,
        // then below, at 22
        assert_eq!(own.held((58, 400), own.size, 0), 0..35);
        assert_eq!(own.held((600, 22), own.size, 0), 0..19);
        // twice as many pixels stand twice as close
        assert_eq!(own.held((58, 400), (80, 40), 0), 0..70);
        // one that starts to the left of it, and one that never enters it
        let left = Laid {
            from: p(-7.9, 5.0),
            ..own
        };
        assert_eq!(left.held((600, 400), own.size, 0), 10..40);
        assert_eq!(left.held((600, 3), own.size, 0), 0..0);
        // along the rows of the picture
        let level = Laid {
            along: p(1.0, 0.0),
            ..left
        };
        assert_eq!(level.held((600, 400), own.size, 0), 8..40);
    }
}
