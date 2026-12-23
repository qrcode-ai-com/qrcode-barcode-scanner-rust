//! What a linear read owes beside its scan line (07-pipeline § Acceptance,
//! rule 3): a reader decodes one row of the image, and the bars of a symbol
//! are many rows tall. A read whose bytes no second line gives again, or
//! whose own row says other digits ([`super::light`]), is not collected.

use super::{EngineKind, RawDetection, light};
use crate::input::LumaImage;
use crate::report::{Point, Symbology};

/// Whether a read of `symbology` is collected only once its bytes read
/// again beside its scan line (07-pipeline § Acceptance, rule 3): every
/// symbology read along one row, but the `DataBar` ones, which a read at an
/// independent scale confirms (rule 2). rxing reads digits out of one line
/// across a matrix symbol drawn with round or heart-shaped modules, out of
/// the grain of an empty page, and a part of a number out of a line that
/// leaves the bars of a turned symbol by their edge. It reads most of them
/// at every scale of the image: a read at an independent scale confirms
/// them, and a check digit, where there is one, is one chance in ten.
pub(crate) fn needs_second_line(symbology: Symbology) -> bool {
    bars(symbology, b"").is_some()
}

/// What the second line of a read knows of its symbol's bars.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Bars {
    /// Modules between the two points of a read: for a UPC/EAN symbol, what
    /// rxing 0.9.4 reports (`upc_ean_reader.rs`), the middle of the start
    /// guard, three modules wide, and the middle of the end pattern; for the
    /// others, about as many as the content takes.
    pub(crate) span: f32,
    /// Modules looked at past each point along the line.
    pub(crate) reach: f32,
}

/// UPC-E: 51 modules, the last six its end pattern.
pub(crate) const UPCE: Bars = Bars {
    span: 46.5,
    reach: UPC_EAN_REACH,
};

/// EAN-8: 67 modules, the last three its end guard.
pub(crate) const EAN8: Bars = Bars {
    span: 64.0,
    reach: UPC_EAN_REACH,
};

/// EAN-13, and UPC-A, which is an EAN-13 led by a zero: 95 modules, the
/// last three its end guard.
pub(crate) const EAN13: Bars = Bars {
    span: 92.0,
    reach: UPC_EAN_REACH,
};

/// The bars of a read of `symbology` that carries `raw`; `None` for a matrix
/// symbology and for the `DataBar` ones. The width of a symbol of any length
/// follows from its content only about: wide bars are two to three modules,
/// and a Code 128 character is one or two digits. That is enough to say how
/// far a second line lies.
pub(crate) fn bars(symbology: Symbology, raw: &[u8]) -> Option<Bars> {
    let of_any_length = |modules_a_character: f32, more: f32| {
        #[expect(
            clippy::cast_precision_loss,
            reason = "a linear symbol holds under a hundred characters"
        )]
        let characters = raw.len() as f32;
        Some(Bars {
            span: characters * modules_a_character + more,
            reach: ANY_LENGTH_REACH,
        })
    };
    match symbology {
        Symbology::UpcE => Some(UPCE),
        Symbology::Ean8 => Some(EAN8),
        Symbology::Ean13 | Symbology::UpcA => Some(EAN13),
        // nine elements, three of them wide, and a gap; the two stars
        Symbology::Code39 => of_any_length(15.5, 22.0),
        // the two check characters, from the middle of the start character
        // to the middle of the stop character
        Symbology::Code93 => of_any_length(9.0, 27.0),
        // digits go by pairs; the check character
        Symbology::Code128 => {
            let digits = raw.iter().all(u8::is_ascii_digit);
            of_any_length(if digits { 5.5 } else { 11.0 }, 22.0)
        }
        // from the end of the start pattern to the start of the stop one
        Symbology::Itf => of_any_length(8.0, 0.0),
        // the start and the stop characters
        Symbology::Codabar => of_any_length(11.5, 22.0),
        // start, check and stop characters
        Symbology::Telepen => of_any_length(16.0, 48.0),
        _ => None,
    }
}

