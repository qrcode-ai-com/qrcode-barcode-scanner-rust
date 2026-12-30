//! Collect, then reconcile (07-pipeline property 6 § Reconciliation).
//!
//! A walk collects reads: every engine hit of every attempt, upgraded by the
//! scanner's own parses (the re-read), and the S5 rescue. Identical reads
//! fold into one. Refusals are records of refused streams — one per stream,
//! wherever and however often it was refused; what they withhold, and what
//! protects a read from them, is evaluated over the whole walk — so
//! retroactively — whenever the walk asks what stands.
//! [`ReadStore::reconcile`] turns what stands into the distinct contents
//! the scanner can tell apart — a function of the read set, never of the
//! order the reads arrived in:
//!
//! 1. per (symbology, raw): located and no-ECI reads with an observed FNC1
//!    position form one detection per (evidence, position); a signalled
//!    read joins the one located detection of its position that contains
//!    it, or the group's signalled detection when there is no located one;
//!    reads with unobserved evidence, then reads with an unobserved
//!    position, join the one agreeing detection that contains them, else
//!    form one detection per published identity;
//! 2. at most [`MAX_DETECTIONS`] are published, QR family first, then by
//!    earliest read.
//!
//! What stands is first weighed by the acceptance (07-pipeline
//! § Acceptance, [`Standing::admits`]): a read of a symbology the readers invent
//! from noise waits for a read of its bytes on a plane of independent
//! scale, and a QR content whose every measured correction margin is
//! negative is refused, its reads of unknown margin with it. A held read
//! stays in the walk — it protects agreeing reads — but it neither settles a
//! stage nor stops S5, and it is never published.

use std::cell::Cell;

#[cfg(all(test, feature = "engine-rxing"))]
use super::Grid;
use super::content::{ContentKey, DoubleByteSpan, EciEvidence, EngineReading, Fnc1, Segments};
use super::identifier::Stated;
use super::occurrence::{self, Observation, Verdict};
use super::{MaskedStream, MatrixRegion, Refusal};
use crate::input::LumaImage;
use crate::report::{EcLevel, EngineKind, Point, Symbology};
use crate::rescue::Margin;

/// Distinct reads a walk reconciles; later distinct reads are counted.
pub(crate) const MAX_DISTINCT_READS: usize = 64;

/// Detections a report publishes — a tile of thousands of micro-QRs is a
/// CPU/report amplifier, not a use case.
pub(crate) const MAX_DETECTIONS: usize = 16;

/// Refused streams a walk remembers for the whole scan: one record per
/// stream, wherever and however often it was refused.
pub(crate) const MAX_REFUSALS: usize = 16;

/// Records past [`MAX_REFUSALS`]: each withholds what was collected up to
/// the latest attempt that refused its stream, then lapses; past them the
/// walk fails closed. The opposite-background walk receives them all.
const MAX_OVERFLOW: usize = MAX_REFUSALS;

/// Distinct places a folded read or a refusal record remembers — distinct
/// symbols: a place whose centre lies inside a recorded one is the same
/// symbol ([`recorded`]). A refusal withholds a read only when every place
/// it was read at lies inside the refused symbol; a record refused at more
/// places withholds wherever its name matches.
const MAX_PLACES: usize = 8;

/// Where a read sits in the walk: its attempt, its source within the
/// attempt ([`source`]) and its index in that source's output.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct Rank {
    /// Attempt index in walk order.
    pub(crate) attempt: u32,
    /// The source within the attempt.
    pub(crate) source: u8,
    /// Index within the source's output.
    pub(crate) index: u32,
}

/// The sources a [`Rank`] orders, within an attempt.
pub(crate) mod source {
    /// rxing's reads.
    pub(crate) const RXING: u8 = 0;
    /// `qr_grid`'s reads.
    pub(crate) const QR_GRID: u8 = 1;
    /// The S5 rescue.
    pub(crate) const RESCUE: u8 = 2;
}

/// What a read measured of its symbol (original image space).
#[derive(Debug, Clone, Default)]
pub(crate) struct Geometry {
    /// Symbol corners (`qr_grid`, the rescue) and whether the attempt that
    /// measured them inverted the symbol photometrically.
    pub(crate) corners: Option<([Point; 4], bool)>,
    /// The verified stream with the version, EC level and mask read from
    /// it — the synthetic-UEC input, adopted as a whole. No stream where the
    /// modules were followed one by one: the errors in it are those of the
    /// walk, and say nothing of the margin the symbol leaves a reader. A read
    /// with a stream is taken before one without.
    pub(crate) stream: Option<(Option<MaskedStream>, u8, EcLevel, u8)>,
    /// An EC level stated without a stream (rxing's port).
    pub(crate) ec: Option<EcLevel>,
}

impl Geometry {
    /// The place in line of a read's stream, of rank `rank`: the smallest is
    /// the one kept. `None` for a read that states no format.
    fn stream_line(&self, rank: Rank) -> Option<(bool, Rank)> {
        let (stream, ..) = self.stream.as_ref()?;
        Some((stream.is_none(), rank))
    }
}

/// One read of the walk.
#[derive(Debug, Clone)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent facts of one read, each folded its own way (`fold`)"
)]
pub(crate) struct Read {
    /// The symbology it was read as.
    pub(crate) symbology: Symbology,
    /// Its bytes, ECI evidence and FNC1 position.
    pub(crate) key: ContentKey,
    /// The Kanji/Hanzi segments a parse of it observed.
    pub(crate) segments: Segments,
    /// The decoding engine's mode-aware reading (rule 1e).
    pub(crate) engine_reading: EngineReading,
    /// Engines that delivered it, each with its earliest rank.
    pub(crate) engines: Vec<(EngineKind, Rank)>,
    /// Its earliest rank.
    pub(crate) rank: Rank,
    /// The last attempt it was read in.
    pub(crate) last_attempt: u32,
    /// The corner points of the symbol it was first read at (internal).
    pub(crate) location: Option<[Point; 4]>,
    /// Every distinct symbol it was read at (at most [`MAX_PLACES`]).
    pub(crate) places: Vec<[Point; 4]>,
    /// Actual outer-corner observations, independent of published geometry,
    /// each with its symbol's grid where a reader measured it.
    /// Three-finder reconstructions never enter this bounded collection.
    pub(crate) matrix_regions: Vec<MatrixRegion>,
    /// The validated footprints its reads measured (original space): the
    /// earliest [`occurrence::MAX_OBSERVATIONS`] distinct ones by rank,
    /// grouped into the published occurrences. Separate from `places`,
    /// which only keep refusals and joins apart.
    pub(crate) observations: Vec<Observation>,
    /// A footprint was left out past [`occurrence::MAX_OBSERVATIONS`].
    pub(crate) observations_dropped: bool,
    /// What it measured.
    pub(crate) geometry: Geometry,
    /// The ranks of the reads its location and geometry parts come from.
    sources: Sources,
    /// The scanner's own parser read its stream.
    pub(crate) parsed: bool,
    /// The best correction margin a read folded into this one measured on
    /// its own received word (`Unknown`: none did).
    pub(crate) margin: Margin,
    /// Its symbology is one the readers invent from noise: it waits for a
    /// read of its bytes on a plane of independent scale (cleared when a
    /// read of it that needs none folds in).
    pub(crate) needs_confirmation: bool,
    /// A read folded into it is a `DataBar` whose linkage flag announces a
    /// composite component (`RawDetection::linked_composite`).
    pub(crate) linked_composite: bool,
    /// The identifiers the reads folded into it stated
    /// (`RawDetection::identifier`).
    pub(crate) identifier: Stated,
    /// The least and the greatest longest side of the planes it was read
    /// on (`None`: none recorded).
    pub(crate) scales: Option<(u32, u32)>,
    /// Every read folded into it is one by the light rings of its patterns
    /// alone ([`ReadStore::wait`]).
    by_light_rings: bool,
}

/// Which read of a fold supplied each part: every part comes from the
/// earliest read that carries it.
#[derive(Debug, Clone, Copy)]
struct Sources {
    location: Rank,
    corners: Rank,
    stream: Rank,
    ec: Rank,
}

impl Read {
    /// A read by `engine` at `rank`.
    pub(crate) fn new(
        symbology: Symbology,
        key: ContentKey,
        engine: EngineKind,
        rank: Rank,
    ) -> Self {
        Self {
            symbology,
            key,
            segments: Segments::NotObserved,
            engine_reading: EngineReading::None,
            engines: vec![(engine, rank)],
            rank,
            last_attempt: rank.attempt,
            location: None,
            places: Vec::new(),
            matrix_regions: Vec::new(),
            observations: Vec::new(),
            observations_dropped: false,
            geometry: Geometry::default(),
            sources: Sources {
                location: rank,
                corners: rank,
                stream: rank,
                ec: rank,
            },
            parsed: false,
            margin: Margin::Unknown,
            needs_confirmation: false,
            linked_composite: false,
            identifier: Stated::Nothing,
            scales: None,
            by_light_rings: false,
        }
    }

    /// The read, made at `location`.
    pub(crate) fn at(mut self, location: Option<[Point; 4]>) -> Self {
        self.location = location;
        self.places = location.into_iter().collect();
        self
    }

    /// The read, as if made in `attempt`.
    fn moved_to(mut self, attempt: u32) -> Self {
        let Sources {
            location,
            corners,
            stream,
            ec,
        } = &mut self.sources;
        let ranks = [&mut self.rank, location, corners, stream, ec];
        let engines = self.engines.iter_mut().map(|(_, rank)| rank);
        for rank in ranks.into_iter().chain(engines) {
            rank.attempt = attempt;
        }
        self.last_attempt = attempt;
        self
    }

    /// Its digits, when it was read as an ITF.
    fn itf(&self) -> Option<&[u8]> {
        (self.symbology == Symbology::Itf).then_some(&self.key.raw)
    }

    /// Same fold identity: identical in symbology, raw, FNC1, evidence,
    /// segments and engine reading.
    fn identical(&self, other: &Self) -> bool {
        self.symbology == other.symbology
            && self.key == other.key
            && self.segments == other.segments
            && self.engine_reading == other.engine_reading
    }

    /// Fold an identical read in: engines united (earliest rank each), the
    /// earliest rank, every symbol it was read at; the location and each
    /// geometry part from the earliest read that carries it.
    fn fold(&mut self, other: Self) {
        for (engine, rank) in other.engines {
            match self.engines.iter_mut().find(|(own, _)| *own == engine) {
                Some((_, own)) => *own = (*own).min(rank),
                None => self.engines.push((engine, rank)),
            }
        }
        self.rank = self.rank.min(other.rank);
        self.last_attempt = self.last_attempt.max(other.last_attempt);
        self.by_light_rings &= other.by_light_rings;
        // one symbol read at every attempt scale is one place: the slots
        // stay for other symbols (a twin elsewhere)
        for place in other.places {
            if self.places.len() < MAX_PLACES && !recorded(&self.places, place) {
                self.places.push(place);
            }
        }
        // the masks of the non-QR search: one per copy it may publish
        for region in other.matrix_regions {
            record_region(
                &mut self.matrix_regions,
                region,
                occurrence::MAX_OCCURRENCES,
            );
        }
        self.observations_dropped |= other.observations_dropped
            | occurrence::merge(&mut self.observations, other.observations);
        let take = |own: bool, own_rank: Rank, theirs: bool, their_rank: Rank| {
            theirs && (!own || their_rank < own_rank)
        };
        let (own, theirs) = (self.sources, other.sources);
        if take(
            self.location.is_some(),
            own.location,
            other.location.is_some(),
            theirs.location,
        ) {
            self.location = other.location;
            self.sources.location = theirs.location;
        }
        if take(
            self.geometry.corners.is_some(),
            own.corners,
            other.geometry.corners.is_some(),
            theirs.corners,
        ) {
            self.geometry.corners = other.geometry.corners;
            self.sources.corners = theirs.corners;
        }
        let line = other.geometry.stream_line(theirs.stream);
        let own_line = self.geometry.stream_line(own.stream);
        if line.is_some_and(|line| own_line.is_none_or(|own| line < own)) {
            self.geometry.stream = other.geometry.stream;
            self.sources.stream = theirs.stream;
        }
        if take(
            self.geometry.ec.is_some(),
            own.ec,
            other.geometry.ec.is_some(),
            theirs.ec,
        ) {
            self.geometry.ec = other.geometry.ec;
            self.sources.ec = theirs.ec;
        }
        self.parsed |= other.parsed;
        self.margin = self.margin.best(other.margin);
        self.needs_confirmation &= other.needs_confirmation;
        self.linked_composite |= other.linked_composite;
        self.identifier = self.identifier.join(other.identifier);
        self.scales = match (self.scales, other.scales) {
            (Some((lo, hi)), Some((their_lo, their_hi))) => {
                Some((lo.min(their_lo), hi.max(their_hi)))
            }
            (scales, None) | (None, scales) => scales,
        };
    }
}

/// Whether `place` is a recorded symbol: its centre lies inside the box of
/// one of `places`.
fn recorded(places: &[[Point; 4]], place: [Point; 4]) -> bool {
    places.iter().any(|&own| inside(Some(place), Some(own)))
}

/// Record `region` in `regions` (at most `cap`) unless it is a recorded
/// symbol. The corners first recorded stay, the mask of the non-QR search;
/// where they have no grid and `region` measured the same symbol (each
/// centre inside the other's box, sides within a quarter of each other),
/// its grid joins them: `qr_grid` measures the grid of a symbol rxing read first
/// (07-pipeline property 8).
fn record_region(regions: &mut Vec<MatrixRegion>, region: MatrixRegion, cap: usize) {
    let mut corners = regions.iter().map(|own| own.corners);
    let Some(at) = corners.position(|own| inside(Some(region.corners), Some(own))) else {
        if regions.len() < cap {
            regions.push(region);
        }
        return;
    };
    let own = &mut regions[at];
    if own.grid.is_none() && same_symbol(own.corners, region.corners) {
        own.grid = region.grid;
    }
}

/// Whether two measured outlines are one symbol's: each centre inside the
/// other's box, and the mean sides within a quarter of each other.
fn same_symbol(a: [Point; 4], b: [Point; 4]) -> bool {
    let side = |quad: [Point; 4]| {
        (0..4)
            .map(|i| {
                let (p, q) = (quad[i], quad[(i + 1) % 4]);
                (q.x - p.x).hypot(q.y - p.y)
            })
            .sum::<f32>()
            / 4.0
    };
    let (a_side, b_side) = (side(a), side(b));
    inside(Some(a), Some(b))
        && inside(Some(b), Some(a))
        && a_side <= 1.25 * b_side
        && b_side <= 1.25 * a_side
}

/// A refused stream as the walk remembers it: its name, the symbols it was
/// refused at, and the latest attempt that refused it.
#[derive(Debug, Clone)]
struct Refused {
    /// What rxing's port reports for the stream.
    port: ContentKey,
    /// The distinct symbols it was refused at (at most [`MAX_PLACES`]);
    /// `None`: anywhere — refused without a place, or at more symbols.
    places: Option<Vec<[Point; 4]>>,
    /// The latest attempt that refused it.
    attempt: u32,
}

impl Refused {
    fn new(port: ContentKey, place: Option<[Point; 4]>, attempt: u32) -> Self {
        Self {
            port,
            places: place.map(|place| vec![place]),
            attempt,
        }
    }

    /// The stream refused again, at `place` in `attempt`.
    fn again(&mut self, place: Option<[Point; 4]>, attempt: u32) {
        self.attempt = self.attempt.max(attempt);
        let Some(place) = place else {
            self.places = None;
            return;
        };
        if let Some(places) = &mut self.places {
            if recorded(places, place) {
                return;
            }
            if places.len() < MAX_PLACES {
                places.push(place);
                return;
            }
        }
        // refused at more symbols than it remembers: anywhere (fail closed)
        self.places = None;
    }

    /// Whether a read made at `place` lies inside the refused symbol.
    fn holds(&self, place: [Point; 4]) -> bool {
        self.places
            .as_ref()
            .is_none_or(|places| recorded(places, place))
    }

    /// The refusals that record it again: one per place, or one without a
    /// place when it withholds anywhere.
    fn refusals(&self) -> Vec<Refusal> {
        let refusal = |place| Refusal {
            port: Some(self.port.clone()),
            place,
            grid: None,
        };
        match &self.places {
            Some(places) => places.iter().map(|&place| refusal(Some(place))).collect(),
            None => vec![refusal(None)],
        }
    }
}

