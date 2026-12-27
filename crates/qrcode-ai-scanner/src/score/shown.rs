//! What the picture shows of the symbol a score judges: how large its squares
//! are, how far apart its two tones lie, and how many of its squares carry a
//! drawing. The hints of spec/06 read these measures: a stress cell says that
//! a symbol fails, never why.
//!
//! Everything is read on the pixels the caller gave, where a reader measured
//! the symbol. What a footprint does not allow to measure is not said.

use crate::engine::occurrence::{Footprint, Kind};
use crate::input::LumaImage;
use crate::ladder::MergedDetection;
use crate::matrix::sampler::{Homography, sample_bilinear};
use crate::report::Symbology;
use crate::surface;

/// Under this size, in pixels of the picture, a square or a narrow bar is
/// small: drawn codes with nothing else wrong start to be lost there. From it
/// on, every profile read at least 98 % of them (spec/06 § Thresholds).
const SMALL: f32 = 2.75;

/// Under this many grey levels, two tones are close: the same measure, on
/// codes whose only defect is their two tones.
const CLOSE: f32 = 80.0;

/// The size from which what a square holds is told from its blurred edges, in
/// pixels of the picture.
const LEGIBLE: f32 = 8.0;

/// From this share of its squares on, the drawing they carry costs a QR Code:
/// three drawn codes in four, or more, lose five points of their score.
const TEXTURED: f32 = 0.3;

/// How many rows and columns of a symbol are read across.
const LINES: u8 = 7;

/// How many samples of a line are taken over a pixel, and over a line.
const PER_PIXEL: f32 = 2.0;
const MOST_SAMPLES: f32 = 8192.0;

/// How far from the middle of its range a line goes before it changes tone, as
/// a part of that range: noise around the middle would cut a wide bar in two.
const SETTLED: f32 = 1.0 / 16.0;

/// The modules from the centre of a finder to the edge of its core.
const HALF_CORE: f32 = 1.5;

/// The longest side of a QR Code whose every square is read for a drawing: a
/// larger one is read at as many places, evenly spread.
const MOST_SQUARES: u8 = 57;

type Place = (f32, f32);

/// What the picture shows of one symbol. `None` where its footprint does not
/// allow to measure.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Shown {
    /// The side of a square of the symbol, or the width of its narrowest
    /// bars, in pixels of the picture.
    pub(super) unit: Option<f32>,
    /// Grey levels between its two tones.
    pub(super) gap: Option<f32>,
    /// The share of the squares of a QR Code that do not hold one tone, when
    /// they are [`LEGIBLE`].
    pub(super) textured: Option<f32>,
}

impl Shown {
    /// Its squares are too small for the picture.
    pub(crate) fn is_small(self) -> bool {
        self.unit.is_some_and(|unit| unit < SMALL)
    }

    /// Its squares are large enough, and its two tones are too close.
    pub(crate) fn is_pale(self) -> bool {
        self.is_large() && self.gap.is_some_and(|gap| gap < CLOSE)
    }

    /// Its squares are large and its tones are apart: errors that are left
    /// come from what is drawn, or lies, over its squares.
    pub(crate) fn is_plain(self) -> bool {
        self.is_large() && self.gap.is_some_and(|gap| gap >= CLOSE)
    }

    /// It is plain, and enough of its squares carry a drawing to cost it.
    pub(crate) fn is_textured(self) -> bool {
        self.is_plain() && self.textured.is_some_and(|share| share >= TEXTURED)
    }

    fn is_large(self) -> bool {
        self.unit.is_some_and(|unit| unit >= SMALL)
    }
}

