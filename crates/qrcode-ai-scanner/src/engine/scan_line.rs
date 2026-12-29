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
/// are made on reduced images. `laid`: it was laid along bars that were looked for
/// on a slant.
pub(crate) fn keeps(
    img: &LumaImage,
    hit: &RawDetection,
    (own_size, laid): (bool, bool),
    cancelled: &dyn Fn() -> bool,
    panics: &mut u8,
) -> bool {
    if !needs_second_line(hit.symbology, &hit.raw) {
        return true;
    }
    let said = match hit.second_lines {
        Some(said) => said,
        None if its_row_refuses(img, hit, laid) => SecondLines::Another,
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
    /// The image is laid along bars that were looked for on a slant.
    laid: bool,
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
    /// read without a quiet zone is no word for one that finds one, nor the
    /// other way round.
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
            laid: false,
        }
    }

    /// The same for an image laid along its bars: a read explains the light of its
    /// row, or is refused.
    pub(crate) fn of_laid_bars(mut self) -> Self {
        self.laid = true;
        self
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
        if !its_row_refuses(self.img, hit, self.laid) {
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
/// number, or which characters, it says ([`its_row_says_another_number`]).
fn has_a_light_to_ask(symbology: Symbology) -> bool {
    matches!(
        symbology,
        Symbology::Ean13 | Symbology::UpcA | Symbology::Ean8 | Symbology::UpcE | Symbology::Code128
    )
}

/// Whether the row that read `hit` says that no such symbol lies there: its
/// light gives another number or none, or its bars are a part of a longer one.
/// `laid`: the image was laid along bars that were looked for on a slant.
fn its_row_refuses(img: &LumaImage, hit: &RawDetection, laid: bool) -> bool {
    match ends_of(img, hit) {
        Ends::AmongBars => true,
        ends => {
            let setting = if laid {
                light::Setting::Laid
            } else if hit.cropped || ends == Ends::Bare {
                light::Setting::Bare
            } else {
                light::Setting::Quiet
            };
            its_row_says_another_number(img, hit, Some(setting))
        }
    }
}

/// Whether the light of `plane` says another number along the row that read
/// `hit` in `img`, a copy of it as large: cut in black and white, or stretched,
/// a copy says again the number that its light refused, and has lost the light
/// that told. Whether a symbol lies there is not asked: the copy may be the
/// one that shows it, as a color does. Nor is a UPC-E: a wrong one asks for the
/// look at another size that gives the right one. A Code 128 is not asked again.
pub(crate) fn its_plane_says_another_number(
    plane: &LumaImage,
    img: &LumaImage,
    hit: &RawDetection,
) -> bool {
    let size = |img: &LumaImage| (img.width(), img.height());
    !matches!(hit.symbology, Symbology::UpcE | Symbology::Code128)
        && !std::ptr::eq(plane, img)
        && size(plane) == size(img)
        && its_row_says_another_number(plane, hit, None)
}

/// The light, in modules, that ends a symbol of the UPC/EAN family: a module
/// less than its narrowest quiet zone, for bars printed or photographed wide.
/// Its spaces are four modules wide at most.
const QUIET: f32 = 6.0;

/// The most modules that bars turned by [`MOST_TURN`] slide along a row from
/// the one [`SECOND_LINE_NEAR`] modules beside it.
const SLIDE: f32 = MOST_TURN * SECOND_LINE_NEAR;

/// What lies past an end of a symbol along its row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Past {
    /// Light as wide as a quiet zone ([`QUIET`]).
    Quiet,
    /// Less light than that, then the edge of the image.
    Edge,
    /// Other bars nearer than that, and light as wide further along.
    Bars,
    /// Other bars nearer than that, and none so wide up to the edge.
    BarsToTheEdge,
}

impl Past {
    /// What `pixels`, from the end of the symbol outward, show: `is_bar` for a
    /// dark one, `module` pixels a module.
    fn of(pixels: impl Iterator<Item = bool>, module: f32) -> Self {
        let (mut light, mut bars) = (0.0f32, false);
        // what is left of the symbol's own last bar comes first
        for is_bar in pixels.skip_while(|is_bar| *is_bar) {
            if is_bar {
                (light, bars) = (0.0, true);
                continue;
            }
            light += 1.0;
            if light >= QUIET * module {
                return if bars { Self::Bars } else { Self::Quiet };
            }
        }
        if bars {
            Self::BarsToTheEdge
        } else {
            Self::Edge
        }
    }
}

/// What the two ends of an EAN-8 or of a UPC-E say of it ([`ends_of`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ends {
    /// A quiet zone lies past each; so say all the others, which are not asked.
    Quiet,
    /// A quiet zone lies past one at most, and nothing shows a longer symbol:
    /// its bars alone say that it lies there, as for a read made without a
    /// quiet zone, and its light is asked as much ([`light::most_unexplained`]).
    Bare,
    /// They lie among the bars of a longer symbol.
    AmongBars,
}

