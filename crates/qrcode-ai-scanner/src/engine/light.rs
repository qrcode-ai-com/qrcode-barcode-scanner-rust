//! The digits of an EAN-13, a UPC-A or an EAN-8, asked of the light of the
//! row that read them (07-pipeline § Acceptance, rule 3).
//!
//! A reader takes the widths of the bars and of the spaces of a row, in
//! whole pixels, and gives the digit whose four widths lie nearest. The
//! digits 1 and 7, and the digits 2 and 8, have the same four widths but for
//! one module moved from each bar to the space beside it: bars printed or
//! binarized a little wide read a 1 as a 7, bars a little thin a 7 as a 1. A
//! change of two or three digits that leaves the check digit right gives a
//! number that is on no product of the image, and every row of the symbol
//! says it again.
//!
//! The row says more than its widths. Here the modules of the number read
//! are laid along the row, the light of each is measured by area, and a
//! model explains it: an even dark, an even light, a slope across the
//! symbol, and what a module takes from a neighbour of the other colour (its
//! blur, and bars that grow or shrink, the same everywhere). Then the digit
//! that explains each seven modules best is taken. When those digits make
//! another number with a right check digit, and that number leaves less than
//! half ([`CLEARLY`]) of the light the number read leaves unexplained, the
//! read is refused. It is never replaced: the row says the number read is
//! wrong, not that the other one is right.

/// The other number must leave less than this share of the light that the
/// number read leaves unexplained. Measured on 6,030 true reads of synthetic
/// pages (1.25 to 6 px per module, turned 0 to 185 degrees, blurred, noisy,
/// bars grown): none has another valid number under 0.58, while the wrong
/// numbers lie from 0.01 to 0.47.
const CLEARLY: f64 = 0.5;

/// Under this share of its variation left unexplained, a row says the
/// number read and nothing else is asked.
const SETTLED: f64 = 0.01;

/// Over this share of its variation left unexplained, a row holds no EAN-8.
/// The middle of a longer symbol, an EAN-13 or a UPC-A crossed at a slant,
/// can give eight digits with a right check digit: a reader forgives each
/// width a third of a module, and the widths of eight digits read there lie
/// that far from any drawn ones.
const FOREIGN: f64 = 0.6;

/// The light and dark modules of the digits 0 to 9 left of the middle guard,
/// odd parity (set A), the first module on the high bit. Set C is their
/// complement, set B the mirror of set C.
const SET_A: [u8; 10] = [
    0b000_1101, 0b001_1001, 0b001_0011, 0b011_1101, 0b010_0011, 0b011_0001, 0b010_1111, 0b011_1011,
    0b011_0111, 0b000_1011,
];

/// The first digit of an EAN-13, as the sets of its six left digits: a bit
/// for each, the first on the high one, set for set B.
const FIRST_DIGIT: [u8; 10] = [
    0b00_0000, 0b00_1011, 0b00_1101, 0b00_1110, 0b01_0011, 0b01_1001, 0b01_1100, 0b01_0101,
    0b01_0110, 0b01_1010,
];

/// Modules of a digit.
const DIGIT: usize = 7;

/// Columns of the model: even light, slope, dark, a dark module's light
/// neighbours, a light module's dark neighbours.
const TERMS: usize = 5;

/// How far along the row the modules are moved to find where they lie, in
/// modules: at the start, at the end, in the middle, and one half against
/// the other.
type Shift = [f64; 4];

/// A character set of the UPC/EAN symbologies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Set {
    A,
    B,
    C,
}

impl Set {
    /// The modules of `digit`, the first on the high bit of seven.
    fn modules(self, digit: usize) -> u8 {
        let odd = SET_A[digit];
        match self {
            Self::A => odd,
            Self::B => (!odd & 0x7f).reverse_bits() >> 1,
            Self::C => !odd & 0x7f,
        }
    }
}

/// The digits of a number, without its check of parity: where each one's
/// modules start and the sets it may be drawn in.
struct Layout {
    places: Vec<(usize, &'static [Set])>,
    modules: usize,
}

impl Layout {
    /// A symbol of `half` digits either side of its middle guard, the left
    /// ones drawn in `left`.
    fn of(half: usize, left: &'static [Set]) -> Self {
        let right = 3 + half * DIGIT + 5;
        Self {
            places: (0..half)
                .map(|i| (3 + i * DIGIT, left))
                .chain((0..half).map(|i| (right + i * DIGIT, &[Set::C][..])))
                .collect(),
            modules: right + half * DIGIT + 3,
        }
    }

