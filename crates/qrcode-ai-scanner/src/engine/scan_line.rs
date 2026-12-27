//! What a linear read owes beside its scan line (07-pipeline § Acceptance,
//! rule 3): a reader decodes one row of the image, and the bars of a symbol
//! are many rows tall. A read whose bytes no second line gives again, or
//! whose own row says other digits ([`super::light`]), is not collected.

#[cfg(feature = "engine-rxing")]
use std::cell::{Cell, RefCell};

use super::{RawDetection, light};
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
///
/// A Code 39 or a Code 93 that is not [`short`] is collected as it is read:
/// each character is one pattern out of few, between a start and a stop
/// character of their own, so the grain of a page does not read as one, and
/// a part of a symbol does once in thousands.
pub(crate) fn needs_second_line(symbology: Symbology, raw: &[u8]) -> bool {
    bars(symbology, raw).is_some()
        && (!matches!(symbology, Symbology::Code39 | Symbology::Code93) || short(symbology, raw))
}

/// Whether a read of `symbology` that carries `raw` is short enough to come
/// out of the grain of a page: what one row says, another one some way off
/// then says too by chance. A Code 93 carries two check characters, a
/// Code 128 one, a Code 39 or a Codabar none. Over 9,000 synthetic pages
/// that hold no code, the grain drew 83 Code 39 of one character, 9 of two
/// and one of four.
fn short(symbology: Symbology, raw: &[u8]) -> bool {
    let up_to = match symbology {
        Symbology::Code93 | Symbology::Code128 => 1,
        Symbology::Code39 => 4,
        _ => 3,
    };
    raw.len() <= up_to
}

/// What the second line of a read knows of its symbol's bars.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Bars {
    /// Modules between the two points of a read: for a UPC/EAN symbol, what
    /// rxing 0.10.1 reports (`upc_ean_reader.rs`), the middle of the start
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
/// Pixels along per pixel across: the turn of the bars two lines are held to
/// cross together, about twenty-seven degrees, more than a reader of rows
/// follows.
#[cfg(feature = "engine-rxing")]
const MOST_TURN: f32 = 0.5;

/// The turns the lines of a band are laid with before their mean is taken
/// ([`ScanLine::mean_beside`]): so many steps of [`SLANT`] pixels along per
/// pixel across, either way, about eighteen degrees.
const SLANTS: i32 = 8;
const SLANT: f32 = 0.04;

/// Quiet zone held to be alike past each point, in modules
/// ([`ScanLine::mean_beside`]).
const ALIKE_QUIET: f32 = 10.0;

/// Pixels a module under which the bars of a read are small: one row out of
/// many reads by the luck of where its pixels fall, so the mean of the rows
/// beside it is asked too ([`ask_the_second_lines`]).
const SMALL_MODULE: f32 = 3.0;

/// What the second lines of a read say of it ([`ask_the_second_lines`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SecondLines {
    /// One of them reads its bytes again.
    #[cfg_attr(
        not(feature = "engine-rxing"),
        expect(dead_code, reason = "the linear readers are rxing's")
    )]
    Same,
    /// None does, and one reads other bytes in its symbology.
    Another,
    /// None reads anything in its symbology, and the light beside the line
    /// is its own ([`alike_enough`]).
    Alike,
    /// Nothing at all.
    Nothing,
}

/// The second lines of a read, in the order they are asked: the two bands
/// beside its scan line, then the line turned either way.
///
/// A `cropped` read has the bands alone. It asks for a quiet zone at one end
/// or for as many bars as the symbol has, and a line that leaves the bars of
/// a longer symbol by their side finds light past any of them. The line
/// turned about its middle can leave them between the same two bars; no line
/// three modules beside it does, at any angle: the side it crosses is square
/// to the bars, so it leaves them six modules further along at least, and no
/// space of the family is wider than four.
fn second_lines(
    line: ScanLine,
    img: &LumaImage,
    cropped: bool,
) -> impl Iterator<Item = LumaImage> + '_ {
    let beside = [true, false]
        .into_iter()
        .filter_map(move |after| line.beside(img, after));
    let turned = [SECOND_LINE_TURN, -SECOND_LINE_TURN]
        .into_iter()
        .filter(move |_| !cropped)
        .filter_map(move |turn| line.turned(img, turn));
    beside.chain(turned)
}

/// How alike the light beside the line of a read of `symbology` that carries
/// `raw` must be to its own ([`ScanLine::mean_beside`]) for the read to be
/// kept where nothing reads beside it, as their correlation; `None` for a
/// kind the light is not asked about.
///
/// Not asked about: a kind whose false reads are true bars read wrong, which
/// lie beside the line as those of a true read do (an ITF cut short where
/// the line leaves its bars, a UPC/EAN symbol whose digits have twins), a
/// Telepen, a Codabar of three characters or fewer, whose few bars the grain
/// of a page draws, and a Code 128 of one: the second character of a longer
/// one can be the check character of the first (`ST…`), and a line that
/// leaves the bars of a turned symbol by their edge there reads `S` alone.
///
/// Measured on 9,000 synthetic pages at their own size, over the reads
/// nothing reads beside: 61 of the 66 true ones of more than a few
/// characters lie over 0.85, with two false ones; of the [`short`] ones, 23
/// of 26 lie over 0.9 and the grain of a page under it.
fn alike_enough(symbology: Symbology, raw: &[u8]) -> Option<f32> {
    match symbology {
        Symbology::Codabar | Symbology::Code128 if short(symbology, raw) => None,
        Symbology::Codabar | Symbology::Code39 | Symbology::Code93 | Symbology::Code128 => {
            Some(if short(symbology, raw) { 0.9 } else { 0.85 })
        }
        _ => None,
    }
}