/// Measures the first copy of `detection` on `img`.
pub(crate) fn measure(img: &LumaImage, detection: &MergedDetection) -> Shown {
    let Some(footprint) = detection.occurrences.first() else {
        return Shown::default();
    };
    let ways: Vec<Vec<Line>> = across(footprint)
        .into_iter()
        .map(|way| {
            way.into_iter()
                .filter_map(|(from, to)| Line::read(img, from, to))
                .collect()
        })
        .collect();
    let gaps = ways.iter().flatten().map(|line| line.gap);
    let gap = match footprint.kind {
        // the line of a reader can run along the edge of the bars: the line
        // that sees them best, of those beside it, tells their tones
        Kind::Segment => gaps.max_by(f32::total_cmp),
        _ => middle(gaps.collect(), 2),
    };
    let unit = unit(img, footprint, detection, &ways);
    let textured = match (unit, gap) {
        (Some(unit), Some(gap)) if detection.symbology == Symbology::QrCode && unit >= LEGIBLE => {
            textured(img, footprint, detection.version, gap)
        }
        _ => None,
    };
    Shown {
        unit,
        gap,
        textured,
    }
}

/// Whether two modules of ground lie on every side of the first copy of a QR
/// Code, by the light the symbol has beside each place (`surface`): an uneven
/// light is not a mark.
pub(crate) fn is_clear_around(img: &LumaImage, detection: &MergedDetection) -> bool {
    detection
        .occurrences
        .first()
        .and_then(|footprint| surface::measure(img, footprint, detection.version))
        .is_some_and(|copy| {
            copy.quiet_zone
                .iter()
                .all(|side| side.clear.is_some_and(|modules| modules >= 2.0))
        })
}

/// The side of a square, or the width of the narrowest bars.
fn unit(
    img: &LumaImage,
    footprint: &Footprint,
    detection: &MergedDetection,
    ways: &[Vec<Line>],
) -> Option<f32> {
    match (footprint.kind, detection.symbology) {
        (Kind::Quad, Symbology::QrCode) => {
            let size = match detection.version {
                Some(version) => f32::from(version) * 4.0 + 17.0,
                None => f32::from(surface::grid(img, footprint, None)?.size()),
            };
            Some(shortest_side(footprint)? / size)
        }
        // the points are the centres of the finders: a line from one to the
        // next leaves a core, and enters another
        (Kind::Partial, Symbology::QrCode) => {
            let ends = ways.iter().flatten().flat_map(Line::ends).collect();
            Some(middle(ends, 2)? / HALF_CORE)
        }
        // the narrowest elements are the most frequent ones: a quarter of
        // those a line crosses are at most as wide. The lines of one way agree
        // on it, and the way that crosses the narrower ones counts
        _ => ways
            .iter()
            .filter_map(|way| {
                let narrow = way
                    .iter()
                    .filter_map(|line| middle(line.runs().collect(), 4));
                middle(narrow.collect(), 2)
            })
            .min_by(f32::total_cmp),
    }
}

/// The value a `part`th of the way up `values`: 2 for their median.
fn middle(mut values: Vec<f32>, part: usize) -> Option<f32> {
    values.sort_by(f32::total_cmp);
    values.get(values.len() / part).copied()
}

/// The shortest side of an outline, in pixels.
fn shortest_side(footprint: &Footprint) -> Option<f32> {
    let points = &footprint.points;
    points
        .iter()
        .zip(points.iter().cycle().skip(1))
        .map(|(a, b)| (a.x - b.x).hypot(a.y - b.y))
        .min_by(f32::total_cmp)
}

/// The lines a symbol is read along, way by way, from where a reader measured
/// it: rows then columns of an outline, the scan line and its neighbours of a
/// segment, from point to point otherwise.
fn across(footprint: &Footprint) -> Vec<Vec<(Place, Place)>> {
    let points: Vec<Place> = footprint.points.iter().map(|p| (p.x, p.y)).collect();
    match (footprint.kind, points.as_slice()) {
        (Kind::Quad, &[a, b, c, d]) => {
            let Some(outline) = Homography::unit_square_to_quad([a, b, c, d]) else {
                return Vec::new();
            };
            // a little off the even shares, where a line of modules may end
            let shares = || (1..=LINES).map(|line| f32::from(line) / f32::from(LINES + 1) + 0.013);
            let place = |(across, down): Place| outline.apply(across, down);
            vec![
                shares()
                    .filter_map(|at| Some((place((0.0, at))?, place((1.0, at))?)))
                    .collect(),
                shares()
                    .filter_map(|at| Some((place((at, 0.0))?, place((at, 1.0))?)))
                    .collect(),
            ]
        }
        (Kind::Segment, &[from, to]) => {
            let length = (to.0 - from.0).hypot(to.1 - from.1).max(1.0);
            let beside = ((from.1 - to.1) / length, (to.0 - from.0) / length);
            let lines = [-2.0, -1.0, 0.0, 1.0, 2.0].map(|pixels| {
                let shift = |p: Place| (p.0 + beside.0 * pixels, p.1 + beside.1 * pixels);
                (shift(from), shift(to))
            });
            vec![lines.to_vec()]
        }
        (Kind::Partial, points) => {
            vec![points.windows(2).map(|pair| (pair[0], pair[1])).collect()]
        }
        _ => Vec::new(),
    }
}