    /// The modules of the symbol that carries `digits`, dark ones `true`.
    fn drawn(&self, digits: &[(Set, usize)]) -> Vec<bool> {
        let mut modules = vec![false; self.modules];
        let middle = self.modules / 2;
        for guard in [
            0,
            2,
            middle - 1,
            middle + 1,
            self.modules - 3,
            self.modules - 1,
        ] {
            modules[guard] = true;
        }
        for ((start, _), (set, digit)) in self.places.iter().zip(digits) {
            let pattern = set.modules(*digit);
            for i in 0..DIGIT {
                modules[start + i] = pattern >> (DIGIT - 1 - i) & 1 == 1;
            }
        }
        modules
    }
}

/// The digits of `number` as they are drawn, and where: `None` when it is
/// no number of 8, 12 or 13 digits.
fn drawn_digits(number: &[u8]) -> Option<(Layout, Vec<(Set, usize)>)> {
    let digits = number
        .iter()
        .map(|c| c.is_ascii_digit().then(|| usize::from(c - b'0')))
        .collect::<Option<Vec<usize>>>()?;
    let (first, rest) = match digits.len() {
        8 => {
            let sets = [Set::A, Set::C].into_iter().flat_map(|set| [set; 4]);
            return Some((Layout::of(4, &[Set::A]), sets.zip(digits).collect()));
        }
        12 => (0, &digits[..]),
        13 => (digits[0], &digits[1..]),
        _ => return None,
    };
    let sets = (0..12).map(
        |i| match FIRST_DIGIT[first] >> (5_usize.saturating_sub(i)) & 1 {
            _ if i >= 6 => Set::C,
            0 => Set::A,
            _ => Set::B,
        },
    );
    Some((
        Layout::of(6, &[Set::A, Set::B]),
        sets.zip(rest.iter().copied()).collect(),
    ))
}

/// Whether `digits` are a number: the sets of its left half name a first
/// digit, and its check digit is right.
fn is_a_number(digits: &[(Set, usize)]) -> bool {
    let first = if digits.len() == 12 {
        let sets = digits[..6]
            .iter()
            .fold(0, |sets, (set, _)| sets << 1 | u8::from(*set == Set::B));
        let Some(first) = FIRST_DIGIT.iter().position(|own| *own == sets) else {
            return false;
        };
        first
    } else {
        0
    };
    // the weights run 1, 3, 1 … from the check digit: the first digit of an
    // EAN-13 is its thirteenth
    let sum: usize = digits
        .iter()
        .rev()
        .enumerate()
        .map(|(i, (_, digit))| if i % 2 == 0 { *digit } else { 3 * digit })
        .sum();
    (sum + first).is_multiple_of(10)
}

/// The light of one row of a symbol, from its first pixel to its last in the
/// direction it was read.
struct Row {
    /// The light of the pixels before each one.
    before: Vec<f64>,
    /// The middle of the start guard, in pixels.
    start: f64,
    /// Pixels a module.
    module: f64,
    /// Modules between the middles of the two guards.
    span: f64,
}

impl Row {
    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "positions inside one row of the engine-capped image, clamped to it"
    )]
    fn light(&self, modules: usize, shift: Shift) -> Vec<f64> {
        let pixels = self.before.len() - 1;
        let edge = |k: usize| {
            let from_start = k as f64 - 1.5;
            let t = from_start / self.span;
            let bend = 4.0 * t * (1.0 - t);
            let moved = shift[0] * (1.0 - t)
                + shift[1] * t
                + shift[2] * bend
                + shift[3] * 2.5 * bend * (1.0 - 2.0 * t);
            (self.start + (from_start + moved) * self.module).clamp(0.0, pixels as f64)
        };
        let sum = |x: f64| {
            let whole = (x as usize).min(pixels - 1);
            self.before[whole] + (x - whole as f64) * (self.before[whole + 1] - self.before[whole])
        };
        (0..modules)
            .map(|k| {
                let (from, to) = (edge(k), edge(k + 1));
                (sum(to) - sum(from)) / (to - from).max(1e-6)
            })
            .collect()
    }
}