/// Whether `hit`, a read of `img`, is collected (07-pipeline § Acceptance,
/// rule 3), after what the pass that made it was told of its second lines
/// ([`RawDetection::second_lines`]), or what they say now.
///
/// `own_size`: `img` is no reduction of the image the walk reads. There a
/// read whose light lies on beside it is kept where nothing reads beside it
/// ([`SecondLines::Alike`]). In a reduced image it waits for the full one,
/// where the same bars are read better: most whole misreads of a Code 128
/// are made on reduced images.
pub(crate) fn keeps(
    img: &LumaImage,
    hit: &RawDetection,
    own_size: bool,
    cancelled: &dyn Fn() -> bool,
    panics: &mut u8,
) -> bool {
    if !needs_second_line(hit.symbology, &hit.raw) {
        return true;
    }
    let said = match hit.second_lines {
        Some(said) => said,
        None if its_row_says_another_number(img, hit) => SecondLines::Another,
        None => ask_the_second_lines(img, hit, cancelled, panics),
    };
    if cancelled() {
        return false;
    }
    match said {
        SecondLines::Same => true,
        SecondLines::Alike => own_size,
        SecondLines::Another | SecondLines::Nothing => false,
    }
}

/// The rule above asked of the reads of one pass over one image, each
/// question once: the row loop asks it of a read to know whether to go on,
/// the walk asks it again of the reads the pass returns
/// ([`RawDetection::second_lines`]).
///
/// A pass goes on past a read it refuses, so it meets the same symbol again
/// on its other rows. Those rows are second lines themselves: a read of the
/// content of a refused one is kept when its line lies at least
/// [`SECOND_LINE_NEAR`] modules from that one's, along the same bars, and
/// refused without another question when it does not. A [`short`] content is
/// not kept on the word of another row. Its second lines are looked for again
/// on a row [`SECOND_LINE_FAR`] modules or more from those already asked,
/// [`MOST_AGAIN`] times in all: one damaged row does not speak for the whole
/// symbol.
///
/// What is asked is bounded whatever the image holds: past [`MOST_ASKED`]
/// refused contents of a symbology, its rows alone answer, and the rows of a
/// pass end at a refused read once it has refused `linear_rows::MOST_REFUSED`
/// of them.
#[cfg(feature = "engine-rxing")]
pub(crate) struct Judge<'i> {
    img: &'i LumaImage,
    asked: RefCell<Vec<Asked>>,
    /// The reads refused by the light of their row, the first of each content
    /// and bars, with the rows that were ([`MOST_LIT`]).
    unlit: RefCell<Vec<(Asked, usize)>>,
    panics: Cell<u8>,
}

/// Refused contents of one symbology a [`Judge`] looks for second lines of.
#[cfg(feature = "engine-rxing")]
const MOST_ASKED: usize = 8;

/// Rows of one content, along the same bars, whose light a [`Judge`] asks:
/// when so many said another number, the others are refused unasked. A
/// symbol two thousand rows tall, read wrong on every one, would ask the same
/// question of each.
#[cfg(feature = "engine-rxing")]
const MOST_LIT: usize = 16;

/// Rows of one [`short`] content, along the same bars, a [`Judge`] looks for
/// second lines of.
#[cfg(feature = "engine-rxing")]
const MOST_AGAIN: usize = 3;

/// A read a [`Judge`] was asked about.
#[cfg(feature = "engine-rxing")]
struct Asked {
    symbology: Symbology,
    raw: Vec<u8>,
    /// Read without a quiet zone ([`RawDetection::cropped`]).
    cropped: bool,
    line: ScanLine,
    said: SecondLines,
    /// Its second lines were looked for; past [`MOST_ASKED`] they are not.
    looked: bool,
}

#[cfg(feature = "engine-rxing")]
impl Asked {
    fn of(hit: &RawDetection, line: ScanLine, said: SecondLines, looked: bool) -> Self {
        Self {
            symbology: hit.symbology,
            raw: hit.raw.clone(),
            cropped: hit.cropped,
            line,
            said,
            looked,
        }
    }

    fn kept(&self) -> bool {
        self.said == SecondLines::Same
    }

    /// Whether it reads the content of `hit`, and the way `hit` does: a row
    /// that leaves the bars by their side is no word for one that finds a
    /// quiet zone, nor the other way round.
    fn of_the_content_of(&self, hit: &RawDetection) -> bool {
        self.symbology == hit.symbology && self.raw == hit.raw && self.cropped == hit.cropped
    }