/// Whether a refusal record withholds a read: an unparsed QR Code read lying
/// inside the refused symbol — every place it was read at inside one of the
/// record's — whose account the record's name matches. A read or a record
/// without a place never fails the place test.
fn covers(refused: &Refused, read: &Read) -> bool {
    read.symbology == Symbology::QrCode
        && !read.parsed
        && read.places.iter().all(|&place| refused.holds(place))
        && refused.port.agrees(&read.key)
}

/// What a walk hands the opposite-background walk: its refusal records
/// (those past capacity included) as refusals, whether it failed closed,
/// the parsed contents that protect reads, and the re-reads the scan
/// already spent.
#[derive(Debug, Clone, Default)]
pub(crate) struct Seed {
    /// Every refusal record of the walk, one refusal per place (one
    /// without a place when the record withholds anywhere).
    pub(crate) refusals: Vec<Refusal>,
    /// The walk failed closed: refused streams past every record.
    pub(crate) closed: bool,
    /// Contents a parse of the walk read: no refusal withholds a read they
    /// agree with.
    pub(crate) protection: Vec<(Symbology, ContentKey)>,
    /// Re-reads already spent by the scan.
    pub(crate) rereads: usize,
    /// The reads that waited for the end of the walk ([`ReadStore::set_aside`]):
    /// they wait for that of the next one too.
    pub(crate) aside: Vec<Read>,
}

/// The reads of one walk.
#[derive(Debug, Clone, Default)]
pub(crate) struct ReadStore {
    reads: Vec<Read>,
    /// Distinct reads past [`MAX_DISTINCT_READS`]: counted, not reconciled.
    pub(crate) dropped: u32,
    /// Refused streams within capacity: they withhold across the whole walk.
    refusals: Vec<Refused>,
    /// Refused streams past capacity: each withholds what was read up to the
    /// latest attempt that refused it.
    overflow: Vec<Refused>,
    /// Refused streams past every record: the walk fails closed — every
    /// unparsed QR Code read collected up to this attempt is withheld.
    closed: Option<u32>,
    /// Another walk's parsed contents.
    protection: Vec<(Symbology, ContentKey)>,
    /// Reads that count for nothing until the walk ends
    /// ([`ReadStore::set_aside`]).
    aside: Vec<Read>,
}

impl ReadStore {
    /// A store that starts from another walk's refusals — recorded by the
    /// rule of [`ReadStore::refuse`], each withholding for this whole walk —
    /// its failing closed (for this whole walk too), its protection and what
    /// it had set aside.
    pub(crate) fn seeded(seed: Seed) -> Self {
        let mut store = Self {
            protection: seed.protection,
            aside: seed.aside,
            closed: seed.closed.then_some(u32::MAX),
            ..Self::default()
        };
        for refusal in seed.refusals {
            store.refuse(refusal, u32::MAX);
        }
        store
    }

    /// Collect one read: folded into an identical read, or kept while
    /// capacity lasts (later distinct reads are counted).
    pub(crate) fn collect(&mut self, read: Read) {
        if let Some(own) = self.reads.iter_mut().find(|own| own.identical(&read)) {
            own.fold(read);
        } else if self.reads.len() < MAX_DISTINCT_READS {
            self.reads.push(read);
        } else {
            self.dropped = self.dropped.saturating_add(1);
        }
    }

    /// Keep for the end of the walk the reads that `read`, this store and what a
    /// look read after it, holds from the attempt `first` on. Until
    /// [`ReadStore::take_in`] the walk goes on as if they had not been made: no
    /// stage and no look at another code is left out for them.
    #[cfg(feature = "engine-rxing")]
    pub(crate) fn set_aside(&mut self, read: Self, first: u32) {
        self.dropped = read.dropped;
        let new = read.reads.into_iter();
        self.aside
            .extend(new.filter(|own| own.last_attempt >= first));
    }

    /// Keep for the end of the walk, in the same way, a QR Code read by the
    /// light rings of its patterns alone (07-pipeline property 1).
    pub(crate) fn wait(&mut self, read: Read) {
        let read = Read {
            by_light_rings: true,
            ..read
        };
        if let Some(own) = self.aside.iter_mut().find(|own| own.identical(&read)) {
            own.fold(read);
        } else if self.aside.len() < MAX_DISTINCT_READS {
            self.aside.push(read);
        } else {
            self.dropped = self.dropped.saturating_add(1);
        }
    }

    /// Keep for the end of the walk what `other`, this store and what a pass read
    /// after it, keeps for it.
    pub(crate) fn wait_for_all_of(&mut self, other: &Self) {
        self.aside.clone_from(&other.aside);
    }

    /// Collect the reads set aside, once the walk has ended, and return them. The
    /// QR Codes among them come after those that the walk read, as if made in
    /// `attempt`: the first of these stays the first.
    pub(crate) fn take_in(&mut self, attempt: u32) -> Vec<Read> {
        let aside = std::mem::take(&mut self.aside);
        for read in aside.iter().cloned() {
            self.collect(if read.by_light_rings {
                read.moved_to(attempt)
            } else {
                read
            });
        }
        aside
    }

    /// Record a refused stream found in `attempt`: the record of its name
    /// takes the place and the attempt; a new name takes a record while
    /// capacity lasts; past every record the walk fails closed up to
    /// `attempt`. A stream rxing's port refuses too names no read to
    /// withhold, and takes no record.
    pub(crate) fn refuse(&mut self, refusal: Refusal, attempt: u32) {
        let Some(port) = refusal.port else {
            return;
        };
        if let Some(own) = self
            .refusals
            .iter_mut()
            .chain(self.overflow.iter_mut())
            .find(|own| own.port == port)
        {
            own.again(refusal.place, attempt);
        } else if self.refusals.len() < MAX_REFUSALS {
            self.refusals
                .push(Refused::new(port, refusal.place, attempt));
        } else if self.overflow.len() < MAX_OVERFLOW {
            self.overflow
                .push(Refused::new(port, refusal.place, attempt));
        } else {
            self.closed = Some(self.closed.map_or(attempt, |closed| closed.max(attempt)));
        }
    }

    /// Whether a parsed read or a seeded content of the same symbology
    /// agrees with the read: then no refusal withholds it.
    fn protected(&self, read: &Read) -> bool {
        self.reads
            .iter()
            .any(|p| p.parsed && p.symbology == read.symbology && p.key.agrees(&read.key))
            || self
                .protection
                .iter()
                .any(|(symbology, key)| *symbology == read.symbology && key.agrees(&read.key))
    }

    /// The read as it stands: `None` when withheld.
    fn standing(&self, read: &Read) -> Option<Read> {
        // a parse of its content protects the read from being withheld, not
        // its refused copies (below)
        let protected = self.protected(read);
        if !protected
            && self
                .closed
                .is_some_and(|closed| read.last_attempt <= closed)
            && read.symbology == Symbology::QrCode
            && !read.parsed
        {
            return None;
        }
        let refusals = || {
            self.refusals.iter().chain(
                self.overflow
                    .iter()
                    .filter(|refused| read.last_attempt <= refused.attempt),
            )
        };
        if !protected && refusals().any(|refused| covers(refused, read)) {
            return None;
        }
        let mut read = read.clone();
        // an unparsed QR Code read standing by its other places, or on a
        // parse made elsewhere, publishes no copy where a placed refusal of
        // its content holds: that copy's stream was proved malformed
        if read.symbology == Symbology::QrCode && !read.parsed {
            let holding: Vec<&Refused> = refusals()
                .filter(|refused| refused.places.is_some() && refused.port.agrees(&read.key))
                .collect();
            read.observations.retain(|observation| {
                !observation.footprint.centre().is_some_and(|(x, y)| {
                    #[expect(
                        clippy::cast_possible_truncation,
                        reason = "image coordinates bounded by Limits::max_dimension"
                    )]
                    let at = [Point {
                        x: x as f32,
                        y: y as f32,
                    }; 4];
                    holding.iter().any(|refused| refused.holds(at))
                })
            });
        }
        Some(read)
    }

    /// Whether the recorded refusals withhold this read whole (what the
    /// re-read skips: it would be withheld anyway).
    pub(crate) fn withheld(&self, read: &Read) -> bool {
        self.standing(read).is_none()
    }

    /// Whether a standing read of the read's content (its symbology, an
    /// agreeing account) measured a margin of zero or more on its own word:
    /// a margin re-read of it would measure nothing the acceptance needs.
    pub(crate) fn has_margin(&self, read: &Read) -> bool {
        self.live().iter().any(|own| {
            own.symbology == read.symbology
                && own.key.agrees(&read.key)
                && own.margin.within_reserve()
        })
    }

    /// The reads that stand.
    fn live(&self) -> Vec<Read> {
        self.reads
            .iter()
            .filter_map(|read| self.standing(read))
            .collect()
    }

    /// The reads that stand and that the acceptance admits
    /// ([`Standing::admits`]), as far as the lines they were read along tell.
    fn accepted(&self) -> Vec<Read> {
        self.accepted_by(Between::Distance)
    }

    fn accepted_by(&self, between: Between<'_>) -> Vec<Read> {
        let live = self.live();
        let standing = Standing::of(&live, between);
        let accepted = live.iter().filter(|read| standing.admits(read));
        accepted.cloned().collect()
    }

    /// Whether standing reads of `symbology` and `raw` confirm each other
    /// ([`confirmed`]): what a confirmation decode waits for.
    pub(crate) fn confirmed(&self, symbology: Symbology, raw: &[u8]) -> bool {
        confirmed(&self.live(), symbology, raw)
    }

    /// Whether the walk publishes something — what the S5 trigger asks.
    pub(crate) fn found(&self) -> bool {
        !self.reconcile().is_empty()
    }

    /// Measured regions of admitted QR-family reads, in original image
    /// space, with their grids where a reader measured them. Refused and
    /// held reads never mask another family's search; duplicate payloads
    /// retain distinct places.
    /// (Whether anything outside the QR Codes is left to read at all,
    /// 07-pipeline property 8, also counts the grids `qr_grid` measured in the
    /// attempt it asks for.)
    pub(crate) fn qr_regions(&self) -> Vec<MatrixRegion> {
        let mut regions = Vec::new();
        for read in self.accepted() {
            if !read.symbology.is_qr_family() {
                continue;
            }
            for region in read.matrix_regions {
                record_region(
                    &mut regions,
                    region,
                    MAX_DETECTIONS * occurrence::MAX_OCCURRENCES,
                );
            }
        }
        regions
    }

    /// The points measured of each read that stands and that the acceptance
    /// admits, in original image space (the outline of a matrix code, the
    /// line a linear one was read along), and whether every read has some.
    #[cfg(feature = "engine-rxing")]
    pub(crate) fn places(&self) -> (Vec<Vec<Point>>, bool) {
        self.places_of(|_| true)
    }

    /// [`ReadStore::places`] of the reads that `family` names.
    #[cfg(feature = "engine-rxing")]
    pub(crate) fn places_of(&self, family: impl Fn(Symbology) -> bool) -> (Vec<Vec<Point>>, bool) {
        let mut places: Vec<Vec<Point>> = Vec::new();
        let mut every = true;
        for read in self.accepted() {
            if !family(read.symbology) {
                continue;
            }
            let linear = read.symbology.is_linear();
            let before = places.len();
            places.extend(read.observations.iter().filter_map(|own| {
                if linear {
                    own.footprint.axis().map(|axis| axis.to_vec())
                } else {
                    (own.footprint.points.len() > 2).then(|| own.footprint.points.clone())
                }
            }));
            places.extend(
                read.matrix_regions
                    .iter()
                    .map(|region| region.corners.to_vec()),
            );
            every &= places.len() > before;
        }
        (places, every)
    }

    /// The line of each read of an ITF that stands and that the acceptance
    /// admits, among its [`ReadStore::places`].
    #[cfg(feature = "engine-rxing")]
    pub(crate) fn itf_lines(&self) -> Vec<Vec<Point>> {
        self.accepted()
            .iter()
            .filter(|read| read.symbology == Symbology::Itf)
            .flat_map(|read| &read.observations)
            .filter_map(|own| own.footprint.axis().map(|axis| axis.to_vec()))
            .collect()
    }

    /// Whether a read made in attempt `attempt` or later stands that the
    /// acceptance admits.
    pub(crate) fn reads_since(&self, attempt: u32) -> bool {
        self.accepted()
            .iter()
            .any(|read| read.last_attempt >= attempt)
    }

    /// Whether a read of `symbology` stands that no other confirms yet
    /// ([`confirmed`]).
    #[cfg(feature = "engine-rxing")]
    pub(crate) fn waits(&self, symbology: Symbology) -> bool {
        let live = self.live();
        live.iter()
            .any(|read| read.symbology == symbology && !confirmed(&live, symbology, &read.key.raw))
    }

    /// Whether a read of the QR family stands that the acceptance admits.
    pub(crate) fn reads_a_qr_code(&self) -> bool {
        self.accepted()
            .iter()
            .any(|read| read.symbology.is_qr_family())
    }

    /// Whether each content `before` publishes is still published: its
    /// symbology, with an account that agrees. A part of a symbol that was found
    /// whole ([`Standing::cut_short`]) is.
    pub(crate) fn publishes_all_of(&self, before: &Self) -> bool {
        let (now, live) = (self.reconcile(), self.live());
        let standing = Standing::of(&live, Between::Distance);
        before.reconcile().iter().all(|own| {
            now.iter()
                .any(|d| d.symbology == own.symbology && d.key.agrees(&own.key))
                || standing.cut_short(own.symbology, &own.key.raw, &own.observations)
        })
    }

    /// Where the QR-family reads that the acceptance admits lie, in original
    /// image space: the patterns there are explained. One read by its light rings
    /// alone is not among them: the looks that the others leave to be taken may
    /// read more than it.
    #[cfg(feature = "engine-qr-grid")]
    pub(crate) fn qr_places(&self) -> Vec<[Point; 4]> {
        let accepted = self.accepted().into_iter();
        accepted
            .filter(|read| read.symbology.is_qr_family() && !read.by_light_rings)
            .filter_map(|read| read.location)
            .collect()
    }

    /// Whether refused streams past every record closed the walk: its
    /// unparsed QR Code reads up to then are withheld for want of records,
    /// not refused (saturation of the reads).
    pub(crate) fn failed_closed(&self) -> bool {
        self.closed.is_some()
    }

    /// Whether the walk may stop after a stage (07-pipeline property 2): a
    /// read stands that the acceptance admits, and not every such QR Code
    /// read only signals an ECI it could not locate. Other symbologies
    /// neither stop nor prolong the walk.
    pub(crate) fn settled(&self) -> bool {
        let accepted = self.accepted();
        let mut qr = accepted
            .iter()
            .filter(|read| read.symbology == Symbology::QrCode)
            .peekable();
        if qr.peek().is_none() {
            return !accepted.is_empty();
        }
        qr.any(|read| read.key.eci != EciEvidence::Signalled)
    }

    /// What the opposite-background walk starts with.
    pub(crate) fn seed(&self, rereads: usize) -> Seed {
        Seed {
            refusals: self
                .refusals
                .iter()
                .chain(&self.overflow)
                .flat_map(Refused::refusals)
                .collect(),
            closed: self.closed.is_some(),
            protection: self
                .reads
                .iter()
                .filter(|read| read.parsed)
                .map(|read| (read.symbology, read.key.clone()))
                .chain(self.protection.iter().cloned())
                .collect(),
            rereads,
            aside: Vec::new(),
        }
    }

    /// The distinct contents of the walk (module doc): of the reads the
    /// acceptance admits.
    pub(crate) fn reconcile(&self) -> Vec<Reconciled> {
        reconcile(self.accepted())
    }

    /// [`ReadStore::reconcile`] as the report publishes it, and whether contents
    /// were left out past [`MAX_DETECTIONS`]. The pixels of the picture, `luma`,
    /// tell a part of a symbol from one printed under it, for
    /// [`occurrence::MAX_BRIDGES`] comparisons in all.
    pub(crate) fn reconcile_counted(&self, luma: &LumaImage) -> (Vec<Reconciled>, bool) {
        let left = Cell::new(occurrence::MAX_BRIDGES);
        reconcile_counted(self.accepted_by(Between::Pixels(luma, left)))
    }

    /// The refusal records kept, within capacity and past it.
    #[cfg(test)]
    pub(crate) fn records(&self) -> usize {
        self.refusals.len() + self.overflow.len()
    }
}

