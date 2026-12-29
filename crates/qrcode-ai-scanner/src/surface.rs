//! What the pixels of the picture say of one printed copy of a QR Code: its
//! polarity, its two tones and the space around it, side by side (spec/01
//! § Occurrences, `surface`).
//!
//! Everything is read where a reader measured the copy, on the pixels the
//! caller gave. The function patterns of the symbol (its three finders and
//! two timing lines) are drawn the same in every QR Code, so their modules
//! say which tone is dark, which is light, and whether the outline and the
//! version are those of the symbol: when too few of them read as drawn,
//! nothing is said.
//!
//! The space around the copy is read to the four modules ISO/IEC 18004 asks
//! for, and never past the edge of the picture: what lies outside is not
//! light, it was not seen, and each side says how much of it was. Light falls
//! unevenly on a picture: a place is dark or light by the tones that the
//! symbol has beside it, not by those of the whole symbol, and what darkens
//! little by little on the way out is not a mark. A place that darkens at once
//! without the tone of the ink may be a shadow as well as a pale print: the
//! side then does not say how far it is clear.
//!
//! A mark may be as thin as a pixel. The space is read in strips of half a
//! module, each by its mean and then by its rows of pixels: a thin line is lost
//! in the first and stands out in the second.
//!
//! The module states what is there and holds no grade: detections and score
//! are the same without it. The hints read its grid and its quiet zone, to say
//! what a picture shows and nothing else (`score::shown`).

use std::cell::LazyCell;

use crate::engine::occurrence::{Footprint, Kind};
use crate::input::LumaImage;
use crate::ladder::mean_side;
use crate::matrix::sampler::{Homography, sample_bilinear};
use crate::report::{OccurrenceSurface, Point, QuietSide};

/// The smallest share of the finder and timing modules that must read as
/// ISO/IEC 18004 draws them, in one polarity, for the copy to be described.
const LEAST_FIT: f32 = 0.85;

/// Fewest grey levels between the two tones: under it the picture does not
/// say which modules are dark.
const LEAST_CONTRAST: u8 = 16;

/// The smallest module pitch an unknown version is looked for at, in pixels.
const LEAST_PITCH: f32 = 0.9;

/// How far out the space is read, in tenths of a module: the four modules of
/// the quiet zone of a QR Code.
const FARTHEST: u8 = 40;

/// The strips a side is read in, from the symbol out: half a module each.
const STRIPS: u8 = 8;

/// The strips that lie less than one module from the symbol. A measured
/// outline may be off by that much, and its own dark modules are not a mark:
/// there, only the places where the outer modules of the symbol have the tone
/// of the ground are read.
const NEAR_STRIPS: u8 = 2;

/// How many rows of the symbol say which tones it has beside a side: those of
/// a finder.
const DEPTH: usize = 7;

/// How far along the side they are looked for, in modules each way.
const REACH: usize = 4;

/// What the space seen is rounded by, in modules: it is told to the nearest
/// tenth, so a margin drawn two modules wide is told two modules wide when its
/// outline is a hundredth of a module off, or the projection rounds it.
const HALF_A_TENTH: f32 = 0.05;

/// The offsets of the lattice half a module is read over, in modules.
const HALF_LATTICE: [f32; 3] = [-1.0 / 6.0, 0.0, 1.0 / 6.0];

/// Where the central half of a module is read, in modules from its first edge.
const CENTRAL_HALF: [f32; 3] = [0.25, 0.5, 0.75];

/// The offsets of the lattice a module of `pitch` pixels is read over, in
/// modules: its central half, or as much of it as keeps the four pixels of a
/// sample inside the module. At one pixel a module, that is its centre alone.
fn module_lattice(pitch: f32) -> [f32; 3] {
    let reach = (0.5 - 0.5 / pitch).clamp(0.0, 0.25);
    [-reach, 0.0, reach]
}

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

/// The grid of a QR Code over the outline a reader measured, in module
/// coordinates: (0, 0) is the outline's first corner, (N, N) the third.
pub(crate) struct Grid<'a> {
    img: &'a LumaImage,
    to_image: Homography,
    /// Modules per side.
    size: u8,
}

impl Grid<'_> {
    /// Modules per side.
    pub(crate) fn size(&self) -> u8 {
        self.size
    }

    /// The grey levels between the darkest and the lightest place of the
    /// central half of a module.
    pub(crate) fn spread(&self, column: u8, row: u8) -> u8 {
        let (mut dark, mut light) = (u8::MAX, u8::MIN);
        for down in CENTRAL_HALF {
            for across in CENTRAL_HALF {
                let place = (f32::from(column) + across, f32::from(row) + down);
                let grey = self.grey(place.0, place.1, &[0.0]);
                dark = dark.min(grey);
                light = light.max(grey);
            }
        }
        light.saturating_sub(dark)
    }

    /// Where a point of the grid lies in the picture, in pixel-edge
    /// coordinates; `None` past the horizon of the projection.
    fn place(&self, u: f32, v: f32) -> Option<(f32, f32)> {
        let side = f32::from(self.size);
        self.to_image.apply(u / side, v / side)
    }

    /// Whether a point of the grid lies in the picture.
    #[expect(
        clippy::cast_precision_loss,
        reason = "image sides are bounded by Limits::max_dimension, exact in f32"
    )]
    fn sees(&self, u: f32, v: f32) -> bool {
        self.place(u, v).is_some_and(|(x, y)| {
            (0.0..=self.img.width() as f32).contains(&x)
                && (0.0..=self.img.height() as f32).contains(&y)
        })
    }

    /// The mean grey of a lattice around a point of the grid. A point on the
    /// last half pixel of the picture reads its last pixel, never the white
    /// the sampler puts outside.
    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "image sides and a count of at most nine are exact in f32, and a mean of u8 is in 0..=255"
    )]
    fn grey(&self, u: f32, v: f32, lattice: &[f32]) -> u8 {
        let last = |side: u32| side.saturating_sub(1) as f32;
        let (right, bottom) = (last(self.img.width()), last(self.img.height()));
        let mut sum = 0.0;
        for dv in lattice {
            for du in lattice {
                sum += self.place(u + du, v + dv).map_or(255.0, |(x, y)| {
                    // pixel edges → the sampler's pixel centres
                    let (x, y) = ((x - 0.5).clamp(0.0, right), (y - 0.5).clamp(0.0, bottom));
                    f32::from(sample_bilinear(self.img, x, y))
                });
            }
        }
        let samples = (lattice.len() * lattice.len()).max(1) as f32;
        (sum / samples).round().clamp(0.0, 255.0) as u8
    }

    /// The grey of the pixel that holds a point of the grid. A line one pixel
    /// wide keeps its tone there; a mean with the pixels beside it is paler.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a position in the picture, whose sides a u32 holds: one before it is its first pixel"
    )]
    fn pixel(&self, u: f32, v: f32) -> u8 {
        let within = |at: f32, side: u32| (at as u32).min(side.saturating_sub(1)) as usize;
        let of_the_picture = |(x, y)| {
            let row = within(y, self.img.height()) * self.img.width() as usize;
            let at = row + within(x, self.img.width());
            self.img.data().get(at).copied()
        };
        self.place(u, v).and_then(of_the_picture).unwrap_or(u8::MAX)
    }

    /// Calls `each` with every module of the finders and of the timing lines:
    /// its column, its row and whether it is drawn dark.
    fn function_modules(&self, mut each: impl FnMut(u8, u8, bool)) {
        let far = self.size - 7;
        for (left, top) in [(0, 0), (far, 0), (0, far)] {
            for row in 0..7u8 {
                for column in 0..7u8 {
                    let ring = row == 0 || row == 6 || column == 0 || column == 6;
                    let core = (2..=4).contains(&row) && (2..=4).contains(&column);
                    each(left + column, top + row, ring || core);
                }
            }
        }
        for at in 8..self.size - 8 {
            each(at, 6, at % 2 == 0);
            each(6, at, at % 2 == 0);
        }
    }

    /// The greys of the function modules, those drawn dark then those drawn
    /// light, each sorted.
    fn tones(&self, lattice: &[f32]) -> [Vec<u8>; 2] {
        let mut tones = [Vec::with_capacity(256), Vec::with_capacity(256)];
        self.function_modules(|column, row, dark| {
            let grey = self.grey(f32::from(column) + 0.5, f32::from(row) + 0.5, lattice);
            tones[usize::from(!dark)].push(grey);
        });
        for tone in &mut tones {
            tone.sort_unstable();
        }
        tones
    }
}

/// What the function modules of a grid say.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Read {
    /// The share of them that read as drawn, or as the reverse when that is
    /// the larger share.
    fit: f32,
    light_on_dark: bool,
    /// The median grey of the darker tone and of the lighter one.
    dark: u8,
    light: u8,
}