/// Where a second line is looked for, in modules of the read.
///
/// Along the scan line, [`Bars::reach`] modules past each of its points:
/// what the symbol has past the point, half its end pattern
/// ([`UPC_EAN_REACH`]) or the whole of it ([`ANY_LENGTH_REACH`]), the quiet
/// zone the reader requires after it, and five modules for a symbol turned
/// from the line, which slides along it from one line to the next.
///
/// Beside the line, from [`SECOND_LINE_NEAR`] to [`SECOND_LINE_FAR`]
/// modules away, on either side. A line across round or heart-shaped
/// modules can read alike on the two sides of a module, so the bands start
/// some way from it. Three modules, for every symbology, is a measured
/// choice and not a bound (07-pipeline § Acceptance, rule 3): no width of a
/// matrix module follows from the bars of the read, since a line can cross
/// two lobes of one heart.
///
/// Through the line, turned about the middle of its points by
/// [`SECOND_LINE_TURN`] pixels across per pixel along (six degrees), either
/// way. Bars that are short, or turned from the rows, hold no straight line
/// three modules from the one that read them; they hold that line turned
/// toward them. Across a matrix the turned line ends more than two and a
/// half modules of the read from the first; that it then reads none of the
/// matrix's digits is measured (07-pipeline § Acceptance, rule 3).
const UPC_EAN_REACH: f32 = 14.0;
const ANY_LENGTH_REACH: f32 = 24.0;
const SECOND_LINE_NEAR: f32 = 3.0;
const SECOND_LINE_FAR: f32 = 8.0;
pub(crate) const SECOND_LINE_TURN: f32 = 0.105;

/// The second lines of a read, in the order they are tried: the two bands
/// beside its scan line, then the line turned either way.
const SECOND_LINES: [fn(&ScanLine, &LumaImage) -> Option<LumaImage>; 4] = [
    |line, img| line.beside(img, true),
    |line, img| line.beside(img, false),
    |line, img| line.turned(img, SECOND_LINE_TURN),
    |line, img| line.turned(img, -SECOND_LINE_TURN),
];

/// Whether `hit`, a read of `img`, is one its symbol owes (07-pipeline
/// § Acceptance, rule 3): a read of a symbology held to a second line
/// ([`needs_second_line`]) is kept when the light of its row does not say
/// another number ([`light::says_another_number`]) and a second line reads
/// its bytes again ([`reads_on_a_second_line`]); any other read is kept.
pub(crate) fn keeps(
    img: &LumaImage,
    hit: &RawDetection,
    cancelled: &dyn Fn() -> bool,
    panics: &mut u8,
) -> bool {
    !needs_second_line(hit.symbology)
        || !its_row_says_another_number(img, hit)
            && reads_on_a_second_line(img, hit, cancelled, panics)
}

/// Whether the light of the row that read `hit`, an EAN-13, a UPC-A or an
/// EAN-8, says another number than the one read.
fn its_row_says_another_number(img: &LumaImage, hit: &RawDetection) -> bool {
    if !matches!(
        hit.symbology,
        Symbology::Ean13 | Symbology::UpcA | Symbology::Ean8
    ) {
        return false;
    }
    let ([a, b, ..], Some(bars)) = (
        hit.footprint.points.as_slice(),
        bars(hit.symbology, &hit.raw),
    ) else {
        return false;
    };
    ScanLine::through(*a, *b, bars).is_some_and(|line| {
        let mut pixels = line.pixels(img);
        let (mut start, mut end) = (line.first, line.last);
        // the first point is the start guard's: a symbol upside down is read
        // from the other end of the row
        let backward = if line.row { a.x > b.x } else { a.y > b.y };
        if backward {
            pixels.reverse();
            #[expect(
                clippy::cast_precision_loss,
                reason = "a side of the engine-capped image"
            )]
            let length = pixels.len() as f32;
            (start, end) = (length - line.last, length - line.first);
        }
        light::says_another_number(&hit.raw, &pixels, start, end)
    })
}