/// What a line drawn across a symbol meets.
#[derive(Debug, Clone, PartialEq)]
struct Line {
    length: f32,
    /// Grey levels between the two tones it meets.
    gap: f32,
    /// Where it goes from one tone to the other, in pixels from its start.
    cuts: Vec<f32>,
}

impl Line {
    /// Reads the picture between two places given in pixel edges. `None` for a
    /// line shorter than a pixel, or that is no line.
    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "at most MOST_SAMPLES samples, image sides exact in f32"
    )]
    fn read(img: &LumaImage, from: Place, to: Place) -> Option<Self> {
        let (across, down) = (to.0 - from.0, to.1 - from.1);
        let length = across.hypot(down);
        if !length.is_finite() || length < 1.0 {
            return None;
        }
        let steps = (length * PER_PIXEL).ceil().min(MOST_SAMPLES);
        let (right, bottom) = (
            img.width().saturating_sub(1) as f32,
            img.height().saturating_sub(1) as f32,
        );
        let greys: Vec<u8> = (0..=steps as usize)
            .map(|step| {
                let along = step as f32 / steps;
                // pixel edges → the sampler's pixel centres, inside the picture
                let x = (from.0 + across * along - 0.5).clamp(0.0, right);
                let y = (from.1 + down * along - 0.5).clamp(0.0, bottom);
                sample_bilinear(img, x, y)
            })
            .collect();
        let mut counts = [0usize; 256];
        for &grey in &greys {
            counts[usize::from(grey)] += 1;
        }
        // the grey that stands at `rank` when they are put in order
        let ranked = |rank: usize| {
            let mut below = 0;
            (0..u8::MAX)
                .find(|&grey| {
                    below += counts[usize::from(grey)];
                    below > rank
                })
                .unwrap_or(u8::MAX)
        };
        let last = greys.len() - 1;
        // a twentieth at each end is left to noise and to stray marks
        let (low, high) = (ranked(last / 20), ranked(last - last / 20));
        let between = f32::midpoint(f32::from(low), f32::from(high));
        let darker = greys.iter().filter(|&&grey| f32::from(grey) <= between);
        let darker = darker.count();
        let dark = ranked(darker / 2);
        let light = ranked(usize::midpoint(darker, last));
        let around = f32::from(high - low) * SETTLED;
        // dark or light, or neither yet
        let tone = |grey: f32| ((grey - between).abs() >= around).then_some(grey <= between);
        let step = length / steps;
        let mut is_dark = tone(f32::from(greys[0]));
        let mut middle_at = 0.0;
        let mut cuts = Vec::new();
        for (at, pair) in greys.windows(2).enumerate() {
            let (a, b) = (f32::from(pair[0]), f32::from(pair[1]));
            if (a <= between) != (b <= between) {
                middle_at = (at as f32 + (between - a) / (b - a)) * step;
            }
            if let Some(now) = tone(b) {
                if is_dark.is_some_and(|before| before != now) {
                    cuts.push(middle_at);
                }
                is_dark = Some(now);
            }
        }
        Some(Self {
            length,
            gap: f32::from(light.saturating_sub(dark)),
            cuts,
        })
    }

    /// The widths of the elements it crosses from edge to edge.
    fn runs(&self) -> impl Iterator<Item = f32> + '_ {
        self.cuts.windows(2).map(|pair| pair[1] - pair[0])
    }

    /// How far each of its two ends lies from the nearest change of tone.
    fn ends(&self) -> impl Iterator<Item = f32> + '_ {
        let first = self.cuts.first().copied();
        let last = self.cuts.last().map(|cut| self.length - cut);
        first.into_iter().chain(last)
    }
}