/// The reads that stand, and which of them the acceptance admits.
struct Standing<'a> {
    live: &'a [Read],
    /// What tells whether two lines cross the same bars.
    between: Between<'a>,
    /// Aligned with `live`: whether the read is a part of a longer ITF, every
    /// line of it ([`Standing::lies_on_a_longer`]).
    parts: Vec<bool>,
}

/// What tells whether two lines cross the same bars.
enum Between<'a> {
    /// How far they lie from each other: all that is asked while the walk goes on.
    Distance,
    /// The picture between them, for as many comparisons as are left; and their
    /// distance where it does not tell.
    Pixels(&'a LumaImage, Cell<u32>),
}

impl Between<'_> {
    /// Whether the bars that `line` crosses are those of a longer line over
    /// `stretch`; `is_near`: whether it lies no further from it than that one is
    /// long.
    fn is_one(&self, line: [Point; 2], stretch: [Point; 2], is_near: bool) -> bool {
        let Self::Pixels(luma, left) = self else {
            return is_near;
        };
        // the stretch first: a row that leaves tall bars by their side ends where
        // these are far from the longer line, and only seen along them beside it
        let mut bridges = left.get();
        let verdict = occurrence::compare_linear(luma, stretch, line, &mut bridges);
        left.set(bridges);
        match verdict {
            Verdict::Same => true,
            Verdict::Different => false,
            Verdict::Unproven => is_near,
        }
    }
}

impl<'a> Standing<'a> {
    fn of(live: &'a [Read], between: Between<'a>) -> Self {
        let mut own = Self {
            live,
            between,
            parts: Vec::new(),
        };
        let is_part = |read: &Read| {
            let mut lines = read.observations.iter().map(|seen| seen.footprint.axis());
            !read.observations.is_empty()
                && lines.all(|line| line.is_some_and(|line| own.lies_on_a_longer(read.itf(), line)))
        };
        own.parts = live.iter().map(is_part).collect();
        own
    }

    /// Whether the acceptance admits a standing read (07-pipeline
    /// § Acceptance): it is no read of a symbology the readers invent from
    /// noise still waiting for confirmation ([`confirmed`]), and its content —
    /// the reads of its symbology whose account agrees with its own — is not
    /// refused for its margins: a refused content has a read with a known
    /// margin and every known margin negative, errors alone having taken each
    /// measured word past the Annex B reserve. Reads of it with no margin
    /// share the refusal (both engines sample the same damaged modules); one
    /// read keeping a margin of zero or more admits them all.
    fn admits(&self, read: &Read) -> bool {
        if self.cut_short(read.symbology, &read.key.raw, &read.observations) {
            return false;
        }
        if read.needs_confirmation && !confirmed(self.live, read.symbology, &read.key.raw) {
            return false;
        }
        let mut known = self
            .live
            .iter()
            .filter(|other| other.symbology == read.symbology && other.key.agrees(&read.key))
            .filter_map(|other| match other.margin {
                Margin::Known(margin) => Some(margin),
                Margin::Unknown => None,
            })
            .peekable();
        known.peek().is_none() || known.any(|margin| margin >= 0)
    }

    /// Whether what a linear read that carries `raw` was read along is a part of
    /// another symbol, every line of it: of a longer ITF
    /// ([`Standing::lies_on_a_longer`]), or of any symbol whose bars a longer line
    /// follows on a slant, where the two cross ([`occurrence::crosses_a_longer`]).
    /// A read that is a part itself says nothing of the others: the symbol it is a
    /// part of crosses it too.
    fn cut_short(&self, symbology: Symbology, raw: &[u8], lines: &[Observation]) -> bool {
        if !symbology.is_linear() || lines.is_empty() {
            return false;
        }
        let crosses = |line: [Point; 2]| {
            let others = self.live.iter().zip(&self.parts);
            others.filter(|(_, is_part)| !**is_part).any(|(read, _)| {
                let own = &read.key.raw;
                let mut axes = read.observations.iter();
                (read.symbology, own.as_slice()) != (symbology, raw)
                    && read.symbology.is_linear()
                    && confirmed(self.live, read.symbology, own)
                    && axes.any(|seen| {
                        seen.footprint
                            .axis()
                            .is_some_and(|axis| occurrence::crosses_a_longer(line, axis))
                    })
            })
        };
        let itf = (symbology == Symbology::Itf).then_some(raw);
        lines.iter().all(|line| {
            let line = line.footprint.axis();
            line.is_some_and(|line| crosses(line) || self.lies_on_a_longer(itf, line))
        })
    }

    /// Whether `line`, along which the digits `itf` of an ITF were read, is a part
    /// of a longer one: a line that leaves the bars of a turned one by their side
    /// can end where they look like its stop pattern. It lies beside the digits of
    /// one number that holds them, from where they start there to where they end, a
    /// tenth of its length more or less, and the bars are the same from the one
    /// line to the other ([`Between::is_one`]): a short label printed under a long
    /// one has light between the two.
    fn lies_on_a_longer(&self, itf: Option<&[u8]>, line: [Point; 2]) -> bool {
        let Some(raw) = itf else {
            return false;
        };
        let longer = self
            .live
            .iter()
            .filter(|read| read.symbology == Symbology::Itf && read.key.raw.len() > raw.len());
        let mut axes = longer.flat_map(|read| {
            let axes = read.observations.iter();
            axes.filter_map(|seen| Some((read.key.raw.as_slice(), seen.footprint.axis()?)))
        });
        axes.any(|whole| {
            let digits = beside_its_digits((raw, line), whole);
            digits.is_some_and(|(stretch, is_near)| self.between.is_one(line, stretch, is_near))
        })
    }
}

/// The stretch of the line of `whole` that the line of the digits `raw` runs
/// beside, where it goes from where these digits start in it to where they end,
/// read either way; and whether it lies no further from it than that one is long.
#[expect(
    clippy::cast_precision_loss,
    reason = "digits of a number that one row of an image holds"
)]
fn beside_its_digits(
    (raw, line): (&[u8], [Point; 2]),
    (whole, [from, to]): (&[u8], [Point; 2]),
) -> Option<([Point; 2], bool)> {
    let (x, y) = (to.x - from.x, to.y - from.y);
    let length = x * x + y * y;
    // parts of its length: along it, and beside it
    let along = line.map(|p| ((p.x - from.x) * x + (p.y - from.y) * y) / length);
    let beside = line.map(|p| ((p.y - from.y) * x - (p.x - from.x) * y) / length);
    let (low, high) = (along[0].min(along[1]), along[0].max(along[1]));
    let part = |digits: usize| digits as f32 / whole.len() as f32;
    let near = |a: f32, b: f32| (a - b).abs() <= 0.1;
    let is_there = whole
        .windows(raw.len())
        .enumerate()
        .filter(|(_, own)| *own == raw)
        .map(|(at, _)| (part(at), part(at + raw.len())))
        .any(|(start, end)| {
            near(low, start) && near(high, end) || near(low, 1.0 - end) && near(high, 1.0 - start)
        });
    let stretch = along.map(|at| Point {
        x: from.x + at * x,
        y: from.y + at * y,
    });
    is_there.then(|| (stretch, beside.into_iter().all(|own| own.abs() <= 1.0)))
}

/// Whether reads of `symbology` and `raw` stand confirmed: one of them needs
/// no confirmation, or two were read on planes whose longest sides differ
/// by a factor of 1.25 or more (the transforms and colour channels of one
/// plane, and an inverted attempt, share its size: never independent).
fn confirmed(live: &[Read], symbology: Symbology, raw: &[u8]) -> bool {
    let mut span: Option<(u32, u32)> = None;
    for read in live
        .iter()
        .filter(|read| read.symbology == symbology && read.key.raw == raw)
    {
        if !read.needs_confirmation {
            return true;
        }
        if let Some((lo, hi)) = read.scales {
            span = Some(span.map_or((lo, hi), |(own_lo, own_hi)| {
                (own_lo.min(lo), own_hi.max(hi))
            }));
        }
    }
    span.is_some_and(|(lo, hi)| u64::from(hi) * 4 >= u64::from(lo) * 5)
}

/// One published content and what its reads measured.
#[derive(Debug, Clone)]
pub(crate) struct Reconciled {
    /// The symbology.
    pub(crate) symbology: Symbology,
    /// Its identity: bytes, the detection's evidence, FNC1 position.
    pub(crate) key: ContentKey,
    /// The one distinct non-empty segment observation of its parsed reads.
    pub(crate) segments: Segments,
    /// Its reads' one engine reading.
    pub(crate) engine_reading: EngineReading,
    /// Engines, in the order of their earliest reads.
    pub(crate) engines: Vec<EngineKind>,
    /// Geometry from its earliest reads that carry it.
    pub(crate) geometry: Geometry,
    /// Its earliest read.
    pub(crate) rank: Rank,
    /// The footprints its reads measured ([`occurrence::union`]), grouped
    /// into occurrences at publication.
    pub(crate) observations: Vec<Observation>,
    /// A footprint of its reads was left out past a capacity.
    pub(crate) observations_dropped: bool,
    /// One of its reads is a `DataBar` linked to a composite component it
    /// does not carry (`RawDetection::linked_composite`).
    pub(crate) linked_composite: bool,
    /// The identifiers its reads stated, joined (`identifier::Stated`).
    pub(crate) identifier: Stated,
}

/// Whether the centre of a read's corner points lies inside the box of a
/// detection's; reads or detections without corners never fail it.
pub(crate) fn inside(read: Option<[Point; 4]>, detection: Option<[Point; 4]>) -> bool {
    let (Some(read), Some(own)) = (read, detection) else {
        return true;
    };
    let (x, y) = read
        .iter()
        .fold((0.0, 0.0), |(x, y), p| (x + p.x / 4.0, y + p.y / 4.0));
    let (mut min_x, mut max_x, mut min_y, mut max_y) = (
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::INFINITY,
        f32::NEG_INFINITY,
    );
    for p in own {
        min_x = min_x.min(p.x);
        max_x = max_x.max(p.x);
        min_y = min_y.min(p.y);
        max_y = max_y.max(p.y);
    }
    (min_x..=max_x).contains(&x) && (min_y..=max_y).contains(&y)
}

/// A detection being formed: its account and the reads that joined it.
struct Forming {
    eci: EciEvidence,
    fnc1: Fnc1,
    /// The corner points of the earliest read that formed it.
    place: Option<[Point; 4]>,
    members: Vec<Read>,
}

impl Forming {
    fn new(read: Read) -> Self {
        Self {
            eci: read.key.eci.clone(),
            fnc1: read.key.fnc1,
            place: read.location,
            members: vec![read],
        }
    }

    fn identity(&self) -> Identity {
        identity(&self.eci, self.fnc1)
    }

    fn contains(&self, read: &Read) -> bool {
        inside(read.location, self.place)
    }

    fn agrees(&self, read: &Read) -> bool {
        self.eci.agrees_with(&read.key.eci) && self.fnc1.agrees_with(read.key.fnc1)
    }
}

/// What a detection publishes of its account: the `eci` key (absent, `[]`
/// or the list) and the `fnc1` key.
type Identity = (Option<EciEvidence>, Option<Fnc1>);

fn identity(eci: &EciEvidence, fnc1: Fnc1) -> Identity {
    let eci = matches!(eci, EciEvidence::Located(_) | EciEvidence::Signalled).then(|| eci.clone());
    let fnc1 = matches!(fnc1, Fnc1::First | Fnc1::Second).then_some(fnc1);
    (eci, fnc1)
}

/// Reconcile a read set (the module doc; spec/07 property 6).
pub(crate) fn reconcile(reads: Vec<Read>) -> Vec<Reconciled> {
    reconcile_counted(reads).0
}

/// [`reconcile`], and whether contents were left out past
/// [`MAX_DETECTIONS`].
pub(crate) fn reconcile_counted(mut reads: Vec<Read>) -> (Vec<Reconciled>, bool) {
    // a total order: ranks are distinct within a walk; constructed sets
    // that share one fall back to the content
    reads.sort_by(|a, b| {
        a.rank
            .cmp(&b.rank)
            .then_with(|| format!("{:?}", a.key).cmp(&format!("{:?}", b.key)))
    });
    let mut groups: Vec<Vec<Read>> = Vec::new();
    for read in reads {
        let group = groups.iter_mut().find(|group| {
            group.first().is_some_and(|first| {
                first.symbology == read.symbology && first.key.raw == read.key.raw
            })
        });
        match group {
            Some(group) => group.push(read),
            None => groups.push(vec![read]),
        }
    }
    let mut detections: Vec<Reconciled> = groups.into_iter().flat_map(reconcile_group).collect();
    detections.sort_by_key(|detection| (!detection.symbology.is_qr_family(), detection.rank));
    let saturated = detections.len() > MAX_DETECTIONS;
    detections.truncate(MAX_DETECTIONS);
    (detections, saturated)
}

/// Rule 1 of the module doc, in three steps, within one (symbology, raw)
/// group, its reads in order.
fn reconcile_group(reads: Vec<Read>) -> Vec<Reconciled> {
    let observed = |fnc1: Fnc1| fnc1 != Fnc1::Unobserved;
    let mut formed: Vec<Forming> = Vec::new();
    // step 1: located and no-ECI reads with an observed FNC1 position
    let (first, rest): (Vec<Read>, Vec<Read>) = reads.into_iter().partition(|read| {
        matches!(read.key.eci, EciEvidence::Located(_) | EciEvidence::NoEci)
            && observed(read.key.fnc1)
    });
    for read in first {
        match formed
            .iter_mut()
            .find(|f| f.eci == read.key.eci && f.fnc1 == read.key.fnc1)
        {
            Some(f) => f.members.push(read),
            None => formed.push(Forming::new(read)),
        }
    }
    // step 2: signalled reads with an observed FNC1 position
    let (signalled, rest): (Vec<Read>, Vec<Read>) = rest
        .into_iter()
        .partition(|read| read.key.eci == EciEvidence::Signalled && observed(read.key.fnc1));
    let step_one = formed.len();
    for read in signalled {
        join_signalled(&mut formed, step_one, read);
    }
    // step 3: unobserved evidence with an observed position, then an
    // unobserved position
    let (unobserved, unknown_position): (Vec<Read>, Vec<Read>) =
        rest.into_iter().partition(|read| observed(read.key.fnc1));
    join_or_form(&mut formed, unobserved);
    join_or_form(&mut formed, unknown_position);
    formed.into_iter().map(published).collect()
}

/// Step 2: a signalled read joins the one located step-1 detection of its
/// FNC1 position that contains it; several or none: nothing. Without any
/// such detection, the group's signalled detection for its position, which
/// the first such read opens.
fn join_signalled(formed: &mut Vec<Forming>, step_one: usize, read: Read) {
    let located: Vec<usize> = (0..step_one)
        .filter(|&i| {
            matches!(formed[i].eci, EciEvidence::Located(_)) && formed[i].fnc1 == read.key.fnc1
        })
        .collect();
    if located.is_empty() {
        match formed[step_one..]
            .iter_mut()
            .find(|f| f.fnc1 == read.key.fnc1)
        {
            Some(f) => f.members.push(read),
            None => formed.push(Forming::new(read)),
        }
        return;
    }
    let containing: Vec<usize> = located
        .into_iter()
        .filter(|&i| formed[i].contains(&read))
        .collect();
    if let [only] = containing[..] {
        formed[only].members.push(read);
    }
}

/// Step 3, one kind of read against the detections formed before: a read
/// joins the one agreeing detection that contains it; with several it
/// joins nothing; with none, the reads of that kind form one detection per
/// published identity, unless a detection with that identity already
/// exists — then they join nothing.
fn join_or_form(formed: &mut Vec<Forming>, reads: Vec<Read>) {
    let before = formed.len();
    let mut left: Vec<Read> = Vec::new();
    for read in reads {
        let containing: Vec<usize> = (0..before)
            .filter(|&i| formed[i].agrees(&read) && formed[i].contains(&read))
            .collect();
        match containing[..] {
            [only] => formed[only].members.push(read),
            [] => left.push(read),
            _ => {}
        }
    }
    for read in left {
        let identity = identity(&read.key.eci, read.key.fnc1);
        if formed[..before].iter().any(|f| f.identity() == identity) {
            continue;
        }
        match formed[before..]
            .iter_mut()
            .find(|f| f.identity() == identity)
        {
            Some(f) => f.members.push(read),
            None => formed.push(Forming::new(read)),
        }
    }
}