/// Reads the two sorted tones of a grid; `None` when they are too close.
#[expect(
    clippy::cast_precision_loss,
    reason = "counts of at most 469 modules are exact in f32"
)]
fn read(tones: &[Vec<u8>; 2]) -> Option<Read> {
    let median = |tone: &[u8]| tone.get(tone.len() / 2).copied();
    let (drawn_dark, drawn_light) = (median(&tones[0])?, median(&tones[1])?);
    let light_on_dark = drawn_dark > drawn_light;
    let (dark, light) = (drawn_dark.min(drawn_light), drawn_dark.max(drawn_light));
    if light - dark < LEAST_CONTRAST {
        return None;
    }
    let midpoint = dark + (light - dark) / 2;
    let darker = |tone: &[u8]| tone.iter().filter(|grey| **grey <= midpoint).count();
    let as_drawn = darker(&tones[0]) + tones[1].len() - darker(&tones[1]);
    let all = tones[0].len() + tones[1].len();
    let fitting = if light_on_dark {
        all - as_drawn
    } else {
        as_drawn
    };
    Some(Read {
        fit: fitting as f32 / all as f32,
        light_on_dark,
        dark,
        light,
    })
}

/// The outline, `edge` pixels a side, as the grid of a version, and what its
/// function modules say when enough of them read as drawn.
fn grid_of(
    img: &LumaImage,
    to_image: Homography,
    edge: f32,
    version: u8,
) -> Option<(Grid<'_>, Read)> {
    let size = version.checked_mul(4)?.checked_add(17)?;
    let grid = Grid {
        img,
        to_image,
        size,
    };
    let read = read(&grid.tones(&module_lattice(edge / f32::from(size))))?;
    (read.fit >= LEAST_FIT).then_some((grid, read))
}

/// The version whose function patterns lie where the picture has them, for a
/// symbol whose reader does not say its own: the best fit of a quick reading,
/// one point a module.
fn version_of(img: &LumaImage, to_image: Homography, edge: f32) -> Option<u8> {
    let mut best: Option<(f32, u8)> = None;
    for version in 1..=40u8 {
        let size = version * 4 + 17;
        if edge / f32::from(size) < LEAST_PITCH {
            break;
        }
        let grid = Grid {
            img,
            to_image,
            size,
        };
        if let Some(read) = read(&grid.tones(&[0.0]))
            && best.is_none_or(|(fit, _)| read.fit > fit)
        {
            best = Some((read.fit, version));
        }
    }
    best.map(|(_, version)| version)
}

/// A side of the symbol, from one corner of its outline to the next.
#[derive(Clone, Copy)]
struct Side(u8);

impl Side {
    /// The point `along` modules from the side's first corner and `out`
    /// modules away from the symbol.
    fn at(self, along: f32, out: f32, size: u8) -> (f32, f32) {
        let size = f32::from(size);
        match self.0 {
            0 => (along, -out),
            1 => (size + out, along),
            2 => (size - along, size + out),
            _ => (-out, size - along),
        }
    }
}

/// What a place of the space beside a symbol is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tone {
    /// It has the tone of the ground, or the light falls little by little there.
    Ground,
    /// It is nearer the other tone than the place before it, and has not that
    /// tone: a pale print, or a shadow.
    MarkOrShadow,
    /// It has gone three quarters of the way from the ground of the symbol to
    /// its other tone.
    Mark,
}

/// The two tones that the symbol has beside a place of its side, and which of
/// them is its ground there.
#[derive(Debug, Clone, Copy)]
struct Beside {
    ground: u8,
    other: u8,
    light_on_dark: bool,
}

impl Beside {
    fn of(dark: u8, light: u8, light_on_dark: bool) -> Self {
        let (ground, other) = if light_on_dark {
            (dark, light)
        } else {
            (light, dark)
        };
        Self {
            ground,
            other,
            light_on_dark,
        }
    }

    /// Whether a grey has gone as far as `tone`, on the way from the ground to
    /// the other tone.
    fn reaches(self, grey: u8, tone: u8) -> bool {
        if self.light_on_dark {
            grey > tone
        } else {
            grey <= tone
        }
    }

    /// Whether a grey is nearer the other tone than `last`, the grey of the
    /// space before it.
    fn leaves_the_ground(self, grey: u8, last: u8) -> bool {
        self.reaches(grey, u8::midpoint(last, self.other))
    }

    /// How far a grey lies from `last` on the way to the other tone, and less
    /// than nothing on the other side of it.
    fn way_from(self, last: u8, grey: u8) -> i16 {
        if self.light_on_dark {
            i16::from(grey) - i16::from(last)
        } else {
            i16::from(last) - i16::from(grey)
        }
    }

    /// What a grey is, next to a place of the space that has the grey `last`.
    fn tone_of(self, grey: u8, last: u8) -> Tone {
        let three_quarters = u8::midpoint(u8::midpoint(self.ground, self.other), self.other);
        if self.reaches(grey, three_quarters) {
            Tone::Mark
        } else if self.leaves_the_ground(grey, last) {
            Tone::MarkOrShadow
        } else {
            Tone::Ground
        }
    }
}

/// Half a module of a side, and the space beside it as far as it was read.
struct Place {
    /// Its middle, in modules from the first corner of the side.
    along: f32,
    beside: Beside,
    /// The grey of the space before the strip that is read.
    last: u8,
    /// The mean grey of that strip.
    here: u8,
    /// Whether the outer module of the symbol has not the tone of the ground
    /// there: what lies near may be that module, which a short outline cuts.
    at_a_mark: bool,
    /// The same of a row of its pixels, for what a row near it is.
    at_a_line: bool,
}

/// The two tones beside each module of a side. Any window of that size holds
/// both, whatever the symbol says: the lightest fifth and the darkest one are
/// left out, for the noise. The tones of the whole symbol stand in where the
/// two are less than half as far apart as its own, by the light there: one of
/// them is then not a tone, but the edge of a module. The darker one is never
/// lighter than that of the whole symbol in the same light: at two pixels a
/// module, a sample takes some of the paper beside the ink.
fn tones_beside(grid: &Grid<'_>, side: Side, read: Read) -> Vec<Beside> {
    let half = |module: u8| f32::from(module) + 0.5;
    let greys: Vec<[u8; DEPTH]> = (0..grid.size)
        .map(|along| {
            let mut deep = 0u8..;
            std::array::from_fn(|_| {
                let inside = half(deep.next().unwrap_or_default());
                let (u, v) = side.at(half(along), -inside, grid.size);
                grid.grey(u, v, &[0.0])
            })
        })
        .collect();
    let apart = |dark: u8, light: u8| u32::from(light.saturating_sub(dark));
    let in_the_light_of = |light: u8| {
        let dark = u16::from(read.dark) * u16::from(light) / u16::from(read.light).max(1);
        u8::try_from(dark).unwrap_or(u8::MAX)
    };
    let are_tones = |dark: u8, light: u8| {
        dark < light
            && 2 * apart(dark, light) * u32::from(read.light)
                >= apart(read.dark, read.light) * u32::from(light)
    };
    (0..greys.len())
        .map(|along| {
            let window = along.saturating_sub(REACH)..greys.len().min(along + REACH + 1);
            let beside = greys.get(window).unwrap_or_default();
            let mut beside: Vec<u8> = beside.iter().flatten().copied().collect();
            beside.sort_unstable();
            let fifth = beside.len() / 5;
            let (dark, light) = beside
                .get(fifth)
                .copied()
                .zip(beside.iter().rev().nth(fifth).copied())
                .filter(|(dark, light)| are_tones(*dark, *light))
                .map_or((read.dark, read.light), |(dark, light)| {
                    (dark.min(in_the_light_of(light)), light)
                });
            Beside::of(dark, light, read.light_on_dark)
        })
        .collect()
}

/// The mean grey of the row of pixels that half a module of a side has at
/// `out` modules from the symbol.
fn row_grey(grid: &Grid<'_>, side: Side, along: f32, out: f32) -> u8 {
    let mut sum = 0;
    for across in HALF_LATTICE {
        let (u, v) = side.at(along + across, out, grid.size);
        sum += u16::from(grid.pixel(u, v));
    }
    u8::try_from(sum / 3).unwrap_or(u8::MAX)
}