    /// Whether `other` reads the same content along the same bars.
    fn is_one_with(&self, other: &Self) -> bool {
        self.symbology == other.symbology
            && self.raw == other.raw
            && self.line.crosses_the_bars_of(&other.line)
    }
}

#[cfg(feature = "engine-rxing")]
impl<'i> Judge<'i> {
    pub(crate) fn of(img: &'i LumaImage) -> Self {
        Self {
            img,
            asked: RefCell::new(Vec::new()),
            unlit: RefCell::new(Vec::new()),
            panics: Cell::new(0),
        }
    }

    /// What the rule says of `hit`, a read of the image: it keeps
    /// [`SecondLines::Same`] alone, and leaves [`SecondLines::Alike`] for the
    /// walk to keep at the image's own size ([`keeps`]).
    pub(crate) fn says(&self, hit: &RawDetection) -> SecondLines {
        if !needs_second_line(hit.symbology, &hit.raw) {
            return SecondLines::Same;
        }
        let Some(line) = ScanLine::of(hit) else {
            return SecondLines::Nothing;
        };
        if let Some(said) = self.answered(hit, &line) {
            return said;
        }
        if self.its_light_refuses(hit, line) {
            return SecondLines::Another;
        }
        self.its_lines_say(hit, line)
    }

    /// What the second lines of `hit`, read along `line`, say: those of the
    /// image, or the rows refused along the same bars.
    fn its_lines_say(&self, hit: &RawDetection, line: ScanLine) -> SecondLines {
        let short = short(hit.symbology, &hit.raw);
        let refused = self.refused_along(hit, &line);
        let looks = if refused.is_empty() {
            self.refused(hit.symbology) < MOST_ASKED
        } else if short {
            let again = refused.len() < MOST_AGAIN
                && refused
                    .iter()
                    .all(|(modules, looked)| *looked && *modules >= SECOND_LINE_FAR);
            if !again {
                return SecondLines::Nothing;
            }
            true
        } else {
            // held to the first refused, near which a row says nothing new
            if refused[0].0 < SECOND_LINE_NEAR {
                return SecondLines::Nothing;
            }
            self.remember(hit, line, SecondLines::Same, false);
            return SecondLines::Same;
        };
        let said = if looks {
            let mut panics = self.panics.get();
            let said = ask_the_second_lines(self.img, hit, &|| false, &mut panics);
            self.panics.set(panics);
            said
        } else {
            SecondLines::Nothing
        };
        self.remember(hit, line, said, looks);
        said
    }

    /// Whether the light of `line`, the row that read `hit`, says another
    /// number, or that of [`MOST_LIT`] rows before it did.
    fn its_light_refuses(&self, hit: &RawDetection, line: ScanLine) -> bool {
        if !has_a_light_to_ask(hit.symbology) {
            return false;
        }
        let mut unlit = self.unlit.borrow_mut();
        let before = unlit.iter_mut().find(|(first, _)| {
            first.of_the_content_of(hit) && first.line.crosses_the_bars_of(&line)
        });
        if before.as_ref().is_some_and(|(_, rows)| *rows >= MOST_LIT) {
            return true;
        }
        if !its_row_says_another_number(self.img, hit) {
            return false;
        }
        if let Some((_, rows)) = before {
            *rows += 1;
        } else {
            let first = Asked::of(hit, line, SecondLines::Another, false);
            unlit.push((first, 1));
        }
        true
    }

    /// Refused contents of `symbology`, counted up to [`MOST_ASKED`]; a short
    /// one asked again is one.
    fn refused(&self, symbology: Symbology) -> usize {
        let asked = self.asked.borrow();
        let mut contents: Vec<&Asked> = Vec::with_capacity(MOST_ASKED);
        for refused in asked.iter().filter(|asked| !asked.kept()) {
            if contents.len() == MOST_ASKED {
                break;
            }
            let again = contents.iter().any(|first| first.is_one_with(refused));
            if refused.symbology == symbology && !again {
                contents.push(refused);
            }
        }
        contents.len()
    }

    fn remember(&self, hit: &RawDetection, line: ScanLine, said: SecondLines, looked: bool) {
        let asked = Asked::of(hit, line, said, looked);
        self.asked.borrow_mut().push(asked);
    }

    /// What was said of `hit`, read along `line`: [`SecondLines::Same`] when
    /// it was of a line that crosses the same bars, since two lines agree
    /// there, whichever of them read it first.
    fn answered(&self, hit: &RawDetection, line: &ScanLine) -> Option<SecondLines> {
        let asked = self.asked.borrow();
        let kept = |asked: &Asked| {
            asked.kept() && asked.of_the_content_of(hit) && asked.line.crosses_the_bars_of(line)
        };
        if asked.iter().any(kept) {
            return Some(SecondLines::Same);
        }
        let same = |asked: &&Asked| asked.of_the_content_of(hit) && asked.line == *line;
        asked.iter().find(same).map(|asked| asked.said)
    }