/// A formed detection as published: its account, the joined segments and
/// engine reading, engines by earliest read, the earliest geometry.
fn published(forming: Forming) -> Reconciled {
    let Forming {
        eci, fnc1, members, ..
    } = forming;
    let mut engines: Vec<(EngineKind, Rank)> = Vec::new();
    for &(engine, rank) in members.iter().flat_map(|m| m.engines.iter()) {
        match engines.iter_mut().find(|(own, _)| *own == engine) {
            Some((_, own)) => *own = (*own).min(rank),
            None => engines.push((engine, rank)),
        }
    }
    engines.sort_by_key(|&(_, rank)| rank);
    // members join in step order, not rank order: each part comes from the
    // member whose read that carries it is the earliest (ranks are distinct
    // within a walk)
    let geometry = Geometry {
        corners: members
            .iter()
            .filter(|m| m.geometry.corners.is_some())
            .min_by_key(|m| m.sources.corners)
            .and_then(|m| m.geometry.corners),
        stream: members
            .iter()
            .filter(|m| m.geometry.stream.is_some())
            .min_by_key(|m| m.geometry.stream_line(m.sources.stream))
            .and_then(|m| m.geometry.stream.clone()),
        ec: members
            .iter()
            .filter(|m| m.geometry.ec.is_some())
            .min_by_key(|m| m.sources.ec)
            .and_then(|m| m.geometry.ec),
    };
    let rank = members.iter().map(|m| m.rank).min().unwrap_or_default();
    let (symbology, raw) = members
        .first()
        .map_or((Symbology::QrCode, Vec::new()), |m| {
            (m.symbology, m.key.raw.clone())
        });
    let (observations, observations_dropped) = occurrence::union(
        members
            .iter()
            .map(|m| (m.observations.as_slice(), m.observations_dropped)),
    );
    Reconciled {
        symbology,
        key: ContentKey { raw, eci, fnc1 },
        segments: joined_segments(&members),
        engine_reading: joined_engine_reading(&members),
        engines: engines.into_iter().map(|(engine, _)| engine).collect(),
        geometry,
        rank,
        observations,
        observations_dropped,
        linked_composite: members.iter().any(|m| m.linked_composite),
        identifier: members
            .iter()
            .fold(Stated::Nothing, |stated, m| stated.join(m.identifier)),
    }
}

/// The one distinct non-empty segment observation of the parsed reads;
/// several conflict; parsed reads with none: no segment; no parsed read:
/// not observed.
fn joined_segments(members: &[Read]) -> Segments {
    let mut parsed = false;
    let mut seen: Vec<&Vec<DoubleByteSpan>> = Vec::new();
    for member in members.iter().filter(|m| m.parsed) {
        parsed = true;
        if let Segments::Observed(spans) = &member.segments
            && !spans.is_empty()
            && !seen.contains(&spans)
        {
            seen.push(spans);
        }
    }
    match seen[..] {
        [] if parsed => Segments::Observed(Vec::new()),
        [] => Segments::NotObserved,
        [only] => Segments::Observed(only.clone()),
        _ => Segments::Conflicting,
    }
}