/// How far from the ground a line of ink goes that runs along a module of the
/// side, `out` modules from the symbol; `None` without one. What a strip is
/// asked, asked of one row of its pixels: a line thinner than the strip pales
/// in the mean of it, and stands out from that mean.
///
/// A line as thin as a pixel may lie across two, each half as dark: no pixel
/// then has its tone, and it is not seen.
fn line_at(grid: &Grid<'_>, side: Side, places: &[Place], near: bool, out: f32) -> Option<i16> {
    let tone = |at: usize| {
        let place = places
            .get(at)
            .filter(|at| !(near && (at.at_a_mark || at.at_a_line)))?;
        let (u, v) = side.at(place.along, out, grid.size);
        // one pixel first: nearly every place is ground, and is left at once
        if !place.beside.leaves_the_ground(grid.pixel(u, v), place.here) {
            return None;
        }
        let row = row_grey(grid, side, place.along, out);
        let tone = place.beside.tone_of(row, place.last);
        (tone != Tone::Ground).then(|| (tone, place.beside.way_from(place.last, row)))
    };
    // of two places side by side, one has an odd number
    let pairs = (1..places.len()).step_by(2).filter_map(|at| {
        let (here, far) = tone(at)?;
        let beside = [at - 1, at + 1].into_iter().filter_map(tone);
        beside
            .filter(|(next, _)| here == Tone::Mark || *next == Tone::Mark)
            .map(|(_, next)| next.max(far))
            .max()
    });
    pairs.max()
}

/// How far the lightest pixel of these rows lies from the ground, on the side
/// that has no ink. The grain of a picture goes as far on one side as on the
/// other, and a line on one alone: a line goes twice as far as the grain does.
fn grain_of(grid: &Grid<'_>, side: Side, places: &[Place], rows: impl Iterator<Item = f32>) -> i16 {
    let away = |out: f32| {
        places.iter().map(move |place| {
            let (u, v) = side.at(place.along, out, grid.size);
            -place.beside.way_from(place.last, grid.pixel(u, v))
        })
    };
    rows.flat_map(away).max().unwrap_or(0)
}

/// How many rows a strip beside a side is read in for a line thinner than it:
/// as many as leave none deeper than half a pixel, by the pitch of the picture
/// in the middle of the side.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a module of a picture has fewer pixels than a u16 counts, and more are read as that many"
)]
fn rows_of_a_strip(grid: &Grid<'_>, side: Side) -> u16 {
    let place = |out: f32| {
        let (u, v) = side.at(f32::from(grid.size) / 2.0, out, grid.size);
        grid.place(u, v)
    };
    // half a module in half pixels, or a module in pixels
    let pitch = place(0.0)
        .zip(place(1.0))
        .map_or(1.0, |((ax, ay), (bx, by))| (bx - ax).hypot(by - ay));
    (pitch.ceil() as u16).max(1)
}

/// How much of the quiet zone of one side lies in the picture, and how much
/// of that has the tone of the ground: `None` when all that stands there may
/// be a shadow.
fn quiet_side(grid: &Grid<'_>, side: Side, read: Read) -> QuietSide {
    // a strip is straight in the picture, so it lies in it when its ends do.
    // They are looked at a tenth of a module inside: a symbol that touches the
    // edge of the picture has them on that edge, and the outline is measured
    let within = 2.0 * HALF_A_TENTH;
    let in_picture = |out: f32| {
        [within, f32::from(grid.size) - within]
            .into_iter()
            .all(|along| {
                let (u, v) = side.at(along, out, grid.size);
                grid.sees(u, v)
            })
    };
    let mut seen = 0.0;
    for tenth in 1..=FARTHEST {
        let out = f32::from(tenth) / 10.0;
        if !in_picture(out - HALF_A_TENTH) {
            break;
        }
        seen = out;
    }
    let grey = |along: f32, out: f32| {
        let (u, v) = side.at(along, out, grid.size);
        grid.grey(u, v, &HALF_LATTICE)
    };
    let mut places: Vec<Place> = tones_beside(grid, side, read)
        .into_iter()
        .flat_map(|beside| [beside; 2])
        .zip(0u16..)
        .map(|(beside, half)| {
            let along = f32::from(half) / 2.0 + 0.25;
            let off_the_ground = |inside: u8| beside.leaves_the_ground(inside, beside.ground);
            Place {
                along,
                beside,
                last: beside.ground,
                here: beside.ground,
                at_a_mark: off_the_ground(grey(along, -0.25)),
                at_a_line: off_the_ground(row_grey(grid, side, along, -0.25)),
            }
        })
        .collect();
    let rows = rows_of_a_strip(grid, side);
    // where the first place starts that may be a shadow
    let mut doubtful: Option<f32> = None;
    for strip in 0..STRIPS {
        let from = f32::from(strip) / 2.0;
        if from >= seen {
            break;
        }
        // the last one may be cut by the edge of the picture
        let until = seen.min(from + 0.5);
        for place in &mut places {
            place.here = grey(place.along, f32::midpoint(from, until));
        }
        // the edge of a mark may fill a part of the strip before
        let told = |ink: f32, first: Option<f32>| QuietSide {
            clear: Some(first.filter(|first| ink - first <= 0.5).unwrap_or(ink)),
            seen,
        };
        // a module of the symbol that a short outline cuts is no mark
        let near = strip < NEAR_STRIPS;
        let row_lies = |row: u16| {
            let share = (f32::from(row) + 0.5) / f32::from(rows);
            from + (until - from) * share
        };
        let grain = LazyCell::new(|| grain_of(grid, side, &places, (0..rows).map(row_lies)));
        let line = (0..rows).map(row_lies).find(|out| {
            line_at(grid, side, &places, near, *out).is_some_and(|far| far >= 2 * *grain)
        });
        // to the nearest half of a module, like a mark: one that starts where
        // the space seen ends takes nothing from it
        let line = line
            .map(|out| (2.0 * out).round() / 2.0)
            .filter(|starts| *starts < seen);
        // a mark covers a module of the side: two halves side by side
        let (mut run, mut has_ink) = (0, false);
        for place in &mut places {
            let tone = place.beside.tone_of(place.here, place.last);
            if tone == Tone::Ground {
                // light that falls slowly is followed, half of the way
                place.last = u8::midpoint(place.last, place.here);
            }
            if tone == Tone::Ground || (near && place.at_a_mark) {
                (run, has_ink) = (0, false);
                continue;
            }
            run += 1;
            has_ink |= tone == Tone::Mark;
            if run >= 2 {
                doubtful = doubtful.or(Some(from));
                if has_ink {
                    return told(from, doubtful);
                }
            }
        }
        // no mark fills the strip, and a line may lie in it all the same
        if let Some(starts) = line {
            return told(starts, doubtful);
        }
    }
    QuietSide {
        clear: doubtful.is_none().then_some(seen),
        seen,
    }
}

/// The reflectance of a grey, to a thousandth.
fn reflectance(grey: u8) -> f32 {
    let share = f32::from(LINEAR[usize::from(grey)]) / 65_535.0;
    (share * 1000.0).round() / 1000.0
}

/// The grid of the copy `footprint` of a QR Code of `version` (looked for when
/// no engine measured it), and what its function patterns say of it. `None`
/// when the footprint is no outline, and when these patterns are not found.
fn read_grid<'a>(
    img: &'a LumaImage,
    footprint: &Footprint,
    version: Option<u8>,
) -> Option<(Grid<'a>, Read)> {
    let (to_image, edge) = outline_of(footprint)?;
    let version = match version {
        Some(version) => version,
        None => version_of(img, to_image, edge)?,
    };
    if !(1..=40).contains(&version) {
        return None;
    }
    grid_of(img, to_image, edge, version)
}

/// The map of the outline of a footprint, and its side in pixels: the mean of
/// its four. `None` when the footprint is no outline.
fn outline_of(footprint: &Footprint) -> Option<(Homography, f32)> {
    if footprint.kind != Kind::Quad {
        return None;
    }
    let corners = <[Point; 4]>::try_from(footprint.points.as_slice()).ok()?;
    let to_image = Homography::unit_square_to_quad(corners.map(|p| (p.x, p.y)))?;
    Some((to_image, mean_side(corners)))
}

/// The version whose function patterns lie best on the outline a reader
/// measured, however well they do: for who looks at them closer.
pub(crate) fn likely_version(img: &LumaImage, footprint: &Footprint) -> Option<u8> {
    let (to_image, edge) = outline_of(footprint)?;
    version_of(img, to_image, edge)
}

/// The grid alone, for who reads the modules and not their tones.
pub(crate) fn grid<'a>(
    img: &'a LumaImage,
    footprint: &Footprint,
    version: Option<u8>,
) -> Option<Grid<'a>> {
    read_grid(img, footprint, version).map(|(grid, _)| grid)
}