/// The share of the squares of a QR Code that do not hold one tone: in their
/// central half, two places lie more than half of `gap` apart. `None` when the
/// function patterns do not lie where the outline puts them.
#[expect(
    clippy::cast_precision_loss,
    reason = "at most MOST_SQUARES squares a side"
)]
fn textured(img: &LumaImage, footprint: &Footprint, version: Option<u8>, gap: f32) -> Option<f32> {
    let grid = surface::grid(img, footprint, version)?;
    let step = usize::from(grid.size().div_ceil(MOST_SQUARES));
    let mut squares = 0usize;
    let mut drawn = 0usize;
    for row in (0..grid.size()).step_by(step) {
        for column in (0..grid.size()).step_by(step) {
            squares += 1;
            drawn += usize::from(f32::from(grid.spread(column, row)) > gap / 2.0);
        }
    }
    Some(drawn as f32 / squares as f32)
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::float_cmp,
        clippy::cast_precision_loss
    )]

    use super::*;
    use crate::report::{EngineKind, Point};

    /// A picture whose grey is `grey(x, y)`.
    fn picture(width: u32, height: u32, grey: impl Fn(u32, u32) -> u8) -> LumaImage {
        let data = (0..height)
            .flat_map(|y| (0..width).map(move |x| (x, y)))
            .map(|(x, y)| grey(x, y))
            .collect();
        LumaImage::new(data, width, height)
    }

    fn footprint(kind: Kind, points: &[Place]) -> Footprint {
        Footprint {
            kind,
            points: points.iter().map(|&(x, y)| Point { x, y }).collect(),
            detector: Some(EngineKind::Rxing),
        }
    }

    fn found(symbology: Symbology, version: Option<u8>, footprint: Footprint) -> MergedDetection {
        MergedDetection {
            symbology,
            raw: Vec::new(),
            text: String::new(),
            charset: crate::report::Charset::Utf8,
            masked_stream: None,
            corners: None,
            version,
            ec: None,
            mask: None,
            fnc1: false,
            photometric_inverted: false,
            engines: Vec::new(),
            occurrences: vec![footprint],
            linked_composite: false,
            identifier: None,
        }
    }

    /// The dark modules of a QR Code, row by row, and its modules per side.
    fn modules(version: i16) -> (Vec<bool>, u32) {
        let code = qrcode::QrCode::with_version(
            b"a hint",
            qrcode::Version::Normal(version),
            qrcode::EcLevel::M,
        )
        .unwrap();
        let side = u32::try_from(code.width()).unwrap();
        let dark = code
            .to_colors()
            .into_iter()
            .map(|c| c == qrcode::Color::Dark)
            .collect();
        (dark, side)
    }

    /// A QR Code of `pitch` pixels a square at (`margin`, `margin`), its two
    /// tones given, each square drawn by `paint(column, row, dx, dy, tone)`.
    fn drawn(
        version: i16,
        pitch: u32,
        margin: u32,
        [dark, light]: [u8; 2],
        paint: impl Fn(u32, u32, u32, u32, u8) -> u8,
    ) -> (LumaImage, Footprint) {
        let (squares, side) = modules(version);
        let width = side * pitch;
        let img = picture(width + 2 * margin, width + 2 * margin, |x, y| {
            let (Some(x), Some(y)) = (x.checked_sub(margin), y.checked_sub(margin)) else {
                return light;
            };
            if x >= width || y >= width {
                return light;
            }
            let (column, row) = (x / pitch, y / pitch);
            let is_dark = squares[(row * side + column) as usize];
            let tone = if is_dark { dark } else { light };
            paint(column, row, x % pitch, y % pitch, tone)
        });
        let (near, far) = (margin as f32, (margin + width) as f32);
        let outline = [(near, near), (far, near), (far, far), (near, far)];
        (img, footprint(Kind::Quad, &outline))
    }

    fn flat(_: u32, _: u32, _: u32, _: u32, tone: u8) -> u8 {
        tone
    }

    fn close(value: Option<f32>, wanted: f32) -> bool {
        value.is_some_and(|value| (value - wanted).abs() < 0.05 * wanted)
    }

    /// The size of a square is the outline over the version, said by a reader
    /// or found on the picture, whatever the picture around it.
    #[test]
    fn a_square_is_measured_on_the_picture_and_not_on_its_frame() {
        for (pitch, margin) in [(2, 8), (2, 300), (9, 36), (9, 300)] {
            let (img, outline) = drawn(3, pitch, margin, [0, 255], flat);
            for version in [Some(3), None] {
                let shown = measure(&img, &found(Symbology::QrCode, version, outline.clone()));
                assert!(
                    close(shown.unit, pitch as f32),
                    "{pitch} {margin}: {shown:?}"
                );
                assert_eq!(shown.gap, Some(255.0), "{pitch} {margin}");
                assert_eq!(shown.is_small(), pitch == 2, "{pitch} {margin}");
                assert_eq!(shown.is_plain(), pitch == 9, "{pitch} {margin}");
            }
        }
        // the shortest side of the outline is the one that fails first
        let (img, _) = drawn(3, 9, 36, [0, 255], flat);
        let leaning = footprint(
            Kind::Quad,
            &[(36.0, 36.0), (297.0, 36.0), (297.0, 152.0), (36.0, 297.0)],
        );
        let shown = measure(&img, &found(Symbology::QrCode, Some(3), leaning));
        assert!(close(shown.unit, 4.0), "{shown:?}");
    }

    /// A reader that gives the centres of the finders gives a size too.
    #[test]
    fn a_square_is_measured_from_the_centres_of_the_finders() {
        for pitch in [2, 10] {
            let (img, _) = drawn(4, pitch, 40, [20, 230], flat);
            let at = |modules: f32| 40.0 + modules * pitch as f32;
            let centres = [
                (at(3.5), at(29.5)),
                (at(3.5), at(3.5)),
                (at(29.5), at(3.5)),
                (at(26.5), at(26.5)),
            ];
            let partial = footprint(Kind::Partial, &centres);
            let shown = measure(&img, &found(Symbology::QrCode, None, partial));
            assert!(close(shown.unit, pitch as f32), "{shown:?}");
            assert_eq!((shown.gap, shown.textured), (Some(210.0), None));
        }
    }

    /// The cores of the finders give the size, whatever is drawn over the rest
    /// of the code.
    #[test]
    fn a_drawing_does_not_change_the_size_the_finders_give() {
        let striped = |column: u32, row: u32, dx: u32, dy: u32, tone: u8| {
            let at_an_end = |at: u32| !(8..25).contains(&at);
            let on_a_finder = at_an_end(column) && at_an_end(row);
            if !on_a_finder && (dx + dy) % 10 >= 5 {
                250 - tone
            } else {
                tone
            }
        };
        let (img, _) = drawn(4, 10, 40, [20, 230], striped);
        let centres = [(75.0, 335.0), (75.0, 75.0), (335.0, 75.0)];
        let partial = footprint(Kind::Partial, &centres);
        let shown = measure(&img, &found(Symbology::QrCode, None, partial));
        assert!(close(shown.unit, 10.0), "{shown:?}");
    }

    /// An outline is read a little past each eighth of its sides, and a scan
    /// line with two lines on each side of it, a pixel apart.
    #[test]
    fn a_symbol_is_read_along_these_lines() {
        let same = |line: &(Place, Place), wanted: (Place, Place)| {
            let near = |a: Place, b: Place| (a.0 - b.0).hypot(a.1 - b.1) < 0.01;
            assert!(
                near(line.0, wanted.0) && near(line.1, wanted.1),
                "{line:?} is not {wanted:?}"
            );
        };
        let outline = [(0.0, 0.0), (80.0, 0.0), (80.0, 80.0), (0.0, 80.0)];
        let ways = across(&footprint(Kind::Quad, &outline));
        assert_eq!(ways.iter().map(Vec::len).collect::<Vec<_>>(), [7, 7]);
        for (line, at) in [11.04, 21.04, 31.04, 41.04, 51.04, 61.04, 71.04]
            .into_iter()
            .enumerate()
        {
            same(&ways[0][line], ((0.0, at), (80.0, at)));
            same(&ways[1][line], ((at, 0.0), (at, 80.0)));
        }
        let ways = across(&footprint(Kind::Segment, &[(10.0, 20.0), (40.0, 60.0)]));
        assert_eq!(ways.iter().map(Vec::len).collect::<Vec<_>>(), [5]);
        for (line, wanted) in [
            ((11.6, 18.8), (41.6, 58.8)),
            ((10.8, 19.4), (40.8, 59.4)),
            ((10.0, 20.0), (40.0, 60.0)),
            ((9.2, 20.6), (39.2, 60.6)),
            ((8.4, 21.2), (38.4, 61.2)),
        ]
        .into_iter()
        .enumerate()
        {
            same(&ways[0][line], wanted);
        }
    }

    /// A line reads its two tones and where they change, whatever strays over
    /// it, and however short it is.
    #[test]
    fn a_line_reads_its_two_tones_and_where_they_change() {
        let read = |greys: &[u8], from: f32, to: f32| {
            let width = u32::try_from(greys.len()).unwrap();
            let img = picture(width, 3, |x, _| greys[x as usize]);
            Line::read(&img, (from, 1.5), (to, 1.5))
        };
        // bars of ten pixels, with three black pixels on the first one and
        // three white ones on the second: under a twentieth of the line each
        let mut bars: Vec<u8> = (0..100)
            .map(|x| if x / 10 % 2 == 0 { 100 } else { 150 })
            .collect();
        bars[2..5].fill(0);
        bars[14..17].fill(255);
        let line = read(&bars, 0.0, 100.0).unwrap();
        assert_eq!((line.length, line.gap), (100.0, 50.0));
        // the greys are whole numbers: a cut is right to a tenth of a pixel
        let changes = |line: &Line, wanted: &[f32]| {
            line.cuts.len() == wanted.len()
                && std::iter::zip(&line.cuts, wanted).all(|(cut, at)| (cut - at).abs() < 0.1)
        };
        let ends = [10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0, 90.0];
        assert!(changes(&line, &ends), "{line:?}");
        // too short to leave a sample to noise: its extremes are its tones
        let two = [100, 100, 100, 100, 200, 200, 200, 200];
        let line = read(&two, 0.0, 8.0).unwrap();
        assert!(line.gap == 100.0 && changes(&line, &[4.0]), "{line:?}");
        // a line of one pixel is read, a shorter one is not
        assert_eq!(read(&two, 3.0, 4.0).map(|line| line.length), Some(1.0));
        assert_eq!(read(&two, 3.0, 3.75), None);
    }

    /// The ends of a line are its first and its last change of tone, each from
    /// its own side.
    #[test]
    fn the_ends_of_a_line_are_counted_from_each_side() {
        let line = |cuts: &[f32]| Line {
            length: 30.0,
            gap: 200.0,
            cuts: cuts.to_vec(),
        };
        let ends = |cuts: &[f32]| line(cuts).ends().collect::<Vec<_>>();
        assert_eq!(ends(&[4.0, 9.0, 20.0]), [4.0, 10.0]);
        assert_eq!(ends(&[]), [0.0; 0]);
    }

    /// The narrowest bars of a linear symbol give its size, along the scan
    /// line and the lines beside it, at any angle.
    #[test]
    fn a_narrow_bar_is_measured_along_the_scan_line() {
        // the widths of Code 128, start B then a few characters
        let widths = [
            2, 1, 1, 2, 1, 4, 1, 1, 1, 3, 2, 3, 1, 2, 2, 2, 1, 3, 2, 3, 3, 1, 1, 1, 2,
        ];
        for narrow in [2u32, 6] {
            let mut bars = Vec::new();
            for (at, width) in widths.iter().enumerate() {
                bars.extend(std::iter::repeat_n(at % 2 == 0, (width * narrow) as usize));
            }
            let length = u32::try_from(bars.len()).unwrap();
            let img = picture(length + 40, 40, |x, _| {
                let bar = x.checked_sub(20).and_then(|x| bars.get(x as usize));
                if bar.copied().unwrap_or(false) {
                    30
                } else {
                    200
                }
            });
            let end = (20 + length) as f32;
            for (from, to) in [((20.0, 20.0), (end, 20.0)), ((20.0, 10.0), (end, 30.0))] {
                let segment = footprint(Kind::Segment, &[from, to]);
                let shown = measure(&img, &found(Symbology::Code128, None, segment));
                assert!(close(shown.unit, narrow as f32), "{narrow}: {shown:?}");
                assert_eq!((shown.gap, shown.textured), (Some(170.0), None));
                assert_eq!(shown.is_small(), narrow == 2);
            }
        }
    }

    /// Grey specks around the middle of the range do not cut a wide bar, and
    /// the narrow bars of a symbol made of tall rows are still seen.
    #[test]
    fn specks_around_the_middle_cut_no_bar() {
        // wide bars alone, with a speck in each that passes the middle
        let speckled = |x: u32| match (x / 12 % 2, x % 12) {
            (0, 5) | (1, 6) => 120,
            (_, 5 | 6) => 135,
            (0, _) => 0,
            _ => 255,
        };
        let img = picture(280, 60, |x, _| speckled(x));
        let segment = footprint(Kind::Segment, &[(12.0, 30.0), (252.0, 30.0)]);
        let shown = measure(&img, &found(Symbology::Itf, None, segment));
        assert!(close(shown.unit, 12.0), "{shown:?}");
        // rows of 14 pixels, bars of 2 or 14 by turns: the narrower way counts
        for (narrow, high) in [(2, 14), (14, 2)] {
            let img = picture(140, 140, |x, y| {
                if (x / narrow + y / high).is_multiple_of(2) {
                    0
                } else {
                    255
                }
            });
            let outline = [(0.0, 0.0), (140.0, 0.0), (140.0, 140.0), (0.0, 140.0)];
            let found = found(Symbology::Pdf417, None, footprint(Kind::Quad, &outline));
            let shown = measure(&img, &found);
            assert!(close(shown.unit, 2.0), "{narrow} {high}: {shown:?}");
        }
    }

    /// A scan line can run along the edge of the bars, where they are pale:
    /// the lines beside it see their tones.
    #[test]
    fn the_tones_are_those_of_the_bars_and_not_of_their_edge() {
        let bars = |x: u32, y: u32| match (x / 4 % 2, y) {
            (0, 21..) => 0,
            (0, 20) => 200,
            _ => 255,
        };
        let img = picture(200, 60, bars);
        let segment = footprint(Kind::Segment, &[(8.0, 20.5), (188.0, 20.5)]);
        let shown = measure(&img, &found(Symbology::Ean13, None, segment));
        assert_eq!(shown.gap, Some(255.0));
        assert!(close(shown.unit, 4.0), "{shown:?}");
    }

    /// The tones are pale under 80 levels, at any grey.
    #[test]
    fn two_tones_are_compared_at_any_grey() {
        for (tones, pale) in [
            ([100, 179], true),
            ([100, 180], false),
            ([0, 79], true),
            ([0, 80], false),
            ([176, 255], true),
        ] {
            let (img, outline) = drawn(2, 8, 32, tones, flat);
            let shown = measure(&img, &found(Symbology::QrCode, Some(2), outline));
            assert_eq!(shown.gap, Some(f32::from(tones[1] - tones[0])));
            assert_eq!(
                (shown.is_pale(), shown.is_plain()),
                (pale, !pale),
                "{tones:?}"
            );
        }
    }

    /// A square that holds two tones carries a drawing. A clean code has none,
    /// a mark over few squares is no texture, and squares under eight pixels
    /// are not judged.
    #[test]
    fn a_drawing_is_counted_by_the_squares_that_carry_it() {
        let checked = |column: u32, row: u32, dx: u32, _: u32, tone: u8| {
            let on_a_finder = |at: u32, other: u32| at < 8 && !(8..=20).contains(&other);
            let free = on_a_finder(column, row) || on_a_finder(row, column) || column > 20;
            if !free && row > 8 && dx >= 5 {
                255 - tone
            } else {
                tone
            }
        };
        let of = |pitch, paint: &dyn Fn(u32, u32, u32, u32, u8) -> u8| {
            let (img, outline) = drawn(3, pitch, 4 * pitch, [0, 255], paint);
            measure(&img, &found(Symbology::QrCode, Some(3), outline))
        };
        let clean = of(10, &flat);
        assert_eq!((clean.textured, clean.is_textured()), (Some(0.0), false));
        let drawn_over = of(10, &checked);
        assert!(drawn_over.is_textured(), "{drawn_over:?}");
        let mark = of(10, &|column, row, dx, dy, tone| {
            let inside = (12..17).contains(&column) && (12..17).contains(&row);
            if inside {
                checked(column, row, dx, dy, tone)
            } else {
                tone
            }
        });
        assert!(!mark.is_textured(), "{mark:?}");
        assert!(mark.textured.unwrap() > 0.0, "{mark:?}");
        assert_eq!(of(7, &checked).textured, None);
        // squares are read on the grid of the symbol, or not at all
        let (img, _) = drawn(3, 10, 40, [0, 255], checked);
        let aside = footprint(
            Kind::Quad,
            &[(75.0, 75.0), (365.0, 75.0), (365.0, 365.0), (75.0, 365.0)],
        );
        let shown = measure(&img, &found(Symbology::QrCode, Some(3), aside));
        assert_eq!(shown.textured, None);
    }

    /// A square holds two tones when they are more than half of the gap apart:
    /// half of it is still the noise of one.
    #[test]
    fn half_of_the_gap_is_not_a_drawing() {
        let of = |mark: u8| {
            let (img, outline) = drawn(3, 12, 48, [0, 200], |column, row, dx, _, tone| {
                let inside = (12..17).contains(&column) && (12..17).contains(&row);
                if inside && tone == 0 && dx >= 5 {
                    mark
                } else {
                    tone
                }
            });
            let shown = measure(&img, &found(Symbology::QrCode, Some(3), outline));
            assert_eq!(shown.gap, Some(200.0), "{shown:?}");
            shown.textured.unwrap()
        };
        assert_eq!(of(100), 0.0);
        assert!(of(110) > 0.0);
    }

    /// Nothing is said of a symbol no reader placed, nor of a flat picture.
    #[test]
    fn what_is_not_measured_is_not_said() {
        let (img, _) = drawn(1, 8, 32, [0, 255], flat);
        for (kind, points) in [
            (Kind::Unavailable, vec![]),
            (Kind::Partial, vec![(40.0, 40.0)]),
            (Kind::Segment, vec![(40.0, 40.0), (40.2, 40.0)]),
        ] {
            for symbology in [Symbology::QrCode, Symbology::Code128] {
                let nowhere = found(symbology, None, footprint(kind, &points));
                assert_eq!(measure(&img, &nowhere), Shown::default(), "{kind:?}");
            }
        }
        let grey = picture(100, 100, |_, _| 128);
        let segment = footprint(Kind::Segment, &[(10.0, 50.0), (90.0, 50.0)]);
        let shown = measure(&grey, &found(Symbology::Code39, None, segment));
        assert_eq!((shown.unit, shown.gap), (None, Some(0.0)));
        assert!(!shown.is_small() && !shown.is_pale() && !shown.is_plain());
    }
}