/// What `hit`, an EAN-8 or a UPC-E, has past its ends along its row: whether
/// it was read out of the bars of a longer symbol.
///
/// The readers ask for three modules of light past a guard, and the spaces of
/// a UPC-A are up to four wide: eight of its digits can lie between two such
/// spaces and have a right check digit. The UPC-A is found first where it is
/// whole. Where the edge of the picture cuts it, its other bars go on from the
/// eight digits to that edge, or the digits have a quiet zone at neither end
/// and bars at one. An end that comes near the edge, or near bars that a quiet
/// zone parts from it, refuses nothing by itself.
///
/// When one end alone has a quiet zone, it must hold beside the row too: a row
/// that runs off the ends of the bars finds one past the last bar it crosses,
/// and the row [`SECOND_LINE_NEAR`] modules nearer to their middle crosses the
/// next one, four modules of light away at most. A symbol turned by
/// [`MOST_TURN`] slides its bars by [`SLIDE`] from one to the other.
///
/// Whatever its ends say, a UPC-E of number system 1 is followed further
/// ([`goes_on_beside`]).
fn ends_of(img: &LumaImage, hit: &RawDetection) -> Ends {
    if !matches!(hit.symbology, Symbology::Ean8 | Symbology::UpcE) {
        return Ends::Quiet;
    }
    ScanLine::of(hit).map_or(Ends::Quiet, |line| {
        let pixels = line.pixels(img);
        // from the middle of a guard to the end of its last bar
        let (start, end) = (
            1.5,
            if hit.symbology == Symbology::UpcE {
                3.0
            } else {
                1.5
            },
        );
        let (before, after) = if line.backward {
            (end, start)
        } else {
            (start, end)
        };
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "finite points of the image, cut to it"
        )]
        let at = |x: f32| (x.max(0.0) as usize).min(pixels.len());
        let first = at(line.first - before * line.module);
        let last = at(line.last + after * line.module).max(first);
        // the dark and the light of the symbol, whatever a speck shows
        let mut tones = pixels[first..last].to_vec();
        tones.sort_unstable();
        let tone = |tenth: usize| {
            tones
                .get(tones.len() * tenth / 10)
                .map_or(0, |t| u32::from(*t))
        };
        let middle = tone(1) + tone(9);
        let is_bar = |pixel: &u8| (2 * u32::from(*pixel) < middle) != line.inverted;
        let past = [
            Past::of(pixels[..first].iter().rev().map(is_bar), line.module),
            Past::of(pixels[last..].iter().map(is_bar), line.module),
        ];
        if goes_on_beside(img, hit, &line, end) {
            return Ends::AmongBars;
        }
        let quiet = match past {
            [Past::Quiet, Past::Quiet] => return Ends::Quiet,
            [Past::BarsToTheEdge, _] | [_, Past::BarsToTheEdge] => return Ends::AmongBars,
            [Past::Edge, Past::Edge] => return Ends::Bare,
            [Past::Quiet, _] => {
                let end = line.first - before * line.module;
                at(end - QUIET * line.module)..at(end - SLIDE * line.module)
            }
            [_, Past::Quiet] => {
                let end = line.last + after * line.module;
                at(end + SLIDE * line.module)..at(end + QUIET * line.module)
            }
            _ => return Ends::AmongBars,
        };
        let runs_off = [-SECOND_LINE_NEAR, SECOND_LINE_NEAR]
            .into_iter()
            .filter_map(|modules| line.moved(img, modules))
            .any(|beside| beside.pixels(img)[quiet.clone()].iter().any(is_bar));
        if runs_off {
            Ends::AmongBars
        } else {
            Ends::Bare
        }
    })
}

/// How far apart the rows are that follow the bars of a UPC-E away from the one
/// that read it ([`goes_on_beside`]), in modules.
const STEP: f32 = 2.0;

/// How alike the light of two rows that cross the same bars is at least, as
/// their correlation. On an image that was made smaller or in two tones it falls
/// to 0.7. That of two barcodes that share nothing stays under a half most often,
/// and the light between them ends the walk before.
const SAME_BARS: f32 = 0.6;

/// Where the bars of a UPC-E start and end along its line, whose points are the
/// middle of its start guard and that of its end pattern: `end` modules before
/// the end of its last bar.
fn bars_between((first, last): (f32, f32), module: f32, end: f32) -> (f32, f32) {
    (first - 1.5 * module, last + end * module)
}

/// Whether the bars of `hit`, a UPC-E of number system 1 read on `line`, are
/// the left half of an EAN-13: whether others stand past its last one, `end`
/// modules after the middle of its end pattern, on the rows beside.
///
/// Up to the first bar past its middle guard an EAN-13 has the bars of such a
/// UPC-E, and a row finds light there where a tag, a finger or a tear hides its
/// right half, or where the row leaves a turned label by its corner. The bars
/// are followed up and down to where they end: as long as a row has the light
/// of the one that was read, slid by [`MOST_TURN`] at most from one to the
/// next. The last bar of the UPC-E begins a digit of the right half, whose
/// second bar starts one to four modules further along: it must show at one
/// place on two rows that follow each other, which a speck does not, nor most
/// often a digit printed there.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    reason = "finite points of the image, cut to it"
)]
fn goes_on_beside(img: &LumaImage, hit: &RawDetection, line: &ScanLine, end: f32) -> bool {
    if hit.symbology != Symbology::UpcE || hit.raw.first() != Some(&b'1') {
        return false;
    }
    let dark = if line.inverted { 255 } else { 0 };
    let lit = |line: &ScanLine| -> Vec<f32> {
        let (pixels, _) = line.laid(img);
        pixels.iter().map(|pixel| f32::from(pixel ^ dark)).collect()
    };
    let (from, to) = bars_between(line.laid(img).1, line.module, end);
    let cut = |row: &[f32], from: f32, to: f32| -> Vec<f32> {
        let at = |x: f32| (x.max(0.0) as usize).min(row.len());
        row[at(from)..at(to)].to_vec()
    };
    let read = cut(&lit(line), from, to);
    let most = (MOST_TURN * STEP * line.module).ceil() as i32;
    let goes_on = |step: f32| {
        let (mut slid, mut before) = (0.0f32, None::<Vec<f32>>);
        let beside = (1..=u16::MAX).map_while(|n| line.moved(img, step * f32::from(n)));
        for row in beside {
            let row = lit(&row);
            let Some((alike, by, bars)) = (-most..=most)
                .map(|by| slid + by as f32)
                .map(|by| (by, cut(&row, from + by, to + by)))
                .filter(|(_, bars)| bars.len() == read.len())
                .map(|(by, bars)| (correlation(&read, &bars), by, bars))
                .max_by(|(a, ..), (b, ..)| a.total_cmp(b))
            else {
                return false;
            };
            if alike < SAME_BARS {
                return false;
            }
            slid = by;
            let mut tones = bars;
            tones.sort_unstable_by(f32::total_cmp);
            let middle = f32::midpoint(tones[tones.len() / 10], tones[tones.len() * 9 / 10]);
            let end = to + slid;
            let past = cut(&row, end + line.module, end + (QUIET - 0.5) * line.module);
            let other = past.iter().any(|light| *light < middle).then_some(past);
            if let (Some(before), Some(other)) = (&before, &other)
                && correlation(before, other) >= SAME_BARS
            {
                return true;
            }
            before = other;
        }
        false
    };
    goes_on(STEP) || goes_on(-STEP)
}