/// What the picture shows of the copy `footprint` of a QR Code of `version`
/// (looked for when no engine measured it). `None` when the footprint is no
/// outline, and when the function patterns of the symbol are not found on it.
pub(crate) fn measure(
    img: &LumaImage,
    footprint: &Footprint,
    version: Option<u8>,
) -> Option<OccurrenceSurface> {
    let (grid, read) = read_grid(img, footprint, version)?;
    let side = |number| quiet_side(&grid, Side(number), read);
    Some(OccurrenceSurface {
        light_on_dark: read.light_on_dark,
        dark_reflectance: reflectance(read.dark),
        light_reflectance: reflectance(read.light),
        quiet_zone: [side(0), side(1), side(2), side(3)],
    })
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::float_cmp,
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]

    use super::*;
    use crate::report::EngineKind;

    const WHITE: u8 = 255;
    const BLACK: u8 = 0;

    /// A picture of a symbol: `margin` modules of its light tone around it on
    /// each side (left, top, right, bottom), then `beyond` modules of another
    /// tone, and the outline of the symbol, in pixel edges.
    struct Drawn {
        rows: Vec<Vec<bool>>,
        version: u8,
        scale: usize,
        margin: [usize; 4],
        beyond: usize,
        ink: u8,
        paper: u8,
        ground: u8,
    }

    impl Drawn {
        fn of(text: &str) -> Self {
            let code = qrcode::QrCode::with_error_correction_level(text, qrcode::EcLevel::M)
                .expect("a symbol");
            let width = code.width();
            let colours = code.to_colors();
            let rows = colours
                .chunks(width)
                .map(|row| row.iter().map(|c| *c == qrcode::Color::Dark).collect())
                .collect();
            Self {
                rows,
                version: ((width - 17) / 4) as u8,
                scale: 4,
                margin: [4; 4],
                beyond: 0,
                ink: BLACK,
                paper: WHITE,
                ground: BLACK,
            }
        }

        fn image(&self) -> (LumaImage, Footprint) {
            let side = self.rows.len();
            let [left, top, right, bottom] = self.margin;
            let around = 2 * self.beyond;
            let (wide, high) = (side + left + right + around, side + top + bottom + around);
            let mut data = Vec::with_capacity(wide * high * self.scale * self.scale);
            for y in 0..high * self.scale {
                for x in 0..wide * self.scale {
                    let (column, row) = (x / self.scale, y / self.scale);
                    let on_card = (self.beyond..wide - self.beyond).contains(&column)
                        && (self.beyond..high - self.beyond).contains(&row);
                    let module = column
                        .checked_sub(self.beyond + left)
                        .zip(row.checked_sub(self.beyond + top))
                        .and_then(|(c, r)| self.rows.get(r)?.get(c));
                    data.push(match module {
                        Some(true) => self.ink,
                        Some(false) => self.paper,
                        None if on_card => self.paper,
                        None => self.ground,
                    });
                }
            }
            let at = |c: usize, r: usize| Point {
                x: ((self.beyond + left + c) * self.scale) as f32,
                y: ((self.beyond + top + r) * self.scale) as f32,
            };
            let image =
                LumaImage::new(data, (wide * self.scale) as u32, (high * self.scale) as u32);
            let corners = vec![at(0, 0), at(side, 0), at(side, side), at(0, side)];
            (
                image,
                Footprint::candidate(Kind::Quad, corners, EngineKind::Rxing),
            )
        }

        fn measured(&self) -> Option<OccurrenceSurface> {
            let (image, footprint) = self.image();
            let known = measure(&image, &footprint, Some(self.version));
            assert_eq!(
                measure(&image, &footprint, None),
                known,
                "a version nobody measured is found, and changes nothing"
            );
            known
        }
    }

    const TEXTS: [&str; 4] = [
        "7",
        "https://example.com/menu",
        "https://example.com/a/longer/address?of=a-page&in=a-book&at=the-end",
        "https://example.com/an/address/that/fills/a/symbol/of/a/version/that/states/itself/\
         ?and=has&three=alignment&patterns=a&side=of-the-symbol-0123456789",
    ];

    fn sides(clear: [f32; 4], seen: [f32; 4]) -> [QuietSide; 4] {
        std::array::from_fn(|i| QuietSide {
            clear: Some(clear[i]),
            seen: seen[i],
        })
    }

    #[test]
    fn a_module_is_read_over_its_central_half_when_its_pixels_allow_it() {
        assert_eq!(module_lattice(1.0), [0.0; 3]);
        for pitch in [2.0, 3.0, 8.0] {
            assert_eq!(module_lattice(pitch), [-0.25, 0.0, 0.25], "{pitch}");
        }
    }

    #[test]
    fn a_sound_copy_has_four_clear_modules_on_each_side_at_every_size() {
        for text in TEXTS {
            for scale in [1, 2, 3, 5, 8] {
                let drawn = Drawn {
                    scale,
                    ..Drawn::of(text)
                };
                let surface = drawn.measured().expect("a surface");
                assert_eq!(
                    surface,
                    OccurrenceSurface {
                        light_on_dark: false,
                        dark_reflectance: 0.0,
                        light_reflectance: 1.0,
                        quiet_zone: sides([4.0; 4], [4.0; 4]),
                    },
                    "{text} at {scale}"
                );
            }
        }
    }

    #[test]
    fn the_picture_that_ends_before_four_modules_says_how_many_it_shows() {
        for text in TEXTS {
            for scale in [1, 3, 8] {
                let drawn = Drawn {
                    scale,
                    // left, top, right, bottom
                    margin: [0, 1, 2, 6],
                    ..Drawn::of(text)
                };
                let zone = drawn.measured().expect("a surface").quiet_zone;
                // from the first corner: top, right, bottom, left
                let seen = [1.0, 2.0, 4.0, 0.0];
                assert_eq!(zone, sides(seen, seen), "{text} at {scale}");
            }
        }
    }

    /// The outline that the scanner's own reader measures says what the true one
    /// says: the tones, and each side of a picture that ends at its own distance.
    #[cfg(feature = "engine-qr-grid")]
    #[test]
    fn a_copy_the_own_reader_measured_is_described_as_on_its_true_outline() {
        for text in TEXTS {
            for scale in [2, 3, 5, 8] {
                let drawn = Drawn {
                    scale,
                    margin: [1, 2, 3, 4],
                    ..Drawn::of(text)
                };
                let (image, _) = drawn.image();
                let reads = crate::engine::decode_all(&image).detections;
                let own: Vec<_> = reads
                    .into_iter()
                    .filter(|read| read.engine == EngineKind::QrGrid)
                    .collect();
                assert_eq!(own.len(), 1, "{text} at {scale}");
                let footprint = own[0]
                    .footprint
                    .clone()
                    .validated((image.width(), image.height()));
                assert_eq!(footprint.detector, Some(EngineKind::QrGrid));
                let surface = measure(&image, &footprint, own[0].version);
                assert_eq!(surface, drawn.measured(), "{text} at {scale}");
                assert_eq!(
                    surface.expect("a surface").quiet_zone,
                    sides([2.0, 3.0, 4.0, 1.0], [2.0, 3.0, 4.0, 1.0]),
                    "{text} at {scale}"
                );
            }
        }
    }

    /// At one pixel a module, what touches the symbol may be told a module out:
    /// it is not told from a module of the symbol that a short outline cuts.
    #[test]
    fn a_ground_that_starts_in_the_quiet_zone_is_told_side_by_side() {
        for text in TEXTS {
            for scale in [1, 2, 3, 8] {
                let drawn = Drawn {
                    scale,
                    margin: [0, 1, 3, 4],
                    beyond: 5,
                    ..Drawn::of(text)
                };
                let mut zone = drawn.measured().expect("a surface").quiet_zone;
                if scale == 1 && zone[3].clear == Some(1.0) {
                    zone[3].clear = Some(0.0);
                }
                assert_eq!(
                    zone,
                    sides([1.0, 3.0, 4.0, 0.0], [4.0; 4]),
                    "{text} at {scale}"
                );
            }
        }
    }

    #[test]
    fn a_copy_light_on_dark_is_said_to_be_and_has_a_dark_ground() {
        for text in TEXTS {
            for scale in [1, 3, 8] {
                let drawn = Drawn {
                    scale,
                    ink: WHITE,
                    paper: 20,
                    margin: [4, 4, 2, 4],
                    ..Drawn::of(text)
                };
                let surface = drawn.measured().expect("a surface");
                assert!(surface.light_on_dark, "{text} at {scale}");
                assert_eq!(surface.dark_reflectance, 0.007);
                assert_eq!(surface.light_reflectance, 1.0);
                let seen = [4.0, 2.0, 4.0, 4.0];
                assert_eq!(surface.quiet_zone, sides(seen, seen), "{text} at {scale}");
            }
        }
    }

    #[test]
    fn a_pale_copy_has_the_reflectance_of_its_two_greys() {
        let drawn = Drawn {
            ink: 216,
            ..Drawn::of(TEXTS[1])
        };
        let surface = drawn.measured().expect("a surface");
        assert!(!surface.light_on_dark);
        assert_eq!(surface.dark_reflectance, 0.687);
        assert_eq!(surface.light_reflectance, 1.0);
        assert_eq!(surface.quiet_zone, sides([4.0; 4], [4.0; 4]));
        // twelve levels apart: the picture does not say which are the dark ones
        let faint = Drawn {
            ink: 243,
            ..Drawn::of(TEXTS[1])
        };
        assert_eq!(faint.measured(), None);
    }

    /// An outline a third of a module off its symbol has the symbol's own dark
    /// modules beside it: they are not a mark in the quiet zone. One that is
    /// off by more than half a module is on no symbol, and nothing is said.
    #[test]
    fn an_outline_a_little_off_makes_no_mark_of_the_symbol() {
        for text in TEXTS {
            let drawn = Drawn {
                scale: 6,
                ..Drawn::of(text)
            };
            let (image, footprint) = drawn.image();
            let moved = |dx: f32, dy: f32| {
                let mut off = footprint.clone();
                for point in &mut off.points {
                    point.x += dx;
                    point.y += dy;
                }
                measure(&image, &off, Some(drawn.version))
            };
            assert_eq!(moved(4.0, 0.0), None);
            for (dx, dy) in [(2.0, 0.0), (0.0, 2.0), (-2.0, 2.0), (1.0, -2.0)] {
                let zone = moved(dx, dy).expect("a surface").quiet_zone;
                assert!(
                    zone.iter().all(|side| side.clear == Some(side.seen)),
                    "{text} off by {dx}, {dy}: {zone:?}"
                );
            }
        }
    }

    /// The first strip outside an outline that is half a module short, on the
    /// right and at the bottom, holds the last modules of the symbol: they are
    /// no mark, on a pale copy either.
    #[test]
    fn an_outline_half_a_module_short_makes_no_mark_of_the_symbol() {
        for text in TEXTS {
            for ink in [BLACK, 210] {
                for scale in [1, 2, 3, 4] {
                    let drawn = Drawn {
                        scale,
                        ink,
                        ..Drawn::of(text)
                    };
                    let (image, mut short) = drawn.image();
                    let half = scale as f32 / 2.0;
                    for (at, (dx, dy)) in [(1, (half, 0.0)), (2, (half, half)), (3, (0.0, half))] {
                        short.points[at].x -= dx;
                        short.points[at].y -= dy;
                    }
                    let surface = measure(&image, &short, Some(drawn.version));
                    let zone = surface.expect("a surface").quiet_zone;
                    assert!(
                        zone.iter().all(|side| side.clear == Some(side.seen)),
                        "{text} in {ink} at {scale}: {zone:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_side_of_an_outline_is_the_mean_of_its_four() {
        let points = [(0.0, 0.0), (30.0, 0.0), (30.0, 40.0), (0.0, 40.0)];
        let side = |kind| {
            let points = points.map(|(x, y)| Point { x, y }).to_vec();
            let outline = Footprint::candidate(kind, points, EngineKind::Rxing);
            outline_of(&outline).map(|(_, side)| side)
        };
        assert_eq!(side(Kind::Quad), Some(35.0));
        assert_eq!(side(Kind::Partial), None);
    }

    /// An outline is measured, so it is a part of a pixel off: the picture that
    /// ends two modules from the symbol is told to end there all the same.
    #[test]
    fn the_space_seen_is_told_to_the_nearest_tenth_of_a_module() {
        let drawn = Drawn {
            scale: 20,
            margin: [2; 4],
            ..Drawn::of(TEXTS[1])
        };
        let (image, footprint) = drawn.image();
        // out: every side moves away from the symbol by so many pixels
        for (out, seen) in [(-1.2, 2.1), (-0.8, 2.0), (0.8, 2.0), (1.2, 1.9), (2.8, 1.8)] {
            let mut wide = footprint.clone();
            for (point, (dx, dy)) in
                wide.points
                    .iter_mut()
                    .zip([(-out, -out), (out, -out), (out, out), (-out, out)])
            {
                point.x += dx;
                point.y += dy;
            }
            let surface = measure(&image, &wide, Some(drawn.version)).expect("a surface");
            assert_eq!(surface.quiet_zone, sides([seen; 4], [seen; 4]), "{out}");
        }
    }

    /// A label cut along one side of its symbol keeps the space of the two sides
    /// that meet the cut, though the outline is a part of a pixel past it. A
    /// picture that cuts the symbol itself does not show these two sides whole.
    #[test]
    fn a_symbol_on_the_edge_of_the_picture_keeps_the_space_of_its_other_sides() {
        for turn in 0..4 {
            let mut margin = [4, 2, 4, 0];
            margin.rotate_right(turn);
            let cut = (3 + turn) % 4;
            let drawn = Drawn {
                scale: 20,
                margin,
                ..Drawn::of(TEXTS[1])
            };
            let (image, footprint) = drawn.image();
            // past: the outline passes the edge that it touches by so many pixels
            for (past, beside) in [(0.0, 4.0), (0.01, 4.0), (1.0, 4.0), (3.0, 0.0)] {
                let mut outline = footprint.clone();
                let (dx, dy) = [(-past, 0.0), (0.0, -past), (past, 0.0), (0.0, past)][cut];
                for at in [(cut + 3) % 4, cut] {
                    outline.points[at].x += dx;
                    outline.points[at].y += dy;
                }
                let mut seen = [beside, 2.0, beside, 0.0];
                // sides are told from the top, margins from the left
                seen.rotate_right((turn + 3) % 4);
                let surface = measure(&image, &outline, Some(drawn.version)).expect("a surface");
                assert_eq!(
                    surface.quiet_zone,
                    sides(seen, seen),
                    "turned {turn} times, past by {past}"
                );
            }
        }
    }

    #[test]
    fn a_line_beside_the_symbol_stops_the_clear_space_and_a_short_one_too() {
        let drawn = Drawn {
            scale: 6,
            ..Drawn::of(TEXTS[1])
        };
        let (image, footprint) = drawn.image();
        let (wide, high) = (image.width() as usize, image.height() as usize);
        let marked = |columns: std::ops::Range<usize>, rows: std::ops::Range<usize>| {
            let mut data = image.data().to_vec();
            for y in rows {
                data[y * wide..][columns.clone()].fill(BLACK);
            }
            let image = LumaImage::new(data, wide as u32, high as u32);
            measure(&image, &footprint, Some(drawn.version))
                .expect("a surface")
                .quiet_zone
        };
        // a line one module thick, two modules above the symbol
        let above = marked(0..wide, 6..12);
        assert_eq!(
            above[0],
            QuietSide {
                clear: Some(2.0),
                seen: 4.0
            }
        );
        assert_eq!(
            above[2],
            QuietSide {
                clear: Some(4.0),
                seen: 4.0
            }
        );
        // a mark two modules long, one module left of the symbol
        let left = marked(6..18, 60..72);
        assert_eq!(
            left[3],
            QuietSide {
                clear: Some(1.0),
                seen: 4.0
            }
        );
        assert_eq!(
            left[0],
            QuietSide {
                clear: Some(4.0),
                seen: 4.0
            }
        );
        // the picture may end inside the strip that holds the mark
        let cut = Drawn {
            scale: 10,
            margin: [4, 2, 4, 4],
            beyond: 0,
            ..Drawn::of(TEXTS[1])
        };
        let (cut_image, cut_footprint) = cut.image();
        let wide_cut = cut_image.width() as usize;
        let mut data = cut_image.data()[7 * wide_cut..].to_vec();
        data[..3 * wide_cut].fill(BLACK);
        let shorter = LumaImage::new(data, wide_cut as u32, cut_image.height() - 7);
        let mut raised = cut_footprint;
        for point in &mut raised.points {
            point.y -= 7.0;
        }
        assert_eq!(
            measure(&shorter, &raised, Some(cut.version))
                .expect("a surface")
                .quiet_zone[0],
            QuietSide {
                clear: Some(1.0),
                seen: 1.3
            }
        );
        // a mark in the corner, beside no side of the symbol
        let corner = marked(0..18, 0..18);
        assert!(corner.iter().all(|side| side.clear == Some(4.0)));
    }

    /// The quiet zone of a version 2 symbol of six pixels a module, with a
    /// black rectangle of these columns and rows, in pixels. The symbol starts
    /// at the pixel 24 of both.
    fn quiet_zone_with(
        columns: std::ops::Range<usize>,
        rows: std::ops::Range<usize>,
    ) -> [QuietSide; 4] {
        let drawn = Drawn {
            scale: 6,
            ..Drawn::of(TEXTS[1])
        };
        let (image, footprint) = drawn.image();
        let mut data = image.data().to_vec();
        for y in rows {
            data[y * image.width() as usize..][columns.clone()].fill(BLACK);
        }
        let marked = LumaImage::new(data, image.width(), image.height());
        measure(&marked, &footprint, Some(drawn.version))
            .expect("a surface")
            .quiet_zone
    }

    #[test]
    fn a_mark_shorter_than_a_module_stops_no_clear_space() {
        // half a module of ink, one module above the symbol
        assert_eq!(quiet_zone_with(42..45, 12..18), sides([4.0; 4], [4.0; 4]));
        assert_eq!(
            quiet_zone_with(42..48, 12..18),
            sides([1.0, 4.0, 4.0, 4.0], [4.0; 4])
        );
    }

    /// The last grey of each tone and the first of the next, for a dark print
    /// and for a light one, and which way of the ground a grey lies.
    #[test]
    fn a_grey_is_told_by_its_way_from_the_ground_to_the_ink() {
        let told = |light_on_dark, greys: [u8; 4]| {
            let beside = Beside::of(40, 240, light_on_dark);
            greys.map(|grey| beside.tone_of(grey, beside.ground))
        };
        let tones = [
            Tone::Ground,
            Tone::MarkOrShadow,
            Tone::MarkOrShadow,
            Tone::Mark,
        ];
        assert_eq!(told(false, [141, 140, 91, 90]), tones);
        assert_eq!(told(true, [140, 141, 190, 191]), tones);
        let way = |light_on_dark, grey| Beside::of(40, 240, light_on_dark).way_from(100, grey);
        assert_eq!([way(false, 70), way(false, 130)], [30, -30]);
        assert_eq!([way(true, 130), way(true, 70)], [30, -30]);
    }

    /// A page that holds a symbol of version 1 in its middle, five modules of
    /// paper around it, turned by so many degrees. Each pixel has as much ink
    /// as the ink covers of it.
    struct Page {
        data: Vec<u8>,
        /// Pixels along each side of the page.
        side: usize,
        pitch: f32,
        turn: (f32, f32),
    }

    /// The modules along a side of a symbol of version 1.
    const ALONG: f32 = 21.0;

    impl Page {
        fn of(pitch: f32, degrees: f32) -> Self {
            let turn = degrees.to_radians().sin_cos();
            let mut page = Self {
                data: Vec::new(),
                side: ((ALONG + 10.0) * pitch * (turn.0 + turn.1)).round() as usize,
                pitch,
                turn,
            };
            let rows = Drawn::of(TEXTS[0]).rows;
            assert_eq!(rows.len(), ALONG as usize);
            let parts = [-0.375, -0.125, 0.125, 0.375];
            page.data = (0..page.side * page.side)
                .map(|at| {
                    let (x, y) = page.centre(at);
                    let dark = parts.iter().flat_map(|dy| parts.map(|dx| (dx, *dy)));
                    let dark = dark.filter(|(dx, dy)| {
                        let (u, v) = page.modules(x + dx, y + dy);
                        u >= 0.0
                            && v >= 0.0
                            && rows.get(v as usize).and_then(|row| row.get(u as usize))
                                == Some(&true)
                    });
                    (255.0 - dark.count() as f32 * 255.0 / 16.0).round() as u8
                })
                .collect();
            page
        }

        /// The middle of a pixel, from that of the page.
        fn centre(&self, at: usize) -> (f32, f32) {
            let from_the_middle = |at: usize| at as f32 + 0.5 - self.side as f32 / 2.0;
            (
                from_the_middle(at % self.side),
                from_the_middle(at / self.side),
            )
        }

        /// Where a point of the page lies in the modules of the symbol.
        fn modules(&self, x: f32, y: f32) -> (f32, f32) {
            let (sin, cos) = self.turn;
            let to = |across: f32| across / self.pitch + ALONG / 2.0;
            (to(x * cos + y * sin), to(y * cos - x * sin))
        }

        /// How far a pixel lies along a side of the symbol, and out from it.
        fn beside(&self, at: usize, side: u8) -> (f32, f32) {
            let (x, y) = self.centre(at);
            let (u, v) = self.modules(x, y);
            match side {
                0 => (u, -v),
                1 => (v, u - ALONG),
                2 => (ALONG - u, v - ALONG),
                _ => (ALONG - v, -u),
            }
        }

        /// A black line beside each side of the symbol, `wide` pixels wide from
        /// `out` modules away, over these modules of it.
        fn with_lines(&self, out: f32, wide: f32, along: std::ops::Range<f32>) -> Self {
            let mut data = self.data.clone();
            for (at, grey) in data.iter_mut().enumerate() {
                for side in 0..4 {
                    let (here, away) = self.beside(at, side);
                    let from_its_middle = ((away - out) * self.pitch - wide / 2.0).abs();
                    let covers = (wide / 2.0 + 0.5 - from_its_middle).clamp(0.0, 1.0);
                    if covers > 0.0 && along.contains(&here) {
                        *grey = (f32::from(*grey) * (1.0 - covers)).round() as u8;
                    }
                }
            }
            Self { data, ..*self }
        }

        /// The page with each grey changed by where its pixel lies.
        fn with(&self, change: impl Fn(usize, u8) -> u8) -> Self {
            let greys = self.data.iter().enumerate();
            let data = greys.map(|(at, grey)| change(at, *grey)).collect();
            Self { data, ..*self }
        }

        fn quiet_zone(&self) -> [QuietSide; 4] {
            let (sin, cos) = self.turn;
            let half = ALONG * self.pitch / 2.0;
            let middle = self.side as f32 / 2.0;
            let corners = [(-half, -half), (half, -half), (half, half), (-half, half)];
            let corners = corners.map(|(x, y)| Point {
                x: middle + x * cos - y * sin,
                y: middle + x * sin + y * cos,
            });
            let image = LumaImage::new(self.data.clone(), self.side as u32, self.side as u32);
            let outline = Footprint::candidate(Kind::Quad, corners.to_vec(), EngineKind::Rxing);
            measure(&image, &outline, Some(1))
                .expect("a surface")
                .quiet_zone
        }
    }

    /// A line higher than the symbol, from one pixel wide to one module, at
    /// nine distances on each of the four sides. On a turned page no pixel is
    /// all ink under one pixel and a half.
    #[test]
    fn a_line_stops_the_clear_space_where_it_starts_however_thin_it_is() {
        let mut missed = Vec::new();
        for (pitch, reversed) in [(4.0, false), (8.0, false), (16.0, false), (8.0, true)] {
            for (degrees, least) in [(0.0, 1.0), (20.0, 1.5_f32)] {
                let page = Page::of(pitch, degrees);
                let shown = |page: &Page| {
                    let tone = |_, grey: u8| if reversed { 255 - grey } else { grey };
                    page.with(tone).quiet_zone()
                };
                assert_eq!(shown(&page), sides([4.0; 4], [4.0; 4]));
                for wide in [1.0_f32, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0] {
                    if wide > pitch {
                        continue;
                    }
                    for step in 0..9u8 {
                        let asked = 1.0 + 0.3 * f32::from(step);
                        let starts = (asked * pitch).round() / pitch;
                        let lines = page.with_lines(starts, wide.max(least), -1.0..ALONG + 1.0);
                        for (side, told) in shown(&lines).into_iter().enumerate() {
                            // to half a module, and the pixel where it starts
                            let near = |clear: f32| (clear - starts).abs() <= 0.25 + 1.0 / pitch;
                            if !told.clear.is_some_and(near) {
                                missed.push((pitch, reversed, degrees, wide, starts, side, told));
                            }
                        }
                    }
                }
            }
        }
        let count = missed.len();
        assert!(
            missed.is_empty(),
            "{count} missed, the first {:?}",
            missed[0]
        );
    }

    /// A thin line is held to what any mark is: it covers a module of the side.
    #[test]
    fn a_thin_line_shorter_than_a_module_stops_no_clear_space() {
        let page = Page::of(8.0, 0.0);
        for from in 0..8u8 {
            let from = 9.0 + f32::from(from) / 8.0;
            let zone = |long: f32| page.with_lines(2.0, 2.0, from..from + long).quiet_zone();
            assert_eq!(
                zone(0.5),
                sides([4.0; 4], [4.0; 4]),
                "half a module at {from}"
            );
            assert_eq!(zone(1.25), sides([2.0; 4], [4.0; 4]), "a module at {from}");
        }
    }

    /// And it goes three quarters of the way to the ink: a paler one may be a
    /// shadow.
    #[test]
    fn a_thin_line_paler_than_a_mark_stops_no_clear_space() {
        let page = Page::of(8.0, 0.0);
        let lines = page.with_lines(2.0, 2.0, -1.0..ALONG + 1.0);
        for (tone, clear) in [(70, 4.0), (60, 2.0)] {
            let toned = lines.with(|at, grey| if grey == page.data[at] { grey } else { tone });
            assert_eq!(
                toned.quiet_zone(),
                sides([clear; 4], [4.0; 4]),
                "a line of {tone}"
            );
        }
    }

    /// The picture ends 1.9 modules above the symbol, and its last row of pixels
    /// is black: that is nearest to two modules, and no more is told than seen.
    #[test]
    fn a_line_on_the_edge_of_the_picture_is_not_told_past_it() {
        let drawn = Drawn {
            scale: 10,
            margin: [4, 2, 4, 4],
            ..Drawn::of(TEXTS[1])
        };
        let (image, mut outline) = drawn.image();
        let wide = image.width() as usize;
        for point in &mut outline.points {
            point.y -= 1.0;
        }
        for (black, clear) in [(18, 0.0), (6, 1.5), (3, 1.5), (1, 1.9)] {
            let mut data = image.data()[wide..].to_vec();
            data[..black * wide].fill(BLACK);
            let cut = LumaImage::new(data, wide as u32, image.height() - 1);
            let surface = measure(&cut, &outline, Some(drawn.version)).expect("a surface");
            let [above, ..] = surface.quiet_zone;
            assert_eq!(
                (above.clear, above.seen),
                (Some(clear), 1.9),
                "{black} rows"
            );
        }
    }

    /// The grain of a picture is no line, on a pale copy and in a shadow that
    /// falls slowly to a quarter of the light: some pixels there are as dark as
    /// the ink.
    #[test]
    fn grain_makes_no_line_on_a_pale_copy_nor_in_a_soft_shadow() {
        for pitch in [4.0, 8.0, 16.0] {
            for degrees in [0.0, 20.0] {
                let page = Page::of(pitch, degrees);
                // a number of 0 to 1 for each pixel, the same at every run
                let chance = |at: usize| {
                    let mixed = (at as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                    let mixed = (mixed ^ (mixed >> 31)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
                    (mixed >> 40) as f32 / (1u32 << 24) as f32
                };
                let grain = |at: usize, grey: f32, most: f32| {
                    (grey + (2.0 * chance(at) - 1.0) * most)
                        .round()
                        .clamp(0.0, 255.0) as u8
                };
                let faint = page.with(|at, grey| {
                    let grey = 120.0 + f32::from(grey) * 60.0 / 255.0;
                    grain(at, grey, 55.0)
                });
                assert_eq!(
                    faint.quiet_zone(),
                    sides([4.0; 4], [4.0; 4]),
                    "pale, {pitch} pixels a module, turned by {degrees}"
                );
                let shaded = page.with(|at, grey| {
                    let out = (0..4).map(|side| page.beside(at, side).1);
                    let out = out.fold(0.0, f32::max).min(4.0);
                    grain(at, f32::from(grey) * (1.0 - 0.76 * out / 4.0), 24.0)
                });
                assert_eq!(
                    shaded.quiet_zone(),
                    sides([4.0; 4], [4.0; 4]),
                    "in a shadow, {pitch} pixels a module, turned by {degrees}"
                );
            }
        }
    }

    #[test]
    fn only_the_first_module_of_the_space_may_hold_a_part_of_the_symbol() {
        // beside the dark row of a finder pattern, for half a module: what lies
        // under one module away may be that row, cut by a short outline
        let beside_the_pattern = 24..66;
        assert_eq!(
            quiet_zone_with(beside_the_pattern.clone(), 18..21),
            sides([4.0; 4], [4.0; 4])
        );
        assert_eq!(
            quiet_zone_with(beside_the_pattern, 15..18),
            sides([1.0, 4.0, 4.0, 4.0], [4.0; 4])
        );
    }

    #[test]
    fn a_mark_one_module_long_is_seen_at_both_ends_of_a_side() {
        // beside the first of the 25 modules, then beside the last
        for first_column in [24, 24 + 24 * 6] {
            assert_eq!(
                quiet_zone_with(first_column..first_column + 6, 12..18),
                sides([1.0, 4.0, 4.0, 4.0], [4.0; 4]),
                "at the column {first_column}"
            );
        }
    }

    /// The light falls to a fifth across the picture: the paper of the dim
    /// side is darker there than the middle of the tones of the whole symbol.
    #[test]
    fn a_dim_side_is_judged_by_the_light_that_falls_there() {
        for text in &TEXTS[1..] {
            let drawn = Drawn {
                scale: 6,
                ..Drawn::of(text)
            };
            let (image, footprint) = drawn.image();
            let (wide, module) = (image.width() as usize, drawn.scale);
            for least in [0.2, 0.3, 0.6] {
                for dim in 0..4 {
                    // From the edge of the picture on the dim side, in pixels.
                    let from_the_edge = |at: usize| match dim {
                        0 => at / wide,
                        1 => wide - 1 - at % wide,
                        2 => wide - 1 - at / wide,
                        _ => at % wide,
                    };
                    let lit = |line: bool| {
                        let part = |(at, grey): (usize, &u8)| {
                            let away = from_the_edge(at);
                            if line && (module..2 * module).contains(&away) {
                                return 0;
                            }
                            let light = least + (1.0 - least) * away as f32 / (wide - 1) as f32;
                            (f32::from(*grey) * light).round() as u8
                        };
                        let data = image.data().iter().enumerate().map(part).collect();
                        let lit = LumaImage::new(data, image.width(), image.height());
                        let surface = measure(&lit, &footprint, Some(drawn.version));
                        surface.expect("a surface").quiet_zone
                    };
                    let what = format!("{text}: {least} of the light on side {dim}");
                    assert_eq!(lit(false), sides([4.0; 4], [4.0; 4]), "{what}");
                    // A line two modules from the symbol is seen there all the same.
                    let mut clear = [4.0; 4];
                    clear[dim] = 2.0;
                    assert_eq!(lit(true), sides(clear, [4.0; 4]), "{what}, a line");
                }
            }
        }
    }

    /// A shadow with a soft edge: from the symbol out, its light falls to a
    /// third over three modules. The same dark, all at once, may be a print:
    /// how far the side is clear is not said, until ink stands in it.
    #[test]
    fn light_that_falls_little_by_little_makes_no_mark() {
        for text in &TEXTS[1..] {
            let drawn = Drawn {
                scale: 6,
                ..Drawn::of(text)
            };
            let (image, footprint) = drawn.image();
            let wide = image.width() as usize;
            let edge = ((drawn.rows.len() + 4) * drawn.scale) as f32;
            let shaded = |over: f32, ink_from: f32| {
                let part = |(at, grey): (usize, &u8)| {
                    let out = ((at % wide) as f32 + 0.5 - edge) / drawn.scale as f32;
                    if out > ink_from {
                        return BLACK;
                    }
                    let share = (out / over).clamp(0.0, 1.0);
                    (f32::from(*grey) * (1.0 - 0.65 * share)).round() as u8
                };
                let data = image.data().iter().enumerate().map(part).collect();
                let shaded = LumaImage::new(data, image.width(), image.height());
                measure(&shaded, &footprint, Some(drawn.version))
                    .expect("a surface")
                    .quiet_zone
            };
            let none = 9.0;
            let mut zone = sides([4.0; 4], [4.0; 4]);
            assert_eq!(shaded(3.0, none), zone, "{text}, softly");
            zone[1].clear = None;
            assert_eq!(shaded(0.01, none), zone, "{text}, at once");
            // The ink is where it is, and not where the shadow starts.
            zone[1].clear = Some(2.0);
            assert_eq!(shaded(0.01, 2.0), zone, "{text}, and ink in the shadow");
            assert_eq!(shaded(3.0, 2.0), zone, "{text}, softly, and ink");
            // In even light, ink that fills two thirds of a strip starts there.
            zone[1].clear = Some(1.0);
            assert_eq!(shaded(1e6, 1.2), zone, "{text}, ink from inside a strip");
        }
    }

    /// A grey band beside the symbol: past about half of the way to its ink, it
    /// may be a shadow; from three quarters, it is a mark.
    #[test]
    fn a_band_is_a_mark_from_three_quarters_of_the_way_to_the_ink() {
        for (light_on_dark, band, clear) in [
            (false, 160, Some(4.0)),
            (false, 128, Some(4.0)),
            (false, 100, None),
            (false, 65, None),
            (false, 60, Some(2.0)),
            (false, 0, Some(2.0)),
            (true, 95, Some(4.0)),
            (true, 155, None),
            (true, 190, None),
            (true, 195, Some(2.0)),
        ] {
            let (ink, paper) = if light_on_dark {
                (WHITE, BLACK)
            } else {
                (BLACK, WHITE)
            };
            let drawn = Drawn {
                ink,
                paper,
                ground: band,
                margin: [2; 4],
                beyond: 5,
                ..Drawn::of(TEXTS[1])
            };
            let zone = drawn.measured().expect("a surface").quiet_zone;
            assert!(
                zone.iter()
                    .all(|side| (side.clear, side.seen) == (clear, 4.0)),
                "{band}: {zone:?}"
            );
        }
    }

    /// Few dark modules beside a side: the tones there are those of the whole
    /// symbol, and a pale copy at two pixels a module keeps its margin.
    #[test]
    fn a_window_without_its_two_tones_takes_those_of_the_symbol() {
        let read = Read {
            fit: 1.0,
            light_on_dark: false,
            dark: 200,
            light: 255,
        };
        let drawn = Drawn {
            ink: 200,
            ..Drawn::of(TEXTS[1])
        };
        let (image, footprint) = drawn.image();
        let corners = <[Point; 4]>::try_from(footprint.points.as_slice()).unwrap();
        let to_image = Homography::unit_square_to_quad(corners.map(|p| (p.x, p.y))).unwrap();
        let told = |img: &LumaImage| -> Vec<(u8, u8)> {
            let size = drawn.version * 4 + 17;
            let grid = Grid {
                img,
                to_image,
                size,
            };
            let beside = tones_beside(&grid, Side(0), read);
            beside.iter().map(|one| (one.ground, one.other)).collect()
        };
        assert!(told(&image).iter().all(|tones| *tones == (255, 200)));
        // The same symbol, its ink mixed with the paper beside it: a little, then almost all.
        for ink in [215, 235] {
            let mixed = image.data().iter().map(|grey| (*grey).max(ink)).collect();
            let mixed = LumaImage::new(mixed, image.width(), image.height());
            assert!(told(&mixed).iter().all(|tones| *tones == (255, 200)));
        }
        // Black all over: one tone, of no light, is not two.
        let night = LumaImage::new(vec![0; image.data().len()], image.width(), image.height());
        assert!(told(&night).iter().all(|tones| *tones == (255, 200)));
    }

    /// The tones beside a module are those of the four on either side of it as
    /// well. Where a brighter light falls on three modules of these nine, it is
    /// the light there; on two of them, it is a fifth at most, and noise.
    #[test]
    fn a_window_holds_four_modules_on_either_side() {
        let (size, module) = (21_u8, 4_usize);
        let across = usize::from(size) * module;
        let pixels = (0..across * across).map(|at| {
            let (along, inside) = (at % across / module, at / across / module);
            // two dark modules of the seven that go inwards
            let paper = !matches!(inside, 1 | 4);
            match (along < 10, paper) {
                (true, true) => 100,
                (false, true) => 200,
                (true, false) => 50,
                (false, false) => 60,
            }
        });
        let image = LumaImage::new(pixels.collect(), across as u32, across as u32);
        let edge = across as f32;
        let corners = [(0.0, 0.0), (edge, 0.0), (edge, edge), (0.0, edge)];
        let read = Read {
            fit: 1.0,
            light_on_dark: false,
            dark: 60,
            light: 200,
        };
        let grid = Grid {
            img: &image,
            to_image: Homography::unit_square_to_quad(corners).unwrap(),
            size,
        };
        let beside = tones_beside(&grid, Side(0), read);
        let grounds: Vec<u8> = beside.iter().map(|one| one.ground).collect();
        assert_eq!(grounds[..8], [100; 8]);
        assert_eq!(grounds[8..], [200; 13]);
    }

    /// Two tones of a window half as far apart as those of the symbol, in the
    /// light there, are its own; any nearer, and those of the symbol stand in.
    #[test]
    fn the_tones_of_a_window_are_half_as_far_apart_as_those_of_the_symbol() {
        let (size, module) = (21_u8, 4_usize);
        let across = usize::from(size) * module;
        let read = Read {
            fit: 1.0,
            light_on_dark: false,
            dark: 20,
            light: 200,
        };
        // half the light of the symbol: 45 levels of its 180 are enough
        for (dark, ground) in [(20, 100), (55, 100), (56, 200), (80, 200)] {
            let pixels = (0..across * across).map(|at| match at / across / module {
                1 | 4 => dark,
                _ => 100,
            });
            let image = LumaImage::new(pixels.collect(), across as u32, across as u32);
            let edge = across as f32;
            let corners = [(0.0, 0.0), (edge, 0.0), (edge, edge), (0.0, edge)];
            let grid = Grid {
                img: &image,
                to_image: Homography::unit_square_to_quad(corners).unwrap(),
                size,
            };
            let beside = tones_beside(&grid, Side(0), read);
            let grounds: Vec<u8> = beside.iter().map(|one| one.ground).collect();
            assert_eq!(grounds, [ground; 21], "{dark} on 100");
        }
    }

    /// A stain or a glint one module wide, across the rows that say the tones:
    /// less than a fifth of any window, so the tones there stay those of the
    /// symbol.
    #[test]
    fn the_noise_of_a_window_is_neither_of_its_two_tones() {
        let read = Read {
            fit: 1.0,
            light_on_dark: false,
            dark: 100,
            light: 200,
        };
        let drawn = Drawn {
            ink: 100,
            paper: 200,
            ..Drawn::of(TEXTS[1])
        };
        let (image, footprint) = drawn.image();
        let corners = <[Point; 4]>::try_from(footprint.points.as_slice()).unwrap();
        let to_image = Homography::unit_square_to_quad(corners.map(|p| (p.x, p.y))).unwrap();
        // the module 12 of the first rows, four pixels wide, after four of margin
        let columns = (4 + 12) * 4..(4 + 13) * 4;
        for noise in [BLACK, WHITE] {
            let mut data = image.data().to_vec();
            for y in 4 * 4..(4 + DEPTH) * 4 {
                data[y * image.width() as usize..][columns.clone()].fill(noise);
            }
            let grid = Grid {
                img: &LumaImage::new(data, image.width(), image.height()),
                to_image,
                size: drawn.version * 4 + 17,
            };
            for one in tones_beside(&grid, Side(0), read) {
                assert_eq!((one.ground, one.other), (200, 100), "{noise}");
            }
        }
    }

    /// A mark is seen by the module that holds it, in its central half, and by
    /// no other.
    #[test]
    fn a_module_is_as_spread_as_the_marks_in_its_middle() {
        let marked = |across: usize, down: usize| {
            // twenty-one modules of twelve pixels a side
            let mut data = vec![WHITE; 252 * 252];
            for y in [down - 1, down] {
                for x in [across - 1, across] {
                    data[(2 * 12 + y) * 252 + 5 * 12 + x] = BLACK;
                }
            }
            let img = LumaImage::new(data, 252, 252);
            let corners = [(0.0, 0.0), (252.0, 0.0), (252.0, 252.0), (0.0, 252.0)];
            let grid = Grid {
                img: &img,
                to_image: Homography::unit_square_to_quad(corners).unwrap(),
                size: 21,
            };
            let every = (0..21).flat_map(|row| (0..21).map(move |column| (column, row)));
            every
                .filter(|&(column, row)| grid.spread(column, row) > 0)
                .map(|(column, row)| (column, row, grid.spread(column, row)))
                .collect::<Vec<_>>()
        };
        for down in [3, 6, 9] {
            for across in [3, 6, 9] {
                assert_eq!(marked(across, down), [(5, 2, 255)], "{across} {down}");
            }
        }
        assert_eq!(marked(1, 1), [], "the edge of a module is not its middle");
    }

    #[test]
    fn nothing_is_said_without_an_outline_or_a_symbol_on_it() {
        let (image, footprint) = Drawn::of(TEXTS[1]).image();
        let partial = Footprint::candidate(
            Kind::Partial,
            footprint.points[..3].to_vec(),
            EngineKind::Rxing,
        );
        assert_eq!(measure(&image, &partial, Some(2)), None);
        for version in [0, 1, 4, 41, 255] {
            assert_eq!(
                measure(&image, &footprint, Some(version)),
                None,
                "{version}"
            );
        }
        // the outline of another place of the picture
        let mut away = footprint;
        for point in &mut away.points {
            point.x += 40.0;
        }
        assert_eq!(measure(&image, &away, Some(2)), None);
        let blank = LumaImage::new(vec![WHITE; 100 * 100], 100, 100);
        assert_eq!(measure(&blank, &away, None), None);
    }

    #[test]
    fn the_light_of_a_grey_is_that_of_the_srgb_curve() {
        for (grey, share) in [(0, 0.0), (128, 0.216), (188, 0.503), (255, 1.0)] {
            assert_eq!(reflectance(grey), share);
        }
        for (grey, light) in LINEAR.iter().enumerate() {
            let c = grey as f64 / 255.0;
            let linear = if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            };
            assert_eq!(f64::from(*light), (linear * 65_535.0).round(), "{grey}");
        }
    }
}
