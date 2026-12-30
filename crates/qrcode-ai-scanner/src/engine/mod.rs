//! Decode engines — an isolated wrapper around rxing, and the scanner's own
//! reader of QR Code grids, `qr_grid` in a report.
//!
//! Contract: engines NEVER panic outward (`catch_unwind` boundary), never
//! decide text (they report payload bytes + what they saw of the ECI
//! declarations; the interpretation happens once, in `content`), and only
//! report what they actually measured — no stubs.

pub(crate) mod charset;
pub(crate) mod content;
#[cfg(feature = "engine-rxing")]
mod cropped;
#[cfg(feature = "engine-rxing")]
mod databar_expanded;
pub(crate) mod identifier;
pub(crate) mod light;
#[cfg(feature = "engine-rxing")]
mod linear_rows;
pub(crate) mod locate;
#[cfg(feature = "engine-rxing")]
mod multi_reader;
pub(crate) mod occurrence;
#[cfg(feature = "engine-qr-grid")]
mod qr_blurred;
#[cfg(feature = "engine-qr-grid")]
mod qr_grid_engine;
#[cfg(feature = "engine-qr-grid")]
mod qr_grids;
#[cfg(feature = "engine-qr-grid")]
mod qr_modules;
#[cfg(all(test, feature = "engine-qr-grid"))]
mod qr_record;
#[cfg(feature = "engine-qr-grid")]
mod qr_surface;
pub(crate) mod reconcile;
#[cfg(feature = "engine-rxing")]
mod rxing_engine;
pub(crate) mod scan_line;
#[cfg(feature = "engine-rxing")]
mod view;

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Duration;

use web_time::Instant;

use crate::input::LumaImage;
use crate::report::{EcLevel, EngineKind, Point, Symbology};
use crate::rescue::bitstream::PortRead;
use content::{ContentKey, EciEvidence, EngineReading, Fnc1, Segments};
use locate::{LocateHint, Located};
#[cfg(all(test, feature = "engine-qr-grid"))]
pub(crate) use qr_grid_engine::tests::candidates;
#[cfg(all(test, feature = "engine-qr-grid"))]
pub(crate) use qr_record::{hash, rqrr_reads_in};
use scan_line::SecondLines;

/// Still-masked codeword bitstream as the engine sampled it (`qr_grid` only) —
/// feeds the synthetic UEC.
#[derive(Debug, Clone)]
#[cfg_attr(test, derive(PartialEq, Eq))]
pub(crate) struct MaskedStream {
    /// Packed bits, MSB-first per byte.
    pub bits: Vec<u8>,
    /// Stream length in bits.
    pub bit_len: usize,
}

/// Fuzz-only handle onto the search for QR Code grids and the reading of
/// what it finds, on a plane that is black and white already: the threshold
/// of an image would undo most of what a fuzzer changes. Compiled only under
/// `--cfg fuzzing` (cargo-fuzz builds the graph with it).
#[cfg(fuzzing)]
pub(crate) mod fuzz_api {
    #[cfg(feature = "engine-qr-grid")]
    pub(crate) fn read_qr_grids(width: usize, black: &[bool]) {
        let image = super::qr_grids::Bitmap::new(width, black);
        super::qr_grids::fuzz_api::count(image);
        super::qr_grid_engine::read_all(image);
        let drawn = super::qr_grids::fuzz_api::drawn(image);
        super::qr_grid_engine::read_blurred(&drawn, super::Ends::NEVER);
    }

    #[cfg(not(feature = "engine-qr-grid"))]
    pub(crate) fn read_qr_grids(_width: usize, _black: &[bool]) {}
}

/// The measured corners of a decoded matrix symbol and, where its reader
/// measured its grid, that grid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct MatrixRegion {
    /// The corners, in the space of the image they were measured in: the
    /// mask of the non-QR search. `qr_grid`'s frame one module past the
    /// symbol's last row and column, rxing's outline.
    pub corners: [Point; 4],
    /// The grid `qr_grid` measured; rxing's results state no version: `None`.
    pub grid: Option<Grid>,
}

/// A square grid `qr_grid` measured: the symbol's outer corners, in the space of
/// its region, and its modules along a side.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Grid {
    pub outer: [Point; 4],
    pub modules: u16,
}

impl Grid {
    /// The grid of `modules` `qr_grid` detected at `bounds`, on a plane whose
    /// pixel is `pixel` ([`occurrence::grid_symbol`]).
    pub(crate) fn of_bounds(bounds: [Point; 4], modules: usize, pixel: Point) -> Option<Self> {
        Some(Self {
            outer: occurrence::grid_symbol(bounds, modules, pixel)?,
            modules: u16::try_from(modules).ok()?,
        })
    }

    /// The grid with its corners mapped by `map`.
    pub(crate) fn mapped(self, map: impl Fn([Point; 4]) -> [Point; 4]) -> Self {
        Self {
            outer: map(self.outer),
            ..self
        }
    }
}

impl MatrixRegion {
    /// The region with its corners, and its grid's, mapped by `map`.
    pub(crate) fn mapped(self, map: impl Fn([Point; 4]) -> [Point; 4]) -> Self {
        Self {
            corners: map(self.corners),
            grid: self.grid.map(|grid| grid.mapped(&map)),
        }
    }
}

/// What an engine actually measured — no stubs, `None` means "not provided".
#[derive(Debug, Clone)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent facts of one read, each asked for on its own"
)]
pub(crate) struct RawDetection {
    /// Symbology the engine read this as.
    pub symbology: Symbology,
    /// Payload bytes. QR family: the ORIGINAL bytes, ECI designators
    /// excluded, whichever engine read them — never engine text re-encoded.
    pub raw: Vec<u8>,
    /// What the observation saw of the ECI declarations governing `raw`
    /// (QR family; `Unobserved` elsewhere).
    pub eci: EciEvidence,
    /// Raw sampled bitstream when the engine exposes it (`qr_grid`).
    pub masked_stream: Option<MaskedStream>,
    /// Symbol corners when the engine provides true bounds (`qr_grid`).
    pub corners: Option<[Point; 4]>,
    /// Symbol version 1-40 when measured.
    pub version: Option<u8>,
    /// Error-correction level when measured.
    pub ec: Option<EcLevel>,
    /// Mask pattern 0-7 when measured.
    pub mask: Option<u8>,
    /// The FNC1 position the read observed. First = GS1 formatted data (QR
    /// `]Q3`/`]Q4` · `DataMatrix` `]d2` · GS1-128 `]C1`); second = an AIM
    /// application, never GS1.
    pub fnc1: Fnc1,
    /// The scanner's own segment parser read this stream (a grid's, rxing's
    /// codeword output, the rescue): its ECI and FNC1 account is exposed,
    /// not stated by an engine. A refusal withholds
    /// only reads that are not parsed — equal bytes from a parsed stream
    /// belong to another, well-formed symbol.
    pub parsed: bool,
    /// Producing engine.
    pub engine: EngineKind,
    /// The Kanji/Hanzi segments the scanner's parse observed (`NotObserved`
    /// when no parse read the stream).
    pub segments: Segments,
    /// The engine's own mode-aware reading of a QR-family port read
    /// (spec/01 rule 1e); `None` elsewhere.
    pub engine_reading: EngineReading,
    /// The corner points of the symbol the read came from — never
    /// published, they keep the reads of different symbols apart: rxing's
    /// QR-family result points, `qr_grid`'s grid bounds. Attempt space here.
    pub location: Option<[Point; 4]>,
    /// Measured outer corners of a decoded matrix symbol, in attempt space,
    /// and its modules where the reader measured them. Internal exclusion
    /// evidence only: never inferred from three finder centres and never
    /// substituted for published/scored geometry.
    pub matrix_region: Option<MatrixRegion>,
    /// What the reader measured of the symbol's footprint, in attempt
    /// space, before validation (`occurrence` module doc) — the published
    /// occurrence geometry, independent of `corners` and `location`.
    pub footprint: occurrence::Footprint,
    /// The scan line of a Codabar or a Telepen read, in attempt space: what
    /// holds it to a second line (`scan_line`). The footprint of these two
    /// says nothing of it (spec/01 § occurrences). `None` elsewhere.
    pub line: Option<[Point; 2]>,
    /// The values of the characters of a Code 128 read, from its start to its
    /// stop: what the light of its row is asked of (`light`). Empty elsewhere.
    pub characters: Vec<u8>,
    /// Read on the inverted view of the attempt's image: light bars on a dark
    /// ground. Its second lines are read on that view too (`scan_line`).
    pub inverted: bool,
    /// Read out of a row whose bars start or end on the edge of the image,
    /// with light added there (`cropped`). It is held to more: its second
    /// lines are given the same light, and its own light is asked more of
    /// (`light`).
    pub cropped: bool,
    /// What the pass that made the read was told by its second lines
    /// (`scan_line::Judge`); `None` when nothing asked them.
    pub second_lines: Option<SecondLines>,
    /// What the re-read needs, when it may run for this read: a port read
    /// whose modifier leaves its declarations unverified, or whose word has
    /// a margin to measure. Attempt space.
    pub locate: Option<LocateHint>,
    /// The walk publishes this read only once a read at an independent scale
    /// confirms it (07-pipeline § Acceptance): a symbology the readers invent
    /// from module noise, its payload guarded by a check digit or a checksum
    /// alone (UPC-E, `DataBar`, `DataBar` Limited, `DataBar` Expanded), or a
    /// PDF417 symbol at error-correction level 0 or 1 (two or four EC
    /// codewords) or at no stated level. Set by the rxing adapter only.
    pub needs_confirmation: bool,
    /// A GS1 `DataBar` read whose linkage flag is set (ISO/IEC 24724): the
    /// symbol belongs to a composite whose 2D component no reader here
    /// decodes, so its element string is incomplete (spec/05). Set by the
    /// rxing adapter only, from a text that states the flag; the pinned
    /// decoder takes the flag off and states it in none, so it stays
    /// `false`.
    pub linked_composite: bool,
    /// The correction margin of the read's own received word, when the
    /// scanner error-corrected that word itself (a grid's); `Unknown`
    /// otherwise — an rxing read gets one only from
    /// a re-read that locates it.
    pub margin: crate::rescue::Margin,
    /// The ISO/IEC 15424 identifier the read states: outside the QR family,
    /// what the rxing adapter knows of the symbol; in it, only a Model 1
    /// symbol (the family's identifier follows the published FNC1 position,
    /// `identifier::published`). Set by the rxing adapter only.
    pub identifier: identifier::Stated,
}