/// How the light of a symbol's modules is explained: an orthonormal basis of
/// the model's columns over the modules asked, and what brings a coefficient
/// back to its column.
struct Model {
    basis: Vec<Vec<f64>>,
    /// `back[i][j]`: the part of column `j` along `basis[i]`.
    back: [[f64; TERMS]; TERMS],
}

/// The model's columns at one module: `at` its place in the symbol from -1
/// to 1, `dark` whether it is, `darks` how many of its two neighbours are.
fn terms(at: f64, dark: bool, darks: f64) -> [f64; TERMS] {
    if dark {
        [1.0, at, 1.0, 2.0 - darks, 0.0]
    } else {
        [1.0, at, 0.0, 0.0, darks]
    }
}

/// Where module `k` of `modules` lies in the symbol, from -1 to 1.
#[expect(clippy::cast_precision_loss, reason = "at most 95 modules")]
fn place(k: usize, modules: usize) -> f64 {
    2.0 * k as f64 / (modules - 1) as f64 - 1.0
}

/// How many neighbours of module `k` are dark, a light one past each end.
fn dark_neighbours(modules: &[bool], k: usize) -> f64 {
    let before = k > 0 && modules[k - 1];
    let after = modules.get(k + 1).copied().unwrap_or(false);
    f64::from(u8::from(before) + u8::from(after))
}

impl Model {
    /// The model of `modules`, fitted on those `asked` accepts.
    fn of(modules: &[bool], asked: impl Fn(usize) -> bool) -> Self {
        let rows: Vec<[f64; TERMS]> = (0..modules.len())
            .map(|k| {
                if asked(k) {
                    let at = place(k, modules.len());
                    terms(at, modules[k], dark_neighbours(modules, k))
                } else {
                    [0.0; TERMS]
                }
            })
            .collect();
        let mut basis: Vec<Vec<f64>> = Vec::with_capacity(TERMS);
        let mut back = [[0.0; TERMS]; TERMS];
        for j in 0..TERMS {
            let mut column: Vec<f64> = rows.iter().map(|row| row[j]).collect();
            for (i, unit) in basis.iter().enumerate() {
                let along = dot(unit, &column);
                back[i][j] = along;
                for (c, u) in column.iter_mut().zip(unit) {
                    *c -= along * u;
                }
            }
            // a column the others already give explains nothing more
            let length = dot(&column, &column).sqrt();
            if length > 1e-6 {
                back[j][j] = length;
                for c in &mut column {
                    *c /= length;
                }
            } else {
                column.fill(0.0);
            }
            basis.push(column);
        }
        Self { basis, back }
    }

    /// What the model leaves of `light` over the modules `asked` accepts.
    fn left(&self, light: &[f64], asked: impl Fn(usize) -> bool) -> f64 {
        let whole: f64 = light
            .iter()
            .enumerate()
            .filter(|(k, _)| asked(*k))
            .map(|(_, y)| y * y)
            .sum();
        let explained: f64 = self.basis.iter().map(|unit| dot(unit, light).powi(2)).sum();
        (whole - explained).max(0.0)
    }

    /// The coefficients that explain `light` best.
    fn coefficients(&self, light: &[f64]) -> [f64; TERMS] {
        let mut found = [0.0; TERMS];
        for i in (0..TERMS).rev() {
            if self.back[i][i] > 0.0 {
                let known: f64 = (i + 1..TERMS).map(|j| self.back[i][j] * found[j]).sum();
                found[i] = (dot(&self.basis[i], light) - known) / self.back[i][i];
            }
        }
        found
    }