    /// The lines refused that read the content of `hit` along the bars `line`
    /// crosses, the first one first: how many modules each lies from it, and
    /// whether its second lines were looked for. One of the other view of the
    /// image nearer than a second line lies is not one of them: it was asked
    /// on that view, and says nothing of this one.
    fn refused_along(&self, hit: &RawDetection, line: &ScanLine) -> Vec<(f32, bool)> {
        self.asked
            .borrow()
            .iter()
            .filter(|asked| !asked.kept() && asked.of_the_content_of(hit))
            .filter(|asked| asked.line.crosses_the_bars_of(line))
            .filter(|asked| {
                asked.line.inverted == line.inverted
                    || asked.line.modules_to(line) >= SECOND_LINE_NEAR
            })
            .map(|asked| (asked.line.modules_to(line), asked.looked))
            .collect()
    }

    /// `hit` with what the pass was told of it, for the walk.
    pub(crate) fn sealed(&self, mut hit: RawDetection) -> RawDetection {
        hit.second_lines = ScanLine::of(&hit).and_then(|line| self.answered(&hit, &line));
        hit
    }

    /// Decoder panics caught on the second lines.
    pub(crate) fn panics(&self) -> u8 {
        self.panics.get()
    }
}

/// Whether the light of the row that reads a `symbology` is asked which
/// number it says ([`its_row_says_another_number`]).
fn has_a_light_to_ask(symbology: Symbology) -> bool {
    matches!(
        symbology,
        Symbology::Ean13 | Symbology::UpcA | Symbology::Ean8 | Symbology::UpcE
    )
}

/// Whether the light of the row that read `hit`, an EAN-13, a UPC-A, an
/// EAN-8 or a UPC-E, says another number than the one read, or none.
fn its_row_says_another_number(img: &LumaImage, hit: &RawDetection) -> bool {
    if !has_a_light_to_ask(hit.symbology) {
        return false;
    }
    ScanLine::of(hit).is_some_and(|line| {
        let mut pixels = line.pixels(img);
        let (mut start, mut end) = (line.first, line.last);
        if line.backward {
            pixels.reverse();
            #[expect(
                clippy::cast_precision_loss,
                reason = "a side of the engine-capped image"
            )]
            let length = pixels.len() as f32;
            (start, end) = (length - line.last, length - line.first);
        }
        let most = light::most_unexplained(hit.symbology, hit.cropped);
        light::says_another_number(hit.symbology, &hit.raw, &pixels, (start, end), most)
    })
}

/// What the second lines of `hit` read, in its symbology alone and the way it
/// was read, light bars on a dark ground as light bars; asked in their order,
/// until one reads its bytes. The bars of a linear symbol are many modules
/// tall, so every line across them reads the same digits; digits read out of
/// the modules of a matrix symbol hold on one line, or on two that cross the
/// same modules. When none reads anything and the bars are small
/// ([`SMALL_MODULE`]), the mean of each band's rows is asked, which shows
/// what noise and the grid of the pixels hide on every one of them
/// ([`ScanLine::mean_beside`]).
///
/// The scan line is the read's first two points: those of a five-digit
/// add-on, when rxing reads one after the symbol, follow them on the same
/// line; for a Codabar or a Telepen, whose points are not published, the
/// line the row reader measured ([`RawDetection::line`]). A read with fewer
/// points, or whose line is no row and no column of the image, has no second
/// line: nothing is read. Each line is cut out of `img` when its turn comes,
/// and none once `cancelled` answers yes. Decoder panics caught on the lines
/// are added to `panics`.
pub(crate) fn ask_the_second_lines(
    img: &LumaImage,
    hit: &RawDetection,
    cancelled: &dyn Fn() -> bool,
    panics: &mut u8,
) -> SecondLines {
    let Some(line) = ScanLine::of(hit) else {
        return SecondLines::Nothing;
    };
    let mut ask = |rows: &LumaImage| super::rows_read(rows, hit, line.backward, panics);
    let mut said = SecondLines::Nothing;
    for second in second_lines(line, img, hit.cropped) {
        if cancelled() {
            return SecondLines::Nothing;
        }
        // the lines of a column lie as rows
        let second = if line.row {
            second
        } else {
            transposed(&second)
        };
        match ask(&second) {
            SecondLines::Same => return SecondLines::Same,
            SecondLines::Another => said = SecondLines::Another,
            SecondLines::Alike | SecondLines::Nothing => {}
        }
    }
    if said == SecondLines::Another || line.module >= SMALL_MODULE {
        return said;
    }
    let enough = alike_enough(hit.symbology, &hit.raw);
    for after in [true, false] {
        let Some((alike, mean)) = line.mean_beside(img, after) else {
            continue;
        };
        match ask(&mean) {
            SecondLines::Same => return SecondLines::Same,
            SecondLines::Another => return SecondLines::Another,
            SecondLines::Alike | SecondLines::Nothing => {
                if enough.is_some_and(|enough| alike >= enough) {
                    said = SecondLines::Alike;
                }
            }
        }
    }
    said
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
    /// The first point of the read lies after the second along the line: a
    /// symbol upside down, read from the other end of the row.
    backward: bool,
    /// The line read light bars on a dark ground, on the inverted view of the
    /// image ([`RawDetection::inverted`]).
    inverted: bool,
}