/// The content rxing's zxing-cpp port reports for a stream: its bytes, a
/// designator signalled iff the port read one, its FNC1 position.
pub(crate) fn port_key(read: PortRead) -> ContentKey {
    ContentKey {
        raw: read.bytes,
        eci: if read.signalled {
            EciEvidence::Signalled
        } else {
            EciEvidence::NoEci
        },
        fnc1: read.fnc1,
    }
}

/// One refused QR stream (ISO 18004 defines no symbol for it), the name it
/// withholds by and where it was refused (07-pipeline property 6
/// § Refusal). A refusal is a content, never bytes alone: a well-formed
/// symbol with equal bytes is another content and keeps its reads; and it
/// is a place: only reads lying inside the refused symbol are withheld. The
/// walk keeps one record per name, wherever it is refused
/// (`reconcile::ReadStore::refuse`) — never compared whole: the place is a
/// rescaled measurement.
#[derive(Debug, Clone)]
pub(crate) struct Refusal {
    /// What rxing's port reports for the stream ([`port_key`]): withholds
    /// the unparsed QR Code reads whose account matches. `None`: that reader
    /// refuses the stream too, and no read is to be withheld.
    pub port: Option<ContentKey>,
    /// Where the refused symbol is: its grid's corners, or the refused
    /// read's points (attempt space until the ladder rescales it).
    pub place: Option<[Point; 4]>,
    /// The refused grid, where `qr_grid` measured it (`None`: a refused read's
    /// points), in the space of `place`.
    pub grid: Option<Grid>,
}

/// The re-read of one read in its attempt image, under its own panic
/// boundary: a panic is a re-read that could not verify (no engine ran, so
/// nothing is tallied).
pub(crate) fn reread(img: &LumaImage, hint: &LocateHint, payload: &[u8]) -> Located {
    run_isolated(|| locate::locate(img, hint, payload)).unwrap_or(Located::Unverified)
}

/// Aggregated result of one pass over all enabled engines.
#[derive(Debug, Clone, Default)]
pub(crate) struct EngineOutcome {
    /// Every detection from every engine (deduplication is the ladder's job).
    pub detections: Vec<RawDetection>,
    /// The QR Codes that `qr_grid` read by the light rings of their finder
    /// patterns alone (07-pipeline property 1). Nothing asks for them before the
    /// end of the scan: it reads what it would without them.
    pub aside: Vec<RawDetection>,
    /// Grids found and NOT read (their format information reads, no way
    /// round error-corrects), and those read past the Annex B reserve — the
    /// S5 rescue inputs. Corners are in ATTEMPT space here.
    pub rescue: Vec<crate::rescue::RescueCandidate>,
    /// QR streams proven malformed in this pass, one for each grid that
    /// holds one. The ladder withholds the reads they cover.
    pub refused: Vec<Refusal>,
    /// Engine panics caught and isolated during this pass. NOTE: isolation
    /// stops the unwind, but the process-global panic HOOK still runs first
    /// — server embedders see a backtrace on stderr per caught panic
    /// (suppress via `std::panic::set_hook` in the application if needed;
    /// a library must not touch the global hook).
    pub panics: u8,
    /// The scan ended before the pass did ([`Ends`]): what it did not read
    /// is unknown, not absent.
    pub cut: bool,
    /// What the pass leaves to look at again, when it looked for bent codes
    /// too and was not cut.
    pub unread: Option<Unread>,
}

/// A finder pattern of an image, as the scanner's own reader finds it.
#[cfg(feature = "engine-qr-grid")]
type Pattern = qr_grids::Stone;
#[cfg(not(feature = "engine-qr-grid"))]
type Pattern = ();

/// The finder patterns that an image shows and no code read in it holds: they
/// say that the light may hide a code there ([`look_again`]), or something one
/// of its patterns ([`look_past`]).
#[derive(Debug, Clone)]
#[cfg_attr(
    not(feature = "engine-qr-grid"),
    allow(dead_code, reason = "only the scanner's own reader finds them")
)]
pub(crate) struct Unread {
    /// Never none of them.
    patterns: Vec<Pattern>,
    /// The pixels that may still be looked at for them.
    work: u64,
}

impl Unread {
    /// These, by their middles, for a walk's tests.
    #[cfg(all(test, feature = "engine-qr-grid", feature = "engine-rxing"))]
    pub(crate) fn at(patterns: &[(i32, i32)], work: u64) -> Self {
        Self {
            patterns: patterns.iter().map(|&at| Pattern::around(at)).collect(),
            work,
        }
    }

    /// How many there are.
    pub(crate) fn patterns(&self) -> usize {
        self.patterns.len()
    }

    /// The middle of each and the pixels of its modules.
    #[cfg(all(feature = "engine-qr-grid", feature = "engine-rxing"))]
    pub(crate) fn measured(&self) -> impl Iterator<Item = (Point, f32)> + '_ {
        self.patterns.iter().map(Pattern::measured)
    }

    /// Whether `least` of them or more lie outside the codes with the corners
    /// `read`.
    #[cfg(feature = "engine-qr-grid")]
    pub(crate) fn is_outside(&self, read: &[[Point; 4]], least: usize) -> bool {
        self.outside(read).take(least).count() == least
    }

    #[cfg(feature = "engine-qr-grid")]
    fn outside(&self, read: &[[Point; 4]]) -> impl Iterator<Item = &Pattern> {
        let patterns = self.patterns.iter();
        patterns.filter(|pattern| !qr_grids::is_read(read, pattern.center))
    }
}

/// A second look at an image that a pass left with patterns `unread`: the
/// codes that the light hid from it ([`qr_grid_engine::read_near`]), outside
/// those with the corners `read`, until `ends` ends the scan. It is the price
/// of a second pass, so the walk takes it last, in the time that is left.
#[cfg(feature = "engine-qr-grid")]
pub(crate) fn look_again(
    luma: &LumaImage,
    unread: &Unread,
    read: &[[Point; 4]],
    ends: Ends<'_>,
) -> EngineOutcome {
    let mut aside = Vec::new();
    let mut outcome = looked(|| {
        let (found, by_light_rings, cut) =
            qr_grid_engine::read_near(luma, unread.work, &unread.patterns, read, ends);
        aside = by_light_rings;
        (found, cut)
    });
    outcome.aside = aside;
    outcome
}

/// The look for the codes with a finder pattern out of sight in an image that a
/// pass left with patterns `unread` ([`qr_grid_engine::read_hidden`]), outside
/// the codes with the corners `read`, until `ends` ends the scan. Every other
/// reader needs the three, and comes before it.
#[cfg(feature = "engine-qr-grid")]
pub(crate) fn look_past(
    luma: &LumaImage,
    unread: &Unread,
    read: &[[Point; 4]],
    ends: Ends<'_>,
) -> EngineOutcome {
    let patterns = || unread.outside(read).copied().collect();
    looked(|| qr_grid_engine::read_hidden(luma, patterns(), ends))
}

/// The look for the codes too small or too blurred for a threshold
/// ([`qr_grid_engine::read_blurred`]), until `ends` ends the scan. It reads the
/// light of the image itself, whatever a pass left in it.
#[cfg(feature = "engine-qr-grid")]
pub(crate) fn look_closer(luma: &LumaImage, ends: Ends<'_>) -> EngineOutcome {
    looked(|| qr_grid_engine::read_blurred(luma, ends))
}

/// What one of the looks at the end of a scan gives: its reads, and whether the
/// scan ended it.
#[cfg(feature = "engine-qr-grid")]
fn looked(look: impl FnOnce() -> (Vec<RawDetection>, bool)) -> EngineOutcome {
    let mut outcome = EngineOutcome::default();
    if let Some((found, cut)) = run_engine(&mut outcome.panics, look) {
        outcome.detections = found;
        outcome.cut = cut;
    }
    outcome
}

/// What ends a pass before its end: the walks of rxing's between two of their
/// reads (`multi_reader`, change 8), the scanner's own between two looks of
/// its search and two grids (`qr_grids`, point 9). The scan's own
/// cancellation and deadline, or a count of pixels.
#[derive(Clone, Copy)]
pub(crate) struct Ends<'a> {
    /// Whether the scan was cancelled.
    pub cancelled: &'a dyn Fn() -> bool,
    /// Whether its deadline has passed.
    pub late: &'a dyn Fn() -> bool,
    /// Whether it passed so long ago that rxing's pass reads nothing more,
    /// whatever it still might ([`overdue`]).
    #[cfg_attr(
        not(feature = "engine-rxing"),
        allow(dead_code, reason = "only rxing's walks ask it")
    )]
    pub over: &'a dyn Fn() -> bool,
    /// The pixels that several passes may read between them, whatever the
    /// time: each takes its own off, and reads its whole image at least.
    /// `late` is then not asked.
    #[cfg_attr(
        not(feature = "engine-rxing"),
        allow(dead_code, reason = "only rxing's walks share them")
    )]
    pub shared: Option<&'a std::cell::Cell<u64>>,
}

/// How long past the deadline a pass of rxing's still reads what it may
/// read whatever the time (`multi_reader`, change 8). A reading under way is
/// not interrupted.
const OVERTIME: Duration = Duration::from_secs(1);

/// Whether `deadline` passed more than [`OVERTIME`] ago.
pub(crate) fn overdue(deadline: Option<Instant>) -> bool {
    deadline
        .and_then(|at| at.checked_add(OVERTIME))
        .is_some_and(|at| Instant::now() >= at)
}

#[cfg(feature = "engine-qr-grid")]
impl Ends<'_> {
    /// Whether the deadline has passed, where the clock has a say.
    fn past_deadline(&self) -> bool {
        self.shared.is_none() && (self.late)()
    }
}