/// Whether `hit` reads again on a second line ([`SECOND_LINES`]): a pass of
/// its symbology alone over one of them, ended at the first read that
/// carries its bytes. The bars of a linear symbol are many modules tall, so
/// every line across them reads the same digits; digits read out of the
/// modules of a matrix symbol hold on one line, or on two that cross the
/// same modules. The scan line is the read's first two points: those of a
/// five-digit add-on, when rxing reads one after the symbol, follow them on
/// the same line; for a Codabar or a Telepen, whose points are not
/// published, the line the row reader measured ([`RawDetection::line`]). A
/// read with fewer points, or whose line is no row and no column of the
/// image, has no second line and is not kept. Each line is cut out of `img`
/// when its turn comes, and none once `cancelled` answers yes. Decoder
/// panics caught on the lines are added to `panics`.
pub(crate) fn reads_on_a_second_line(
    img: &LumaImage,
    hit: &RawDetection,
    cancelled: &dyn Fn() -> bool,
    panics: &mut u8,
) -> bool {
    let points = match &hit.line {
        Some(line) => &line[..],
        None => hit.footprint.points.as_slice(),
    };
    let ([a, b, ..], Some(bars)) = (points, bars(hit.symbology, &hit.raw)) else {
        return false;
    };
    let Some(line) = ScanLine::through(*a, *b, bars) else {
        return false;
    };
    SECOND_LINES.iter().any(|second| {
        if cancelled() {
            return false;
        }
        second(&line, img).is_some_and(|band| {
            let probe = super::probe(&band, hit.symbology, EngineKind::Rxing, &|read| {
                read.raw == hit.raw
            });
            *panics = panics.saturating_add(probe.panics);
            probe.accepted
        })
    })
}

/// The scan line of a read in its image: a row or a column, where its two
/// points lie along it, and a module of the read.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ScanLine {
    /// A row of the image; a column otherwise.
    row: bool,
    /// The first point along the line, in pixels.
    first: f32,
    /// The second point along the line.
    last: f32,
    /// The row, or the column, the line is.
    line: f32,
    /// The points' distance over the modules between them
    /// ([`Bars::span`]), and no less than a pixel.
    pub(crate) module: f32,
    /// Modules looked at past each point ([`Bars::reach`]).
    reach: f32,
}

impl ScanLine {
    /// The line through `a` and `b`, the points of a read of a symbol with
    /// these `bars`, when it is a row or a column of the image: rxing's
    /// linear readers read the rows of an image and of its quarter turn, and
    /// nothing else.
    pub(crate) fn through(a: Point, b: Point, bars: Bars) -> Option<Self> {
        if ![a.x, a.y, b.x, b.y].iter().all(|v| v.is_finite()) {
            return None;
        }
        let (dx, dy) = ((b.x - a.x).abs(), (b.y - a.y).abs());
        let (row, column) = (dy < 1.0 && dx >= 1.0, dx < 1.0 && dy >= 1.0);
        if !(row || column) {
            return None;
        }
        let (first, last, line) = if row {
            (a.x.min(b.x), a.x.max(b.x), a.y)
        } else {
            (a.y.min(b.y), a.y.max(b.y), a.x)
        };
        Some(Self {
            row,
            first,
            last,
            line: line.floor(),
            module: ((last - first) / bars.span).max(1.0),
            reach: bars.reach,
        })
    }