impl ScanLine {
    /// The line that read `hit`: its first two points, or the line the row
    /// loop measured where the report states no place. `None` for a read
    /// with neither, or of a symbology with no such line ([`bars`]).
    fn of(hit: &RawDetection) -> Option<Self> {
        let points = match &hit.line {
            Some(line) => &line[..],
            None => hit.footprint.points.as_slice(),
        };
        let [a, b, ..] = points else {
            return None;
        };
        let line = Self::through(*a, *b, bars(hit.symbology, &hit.raw)?)?;
        Some(Self {
            inverted: hit.inverted,
            ..line
        })
    }

    /// Modules of this read from this line to `other`, across them.
    #[cfg(feature = "engine-rxing")]
    fn modules_to(&self, other: &Self) -> f32 {
        (self.line - other.line).abs() / self.module
    }

    /// Whether `other`, a line that read the same content, can cross the
    /// bars this one does: the same way, its ends no further along than a
    /// symbol turned by [`MOST_TURN`] slides them, and a module more.
    #[cfg(feature = "engine-rxing")]
    fn crosses_the_bars_of(&self, other: &Self) -> bool {
        let slide = (self.line - other.line).abs() * MOST_TURN + 2.0 * self.module;
        self.row == other.row
            && (self.first - other.first).abs() <= slide
            && (self.last - other.last).abs() <= slide
    }