#[cfg(any(test, fuzzing))]
impl Ends<'static> {
    /// A pass nothing ends early.
    pub(crate) const NEVER: Self = Self {
        cancelled: &|| false,
        late: &|| false,
        over: &|| false,
        shared: None,
    };
}

#[cfg(test)]
impl RawDetection {
    /// A QR Code read with nothing measured but its content.
    pub(crate) fn qr(raw: &[u8], eci: EciEvidence, fnc1: Fnc1, engine: EngineKind) -> Self {
        Self {
            symbology: Symbology::QrCode,
            raw: raw.to_vec(),
            eci,
            masked_stream: None,
            corners: None,
            version: None,
            ec: None,
            mask: None,
            fnc1,
            parsed: false,
            engine,
            segments: Segments::NotObserved,
            engine_reading: EngineReading::None,
            location: None,
            matrix_region: None,
            footprint: occurrence::Footprint::unavailable(),
            line: None,
            inverted: false,
            cropped: false,
            second_lines: None,
            characters: Vec::new(),
            locate: None,
            needs_confirmation: false,
            linked_composite: false,
            margin: crate::rescue::Margin::Unknown,
            identifier: identifier::Stated::Nothing,
        }
    }
}

/// Run a closure with a panic boundary. `None` = the closure panicked.
pub(crate) fn run_isolated<T>(f: impl FnOnce() -> T) -> Option<T> {
    catch_unwind(AssertUnwindSafe(f)).ok()
}

/// Run one engine pass, or one reader of rxing's (`multi_reader`, change 9),
/// under the panic boundary, tallying an isolated panic into `panics`.
/// `None` = it panicked (already counted). This is the single place a caught
/// panic is counted, so its call sites cannot drift on how — or whether — it
/// is recorded.
fn run_engine<T>(panics: &mut u8, engine: impl FnOnce() -> T) -> Option<T> {
    let outcome = run_isolated(engine);
    if outcome.is_none() {
        // a caught panic is isolated but counted — the ladder surfaces the
        // running tally as `PipelineTrace::engine_panics`.
        *panics = panics.saturating_add(1);
    }
    outcome
}

#[cfg(all(test, feature = "engine-rxing"))]
thread_local! {
    /// Test-only: while `Some`, the rxing pass of every single-symbology
    /// decode (score cells, envelope probes) panics inside the engine
    /// boundary — the real catch-and-tally path, no decoder bug needed —
    /// and the injected panics are counted here.
    pub(crate) static PROBE_PANICS: std::cell::Cell<Option<u32>> =
        const { std::cell::Cell::new(None) };
}

#[cfg(all(test, feature = "engine-rxing"))]
thread_local! {
    /// Test-only: while `Some`, every rxing pass [`decode_narrowed`] runs
    /// on this thread, in order.
    pub(crate) static RXING_PASSES: std::cell::RefCell<Option<Vec<RxingPass>>> =
        const { std::cell::RefCell::new(None) };
}

/// Test-only: the injected panic of [`PROBE_PANICS`].
#[cfg(all(test, feature = "engine-rxing"))]
fn inject_probe_panic(filter: FormatFilter) {
    if !matches!(filter, FormatFilter::Only(_)) {
        return;
    }
    if let Some(count) = PROBE_PANICS.with(std::cell::Cell::get) {
        PROBE_PANICS.with(|injected| injected.set(Some(count + 1)));
        panic!("injected decoder panic");
    }
}

/// Which symbologies a decode pass tries — the cost lever: every extra
/// format family is another detector walking the image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FormatFilter {
    /// Everything rxing supports + `qr_grid`.
    All,
    /// Every non-QR family: complete their native-resolution read after a
    /// QR succeeds on a downscaled pyramid image. Narrow bars and small
    /// matrix modules can both disappear in that downscale.
    #[cfg(feature = "engine-rxing")]
    NonQr,
    /// QR · Micro QR · rMQR (+ `qr_grid`) — the artistic-recovery stages are
    /// QR-calibrated; paying the 1D/PDF417/DataMatrix detectors on every
    /// deep rung starves the budget for nothing.
    QrFamily,
    /// Exactly one symbology — the scoring fast path (30 stress cells ×
    /// every decoder is 1× vs ~5× scan cost, and a cross-symbology text
    /// match would be a false survival signal anyway).
    Only(Symbology),
    /// The symbologies the caller asked for (`ScanConfig::formats`), or the
    /// part of them a stage reads: never empty.
    Set(Formats),
    /// The linear symbologies of a part laid along its bars (`Ladder`'s look on a
    /// slant), dark on a light ground: its rows are read as they are, for its
    /// columns run along the bars and no light bars come to it.
    #[cfg(feature = "engine-rxing")]
    Laid(Formats),
}

/// A set of symbologies: what a scan restricted with `ScanConfig::formats`
/// looks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Formats(u32);

impl Formats {
    /// Every symbology the QR-family stages read.
    const QR_FAMILY: [Symbology; 3] = [
        Symbology::QrCode,
        Symbology::MicroQrCode,
        Symbology::RectangularMicroQrCode,
    ];

    fn bit(symbology: Symbology) -> u32 {
        1 << (symbology as u32)
    }

    /// The set of `list`; a symbology listed twice is in it once.
    pub(crate) fn of(list: &[Symbology]) -> Self {
        Self(list.iter().fold(0, |set, s| set | Self::bit(*s)))
    }

    pub(crate) fn contains(self, symbology: Symbology) -> bool {
        self.0 & Self::bit(symbology) != 0
    }

    pub(crate) fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Its QR-family members.
    pub(crate) fn qr_family(self) -> Self {
        Self(self.0 & Self::of(&Self::QR_FAMILY).0)
    }

    /// The members it shares with `other`.
    #[cfg(feature = "engine-rxing")]
    pub(crate) fn both(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }

    /// Its members outside the QR family.
    #[cfg(feature = "engine-rxing")]
    pub(crate) fn non_qr(self) -> Self {
        Self(self.0 & !Self::of(&Self::QR_FAMILY).0)
    }
}

/// One decode pass: every enabled engine, all symbologies.
#[cfg(test)]
pub(crate) fn decode_all(luma: &LumaImage) -> EngineOutcome {
    decode_filtered(luma, FormatFilter::All)
}

/// A white page of `side` × `side` small QR Codes, each with its own text.
#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "a drawing of the tests")]
pub(crate) fn sheet_of_qr_codes(side: usize) -> LumaImage {
    const MODULE: usize = 3;
    const CELL: usize = (21 + 8) * MODULE;
    let width = side * CELL;
    let mut page = vec![255; width * width];
    for cell in 0..side * side {
        let code = qrcode::QrCode::new(format!("CODE {cell}")).unwrap();
        assert_eq!(code.width(), 21);
        let (left, top) = ((cell % side) * CELL, (cell / side) * CELL);
        for (at, color) in code.to_colors().into_iter().enumerate() {
            let (x, y) = (left + (at % 21 + 4) * MODULE, top + (at / 21 + 4) * MODULE);
            for row in y..y + MODULE {
                page[row * width + x..][..MODULE].fill(color.select(0, 255));
            }
        }
    }
    let width = u32::try_from(width).unwrap();
    LumaImage::new(page, width, width)
}

/// What `run` gives while a late pass of this thread reads four times `page`
/// and no more (`multi_reader`, change 8).
#[cfg(all(test, feature = "engine-rxing"))]
pub(crate) fn reading_little<T>(page: &LumaImage, run: impl FnOnce() -> T) -> T {
    let pixels = 4 * u64::from(page.width()) * u64::from(page.height());
    let before = multi_reader::READ_IN_A_TEST.replace(pixels);
    let made = run();
    multi_reader::READ_IN_A_TEST.set(before);
    made
}

/// Decode under a format filter, the pass read to its end.
#[cfg(test)]
pub(crate) fn decode_filtered(luma: &LumaImage, filter: FormatFilter) -> EngineOutcome {
    decode_within(luma, filter, Ends::NEVER)
}

/// Decode under a format filter, until `ends` ends the pass.
pub(crate) fn decode_within(
    luma: &LumaImage,
    filter: FormatFilter,
    ends: Ends<'_>,
) -> EngineOutcome {
    decode_narrowed(luma, filter, ends, |_| Some(RxingPass::Whole(filter)))
}

/// [`decode_within`] that leaves aside the codes on surfaces that are not
/// flat: the pass of an attempt that is not made for them.
pub(crate) fn decode_flat(luma: &LumaImage, filter: FormatFilter, ends: Ends<'_>) -> EngineOutcome {
    let whole = |_: &EngineOutcome| Some(RxingPass::Whole(filter));
    decode_lying(luma, filter, false, ends, whole)
}

/// What the rxing pass of [`decode_narrowed`] reads (07-pipeline
/// property 8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RxingPass {
    /// Every reader of the filter: [`decode_within`]'s pass.
    Whole(FormatFilter),
    /// The filter's readers but the `DataBar` Expanded reader's own pass
    /// over the image, which reads that symbology alone.
    #[cfg_attr(
        not(feature = "engine-rxing"),
        allow(dead_code, reason = "only the ladder's rxing question leaves it out")
    )]
    WithoutExpanded(FormatFilter),
}

/// [`decode_within`] whose rxing pass is the one `rxing` answers once it
/// has seen the `qr_grid` pass over the same image, or none (`None`). `qr_grid` runs
/// first and as [`decode_within`] runs it; rxing's reads still come first
/// in the outcome, so the pass answered `Some(RxingPass::Whole(filter))` is
/// the pass of [`decode_within`]. Neither engine reads what the other one
/// found, so the order they run in changes none of their reads (rxing's
/// PDF417 tie-break, spec/04 § Determinism, varies in either order). The
/// codes on surfaces that are not flat come after both, where neither read
/// one ([`qr_grid_engine::read_bent`]): `rxing` does not see them.
pub(crate) fn decode_narrowed(
    luma: &LumaImage,
    filter: FormatFilter,
    ends: Ends<'_>,
    rxing: impl FnOnce(&EngineOutcome) -> Option<RxingPass>,
) -> EngineOutcome {
    decode_lying(luma, filter, true, ends, rxing)
}