    /// The whole row, or column, of `img` the line is.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a finite line, clamped to the image"
    )]
    fn pixels(&self, img: &LumaImage) -> Vec<u8> {
        let (width, height) = (img.width() as usize, img.height() as usize);
        let at = |last: usize| (self.line.max(0.0) as usize).min(last.saturating_sub(1));
        if self.row {
            img.data()[at(height) * width..][..width].to_vec()
        } else {
            img.data()
                .iter()
                .skip(at(width))
                .step_by(width)
                .copied()
                .collect()
        }
    }

    /// The pixels of `img` a second line holds along this one, from
    /// [`Bars::reach`] modules before the first point to as many past
    /// the second, the latter excluded; then how many pixels the image
    /// holds across the line.
    fn extent(&self, img: &LumaImage) -> (u32, u32, u32) {
        let (along, across) = if self.row {
            (img.width(), img.height())
        } else {
            (img.height(), img.width())
        };
        let reach = self.reach * self.module;
        (
            within((self.first - reach).floor(), along),
            within((self.last + reach).ceil(), along),
            across,
        )
    }

    /// The band of `img` beside the line: the rows from
    /// [`SECOND_LINE_NEAR`] to [`SECOND_LINE_FAR`] modules away from a
    /// row's own, below it when `after` and above it otherwise; the columns
    /// to the right of a column, or to its left. `None` when the image
    /// holds none of it.
    pub(crate) fn beside(&self, img: &LumaImage, after: bool) -> Option<LumaImage> {
        let (start, end, across) = self.extent(img);
        let near = (SECOND_LINE_NEAR * self.module).ceil();
        let far = (SECOND_LINE_FAR * self.module).ceil();
        let (from, to) = if after {
            (self.line + near, self.line + far)
        } else {
            (self.line - far + 1.0, self.line - near + 1.0)
        };
        let (from, to) = (within(from, across), within(to, across));
        (start < end && from < to).then(|| {
            if self.row {
                cropped(img, (start, from), (end, to))
            } else {
                cropped(img, (from, start), (to, end))
            }
        })
    }

    /// The line turned about the middle of its points, `turn` pixels
    /// across per pixel along: the pixels of `img` on the turned line and on
    /// the lines a module either side of it, laid as the rows of a row's
    /// band and the columns of a column's. Where a turned line leaves the
    /// image across, it reads the image's edge. `None` when the image holds
    /// nothing along the line.
    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "finite pixel bounds clamped to the validated, engine-capped image"
    )]
    pub(crate) fn turned(&self, img: &LumaImage, turn: f32) -> Option<LumaImage> {
        let (start, end, across) = self.extent(img);
        let middle = f32::midpoint(self.first, self.last);
        let depth = self.module.ceil() as u32;
        let stride = img.width() as usize;
        let pixel = |along: u32, beside: u32| {
            let rise = (turn * (along as f32 + 0.5 - middle)).round();
            let at = within(
                self.line + rise + beside as f32 - depth as f32,
                across.saturating_sub(1),
            ) as usize;
            let (x, y) = if self.row {
                (along as usize, at)
            } else {
                (at, along as usize)
            };
            img.data()[y * stride + x]
        };
        (start < end).then(|| {
            let (width, height) = if self.row {
                (end - start, 2 * depth + 1)
            } else {
                (2 * depth + 1, end - start)
            };
            let data = (0..height)
                .flat_map(|y| (0..width).map(move |x| (x, y)))
                .map(|(x, y)| {
                    if self.row {
                        pixel(start + x, y)
                    } else {
                        pixel(start + y, x)
                    }
                })
                .collect();
            LumaImage::new(data, width, height)
        })
    }
}

/// `v` as a pixel bound: no less than zero, no more than `limit`.
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "finite pixel bounds clamped to the validated, engine-capped image"
)]
fn within(v: f32, limit: u32) -> u32 {
    v.clamp(0.0, limit as f32) as u32
}

/// The pixels of `img` from `(left, top)` to `(right, bottom)`, the latter
/// excluded, both inside the image.
fn cropped(img: &LumaImage, (left, top): (u32, u32), (right, bottom): (u32, u32)) -> LumaImage {
    let stride = img.width() as usize;
    let mut data = Vec::with_capacity((right - left) as usize * (bottom - top) as usize);
    for y in top as usize..bottom as usize {
        data.extend_from_slice(
            &img.data()[y * stride + left as usize..y * stride + right as usize],
        );
    }
    LumaImage::new(data, right - left, bottom - top)
}
