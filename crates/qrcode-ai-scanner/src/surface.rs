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
//! light, it was not seen, and each side says how much of it was.
//!
//! The module states what is there. It holds no grade, and nothing in the
//! engine reads what it says: detections, score and hints are the same
//! without it.

use crate::engine::occurrence::{Footprint, Kind};
use crate::input::LumaImage;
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

/// How far past the image a point may fall and still count as inside, in
/// pixels: the rounding of the projection.
const EDGE_TOLERANCE: f32 = 0.05;

/// The offsets of the lattice half a module is read over, in modules.
const HALF_LATTICE: [f32; 3] = [-1.0 / 6.0, 0.0, 1.0 / 6.0];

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
struct Grid<'a> {
    img: &'a LumaImage,
    to_image: Homography,
    /// Modules per side.
    size: u8,
}

impl Grid<'_> {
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
            (-EDGE_TOLERANCE..=self.img.width() as f32 + EDGE_TOLERANCE).contains(&x)
                && (-EDGE_TOLERANCE..=self.img.height() as f32 + EDGE_TOLERANCE).contains(&y)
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

/// How much of the quiet zone of one side lies in the picture, and how much
/// of that has the tone of the ground.
fn quiet_side(grid: &Grid<'_>, side: Side, is_mark: impl Fn(u8) -> bool) -> QuietSide {
    // a strip is straight in the picture, so it lies in it when its ends do
    let in_picture = |out: f32| {
        [0.0, f32::from(grid.size)].into_iter().all(|along| {
            let (u, v) = side.at(along, out, grid.size);
            grid.sees(u, v)
        })
    };
    let mut seen = 0.0;
    if in_picture(0.0) {
        for tenth in 1..=FARTHEST {
            let out = f32::from(tenth) / 10.0;
            if !in_picture(out) {
                break;
            }
            seen = out;
        }
    }
    let marked = |along: f32, out: f32| {
        let (u, v) = side.at(along, out, grid.size);
        is_mark(grid.grey(u, v, &HALF_LATTICE))
    };
    for strip in 0..STRIPS {
        let from = f32::from(strip) / 2.0;
        if from >= seen {
            break;
        }
        // the last one may be cut by the edge of the picture
        let middle = f32::midpoint(from, seen.min(from + 0.5));
        // a mark covers a module of the side: two halves side by side
        let mut run = 0;
        for half in 0..u16::from(grid.size) * 2 {
            let along = f32::from(half) / 2.0 + 0.25;
            let of_the_symbol = strip < NEAR_STRIPS && marked(along, -0.5);
            if !of_the_symbol && marked(along, middle) {
                run += 1;
                if run == 2 {
                    return QuietSide { clear: from, seen };
                }
            } else {
                run = 0;
            }
        }
    }
    QuietSide { clear: seen, seen }
}

/// The reflectance of a grey, to a thousandth.
fn reflectance(grey: u8) -> f32 {
    let share = f32::from(LINEAR[usize::from(grey)]) / 65_535.0;
    (share * 1000.0).round() / 1000.0
}

/// What the picture shows of the copy `footprint` of a QR Code of `version`
/// (looked for when no engine measured it). `None` when the footprint is no
/// outline, and when the function patterns of the symbol are not found on it.
pub(crate) fn measure(
    img: &LumaImage,
    footprint: &Footprint,
    version: Option<u8>,
) -> Option<OccurrenceSurface> {
    if footprint.kind != Kind::Quad {
        return None;
    }
    let corners = <[Point; 4]>::try_from(footprint.points.as_slice()).ok()?;
    let to_image = Homography::unit_square_to_quad(corners.map(|p| (p.x, p.y)))?;
    let edge = (0..4)
        .map(|i| {
            let (from, to) = (corners[i], corners[(i + 1) % 4]);
            (to.x - from.x).hypot(to.y - from.y)
        })
        .sum::<f32>()
        / 4.0;
    let version = match version {
        Some(version) => version,
        None => version_of(img, to_image, edge)?,
    };
    if !(1..=40).contains(&version) {
        return None;
    }
    let (grid, read) = grid_of(img, to_image, edge, version)?;
    let midpoint = read.dark + (read.light - read.dark) / 2;
    let is_mark = |grey: u8| (grey <= midpoint) != read.light_on_dark;
    let side = |number| quiet_side(&grid, Side(number), is_mark);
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
        clippy::cast_possible_truncation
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
            clear: clear[i],
            seen: seen[i],
        })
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

    #[test]
    fn a_ground_that_starts_in_the_quiet_zone_is_told_side_by_side() {
        for text in TEXTS {
            for scale in [1, 3, 8] {
                let drawn = Drawn {
                    scale,
                    margin: [0, 1, 3, 4],
                    beyond: 5,
                    ..Drawn::of(text)
                };
                let zone = drawn.measured().expect("a surface").quiet_zone;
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
                    zone.iter().all(|side| side.clear == side.seen),
                    "{text} off by {dx}, {dy}: {zone:?}"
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
                clear: 2.0,
                seen: 4.0
            }
        );
        assert_eq!(
            above[2],
            QuietSide {
                clear: 4.0,
                seen: 4.0
            }
        );
        // a mark two modules long, one module left of the symbol
        let left = marked(6..18, 60..72);
        assert_eq!(
            left[3],
            QuietSide {
                clear: 1.0,
                seen: 4.0
            }
        );
        assert_eq!(
            left[0],
            QuietSide {
                clear: 4.0,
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
                clear: 1.0,
                seen: 1.3
            }
        );
        // a mark in the corner, beside no side of the symbol
        let corner = marked(0..18, 0..18);
        assert!(corner.iter().all(|side| side.clear == 4.0));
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