    /// The shift, from `shift` on, that leaves least of the row's light, and
    /// what it leaves: a descent on each term of the shift in turn, by half a
    /// module, a quarter, an eighth.
    fn settle(&self, row: &Row, shift: Shift, asked: &dyn Fn(usize) -> bool) -> (f64, Shift) {
        let modules = self.basis[0].len();
        let left = |shift| self.left(&row.light(modules, shift), asked);
        let (mut least, mut best) = (left(shift), shift);
        for step in [0.5, 0.25, 0.125] {
            for _ in 0..2 {
                let before = least;
                for term in 0..best.len() {
                    for by in [-step, step] {
                        let mut tried = best;
                        tried[term] += by;
                        let found = left(tried);
                        if found < least {
                            (least, best) = (found, tried);
                        }
                    }
                }
                // a term moves only when less is left
                if least >= before {
                    break;
                }
            }
        }
        (least, best)
    }
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

/// The digit each seven modules of `light` say, given what a dark and a
/// light module look like in this symbol (`found`) and the `modules` around
/// each digit.
fn nearest(
    layout: &Layout,
    modules: &[bool],
    light: &[f64],
    found: &[f64; TERMS],
) -> Vec<(Set, usize)> {
    let left_by = |start: usize, set: Set, digit: usize| -> f64 {
        let pattern = set.modules(digit);
        let dark = |i: usize| match i {
            0 => modules[start - 1],
            _ if i > DIGIT => modules[start + DIGIT],
            _ => pattern >> (DIGIT - i) & 1 == 1,
        };
        (1..=DIGIT)
            .map(|i| {
                let k = start + i - 1;
                let darks = f64::from(u8::from(dark(i - 1)) + u8::from(dark(i + 1)));
                let own = terms(place(k, layout.modules), dark(i), darks);
                (light[k] - dot(&own, found)).powi(2)
            })
            .sum()
    };
    layout
        .places
        .iter()
        .map(|&(start, sets)| {
            let mut least = (f64::INFINITY, (Set::A, 0));
            for &set in sets {
                for digit in 0..SET_A.len() {
                    let left = left_by(start, set, digit);
                    if left < least.0 {
                        least = (left, (set, digit));
                    }
                }
            }
            least.1
        })
        .collect()
}

/// Whether the light of the row that read `number` clearly says another one,
/// or, for an EAN-8, none (module doc, [`FOREIGN`]). `row` holds the pixels
/// of the row in the direction it was read, `start` and `end` the middles of
/// its two guards. `false` for a number of no known layout, or a symbol
/// under half a pixel a module: the row then says nothing of it.
pub(crate) fn says_another_number(number: &[u8], row: &[u8], start: f32, end: f32) -> bool {
    let Some((layout, own)) = drawn_digits(number) else {
        return false;
    };
    #[expect(clippy::cast_precision_loss, reason = "at most 95 modules")]
    let span = (layout.modules - 3) as f64;
    let module = f64::from(end - start) / span;
    if row.is_empty() || !module.is_finite() || module < 0.5 {
        return false;
    }
    let mut before = Vec::with_capacity(row.len() + 1);
    before.push(0.0);
    let mut sum = 0.0;
    for pixel in row {
        sum += f64::from(*pixel);
        before.push(sum);
    }
    let row = Row {
        before,
        start: f64::from(start),
        module,
        span,
    };
    let everywhere = |_: usize| true;
    let modules = layout.drawn(&own);
    let model = Model::of(&modules, everywhere);
    let (left, shift) = model.settle(&row, [0.0; 4], &everywhere);
    let light = row.light(layout.modules, shift);
    #[expect(clippy::cast_precision_loss, reason = "at most 95 modules")]
    let even = light.iter().sum::<f64>() / layout.modules as f64;
    let varies: f64 = light.iter().map(|y| (y - even).powi(2)).sum();
    if left <= SETTLED * varies {
        return false;
    }
    if own.len() == 8 && left > FOREIGN * varies {
        return true;
    }
    // where the modules lie is found from the whole number read, then from
    // the digits that have no twin: a number wrong on several digits draws
    // the modules toward what it says
    let sure = |k: usize| {
        !layout
            .places
            .iter()
            .zip(&own)
            .any(|(&(at, _), (_, digit))| {
                (at..at + DIGIT).contains(&k) && matches!(digit, 1 | 2 | 7 | 8)
            })
    };
    let (_, from_sure) = Model::of(&modules, sure).settle(&row, [0.0; 4], &sure);
    let starts: [(Shift, &dyn Fn(usize) -> bool); 2] = [(shift, &everywhere), (from_sure, &sure)];
    starts.into_iter().any(|(mut shift, asked)| {
        let light = row.light(layout.modules, shift);
        let mut found = Model::of(&modules, asked).coefficients(&light);
        (0..2).any(|_| {
            let light = row.light(layout.modules, shift);
            let digits = nearest(&layout, &modules, &light, &found);
            if digits == own {
                return false;
            }
            let other = Model::of(&layout.drawn(&digits), everywhere);
            let (left_by_other, settled) = other.settle(&row, shift, &everywhere);
            shift = settled;
            found = other.coefficients(&row.light(layout.modules, shift));
            is_a_number(&digits) && left_by_other < CLEARLY * left
        })
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    /// Two numbers with a right check digit that differ by three digits, a 2
    /// and two 1s of the first an 8 and two 7s of the second.
    const TWINS: (&str, &str) = ("3982597919071", "3988597979077");

    /// The pixels of a row across the symbol that carries `number`, 2.5 px a
    /// module between ten quiet ones, and where the middles of its guards
    /// lie: bars grown by `grown` modules on each side, light 220 on dark 40.
    fn row(number: &[u8], grown: f64) -> (Vec<u8>, f32, f32) {
        let (layout, own) = drawn_digits(number).expect("a number");
        let modules = layout.drawn(&own);
        let count = u32::try_from(modules.len()).expect("few modules");
        let dark = |at: f64| {
            let near = |by: f64| {
                (0..count)
                    .find(|k| (f64::from(*k)..f64::from(k + 1)).contains(&(at + by)))
                    .is_some_and(|k| modules[k as usize])
            };
            // a thinner bar is a wider space
            if grown < 0.0 {
                near(grown) && near(-grown)
            } else {
                near(grown) || near(-grown)
            }
        };
        let width = (f64::from(count) + 20.0) * 2.5;
        let mut pixels = Vec::new();
        let mut x = 0.0;
        while x < width {
            let ink: f64 = (0..10u32)
                .map(|i| (x + f64::from(i) / 10.0 + 0.05) / 2.5 - 10.0)
                .map(|at| f64::from(u8::from(dark(at))))
                .sum();
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "from 40 to 220"
            )]
            pixels.push((220.0 - 18.0 * ink).round() as u8);
            x += 1.0;
        }
        #[expect(clippy::cast_precision_loss, reason = "at most 95 modules")]
        let end = (count as f32 + 8.5) * 2.5;
        (pixels, 11.5 * 2.5, end)
    }

    #[test]
    fn grown_bars_say_the_number_drawn_and_not_its_twin() {
        // three digits 1 and 2 of the first number read as 7 and 8 when bars
        // are printed wide: both numbers have a right check digit
        let (drawn, twin) = (TWINS.0.as_bytes(), TWINS.1.as_bytes());
        for grown in [0.0, 0.1, 0.2, 0.25] {
            let (pixels, start, end) = row(drawn, grown);
            assert!(!says_another_number(drawn, &pixels, start, end), "{grown}");
            assert!(says_another_number(twin, &pixels, start, end), "{grown}");
        }
        // and the other way about for thin ones
        for grown in [0.0, -0.1, -0.2, -0.25] {
            let (pixels, start, end) = row(twin, grown);
            assert!(!says_another_number(twin, &pixels, start, end), "{grown}");
            assert!(says_another_number(drawn, &pixels, start, end), "{grown}");
        }
    }

    #[test]
    fn a_row_with_no_ean8_says_so() {
        // eight digits with a right check digit claimed over the middle of
        // an EAN-13, and over its own bars
        let (pixels, _, _) = row(b"4006381333931", 0.0);
        assert!(says_another_number(b"96385074", &pixels, 60.0, 220.0));
        let (pixels, start, end) = row(b"96385074", 0.0);
        assert!(!says_another_number(b"96385074", &pixels, start, end));
    }

    #[test]
    fn a_row_says_nothing_of_what_it_cannot_measure() {
        let (pixels, start, end) = row(b"4006381333931", 0.0);
        // no number of these symbologies
        assert!(!says_another_number(b"400638133393", &[], start, end));
        assert!(!says_another_number(b"40063", &pixels, start, end));
        assert!(!says_another_number(b"400638133393X", &pixels, start, end));
        // no length, or under half a pixel a module
        assert!(!says_another_number(b"4006381333931", &pixels, end, start));
        assert!(!says_another_number(b"4006381333931", &pixels, 30.0, 70.0));
        // one light all along
        let flat = vec![128; pixels.len()];
        assert!(!says_another_number(b"4006381333931", &flat, start, end));
    }
}