/// [`decode_narrowed`], or with `bent` false the same without the look for
/// the codes on surfaces that are not flat.
fn decode_lying(
    luma: &LumaImage,
    filter: FormatFilter,
    bent: bool,
    ends: Ends<'_>,
    rxing: impl FnOnce(&EngineOutcome) -> Option<RxingPass>,
) -> EngineOutcome {
    let mut outcome = EngineOutcome::default();

    #[cfg(feature = "engine-qr-grid")]
    let black = std::cell::OnceCell::new();
    #[cfg(feature = "engine-qr-grid")]
    let (mut left_over, mut late) = (None, false);
    #[cfg(feature = "engine-qr-grid")]
    if (matches!(
        filter,
        FormatFilter::All | FormatFilter::QrFamily | FormatFilter::Only(Symbology::QrCode)
    ) || matches!(filter, FormatFilter::Set(set) if set.contains(Symbology::QrCode)))
        && let Some((pass, left)) = run_engine(&mut outcome.panics, || {
            let black = black.get_or_init(|| qr_grid_engine::binarize(luma));
            let image = qr_grids::Bitmap::new(luma.width() as usize, black);
            qr_grid_engine::read_flat(image.with(luma.data()), ends)
        })
    {
        left_over = bent.then_some(left);
        outcome.detections.extend(pass.found);
        outcome.aside.extend(pass.aside);
        outcome.rescue.extend(pass.rescue);
        outcome.refused.extend(pass.refused);
        outcome.cut = pass.cut;
        late = pass.late;
    }
    #[cfg(not(feature = "engine-qr-grid"))]
    let _ = (filter, bent);

    #[cfg(feature = "engine-rxing")]
    if let Some(pass) = rxing(&outcome) {
        // a reader that panics is caught inside the pass (`multi_reader`,
        // change 9); what the pass itself does around them, here
        let reach = multi_reader::Reach::new(ends);
        let found = run_engine(&mut outcome.panics, || {
            #[cfg(test)]
            RXING_PASSES.with(|passes| {
                if let Some(passes) = passes.borrow_mut().as_mut() {
                    passes.push(pass);
                }
            });
            match pass {
                RxingPass::Whole(filter) => {
                    #[cfg(test)]
                    inject_probe_panic(filter);
                    rxing_engine::decode(luma, filter, true, &reach)
                }
                RxingPass::WithoutExpanded(filter) => {
                    rxing_engine::decode(luma, filter, false, &reach)
                }
            }
        });
        outcome.panics = outcome.panics.saturating_add(reach.panics());
        outcome.cut |= reach.cut();
        outcome.detections.splice(0..0, found.unwrap_or_default());
    }
    #[cfg(not(feature = "engine-rxing"))]
    let _ = rxing;

    // the codes that no reader read may lie on a surface that is not flat:
    // the last thing looked for, and the first that a scan short of time
    // goes without
    #[cfg(feature = "engine-qr-grid")]
    if let Some(left) = left_over.filter(|_| !outcome.cut) {
        let read = standing(luma, &mut outcome.detections, &left);
        let found = run_engine(&mut outcome.panics, || {
            qr_grid_engine::read_bent(left, &read)
        });
        if let Some((found, rest)) = found {
            outcome.detections.extend(found);
            outcome.cut |= rest.cut;
            let unread = Unread {
                work: rest.work(),
                patterns: rest.patterns,
            };
            let is_some = !rest.cut && !unread.patterns.is_empty() && unread.work > 0;
            outcome.unread = is_some.then_some(unread);
        }
    }
    // the look for the codes with no margin on a dark ground is one more: the
    // others are not left out because it was
    #[cfg(feature = "engine-qr-grid")]
    {
        outcome.cut |= late;
    }

    outcome
}

/// The reads of rxing's that one pass asks about, at most ([`standing`]).
#[cfg(feature = "engine-qr-grid")]
const MOST_ASKED: usize = 16;

/// Where the QR Codes lie that rxing read, among those with a pattern `left`:
/// what the look for the codes on surfaces that are not flat leaves aside. A
/// code whose read spends the Annex B reserve is not one of them. The walk
/// refuses that read ([`crate::rescue::Margin`], 07-pipeline § Acceptance),
/// and one of the same code with its modules at their places may keep the
/// reserve. The margin is the one the walk would measure; it stays with the
/// read, and the walk measures none of zero or more again.
#[cfg(feature = "engine-qr-grid")]
fn standing(
    luma: &LumaImage,
    reads: &mut [RawDetection],
    left: &qr_grids::Left<'_>,
) -> Vec<[Point; 4]> {
    let plane = locate::Binarized::of(luma);
    let mut standing = Vec::new();
    let mut asked = 0;
    for read in reads {
        if read.engine != EngineKind::Rxing || read.symbology != Symbology::QrCode {
            continue;
        }
        let Some(code) = read.location.filter(|code| left.holds(code)) else {
            continue;
        };
        if asked < MOST_ASKED
            && let Some(hint) = read.locate.as_ref().and_then(LocateHint::for_margin)
        {
            asked += 1;
            let located = run_isolated(|| locate::locate_in(&plane, &hint, &read.raw).0);
            if let Some(Located::Parsed { margin, .. }) = located {
                read.margin = crate::rescue::Margin::Known(margin);
                if margin < 0 {
                    continue;
                }
            }
        }
        standing.push(code);
    }
    standing
}

/// What one reader answered a probe ([`probe`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Probe {
    /// The reader made a read the caller accepts.
    pub(crate) accepted: bool,
    /// Decoder panics caught in the pass.
    pub(crate) panics: u8,
    /// `ends` ended the pass before it made such a read: whether it makes
    /// one is unknown.
    pub(crate) cut: bool,
}

/// The readers of a pass restricted to `symbology` — those of
/// `decode_filtered(luma, FormatFilter::Only(symbology))`: rxing for every
/// symbology, `qr_grid` beside it for QR Code.
pub(crate) fn probe_readers(symbology: Symbology) -> &'static [EngineKind] {
    if symbology == Symbology::QrCode {
        &[EngineKind::Rxing, EngineKind::QrGrid]
    } else {
        &[EngineKind::Rxing]
    }
}

/// Whether `reader`'s pass restricted to `symbology` makes a read `admits`
/// accepts — one reader's share of the question a score cell or an envelope
/// probe asks, which keeps nothing else of the pass. Over
/// [`probe_readers`] the answer is that of
/// `decode_filtered(luma, FormatFilter::Only(symbology))` for a code that
/// lies flat, in a light margin: a read one of them makes is accepted or none
/// is. The grid reader follows no curved surface here, and looks for no
/// finder pattern by its light ring alone: a cell asks how far a code is from
/// being lost to a reader of flat grids in their margin, and what is recovered
/// past that point is no margin of the code. Only the work differs: the caller
/// picks the order and stops at the first accepted read, rxing's pass ends
/// at that read, and either where `ends` ends it. A reader the build lacks, or
/// one that does not read `symbology`, accepts nothing; a decoder panic is
/// caught, counted, and a read not made.
pub(crate) fn probe(
    luma: &LumaImage,
    symbology: Symbology,
    reader: EngineKind,
    admits: &dyn Fn(&RawDetection) -> bool,
    ends: Ends<'_>,
) -> Probe {
    let mut panics = 0u8;
    let answer = match reader {
        #[cfg(feature = "engine-rxing")]
        EngineKind::Rxing => {
            let reach = multi_reader::Reach::new(ends);
            let accepted = run_engine(&mut panics, || {
                #[cfg(test)]
                inject_probe_panic(FormatFilter::Only(symbology));
                rxing_engine::probe(luma, symbology, admits, &reach)
            });
            panics = panics.saturating_add(reach.panics());
            accepted.map(|accepted| (accepted, reach.cut()))
        }
        // grids are those of QR Codes alone
        #[cfg(feature = "engine-qr-grid")]
        EngineKind::QrGrid if symbology == Symbology::QrCode => run_engine(&mut panics, || {
            let pass = qr_grid_engine::decode_within(luma, ends);
            (pass.found.iter().any(admits), pass.cut)
        }),
        _ => None,
    };
    let (accepted, cut) = answer.unwrap_or_default();
    Probe {
        accepted,
        panics,
        cut: cut && !accepted,
    }
}