/// The one distinct engine reading of the reads; several distinct ones:
/// none (rule 1e does not apply).
fn joined_engine_reading(members: &[Read]) -> EngineReading {
    let mut seen = EngineReading::None;
    for member in members {
        match (seen, member.engine_reading) {
            (_, EngineReading::None) => {}
            (EngineReading::None, reading) => seen = reading,
            (own, reading) if own == reading => {}
            _ => return EngineReading::None,
        }
    }
    seen
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use proptest::prelude::*;

    use super::*;
    use crate::engine::content::{self, DoubleByteMode, EciMark};
    use crate::report::Charset;

    use DoubleByteMode::{Hanzi, Kanji};
    use EciEvidence::{NoEci, Signalled, Unobserved};
    use EngineKind::{QrGrid, Rxing};

    const X: EngineKind = Rxing;
    const Q: EngineKind = QrGrid;
    /// Two places side by side, and none.
    const L: Option<f32> = Some(10.0);
    const R: Option<f32> = Some(210.0);
    const NOWHERE: Option<f32> = None;

    const A1: &[u8] = &[0xA1];
    const E_ACUTE: &[u8] = &[0xC3, 0xA9];
    const YAMADA: &[u8] = &[0x8E, 0x52, 0x93, 0x63];
    const CHUWEN: &[u8] = &[0xD6, 0xD0, 0xCE, 0xC4];

    /// A 100 px square at `x`.
    fn square_at(x: f32) -> [Point; 4] {
        [
            Point { x, y: 10.0 },
            Point {
                x: x + 100.0,
                y: 10.0,
            },
            Point {
                x: x + 100.0,
                y: 110.0,
            },
            Point { x, y: 110.0 },
        ]
    }

    fn located(marks: &[(u32, usize)]) -> EciEvidence {
        EciEvidence::Located(
            marks
                .iter()
                .map(|&(value, start)| EciMark { value, start })
                .collect(),
        )
    }

    fn eci4() -> EciEvidence {
        located(&[(4, 0)])
    }

    fn key(raw: &[u8], eci: EciEvidence, fnc1: Fnc1) -> ContentKey {
        ContentKey {
            raw: raw.to_vec(),
            eci,
            fnc1,
        }
    }

    /// The `n`-th read of a set, FNC1 none, made at `at` (a square there);
    /// every reader but rxing measures its corners.
    fn read(n: u32, raw: &[u8], eci: EciEvidence, engine: EngineKind, at: Option<f32>) -> Read {
        let rank = Rank {
            attempt: n,
            source: 0,
            index: 0,
        };
        let mut read = Read::new(Symbology::QrCode, key(raw, eci, Fnc1::None), engine, rank)
            .at(at.map(square_at));
        if engine != X {
            read.geometry.corners = at.map(|x| (square_at(x), false));
        }
        read
    }

    #[test]
    #[cfg(feature = "engine-rxing")]
    fn qr_exclusion_regions_require_admitted_measured_reads() {
        let mut store = ReadStore::default();
        for (n, raw, engine, x) in [
            (0, b"same".as_slice(), X, 10.0),
            (1, b"same".as_slice(), X, 210.0),
            (3, b"refused".as_slice(), X, 610.0),
        ] {
            let mut hit = read(n, raw, NoEci, engine, Some(x));
            hit.matrix_regions.push(region_at(x, None));
            if raw == b"refused" {
                hit.margin = Margin::Known(-1);
            }
            store.collect(hit);
        }
        // A place reconstructed from finder centres has no measured outer
        // region and must not become an exclusion polygon.
        store.collect(read(4, b"inferred", NoEci, X, Some(810.0)));
        assert_eq!(
            store.qr_regions(),
            [region_at(10.0, None), region_at(210.0, None)]
        );
    }

    /// The `n`-th read of a set: an ITF read along `line`.
    #[cfg(feature = "engine-rxing")]
    fn itf(n: u32, digits: &str, line: [(f32, f32); 2]) -> Read {
        let mut hit = read(n, digits.as_bytes(), NoEci, X, None);
        hit.symbology = Symbology::Itf;
        hit.observations = vec![Observation {
            footprint: occurrence::Footprint::candidate(
                occurrence::Kind::Segment,
                line.map(|(x, y)| Point { x, y }).to_vec(),
                X,
            ),
            rank: hit.rank,
            side: 1000,
        }];
        hit
    }

    #[test]
    #[cfg(feature = "engine-rxing")]
    fn the_part_of_an_itf_gives_way_to_the_whole_one() {
        // fourteen digits along a slant of 45 degrees, and rows that leave the
        // bars by their side
        let whole = itf(1, "09506000134352", [(100.0, 100.0), (380.0, 380.0)]);
        let published = |part: Read, whole: Option<Read>| -> Vec<String> {
            let mut store = store([part], &[]);
            if let Some(whole) = whole {
                store.collect(whole);
            }
            let read = store.reconcile().into_iter();
            read.map(|own| String::from_utf8(own.key.raw).unwrap())
                .collect()
        };
        let part = |digits: &str, line| published(itf(0, digits, line), Some(whole.clone()));
        let is_told = ["09506000134352"];
        // the first six digits, the last six, and those read from the other end
        let first = [(100.0, 100.0), (220.0, 220.0)];
        let last = [(260.0, 260.0), (380.0, 380.0)];
        assert_eq!(part("095060", first), is_told);
        assert_eq!(part("134352", last), is_told);
        // a row that crosses the same digits
        assert_eq!(part("095060", [(75.0, 165.0), (245.0, 165.0)]), is_told);
        // alone it is all there is
        let alone = published(itf(0, "095060", first), None);
        assert_eq!(alone, ["095060"]);
        // other digits, these digits where they are not, and a label beside it
        for (digits, line) in [
            ("095061", first),
            ("095060", [(170.0, 170.0), (290.0, 290.0)]),
            ("095060", [(700.0, 100.0), (820.0, 220.0)]),
        ] {
            assert_eq!(part(digits, line).len(), 2, "{digits} {line:?}");
        }
        // one that was read beside it too is a symbol of its own
        let mut twice = itf(0, "095060", first);
        let beside = itf(0, "095060", [(700.0, 100.0), (820.0, 220.0)]);
        twice.observations.extend(beside.observations);
        assert_eq!(published(twice, Some(whole.clone())).len(), 2);
        // the look that finds the whole one keeps it: nothing is lost by it
        let before = store([itf(0, "095060", first)], &[]);
        let mut after = before.clone();
        after.collect(whole);
        assert!(after.publishes_all_of(&before));
        assert!(!before.publishes_all_of(&after));
        assert_eq!(before.itf_lines().len(), 1);
        assert!(after.reads_since(1) && !after.reads_since(2));
    }

    /// A picture of bars three pixels wide, 400 pixels a side, where `lies` says that
    /// there are some.
    #[cfg(feature = "engine-rxing")]
    fn barred(lies: impl Fn(u32, u32) -> bool) -> LumaImage {
        let at = (0..400 * 400).map(|at| (at % 400, at / 400));
        let light = at.map(|(x, y)| {
            if x / 3 % 2 == 0 && lies(x, y) {
                30
            } else {
                230
            }
        });
        LumaImage::new(light.collect(), 400, 400)
    }

    #[test]
    #[cfg(feature = "engine-rxing")]
    fn the_pixels_tell_a_part_of_an_itf_from_a_label_under_it() {
        // fourteen digits over 140 pixels, and the last six of them on a row above or
        // below, nearer than the long line is long or further
        let whole = || itf(1, "09506000134352", [(100.0, 180.0), (240.0, 180.0)]);
        let published = |luma: &LumaImage, y: f32| {
            let short = itf(0, "134352", [(180.0, y), (240.0, y)]);
            let store = store([short, whole()], &[]);
            // as long as the walk goes on, the distance tells
            let is_near = (y - 180.0).abs() <= 140.0;
            assert_eq!(store.reconcile().len(), 2 - usize::from(is_near), "{y}");
            let read = store.reconcile_counted(luma).0.into_iter();
            let read = read.map(|own| String::from_utf8(own.key.raw).unwrap());
            read.collect::<Vec<_>>()
        };
        let one = barred(|_, _| true);
        let two = barred(|_, y| (120..220).contains(&y) || y >= 235);
        for y in [20.0, 60.0, 300.0, 370.0] {
            assert_eq!(published(&one, y), ["09506000134352"], "{y}");
        }
        for y in [260.0, 300.0, 370.0] {
            assert_eq!(published(&two, y), ["134352", "09506000134352"], "{y}");
        }
        assert_eq!(published(&two, 210.0), ["09506000134352"]);
        // a picture without bars says nothing: the distance tells
        let none = barred(|_, _| false);
        assert_eq!(published(&none, 300.0), ["09506000134352"]);
        assert_eq!(published(&none, 370.0).len(), 2);
        // nor is there an answer once the comparisons are spent
        let live = [itf(0, "134352", [(180.0, 300.0), (240.0, 300.0)]), whole()];
        for (left, is_part) in [(1, false), (0, true)] {
            let standing = Standing::of(&live, Between::Pixels(&two, Cell::new(left)));
            assert_eq!(standing.parts, [is_part, false], "{left}");
            let Between::Pixels(_, spent) = standing.between else {
                unreachable!("the pixels were asked");
            };
            assert_eq!(spent.get(), 0);
        }
    }

    #[test]
    #[cfg(feature = "engine-rxing")]
    fn a_part_of_an_itf_refuses_nothing() {
        // fourteen digits along a slant of 59 degrees, and the first ten of them on
        // a row that crosses that line and is longer than it, seen along the row
        let whole = itf(1, "09506000134352", [(200.0, 100.0), (344.2, 340.0)]);
        let row = [(45.0, 193.0), (434.0, 193.0)];
        let part = itf(0, "0950600013", row);
        let axis = |read: &Read| read.observations[0].footprint.axis().unwrap();
        assert!(occurrence::crosses_a_longer(axis(&whole), axis(&part)));
        let read = store([part, whole.clone()], &[]).reconcile();
        let read: Vec<_> = read.into_iter().map(|own| own.key.raw).collect();
        assert_eq!(read, [b"09506000134352"]);
        // a row of other digits there is no part of it, and refuses it
        let other = itf(0, "0950600014", row);
        let read = store([other, whole], &[]).reconcile();
        let read: Vec<_> = read.into_iter().map(|own| own.key.raw).collect();
        assert_eq!(read, [b"0950600014"]);
    }

    #[test]
    #[cfg(feature = "engine-rxing")]
    fn a_read_set_aside_counts_once_the_walk_has_ended() {
        let line = [(100.0, 100.0), (380.0, 380.0)];
        let mut store = store([itf(0, "41000012", line)], &[]);
        let before = store.clone();
        store.collect(itf(3, "09506000134352", [(500.0, 100.0), (780.0, 380.0)]));
        store.dropped = 2;
        let mut walk = before;
        walk.set_aside(store, 1);
        assert_eq!((walk.reconcile().len(), walk.dropped), (1, 2));
        // another walk starts with what this one still holds aside
        let aside = walk.clone().take_in(9);
        assert_eq!(aside.len(), 1);
        let mut next = ReadStore::seeded(Seed {
            aside,
            ..walk.seed(0)
        });
        assert!(!next.found());
        for (store, want) in [(&mut walk, 2), (&mut next, 1)] {
            assert_eq!(store.take_in(9).len(), 1);
            assert_eq!(store.reconcile().len(), want);
            assert_eq!(store.take_in(9).len(), 0);
        }
        // where it was read says what it is: no other place in line
        let ranks = walk.reconcile().into_iter().map(|own| own.rank.attempt);
        assert!(ranks.eq([0, 3]));
    }

    /// The codes read by their light rings, once each however often they are read,
    /// come after what the walk read, at whatever attempt. One that the walk reads
    /// too is the walk's, with what that look adds.
    #[test]
    fn a_code_read_by_its_light_rings_comes_after_the_others() {
        let bare = |n, raw| {
            let mut read = read(n, raw, NoEci, Q, L);
            read.parsed = true;
            read
        };
        let mut walk = ReadStore::default();
        walk.wait(bare(0, b"bare"));
        walk.wait(bare(0, b"both"));
        walk.collect(read(1, b"both", NoEci, X, L));
        walk.wait(bare(2, b"bare"));
        walk.collect(read(3, b"late", NoEci, X, R));
        assert_eq!(walk.reconcile().len(), 2);
        assert!(walk.reads_since(3) && !walk.reads_since(4));
        assert_eq!(walk.take_in(5).len(), 2);
        assert_eq!(walk.dropped, 0);
        // where it lies hides nothing from the looks after the walk
        #[cfg(feature = "engine-qr-grid")]
        assert_eq!(walk.qr_places().len(), 2);
        let read = walk.reconcile();
        let told: Vec<_> = read
            .iter()
            .map(|own| (&own.key.raw[..], own.rank.attempt, &own.engines[..]))
            .collect();
        assert_eq!(
            told,
            [
                (&b"both"[..], 1, &[X, Q][..]),
                (b"late", 3, &[X]),
                (b"bare", 5, &[Q]),
            ]
        );
    }

    /// As many wait as a walk may hold, and the rest is counted.
    #[test]
    fn the_reads_that_wait_are_bounded() {
        let mut walk = ReadStore::default();
        for n in 0..=u32::try_from(MAX_DISTINCT_READS).unwrap() {
            walk.wait(read(n, &n.to_be_bytes(), NoEci, Q, L));
        }
        assert_eq!((walk.aside.len(), walk.dropped), (MAX_DISTINCT_READS, 1));
    }

    #[test]
    #[cfg(feature = "engine-rxing")]
    fn only_an_itf_is_cut_short() {
        // a Code 128 holds a check character: its part is another symbol
        let line = [(100.0, 100.0), (220.0, 100.0)];
        let long = [(100.0, 100.0), (380.0, 100.0)];
        let mut reads = [itf(0, "095060", line), itf(1, "09506000134352", long)];
        for read in &mut reads {
            read.symbology = Symbology::Code128;
        }
        assert_eq!(store(reads, &[]).reconcile().len(), 2);
    }

    #[test]
    #[cfg(feature = "engine-rxing")]
    fn a_row_across_the_bars_of_a_longer_symbol_gives_way_to_it() {
        // an EAN-13 along a slant of 30 degrees, and a UPC-E that a row reads
        // where it crosses some of these bars
        let of = |n: u32, symbology: Symbology, digits: &str, line: [(f32, f32); 2]| {
            let mut hit = itf(n, digits, line);
            hit.symbology = symbology;
            hit
        };
        let ean = || {
            of(
                1,
                Symbology::Ean13,
                "9506000134352",
                [(100.0, 100.0), (360.0, 250.0)],
            )
        };
        let told = |line, mut long: Read, needs_confirmation| {
            long.needs_confirmation = needs_confirmation;
            let short = of(0, Symbology::UpcE, "01234565", line);
            let store = store([short, long], &[]);
            let read = store.reconcile().into_iter();
            read.map(|own| own.symbology).collect::<Vec<_>>()
        };
        let across = [(150.0, 170.0), (290.0, 170.0)];
        assert_eq!(told(across, ean(), false), [Symbology::Ean13]);
        // one that is not published itself takes nothing away
        assert_eq!(told(across, ean(), true), [Symbology::UpcE]);
        // a symbol beside it, one as long, and one that lies as it does
        for line in [
            [(150.0, 260.0), (290.0, 260.0)],
            [(100.0, 170.0), (360.0, 170.0)],
            [(150.0, 128.0), (270.0, 200.0)],
        ] {
            assert_eq!(told(line, ean(), false).len(), 2, "{line:?}");
        }
    }

    #[test]
    #[cfg(feature = "engine-rxing")]
    fn the_places_are_those_of_every_read_and_tell_when_one_has_none() {
        // a barcode is placed by the line it was read along, a matrix code by
        // its outline or by its regions; two points outline no matrix code
        let point = |x: f32, y: f32| Point { x, y };
        let line = vec![point(10.0, 40.0), point(60.0, 41.0), point(210.0, 42.0)];
        let pair = vec![point(10.0, 40.0), point(210.0, 42.0)];
        let outline = square_at(300.0).to_vec();
        let seen = |n: u32, raw: &[u8], symbology: Symbology, points: &[Point]| {
            let mut hit = read(n, raw, NoEci, X, None);
            hit.symbology = symbology;
            if !points.is_empty() {
                hit.observations = vec![occurrence::Observation {
                    footprint: occurrence::Footprint::candidate(
                        occurrence::Kind::Partial,
                        points.to_vec(),
                        X,
                    ),
                    ..seen_at(0.0, n, X)
                }];
            }
            hit
        };
        let places = |reads: Vec<Read>| {
            let mut store = ReadStore::default();
            for hit in reads {
                store.collect(hit);
            }
            store.places()
        };
        let bars = || seen(0, b"bars", Symbology::Code128, &line);
        let matrix = |points: &[Point]| seen(1, b"matrix", Symbology::DataMatrix, points);
        assert_eq!(places(Vec::new()), (Vec::new(), true));
        assert_eq!(
            places(vec![bars(), matrix(&outline)]),
            (vec![pair.clone(), outline.clone()], true)
        );
        assert_eq!(
            places(vec![bars(), matrix(&outline[..3])]),
            (vec![pair.clone(), outline[..3].to_vec()], true)
        );
        for nothing in [&pair[..], &[]] {
            assert_eq!(
                places(vec![bars(), matrix(nothing)]),
                (vec![pair.clone()], false)
            );
            // and one placed after it does not make up for it
            let mut after = seen(2, b"after", Symbology::DataMatrix, nothing);
            after.matrix_regions.push(region_at(300.0, None));
            assert_eq!(
                places(vec![matrix(nothing), after]),
                (vec![outline.clone()], false)
            );
        }
    }

    /// The square at `x` as a measured region, its grid of `modules` there.
    #[cfg(feature = "engine-rxing")]
    fn region_at(x: f32, modules: Option<u16>) -> MatrixRegion {
        MatrixRegion {
            corners: square_at(x),
            grid: modules.map(|modules| Grid {
                outer: square_at(x),
                modules,
            }),
        }
    }

    #[test]
    #[cfg(feature = "engine-rxing")]
    fn a_region_without_a_grid_takes_the_grid_of_its_own_symbol_measured_later() {
        // rxing's outline first, then qr_grid's grid of the same symbol a pixel
        // off: rxing's corners stay, the grid joins them
        let shifted = |x: f32, dx: f32, grow: f32| {
            let [a, b, c, d] = square_at(x);
            let at = |p: Point, sx: f32, sy: f32| Point {
                x: p.x + dx + sx * grow,
                y: p.y + sy * grow,
            };
            [
                at(a, -1.0, -1.0),
                at(b, 1.0, -1.0),
                at(c, 1.0, 1.0),
                at(d, -1.0, 1.0),
            ]
        };
        let collected = |second: [Point; 4], modules: Option<u16>| {
            let mut store = ReadStore::default();
            let mut hit = read(0, b"same", NoEci, X, Some(10.0));
            hit.matrix_regions.push(region_at(10.0, None));
            store.collect(hit);
            let mut hit = read(1, b"same", NoEci, X, Some(10.0));
            hit.matrix_regions.push(MatrixRegion {
                corners: second,
                grid: modules.map(|modules| Grid {
                    outer: square_at(10.0),
                    modules,
                }),
            });
            store.collect(hit);
            store.qr_regions()
        };
        assert_eq!(
            collected(shifted(10.0, 1.0, 0.0), Some(25)),
            [region_at(10.0, Some(25))]
        );
        // a region already measured keeps its grid
        let mut store = ReadStore::default();
        for (n, modules) in [(0, Some(21)), (1, Some(25))] {
            let mut hit = read(n, b"same", NoEci, X, Some(10.0));
            hit.matrix_regions.push(region_at(10.0, modules));
            store.collect(hit);
        }
        assert_eq!(store.qr_regions(), [region_at(10.0, Some(21))]);
        // a symbol a quarter larger or more around the same centre is
        // another symbol: its modules say nothing of the first one's
        let side = square_at(10.0)[1].x - square_at(10.0)[0].x;
        let larger = shifted(10.0, 0.0, side * 0.13);
        assert_eq!(collected(larger, Some(25)), [region_at(10.0, None)]);
        let close = shifted(10.0, 0.0, side * 0.12);
        assert_eq!(collected(close, Some(25)), [region_at(10.0, Some(25))]);
    }

    #[test]
    fn one_symbol_shares_both_centres_and_has_sides_a_quarter_apart_at_most() {
        let square = |at: f32, side: f32| {
            [
                Point { x: at, y: at },
                Point {
                    x: at + side,
                    y: at,
                },
                Point {
                    x: at + side,
                    y: at + side,
                },
                Point {
                    x: at,
                    y: at + side,
                },
            ]
        };
        let own = square(0.0, 100.0);
        // around the same centre (50, 50): a side exactly a quarter longer
        // is the same symbol, either way round; a little more is another
        let quarter = square(-12.5, 125.0);
        assert!(same_symbol(own, quarter));
        assert!(same_symbol(quarter, own));
        let past = square(-13.0, 126.0);
        assert!(!same_symbol(own, past));
        assert!(!same_symbol(past, own));
        // the first centre inside the second box, the second centre
        // (105, 105) outside the first: another symbol, either way round
        let beside = square(45.0, 120.0);
        assert!(inside(Some(own), Some(beside)));
        assert!(!inside(Some(beside), Some(own)));
        assert!(!same_symbol(own, beside));
        assert!(!same_symbol(beside, own));
    }

    /// The measure is the mean of the four sides, each corner to the next:
    /// a 10 × 10 square and a 16 × 4 rectangle around the same centre have
    /// the same perimeter and measure alike, where a side and two diagonals
    /// of each would put them 28 % apart.
    #[test]
    fn outlines_of_one_perimeter_measure_alike_whatever_their_shape() {
        let around = |width: f32, height: f32| {
            let (x, y) = (50.0 - width / 2.0, 50.0 - height / 2.0);
            [
                Point { x, y },
                Point { x: x + width, y },
                Point {
                    x: x + width,
                    y: y + height,
                },
                Point { x, y: y + height },
            ]
        };
        let (square, flat) = (around(10.0, 10.0), around(16.0, 4.0));
        assert!(same_symbol(square, flat));
        assert!(same_symbol(flat, square));
    }

    /// A read of `raw` at the `n`-th of a row of disjoint squares, its
    /// measured region recorded.
    #[cfg(feature = "engine-rxing")]
    fn region_read(n: u16, raw: &[u8]) -> Read {
        let x = 200.0 * f32::from(n);
        let mut hit = read(u32::from(n), raw, NoEci, X, Some(x));
        hit.matrix_regions.push(region_at(x, None));
        hit
    }

    #[test]
    #[cfg(feature = "engine-rxing")]
    fn one_content_masks_its_first_sixteen_regions_and_no_seventeenth() {
        let mut store = ReadStore::default();
        for n in 0..17 {
            store.collect(region_read(n, b"copies"));
        }
        let first: Vec<MatrixRegion> = (0..16_u16)
            .map(|n| region_at(200.0 * f32::from(n), None))
            .collect();
        assert_eq!(store.qr_regions(), first);
    }

    #[test]
    #[cfg(feature = "engine-rxing")]
    fn the_masked_regions_stop_at_two_hundred_fifty_six_in_all() {
        // seventeen contents of sixteen regions each, every region its own
        let mut store = ReadStore::default();
        for content in 0..17_u16 {
            let raw = format!("content {content}");
            for copy in 0..16 {
                store.collect(region_read(content * 16 + copy, raw.as_bytes()));
            }
        }
        let regions = store.qr_regions();
        assert_eq!(regions.len(), MAX_DETECTIONS * occurrence::MAX_OCCURRENCES);
        assert_eq!(regions.len(), 256);
        assert!(
            regions.iter().enumerate().all(|(i, own)| {
                let before: Vec<_> = regions[..i].iter().map(|r| r.corners).collect();
                !recorded(&before, own.corners)
            }),
            "every masked region is distinct"
        );
    }

    /// The read, parsed by the scanner.
    fn parsed(mut read: Read) -> Read {
        read.parsed = true;
        if read.segments == Segments::NotObserved {
            read.segments = Segments::Observed(Vec::new());
        }
        read
    }

    fn fnc1(mut read: Read, fnc1: Fnc1) -> Read {
        read.key.fnc1 = fnc1;
        read
    }

    fn spans(mut read: Read, spans: &[(DoubleByteMode, usize, usize)]) -> Read {
        read.segments = Segments::Observed(
            spans
                .iter()
                .map(|&(mode, start, end)| DoubleByteSpan { mode, start, end })
                .collect(),
        );
        read
    }

    fn engine_reading(mut read: Read, reading: EngineReading) -> Read {
        read.engine_reading = reading;
        read
    }

    /// A detection's reading, as the ladder interprets it.
    fn reading(detection: &Reconciled) -> (String, Charset) {
        let reading = content::read(
            &detection.key.raw,
            &detection.key.eci,
            &detection.segments,
            detection.engine_reading,
            detection.symbology.is_qr_family(),
        );
        (reading.text, reading.charset)
    }

    /// What a publication is, compared across orders.
    fn summary(detections: &[Reconciled]) -> Vec<String> {
        detections
            .iter()
            .map(|d| {
                format!(
                    "{:?} {:?} {:?} {:?} {:?} {:?}",
                    d.key,
                    d.engines,
                    d.rank,
                    d.geometry.corners.map(|(corners, _)| corners[0].x),
                    d.segments,
                    reading(d),
                )
            })
            .collect()
    }

    fn store(reads: impl IntoIterator<Item = Read>, refusals: &[Refusal]) -> ReadStore {
        let mut store = ReadStore::default();
        for refusal in refusals {
            store.refuse(refusal.clone(), 0);
        }
        for read in reads {
            store.collect(read);
        }
        store
    }

    /// Every permutation of `0..n` (Heap's algorithm).
    fn permutations(n: usize) -> Vec<Vec<usize>> {
        fn heap(k: usize, items: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
            if k <= 1 {
                out.push(items.clone());
                return;
            }
            heap(k - 1, items, out);
            for i in 0..k - 1 {
                if k.is_multiple_of(2) {
                    items.swap(i, k - 1);
                } else {
                    items.swap(0, k - 1);
                }
                heap(k - 1, items, out);
            }
        }
        let mut out = Vec::new();
        heap(n, &mut (0..n).collect(), &mut out);
        out
    }

    /// Reconcile `reads` collected in every order; the publication must be
    /// one.
    fn every_order(reads: &[Read], refusals: &[Refusal]) -> Vec<Reconciled> {
        let found = store(reads.iter().cloned(), refusals).reconcile();
        let expected = summary(&found);
        for order in permutations(reads.len()) {
            let shuffled = order.iter().map(|&i| reads[i].clone());
            assert_eq!(
                summary(&store(shuffled, refusals).reconcile()),
                expected,
                "order {order:?}"
            );
        }
        found
    }

    fn engines(found: &[Reconciled]) -> Vec<Vec<EngineKind>> {
        found.iter().map(|d| d.engines.clone()).collect()
    }

    #[test]
    fn reconcile_is_order_independent() {
        // rxing and qr_grid both located
        let found = every_order(
            &[
                parsed(read(0, A1, eci4(), X, NOWHERE)),
                parsed(read(1, A1, eci4(), Q, L)),
            ],
            &[],
        );
        assert_eq!(engines(&found), [vec![Rxing, QrGrid]]);
        assert_eq!(reading(&found[0]), ("\u{104}".into(), Charset::Eci));
        // a signalled port read joins the located one
        let found = every_order(
            &[
                read(0, A1, Signalled, X, NOWHERE),
                parsed(read(1, A1, eci4(), Q, L)),
            ],
            &[],
        );
        assert_eq!(engines(&found), [vec![Rxing, QrGrid]]);
        assert_eq!(found[0].key.eci, eci4());
        // twins ECI 26 / ECI 4 over the same bytes; a signalled read without
        // a place joins neither, one at the right joins ECI 4
        let twins = [
            parsed(read(0, E_ACUTE, located(&[(26, 0)]), Q, L)),
            parsed(read(1, E_ACUTE, eci4(), Q, R)),
        ];
        for (at, expected) in [
            (NOWHERE, [vec![QrGrid], vec![QrGrid]]),
            (R, [vec![QrGrid], vec![QrGrid, Rxing]]),
        ] {
            let mut reads = twins.to_vec();
            reads.push(read(2, E_ACUTE, Signalled, X, at));
            let found = every_order(&reads, &[]);
            assert_eq!(engines(&found), expected, "{at:?}");
            assert_eq!(reading(&found[0]), ("é".into(), Charset::Utf8));
            assert_eq!(reading(&found[1]), ("ĂŠ".into(), Charset::Eci));
        }
        // FNC1 first and second are two contents
        let found = every_order(
            &[
                fnc1(read(0, b"37abc", NoEci, X, NOWHERE), Fnc1::First),
                fnc1(read(1, b"37abc", NoEci, X, NOWHERE), Fnc1::Second),
            ],
            &[],
        );
        assert_eq!(found.len(), 2);
        // an unobserved read joins the one it lies in, none without a place
        let pair = [
            parsed(read(0, A1, NoEci, Q, L)),
            parsed(read(1, A1, eci4(), Q, R)),
        ];
        for (at, expected) in [
            (R, [vec![QrGrid], vec![QrGrid, Rxing]]),
            (NOWHERE, [vec![QrGrid], vec![QrGrid]]),
        ] {
            let mut reads = pair.to_vec();
            reads.push(read(2, A1, Unobserved, X, at));
            assert_eq!(engines(&every_order(&reads, &[])), expected, "{at:?}");
        }
        // FNC1 first + ECI 26, the port read located by the re-read
        let gs1: &[u8] = b"0109506000134352";
        let eci26 = located(&[(26, 0)]);
        let found = every_order(
            &[
                fnc1(parsed(read(0, gs1, eci26.clone(), X, L)), Fnc1::First),
                fnc1(parsed(read(1, gs1, eci26, Q, L)), Fnc1::First),
            ],
            &[],
        );
        assert_eq!(engines(&found), [vec![Rxing, QrGrid]]);
        assert_eq!(found[0].key.fnc1, Fnc1::First);
        assert!(found[0].geometry.corners.is_some(), "the grid read there");
        // signalled beside no-ECI over the same bytes
        let found = every_order(
            &[
                read(0, E_ACUTE, Signalled, X, NOWHERE),
                read(1, E_ACUTE, NoEci, X, NOWHERE),
            ],
            &[],
        );
        assert_eq!(
            found.iter().map(reading).collect::<Vec<_>>(),
            [
                ("\u{FFFD}\u{FFFD}".to_owned(), Charset::Unknown),
                ("é".to_owned(), Charset::Utf8)
            ]
        );
    }

    #[test]
    fn double_byte_contents_reconcile_in_every_order() {
        // Kanji 山田, rxing (its own reading) + qr_grid (segments)
        let found = every_order(
            &[
                engine_reading(read(0, YAMADA, NoEci, X, NOWHERE), EngineReading::ShiftJis),
                spans(parsed(read(1, YAMADA, NoEci, Q, L)), &[(Kanji, 0, 4)]),
            ],
            &[],
        );
        assert_eq!(engines(&found), [vec![Rxing, QrGrid]]);
        assert_eq!(reading(&found[0]), ("山田".into(), Charset::ShiftJis));
        // Hanzi 中文, rxing + the grid reader's segments
        let found = every_order(
            &[
                read(0, CHUWEN, NoEci, X, L),
                spans(parsed(read(1, CHUWEN, NoEci, Q, L)), &[(Hanzi, 0, 4)]),
            ],
            &[],
        );
        assert_eq!(engines(&found), [vec![Rxing, QrGrid]]);
        assert_eq!(reading(&found[0]), ("中文".into(), Charset::Gb18030));
        // Hanzi twice, one unobserved
        let found = every_order(
            &[
                engine_reading(read(0, CHUWEN, NoEci, X, NOWHERE), EngineReading::Gb18030),
                read(1, CHUWEN, Unobserved, Q, NOWHERE),
            ],
            &[],
        );
        assert_eq!(engines(&found), [vec![Rxing, QrGrid]]);
        assert_eq!(reading(&found[0]), ("中文".into(), Charset::Gb18030));
        // Kanji-mode and byte-mode twins
        let found = every_order(
            &[
                spans(parsed(read(0, YAMADA, NoEci, Q, L)), &[(Kanji, 0, 4)]),
                parsed(read(1, YAMADA, NoEci, Q, R)),
            ],
            &[],
        );
        assert_eq!(found.len(), 1);
        assert_eq!(reading(&found[0]), ("山田".into(), Charset::ShiftJis));
        // Kanji against Hanzi over one stream: conflicting segments
        let both: &[u8] = &[0xB0, 0xA1, 0xB0, 0xA1];
        let found = every_order(
            &[
                spans(parsed(read(0, both, NoEci, Q, L)), &[(Kanji, 0, 4)]),
                spans(parsed(read(1, both, NoEci, X, R)), &[(Hanzi, 0, 4)]),
            ],
            &[],
        );
        assert_eq!(found[0].segments, Segments::Conflicting);
        assert_eq!(reading(&found[0]), ("\u{FFFD}".repeat(4), Charset::Unknown));
    }

    #[test]
    fn reads_beside_parses_and_refusals_reconcile_in_every_order() {
        // an unobserved read without a place between two parses joins none
        let found = every_order(
            &[
                read(0, A1, Unobserved, X, NOWHERE),
                parsed(read(1, A1, NoEci, Q, L)),
                parsed(read(2, A1, eci4(), Q, R)),
            ],
            &[],
        );
        assert_eq!(engines(&found), [vec![QrGrid], vec![QrGrid]]);
        // rxing-only signalled twins are one content
        let found = every_order(
            &[
                read(0, E_ACUTE, Signalled, X, L),
                read(1, E_ACUTE, Signalled, X, R),
            ],
            &[],
        );
        assert_eq!(found.len(), 1);
        assert_eq!(
            reading(&found[0]),
            ("\u{FFFD}\u{FFFD}".into(), Charset::Unknown)
        );
        // with a refusal (the place rules have their own tests below)
        let refusal = Refusal {
            port: Some(key(b"abc", Signalled, Fnc1::None)),
            place: None,
            grid: None,
        };
        let found = every_order(
            &[
                parsed(read(0, b"abc", located(&[(3, 0)]), Q, L)),
                read(1, b"abc", Signalled, X, L),
                read(2, b"abc", Signalled, X, R),
            ],
            &[refusal],
        );
        assert_eq!(engines(&found), [vec![QrGrid, Rxing]], "protected, joined");
    }

    #[test]
    fn a_read_outside_its_only_anchor_never_lends_geometry() {
        // a located anchor on the left and an unobserved read of another
        // symbol on the right: two contents, each its own geometry
        let found = every_order(
            &[
                parsed(read(0, A1, eci4(), Q, L)),
                read(1, A1, Unobserved, Q, R),
            ],
            &[],
        );
        assert_eq!(found.len(), 2);
        let corners: Vec<Option<f32>> = found
            .iter()
            .map(|d| d.geometry.corners.map(|(c, _)| c[0].x))
            .collect();
        assert_eq!(corners, [L, R]);
        assert_eq!(reading(&found[1]), ("\u{FFFD}".into(), Charset::Unknown));
        // a signalled read beside a single located anchor joins none
        let found = every_order(
            &[
                parsed(read(0, A1, eci4(), Q, L)),
                read(1, A1, Signalled, X, R),
            ],
            &[],
        );
        assert_eq!(engines(&found), [vec![QrGrid]]);
    }

    #[test]
    fn reads_without_place_join_none_and_order_never_matters() {
        // U (no place), N and S of [A1]: two detections; U agrees with both
        // and lies in both — it joins neither (their earliest reads stay N's
        // and S's)
        let found = every_order(
            &[
                read(0, A1, Unobserved, Q, NOWHERE),
                read(1, A1, NoEci, Q, L),
                read(2, A1, Signalled, X, R),
            ],
            &[],
        );
        let ranks: Vec<u32> = found.iter().map(|d| d.rank.attempt).collect();
        assert_eq!(ranks, [1, 2]);
        assert_eq!(found[0].key.eci, NoEci);
        assert_eq!(found[1].key.eci, Signalled);
    }

    #[test]
    fn a_gs1_content_read_at_two_symbols_is_one_content_with_the_parsed_grid() {
        // the grid reader's read of one symbol and the port's of another:
        // the same content, whose geometry is the one a read measured
        let found = every_order(
            &[
                fnc1(parsed(read(0, b"10ABC", NoEci, Q, L)), Fnc1::First),
                fnc1(read(1, b"10ABC", NoEci, X, R), Fnc1::First),
            ],
            &[],
        );
        assert_eq!(engines(&found), [vec![QrGrid, Rxing]]);
        let corners = found[0].geometry.corners.map(|(corners, _)| corners[0].x);
        assert_eq!(corners, L);
    }

    #[test]
    fn a_read_two_parses_contain_joins_neither() {
        let found = every_order(
            &[
                parsed(read(0, A1, eci4(), Q, L)),
                parsed(read(1, A1, located(&[(7, 0)]), Q, L)),
                read(2, A1, Signalled, X, L),
            ],
            &[],
        );
        assert_eq!(engines(&found), [vec![QrGrid], vec![QrGrid]]);
    }

    #[test]
    fn reconciliation_follows_the_evidence_lattice() {
        // (first account, second account, detections, account kept first)
        let cases = [
            (Unobserved, NoEci, 1, NoEci),
            (NoEci, Unobserved, 1, NoEci),
            (Unobserved, eci4(), 1, eci4()),
            (Signalled, Signalled, 1, Signalled),
            (Signalled, eci4(), 1, eci4()),
            (eci4(), Signalled, 1, eci4()),
            (eci4(), eci4(), 1, eci4()),
            (NoEci, Signalled, 2, NoEci),
            (NoEci, eci4(), 2, NoEci),
            (eci4(), located(&[(4, 1)]), 2, eci4()),
            (eci4(), located(&[(3, 0)]), 2, eci4()),
        ];
        for (first, second, count, kept) in cases {
            let found = every_order(
                &[
                    read(0, A1, first.clone(), X, NOWHERE),
                    read(1, A1, second.clone(), Q, NOWHERE),
                ],
                &[],
            );
            assert_eq!(found.len(), count, "{first:?} then {second:?}");
            assert_eq!(found[0].key.eci, kept, "{first:?} then {second:?}");
        }
    }

    #[test]
    fn fnc1_first_and_second_never_reconcile() {
        // the same bytes under GS1 (first) and under an AIM application
        // (second) are two contents, a plain read a third; an unknown
        // position agrees with all three and joins none
        let found = every_order(
            &[
                fnc1(read(0, b"37abc", NoEci, Q, NOWHERE), Fnc1::Unobserved),
                fnc1(read(1, b"37abc", NoEci, X, NOWHERE), Fnc1::First),
                fnc1(
                    read(2, b"37abc", NoEci, EngineKind::Rescue, NOWHERE),
                    Fnc1::Second,
                ),
                read(3, b"37abc", NoEci, Q, NOWHERE),
            ],
            &[],
        );
        let positions: Vec<Fnc1> = found.iter().map(|d| d.key.fnc1).collect();
        assert_eq!(positions, [Fnc1::First, Fnc1::Second, Fnc1::None]);
        assert!(found.iter().all(|d| d.engines.len() == 1));
    }

    #[test]
    fn a_read_with_corners_joins_the_admitting_detection_it_overlaps() {
        // two symbols of [A1] side by side — unmarked on the left, ECI 4 on
        // the right — and a read both admit: where it lies decides; a read
        // WITHOUT a place both admit joins none
        let base = [
            parsed(read(0, A1, NoEci, Q, L)),
            parsed(read(1, A1, eci4(), Q, R)),
            read(2, A1, Unobserved, EngineKind::Rescue, Some(212.0)),
        ];
        let found = every_order(&base, &[]);
        assert_eq!(
            engines(&found),
            [vec![QrGrid], vec![QrGrid, EngineKind::Rescue]]
        );
        // (its FNC1 position unobserved too, so it never folds into the
        // rescue read)
        let mut reads = base.to_vec();
        reads.push(fnc1(read(3, A1, Unobserved, X, NOWHERE), Fnc1::Unobserved));
        assert_eq!(
            engines(&every_order(&reads, &[])),
            [vec![QrGrid], vec![QrGrid, EngineKind::Rescue]]
        );
    }

    #[test]
    fn identical_reads_fold_with_the_first_geometry() {
        // engines united; the first corners keep their photometry, whatever
        // the order the reads arrive in
        let mut later = read(1, b"same", NoEci, Q, R);
        later.geometry.corners = Some((square_at(210.0), true));
        let found = every_order(
            &[
                read(0, b"same", NoEci, X, NOWHERE),
                read(2, b"same", NoEci, Q, L),
                later,
            ],
            &[],
        );
        assert_eq!(engines(&found), [vec![Rxing, QrGrid]]);
        assert_eq!(
            found[0]
                .geometry
                .corners
                .map(|(c, inverted)| (c[0].x, inverted)),
            Some((210.0, true)),
            "the earliest read that carries corners"
        );
    }

    #[test]
    fn reconcile_bounds() {
        // 65 distinct reads — 64 reconciled (the 65th counted), at most 16
        // published, the QR family first
        let mut store = ReadStore::default();
        for i in 0..65u32 {
            let mut read = read(i, format!("symbol-{i}").as_bytes(), NoEci, X, NOWHERE);
            if i % 2 == 0 {
                read.symbology = Symbology::DataMatrix;
                read.key.eci = Unobserved;
                read.key.fnc1 = Fnc1::Unobserved;
            }
            store.collect(read);
        }
        assert_eq!((store.reads.len(), store.dropped), (MAX_DISTINCT_READS, 1));
        let found = store.reconcile();
        assert_eq!(found.len(), MAX_DETECTIONS);
        assert!(found.iter().all(|d| d.symbology == Symbology::QrCode));
        assert_eq!(found[0].key.raw, b"symbol-1");
        // a known content still folds in past the bound
        store.collect(read(70, b"symbol-1", NoEci, Q, NOWHERE));
        assert_eq!(store.reconcile()[0].engines, [Rxing, QrGrid]);
    }

    fn port(raw: &[u8], place: Option<f32>) -> Refusal {
        Refusal {
            port: Some(key(raw, Signalled, Fnc1::None)),
            place: place.map(square_at),
            grid: None,
        }
    }

    fn published(store: &ReadStore) -> Vec<(Vec<u8>, Vec<EngineKind>)> {
        store
            .reconcile()
            .into_iter()
            .map(|d| (d.key.raw, d.engines))
            .collect()
    }

    #[test]
    fn a_refusal_withholds_the_reads_its_name_covers_and_nothing_else() {
        // the port key (abc, signalled, none) withholds unparsed QR Code
        // reads (abc, signalled) and (abc, unobserved) — retroactively
        let mut store = store(
            [
                read(0, b"abc", Signalled, X, NOWHERE),
                read(1, b"abc", Unobserved, Q, NOWHERE),
            ],
            &[],
        );
        assert_eq!(published(&store).len(), 1);
        store.refuse(port(b"abc", None), 2);
        assert!(
            published(&store).is_empty(),
            "a later proof marks earlier reads"
        );
        // never a no-ECI read, a GS1 one, a parsed read or another symbology
        let mut micro = read(4, b"abc", Signalled, X, NOWHERE);
        micro.symbology = Symbology::MicroQrCode;
        for other in [
            read(3, b"abc", NoEci, X, NOWHERE),
            fnc1(read(3, b"abc", Signalled, X, NOWHERE), Fnc1::First),
            parsed(read(3, b"abc", eci4(), X, NOWHERE)),
            micro,
        ] {
            let store = store_with(other.clone(), port(b"abc", None));
            assert_eq!(published(&store).len(), 1, "{other:?}");
        }
    }

    #[test]
    fn a_refusal_that_names_nothing_takes_no_record() {
        // a stream rxing's port refuses too: no read of it to withhold, and
        // a page of them never closes the walk
        let nameless = Refusal {
            port: None,
            place: L.map(square_at),
            grid: None,
        };
        let mut store = store([read(0, b"abc", Signalled, X, L)], &[]);
        for attempt in 0..100 {
            store.refuse(nameless.clone(), attempt);
        }
        assert_eq!(store.records(), 0);
        assert!(!store.failed_closed());
        assert_eq!(published(&store), [(b"abc".to_vec(), vec![Rxing])]);
    }

    fn store_with(read: Read, refusal: Refusal) -> ReadStore {
        let mut store = ReadStore::default();
        store.collect(read);
        store.refuse(refusal, 0);
        store
    }

    #[test]
    fn a_refusal_withholds_only_where_the_refused_symbol_is() {
        // a well-formed symbol beside a refused one, their port reads alike —
        // the refusal withholds the read that lies inside the refused grid,
        // never the other
        let store = store_with(read(0, b"abc", Signalled, X, L), port(b"abc", R));
        assert_eq!(published(&store).len(), 1, "elsewhere: it stands");
        let store = store_with(read(0, b"abc", Signalled, X, R), port(b"abc", R));
        assert!(published(&store).is_empty(), "inside: withheld");
        // a read made at both places is evidence of a symbol elsewhere
        let mut twice = read(0, b"abc", Signalled, X, R);
        twice.fold(read(1, b"abc", Signalled, X, L));
        assert_eq!(published(&store_with(twice, port(b"abc", R))).len(), 1);
        // a read without a place never fails the place test
        let store = store_with(read(0, b"abc", Signalled, X, NOWHERE), port(b"abc", R));
        assert_eq!(published(&store).len(), 0);
    }

    /// The quad footprint `detector` measured of the 100 px square at `x`,
    /// in `attempt`, on a 1000 px plane.
    fn seen_at(x: f32, attempt: u32, detector: EngineKind) -> occurrence::Observation {
        occurrence::Observation {
            footprint: occurrence::Footprint::candidate(
                occurrence::Kind::Quad,
                square_at(x).to_vec(),
                detector,
            )
            .validated((1000, 1000)),
            rank: Rank {
                attempt,
                source: 0,
                index: 0,
            },
            side: 1000,
        }
    }

    #[test]
    fn a_standing_read_publishes_no_copy_where_its_refusal_holds() {
        // an unparsed read made at both places stands by the copy elsewhere;
        // the refused copy is not one of its occurrences
        let at = |n: u32, x: Option<f32>| {
            let mut hit = read(n, b"abc", Signalled, X, x);
            hit.observations.push(seen_at(x.unwrap(), n, Rxing));
            hit
        };
        let mut twice = at(0, R);
        twice.fold(at(1, L));
        let store = store_with(twice.clone(), port(b"abc", R));
        let [detection] = &store.reconcile()[..] else {
            panic!("{:?}", store.reconcile());
        };
        assert_eq!(detection.observations, vec![seen_at(L.unwrap(), 1, Rxing)]);
        // a refusal of another content holds nothing of it
        let store = store_with(twice.clone(), port(b"xyz", R));
        assert_eq!(store.reconcile()[0].observations.len(), 2);
        // nor does one without a place (it would withhold the read whole)
        let store = store_with(parsed(twice), port(b"abc", R));
        assert_eq!(
            store.reconcile()[0].observations.len(),
            2,
            "parsed: no refusal applies"
        );
    }

    #[test]
    fn a_parsed_read_of_the_same_attempt_protects_an_earlier_read() {
        // a proof and a parsed read admitting an earlier observation in one
        // attempt — the observation is kept, with its engines and first-seen
        // order
        let mut store = ReadStore::default();
        store.collect(read(0, b"abc", Signalled, X, NOWHERE));
        store.collect(read(1, b"zzz", NoEci, X, NOWHERE));
        store.refuse(port(b"abc", None), 2);
        store.collect(parsed(read(2, b"abc", eci4(), Q, L)));
        assert_eq!(
            published(&store),
            [
                (b"abc".to_vec(), vec![Rxing, QrGrid]),
                (b"zzz".to_vec(), vec![Rxing])
            ]
        );
        // so does the other walk's parsed content (the alpha seed)
        let mut seeded = ReadStore::seeded(Seed {
            refusals: vec![port(b"abc", None)],
            protection: vec![(Symbology::QrCode, key(b"abc", eci4(), Fnc1::None))],
            ..Seed::default()
        });
        seeded.collect(read(0, b"abc", Signalled, X, NOWHERE));
        assert_eq!(published(&seeded).len(), 1);
    }

    #[test]
    fn a_refusal_past_capacity_withholds_up_to_its_attempt() {
        // 16 recorded refusals; a 17th, found in attempt 3, withholds what
        // was read up to attempt 3 — a later attempt's read stands
        let mut store = ReadStore::default();
        for i in 0..MAX_REFUSALS {
            store.refuse(port(&[u8::try_from(i).unwrap()], None), 0);
        }
        store.collect(read(3, b"zzz", Signalled, X, NOWHERE));
        store.refuse(port(b"zzz", None), 3);
        assert_eq!(store.refusals.len(), MAX_REFUSALS, "the capacity holds");
        assert_eq!(published(&store).len(), 0);
        store.collect(read(3, b"zzz", Signalled, X, NOWHERE));
        assert!(published(&store).is_empty(), "the same attempt's read too");
        store.collect(read(4, b"zzz", Signalled, X, NOWHERE));
        assert_eq!(published(&store).len(), 1, "then it lapses");
        // the opposite-background walk receives it
        assert_eq!(store.seed(0).refusals.len(), MAX_REFUSALS + 1);
        let mut walk2 = ReadStore::seeded(store.seed(0));
        walk2.collect(read(9, b"zzz", Signalled, X, NOWHERE));
        assert_eq!(published(&walk2).len(), 0);
    }

    /// A port refusal of `raw` at a 100 px square at `x`.
    fn port_at(raw: &[u8], x: f32) -> Refusal {
        port(raw, Some(x))
    }

    /// The publication as a set: what stands, never in which order.
    fn published_set(store: &ReadStore) -> Vec<(Vec<u8>, Vec<EngineKind>)> {
        let mut found = published(store);
        found.sort_by(|a, b| a.0.cmp(&b.0));
        found
    }

    #[test]
    fn a_refused_stream_is_one_record_wherever_it_is_refused() {
        // a record is keyed by the stream's names, never by where it was
        // refused. One name refused at 17 jittered places (one symbol
        // rescaled at every attempt) is one record, so a second name refused
        // after it is a full-strength record: its read stays withheld after
        // the attempt that refused it
        let mut store = ReadStore::default();
        for i in 0..=16u16 {
            store.refuse(port_at(b"aaa", 10.0 + f32::from(i) * 0.25), u32::from(i));
        }
        store.refuse(port(b"bbb", R), 17);
        store.collect(read(17, b"bbb", Signalled, X, R));
        store.collect(read(18, b"bbb", Signalled, X, R));
        assert!(published(&store).is_empty(), "{:?}", published(&store));
        assert_eq!(store.refusals.len(), 2, "one record per name");
    }

    #[test]
    fn a_refusal_found_again_past_capacity_withholds_up_to_its_latest_attempt() {
        // 16 refused streams fill the capacity; a 17th found again at the
        // same place in a later attempt withholds up to that attempt — then
        // lapses where it is not found again
        let mut store = ReadStore::default();
        for i in 0..MAX_REFUSALS {
            store.refuse(port(&[u8::try_from(i).unwrap()], None), 0);
        }
        store.refuse(port(b"zzz", R), 17);
        store.refuse(port(b"zzz", R), 18);
        store.collect(read(18, b"zzz", Signalled, X, R));
        assert!(published(&store).is_empty(), "found again: withheld");
        store.collect(read(19, b"zzz", Signalled, X, R));
        assert_eq!(published(&store).len(), 1, "then it lapses");
    }

    #[test]
    fn refusals_and_reads_withhold_alike_in_every_arrival_order() {
        // within capacity, what a walk withholds depends on its refusals and
        // reads, never on their order. One symbol refused at 15 jittered
        // places first; then a small set in every order, each event at the
        // attempt it arrives in: a 16th place of that symbol, a second
        // stream, its read, a read of the first content elsewhere (another
        // symbol: it stands) and an unrelated read
        type Event = fn(&mut ReadStore, u32);
        let events: [Event; 5] = [
            |store, attempt| store.refuse(port_at(b"aaa", 14.0), attempt),
            |store, attempt| store.refuse(port(b"bbb", R), attempt),
            |store, attempt| store.collect(read(attempt, b"bbb", Signalled, X, R)),
            |store, attempt| store.collect(read(attempt, b"aaa", Signalled, X, Some(410.0))),
            |store, attempt| store.collect(read(attempt, b"zzz", NoEci, X, NOWHERE)),
        ];
        for order in permutations(events.len()) {
            let mut store = ReadStore::default();
            for i in 0..15u16 {
                store.refuse(port_at(b"aaa", 10.0 + f32::from(i) * 0.25), u32::from(i));
            }
            for (k, &event) in order.iter().enumerate() {
                events[event](&mut store, 15 + u32::try_from(k).unwrap());
            }
            assert_eq!(
                published_set(&store),
                [
                    (b"aaa".to_vec(), vec![Rxing]),
                    (b"zzz".to_vec(), vec![Rxing])
                ],
                "order {order:?}"
            );
        }
    }

    #[test]
    fn the_refusal_bookkeeping_is_bounded_and_fails_closed() {
        // past capacity at most as many records again are kept, never one
        // per refused grid of every attempt; past that the walk fails
        // closed — every unparsed QR Code read collected up to that attempt
        // is withheld, a parsed one never
        let mut store = ReadStore::default();
        store.collect(read(500, b"plain", NoEci, X, NOWHERE));
        store.collect(parsed(read(500, b"parsed", eci4(), Q, L)));
        for i in 0..1000u32 {
            store.refuse(port(format!("s{i}").as_bytes(), None), i);
        }
        assert!(
            store.overflow.len() <= MAX_REFUSALS,
            "{}",
            store.overflow.len()
        );
        assert_eq!(published_set(&store), [(b"parsed".to_vec(), vec![QrGrid])]);
        store.collect(read(1000, b"later", NoEci, X, NOWHERE));
        assert_eq!(published(&store).len(), 2, "a later read stands");
        // the opposite-background walk starts from a bounded seed and fails
        // closed throughout
        let seed = store.seed(0);
        assert!(
            seed.refusals.len() <= 2 * MAX_REFUSALS,
            "{}",
            seed.refusals.len()
        );
        let mut walk2 = ReadStore::seeded(seed);
        walk2.collect(read(3, b"other", NoEci, X, NOWHERE));
        assert_eq!(published(&walk2).len(), 0);
    }

    #[test]
    fn a_read_made_at_nine_scales_of_one_symbol_keeps_a_place_for_its_twin() {
        // places are told apart by containment, never by exact equality:
        // one symbol read at nine attempt scales is one place, so a twin
        // read elsewhere is recorded too and a refusal of the first symbol
        // never withholds the folded read — whichever arrives last
        let scales: Vec<Read> = (1..=9u16)
            .map(|i| {
                read(
                    u32::from(i),
                    b"abc",
                    Signalled,
                    X,
                    Some(10.0 + f32::from(i) * 0.1),
                )
            })
            .collect();
        let twin = read(10, b"abc", Signalled, X, R);
        for twin_first in [true, false] {
            let mut reads = scales.clone();
            if twin_first {
                reads.insert(0, twin.clone());
            } else {
                reads.push(twin.clone());
            }
            let store = store(reads, &[port(b"abc", L)]);
            assert_eq!(published(&store).len(), 1, "twin first: {twin_first}");
            assert_eq!(store.reads[0].places.len(), 2, "one place per symbol");
        }
    }

    #[test]
    fn a_stream_is_taken_before_a_format_read_without_one() {
        // the errors of a grid followed module by module are not the code's:
        // such a read states its format, until one with a stream joins it
        let stream = MaskedStream {
            bits: vec![7; 26],
            bit_len: 208,
        };
        let of = |attempt, stream, version| {
            let mut read = parsed(read(attempt, A1, NoEci, Q, L));
            read.geometry.stream = Some((stream, version, EcLevel::M, 3));
            read
        };
        let kept = |reads: &[Read]| {
            let found = every_order(reads, &[]);
            let (stream, version, ..) = found[0].geometry.stream.clone().unwrap();
            (stream.is_some(), version)
        };
        let followed = |attempt, version| of(attempt, None, version);
        let sampled = |attempt, version| of(attempt, Some(stream.clone()), version);
        assert_eq!(kept(&[followed(0, 1), followed(1, 2)]), (false, 1));
        assert_eq!(kept(&[followed(0, 1), sampled(1, 2)]), (true, 2));
        assert_eq!(kept(&[sampled(0, 1), followed(1, 2)]), (true, 1));
        assert_eq!(kept(&[sampled(1, 1), sampled(0, 2)]), (true, 2));
    }

    #[test]
    fn geometry_comes_from_the_detections_earliest_read_that_carries_it() {
        // spec/07: geometry comes from the detection's earliest read that
        // carries it. An unobserved qr_grid read (attempt 0, corners) joins the
        // detection a later parsed read forms (attempt 1) in step 3: the
        // corners and their photometry are the earlier read's, in any order
        let mut early = read(0, A1, Unobserved, Q, L);
        early.geometry.corners = Some((square_at(10.0), true));
        let mut later = parsed(read(1, A1, NoEci, Q, Some(12.0)));
        later.geometry.corners = Some((square_at(12.0), false));
        let found = every_order(&[early, later], &[]);
        assert_eq!(found.len(), 1);
        assert_eq!(
            found[0]
                .geometry
                .corners
                .map(|(corners, inverted)| (corners[0].x, inverted)),
            Some((10.0, true))
        );
    }

    #[test]
    fn the_walk_goes_on_while_only_signalled_qr_reads_were_found() {
        // continuation over the reads that stand
        let settled = |reads: Vec<Read>, refusals: &[Refusal]| store(reads, refusals).settled();
        assert!(!settled(Vec::new(), &[]), "nothing found");
        assert!(!settled(vec![read(0, b"abc", Signalled, X, NOWHERE)], &[]));
        let mut ean = read(1, b"4006381333931", Unobserved, X, NOWHERE);
        ean.symbology = Symbology::Ean13;
        assert!(
            !settled(
                vec![read(0, b"abc", Signalled, X, NOWHERE), ean.clone()],
                &[]
            ),
            "other symbologies neither stop nor prolong it"
        );
        assert!(settled(vec![ean], &[]));
        for account in [NoEci, Unobserved, located(&[(26, 0)])] {
            assert!(
                settled(
                    vec![
                        read(0, b"abc", Signalled, X, NOWHERE),
                        read(1, b"xyz", account.clone(), X, NOWHERE),
                    ],
                    &[]
                ),
                "{account:?}"
            );
        }
        for symbology in [Symbology::MicroQrCode, Symbology::RectangularMicroQrCode] {
            let mut other = read(0, b"abc", Signalled, X, NOWHERE);
            other.symbology = symbology;
            assert!(settled(vec![other], &[]), "{symbology:?}");
        }
        // withheld reads do not count
        assert!(!settled(
            vec![
                read(0, b"abc", Signalled, X, NOWHERE),
                read(1, b"zzz", Signalled, X, NOWHERE),
                read(2, b"zzz", Unobserved, Q, NOWHERE),
            ],
            &[port(b"zzz", None)]
        ));
        // a read that located its declarations settles the stage beside a
        // signalled one
        assert!(settled(
            vec![
                read(0, b"abc", Signalled, X, L),
                parsed(read(1, b"abc", located(&[(26, 0)]), Q, L)),
            ],
            &[]
        ));
    }

    fn arbitrary_read() -> impl Strategy<Value = (u8, u8, u8, u8, u8)> {
        (0u8..2, 0u8..5, 0u8..3, 0u8..2, 0u8..3)
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(64))]
        /// Order independence over arbitrary sets of up to 64 reads.
        #[test]
        fn reconcile_is_order_independent_over_arbitrary_sets(
            shapes in proptest::collection::vec(arbitrary_read(), 1..64)
                .prop_flat_map(|shapes| {
                    let n = shapes.len();
                    (Just(shapes), Just((0..n).collect::<Vec<usize>>()).prop_shuffle())
                }),
        ) {
            let (shapes, order) = shapes;
            let reads: Vec<Read> = shapes
                .iter()
                .enumerate()
                .map(|(n, &(raw, eci, fnc1_code, engine, at))| {
                    let raw: &[u8] = if raw == 0 { A1 } else { b"abc" };
                    let eci = match eci {
                        0 => Unobserved,
                        1 => NoEci,
                        2 => Signalled,
                        3 => eci4(),
                        _ => located(&[(7, 0)]),
                    };
                    let engine = [X, Q][usize::from(engine)];
                    let at = [NOWHERE, L, R][usize::from(at)];
                    let position = [Fnc1::None, Fnc1::First, Fnc1::Unobserved][usize::from(fnc1_code)];
                    let mut read = fnc1(read(u32::try_from(n).unwrap(), raw, eci, engine, at), position);
                    if engine == Q && matches!(read.key.eci, EciEvidence::Located(_) | NoEci) {
                        read = parsed(read);
                    }
                    read
                })
                .collect();
            let expected = summary(&store(reads.iter().cloned(), &[]).reconcile());
            let shuffled = order.iter().map(|&i| reads[i].clone());
            prop_assert_eq!(summary(&store(shuffled, &[]).reconcile()), expected);
        }
    }

    /// The read, with a known correction margin of its own word.
    fn margin(mut read: Read, m: i32) -> Read {
        read.margin = Margin::Known(m);
        read
    }

    #[test]
    fn a_content_whose_every_known_margin_is_negative_is_refused() {
        // 07-pipeline § Acceptance: errors alone took every measured word of
        // the content past the Annex B reserve
        let qr_grid = |m| margin(parsed(read(1, b"abc", NoEci, Q, L)), m);
        let rxing = read(0, b"abc", NoEci, X, L);
        // alone: nothing published, nothing settled, S5 not stopped
        let alone = store([qr_grid(-1)], &[]);
        assert!(alone.reconcile().is_empty() && !alone.settled() && !alone.found());
        // a read of unknown margin inherits the refusal
        assert!(
            store([qr_grid(-1), rxing.clone()], &[])
                .reconcile()
                .is_empty()
        );
        // one read keeping a margin confirms the content: one detection, the
        // refused word's engine among its engines
        let found = every_order(&[qr_grid(-1), margin(rxing.clone(), 0)], &[]);
        assert_eq!(engines(&found), [vec![Rxing, QrGrid]]);
        // two negative margins never confirm each other
        assert!(every_order(&[qr_grid(-1), margin(rxing.clone(), -2)], &[]).is_empty());
        // no known margin: published as before
        assert_eq!(
            engines(&store([rxing.clone()], &[]).reconcile()),
            [vec![Rxing]]
        );
        // another content is not touched: other bytes, or an account the
        // refused one does not agree with
        let other = read(2, b"xyz", NoEci, X, R);
        let declared = read(3, b"abc", located(&[(26, 0)]), X, R);
        let found = every_order(&[qr_grid(-1), other, declared], &[]);
        assert_eq!(
            found.iter().map(|d| d.key.raw.clone()).collect::<Vec<_>>(),
            [b"xyz".to_vec(), b"abc".to_vec()]
        );
        // folded reads keep their best margin
        let mut folded = store([qr_grid(-1)], &[]);
        folded.collect(margin(parsed(read(4, b"abc", NoEci, Q, L)), 2));
        assert_eq!(engines(&folded.reconcile()), [vec![QrGrid]]);
    }

    /// A UPC-E read of `raw` made on a plane whose longest side is `side`.
    fn upce(n: u32, raw: &[u8], side: u32) -> Read {
        let mut read = fnc1(read(n, raw, Unobserved, X, NOWHERE), Fnc1::Unobserved);
        read.symbology = Symbology::UpcE;
        read.needs_confirmation = true;
        read.scales = Some((side, side));
        read
    }

    #[test]
    fn a_read_that_needs_confirmation_stands_on_two_independent_scales() {
        let raw = b"04917052";
        // one plane: provisional — nothing published or settled, S5 runs
        let one = store([upce(0, raw, 512)], &[]);
        assert!(one.reconcile().is_empty() && !one.settled() && !one.found());
        assert!(!one.confirmed(Symbology::UpcE, raw));
        // planes of equal dimensions never confirm each other
        assert!(
            store([upce(0, raw, 552), upce(1, raw, 552)], &[])
                .reconcile()
                .is_empty()
        );
        // longest sides 1.25 apart do; just under does not
        let two = store([upce(0, raw, 512), upce(1, raw, 640)], &[]);
        assert_eq!(two.reconcile().len(), 1);
        assert!(two.settled() && two.found() && two.confirmed(Symbology::UpcE, raw));
        assert!(
            store([upce(0, raw, 512), upce(1, raw, 639)], &[])
                .reconcile()
                .is_empty()
        );
        // other bytes of the symbology confirm nothing
        assert!(
            store([upce(0, raw, 512), upce(1, b"15658982", 1024)], &[])
                .reconcile()
                .is_empty()
        );
        // an EAN-13 read alone stands and settles
        let mut ean = read(0, b"9506000134352", Unobserved, X, NOWHERE);
        ean.symbology = Symbology::Ean13;
        ean.scales = Some((512, 512));
        assert!(store([ean], &[]).settled());
        // the decision is one of the read set, in every order
        let reads = [upce(0, raw, 512), upce(1, raw, 552), upce(2, raw, 1024)];
        assert_eq!(every_order(&reads, &[]).len(), 1);
    }

    #[test]
    fn a_fold_unites_the_parse_keeps_eight_places_and_waits_only_if_both_wait() {
        // one read parsed and one not, identical otherwise: the stream was
        // parsed, whichever folds in
        let unparsed = read(0, A1, NoEci, X, L);
        let mut parsed_too = read(1, A1, NoEci, X, L);
        parsed_too.parsed = true;
        let mut folded = unparsed.clone();
        folded.fold(parsed_too.clone());
        assert!(folded.parsed);
        let mut folded = parsed_too;
        folded.fold(unparsed);
        assert!(folded.parsed);
        // a read that needs no confirmation clears the wait; two that wait,
        // wait
        let mut waiting = upce(0, b"04917052", 512);
        let mut settled = upce(1, b"04917052", 512);
        settled.needs_confirmation = false;
        waiting.fold(settled);
        assert!(!waiting.needs_confirmation);
        let mut waiting = upce(0, b"04917052", 512);
        waiting.fold(upce(1, b"04917052", 640));
        assert!(waiting.needs_confirmation);
        // nine symbols, 200 px apart: the first eight places are kept
        let mut many = read(0, A1, NoEci, X, Some(0.0));
        for (n, x) in (1u32..).zip([200.0, 400.0, 600.0, 800.0, 1000.0, 1200.0, 1400.0, 1600.0]) {
            many.fold(read(n, A1, NoEci, X, Some(x)));
        }
        assert_eq!(many.places.len(), MAX_PLACES);
        assert_eq!(many.places.last().map(|place| place[0].x), Some(1400.0));
    }

    /// A GS1 `DataBar` read of `raw` whose linkage flag is `linked`.
    fn databar(n: u32, raw: &[u8], linked: bool) -> Read {
        let mut read = fnc1(read(n, raw, Unobserved, X, NOWHERE), Fnc1::First);
        read.symbology = Symbology::DataBar;
        read.linked_composite = linked;
        read
    }

    #[test]
    fn a_fold_keeps_a_composite_link_that_either_read_announces() {
        let raw = b"0109506000134352";
        for (own, theirs) in [(false, true), (true, false), (true, true), (false, false)] {
            let mut folded = databar(0, raw, own);
            folded.fold(databar(1, raw, theirs));
            assert_eq!(folded.linked_composite, own || theirs, "{own} {theirs}");
        }
    }

    #[test]
    fn a_refused_stream_remembers_eight_symbols_then_withholds_anywhere() {
        let abc = key(b"abc", Signalled, Fnc1::None);
        let mut refused = Refused::new(abc, Some(square_at(0.0)), 0);
        // a second symbol: both remembered, a read elsewhere is not held
        refused.again(Some(square_at(200.0)), 1);
        assert_eq!(refused.places.as_ref().map(Vec::len), Some(2));
        assert!(refused.holds(square_at(200.0)) && !refused.holds(square_at(400.0)));
        for (attempt, x) in (2u32..).zip([400.0, 600.0, 800.0, 1000.0, 1200.0, 1400.0]) {
            refused.again(Some(square_at(x)), attempt);
        }
        assert_eq!(refused.places.as_ref().map(Vec::len), Some(MAX_PLACES));
        assert!(!refused.holds(square_at(1600.0)));
        // a ninth symbol: refused at more than it remembers, anywhere
        refused.again(Some(square_at(1600.0)), 8);
        assert!(refused.places.is_none());
        assert!(refused.holds(square_at(5000.0)));
        assert_eq!(refused.attempt, 8);
    }

    #[test]
    fn a_store_publishes_all_of_another_while_each_content_stands() {
        let before = store([read(0, b"abc", NoEci, X, L)], &[]);
        assert!(before.publishes_all_of(&before));
        // another content, or another reader of the same one, takes nothing
        let mut more = before.clone();
        more.collect(read(1, b"def", NoEci, X, L));
        more.collect(margin(parsed(read(1, b"abc", NoEci, Q, L)), 2));
        assert!(more.publishes_all_of(&before));
        assert!(!before.publishes_all_of(&more), "a content is missing");
        // a word past the reserve refuses the content the first read gave
        let mut less = before.clone();
        less.collect(margin(parsed(read(1, b"abc", NoEci, Q, L)), -1));
        assert!(!less.publishes_all_of(&before));
    }

    #[test]
    fn a_margin_counts_for_a_standing_read_of_the_same_content_within_the_reserve() {
        let asked = read(9, A1, NoEci, X, L);
        let measured = |read: Read| store([read], &[]).has_margin(&asked);
        assert!(measured(margin(read(0, A1, NoEci, Q, L), 0)));
        // another content within the reserve, the same one past it or not
        // measured at all: no margin to rely on
        assert!(!measured(margin(read(0, E_ACUTE, NoEci, Q, L), 0)));
        assert!(!measured(margin(read(0, A1, eci4(), Q, L), 0)));
        assert!(!measured(margin(read(0, A1, NoEci, Q, L), -1)));
        assert!(!measured(read(0, A1, NoEci, Q, L)));
        // a read the refusals withhold does not stand
        let withheld = store_with(margin(read(0, A1, Signalled, Q, L), 0), port(A1, L));
        assert!(!withheld.has_margin(&read(9, A1, Signalled, X, L)));
    }

    #[test]
    fn a_read_of_unknown_evidence_joins_only_a_detection_of_its_fnc1_position() {
        // a located GS1 detection at L and a qr_grid read of its bytes there:
        // unobserved evidence agrees, FNC1 none does not — two detections
        let gs1 = fnc1(parsed(read(0, A1, eci4(), X, L)), Fnc1::First);
        let found = every_order(&[gs1.clone(), read(1, A1, Unobserved, Q, L)], &[]);
        assert_eq!(engines(&found), [vec![Rxing], vec![QrGrid]]);
        // a position unknown, a located account it does not agree with: the
        // same
        let declared = fnc1(read(1, A1, NoEci, Q, L), Fnc1::Unobserved);
        let found = every_order(&[gs1, declared], &[]);
        assert_eq!(engines(&found), [vec![Rxing], vec![QrGrid]]);
    }

    #[test]
    fn reads_forming_a_detection_of_one_identity_form_one() {
        // reconciled as given: identical reads would fold in a store first
        // signalled reads of one position, no located detection: one
        let found = reconcile(vec![
            read(0, A1, Signalled, X, L),
            read(1, A1, Signalled, Q, L),
        ]);
        assert_eq!(engines(&found), [vec![Rxing, QrGrid]]);
        // of two positions: two
        let found = reconcile(vec![
            read(0, A1, Signalled, X, L),
            fnc1(read(1, A1, Signalled, Q, L), Fnc1::First),
        ]);
        assert_eq!(engines(&found), [vec![Rxing], vec![QrGrid]]);
        // unobserved reads with nothing formed before them: one per identity
        let found = reconcile(vec![
            read(0, A1, Unobserved, Q, L),
            read(1, A1, Unobserved, X, L),
        ]);
        assert_eq!(engines(&found), [vec![QrGrid, Rxing]]);
    }

    #[test]
    fn a_detection_s_engine_reading_is_its_reads_one_reading() {
        // reconciled as given: identical reads would fold in a store first
        let with = |n, engine, reading| engine_reading(read(n, YAMADA, NoEci, engine, L), reading);
        let found = reconcile(vec![
            with(0, X, EngineReading::ShiftJis),
            with(1, Q, EngineReading::ShiftJis),
        ]);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].engine_reading, EngineReading::ShiftJis);
        let found = reconcile(vec![
            with(0, X, EngineReading::ShiftJis),
            with(1, Q, EngineReading::Gb18030),
        ]);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].engine_reading, EngineReading::None);
        // a read without one says nothing either way
        let found = reconcile(vec![
            with(0, X, EngineReading::None),
            with(1, Q, EngineReading::Gb18030),
        ]);
        assert_eq!(found[0].engine_reading, EngineReading::Gb18030);
    }

    #[test]
    fn a_refusal_of_other_bytes_holds_no_copy_of_a_read() {
        let at = |n: u32, x: Option<f32>| {
            let mut hit = read(n, b"abc", Signalled, X, x);
            hit.observations.push(seen_at(x.unwrap(), n, Rxing));
            hit
        };
        let mut twice = at(0, R);
        twice.fold(at(1, L));
        let store = store_with(twice, port(b"xyz", R));
        let [detection] = &store.reconcile()[..] else {
            panic!("{:?}", store.reconcile());
        };
        assert_eq!(
            detection.observations,
            [seen_at(R.unwrap(), 0, Rxing), seen_at(L.unwrap(), 1, Rxing)]
        );
    }

    #[test]
    fn a_read_standing_on_a_parse_elsewhere_publishes_no_refused_copy() {
        // the scanner parsed the content at L and refused the stream at R
        // under the port's account of it: rxing's read at R stands on that
        // parse, yet its copy at R is not one of its occurrences
        let refused = Refusal {
            port: Some(key(b"abc", NoEci, Fnc1::None)),
            place: R.map(square_at),
            grid: None,
        };
        let mut at_r = read(0, b"abc", NoEci, X, R);
        at_r.observations.push(seen_at(R.unwrap(), 0, Rxing));
        let mut at_l = parsed(read(1, b"abc", NoEci, Q, L));
        at_l.observations.push(seen_at(L.unwrap(), 1, QrGrid));
        let store = store([at_r.clone(), at_l], std::slice::from_ref(&refused));
        let [detection] = &store.reconcile()[..] else {
            panic!("{:?}", store.reconcile());
        };
        assert_eq!(detection.engines, [Rxing, QrGrid]);
        assert_eq!(detection.observations, [seen_at(L.unwrap(), 1, QrGrid)]);
        // the other walk's parse (the alpha seed) protects it the same way:
        // a read made at R and L stands, without its copy at R
        let mut seeded = ReadStore::seeded(Seed {
            refusals: vec![refused],
            protection: vec![(Symbology::QrCode, key(b"abc", NoEci, Fnc1::None))],
            ..Seed::default()
        });
        let mut at_l = read(2, b"abc", NoEci, X, L);
        at_l.observations.push(seen_at(L.unwrap(), 2, Rxing));
        let mut twice = at_r;
        twice.fold(at_l);
        seeded.collect(twice);
        let [detection] = &seeded.reconcile()[..] else {
            panic!("{:?}", seeded.reconcile());
        };
        assert_eq!(detection.engines, [Rxing]);
        assert_eq!(detection.observations, [seen_at(L.unwrap(), 2, Rxing)]);
    }

    #[test]
    fn a_fold_flags_a_footprint_left_out_by_either_read_or_by_itself() {
        // a read's occurrences are incomplete once a footprint was left out
        // past MAX_OBSERVATIONS: the flag survives every fold, whichever
        // read carried it, and a fold that crowds a footprint out raises it
        let with = |n: u32, copies: std::ops::Range<u16>, dropped: bool| {
            let mut hit = read(n, A1, NoEci, X, L);
            hit.observations = copies.map(|x| seen_at(f32::from(x), n, Rxing)).collect();
            hit.observations_dropped = dropped;
            hit
        };
        let folded = |mut own: Read, other: Read| {
            own.fold(other);
            (own.observations.len(), own.observations_dropped)
        };
        assert_eq!(occurrence::MAX_OBSERVATIONS, 128);
        // room for both: nothing left out
        assert_eq!(
            folded(with(0, 0..64, false), with(1, 64..128, false)),
            (128, false)
        );
        // one footprint too many: the fold leaves one out and says so
        assert_eq!(
            folded(with(0, 0..64, false), with(1, 64..129, false)),
            (128, true)
        );
        // a folded-in read had left one out: flagged, though the fold had room
        assert_eq!(folded(with(0, 0..1, false), with(1, 1..2, true)), (2, true));
        // both left one out: still flagged
        assert_eq!(
            folded(with(0, 0..64, false), with(1, 64..129, true)),
            (128, true)
        );
        // the read's own flag survives a fold that leaves nothing out
        assert_eq!(folded(with(0, 0..1, true), with(1, 1..2, false)), (2, true));
        // and the walk's publication says so: the store folds the two reads
        let store = store([with(0, 0..64, false), with(1, 64..129, false)], &[]);
        let [detection] = &store.reconcile()[..] else {
            panic!("{:?}", store.reconcile());
        };
        assert_eq!(
            (detection.observations.len(), detection.observations_dropped),
            (128, true)
        );
    }

    #[test]
    fn the_published_contents_saturate_only_past_their_capacity() {
        // as many distinct contents as are published: every one of them,
        // nothing left out; one more: the latest is left out, and said so
        let contents = |count: u32| -> Vec<Read> {
            (0..count)
                .map(|n| read(n, format!("symbol-{n}").as_bytes(), NoEci, X, NOWHERE))
                .collect()
        };
        let published = |found: &[Reconciled]| -> Vec<String> {
            found
                .iter()
                .map(|detection| String::from_utf8(detection.key.raw.clone()).unwrap())
                .collect()
        };
        let capacity = u32::try_from(MAX_DETECTIONS).unwrap();
        let first: Vec<String> = (0..capacity).map(|n| format!("symbol-{n}")).collect();
        let (found, saturated) = reconcile_counted(contents(capacity));
        assert_eq!((published(&found), saturated), (first.clone(), false));
        let (found, saturated) = reconcile_counted(contents(capacity + 1));
        assert_eq!((published(&found), saturated), (first, true));
    }
}