    /// The line through `a` and `b`, the points of a read of a symbol with
    /// these `bars`, when it is a row or a column of the image: rxing's
    /// linear readers read the rows of an image and of its quarter turn, and
    /// nothing else. Dark bars on a light ground.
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
            backward: if row { a.x > b.x } else { a.y > b.y },
            inverted: false,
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
        let (from, to) = self.band(across, after);
        (start < end && from < to).then(|| {
            if self.row {
                cropped(img, (start, from), (end, to))
            } else {
                cropped(img, (from, start), (to, end))
            }
        })
    }

    /// The first and last lines of the band [`ScanLine::beside`] cuts, the
    /// latter excluded, in an image of `across` lines.
    fn band(&self, across: u32, after: bool) -> (u32, u32) {
        let near = (SECOND_LINE_NEAR * self.module).ceil();
        let far = (SECOND_LINE_FAR * self.module).ceil();
        let (from, to) = if after {
            (self.line + near, self.line + far)
        } else {
            (self.line - far + 1.0, self.line - near + 1.0)
        };
        (within(from, across), within(to, across))
    }

    /// The mean of the lines of one of the bands beside this one
    /// ([`ScanLine::beside`]), as a row, laid with the turn that makes it the
    /// most alike to this line's own light; and how alike, as their
    /// correlation from [`ALIKE_QUIET`] modules before the first point to as
    /// many past the second. The mean shows bars where no single line of the
    /// band does, and the grain of a page fades from it. `None` when the
    /// image holds fewer than two lines of the band.
    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "pixel positions clamped to the engine-capped image"
    )]
    fn mean_beside(&self, img: &LumaImage, after: bool) -> Option<(f32, LumaImage)> {
        let (start, end, across) = self.extent(img);
        let (from, to) = self.band(across, after);
        if start >= end || to < from + 2 {
            return None;
        }
        let stride = img.width() as usize;
        let pixel = |along: usize, line: u32| {
            let line = line as usize;
            f32::from(if self.row {
                img.data()[line * stride + along]
            } else {
                img.data()[along * stride + line]
            })
        };
        let limit = if self.row { img.width() } else { img.height() };
        let quiet = ALIKE_QUIET * self.module;
        let held = |x: f32| within(x, limit).clamp(start, end);
        let (first, last) = (held(self.first - quiet), held(self.last + quiet));
        let line = within(self.line, across - 1);
        let own: Vec<f32> = (first..last).map(|x| pixel(x as usize, line)).collect();
        (-SLANTS..=SLANTS)
            .map(|slant| {
                let slant = slant as f32 * SLANT;
                let mut mean = vec![0.0f32; (end - start) as usize];
                for y in from..to {
                    let shift = slant * (y as f32 - self.line);
                    for (x, sum) in (start..end).zip(&mut mean) {
                        let at = (x as f32 + shift).clamp(0.0, (limit - 1) as f32);
                        let (whole, share) = (at as usize, at.fract());
                        let next = (whole + 1).min(limit as usize - 1);
                        *sum += pixel(whole, y) * (1.0 - share) + pixel(next, y) * share;
                    }
                }
                let beside = &mean[(first - start) as usize..(last - start) as usize];
                (correlation(&own, beside), mean)
            })
            .max_by(|(a, _), (b, _)| a.total_cmp(b))
            .map(|(alike, mean)| {
                let lines = (to - from) as f32;
                let mean = mean.iter().map(|sum| (sum / lines).round() as u8).collect();
                (alike, LumaImage::new(mean, end - start, 1))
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

/// The correlation of `a` and `b`; 0 when one of them does not vary.
fn correlation(a: &[f32], b: &[f32]) -> f32 {
    #[expect(
        clippy::cast_precision_loss,
        reason = "a side of the engine-capped image"
    )]
    let mean = |v: &[f32]| v.iter().sum::<f32>() / v.len().max(1) as f32;
    let (of_a, of_b) = (mean(a), mean(b));
    let (mut aa, mut bb, mut ab) = (0.0f32, 0.0f32, 0.0f32);
    for (a, b) in a.iter().zip(b) {
        let (a, b) = (a - of_a, b - of_b);
        aa += a * a;
        bb += b * b;
        ab += a * b;
    }
    if aa * bb > 0.0 {
        ab / (aa * bb).sqrt()
    } else {
        0.0
    }
}

/// `img` with its columns as rows.
fn transposed(img: &LumaImage) -> LumaImage {
    let (width, height) = (img.width() as usize, img.height() as usize);
    let data = (0..width)
        .flat_map(|x| img.data().iter().skip(x).step_by(width).copied())
        .collect::<Vec<_>>();
    debug_assert_eq!(data.len(), width * height);
    LumaImage::new(data, img.height(), img.width())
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

#[cfg(all(test, feature = "engine-rxing"))]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::engine::{FormatFilter, decode_filtered};

    /// The EAN-13 symbol `4006381333931`.
    const EAN13_MODULES: &str = "10100011010100111010111101111010001001011001101010100001010000101000010111010010000101100110101";

    /// A plane `height` rows tall holding [`EAN13_MODULES`] on the rows
    /// `bars`, 4 px a module, each row moved `turn` pixels from the last.
    fn plane(height: u32, bars: std::ops::Range<u32>, turn: f64) -> LumaImage {
        let width = 95 * 4 + 200;
        let data = (0..height)
            .flat_map(|y| (0..width).map(move |x| (x, y)))
            .map(|(x, y)| {
                let at = (f64::from(x) + 0.5 - 100.0 - turn * f64::from(y)) / 4.0;
                let bar = (0..95u32).zip(EAN13_MODULES.bytes()).any(|(i, module)| {
                    module == b'1' && (f64::from(i)..f64::from(i + 1)).contains(&at)
                });
                if bar && bars.contains(&y) { 0 } else { 255 }
            })
            .collect();
        LumaImage::new(data, width, height)
    }

    /// The one read of `plane`.
    fn read(plane: &LumaImage) -> RawDetection {
        let reads = decode_filtered(plane, FormatFilter::Only(Symbology::Ean13)).detections;
        assert_eq!(reads.len(), 1);
        assert_eq!(reads[0].raw, b"4006381333931");
        reads.into_iter().next().expect("one read")
    }

    impl Judge<'_> {
        /// Whether the pass keeps `hit` as it runs.
        fn keeps(&self, hit: &RawDetection) -> bool {
            self.says(hit) == SecondLines::Same
        }
    }

    /// `hit` as the row `rows` further down reads it.
    fn moved(hit: &RawDetection, rows: f32) -> RawDetection {
        let mut hit = hit.clone();
        for point in &mut hit.footprint.points {
            point.y += rows;
        }
        hit
    }

    #[test]
    fn a_line_that_was_kept_answers_for_the_lines_of_its_bars() {
        let plane = plane(100, 20..80, 0.0);
        let hit = read(&plane);
        let judge = Judge::of(&plane);
        assert!(judge.keeps(&hit));
        assert_eq!(judge.asked.borrow().len(), 1);
        // the last row of the bars, whose own bands hold too little, is not
        // asked again
        let last = moved(&hit, 29.0);
        assert!(judge.keeps(&last));
        assert_eq!(judge.asked.borrow().len(), 1);
        assert_eq!(judge.sealed(last).second_lines, Some(SecondLines::Same));
        // a line of the same digits elsewhere is another symbol's
        let mut elsewhere = hit.clone();
        for point in &mut elsewhere.footprint.points {
            point.x += 40.0;
        }
        assert_eq!(judge.sealed(elsewhere).second_lines, None);
    }

    #[test]
    fn two_rows_read_beside_each_other_agree_only_from_three_modules_apart() {
        // one row of bars: nothing reads beside it
        let plane = plane(100, 50..51, 0.0);
        let hit = read(&plane);
        let judge = Judge::of(&plane);
        assert!(!judge.keeps(&hit));
        // 4 px a module: eleven rows further is under three modules, and the
        // line the rows are held to is the first refused
        for rows in [4.0, 8.0, 11.0] {
            assert!(!judge.keeps(&moved(&hit, rows)), "{rows} rows");
        }
        assert!(judge.keeps(&moved(&hit, 13.0)));
        // from then on two lines agree there, the first among them
        assert!(judge.keeps(&hit));
    }

    #[test]
    fn a_read_without_a_quiet_zone_is_held_to_lines_read_as_it_was() {
        // one row of bars, and thirteen rows further one that was read with
        // light added, or the other way round: neither answers for the other
        let plane = plane(100, 50..51, 0.0);
        let hit = read(&plane);
        let mut cropped = moved(&hit, 13.0);
        cropped.cropped = true;
        for (first, second) in [(&hit, &cropped), (&cropped, &hit)] {
            let judge = Judge::of(&plane);
            assert!(!judge.keeps(first));
            assert!(!judge.keeps(second));
        }
        let judge = Judge::of(&plane);
        assert!(!judge.keeps(&cropped));
        assert!(judge.keeps(&moved(&cropped, -13.0)));
        // the turned line crosses other rows by their side: two bands remain
        let line = ScanLine::of(&hit).expect("a row");
        assert_eq!(second_lines(line, &plane, false).count(), 4);
        assert_eq!(second_lines(line, &plane, true).count(), 2);
    }

    #[test]
    fn a_short_content_is_never_kept_on_the_word_of_another_row() {
        let plane = plane(100, 50..51, 0.0);
        let mut hit = read(&plane);
        hit.symbology = Symbology::Codabar;
        hit.raw = b"127".to_vec();
        hit.line = Some([Point { x: 100.0, y: 50.0 }, Point { x: 340.0, y: 50.0 }]);
        let further = |hit: &RawDetection| {
            let mut hit = hit.clone();
            hit.line = hit.line.map(|line| line.map(|p| Point { x: p.x, y: 80.0 }));
            hit
        };
        let judge = Judge::of(&plane);
        assert!(!judge.keeps(&hit));
        assert!(!judge.keeps(&further(&hit)));
        // one more character, and the two rows agree
        hit.raw = b"1274".to_vec();
        assert!(!judge.keeps(&hit));
        assert!(judge.keeps(&further(&hit)));
    }

    #[test]
    fn a_damaged_row_does_not_speak_for_the_rest_of_a_short_code() {
        // `*AB*` in Code 39, 4 px a module, on the rows 20 to 110, but for a
        // band of dirt around the row that is read first
        const BARS: &str = "100101101101011010100101101011010010110100101101101";
        let picture = |dirt: std::ops::Range<u32>| {
            let width = u32::try_from(BARS.len()).unwrap() * 4 + 160;
            let data = (0..130u32)
                .flat_map(|y| (0..width).map(move |x| (x, y)))
                .map(|(x, y)| {
                    let module = x.checked_sub(80).map(|inside| (inside / 4) as usize);
                    let bar = module.and_then(|i| BARS.as_bytes().get(i)) == Some(&b'1');
                    let read = y == 65 || (20..110).contains(&y) && !dirt.contains(&y);
                    if bar && read { 0 } else { 255 }
                })
                .collect();
            LumaImage::new(data, width, 130)
        };
        let read = |img: &LumaImage| {
            let filter = FormatFilter::Only(Symbology::Code39);
            let mut reads = decode_filtered(img, filter).detections;
            reads.retain(|hit| keeps(img, hit, true, &|| false, &mut 0));
            reads
        };
        let clean = read(&picture(0..0));
        assert_eq!(clean.len(), 1);
        let content = clean[0].raw.clone();
        assert!(short(Symbology::Code39, &content), "{content:?}");
        // nothing reads from 3 to 8 modules beside the middle row; the rows
        // past the dirt hold all their bars
        let damaged = read(&picture(40..91));
        assert_eq!(damaged.len(), 1);
        assert_eq!(damaged[0].raw, content);
    }

    #[test]
    fn a_short_content_is_asked_three_times_on_rows_far_from_each_other() {
        let plane = plane(400, 50..51, 0.0);
        let mut hit = read(&plane);
        hit.symbology = Symbology::Codabar;
        hit.raw = b"127".to_vec();
        let at = |row: f32| {
            let mut hit = hit.clone();
            hit.line = Some([Point { x: 100.0, y: row }, Point { x: 240.0, y: row }]);
            hit
        };
        let module = ScanLine::of(&at(50.0)).unwrap().module;
        let judge = Judge::of(&plane);
        // the rows of the bands already asked are not asked again
        let rows = [50.0, 50.0 + 7.5 * module, 50.0 + 8.5 * module];
        for (row, asked) in rows.into_iter().zip([1, 1, 2]) {
            assert!(!judge.keeps(&at(row)));
            assert_eq!(judge.asked.borrow().len(), asked, "row {row}");
        }
        for (row, asked) in [(50.0 + 17.0 * module, 3), (50.0 + 25.5 * module, 3)] {
            assert!(!judge.keeps(&at(row)));
            assert_eq!(judge.asked.borrow().len(), asked, "row {row}");
        }
        // one content, whatever the rows
        assert_eq!(judge.refused(Symbology::Codabar), 1);
    }

    #[test]
    fn a_short_content_past_the_eighth_is_not_asked_on_another_row() {
        let plane = plane(400, 50..51, 0.0);
        let mut hit = read(&plane);
        hit.symbology = Symbology::Codabar;
        let at = |raw: &str, row: f32| {
            let mut hit = hit.clone();
            hit.raw = raw.as_bytes().to_vec();
            hit.line = Some([Point { x: 100.0, y: row }, Point { x: 240.0, y: row }]);
            hit
        };
        let judge = Judge::of(&plane);
        for other in 0..=MOST_ASKED {
            assert!(!judge.keeps(&at(&format!("12{other}"), 50.0)));
        }
        let looked = |judge: &Judge| judge.asked.borrow().iter().filter(|a| a.looked).count();
        assert_eq!(looked(&judge), MOST_ASKED);
        // the last one was never asked: nor is it on a row far from the first
        assert!(!judge.keeps(&at("128", 250.0)));
        assert_eq!(looked(&judge), MOST_ASKED);
        assert!(!judge.keeps(&at("120", 250.0)));
        assert_eq!(looked(&judge), MOST_ASKED + 1);
    }

    #[test]
    fn past_sixteen_rows_the_light_of_one_number_is_not_asked_again() {
        let plane = plane(100, 20..80, 0.0);
        let hit = read(&plane);
        // another number with a right check digit, on every row of the bars
        let mut wrong = hit.clone();
        wrong.raw = b"4006381333900".to_vec();
        let judge = Judge::of(&plane);
        for rows in 0..29u8 {
            assert!(!judge.keeps(&moved(&wrong, f32::from(rows))), "row {rows}");
        }
        let refused: Vec<usize> = judge.unlit.borrow().iter().map(|(_, rows)| *rows).collect();
        assert_eq!(refused, [MOST_LIT]);
        // the number drawn there is another content
        assert!(judge.keeps(&hit));
    }

    #[test]
    fn past_eight_refused_contents_no_second_line_is_looked_for() {
        let plane = plane(100, 20..80, 0.0);
        let hit = read(&plane);
        let judge = Judge::of(&plane);
        for other in 0..MOST_ASKED {
            // no number of the symbology: the light of the row says nothing
            let mut wrong = hit.clone();
            wrong.raw = format!("4006{other}").into_bytes();
            assert!(!judge.keeps(&wrong));
        }
        assert_eq!(judge.refused(Symbology::Ean13), MOST_ASKED);
        // the read its bands would keep
        assert!(!judge.keeps(&hit));
        assert_eq!(
            judge.sealed(hit.clone()).second_lines,
            Some(SecondLines::Nothing)
        );
        // the rows alone answer from here
        assert!(judge.keeps(&moved(&hit, 20.0)));
    }

    #[test]
    fn the_mean_beside_a_line_is_laid_with_the_turn_of_the_bars() {
        for turn in [0.0, 0.12, -0.2] {
            let plane = plane(100, 0..100, turn);
            let line = ScanLine::of(&read(&plane)).expect("a line");
            for after in [true, false] {
                let (alike, mean) = line.mean_beside(&plane, after).expect("a band");
                assert!(alike > 0.98, "turned {turn}: {alike}");
                assert_eq!(mean.height(), 1);
            }
        }
        // bars on one side of the line alone
        let plane = plane(100, 50..100, 0.0);
        let line = ScanLine::through(
            Point { x: 106.0, y: 50.0 },
            Point { x: 474.0, y: 50.0 },
            EAN13,
        )
        .expect("a row");
        let below = line.mean_beside(&plane, true).expect("a band");
        let above = line.mean_beside(&plane, false).expect("a band");
        assert!(below.0 > 0.99);
        assert_eq!(above.0, 0.0, "a band of one light is like nothing");
        // no band left in the image
        let edge = ScanLine { line: 99.0, ..line };
        assert!(edge.mean_beside(&plane, true).is_none());
    }

    #[test]
    fn the_light_beside_a_line_is_asked_about_some_kinds_alone() {
        let asked = |symbology, raw: &[u8]| alike_enough(symbology, raw);
        assert_eq!(asked(Symbology::Code128, b"AB12"), Some(0.85));
        assert_eq!(asked(Symbology::Codabar, b"1234"), Some(0.85));
        // few bars are more often alike by chance
        assert_eq!(asked(Symbology::Code39, b"AB12"), Some(0.9));
        assert_eq!(asked(Symbology::Code93, b"A"), Some(0.9));
        // and one character can be the start of a longer code
        assert_eq!(asked(Symbology::Code128, b"A"), None);
        assert_eq!(asked(Symbology::Codabar, b"123"), None);
        for symbology in [
            Symbology::Itf,
            Symbology::Ean13,
            Symbology::UpcA,
            Symbology::Ean8,
            Symbology::UpcE,
            Symbology::Telepen,
        ] {
            assert_eq!(asked(symbology, b"12345678"), None, "{symbology:?}");
        }
    }

    #[test]
    fn a_read_nothing_reads_beside_is_kept_by_its_light_at_the_images_own_size() {
        let plane = plane(100, 20..80, 0.0);
        let mut hit = read(&plane);
        let kept = |hit: &RawDetection, own_size| keeps(&plane, hit, own_size, &|| false, &mut 0);
        hit.second_lines = Some(SecondLines::Alike);
        assert!(kept(&hit, true));
        assert!(!kept(&hit, false));
        assert!(!keeps(&plane, &hit, true, &|| true, &mut 0));
        for said in [SecondLines::Another, SecondLines::Nothing] {
            hit.second_lines = Some(said);
            assert!(!kept(&hit, true), "{said:?}");
        }
        // not asked by the pass: asked here
        hit.second_lines = None;
        assert!(kept(&hit, false));
    }
}