/// What the rows of `band` read in the symbology of the linear read `beside`
/// which they lie, the way it was read: from their end toward their start when
/// `backward`, as light bars on a dark ground when it is `inverted`, with
/// light added where they leave the picture when it is `cropped`. A decoder
/// panic is caught and added to `panics`, and the band reads nothing; so does
/// every band in a build without rxing, whose linear readers are the
/// scanner's only ones.
pub(crate) fn rows_read(
    band: &LumaImage,
    beside: &RawDetection,
    backward: bool,
    panics: &mut u8,
) -> SecondLines {
    #[cfg(feature = "engine-rxing")]
    {
        let mut caught = 0u8;
        let read = run_engine(&mut caught, || {
            #[cfg(test)]
            inject_probe_panic(FormatFilter::Only(beside.symbology));
            rxing_engine::rows_read(band, beside, backward)
        });
        *panics = panics.saturating_add(caught);
        read.unwrap_or(SecondLines::Nothing)
    }
    #[cfg(not(feature = "engine-rxing"))]
    {
        let _ = (band, beside, backward, panics);
        SecondLines::Nothing
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::cast_precision_loss)]

    use super::*;
    use crate::input::LumaImage;
    use crate::report::{Charset, EcLevel, EngineKind};

    /// Render a QR to luma bytes module-by-module (no image-crate coupling):
    /// `scale` px per module + 4-module quiet zone. Returns the symbol version.
    fn qr_luma(content: &[u8], ec: qrcode::EcLevel, scale: u32) -> (LumaImage, u8) {
        let code = qrcode::QrCode::with_error_correction_level(content, ec).unwrap();
        let modules = code.width();
        let colors = code.to_colors();
        let qz = 4u32;
        let side = (u32::try_from(modules).unwrap() + 2 * qz) * scale;
        let mut data = vec![255u8; (side * side) as usize];
        for my in 0..modules {
            for mx in 0..modules {
                if colors[my * modules + mx] == qrcode::Color::Dark {
                    for dy in 0..scale {
                        for dx in 0..scale {
                            let x = (u32::try_from(mx).unwrap() + qz) * scale + dx;
                            let y = (u32::try_from(my).unwrap() + qz) * scale + dy;
                            data[(y * side + x) as usize] = 0;
                        }
                    }
                }
            }
        }
        let version = match code.version() {
            qrcode::Version::Normal(v) => u8::try_from(v).unwrap(),
            qrcode::Version::Micro(_) => 0,
        };
        (LumaImage::new(data, side, side), version)
    }

    /// The texts rxing read on a page of codes side by side under `ends`,
    /// and whether the pass was cut. The scanner's own reader, which asks
    /// `ends` too, is left out.
    #[cfg(feature = "engine-rxing")]
    fn read_on_a_sheet(ends: Ends<'_>) -> (std::collections::BTreeSet<Vec<u8>>, bool) {
        let page = sheet_of_qr_codes(6);
        let pass = |_: &EngineOutcome| Some(RxingPass::Whole(FormatFilter::All));
        let outcome = reading_little(&page, || {
            decode_narrowed(&page, FormatFilter::NonQr, ends, pass)
        });
        let rxing = |d: &RawDetection| d.engine == EngineKind::Rxing;
        let reads = outcome.detections.into_iter().filter(rxing);
        (reads.map(|d| d.raw).collect(), outcome.cut)
    }

    #[cfg(feature = "engine-rxing")]
    #[test]
    fn a_pass_past_the_deadline_leaves_the_rest_of_a_page_of_codes() {
        let (whole, cut) = read_on_a_sheet(Ends::NEVER);
        assert!(!cut);
        let (late, cut) = read_on_a_sheet(Ends {
            cancelled: &|| false,
            late: &|| true,
            ..Ends::NEVER
        });
        assert!(cut, "the pass went on past the deadline");
        assert!(!late.is_empty(), "what was read until then is kept");
        assert!(late.is_subset(&whole) && late.len() < whole.len());
    }

    /// The scanner's own reader says that it was cut, to a pass and to a
    /// probe: what it did not read is unknown, not absent.
    #[cfg(feature = "engine-qr-grid")]
    #[test]
    fn a_cancelled_pass_of_the_grid_reader_says_it_was_cut() {
        let page = sheet_of_qr_codes(6);
        let cancelled = Ends {
            cancelled: &|| true,
            ..Ends::NEVER
        };
        let any = |_: &RawDetection| true;
        for (ends, read) in [(Ends::NEVER, true), (cancelled, false)] {
            let only = FormatFilter::Only(Symbology::QrCode);
            let pass = decode_narrowed(&page, only, ends, |ours| {
                assert_eq!((!ours.detections.is_empty(), ours.cut), (read, !read));
                None
            });
            assert_eq!((!pass.detections.is_empty(), pass.cut), (read, !read));
            let made = probe(&page, Symbology::QrCode, EngineKind::QrGrid, &any, ends);
            assert_eq!((made.accepted, made.cut), (read, !read));
        }
    }

    #[test]
    fn a_scan_is_overdue_a_second_past_its_deadline() {
        let now = Instant::now();
        let ago = |seconds| now.checked_sub(Duration::from_secs(seconds));
        assert!(!overdue(None), "a scan without a budget never is");
        assert!(!overdue(now.checked_add(Duration::from_secs(600))));
        for deadline in [ago(1), ago(2)] {
            // `None`: a machine started less than that ago
            assert!(deadline.is_none() || overdue(deadline));
        }
    }

    /// The look for bent codes leaves aside what rxing read, and QR Codes
    /// alone: a code of ours is known already, and one of another symbology
    /// may lie across the patterns of a QR Code that nobody read.
    #[cfg(all(feature = "engine-qr-grid", feature = "engine-rxing"))]
    #[test]
    fn only_the_qr_codes_that_rxing_read_are_left_aside() {
        let (whole, _) = qr_luma(b"left aside", qrcode::EcLevel::L, 6);
        let found = decode_filtered(&whole, FormatFilter::Only(Symbology::QrCode)).detections;
        let read = found.into_iter().find(|d| d.location.is_some()).unwrap();
        // the same code without what it says: its patterns stay
        let (side, eight) = (whole.width() as usize, (4 + 8) * 6);
        let mut pixels = whole.data().to_vec();
        for (at, light) in pixels.iter_mut().enumerate() {
            let (x, y) = (at % side, at / side);
            let far = |at: usize| at >= side - eight;
            let corner = (x < eight || far(x)) && (y < eight || far(y)) && !(far(x) && far(y));
            if !corner {
                *light = 255;
            }
        }
        let page = LumaImage::new(pixels, whole.width(), whole.height());
        let black = qr_grid_engine::binarize(&page);
        for (engine, symbology, aside) in [
            (EngineKind::Rxing, Symbology::QrCode, 1),
            (EngineKind::QrGrid, Symbology::QrCode, 0),
            (EngineKind::Rxing, Symbology::DataMatrix, 0),
        ] {
            let mut one = read.clone();
            (one.engine, one.symbology, one.locate) = (engine, symbology, None);
            let image = qr_grids::Bitmap::new(side, &black);
            let (pass, left) = qr_grid_engine::read_flat(image, Ends::NEVER);
            assert!(pass.found.is_empty());
            let corners = standing(&page, &mut [one], &left);
            assert_eq!(corners.len(), aside, "{engine:?}, {symbology:?}");
        }
    }

    /// What rxing reads of a version 1-L code with the first `wrong` codewords
    /// of its data wrong, on that page.
    #[cfg(all(feature = "engine-qr-grid", feature = "engine-rxing"))]
    fn rxing_reads_with(wrong: usize) -> (LumaImage, RawDetection) {
        let (page, _) = qr_luma(b"left aside", qrcode::EcLevel::L, 6);
        let side = page.width() as usize;
        assert_eq!(side, (21 + 8) * 6);
        let mut pixels = page.data().to_vec();
        for word in 0..wrong {
            // the low corner of each: four rows of the last two columns
            let (x, y) = ((4 + 20) * 6, (4 + 20 - 4 * word) * 6);
            for at in (y..y + 6).flat_map(|y| (x..x + 6).map(move |x| y * side + x)) {
                pixels[at] = 255 - pixels[at];
            }
        }
        let page = LumaImage::new(pixels, page.width(), page.height());
        let found = decode_filtered(&page, FormatFilter::Only(Symbology::QrCode)).detections;
        let of_rxing = |read: &RawDetection| read.engine == EngineKind::Rxing;
        let mut read = found.into_iter().find(of_rxing).unwrap();
        read.margin = crate::rescue::Margin::Unknown;
        (page, read)
    }

    /// What [`standing`] keeps of `reads`, with the patterns of that code left:
    /// they are looked for on the same page without what the code says.
    #[cfg(all(feature = "engine-qr-grid", feature = "engine-rxing"))]
    fn aside(page: &LumaImage, reads: &mut [RawDetection]) -> usize {
        let side = page.width() as usize;
        let (near, far) = ((4 + 8) * 6, side - (4 + 8) * 6);
        let mut blank = page.data().to_vec();
        for (at, light) in blank.iter_mut().enumerate() {
            let (x, y) = (at % side, at / side);
            let pattern = (x < near || x >= far) && (y < near || y >= far) && (x < far || y < far);
            if !pattern {
                *light = 255;
            }
        }
        let inked = qr_grid_engine::binarize(&LumaImage::new(blank, page.width(), page.height()));
        let (_, left) = qr_grid_engine::read_flat(qr_grids::Bitmap::new(side, &inked), Ends::NEVER);
        standing(page, reads, &left).len()
    }

    /// Seven parity codewords, three of them in reserve: a read may correct two
    /// and still keep it whole. The one that corrects three has spent it, and
    /// the code is looked for again.
    #[cfg(all(feature = "engine-qr-grid", feature = "engine-rxing"))]
    #[test]
    fn a_read_that_keeps_its_reserve_to_the_last_is_left_aside() {
        for (wrong, margin, kept) in [(0, 2, 1), (1, 1, 1), (2, 0, 1), (3, -1, 0)] {
            let (page, read) = rxing_reads_with(wrong);
            let mut reads = [read];
            assert_eq!(aside(&page, &mut reads), kept, "{wrong} wrong");
            assert_eq!(reads[0].margin, crate::rescue::Margin::Known(margin));
        }
    }

    /// The margin is asked of sixteen reads of one pass and of no other: each
    /// question goes over a whole code again.
    #[cfg(all(feature = "engine-qr-grid", feature = "engine-rxing"))]
    #[test]
    fn a_pass_asks_the_margin_of_sixteen_reads() {
        let (page, read) = rxing_reads_with(0);
        let mut reads = vec![read; 20];
        assert_eq!(aside(&page, &mut reads), 20);
        let known = |read: &RawDetection| matches!(read.margin, crate::rescue::Margin::Known(_));
        let asked: Vec<bool> = reads.iter().map(known).collect();
        assert_eq!(asked, [[true; 16].as_slice(), &[false; 4]].concat());
    }

    #[cfg(feature = "engine-rxing")]
    #[test]
    fn a_cancelled_pass_ends_at_its_next_region() {
        // cancelled while the image is read for the first time, then before
        for (from, reads) in [(2, 1), (1, 0)] {
            let asked = std::cell::Cell::new(0);
            let (read, cut) = read_on_a_sheet(Ends {
                cancelled: &|| {
                    asked.set(asked.get() + 1);
                    asked.get() >= from
                },
                ..Ends::NEVER
            });
            assert!(cut);
            assert_eq!(read.len(), reads, "cancelled at question {from}");
            // once a walk past that: the readers of a pass are three walks
            assert!(asked.get() <= from + 2, "asked {} times", asked.get());
        }
    }

    #[cfg(feature = "engine-rxing")]
    #[test]
    fn rxing_decodes_utf8_qr_with_text_and_ec() {
        let payload = "héllo → 🦋";
        let (luma, _) = qr_luma(payload.as_bytes(), qrcode::EcLevel::Q, 4);
        let outcome = decode_all(&luma);
        let d = outcome
            .detections
            .iter()
            .find(|d| d.engine == EngineKind::Rxing)
            .expect("rxing must decode a clean generated QR");
        let (text, _) = charset::resolve(&d.raw);
        assert_eq!(text, payload);
        assert_eq!(d.raw, payload.as_bytes());
        assert_eq!(d.ec, Some(EcLevel::Q));
        assert_eq!(outcome.panics, 0);
    }

    /// The engines of each read of `outcome`, in order.
    #[cfg(all(feature = "engine-rxing", feature = "engine-qr-grid"))]
    fn engines(outcome: &EngineOutcome) -> Vec<EngineKind> {
        outcome.detections.iter().map(|d| d.engine).collect()
    }

    #[cfg(all(feature = "engine-rxing", feature = "engine-qr-grid"))]
    #[test]
    fn a_narrowed_pass_runs_qr_grid_first_and_keeps_rxings_reads_first() {
        let (luma, version) = qr_luma(b"https://qrcode-ai.com/narrowed", qrcode::EcLevel::M, 4);
        let passes = || RXING_PASSES.with(|passes| passes.borrow_mut().replace(Vec::new()));
        RXING_PASSES.with(|passes| passes.replace(Some(Vec::new())));
        let mut seen = None;
        let without = RxingPass::WithoutExpanded(FormatFilter::All);
        let narrowed = decode_narrowed(&luma, FormatFilter::All, Ends::NEVER, |qr_grid| {
            seen = Some((engines(qr_grid), qr_grid.rescue.len(), qr_grid.panics));
            Some(without)
        });
        // the question sees qr_grid's pass alone, before rxing runs
        assert_eq!(seen, Some((vec![EngineKind::QrGrid], 0, 0)));
        assert_eq!(passes(), Some(vec![without]));
        assert_eq!(engines(&narrowed), [EngineKind::Rxing, EngineKind::QrGrid]);
        let qr_grid = &narrowed.detections[1];
        assert_eq!(qr_grid.version, Some(version));
        // the grid's modules beside its corners: 17 + 4 × version
        let modules = qr_grid.matrix_region.and_then(|region| region.grid);
        let modules = modules.map(|grid| grid.modules);
        assert_eq!(modules, Some(17 + 4 * u16::from(version)));
        // answered with the filter itself, it is decode_filtered's pass
        let all = RxingPass::Whole(FormatFilter::All);
        let whole = decode_narrowed(&luma, FormatFilter::All, Ends::NEVER, |_| Some(all));
        assert_eq!(passes(), Some(vec![all]));
        assert_eq!(
            format!("{:?}", whole.detections),
            format!("{:?}", decode_filtered(&luma, FormatFilter::All).detections)
        );
        assert_eq!(passes(), Some(vec![all]));
        // without its DataBar Expanded pass, the QR Code reads as before
        assert_eq!(
            format!("{:?}", narrowed.detections),
            format!("{:?}", whole.detections)
        );
        // answered nothing, rxing does not run
        let alone = decode_narrowed(&luma, FormatFilter::All, Ends::NEVER, |_| None);
        assert_eq!(passes(), Some(Vec::new()));
        assert_eq!(engines(&alone), [EngineKind::QrGrid]);
        // a filter qr_grid does not read asks with nothing seen
        let mut seen = None;
        let other = decode_narrowed(&luma, FormatFilter::NonQr, Ends::NEVER, |qr_grid| {
            seen = Some(qr_grid.detections.len());
            None
        });
        assert_eq!(seen, Some(0));
        assert_eq!(engines(&other), Vec::<EngineKind>::new());
        RXING_PASSES.with(|passes| passes.replace(None));
    }

    #[cfg(feature = "engine-qr-grid")]
    #[test]
    fn a_reader_probed_for_a_symbology_it_does_not_read_accepts_nothing() {
        // qr_grid reads QR Code alone: probed for another symbology over a QR
        // Code it reads, it makes no pass
        let (luma, _) = qr_luma(b"read by grid", qrcode::EcLevel::M, 6);
        let any = |_: &RawDetection| true;
        assert!(
            probe(
                &luma,
                Symbology::QrCode,
                EngineKind::QrGrid,
                &any,
                Ends::NEVER
            )
            .accepted,
            "precondition: qr_grid reads the symbol"
        );
        for symbology in [
            Symbology::MicroQrCode,
            Symbology::DataMatrix,
            Symbology::Code128,
        ] {
            let made = probe(&luma, symbology, EngineKind::QrGrid, &any, Ends::NEVER);
            assert!(!made.accepted, "{symbology:?}");
            assert_eq!(made.panics, 0, "{symbology:?}");
        }
    }

    #[cfg(feature = "engine-rxing")]
    #[test]
    fn non_qr_completion_does_not_repeat_either_qr_engine() {
        let (luma, _) = qr_luma(b"already read by the pyramid", qrcode::EcLevel::M, 6);
        let outcome = decode_filtered(&luma, FormatFilter::NonQr);
        assert!(outcome.detections.is_empty());
        assert!(outcome.rescue.is_empty());
        assert!(outcome.refused.is_empty());
        assert_eq!(outcome.panics, 0);
    }

    #[cfg(feature = "engine-qr-grid")]
    #[test]
    fn qr_grid_provides_geometry_version_ec_mask() {
        let (luma, version) = qr_luma(b"https://qrcode-ai.com/scan", qrcode::EcLevel::Q, 4);
        let outcome = decode_all(&luma);
        let d = outcome
            .detections
            .iter()
            .find(|d| d.engine == EngineKind::QrGrid)
            .expect("qr_grid must decode a clean generated QR");
        assert_eq!(d.version, Some(version));
        assert_eq!(d.ec, Some(EcLevel::Q), "qr_grid ecc_level 0-3 mapping");
        let mask = d.mask.expect("qr_grid reports the mask");
        assert!(mask <= 7, "mask {mask}");
        let corners = d.corners.expect("qr_grid reports bounds");
        let side = luma.width() as f32;
        for p in corners {
            assert!(
                p.x >= 0.0 && p.x < side && p.y >= 0.0 && p.y < side,
                "{p:?}"
            );
        }
    }

    #[cfg(feature = "engine-qr-grid")]
    #[test]
    fn qr_grid_ec_mapping_pinned_on_l_too() {
        let (luma, _) = qr_luma(b"ec level L pin", qrcode::EcLevel::L, 4);
        let outcome = decode_all(&luma);
        let d = outcome
            .detections
            .iter()
            .find(|d| d.engine == EngineKind::QrGrid)
            .expect("decode");
        assert_eq!(d.ec, Some(EcLevel::L));
    }

    #[cfg(all(feature = "engine-rxing", feature = "engine-qr-grid"))]
    #[test]
    fn engines_agree_on_raw_payload_bytes() {
        let payload = "parity check 1234";
        let (luma, _) = qr_luma(payload.as_bytes(), qrcode::EcLevel::M, 4);
        let outcome = decode_all(&luma);
        let rxing_raw = outcome
            .detections
            .iter()
            .find(|d| d.engine == EngineKind::Rxing)
            .map(|d| d.raw.clone())
            .expect("rxing");
        let qr_grid_raw = outcome
            .detections
            .iter()
            .find(|d| d.engine == EngineKind::QrGrid)
            .map(|d| d.raw.clone())
            .expect("qr_grid");
        assert_eq!(rxing_raw, qr_grid_raw);
        assert_eq!(rxing_raw, payload.as_bytes());
    }

    #[cfg(feature = "engine-qr-grid")]
    #[test]
    fn latin1_byte_mode_payload_resolves_via_raw_path() {
        // "Éé" in windows-1252 — invalid UTF-8, which a decode to text loses.
        let (luma, _) = qr_luma(&[0xC9, 0xE9], qrcode::EcLevel::M, 4);
        let outcome = decode_all(&luma);
        let d = outcome
            .detections
            .iter()
            .find(|d| d.engine == EngineKind::QrGrid)
            .expect("qr_grid must decode byte-mode latin1");
        assert_eq!(d.raw, vec![0xC9, 0xE9]);
        let (text, cs) = charset::resolve(&d.raw);
        assert_eq!(text, "Éé");
        assert_eq!(cs, Charset::Latin1);
    }

    #[test]
    fn charset_resolution_order_utf8_sjis_latin1() {
        let (t, c) = charset::resolve("plain ascii".as_bytes());
        assert_eq!((t.as_str(), c), ("plain ascii", Charset::Utf8));

        let (t, c) = charset::resolve("héllo🦋".as_bytes());
        assert_eq!((t.as_str(), c), ("héllo🦋", Charset::Utf8));

        // こんにちは in Shift-JIS
        let sjis: &[u8] = &[0x82, 0xB1, 0x82, 0xF1, 0x82, 0xC9, 0x82, 0xBF, 0x82, 0xCD];
        let (t, c) = charset::resolve(sjis);
        assert_eq!((t.as_str(), c), ("こんにちは", Charset::ShiftJis));

        let (t, c) = charset::resolve(&[0xC9, 0xE9]);
        assert_eq!((t.as_str(), c), ("Éé", Charset::Latin1));
    }

    #[cfg(all(feature = "engine-rxing", feature = "engine-qr-grid"))]
    #[test]
    fn stress_cells_match_by_content_key_not_by_text() {
        // A stress cell survives when an engine hit carries the scored
        // CONTENT. Every hit of an ECI-4 [A1] symbol — clean, rotated,
        // blurred, from either engine, located or only signalled — is
        // admitted by the detection's key, while its heuristic text ('¡')
        // differs from the detection's ('Ą'), and an unmarked [A1] hit is
        // refused. (The cell matcher compares `ContentKey::admits`.)
        let symbol = |eci: bool| {
            crate::rescue::test_symbols::from_segments(
                qrcode::Version::Normal(3),
                qrcode::EcLevel::M,
                |b| {
                    if eci {
                        b.push_eci_designator(4)?;
                    }
                    b.push_byte_data(&[0xA1])
                },
            )
        };
        let key = content::ContentKey {
            raw: vec![0xA1],
            eci: EciEvidence::Located(vec![content::EciMark { value: 4, start: 0 }]),
            fnc1: Fnc1::None,
        };
        let reading = content::read(
            &key.raw,
            &key.eci,
            &Segments::NotObserved,
            EngineReading::None,
            true,
        );
        assert_eq!(reading.text, "\u{104}");
        let luma = symbol(true);
        let cells = [
            luma.clone(),
            crate::score::warp::rotate(&luma, 20.0),
            crate::transform::gaussian_blur(&luma, 1.5),
        ];
        for (i, cell) in cells.iter().enumerate() {
            let outcome = decode_filtered(cell, FormatFilter::Only(Symbology::QrCode));
            assert!(!outcome.detections.is_empty(), "cell {i} decodes");
            for d in &outcome.detections {
                assert!(key.admits(d), "cell {i} {:?}: {:?}", d.engine, d.eci);
                assert_eq!(charset::resolve(&d.raw).0, "¡");
            }
        }
        let unmarked = decode_filtered(&symbol(false), FormatFilter::Only(Symbology::QrCode));
        assert!(!unmarked.detections.is_empty());
        assert!(unmarked.detections.iter().all(|d| !key.admits(d)));
    }

    /// The synthetic symbols `drawn`, each at its place, on a white page.
    #[cfg(feature = "engine-rxing")]
    fn page_of(drawn: &[(&str, usize, usize)], width: usize, height: usize) -> Vec<u8> {
        let mut page = vec![255_u8; width * height];
        for &(name, left, top) in drawn {
            let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/symbology");
            let symbol = image::open(format!("{folder}/{name}")).unwrap().to_luma8();
            let side = usize::try_from(symbol.width()).unwrap();
            for (y, row) in symbol.as_raw().chunks_exact(side).enumerate() {
                page[(top + y) * width + left..][..side].copy_from_slice(row);
            }
        }
        page
    }

    #[test]
    #[cfg(feature = "engine-rxing")]
    fn a_symbol_whose_reader_panics_hides_no_other_symbol() {
        // the Telepen reader fails on every read: the EAN-13 above and the
        // Data Matrix below, which the same pass reads, stay read
        let (width, height) = (900, 700);
        let page = page_of(
            &[
                ("ean13.png", 290, 20),
                ("telepen.png", 60, 260),
                ("datamatrix.png", 350, 450),
            ],
            width,
            height,
        );
        let page = LumaImage::new(page, 900, 700);
        let read = |outcome: &EngineOutcome| {
            [Symbology::Ean13, Symbology::Telepen, Symbology::DataMatrix]
                .map(|symbology| outcome.detections.iter().any(|d| d.symbology == symbology))
        };
        let whole = decode_filtered(&page, FormatFilter::All);
        assert_eq!((read(&whole), whole.panics), ([true; 3], 0));
        let broken = multi_reader::while_broken(rxing::BarcodeFormat::TELEPEN, || {
            decode_filtered(&page, FormatFilter::All)
        });
        assert!(broken.panics > 0, "the reader failed");
        assert_eq!(read(&broken), [true, false, true]);
    }

    #[test]
    fn panics_are_isolated_not_propagated() {
        let caught: Option<u8> = run_isolated(|| panic!("engine exploded"));
        assert!(caught.is_none());
        let fine = run_isolated(|| 7u8);
        assert_eq!(fine, Some(7));
    }

    #[test]
    fn run_engine_tallies_each_isolated_panic_by_exactly_one() {
        // Pins the `EngineOutcome::panics` counter that `decode_filtered`
        // threads for both engines (mod.rs `*panics += 1`). Traps the shard-0
        // survivors: `+=` → `-=` (0u8 - 1 underflows → the pass panics, the
        // isolation contract broken) and `+=` → `*=` (0 * 1 stays 0, a caught
        // panic goes unrecorded). A clean pass must NOT touch the counter, and
        // a second panic must ACCUMULATE — pinning `+=` (not `=`) and step 1.
        let mut panics = 0u8;

        let ok = run_engine(&mut panics, || 7u8);
        assert_eq!(ok, Some(7), "a surviving engine returns its value");
        assert_eq!(panics, 0, "a clean pass tallies nothing");

        let boom: Option<u8> = run_engine(&mut panics, || panic!("engine exploded"));
        assert!(boom.is_none(), "an isolated panic yields None");
        assert_eq!(panics, 1, "one caught panic is exactly one tally");

        let again: Option<u8> = run_engine(&mut panics, || panic!("engine exploded again"));
        assert!(again.is_none());
        assert_eq!(panics, 2, "a second caught panic accumulates (+=, not =)");
    }

    #[test]
    fn a_port_read_names_a_content() {
        // ECI 1000000 + "abc": the port signals a designator
        let signalled = PortRead {
            bytes: b"abc".to_vec(),
            signalled: true,
            fnc1: Fnc1::None,
        };
        assert_eq!(
            port_key(signalled.clone()),
            ContentKey {
                raw: b"abc".to_vec(),
                eci: EciEvidence::Signalled,
                fnc1: Fnc1::None,
            }
        );
        let plain = PortRead {
            signalled: false,
            fnc1: Fnc1::Second,
            ..signalled
        };
        assert_eq!(port_key(plain).eci, EciEvidence::NoEci);
    }

    // ── footprint coordinates (spec/01 § Occurrences) ───────────────────
    //
    // Edge convention: pixel (i, j) spans [i, i+1) × [j, j+1). The truth
    // comes from the pixels of clean renders (two grey levels, whole-pixel
    // modules), never from a reader.

    /// The validated footprints every engine measures on `luma`.
    #[cfg(feature = "engine-rxing")]
    fn footprints(luma: &LumaImage) -> Vec<(EngineKind, Symbology, occurrence::Footprint)> {
        decode_all(luma)
            .detections
            .into_iter()
            .map(|d| {
                let footprint = d.footprint.validated((luma.width(), luma.height()));
                (d.engine, d.symbology, footprint)
            })
            .collect()
    }

    /// A committed fixture as luma, turned clockwise by `quarters` quarter
    /// turns.
    #[cfg(feature = "engine-rxing")]
    fn turned(bytes: &[u8], quarters: u8) -> LumaImage {
        let image = image::load_from_memory(bytes).unwrap().to_luma8();
        let image = match quarters % 4 {
            0 => image,
            1 => image::imageops::rotate90(&image),
            2 => image::imageops::rotate180(&image),
            _ => image::imageops::rotate270(&image),
        };
        let (width, height) = image.dimensions();
        LumaImage::new(image.into_raw(), width, height)
    }

    /// `luma` mirrored left to right when `turn` ≥ 4, then turned clockwise
    /// `turn % 4` quarter turns — with the motion of a point (pixel edges
    /// at integers) under the same transformation.
    #[cfg(all(feature = "engine-rxing", feature = "engine-qr-grid"))]
    fn oriented(luma: &LumaImage, turn: u8) -> (LumaImage, impl Fn((f32, f32)) -> (f32, f32)) {
        let (width, height) = (luma.width(), luma.height());
        let image = image::GrayImage::from_raw(width, height, luma.data().to_vec()).unwrap();
        let image = if turn >= 4 {
            image::imageops::flip_horizontal(&image)
        } else {
            image
        };
        let image = match turn % 4 {
            0 => image,
            1 => image::imageops::rotate90(&image),
            2 => image::imageops::rotate180(&image),
            _ => image::imageops::rotate270(&image),
        };
        let (w, h) = (width as f32, height as f32);
        let motion = move |(x, y): (f32, f32)| {
            let x = if turn >= 4 { w - x } else { x };
            match turn % 4 {
                0 => (x, y),
                1 => (h - y, x),
                2 => (w - x, h - y),
                _ => (y, w - x),
            }
        };
        let (width, height) = image.dimensions();
        (LumaImage::new(image.into_raw(), width, height), motion)
    }

    #[cfg(all(feature = "engine-rxing", feature = "engine-qr-grid"))]
    #[test]
    fn qr_quads_are_the_symbols_outer_corners_from_either_engine_in_every_orientation() {
        // the corners clockwise from the symbol's origin (module (0,0)), in
        // all eight orientations: qr_grid's anchor is undone (grid_anchor), rxing
        // needs nothing
        for scale in [3u32, 4, 5, 6, 7, 8, 11] {
            for content in [&b"PROBE"[..], b"https://qrc-ai.com/occurrence-probe-longer"] {
                let code = qrcode::QrCode::with_error_correction_level(content, qrcode::EcLevel::M)
                    .unwrap();
                let (upright, _) = qr_luma(content, qrcode::EcLevel::M, scale);
                let edge = (4 * scale) as f32;
                let far = edge + (u32::try_from(code.width()).unwrap() * scale) as f32;
                for turn in 0..8u8 {
                    let (luma, motion) = oriented(&upright, turn);
                    let corners = [(edge, edge), (far, edge), (far, far), (edge, far)].map(&motion);
                    let want = if turn >= 4 {
                        [corners[0], corners[3], corners[2], corners[1]]
                    } else {
                        corners
                    };
                    let mut measured = Vec::new();
                    for (engine, _, footprint) in footprints(&luma) {
                        if footprint.kind != occurrence::Kind::Quad {
                            continue;
                        }
                        for (got, (x, y)) in footprint.points.iter().zip(want) {
                            assert!(
                                (got.x - x).abs() <= 0.01 && (got.y - y).abs() <= 0.01,
                                "scale {scale} turn {turn} {engine:?}: {:?} vs {want:?}",
                                footprint.points
                            );
                        }
                        measured.push(engine);
                    }
                    assert!(
                        measured.contains(&EngineKind::Rxing)
                            && measured.contains(&EngineKind::QrGrid),
                        "scale {scale} turn {turn}: {measured:?}"
                    );
                }
            }
        }
    }

    /// Whether `c` is the centre of a pixel row or column.
    #[cfg(feature = "engine-rxing")]
    fn on_centre(c: f32) -> bool {
        (c - c.floor() - 0.5).abs() < 1e-4
    }

    #[cfg(feature = "engine-rxing")]
    #[test]
    fn linear_reads_are_measured_on_their_patterns_upright_reversed_and_rotated() {
        // Code 128 `STOCK-4827`, 498 × 310, 3 px modules from x = 48 to 450:
        // rxing measures the centre of the start pattern (48 + 5.5 modules)
        // and of the stop character's first eleven modules (450 - 7.5
        // modules), on the centre of the row it read. Turned a quarter, a
        // half or three quarters, the same pixels move with the image: the
        // reversed (180), rotated (270) and both (90) readings
        const CODE128: &[u8] =
            include_bytes!("../../../../fixtures/symbology/code128-stock-4827.png");
        // EAN-13, 3 px modules: the guard centres, [17, 26) and [293, 302)
        const EAN13: &[u8] = include_bytes!("../../../../fixtures/symbology/ean13.png");
        let width = 498.0_f32;
        let along = [64.5_f32, 427.5];
        for quarters in 0..4u8 {
            let luma = turned(CODE128, quarters);
            let reads: Vec<_> = footprints(&luma)
                .into_iter()
                .filter(|(_, symbology, _)| *symbology == Symbology::Code128)
                .collect();
            assert!(!reads.is_empty(), "turn {quarters}");
            let want = if quarters < 2 {
                along
            } else {
                [width - along[1], width - along[0]]
            };
            for (_, _, footprint) in reads {
                assert_eq!(footprint.kind, occurrence::Kind::Segment, "turn {quarters}");
                let [a, b] = [footprint.points[0], footprint.points[1]];
                // published in x, then y order
                let (measured, across) = if quarters % 2 == 0 {
                    ([a.x, b.x], [a.y, b.y])
                } else {
                    ([a.y, b.y], [a.x, b.x])
                };
                assert!(
                    (measured[0] - want[0]).abs() <= 0.01 && (measured[1] - want[1]).abs() <= 0.01,
                    "turn {quarters}: {footprint:?}, along {want:?}"
                );
                assert!(
                    (across[0] - across[1]).abs() < 1e-4 && on_centre(across[0]),
                    "turn {quarters}: one scan line on a pixel centre: {footprint:?}"
                );
            }
        }
        let luma = turned(EAN13, 0);
        let reads: Vec<_> = footprints(&luma)
            .into_iter()
            .filter(|(_, symbology, _)| *symbology == Symbology::Ean13)
            .collect();
        assert!(!reads.is_empty(), "the EAN-13 fixture reads");
        for (_, _, footprint) in reads {
            assert_eq!(footprint.kind, occurrence::Kind::Segment);
            let [a, b] = [footprint.points[0], footprint.points[1]];
            assert!(
                (a.x - 21.5).abs() <= 0.01 && (b.x - 297.5).abs() <= 0.01,
                "{footprint:?}"
            );
            assert!((a.y - b.y).abs() < 1e-4 && on_centre(a.y), "{footprint:?}");
        }
    }

    #[cfg(feature = "engine-rxing")]
    #[test]
    fn micro_and_rectangular_qr_quads_are_their_outer_corners_upright() {
        // the truth is the box of the dark pixels: a Micro QR's timing
        // patterns run to its right and bottom edges, an rMQR's along all four
        for (bytes, symbology) in [
            (
                &include_bytes!("../../../../fixtures/symbology/microqr.png")[..],
                Symbology::MicroQrCode,
            ),
            (
                &include_bytes!("../../../../fixtures/symbology/rmqr-url-kanji.png")[..],
                Symbology::RectangularMicroQrCode,
            ),
        ] {
            let luma = turned(bytes, 0);
            let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
            for row in 0..luma.height() {
                for column in 0..luma.width() {
                    if luma.data()[(row * luma.width() + column) as usize] < 128 {
                        (x0, y0) = (x0.min(column), y0.min(row));
                        (x1, y1) = (x1.max(column + 1), y1.max(row + 1));
                    }
                }
            }
            let want = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)].map(|(x, y)| (x as f32, y as f32));
            let quads: Vec<_> = footprints(&luma)
                .into_iter()
                .filter(|(_, s, f)| *s == symbology && f.kind == occurrence::Kind::Quad)
                .collect();
            assert!(!quads.is_empty(), "{symbology:?}");
            for (_, _, footprint) in quads {
                for (got, (x, y)) in footprint.points.iter().zip(want) {
                    assert!(
                        (got.x - x).abs() <= 0.01 && (got.y - y).abs() <= 0.01,
                        "{symbology:?}: {:?} vs {want:?}",
                        footprint.points
                    );
                }
            }
        }
    }

    #[cfg(feature = "engine-rxing")]
    #[test]
    fn databar_limited_is_measured_on_its_outer_bar_edges_in_every_turn() {
        // bwip-js `databarlimited`, 388 × 137, 4 px modules: its first bar
        // starts at x = 48 and its last bar ends at x = 340 (pixels 48 to
        // 339), on rows 48 to 88. The margins are equal (48 px), so every
        // quarter turn puts the two outer edges at 48 and 340 along the
        // bars' axis; a reversed read lists them right to left
        const LIMITED: &[u8] =
            include_bytes!("../../../../fixtures/symbology/databar-limited-gtin.png");
        for quarters in 0..4u8 {
            let luma = turned(LIMITED, quarters);
            let reads: Vec<_> = footprints(&luma)
                .into_iter()
                .filter(|(_, symbology, _)| *symbology == Symbology::DataBarLimited)
                .collect();
            assert!(!reads.is_empty(), "turn {quarters}");
            for (_, _, footprint) in reads {
                assert_eq!(footprint.kind, occurrence::Kind::Segment, "turn {quarters}");
                let [a, b] = [footprint.points[0], footprint.points[1]];
                let (mut along, across) = if quarters % 2 == 0 {
                    ([a.x, b.x], [a.y, b.y])
                } else {
                    ([a.y, b.y], [a.x, b.x])
                };
                along.sort_by(f32::total_cmp);
                let edges = (along[0] - 48.0).abs() <= 0.01 && (along[1] - 340.0).abs() <= 0.01;
                assert!(
                    edges,
                    "turn {quarters}: {footprint:?} is not on the outer bar edges"
                );
                assert!(
                    (across[0] - across[1]).abs() < 1e-4 && on_centre(across[0]),
                    "turn {quarters}: one scan line on a pixel centre: {footprint:?}"
                );
            }
        }
    }

    #[cfg(feature = "engine-rxing")]
    #[test]
    fn databar_finder_points_lie_on_bar_edges_upright_and_upside_down() {
        // a finder's points are the edges of its first and last elements:
        // where the colour of the row changes, read in either direction
        const DATABAR: &[u8] = include_bytes!("../../../../fixtures/symbology/databar-gtin.png");
        const EXPANDED: &[u8] =
            include_bytes!("../../../../fixtures/symbology/databar-expanded-bwipp-regression.png");
        for ((bytes, symbology), quarters) in [
            (DATABAR, Symbology::DataBar),
            (EXPANDED, Symbology::DataBarExpanded),
        ]
        .into_iter()
        .flat_map(|case| [(case, 0u8), (case, 2)])
        {
            let luma = turned(bytes, quarters);
            let reads: Vec<_> = footprints(&luma)
                .into_iter()
                .filter(|(_, s, _)| *s == symbology)
                .collect();
            assert!(!reads.is_empty(), "{symbology:?} turn {quarters}");
            let dark =
                |column: u32, row: u32| luma.data()[(row * luma.width() + column) as usize] < 128;
            for (_, _, footprint) in reads {
                assert_eq!(footprint.kind, occurrence::Kind::Partial, "turn {quarters}");
                for p in &footprint.points {
                    assert!(
                        on_centre(p.y) && p.x.fract().abs() < 1e-4,
                        "turn {quarters}: {p:?}"
                    );
                    #[expect(
                        clippy::cast_possible_truncation,
                        clippy::cast_sign_loss,
                        reason = "validated in-image coordinates"
                    )]
                    let (column, row) = (p.x as u32, p.y.floor() as u32);
                    assert!(
                        column > 0
                            && column < luma.width()
                            && dark(column - 1, row) != dark(column, row),
                        "turn {quarters}: {p:?} lies on no bar edge of {footprint:?}"
                    );
                }
            }
        }
    }

    #[cfg(feature = "engine-rxing")]
    #[test]
    fn matrix_quads_lie_within_a_module_of_the_symbols_corners() {
        /// A fixture, its symbology, the symbol's dark box and its module in
        /// pixels.
        type Case = (&'static [u8], Symbology, (f32, f32, f32, f32), f32);
        let cases: [Case; 3] = [
            (
                include_bytes!("../../../../fixtures/symbology/datamatrix.png"),
                Symbology::DataMatrix,
                (60.0, 60.0, 180.0, 180.0),
                6.0,
            ),
            (
                include_bytes!("../../../../fixtures/symbology/pdf417.png"),
                Symbology::Pdf417,
                (8.0, 8.0, 282.0, 64.0),
                2.0,
            ),
            (
                include_bytes!("../../../../fixtures/symbology/aztec.png"),
                Symbology::Aztec,
                (51.0, 51.0, 189.0, 189.0),
                6.0,
            ),
        ];
        for (bytes, symbology, (x0, y0, x1, y1), module) in cases {
            let luma = turned(bytes, 0);
            let quads: Vec<_> = footprints(&luma)
                .into_iter()
                .filter(|(_, s, f)| *s == symbology && f.kind == occurrence::Kind::Quad)
                .collect();
            assert!(!quads.is_empty(), "{symbology:?}");
            for (_, _, footprint) in quads {
                // clockwise; compare as a set of corners
                for corner in [(x0, y0), (x1, y0), (x1, y1), (x0, y1)] {
                    assert!(
                        footprint.points.iter().any(|p| {
                            (p.x - corner.0).abs() <= module && (p.y - corner.1).abs() <= module
                        }),
                        "{symbology:?}: no corner near {corner:?} in {footprint:?}"
                    );
                }
            }
        }
    }
}