/// Whether the light of the row that read `hit`, an EAN-13, a UPC-A, an
/// EAN-8 or a UPC-E, says another number than the one read, or, where `setting`
/// asks for it, none. That of a Code 128: whether it says other characters.
fn its_row_says_another_number(
    img: &LumaImage,
    hit: &RawDetection,
    setting: Option<light::Setting>,
) -> bool {
    if !has_a_light_to_ask(hit.symbology) {
        return false;
    }
    ScanLine::of(hit).is_some_and(|line| {
        let (pixels, ends) = line.laid(img);
        if hit.symbology == Symbology::Code128 {
            let laid = setting == Some(light::Setting::Laid);
            return light::says_other_characters(&hit.characters, &pixels, ends, laid);
        }
        light::says_another_number(hit.symbology, &hit.raw, &pixels, ends, setting)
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

    /// The light of the line in the direction it was read, and where its two
    /// points lie along it.
    fn laid(&self, img: &LumaImage) -> (Vec<u8>, (f32, f32)) {
        let mut pixels = self.pixels(img);
        if !self.backward {
            return (pixels, (self.first, self.last));
        }
        pixels.reverse();
        #[expect(
            clippy::cast_precision_loss,
            reason = "a side of the engine-capped image"
        )]
        let length = pixels.len() as f32;
        (pixels, (length - self.last, length - self.first))
    }

    /// The line `modules` further across `img`, when the image holds it.
    fn moved(&self, img: &LumaImage, modules: f32) -> Option<Self> {
        let line = self.line + (modules * self.module).round();
        #[expect(
            clippy::cast_precision_loss,
            reason = "a side of the engine-capped image"
        )]
        let across = if self.row { img.height() } else { img.width() } as f32;
        (0.0..across)
            .contains(&line)
            .then_some(Self { line, ..*self })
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

    /// Forty rows apart, the bars slide by twenty pixels at most, and the ends
    /// of a line by two modules more, of two pixels or of four.
    #[test]
    fn two_lines_cross_the_same_bars_when_both_ends_are_near() {
        let bars = Bars {
            span: 95.0,
            reach: 0.0,
        };
        let row = |first: f32, last: f32, y: f32| {
            ScanLine::through(Point { x: first, y }, Point { x: last, y }, bars).unwrap()
        };
        for (module, y) in [(2.0, 60.0), (2.0, 140.0), (4.0, 60.0), (4.0, 140.0)] {
            let (end, most) = (100.0 + 95.0 * module, 20.0 + 2.0 * module);
            let line = row(100.0, end, 100.0);
            for (first, last, crosses) in [
                (0.0, 0.0, true),
                (most, most, true),
                (-most, -most, true),
                (most + 1.0, 0.0, false),
                (-most - 1.0, 0.0, false),
                (0.0, most + 1.0, false),
                (0.0, -most - 1.0, false),
            ] {
                let other = row(100.0 + first, end + last, y);
                let case = format!("{first} and {last}, row {y}, {module} pixels a module");
                assert_eq!(line.crosses_the_bars_of(&other), crosses, "{case}");
            }
        }
        let line = row(100.0, 290.0, 100.0);
        let column = ScanLine::through(
            Point { x: 100.0, y: 100.0 },
            Point { x: 100.0, y: 290.0 },
            bars,
        );
        assert!(!line.crosses_the_bars_of(&column.unwrap()));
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

    /// What lies past the end of a symbol, one letter a pixel: `#` for a bar.
    fn past(pixels: &str, module: f32) -> Past {
        Past::of(pixels.bytes().map(|pixel| pixel == b'#'), module)
    }

    #[test]
    fn what_lies_past_a_symbol_is_told_by_the_light_after_it() {
        for (pixels, expected) in [
            // six modules of light, whatever follows
            ("............", Past::Quiet),
            ("............##..", Past::Quiet),
            // the last bar of the symbol is not one past it
            ("##............", Past::Quiet),
            ("...........", Past::Edge),
            ("", Past::Edge),
            ("##", Past::Edge),
            ("...........##", Past::BarsToTheEdge),
            ("....##....##.", Past::BarsToTheEdge),
            // a bar starts the count again
            ("......##......", Past::BarsToTheEdge),
            ("....##............", Past::Bars),
            ("...........##............##", Past::Bars),
        ] {
            assert_eq!(past(pixels, 2.0), expected, "{pixels}");
        }
        // the light is counted in modules
        assert_eq!(past("......", 1.0), Past::Quiet);
        assert_eq!(past("......", 1.5), Past::Edge);
    }

    /// Whether the ends of `hit` say that it is a part of a longer symbol.
    fn is_a_part_of_a_longer_symbol(plane: &LumaImage, hit: &RawDetection) -> bool {
        ends_of(plane, hit) == Ends::AmongBars
    }

    /// The EAN-8 `96385074`, 4 px a module, read between `before` and `after`,
    /// one digit a module; `inverted`: light bars on a dark ground.
    fn an_ean8_between(before: &str, after: &str, inverted: bool) -> (LumaImage, RawDetection) {
        const EAN8_MODULES: &str =
            "1010001011010111101111010110111010101001110111001010001001011100101";
        let modules = [before, EAN8_MODULES, after].concat();
        let row = modules.bytes().flat_map(|module| [module; 4]);
        let row: Vec<u8> = row
            .map(|m| if (m == b'1') == inverted { 220 } else { 40 })
            .collect();
        #[expect(clippy::cast_possible_truncation, reason = "a drawn row")]
        let width = row.len() as u32;
        let plane = LumaImage::new(row.repeat(60), width, 60);
        // read where nothing else is, and moved here
        let alone = [&"0".repeat(20), EAN8_MODULES, &"0".repeat(20)].concat();
        let alone: Vec<u8> = alone
            .bytes()
            .flat_map(|module| [if module == b'1' { 40 } else { 220 }; 4])
            .collect();
        let alone = LumaImage::new(alone.repeat(60), 107 * 4, 60);
        let mut hit = decode_filtered(&alone, FormatFilter::Only(Symbology::Ean8))
            .detections
            .remove(0);
        assert_eq!(hit.raw, b"96385074");
        #[expect(clippy::cast_precision_loss, reason = "a drawn row")]
        let moved = (before.len() * 4) as f32 - 80.0;
        for point in &mut hit.footprint.points {
            point.x += moved;
        }
        hit.inverted = inverted;
        (plane, hit)
    }

    #[test]
    fn an_ean8_among_the_bars_of_a_longer_symbol_is_refused() {
        let quiet = "0".repeat(7);
        let edge = "0000";
        let bars = "000011011";
        let far = "0000110110000000";
        let [stfel, raf] = [bars, far].map(|side| side.chars().rev().collect::<String>());
        for (before, after, refused) in [
            (&*quiet, &*quiet, false),
            (&quiet, edge, false),
            (edge, edge, false),
            // bars from the symbol to the edge
            (&quiet, bars, true),
            (&stfel, &quiet, true),
            // bars, then a quiet zone, and one on the other side or not
            (&quiet, far, false),
            (&raf, &quiet, false),
            (edge, far, true),
            (&raf, edge, true),
            (&raf, far, true),
        ] {
            for inverted in [false, true] {
                let (plane, mut hit) = an_ean8_between(before, after, inverted);
                let case = format!("{before} and {after}, inverted {inverted}");
                assert_eq!(
                    is_a_part_of_a_longer_symbol(&plane, &hit),
                    refused,
                    "{case}"
                );
                // read from the end of the row to its start
                hit.footprint.points.reverse();
                assert_eq!(
                    is_a_part_of_a_longer_symbol(&plane, &hit),
                    refused,
                    "{case}"
                );
                // asked of the two short symbols alone
                hit.symbology = Symbology::Ean13;
                assert!(!is_a_part_of_a_longer_symbol(&plane, &hit));
            }
        }
    }

    /// The EAN-13 `6945807302152`, 4 px a module between two quiet zones of ten,
    /// and the UPC-E `19458076` read out of it: the rows as far from the one that
    /// was read as `whole` says yes to have all of its bars, the others those of
    /// the UPC-E alone.
    fn a_upce_out_of(whole: impl Fn(i32) -> bool) -> (LumaImage, RawDetection) {
        const EAN13_MODULES: &str = "101000101100111010111001000100100011010111011010101\
            00001011100101101100110011010011101101100101";
        const ROWS: u32 = 800;
        let row = |modules: &str| -> Vec<u8> {
            let page = format!("{:0<115}", format!("{}{modules}", "0".repeat(10)));
            let light = page.bytes().map(|m| if m == b'1' { 40 } else { 220 });
            light.flat_map(|pixel| [pixel; 4]).collect()
        };
        let (all, half) = (row(EAN13_MODULES), row(&EAN13_MODULES[..51]));
        let plane = LumaImage::new(half.repeat(ROWS as usize), 115 * 4, ROWS);
        let mut found = decode_filtered(&plane, FormatFilter::Only(Symbology::UpcE)).detections;
        let mut hit = found.remove(0);
        assert_eq!((hit.raw.as_slice(), found.len()), (&b"19458076"[..], 0));
        // these rows are all the same: as if read on the one in the middle
        for point in &mut hit.footprint.points {
            point.y = 400.0;
        }
        let rows = (0..ROWS.cast_signed()).map(|y| if whole(y - 400) { &all } else { &half });
        let data = rows.flatten().copied().collect();
        (LumaImage::new(data, 115 * 4, ROWS), hit)
    }

    #[test]
    fn the_bars_of_a_upce_go_from_its_first_guard_to_its_last_bar() {
        let (from, to) = bars_between((46.0, 232.0), 4.0, 3.0);
        assert_eq!(
            [from, to].map(f32::to_bits),
            [40.0f32, 244.0].map(f32::to_bits)
        );
    }

    /// The bars of the UPC-E `19458076` on the first row of a picture, 4 px a
    /// module. `beside` says of each row asked under it, eight pixels from one to
    /// the next: how many pixels its bars are slid, and the light of the modules
    /// past them. Its first six pixels are a speck, darker than a bar.
    fn follows(beside: impl Fn(i32) -> (i32, &'static str)) -> bool {
        const MODULES: &str = "101000101100111010111001000100100011010111011010101";
        const WIDTH: i32 = 90 * 4;
        let tone = |mark: u8| match mark {
            b'#' => 40,
            b'o' => 120,
            b'+' => 130,
            b'-' => 190,
            _ => 220,
        };
        let pixels = (0..12 * 8 * WIDTH).map(|at| {
            let (x, asked) = (at % WIDTH, (at / WIDTH + 4) / 8);
            let (slid, past) = beside(asked);
            let from_the_first = x - 40 - slid;
            if (0..6).contains(&from_the_first) {
                return 0;
            }
            let module = from_the_first.div_euclid(4);
            let Ok(module) = usize::try_from(module) else {
                return 220;
            };
            match MODULES.as_bytes().get(module) {
                Some(b'1') => 40,
                Some(_) => 220,
                None => past
                    .as_bytes()
                    .get(module - 51)
                    .map_or(220, |&mark| tone(mark)),
            }
        });
        let plane = LumaImage::new(pixels.collect(), WIDTH.unsigned_abs(), 12 * 8);
        let (_, hit) = a_upce_out_of(|_| false);
        let bars = Bars {
            span: 46.5,
            reach: 0.0,
        };
        let (first, last) = (Point { x: 46.0, y: 0.0 }, Point { x: 232.0, y: 0.0 });
        let line = ScanLine::through(first, last, bars).unwrap();
        goes_on_beside(&plane, &hit, &line, 3.0)
    }

    #[test]
    fn a_bar_past_a_upce_shows_at_one_place_on_two_rows() {
        assert!(follows(|_| (0, "....#.##")));
        assert!(!follows(|asked| (
            0,
            if asked == 3 { "....#.##" } else { "" }
        )));
        let moving = |asked| if asked % 2 == 0 { "..#" } else { "....#" };
        assert!(!follows(|asked| (0, moving(asked))));
        // further than the light around a symbol is asked, it is another's
        assert!(follows(|_| (0, ".....##")));
        assert!(!follows(|_| (0, "......##")));
        // a shadow is no bar, nor what is as light as the middle of the tones,
        // of which a speck is none
        assert!(follows(|_| (0, "..o..o..")));
        assert!(!follows(|_| (0, "...-----")));
        assert!(!follows(|_| (0, "..+..+..")));
    }

    /// The bars of a turned label are followed as far as one module slid from a
    /// row to the next, and what stands past them with them.
    #[test]
    fn the_bars_of_a_upce_are_followed_as_far_as_they_slide() {
        for (slid, followed) in [(0, true), (3, true), (4, true), (5, false), (8, false)] {
            for side in [-1, 1] {
                let past = |asked| if asked >= 6 { "....#.##" } else { "" };
                let turned = |asked| (side * slid * asked, past(asked));
                assert_eq!(follows(turned), followed, "{slid} px to the side {side}");
            }
        }
    }

    #[test]
    fn a_upce_whose_bars_go_on_beside_its_row_is_the_half_of_an_ean13() {
        // eight pixels from one row asked to the next, to an edge of the picture
        // that is 400 away
        for (from, refused) in [(1, true), (100, true), (384, true), (393, false)] {
            for side in [-1, 1] {
                let (plane, hit) = a_upce_out_of(|away| away * side >= from);
                assert_eq!(
                    is_a_part_of_a_longer_symbol(&plane, &hit),
                    refused,
                    "{from} {side}"
                );
            }
        }
        // one row is a speck, and so are two that do not follow each other
        for (rows, refused) in [(&[32][..], false), (&[32, 48], false), (&[32, 40], true)] {
            let (plane, hit) = a_upce_out_of(|away| rows.contains(&away));
            assert_eq!(
                is_a_part_of_a_longer_symbol(&plane, &hit),
                refused,
                "{rows:?}"
            );
        }
        // the rows between change: light alone, where the bars end, and then one
        // pixel in seven or in three of the bars, which leaves the light of a row
        // alike by 5/7 or by 1/3
        let (plane, hit) = a_upce_out_of(|away| away >= 40);
        assert!(is_a_part_of_a_longer_symbol(&plane, &hit));
        let between = |change: &dyn Fn(u32, u8) -> u8| {
            let width = plane.width();
            let data = plane.data().iter().zip(0u32..).map(|(pixel, i)| {
                let (x, y) = (i % width, i / width);
                if (420..440).contains(&y) && (40..244).contains(&x) {
                    change(x, *pixel)
                } else {
                    *pixel
                }
            });
            LumaImage::new(data.collect(), width, plane.height())
        };
        assert!(!is_a_part_of_a_longer_symbol(&between(&|_, _| 220), &hit));
        for (one_in, refused) in [(7, true), (3, false)] {
            let plane = between(&|x, pixel| match (x % one_in, pixel) {
                (0, 40) => 220,
                (0, _) => 40,
                _ => pixel,
            });
            assert_eq!(
                is_a_part_of_a_longer_symbol(&plane, &hit),
                refused,
                "{one_in}"
            );
        }
    }

    #[test]
    fn a_digit_printed_beside_a_upce_is_no_bar() {
        // the rows asked are 408 and 416; what stands past the last bar, which
        // ends at 244, is at one place on both or at two
        let (plane, hit) = a_upce_out_of(|_| false);
        assert!(!is_a_part_of_a_longer_symbol(&plane, &hit));
        for (second, refused) in [(249, true), (258, false)] {
            let mut data = plane.data().to_vec();
            for (rows, from) in [(404..412, 249), (412..420, second)] {
                for y in rows {
                    let row = y * plane.width() as usize;
                    data[row + from..row + from + 7].fill(40);
                }
            }
            let plane = LumaImage::new(data, plane.width(), plane.height());
            assert_eq!(
                is_a_part_of_a_longer_symbol(&plane, &hit),
                refused,
                "{second}"
            );
        }
    }

    #[test]
    fn the_bars_of_a_upce_are_followed_whichever_way_they_were_read() {
        let (plane, hit) = a_upce_out_of(|away| away > 40);
        let (width, height) = (plane.width(), plane.height());
        // light bars on a dark ground
        let turned = plane.data().iter().map(|pixel| 255 - pixel).collect();
        let mut light = hit.clone();
        light.inverted = true;
        let turned = LumaImage::new(turned, width, height);
        assert!(is_a_part_of_a_longer_symbol(&turned, &light));
        // from the right to the left
        let rows = plane.data().chunks_exact(width as usize);
        let mirrored = rows.flat_map(|row| row.iter().rev().copied()).collect();
        let mut backward = hit.clone();
        #[expect(clippy::cast_precision_loss, reason = "a side of a drawn plane")]
        for point in &mut backward.footprint.points {
            point.x = width as f32 - point.x;
        }
        let mirrored = LumaImage::new(mirrored, width, height);
        assert!(is_a_part_of_a_longer_symbol(&mirrored, &backward));
        // along a column
        let mut column = hit.clone();
        for point in &mut column.footprint.points {
            (point.x, point.y) = (point.y, point.x);
        }
        assert!(is_a_part_of_a_longer_symbol(&transposed(&plane), &column));
        // no EAN-13 has the bars of a UPC-E of number system 0, nor of an EAN-8
        for (symbology, raw) in [
            (Symbology::UpcE, b"09458076"),
            (Symbology::Ean8, b"19458076"),
        ] {
            let mut other = hit.clone();
            (other.symbology, other.raw) = (symbology, raw.to_vec());
            assert!(
                !is_a_part_of_a_longer_symbol(&plane, &other),
                "{symbology:?}"
            );
        }
    }

    #[test]
    fn a_quiet_zone_found_beside_the_bars_of_a_longer_symbol_is_none() {
        // bars before the symbol, but not on its row, nor on the rows nearer
        // to it than `from`: the row ran off their ends
        let far = "0000110110000000";
        for (before, from, refused) in [
            // five modules from the symbol
            ("1101100000", 11u8, true),
            ("1101100000", 12, true),
            ("1101100000", 13, false),
            // two modules from it, one wide
            ("0000000100", 12, true),
            // its own first bar, one module further out as a turned symbol's
            ("0000000001", 12, false),
        ] {
            for (inverted, backward, below) in [
                (false, false, false),
                (false, false, true),
                (false, true, false),
                (true, false, true),
                (true, true, true),
            ] {
                let turn = |side: &str| side.chars().rev().collect::<String>();
                let (plane, hit) = if backward {
                    an_ean8_between(&turn(far), &turn(before), inverted)
                } else {
                    an_ean8_between(before, far, inverted)
                };
                let line = ScanLine::of(&hit).expect("a row").line;
                let light = if inverted { 40 } else { 220 };
                let width = plane.width();
                let data = plane.data().iter().zip(0u32..).map(|(pixel, i)| {
                    #[expect(clippy::cast_precision_loss, reason = "a row of a drawn plane")]
                    let (x, y) = (i % width, (i / width) as f32);
                    let away = if below { y - line } else { line - y };
                    let there = if backward { x >= width - 40 } else { x < 40 };
                    if there && away < f32::from(from) {
                        light
                    } else {
                        *pixel
                    }
                });
                let plane = LumaImage::new(data.collect(), width, plane.height());
                assert_eq!(
                    is_a_part_of_a_longer_symbol(&plane, &hit),
                    refused,
                    "{before} from {from}, {inverted} {backward} {below}"
                );
            }
        }
    }

    #[test]
    fn the_quiet_zone_beside_a_row_starts_where_turned_bars_slide_and_ends_at_six_modules() {
        // 8 px a module: bars or the edge of the picture near one end of the
        // symbol, light at the other but for a column of dark pixels, `out`
        // from it, on the rows far enough
        const WIDE: usize = 2;
        let light = "0000000000";
        let cases = [(0, false), (11, false), (12, true), (47, true), (48, false)];
        let sides = ["0000110110000000", "0000"].map(|side| [(side, false), (side, true)]);
        for (side, at_the_end) in sides.into_iter().flatten() {
            let turned: String = side.chars().rev().collect();
            let (before, after) = if at_the_end {
                (&*turned, light)
            } else {
                (light, side)
            };
            for (out, refused) in cases {
                let (plane, mut hit) = an_ean8_between(before, after, false);
                let data = plane.data().iter().flat_map(|pixel| [*pixel; WIDE]);
                for point in &mut hit.footprint.points {
                    point.x *= 2.0;
                }
                let line = ScanLine::of(&hit).expect("a row");
                let (start, end) = (before.len() * 8, (before.len() + 67) * 8);
                let x = if at_the_end {
                    end + out
                } else {
                    start - 1 - out
                };
                let width = plane.width() as usize * WIDE;
                let data = data.enumerate().map(|(i, pixel)| {
                    #[expect(clippy::cast_precision_loss, reason = "a row of a drawn plane")]
                    let away = ((i / width) as f32 - line.line).abs();
                    if i % width == x && away > 23.0 {
                        40
                    } else {
                        pixel
                    }
                });
                let plane = LumaImage::new(data.collect(), 2 * plane.width(), plane.height());
                assert_eq!(
                    is_a_part_of_a_longer_symbol(&plane, &hit),
                    refused,
                    "{out} px out, at the end {at_the_end}, beside {side}"
                );
                // three modules further is further down the picture
                let below = line.moved(&plane, 3.0).expect("a row of the plane");
                assert!((below.line - line.line - 24.0).abs() < 0.1);
            }
        }
    }

    #[test]
    fn a_short_symbol_with_a_quiet_zone_at_one_end_is_asked_more_of_its_light() {
        // up to the first bars of its ninth digit, which look like a guard, the
        // UPC-A `531072056164` has the 43 bars and spaces of an EAN-8 on as
        // many modules: a reader takes its fifth digit for the middle guard, and
        // reads `53101105`. Out of focus, a quarter of its light is unexplained
        const UPCA: &str = "1010110001011110100110010001101011101100100110101011100101001110101";
        for (after, ends, refused) in [
            ("0000", Ends::Bare, true),
            ("0000000", Ends::Quiet, false),
            ("00001011", Ends::AmongBars, true),
        ] {
            let before = "0".repeat(11);
            let (plane, mut hit) = an_ean8_between(&before, after, false);
            hit.raw = b"53101105".to_vec();
            let modules = [&before, UPCA, after].concat();
            let mut row: Vec<u16> = modules
                .bytes()
                .flat_map(|module| [if module == b'1' { 40 } else { 220 }; 4])
                .collect();
            for _ in 0..3 {
                let at = |x: usize| row[x.min(row.len() - 1)];
                row = (0..row.len())
                    .map(|x: usize| (at(x.saturating_sub(1)) + at(x) + at(x + 1)) / 3)
                    .collect();
            }
            let row: Vec<u8> = row
                .into_iter()
                .map(|x| u8::try_from(x).expect("at most 220"))
                .collect();
            let plane = LumaImage::new(row.repeat(60), plane.width(), 60);
            assert_eq!(ends_of(&plane, &hit), ends, "{after}");
            assert_eq!(its_row_refuses(&plane, &hit, false), refused, "{after}");
        }
    }

    #[test]
    fn a_bar_beside_a_symbol_is_darker_than_the_middle_of_its_tones() {
        // the symbol is drawn in 40 and 220
        for (tone, refused) in [(129, true), (130, false)] {
            let (plane, hit) = an_ean8_between("0000000", "00001111", false);
            let end = plane.width() - 16;
            let data = plane.data().iter().zip(0u32..);
            let data = data.map(|(pixel, i)| {
                if i % plane.width() < end {
                    *pixel
                } else {
                    tone
                }
            });
            let plane = LumaImage::new(data.collect(), plane.width(), plane.height());
            assert_eq!(
                is_a_part_of_a_longer_symbol(&plane, &hit),
                refused,
                "{tone}"
            );
        }
    }

    #[test]
    fn a_band_is_asked_for_the_symbology_of_the_read_alone() {
        let plane = plane(100, 20..80, 0.0);
        let mut hit = read(&plane);
        let say = |hit: &RawDetection| super::super::rows_read(&plane, hit, false, &mut 0);
        assert_eq!(say(&hit), SecondLines::Same);
        hit.raw = b"4006381333948".to_vec();
        assert_eq!(say(&hit), SecondLines::Another);
        hit.symbology = Symbology::Ean8;
        assert_eq!(say(&hit), SecondLines::Nothing);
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
            reads.retain(|hit| keeps(img, hit, (true, false), &|| false, &mut 0));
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
    fn a_code_128_answers_to_the_light_of_its_row_whichever_way_it_was_read() {
        // `STOCK-4827` in Code 128, and what a row reads that takes the
        // `T` for an `N`: the check character is right, and as many modules
        // lie between the two points
        const BARS: &str = "1101001000011011101000110111000101000111011010001000110101100011101001101110011001001110111010011001100111001011101101110101100111001100011101011";
        const READ: [u8; 13] = [104, 51, 52, 47, 35, 43, 13, 20, 24, 18, 23, 12, 106];
        const WRONG: [u8; 13] = [104, 51, 46, 47, 35, 43, 13, 20, 24, 18, 23, 0, 106];
        let row = |module: f64, offset: f64| {
            let width = 40 + BARS.len() * 2;
            (0..width).map(move |x| {
                let ink = (0..8u8).filter(|sample| {
                    let x = f64::from(u32::try_from(x).unwrap()) + (f64::from(*sample) + 0.5) / 8.0;
                    let at = (x - 18.0 - offset) / module;
                    BARS.bytes().enumerate().any(|(i, bar)| {
                        let from = f64::from(u32::try_from(i).unwrap());
                        bar == b'1' && (from..from + 1.0).contains(&at)
                    })
                });
                230 - 25 * u8::try_from(ink.count()).unwrap()
            })
        };
        let mut asked = [0; 4];
        for (module, eighths) in [1.25, 1.5, 1.75, 2.0]
            .iter()
            .flat_map(|m| (0..8u8).map(move |e| (*m, e)))
        {
            let row: Vec<u8> = row(module, f64::from(eighths) / 8.0).collect();
            let upright = LumaImage::new(row.repeat(40), u32::try_from(row.len()).unwrap(), 40);
            let (width, height) = (upright.width(), upright.height());
            let upside_down = upright.data().iter().rev().copied().collect();
            let light_bars = upright.data().iter().map(|light| 255 - light).collect();
            for (i, (way, img)) in [
                ("upright", upright.clone()),
                ("upside down", LumaImage::new(upside_down, width, height)),
                ("light bars", LumaImage::new(light_bars, width, height)),
                ("a column", transposed(&upright)),
            ]
            .into_iter()
            .enumerate()
            {
                let filter = FormatFilter::Only(Symbology::Code128);
                let reads = decode_filtered(&img, filter).detections;
                for mut hit in reads.into_iter().filter(|hit| hit.characters == READ) {
                    asked[i] += 1;
                    let case = format!("{way}, {module} px, {eighths}/8");
                    assert!(!its_row_refuses(&img, &hit, false), "{case}");
                    hit.characters = WRONG.to_vec();
                    assert!(its_row_refuses(&img, &hit, false), "{case}");
                }
            }
        }
        // some of the smallest read no way: the width of a bar falls between
        // two pixels
        assert!(asked.iter().all(|asked| *asked >= 12), "{asked:?}");
    }

    #[test]
    fn a_line_is_laid_the_same_whichever_end_of_the_symbol_it_was_read_from() {
        let (_, modules) = light::code128_symbol("STOCK-4827");
        let quiet = [false; 12];
        let pixels = [&quiet[..], &modules, &quiet].concat();
        let pixels = pixels
            .iter()
            .flat_map(|dark| [if *dark { 0 } else { 255 }; 3]);
        let pixels: Vec<u8> = pixels.collect();
        let code128 = LumaImage::new(pixels.repeat(40), u32::try_from(pixels.len()).unwrap(), 40);
        for (symbology, upright) in [
            (Symbology::Code128, code128),
            (Symbology::Ean13, plane(40, 0..40, 0.0)),
        ] {
            let laid = |img: &LumaImage| {
                let hit = decode_filtered(img, FormatFilter::Only(symbology)).detections;
                assert_eq!(hit.len(), 1, "{symbology:?}");
                let line = ScanLine::of(&hit[0]).unwrap();
                (line.backward, line.laid(img))
            };
            let (backward, own) = laid(&upright);
            assert!(!backward);
            assert_eq!(own.0, upright.data()[..upright.width() as usize]);
            let turned = upright.data().iter().rev().copied().collect();
            let turned = LumaImage::new(turned, upright.width(), upright.height());
            assert_eq!(laid(&turned), (true, own.clone()), "{symbology:?}");
            assert_eq!(laid(&transposed(&upright)), (false, own.clone()));
            assert_eq!(laid(&transposed(&turned)), (true, own));
        }
    }

    #[test]
    fn a_copy_of_the_plane_does_not_say_again_what_its_light_denies() {
        let plane = plane(100, 20..80, 0.0);
        let hit = read(&plane);
        let mut wrong = hit.clone();
        wrong.raw = b"4006381333900".to_vec();
        let flat = LumaImage::new(vec![255; 580 * 100], 580, 100);
        let larger = LumaImage::new(vec![255; 581 * 100], 581, 100);
        // a copy as large as the plane, whatever it shows
        assert!(its_plane_says_another_number(&plane, &flat, &wrong));
        assert!(!its_plane_says_another_number(&plane, &flat, &hit));
        // the plane itself was asked by the pass, and the points of a copy
        // of another size lie elsewhere
        assert!(!its_plane_says_another_number(&plane, &plane, &wrong));
        assert!(!its_plane_says_another_number(&plane, &larger, &wrong));
        // a plane that shows no symbol says no other number
        assert!(!its_plane_says_another_number(&flat, &plane, &wrong));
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
        // the mean of rows that are alike is one of them
        let (start, end, _) = line.extent(&plane);
        let own = cropped(&plane, (start, 50), (end, 51));
        assert_eq!(below.1.data(), own.data());
        // and so is it in an image that ends where the quiet zone does, of a
        // row and of a column
        let cut = cropped(&plane, (0, 0), (484, 100));
        let own = cropped(&cut, (start, 50), (484, 51));
        let column = ScanLine::through(
            Point { x: 50.0, y: 106.0 },
            Point { x: 50.0, y: 474.0 },
            EAN13,
        )
        .expect("a column");
        for (line, image) in [(&line, cut.clone()), (&column, transposed(&cut))] {
            assert_eq!(line.extent(&image), (start, 484, 100));
            let (_, mean) = line.mean_beside(&image, true).expect("a band");
            assert_eq!(mean.data(), own.data());
        }
        // a line is held to its band from ten modules before its first bar to
        // as many past the last, four pixels each: a mark of its own is seen
        // there, and not farther away
        let marked = |from: usize| {
            let mut pixels = plane.data().to_vec();
            let row = 50 * plane.width() as usize;
            pixels[row + from..row + from + 8].fill(20);
            let marked = LumaImage::new(pixels, plane.width(), plane.height());
            line.mean_beside(&marked, true).expect("a band").0
        };
        for (within, past) in [(72, 52), (492, 528)] {
            assert_eq!(marked(past), below.0, "from {past}");
            let near = marked(within);
            assert!(near < below.0 - 0.01, "{near} from {within}, {below:?}");
        }
        // two lines of the band are enough, and one is not, nor none
        for (at, after, is_one) in [
            (86.0, true, true),
            (87.0, true, false),
            (99.0, true, false),
            (13.0, false, true),
            (12.0, false, false),
        ] {
            let edge = ScanLine { line: at, ..line };
            let band = edge.band(100, after);
            let mean = edge.mean_beside(&plane, after);
            assert_eq!(mean.is_some(), is_one, "line {at}, {band:?}");
        }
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
        let kept =
            |hit: &RawDetection, own_size| keeps(&plane, hit, (own_size, false), &|| false, &mut 0);
        hit.second_lines = Some(SecondLines::Alike);
        assert!(kept(&hit, true));
        assert!(!kept(&hit, false));
        assert!(!keeps(&plane, &hit, (true, false), &|| true, &mut 0));
        for said in [SecondLines::Another, SecondLines::Nothing] {
            hit.second_lines = Some(said);
            assert!(!kept(&hit, true), "{said:?}");
        }
        // not asked by the pass: asked here
        hit.second_lines = None;
        assert!(kept(&hit, false));
    }
}
