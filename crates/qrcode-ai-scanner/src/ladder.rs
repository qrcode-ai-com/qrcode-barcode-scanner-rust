//! Deterministic decode ladder — S1 pyramid → S2 direct → S3 enhance → S4
//! deep → S5 rescue.
//!
//! Replaces the v0.2 RNG brute force: the attempt sequence is a fixed,
//! declared order, so the same input under the same config always walks the
//! same path. Budget (wall clock) and cooperative cancellation are checked
//! between attempts, between the regions an rxing pass reads and within the
//! search for QR Code grids ([`engine::Ends`]): one reading is not
//! interruptible.
//! Early exit happens at stage boundaries: a stage that finds something
//! still completes, so consensus data within that stage is preserved — and
//! a stage that found only QR Code reads whose ECI declarations are
//! signalled, never located, does not end the walk (a later stage may
//! locate them), nor one whose only reads the acceptance holds
//! (`engine::reconcile`). A read of a symbology the readers invent from
//! noise gets one decode of that symbology alone on its attempt's plane at
//! three quarters of its size, right after the attempt (at most one per
//! content and `MAX_CONFIRMATIONS` per walk, past the deadline too, never
//! after cancellation): the read at an independent scale it waits for. A
//! UPC-E read is first held to a second scan line: its bytes must read
//! again in a band beside the row it was read on, in the attempt's image,
//! or the read is dropped before anything collects or confirms it.
//!
//! Every attempt runs the engines, records the refusals they prove,
//! re-reads the reads no parse of the attempt carries where they lie and no
//! recorded refusal withholds (`engine::locate`, at most `MAX_REREADS` per
//! scan) and collects the reads (`engine::reconcile`). Nothing is decided
//! per attempt: the walk ends with the reconciliation of the whole read
//! set.
//!
//! A walk that ends without a matrix code reads a small copy of the picture
//! last, for the QR family alone ([`SMALL_SIDE`], the `small` stage): a count
//! of pixels bounds it and the deadline does not, so it takes no time from a
//! stage, and a picture that a stage reads never pays for it.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use web_time::Instant;

#[cfg(feature = "engine-rxing")]
use crate::beside::Finder;
use crate::engine::content::{self, ContentKey, EciEvidence, Fnc1, Reading, Segments};
use crate::engine::locate::{LocateHint, Located};
use crate::engine::occurrence::{self, Footprint, Grouped, Kind, Observation};
use crate::engine::reconcile::{Geometry, Rank, Read, ReadStore, Reconciled, Seed, inside, source};
use crate::engine::{self, RawDetection, Refusal};
use crate::error::{Result, ScanError};
use crate::input::LumaImage;
use crate::laid::Laid;
use crate::outline::Outlines;
use crate::report::{EngineKind, PipelineTrace, Point, Saturation, StageTrace, Symbology};
use crate::rescue::{Margin, RescueCandidate};
use crate::transform::{self, Channel, SourcePlanes};

/// Cooperative cancellation handle. Cheap to clone; `Send + Sync`.
#[derive(Debug, Clone, Default)]
pub struct CancelToken(Arc<AtomicBool>);

impl CancelToken {
    /// A fresh, non-cancelled token.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Request cancellation — honoured at the next attempt boundary, or at
    /// the next region the attempt reads.
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    /// Whether cancellation has been requested.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

/// Stress-scoring depth — how many cells each axis ramp runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ScoreDepth {
    /// No scoring (camera frames).
    Off,
    /// Reduced ramps (upload tool).
    Reduced,
    /// Full ramps (generator quality gate).
    Full,
}

/// Stage-level scan configuration. Build from a profile preset, then adjust
/// public fields as needed (the struct is non-exhaustive: presets are the
/// only constructors). Clone-not-Copy: the axis-skip list is a collection.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
#[expect(
    clippy::struct_excessive_bools,
    reason = "stage switches ARE independent booleans — a bitflags layer would obscure the API"
)]
pub struct ScanConfig {
    /// Wall-clock budget in milliseconds. `None` = unbounded: the scan runs the full
    /// ladder, bounded only by the input-size `Limits`, never by time — the mode for
    /// strictly reproducible reports. Every built-in profile sets one (full 4 s · fast
    /// 800 ms · frame 80 ms) and server callers should keep a budget. A planned unit
    /// the deadline prevents does not run and the report says so
    /// (`trace.budget_exhausted`): a judgment it interrupts is absent, never partial.
    /// (`Some(0)` cuts immediately; bindings exposing a numeric budget map `0` →
    /// unbounded — see each binding's docs.)
    pub budget_ms: Option<u64>,
    /// S1 — decode a ≤`pyramid_side` downscale first (cheapest win), and,
    /// where the walk ends without a matrix code, a smaller copy for the QR
    /// family alone (the `small` stage, spec/07 property 9).
    pub pyramid: bool,
    /// S2 — decode the full-resolution luma, or, where the pyramid read
    /// codes, what may stand beside them; then, in a walk that goes on past
    /// this stage (`enhance` or `deep`), once more around the QR Codes
    /// already read, for a small one beside a large one (spec/07 property 2).
    /// A barcode laid on a slant, which no row and no column crosses whole, is
    /// then read along its bars (spec/07 property 13).
    pub direct: bool,
    /// S3 — enhance set: otsu · invert · contrast · R/G/B channels. A scan
    /// that plans this stage or the next one may also take, last of all, a
    /// second look at an image whose light hides a QR Code (spec/07 property 6).
    pub enhance: bool,
    /// S4 — curated deep grid (size × contrast × binarization). A scan that
    /// plans it also looks, once everything else is done, for a QR Code with a
    /// corner pattern out of sight (spec/07 property 10), when it has read
    /// nothing, for one too small or too blurred to be cut in black and white
    /// (spec/07 property 11), and, when it plans the direct stage too, for
    /// codes that an image larger than `max_engine_side` shows too small there
    /// (spec/07 property 12).
    pub deep: bool,
    /// Longest side of the S1 pyramid attempt.
    pub pyramid_side: u32,
    /// Hard cap on the longest side of the images handed to the engines —
    /// the wall-clock of one reading is otherwise unbounded (a single rxing
    /// `TryHarder` reading of 64MP is not interruptible). They see no larger
    /// one, but for parts of the image that hold 1,048,576 pixels between
    /// them at most: those of spec/07 property 12, in a scan that plans
    /// `deep`, at twice this scale at most, and those of property 13, a barcode
    /// on a slant, whose pixels are taken at that scale and read at three times
    /// their size at most.
    /// Detections are rescaled to original coordinates.
    pub max_engine_side: u32,
    /// Stress-scoring depth applied after a successful decode.
    pub score_depth: ScoreDepth,
    /// Stress axes EXCLUDED from scoring — integration config for hosts
    /// where an axis is meaningless (a generated preview has no capture
    /// angle: builders skip `perspective` + `rotation`). Skipped axes never
    /// run (their stress cells are never built — real wall-clock savings)
    /// and the composite renormalizes over the axes that DID run, so the
    /// value stays 0-100 on the same contract-v3 weights. The report
    /// self-describes: `score.axes` carries only the axes that ran. Empty
    /// (every profile's default) = the full six-axis contract, byte for
    /// byte. Skipping ALL axes yields no score at all (an axis-less value
    /// would be fiction) — same outcome as `ScoreDepth::Off`.
    pub score_skip_axes: Vec<crate::report::StressAxis>,
    /// Score SECTIONS excluded from the report — the same integration seam
    /// as `score_skip_axes`, for report blocks instead of stress axes. A
    /// host that displays neither the correction margin nor the ISO
    /// parameters skips `uec` + `iso15415`: the wire carries `null` for
    /// them and the UEC-driven hints never fire. The UEC margin is still
    /// measured and caps the composite, so `score.value`, `score.grade` and
    /// the ISO `overall` never move — skipping checks is surface truth,
    /// never score surgery. Empty (every profile's default) = every section
    /// runs, byte for byte.
    pub score_skip_checks: Vec<ScoreCheck>,
    /// Background handling for inputs that carry transparent pixels — the
    /// flatten runs BEFORE luma conversion and RGB extraction, so every
    /// downstream stage (ladder · score · UEC · ISO) sees the composited
    /// image. Opaque inputs never enter this path: their reports stay
    /// byte-identical whatever this is set to.
    pub alpha_background: AlphaBackground,
    /// HOST palette colors probed by the placement envelope, on top of the
    /// neutral sweep — "does my design survive on MY theme/brand colors",
    /// answered inside one scan instead of one full scan per color
    /// (`alpha.envelope.palette`). Probes are luma-space like the rest of
    /// the sweep and budget-bounded per probe. At most
    /// [`ScanConfig::MAX_ALPHA_PALETTE`] colors (a palette is the first
    /// caller-sized loop in the scan path — unbounded, it would be a CPU
    /// amplifier under `budget_ms: None`): [`ScanConfig::validate`], which
    /// every scan runs first, refuses a longer one with `QRS-006`, and the
    /// bindings refuse a longer list before the core sees it, with their own
    /// argument error. Empty (every profile's default) = the neutral sweep
    /// only.
    pub alpha_palette: Vec<[u8; 3]>,
    /// The symbologies the scan looks for. Empty (every profile's default)
    /// = every symbology the build reads. A host that only handles some of
    /// them names those: no reader of another symbology runs in any stage,
    /// and the stages that exist for the others are not planned — the
    /// native-resolution completion after a QR pyramid read when no listed
    /// symbology is outside the QR family, the look around the codes already
    /// read, the deep stage and the small copy when none is inside it. A
    /// listed symbology is read by the same readers, judged and reported as
    /// in an unrestricted scan, with the one difference
    /// that fewer readers imply: an unrestricted scan sets each symbol it
    /// reads aside and reads again around it, so a symbol that shares its
    /// rows with one of an unlisted symbology (two linear codes side by
    /// side) can need its neighbor listed to be read; and a UPC-A symbol
    /// read with `ean13` listed and `upc_a` not is the EAN-13 it also is
    /// (a leading zero). The report says what it looked for
    /// (`trace.formats`).
    pub formats: Vec<crate::report::Symbology>,
    /// Read the forms of GS1 Digital Link URIs that URI Syntax 1.3.0 removed and earlier
    /// resolvers still accept: a GTIN of 8, 12 or 13 digits, zero-filled to 14, and the
    /// convenience alphas (`/gtin/`, `/ser/`), each stated as an issue of the URI
    /// (`payload.issues`) so that the URI is never reported conformant. `false` (every
    /// profile's default) = such a URL is a plain URL (spec/05).
    pub gs1_digital_link_legacy: bool,
    /// The GS1 retail scanning mode: with `Mode1`, `Mode2` or `Mode3`, the report gains
    /// `retail`, the image's GS1 symbols grouped into one pack per GTIN and the data a
    /// point-of-sale scanner in that mode transmits for each (spec/01 § Retail), its
    /// Restricted Circulation Numbers set aside, and a GS1 Data Matrix read
    /// on the downscaled pyramid gets the input-resolution pass a QR Code gets (spec/07
    /// property 2). `Off` (every profile's default) = no `retail` key, the walk unchanged.
    pub retail: crate::report::RetailMode,
}

/// A skippable score SECTION — the same integration seam as
/// [`crate::report::StressAxis`]-skipping, for report blocks instead of stress axes. A host
/// that displays neither the correction margin nor the ISO parameters skips
/// them at scan time: the wire carries `null` for them and the section-driven
/// hints never fire; the verdict never moves. Config-only (never
/// serialized) — the report self-describes through the absent sections.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScoreCheck {
    /// Unused-error-correction margin (`score.uec`) — skipping it also
    /// withholds the ISO `unused_error_correction` parameter and silences
    /// the hints it drives (`raise_error_correction`, `low_correction_margin`
    /// and the margin path of `reduce_art_texture`). The margin is still
    /// measured: it caps the composite either way.
    Uec,
    /// ISO 15415-informed parameters (`score.iso15415`). Independent of
    /// [`ScoreCheck::Uec`]: skipping UEC alone nulls only the
    /// `unused_error_correction` parameter inside a still-present block.
    Iso15415,
    /// The alpha placement envelope (`alpha.envelope`) — the neutral-
    /// background decode sweep for transparent inputs. Skipping it never
    /// touches the flatten itself (the verdict keeps its declared
    /// background); it only drops the sweep and silences the
    /// `alpha_background_dependent` hint.
    AlphaEnvelope,
}

impl ScoreCheck {
    /// Parse the wire name of the section (`uec` / `iso15415` /
    /// `alpha_envelope` — the report field spellings). Same shape as
    /// [`crate::report::StressAxis::from_name`]: `None` on anything else,
    /// so bindings can fail LOUD on a typo.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "uec" => Some(Self::Uec),
            "iso15415" => Some(Self::Iso15415),
            "alpha_envelope" => Some(Self::AlphaEnvelope),
            _ => None,
        }
    }
}

/// Named axis-skip presets — the drift-proof spelling of the two canonical
/// integration postures, so N host surfaces cannot slowly diverge on their
/// hand-built skip lists. Pure sugar over `score_skip_axes` (the bindings
/// reject passing BOTH, loudly): `design` = a generated preview with no
/// capture geometry (skips perspective + rotation · keeps lighting — the
/// glare cell measures the DESIGN's fragility, not the capture) · `capture`
/// = the full six-axis contract for photo/camera surfaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScorePreset {
    /// Generated-preview posture: skip `perspective` + `rotation`.
    Design,
    /// Photo/camera posture: every axis runs (an explicit spelling of the
    /// default — so integrations can WRITE their posture down).
    Capture,
}

impl ScorePreset {
    /// Parse the cross-language wire name (`design` · `capture`) — the ONE
    /// mapping every binding reuses. `None` on anything else, loud upstream.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "design" => Some(Self::Design),
            "capture" => Some(Self::Capture),
            _ => None,
        }
    }

    /// The axes this preset SKIPS.
    #[must_use]
    pub fn skips(self) -> Vec<crate::report::StressAxis> {
        match self {
            Self::Design => vec![
                crate::report::StressAxis::Perspective,
                crate::report::StressAxis::Rotation,
            ],
            Self::Capture => Vec::new(),
        }
    }
}

/// Background applied under transparent pixels BEFORE luma conversion and
/// RGB extraction — the config side of the report's `alpha` block. A
/// transparent asset has no one background: 0.8.x read the STORED RGB
/// under the transparency, an exporter-dependent verdict (canvas exports
/// store black under full transparency, image editors often white — the
/// same visual design scored 100, 74 or "no detection" depending on which
/// tool exported it). Config-only, never serialized; the report echoes the
/// requested mode and the resolved background.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlphaBackground {
    /// Resolve the maximum-contrast background from the design's own
    /// visible pixels: dark content (alpha-weighted mean luma < 128)
    /// flattens over white, light content over black — the code is
    /// measured on its intended placement. A zero-detection scan retries
    /// once over the opposite background (`alpha.fallback_used`), so a
    /// mis-called mean can never turn a decodable design into a false
    /// "no detection".
    Auto,
    /// Force a white background.
    White,
    /// Force a black background.
    Black,
    /// Force the host's real placement background (sRGB) — the truest
    /// verdict when the embedder knows the surface the code will sit on.
    Custom([u8; 3]),
    /// Drop the alpha channel (the pre-0.9 behavior) and carry no `alpha`
    /// block at all. Escape hatch for byte-parity with 0.8.x — never the
    /// default, because the verdict depends on invisible stored RGB.
    None,
}

impl AlphaBackground {
    /// Parse one PALETTE color for the envelope's palette probes —
    /// `white` · `black` · `#rrggbb`. The flatten keywords `auto`/`none`
    /// are modes, not colors, and are rejected here. Same loud-typo seam
    /// as [`AlphaBackground::from_name`].
    #[must_use]
    pub fn palette_color(name: &str) -> Option<[u8; 3]> {
        match name {
            "white" => Some([255; 3]),
            "black" => Some([0; 3]),
            _ => match Self::from_name(name) {
                Some(Self::Custom(rgb)) => Some(rgb),
                _ => None,
            },
        }
    }

    /// Parse the cross-language wire name (`auto` · `white` · `black` ·
    /// `none` · `#rrggbb`) — the ONE mapping every binding reuses. `None`
    /// on anything else, so bindings fail LOUD on a typo.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "auto" => Some(Self::Auto),
            "white" => Some(Self::White),
            "black" => Some(Self::Black),
            "none" => Some(Self::None),
            _ => {
                let hex = name.strip_prefix('#')?;
                // from_str_radix alone would admit signs ("+a") — hexdigit-gate first.
                if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return None;
                }
                let channel = |i: usize| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok();
                Some(Self::Custom([channel(0)?, channel(2)?, channel(4)?]))
            }
        }
    }
}

impl ScanConfig {
    /// Hard cap on `alpha_palette` (anti-DoS: a palette entry costs a
    /// composite + up to three decode attempts). [`ScanConfig::validate`]
    /// refuses a longer palette with `QRS-006`; every binding refuses one
    /// before the core sees it. 32 covers any real theme/brand palette with
    /// headroom.
    pub const MAX_ALPHA_PALETTE: usize = 32;

    /// The largest `budget_ms` a scan accepts: 4 294 967 295 ms (about 49.7
    /// days), the one range every binding can carry exactly and every
    /// platform clock can add to now. A larger budget is refused
    /// (`QRS-006`), never silently made unbounded.
    pub const MAX_BUDGET_MS: u64 = 4_294_967_295;

    /// Refuse a configuration no scan can honour (`QRS-006`), before any
    /// input is read: a budget above [`ScanConfig::MAX_BUDGET_MS`], a zero
    /// pyramid or engine side, a palette above
    /// [`ScanConfig::MAX_ALPHA_PALETTE`]. [`crate::Scanner::scan`] checks it
    /// first.
    ///
    /// # Errors
    /// `QRS-006` naming the first option out of its domain.
    pub fn validate(&self) -> crate::Result<()> {
        if let Some(ms) = self.budget_ms
            && ms > Self::MAX_BUDGET_MS
        {
            return Err(crate::ScanError::invalid_option(
                "budget_ms",
                format!(
                    "{ms} ms is above the maximum {} ms (no budget = unbounded)",
                    Self::MAX_BUDGET_MS
                ),
            ));
        }
        for (option, side) in [
            ("pyramid_side", self.pyramid_side),
            ("max_engine_side", self.max_engine_side),
        ] {
            if side == 0 {
                return Err(crate::ScanError::invalid_option(
                    option,
                    "a side of 0 pixels; the smallest is 1",
                ));
            }
        }
        if self.alpha_palette.len() > Self::MAX_ALPHA_PALETTE {
            return Err(crate::ScanError::invalid_option(
                "alpha_palette",
                format!(
                    "{} colors (max {})",
                    self.alpha_palette.len(),
                    Self::MAX_ALPHA_PALETTE
                ),
            ));
        }
        Ok(())
    }

    /// The symbologies named by `names`, for [`ScanConfig::formats`]: wire
    /// names ([`crate::Symbology::name`]: `qr_code`, `ean13`, …), in the
    /// order given. One parser for every binding, so they accept and refuse
    /// the same names.
    ///
    /// # Errors
    /// `QRS-006` naming the first unknown name: a typo never widens the
    /// scan back to every symbology.
    pub fn formats_from_names<S: AsRef<str>>(
        names: &[S],
    ) -> crate::Result<Vec<crate::report::Symbology>> {
        names
            .iter()
            .map(|name| {
                let name = name.as_ref();
                crate::report::Symbology::from_name(name).ok_or_else(|| {
                    let known: Vec<&str> = crate::report::Symbology::ALL
                        .iter()
                        .map(|symbology| symbology.name())
                        .collect();
                    crate::ScanError::invalid_option(
                        "formats",
                        format!("unknown symbology `{name}`; expected {}", known.join(" | ")),
                    )
                })
            })
            .collect()
    }

    /// Everything on — the quality-gate profile (~4 s budget).
    #[must_use]
    pub fn full() -> Self {
        Self {
            budget_ms: Some(4_000),
            pyramid: true,
            direct: true,
            enhance: true,
            deep: true,
            pyramid_side: 512,
            max_engine_side: 2_048,
            score_depth: ScoreDepth::Full,
            score_skip_axes: Vec::new(),
            score_skip_checks: Vec::new(),
            alpha_background: AlphaBackground::Auto,
            alpha_palette: Vec::new(),
            formats: Vec::new(),
            gs1_digital_link_legacy: false,
            retail: crate::report::RetailMode::Off,
        }
    }

    /// Upload-tool profile: no deep grid (~800 ms budget).
    #[must_use]
    pub fn fast() -> Self {
        Self {
            budget_ms: Some(800),
            deep: false,
            score_depth: ScoreDepth::Reduced,
            ..Self::full()
        }
    }

    /// Camera-frame profile: pyramid + direct only (~80 ms budget).
    #[must_use]
    pub fn frame() -> Self {
        Self {
            budget_ms: Some(80),
            enhance: false,
            deep: false,
            score_depth: ScoreDepth::Off,
            ..Self::full()
        }
    }

    /// Whether this configuration judges a detection at all: `false` for
    /// score depth [`ScoreDepth::Off`] (the `frame` profile) and when every
    /// stress axis is skipped — such scans publish `score: null` whatever
    /// they decode and whatever the budget.
    #[must_use]
    pub fn computes_score(&self) -> bool {
        crate::score::plans_cells(self.score_depth, &self.score_skip_axes)
    }
}

/// Named scan profiles — the public selector.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum ScanProfile {
    /// Full ladder + full stress score (generator quality gate).
    #[default]
    Full,
    /// Reduced ladder, reduced budget (upload tool).
    Fast,
    /// Per-frame camera decode: no scoring, tight budget.
    Frame,
    /// Explicit stage configuration.
    Custom(ScanConfig),
}

impl ScanProfile {
    /// Parse the cross-language wire name (`full` · `fast` · `frame`) — the
    /// ONE mapping every binding reuses (drift-proof).
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "full" => Some(Self::Full),
            "fast" => Some(Self::Fast),
            "frame" => Some(Self::Frame),
            _ => None,
        }
    }

    /// The profile's [`ScanConfig`] — the embedder hook for adjusting a
    /// preset (e.g. tightening `budget_ms` for a UI-thread scan) before
    /// wrapping it back in [`ScanProfile::Custom`].
    #[must_use]
    pub fn config(self) -> ScanConfig {
        match self {
            Self::Full => ScanConfig::full(),
            Self::Fast => ScanConfig::fast(),
            Self::Frame => ScanConfig::frame(),
            Self::Custom(config) => config,
        }
    }
}

/// Rescue candidates kept per walk (S5 cost is per candidate).
const MAX_RESCUE_CANDIDATES: usize = crate::rescue::MAX_CANDIDATES;

/// Re-reads per scan (both walks of an alpha fallback together): each
/// spends at most `engine::locate::MAX_PROBES` format probes and as many
/// error-correction attempts. The reads of a walk's small copy have what the
/// walk left of them, and take none from the next walk.
const MAX_REREADS: usize = 16;

/// Confirmation decodes per walk: at most one per (symbology, bytes).
const MAX_CONFIRMATIONS: usize = 4;

/// The pixels the confirmation decodes of a walk read between them, each its
/// whole image at least: their one bound, since they do not follow the clock
/// ([`Run::confirm`]). It ends the case nothing else would end, and is no
/// promise of time. A code lost is not told and a late answer is, so it stands
/// one step above the smallest count that lost no code of the 100 pages it was
/// measured on, 128 × 2²⁰.
const CONFIRMING_PIXELS: u64 = 40 * 2_048 * 2_048;

/// The longest side of the small copy ([`Run::small_copy`]), in pixels. A
/// measured choice, and not a sharp one: of the pictures the `frame` profile
/// does not read, every side from 160 to 300 reads about as many, and this
/// one read the most of those the `full` profile does not read either.
const SMALL_SIDE: u32 = 224;

/// The pixels the pass over the small copy reads, the regions beside its
/// reads included, whatever the time: as many as a square copy of the
/// default `pyramid_side` holds.
const SMALL_PIXELS: u64 = 512 * 512;

/// The pixels that the look at the picture itself reads
/// ([`LadderOutcome::look_finer`]), all its places together: a quarter of a
/// working plane of the profiles. A place that would take more than what is
/// left of them is left out.
#[cfg(feature = "engine-rxing")]
const FINER_PIXELS: u64 = 1_024 * 1_024;

/// How much larger than the working plane the picture is read there at most. A
/// module that the plane shows at all has a pixel or more in it, and reads at
/// twice that: a larger picture would only take longer.
#[cfg(feature = "engine-rxing")]
const FINER: u32 = 2;

/// The pixels that the look along bars on a slant reads ([`Run::look_along`]),
/// all its places together, and the least length one is read at.
#[cfg(feature = "engine-rxing")]
const SLANTED_PIXELS: u64 = 1_024 * 1_024;
#[cfg(feature = "engine-rxing")]
const SLANTED_LEAST: u32 = 64;

/// The module, in pixels, under which such a place is read at twice its size
/// too: a bar of one module then has the pixels the readers tell it by, on the
/// slant its edges fall between two of them.
#[cfg(feature = "engine-rxing")]
const FINE_MODULE: f32 = 3.0;

/// One S4 deep-recovery transform recipe. The SAME enumeration drives the
/// ladder and the score probe ([`crate::score`]'s `CellProbe`) — a symbol
/// that only decodes via rung N must measure its stress margin in that
/// decode class (the round-2 "decodes but scores 0" regression).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Rung {
    /// Downscale → multiplicative contrast/brightness → blur — the v0.2
    /// tier-3 "known-good" set, empirically selected on the original
    /// 74-image artistic corpus: contrast crushing averages art texture
    /// into module means (probe-verified on the legacy corpus, 2026-06-11).
    Boost {
        resize: u32,
        contrast: f32,
        brightness: f32,
        blur: f32,
    },
    /// Morphological close of DARK structures at native resolution, then
    /// downscale. Blob/dot pixel styles read as gap-noise to grid sampling —
    /// growing dark blobs merges them into solid modules. Kernel scales with
    /// render size: `side/divisor` (odd, floor 3). Probe-calibrated on the
    /// qrcode-ai.com template corpus (R3 blitz, 2026-06-11): k=11 and k=13
    /// at 1024px decode the blob class, k≤9 never does.
    MorphCloseDark {
        /// Kernel scale: `k = side/divisor`.
        divisor: u32,
        /// Post-close downscale side (sampling-friendly resolution).
        target: u32,
    },
    /// The mirror for LIGHT blob structures (light-on-dark styles).
    MorphCloseLight {
        /// Kernel scale: `k = side/divisor`.
        divisor: u32,
        /// Post-close downscale side.
        target: u32,
    },
}

impl Rung {
    /// Build this rung's attempt image.
    pub(crate) fn apply(self, luma: &LumaImage) -> LumaImage {
        match self {
            Self::Boost {
                resize,
                contrast,
                brightness,
                blur,
            } => {
                let sized = if resize > 0 {
                    transform::downscale_to(luma, resize)
                } else {
                    luma.clone()
                };
                let boosted = transform::contrast_boost(&sized, contrast, brightness);
                if blur > 0.3 {
                    transform::gaussian_blur(&boosted, blur)
                } else {
                    boosted
                }
            }
            Self::MorphCloseDark { divisor, target } => {
                let closed = transform::min_filter(luma, morph_kernel(luma, divisor));
                transform::downscale_to(&closed, target)
            }
            Self::MorphCloseLight { divisor, target } => {
                let closed = transform::max_filter(luma, morph_kernel(luma, divisor));
                transform::downscale_to(&closed, target)
            }
        }
    }
}

/// Blob-gap closing kernel: gaps scale with the symbol's render size, not
/// with module count — `side/divisor` (the min/max filters normalize to an
/// odd window ≥ 3 themselves; ONE normalization site, in `transform`).
fn morph_kernel(luma: &LumaImage, divisor: u32) -> u32 {
    luma.width().max(luma.height()) / divisor.max(1)
}

/// S4 deep rungs, cheap-and-common first. Boosts are the highest-yield
/// class on artistic codes; the morphological closes catch the blob/dot
/// pixel-style class that no contrast transform recovers (two kernel
/// scales cover the observed gap range).
pub(crate) const DEEP_RUNGS: [Rung; 15] = [
    Rung::Boost {
        resize: 400,
        contrast: 2.0,
        brightness: 1.0,
        blur: 0.0,
    },
    Rung::Boost {
        resize: 350,
        contrast: 2.5,
        brightness: 1.0,
        blur: 0.5,
    },
    Rung::Boost {
        resize: 300,
        contrast: 2.0,
        brightness: 1.1,
        blur: 0.3,
    },
    Rung::Boost {
        resize: 400,
        contrast: 1.8,
        brightness: 0.9,
        blur: 0.0,
    },
    Rung::Boost {
        resize: 250,
        contrast: 2.5,
        brightness: 1.0,
        blur: 1.0,
    },
    Rung::Boost {
        resize: 300,
        contrast: 3.0,
        brightness: 1.0,
        blur: 0.8,
    },
    Rung::Boost {
        resize: 0,
        contrast: 2.5,
        brightness: 1.0,
        blur: 0.0,
    },
    Rung::Boost {
        resize: 0,
        contrast: 2.0,
        brightness: 1.1,
        blur: 0.5,
    },
    Rung::Boost {
        resize: 500,
        contrast: 1.5,
        brightness: 1.0,
        blur: 0.0,
    },
    Rung::Boost {
        resize: 450,
        contrast: 2.2,
        brightness: 1.0,
        blur: 0.3,
    },
    Rung::Boost {
        resize: 350,
        contrast: 3.5,
        brightness: 1.2,
        blur: 1.0,
    },
    Rung::Boost {
        resize: 300,
        contrast: 4.0,
        brightness: 1.0,
        blur: 1.5,
    },
    Rung::MorphCloseDark {
        divisor: 93,
        target: 360,
    },
    Rung::MorphCloseDark {
        divisor: 76,
        target: 420,
    },
    Rung::MorphCloseLight {
        divisor: 93,
        target: 360,
    },
];

/// The deep rungs in the order the score's calibration tries them: the last
/// boost, the strongest contrast, comes after the closes.
///
/// The calibration keeps the first rung that reads, and every stress cell then
/// reads through it. A code drawn with dots that no other boost reads can read
/// after the last one, and few cells do. After a close, which fills the gaps
/// between the dots, most of them do.
pub(crate) fn calibration_rungs() -> impl Iterator<Item = Rung> {
    let [boosts @ .., last_boost, dark, wider_dark, light] = DEEP_RUNGS;
    boosts
        .into_iter()
        .chain([dark, wider_dark, light, last_boost])
}

/// One published content: the reconciled reads and the scanner's one
/// reading of them (its field set is what the score evaluates).
#[derive(Debug, Clone)]
pub(crate) struct MergedDetection {
    pub symbology: crate::report::Symbology,
    /// Original payload bytes, designators excluded.
    pub raw: Vec<u8>,
    /// The scanner's one interpretation of the content (`engine::content`).
    /// Identity is the content, not this text: two contents that read the
    /// same stay two detections.
    pub text: String,
    /// How `text` relates to `raw` (spec/01 § Content).
    pub charset: crate::report::Charset,
    pub masked_stream: Option<engine::MaskedStream>,
    pub corners: Option<[Point; 4]>,
    pub version: Option<u8>,
    pub ec: Option<crate::report::EcLevel>,
    pub mask: Option<u8>,
    /// FNC1 in first position (GS1). Second position is never GS1: the
    /// position itself travels in [`LadderOutcome::contents`].
    pub fnc1: bool,
    /// The GEOMETRY SOURCE's attempt photometrically inverted the symbol
    /// (light-on-dark original). Meaningful only when `corners` is `Some`;
    /// adopted together with the corners.
    pub photometric_inverted: bool,
    pub engines: Vec<EngineKind>,
    /// Where each physical copy of the content was measured (validated,
    /// original space): at least one, at most
    /// [`occurrence::MAX_OCCURRENCES`], earliest observed first.
    pub occurrences: Vec<Footprint>,
    /// A GS1 `DataBar` linked to a composite component the scanner did not
    /// read: its payload says the element string is incomplete (spec/05).
    pub linked_composite: bool,
    /// Its ISO/IEC 15424 symbology identifier, `None` when unknown
    /// (`engine::identifier::published`).
    pub identifier: Option<engine::identifier::SymbologyIdentifier>,
}

/// Ladder result: the published detections, what they are, the walk's
/// reads and refusals, and the execution trace.
#[derive(Debug)]
pub(crate) struct LadderOutcome {
    pub merged: Vec<MergedDetection>,
    /// Each detection's content and its one reading, aligned with `merged`:
    /// what the wire publishes (`eci`, `fnc1`) and what probes match reads
    /// against (`ContentKey::admits`).
    pub contents: Vec<(ContentKey, Reading)>,
    /// The walk's reads and refusals.
    store: ReadStore,
    /// What the walk publishes with the reads of its small copy, when they
    /// add a QR-family symbol to a walk that read no matrix code
    /// ([`LadderOutcome::adopt_small_copy`]), and all of these reads.
    with_small_copy: Option<(Published, ReadStore)>,
    /// Re-reads the scan spent.
    rereads: usize,
    /// Attempts the walk made.
    attempts: u32,
    /// Whether the walk published something without the reads of its look along
    /// bars on a slant, and these ([`ReadStore::set_aside`]): no look and no walk
    /// planned for a scan that has read nothing is left out for them.
    found: bool,
    aside: Vec<Read>,
    /// The QR Codes read by the light rings of their patterns alone, which
    /// nothing asks for before the last step
    /// ([`LadderOutcome::add_without_margin`]).
    without_margin: ReadStore,
    /// The image a second look would be at ([`LadderOutcome::look_again`]).
    kept: Option<Kept>,
    /// The images of the last look, two at most ([`LadderOutcome::look_past`]);
    /// `None` when the scan plans none.
    last: Option<Vec<Kept>>,
    /// The longest side of the image that a scan without a read looks closer
    /// at ([`LadderOutcome::look_closer`]); `None` when it plans no such look.
    closer: Option<u32>,
    /// What the look for the codes on a ground of their own starts from
    /// ([`LadderOutcome::look_at_grounds`]); `None` when the scan plans none.
    grounds: Option<Grounds>,
    /// What the look at the picture itself starts from
    /// ([`LadderOutcome::look_finer`]); `None` when the scan plans none.
    finer: Option<Finer>,
    pub trace: PipelineTrace,
}

/// What the look for the QR Codes on a ground of their own starts from
/// ([`LadderOutcome::look_at_grounds`]).
#[derive(Debug)]
#[cfg_attr(
    not(feature = "engine-rxing"),
    allow(dead_code, reason = "planned with every reader only")
)]
struct Grounds {
    /// The working plane of the walk.
    plane: Arc<LumaImage>,
    /// What the codes it shows are read for; `None` for a camera's walk, which
    /// says that they are there and leaves them to its next picture.
    reads: Option<engine::FormatFilter>,
}

/// What the look at a picture larger than its working plane starts from
/// ([`LadderOutcome::look_finer`]).
#[derive(Debug)]
#[cfg_attr(
    not(feature = "engine-rxing"),
    allow(dead_code, reason = "planned with every reader only")
)]
struct Finer {
    /// The working plane of the walk.
    plane: Arc<LumaImage>,
    /// The finder patterns the walk left on it in no code: the middle of each
    /// and the pixels of its modules.
    patterns: Vec<(Point, f32)>,
    /// What is read where a finder pattern shows, and where bars do.
    qr_family: Option<engine::FormatFilter>,
    others: Option<engine::FormatFilter>,
}

/// The reads of a walk as its report publishes them.
#[derive(Debug)]
struct Published {
    merged: Vec<MergedDetection>,
    /// Aligned with `merged` ([`LadderOutcome::contents`]).
    contents: Vec<(ContentKey, Reading)>,
    saturation: Saturation,
    /// The deadline left the outline of a copy as its reader measured it.
    late: bool,
}

impl Published {
    /// Whether one of the detections `family` names is published.
    fn reads(&self, family: impl Fn(Symbology) -> bool) -> bool {
        self.merged.iter().any(|d| family(d.symbology))
    }
}

/// What a scan looks for in an image that its walk kept, once every stage is
/// done.
#[derive(Debug, Clone, Copy)]
enum Look {
    /// What the light hides ([`engine::look_again`]).
    Again,
    /// What shows two of its three finder patterns ([`engine::look_past`]).
    Past,
}

/// An image of a walk whose pass left finder patterns that no code read in
/// it holds.
#[derive(Debug)]
#[cfg_attr(
    not(feature = "engine-qr-grid"),
    allow(dead_code, reason = "only the scanner's own reader leaves patterns")
)]
struct Kept {
    image: LumaImage,
    unread: engine::Unread,
    /// Its attempt flips dark and light ([`Attempt`]).
    inverts: bool,
    /// The place of its stage in the trace.
    stage: usize,
}

impl Kept {
    /// The one of a walk that is kept has the most pixels, then the most
    /// patterns, then comes first. The smaller copy of an image often shows
    /// more patterns, of codes too small in it to read.
    fn rank(&self) -> (usize, usize) {
        (self.image.data().len(), self.unread.patterns())
    }
}

impl LadderOutcome {
    /// Whether the scan has read nothing, but by the look of its walk along bars
    /// on a slant.
    pub(crate) fn is_bare(&self) -> bool {
        !self.found
    }

    /// What the opposite-background walk starts from: this walk's
    /// refusals (those past capacity included), the contents its parses
    /// read, the re-reads already spent, and what its look along bars on a slant
    /// read.
    pub(crate) fn seed(&self) -> Seed {
        Seed {
            aside: self.aside.clone(),
            ..self.store.seed(self.rereads)
        }
    }

    /// Whether `merged` holds a content that this scan does not publish.
    fn lacks_one_of(&self, merged: &[MergedDetection]) -> bool {
        let own = |other: &MergedDetection| {
            let mut own = self.merged.iter();
            own.any(|own| (own.symbology, &own.raw) == (other.symbology, &other.raw))
        };
        !merged.iter().all(own)
    }

    /// Publish what the walk's small copy adds to its reads, if anything.
    /// The scan asks once no other walk can answer. Returns whether it added
    /// something.
    pub(crate) fn adopt_small_copy(&mut self) -> bool {
        let Some((published, store)) = self.with_small_copy.take() else {
            return false;
        };
        self.store = store;
        self.merged = published.merged;
        self.contents = published.contents;
        self.trace.saturation = Some(published.saturation);
        self.found = true;
        if published.late {
            self.trace.budget_exhausted = Some(true);
        }
        true
    }

    /// Fold a second walk (the alpha fallback) in: both walks stay in the
    /// trace — their stages, panics and time, and the cut of either (the
    /// report is partial when the deadline prevented a planned unit of one
    /// of them) — and its detections replace these only when it found some.
    /// It started from this walk's refusals and protection ([`run_seeded`])
    /// and applied them place by place, so whatever it publishes already
    /// stands against them; and from what the look of this walk along bars on a
    /// slant read, which it publishes with its own and which is no detection it
    /// found. The small copies come after both: this walk's where the fallback
    /// found nothing, else the fallback's. Returns whether the fallback found a
    /// detection. The scan goes on from the reads and refusals of the walk it
    /// publishes, or of the fallback's when it publishes nothing, and its looks
    /// after both are at images over the background that is kept.
    pub(crate) fn fold_fallback(&mut self, mut fallback: LadderOutcome) -> bool {
        let own = !self.lacks_one_of(&fallback.merged) && self.adopt_small_copy();
        if !own {
            fallback.adopt_small_copy();
        }
        let found = !own && self.lacks_one_of(&fallback.merged);
        let stages = self.trace.stages.len();
        self.trace.stages.extend(fallback.trace.stages);
        self.trace.engine_panics = self
            .trace
            .engine_panics
            .saturating_add(fallback.trace.engine_panics);
        self.trace.total_ms += fallback.trace.total_ms;
        self.trace.budget_exhausted = Some(
            self.trace.budget_exhausted == Some(true)
                || fallback.trace.budget_exhausted == Some(true),
        );
        // the fallback runs after a walk that published nothing of its own: its
        // detection and occurrence capacities held; a read left out by
        // either walk is left out of the scan
        self.trace.saturation = Some(Saturation::either(
            self.trace.saturation.unwrap_or_default(),
            fallback.trace.saturation.unwrap_or_default(),
        ));
        if !own {
            self.store = fallback.store;
        }
        self.rereads = fallback.rereads;
        self.attempts = self.attempts.max(fallback.attempts);
        if found {
            self.merged = fallback.merged;
            self.contents = fallback.contents;
            self.found = fallback.found;
            self.without_margin = fallback.without_margin;
            let after = |kept: Kept| Kept {
                stage: kept.stage + stages,
                ..kept
            };
            self.kept = fallback.kept.map(after);
            let last = fallback.last;
            self.last = last.map(|images| images.into_iter().map(after).collect());
            self.grounds = fallback.grounds;
            self.finer = fallback.finer;
        }
        found
    }

    /// The second look of a scan (07-pipeline property 6), at the image that
    /// the walk kept, when a finder pattern of it is still in no code read:
    /// once everything else the scan planned is done but the last look
    /// ([`LadderOutcome::look_past`]), so that it takes the time that is left
    /// and delays nothing. It does not start past the deadline and stops
    /// there. `luma` is the original image.
    /// What it reads is published after what the walk read, each under the
    /// same order of families. Returns whether the first detection is another
    /// one now, or the first there is.
    pub(crate) fn look_again(
        &mut self,
        luma: &LumaImage,
        cancel: &CancelToken,
        deadline: Option<Instant>,
    ) -> Result<bool> {
        let Some(kept) = self.kept.take() else {
            return Ok(false);
        };
        let is_new = self.look(kept.stage, luma, cancel, deadline, |run| {
            run.look(&kept, Look::Again)
        })?;
        if let Some(last) = &mut self.last {
            last.push(kept);
        }
        Ok(is_new)
    }

    /// The look of a scan for a code that shows two of its finder patterns
    /// (07-pipeline property 10): at the image of the walk that was the
    /// first to show some in no code read, then at the one of the second look,
    /// each when two of its patterns are still in none. No other reader comes
    /// after it but the one of a scan without a read
    /// ([`LadderOutcome::look_closer`]) and the one at the picture itself
    /// ([`LadderOutcome::look_finer`]). It does not start past the deadline
    /// and stops there. Returns what [`LadderOutcome::look_again`] does.
    pub(crate) fn look_past(
        &mut self,
        luma: &LumaImage,
        cancel: &CancelToken,
        deadline: Option<Instant>,
    ) -> Result<bool> {
        let mut is_new = false;
        for kept in self.last.take().into_iter().flatten() {
            is_new |= self.look(kept.stage, luma, cancel, deadline, |run| {
                run.look(&kept, Look::Past)
            })?;
            #[cfg(all(feature = "engine-qr-grid", feature = "engine-rxing"))]
            if let Some(finer) = &mut self.finer {
                let size = |img: &LumaImage| (img.width(), img.height());
                if size(&finer.plane) == size(&kept.image) {
                    finer.patterns.extend(kept.unread.measured());
                }
            }
        }
        Ok(is_new)
    }

    /// The last look of a scan that has read nothing (07-pipeline property 11),
    /// for the codes too small or too blurred to be cut in black and white: at
    /// the working plane, whose light it reads. Its time and its reads count
    /// with the direct stage, the one that looks at the same image. It does not
    /// start past the deadline and stops there. Returns whether there is a
    /// first detection now.
    pub(crate) fn look_closer(
        &mut self,
        luma: &LumaImage,
        cancel: &CancelToken,
        deadline: Option<Instant>,
    ) -> Result<bool> {
        let Some(side) = self.closer.take().filter(|_| self.is_bare()) else {
            return Ok(false);
        };
        let mut stages = self.trace.stages.iter();
        let stage = stages.position(|stage| stage.stage == "direct");
        self.look(stage.unwrap_or(0), luma, cancel, deadline, |run| {
            run.look_closer(luma, side)
        })
    }

    /// The look of a scan that has read a code for the QR Codes beside it on a
    /// ground of their own (07-pipeline property 14), which no reader tells from
    /// the paper around their label ([`crate::ground`]). The working plane is asked
    /// whether it shows some, on one row in five: the comparisons are bounded, and a
    /// deadline that has passed ends the question past a first share, which is a cut.
    /// Where it does they are read, but in a camera's walk. The report says that it
    /// can lack copies (`trace.saturation.occurrences`) where one of them is not read
    /// then, or there is more to compare than the bounds let. The time and the reads
    /// count with the direct stage, the one that looks at the same image. The read
    /// does not start past the deadline and stops there. Returns what
    /// [`LadderOutcome::look_again`] does.
    #[cfg(feature = "engine-rxing")]
    pub(crate) fn look_at_grounds(
        &mut self,
        luma: &LumaImage,
        cancel: &CancelToken,
        deadline: Option<Instant>,
    ) -> Result<bool> {
        let Some(grounds) = self.grounds.take().filter(|_| !self.merged.is_empty()) else {
            return Ok(false);
        };
        let mut stages = self.trace.stages.iter();
        let stage = stages.position(|stage| stage.stage == "direct");
        let mut is_short = false;
        let is_new = self.look(stage.unwrap_or(0), luma, cancel, deadline, |run| {
            run.check_cancel()?;
            let (read, every) = run.qr_places(&grounds.plane);
            // a code read at a place no reader measured would be taken for another
            if !every {
                return Ok(0);
            }
            let codes = crate::ground::codes(&grounds.plane, &read, cancel, deadline);
            run.check_cancel()?;
            run.cut |= codes.is_cut;
            let mut found = 0;
            if let Some(reads) = grounds.reads.filter(|_| !codes.shown.is_empty()) {
                found = run.look_at_grounds(&grounds.plane, &codes.shown, reads)?;
            }
            is_short = codes.are_left(&run.qr_places(&grounds.plane).0);
            Ok(found)
        })?;
        if is_short {
            let saturation = self.trace.saturation.get_or_insert_default();
            saturation.occurrences = true;
        }
        Ok(is_new)
    }

    /// Such a look is planned with every reader only.
    #[cfg(not(feature = "engine-rxing"))]
    #[expect(
        clippy::unnecessary_wraps,
        clippy::unused_self,
        reason = "called as with every reader"
    )]
    pub(crate) fn look_at_grounds(
        &mut self,
        _: &LumaImage,
        _: &CancelToken,
        _: Option<Instant>,
    ) -> Result<bool> {
        Ok(false)
    }

    /// The look of a scan at the picture itself (07-pipeline property 12),
    /// where the working plane of a larger one shows a code too fine for it
    /// ([`crate::fine`]): once everything else the scan planned is done. Its
    /// time and its reads count with the direct stage, whose image shows these
    /// places. It does not start past the deadline and stops there. Returns
    /// what [`LadderOutcome::look_again`] does.
    pub(crate) fn look_finer(
        &mut self,
        luma: &LumaImage,
        cancel: &CancelToken,
        deadline: Option<Instant>,
    ) -> Result<bool> {
        let Some(finer) = self.finer.take() else {
            return Ok(false);
        };
        let mut stages = self.trace.stages.iter();
        let stage = stages.position(|stage| stage.stage == "direct");
        self.look(stage.unwrap_or(0), luma, cancel, deadline, |run| {
            run.look_finer(luma, &finer)
        })
    }

    /// The last step of a scan: the QR Codes that its passes read by the light
    /// rings of their patterns alone (07-pipeline property 1) come after all that
    /// it read, as far as there is room, but for those whose content it read too.
    /// Everything before is what it would be without them. They are read already,
    /// so the deadline ends nothing here but the outlines still to be laid, and
    /// they count with the direct stage. Returns whether one of them is the first
    /// detection.
    pub(crate) fn add_without_margin(
        &mut self,
        luma: &LumaImage,
        cancel: &CancelToken,
        deadline: Option<Instant>,
    ) -> Result<bool> {
        let store = std::mem::take(&mut self.without_margin);
        if !store.found() {
            return Ok(false);
        }
        let started = Instant::now();
        let run = Run {
            store,
            ..Run::new(
                cancel,
                deadline,
                (luma.width(), luma.height()),
                Seed::default(),
            )
        };
        let read = run.published(luma)?;
        let is_first = self.merged.is_empty();
        let (mut added, mut left_out) = (0_u32, false);
        for (one, content) in read.merged.into_iter().zip(read.contents) {
            let mut own = self.merged.iter().zip(&self.contents);
            if own.any(|(own, (key, _))| own.symbology == one.symbology && key.agrees(&content.0)) {
                continue;
            }
            if self.merged.len() >= engine::reconcile::MAX_DETECTIONS {
                left_out = true;
                break;
            }
            self.merged.push(one);
            self.contents.push(content);
            added += 1;
        }
        let trace = &mut self.trace;
        let ms = started.elapsed().as_secs_f64() * 1_000.0;
        trace.total_ms += ms;
        let mut stages = trace.stages.iter_mut();
        if let Some(stage) = stages.find(|stage| stage.stage == "direct") {
            stage.ms += ms;
            stage.detections_found = stage.detections_found.saturating_add(added);
        }
        if added > 0 && read.late {
            trace.budget_exhausted = Some(true);
        }
        let own = trace.saturation.unwrap_or_default();
        trace.saturation = Some(Saturation {
            reads: own.reads || read.saturation.reads,
            detections: own.detections || left_out || read.saturation.detections,
            occurrences: own.occurrences || (added > 0 && read.saturation.occurrences),
        });
        Ok(is_first && added > 0)
    }

    /// One look (`what`) at an image of the stage in this place of the trace,
    /// and what it reads published after what was read before. Returns whether
    /// the first detection is another one now.
    fn look(
        &mut self,
        stage: usize,
        luma: &LumaImage,
        cancel: &CancelToken,
        deadline: Option<Instant>,
        what: impl FnOnce(&mut Run<'_>) -> Result<u32>,
    ) -> Result<bool> {
        let started = Instant::now();
        let mut run = Run {
            store: std::mem::take(&mut self.store),
            without_margin: std::mem::take(&mut self.without_margin),
            attempts: self.attempts,
            ..Run::new(
                cancel,
                deadline,
                (luma.width(), luma.height()),
                Seed::default(),
            )
        };
        let found = what(&mut run)?;
        self.attempts = run.attempts;
        let trace = &mut self.trace;
        trace.engine_panics = trace.engine_panics.saturating_add(run.panics);
        if run.cut {
            trace.budget_exhausted = Some(true);
        }
        let ms = started.elapsed().as_secs_f64() * 1_000.0;
        trace.total_ms += ms;
        if let Some(stage) = trace.stages.get_mut(stage) {
            stage.ms += ms;
            stage.detections_found = stage.detections_found.saturating_add(found);
        }
        if found == 0 {
            (self.store, self.without_margin) = (run.store, run.without_margin);
            return Ok(false);
        }
        let outcome = run.finish(Vec::new(), started, luma, None)?;
        self.without_margin = outcome.without_margin;
        if outcome.trace.budget_exhausted == Some(true) {
            trace.budget_exhausted = Some(true);
        }
        trace.saturation = Some(Saturation::either(
            trace.saturation.unwrap_or_default(),
            outcome.trace.saturation.unwrap_or_default(),
        ));
        self.found |= self.lacks_one_of(&outcome.merged);
        let judged = std::mem::take(&mut self.merged).into_iter().next();
        let judged = judged.zip(self.contents.first());
        let mut merged = outcome.merged;
        let same = match (judged, merged.first_mut().zip(outcome.contents.first())) {
            (Some((judged, (key, _))), Some((first, (now, _))))
                if judged.symbology == first.symbology && key == now =>
            {
                // the report judged it: only its other copies are news
                *first = MergedDetection {
                    engines: std::mem::take(&mut first.engines),
                    occurrences: std::mem::take(&mut first.occurrences),
                    ..judged
                };
                true
            }
            (_, now) => now.is_none(),
        };
        self.merged = merged;
        self.contents = outcome.contents;
        self.store = outcome.store;
        Ok(!same)
    }
}

struct Run<'a> {
    cancel: &'a CancelToken,
    deadline: Option<Instant>,
    /// Original input dimensions — every attempt's geometry is rescaled
    /// back into this coordinate space (decodes happen on downscales).
    orig: (u32, u32),
    /// The walk's reads and refusals.
    store: ReadStore,
    /// What it reads by the light rings of finder patterns alone, and asks for
    /// nowhere ([`LadderOutcome::add_without_margin`]).
    without_margin: ReadStore,
    /// Grids found but not read (their format information reads), and those
    /// read past the Annex B reserve — the S5 inputs. Corners already
    /// rescaled to original space; capped to bound cost.
    rescue_candidates: Vec<RescueCandidate>,
    /// Attempts made so far: the next attempt's rank.
    attempts: u32,
    /// Re-reads the scan spent.
    rereads: usize,
    /// The contents a margin re-read measured (once each).
    margin_rereads: Vec<(Symbology, ContentKey)>,
    /// The contents a confirmation decode ran for, in walk order.
    confirmations: Vec<(Symbology, Vec<u8>)>,
    /// What is left of [`CONFIRMING_PIXELS`].
    confirming: std::cell::Cell<u64>,
    panics: u8,
    /// The deadline prevented a planned unit of the walk.
    cut: bool,
    /// The walk is in its deep stage ([`Run::decode`]).
    deep: bool,
    /// Whether the scan may look twice at an image ([`StageFormats::looks_twice`]).
    looks_twice: bool,
    /// The image that a second look would be at, of those met so far.
    kept: Option<Kept>,
    /// The first one kept before it, if any, in a scan that takes a last look
    /// ([`StageFormats::looks_past`]).
    last: Option<Vec<Kept>>,
    /// The longest side of the image that a scan without a read looks closer
    /// at, in a scan that plans it ([`StageFormats::looks_closer`]).
    closer: Option<u32>,
    /// The part of the original image its attempts read; `None`: all of it.
    window: Option<Laid>,
    /// The bars of that part, laid on a slant ([`Run::look_along`]).
    #[cfg(feature = "engine-rxing")]
    along: Option<crate::slant::Crossed>,
    /// The walk's working plane, once [`run_seeded`] built it: the image
    /// several attempts hand the engines unchanged ([`Run::engine_pass`]).
    plane: Option<&'a LumaImage>,
    /// The engine passes made over the working plane, one per filter: the
    /// outcome its second lines left ([`Run::hold_to_second_line`]) and how
    /// many reads they refused.
    plane_passes: Vec<(engine::FormatFilter, engine::EngineOutcome, u32)>,
}

#[cfg(test)]
thread_local! {
    /// What the scans of this thread did, in order: each attempt of a stage
    /// and each small copy,
    /// each rescue candidate, each judgment of a detection, each second look.
    pub(crate) static DONE: std::cell::RefCell<Vec<&'static str>> =
        const { std::cell::RefCell::new(Vec::new()) };
    /// Engine passes the walks of this thread ran ([`Run::engine_pass`]) —
    /// the witness that an attempt reused one.
    static ENGINE_PASSES: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    /// Test-only: the engine pass, counted as [`ENGINE_PASSES`] does, that
    /// cancels its scan as it starts.
    static CANCELLED_IN: std::cell::Cell<Option<u32>> = const { std::cell::Cell::new(None) };
    /// Test-only: while set, every attempt runs the engines — the walk a
    /// reusing walk is held to.
    static EVERY_PASS_RUNS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The candidate geometry: its grid's corners with the photometry of its
/// attempt, and the stream with the format read from it.
fn candidate_geometry(candidate: &RescueCandidate) -> Geometry {
    Geometry {
        corners: Some((candidate.corners, candidate.inverted)),
        stream: Some((
            Some(candidate.stream.clone()),
            candidate.version,
            candidate.ec,
            candidate.mask,
        )),
        ec: None,
    }
}

/// A footprint (original space) as the observation of a read at `rank`,
/// measured on a plane whose longest side is `side`: validated in the
/// `orig` image; nothing when it locates nothing.
fn observation(
    footprint: Footprint,
    rank: Rank,
    orig: (u32, u32),
    side: u32,
) -> Option<Observation> {
    let footprint = footprint.validated(orig);
    (footprint.kind != Kind::Unavailable).then_some(Observation {
        footprint,
        rank,
        side,
    })
}

/// The footprint of a candidate's grid (original-space bounds) as the
/// observation of its rescue.
fn candidate_observation(
    candidate: &RescueCandidate,
    rank: Rank,
    orig: (u32, u32),
    side: u32,
) -> Option<Observation> {
    let modules = usize::from(candidate.version) * 4 + 17;
    observation(
        occurrence::grid_footprint(candidate.corners, modules, candidate.pixel),
        rank,
        orig,
        side,
    )
}

impl<'a> Run<'a> {
    fn new(
        cancel: &'a CancelToken,
        deadline: Option<Instant>,
        orig: (u32, u32),
        seed: Seed,
    ) -> Self {
        let rereads = seed.rereads;
        Self {
            cancel,
            deadline,
            orig,
            store: ReadStore::seeded(seed),
            without_margin: ReadStore::default(),
            rescue_candidates: Vec::new(),
            attempts: 0,
            rereads,
            margin_rereads: Vec::new(),
            confirmations: Vec::new(),
            confirming: std::cell::Cell::new(CONFIRMING_PIXELS),
            panics: 0,
            cut: false,
            deep: false,
            looks_twice: false,
            closer: None,
            kept: None,
            last: None,
            window: None,
            #[cfg(feature = "engine-rxing")]
            along: None,
            plane: None,
            plane_passes: Vec::new(),
        }
    }
}

impl Run<'_> {
    fn check_cancel(&self) -> Result<()> {
        if self.cancel.is_cancelled() {
            return Err(ScanError::Cancelled);
        }
        Ok(())
    }

    fn out_of_budget(&self) -> bool {
        self.deadline
            .is_some_and(|deadline| Instant::now() >= deadline)
    }

    /// Whether the deadline still lets one more planned unit run — a stage,
    /// an attempt, a rescue candidate. Once it passed, the unit does not run
    /// and the walk remembers it (`trace.budget_exhausted`).
    fn admit(&mut self) -> bool {
        if self.out_of_budget() {
            self.cut = true;
            return false;
        }
        true
    }

    /// The next attempt's rank.
    fn next_attempt(&mut self) -> u32 {
        let attempt = self.attempts;
        self.attempts = self.attempts.saturating_add(1);
        attempt
    }

    /// Four corners of an attempt image of the size `dims`, in the original one.
    fn placed(&self, corners: [Point; 4], dims: (u32, u32)) -> [Point; 4] {
        let Some(window) = self.window else {
            return rescaled(corners, dims, self.orig);
        };
        rescaled(corners, dims, window.size).map(|p| window.out(p))
    }

    /// Four corners of the original image, in an attempt image of the size
    /// `dims`.
    fn seen(&self, corners: [Point; 4], dims: (u32, u32)) -> [Point; 4] {
        let Some(window) = self.window else {
            return rescaled(corners, self.orig, dims);
        };
        rescaled(corners.map(|p| window.inside(p)), window.size, dims)
    }

    /// The part of the original image that the attempts read.
    fn part(&self) -> (u32, u32) {
        self.window.map_or(self.orig, |window| window.size)
    }

    /// The longest side the whole image has at the scale of an attempt image
    /// of the size `dims`.
    fn side(&self, dims: (u32, u32)) -> u32 {
        let longest = |(w, h): (u32, u32)| w.max(h);
        let own = longest(dims);
        match self.window {
            None => own,
            Some(window) => {
                let whole = u64::from(own) * u64::from(longest(self.orig));
                let side = whole / u64::from(longest(window.size).max(1));
                u32::try_from(side).unwrap_or(u32::MAX)
            }
        }
    }

    /// An engine hit as a read of this walk: original-space place and
    /// geometry, the photometry of its attempt travelling with its
    /// corners, the footprint its reader measured (validated in original
    /// space); and what its re-read needs (attempt space).
    fn read_of(
        &self,
        hit: RawDetection,
        rank: Rank,
        dims: (u32, u32),
        inverts: bool,
    ) -> (Read, Option<LocateHint>) {
        let place = |corners: [Point; 4]| self.placed(corners, dims);
        let stream = match (hit.version, hit.ec, hit.mask) {
            (Some(version), Some(ec), Some(mask)) => Some((hit.masked_stream, version, ec, mask)),
            _ => None,
        };
        let geometry = Geometry {
            corners: hit.corners.map(|corners| (place(corners), inverts)),
            ec: if stream.is_none() { hit.ec } else { None },
            stream,
        };
        let key = ContentKey {
            raw: hit.raw,
            eci: hit.eci,
            fnc1: hit.fnc1,
        };
        let mut read = Read::new(hit.symbology, key, hit.engine, rank).at(hit.location.map(place));
        read.segments = hit.segments;
        read.engine_reading = hit.engine_reading;
        read.parsed = hit.parsed;
        read.margin = hit.margin;
        read.needs_confirmation = hit.needs_confirmation;
        read.linked_composite = hit.linked_composite;
        read.identifier = hit.identifier;
        let side = self.side(dims);
        read.scales = Some((side, side));
        read.geometry = geometry;
        read.matrix_regions
            .extend(hit.matrix_region.map(|region| region.mapped(place)));
        let footprint = hit.footprint.rescaled(dims, self.part());
        read.observations.extend(observation(
            match self.window {
                Some(window) => footprint.mapped(|p| window.out(p)),
                None => footprint,
            },
            rank,
            self.orig,
            side,
        ));
        (read, hit.locate)
    }

    /// The re-read (07-pipeline property 6): each read with a hint is
    /// sampled at its engine's corners in the attempt image, while the scan
    /// has re-reads left — unless a recorded refusal withholds it (it is
    /// withheld anyway) or [`Run::reread_hint`] finds nothing to learn. A
    /// located parse records its word's margin and, for a declarations
    /// re-read, upgrades the read (declarations, segments — never its bytes,
    /// engines or geometry); a declarations re-read that refuses removes it
    /// and records the refusal at its place. A margin re-read changes
    /// nothing else.
    fn reread(
        &mut self,
        img: &LumaImage,
        reads: &mut Vec<(Read, Option<LocateHint>)>,
        refusals: &mut Vec<Refusal>,
    ) {
        let mut i = 0;
        while let Some((read, hint)) = reads.get(i) {
            let Some(hint) = hint
                .as_ref()
                .filter(|_| self.rereads < MAX_REREADS && !self.store.withheld(read))
                .and_then(|hint| self.reread_hint(read, hint, reads))
            else {
                i += 1;
                continue;
            };
            self.rereads += 1;
            if !hint.declarations {
                self.margin_rereads.push((read.symbology, read.key.clone()));
            }
            match engine::reread(img, &hint, &read.key.raw) {
                Located::Parsed {
                    eci,
                    fnc1,
                    segments,
                    margin,
                    ..
                } => {
                    if let Some((read, _)) = reads.get_mut(i) {
                        read.margin = read.margin.best(Margin::Known(margin));
                        if hint.declarations {
                            read.key.eci = EciEvidence::from_marks(eci);
                            read.key.fnc1 = fnc1;
                            read.segments = Segments::Observed(segments);
                            read.parsed = true;
                        }
                    }
                    i += 1;
                }
                Located::Refused { port } if hint.declarations => {
                    let (read, _) = reads.remove(i);
                    refusals.push(Refusal {
                        port: Some(engine::port_key(port)),
                        place: read.location,
                        grid: None,
                    });
                }
                Located::Refused { .. } | Located::Unverified => i += 1,
            }
        }
    }

    /// The re-read a read can still learn from, if any: its declarations
    /// re-read unless a parsed read of the attempt carries the read where it
    /// lies; otherwise — or once such a parse
    /// carries it — the margin re-read of a port read at EC level L or M
    /// ([`LocateHint::for_margin`]), once per content, while no read of that
    /// content — the attempt's or the walk's — has a known margin of zero or
    /// more. The parse that carries the declarations may have corrected its
    /// own word past the Annex B reserve (its sampling of the grid): the
    /// port read's word, sampled at its own corners, can still keep the
    /// content.
    fn reread_hint(
        &self,
        read: &Read,
        hint: &LocateHint,
        reads: &[(Read, Option<LocateHint>)],
    ) -> Option<LocateHint> {
        let content =
            |other: &Read| other.symbology == read.symbology && other.key.agrees(&read.key);
        let hint = if hint.declarations {
            let carried = reads.iter().any(|(other, _)| {
                other.parsed && content(other) && inside(read.location, other.location)
            });
            if !carried {
                return Some(hint.clone());
            }
            hint.for_margin()?
        } else {
            hint.clone()
        };
        let measured = self
            .margin_rereads
            .iter()
            .any(|(symbology, key)| *symbology == read.symbology && key.agrees(&read.key))
            || reads
                .iter()
                .any(|(other, _)| content(other) && other.margin.within_reserve())
            || self.store.has_margin(read);
        (!measured).then_some(hint)
    }

    /// S5 — try the collected rescue candidates when the walk published
    /// nothing (refused and withheld reads do not count); the first success
    /// at each place is collected (identically damaged twins are two).
    fn rescue_stage(&mut self, luma: &LumaImage, stages: &mut Vec<StageTrace>) -> Result<()> {
        if self.rescue_candidates.is_empty() || self.store.found() || !self.admit() {
            return Ok(());
        }
        let started = Instant::now();
        let attempt = self.next_attempt();
        let mut tried = 0u32;
        let mut found = 0u32;
        let mut rescued_at: Vec<[Point; 4]> = Vec::new();
        for (index, candidate) in self.rescue_candidates.clone().into_iter().enumerate() {
            self.check_cancel()?;
            if !self.admit() {
                break;
            }
            if rescued_at
                .iter()
                .any(|&place| same_grid(place, candidate.corners))
            {
                continue; // another orientation or photometry of a rescued grid
            }
            tried += 1;
            #[cfg(test)]
            DONE.with_borrow_mut(|done| done.push("rescue"));
            // Reports retain original-space corners. Rescue samples the
            // capped working plane, including its bounded inverted view.
            let mut sampling = candidate.clone();
            if (luma.width(), luma.height()) != self.orig {
                #[expect(
                    clippy::cast_precision_loss,
                    reason = "dimensions bounded by Limits::max_dimension — exact in f32"
                )]
                let (fx, fy) = (
                    luma.width() as f32 / self.orig.0 as f32,
                    luma.height() as f32 / self.orig.1 as f32,
                );
                for corner in &mut sampling.corners {
                    corner.x *= fx;
                    corner.y *= fy;
                }
            }
            if let Some(rescued) = crate::rescue::attempt(luma, &sampling) {
                found += 1;
                let key = ContentKey {
                    raw: rescued.raw,
                    eci: EciEvidence::from_marks(rescued.eci),
                    fnc1: rescued.fnc1,
                };
                let rank = Rank {
                    attempt,
                    source: source::RESCUE,
                    index: u32::try_from(index).unwrap_or(u32::MAX),
                };
                let mut read = Read::new(Symbology::QrCode, key, EngineKind::Rescue, rank)
                    .at(Some(candidate.corners));
                read.segments = Segments::Observed(rescued.segments);
                read.parsed = true;
                read.margin = Margin::Known(rescued.margin);
                read.geometry = candidate_geometry(&candidate);
                read.observations.extend(candidate_observation(
                    &candidate,
                    rank,
                    self.orig,
                    luma.width().max(luma.height()),
                ));
                self.store.collect(read);
                rescued_at.push(candidate.corners);
            }
        }
        stages.push(StageTrace {
            stage: "rescue".to_owned(),
            transforms_tried: tried,
            ms: started.elapsed().as_secs_f64() * 1_000.0,
            detections_found: found,
        });
        Ok(())
    }

    /// Keep a bounded set of rescue inputs (S5 cost is per-candidate);
    /// dedupe by symbol identity (version/ec/mask, photometry, orientation)
    /// at one place — the same physical symbol surfaces across many
    /// attempts, and an identically damaged twin elsewhere is another input.
    fn collect_rescue(
        &mut self,
        candidates: Vec<RescueCandidate>,
        attempt_dims: (u32, u32),
        inverts: bool,
    ) {
        for mut candidate in candidates {
            if self.rescue_candidates.len() >= MAX_RESCUE_CANDIDATES {
                return;
            }
            if attempt_dims != self.orig {
                candidate.corners = self.placed(candidate.corners, attempt_dims);
                candidate.pixel = rescaled_pixel(candidate.pixel, attempt_dims, self.part());
            }
            if self.rescue_candidates.iter().any(|c| {
                (c.version, c.ec, c.mask, c.inverted, c.transposed)
                    == (
                        candidate.version,
                        candidate.ec,
                        candidate.mask,
                        inverts,
                        candidate.transposed,
                    )
                    && same_grid(c.corners, candidate.corners)
            }) {
                continue;
            }
            candidate.inverted = inverts;
            self.rescue_candidates.push(candidate);
        }
    }

    /// One attempt's engine pass, collected: its refusals recorded, the
    /// re-reads (which record their own), then the reads. Those of codes with no
    /// light margin are kept apart.
    /// Returns the reads the adapters delivered — what the trace counts — without
    /// these.
    fn collect_attempt(
        &mut self,
        img: &LumaImage,
        outcome: engine::EngineOutcome,
        inverts: bool,
    ) -> u32 {
        self.panics = self.panics.saturating_add(outcome.panics);
        self.cut |= outcome.cut;
        let delivered = u32::try_from(outcome.detections.len()).unwrap_or(u32::MAX);
        let dims = (img.width(), img.height());
        let index = self.next_attempt();
        for (i, hit) in outcome.aside.into_iter().enumerate() {
            let rank = Rank {
                attempt: index,
                source: source::QR_GRID,
                index: u32::try_from(i).unwrap_or(u32::MAX),
            };
            let (read, _) = self.read_of(hit, rank, dims, inverts);
            self.without_margin.collect(read);
        }
        let mut reads: Vec<(Read, Option<LocateHint>)> = outcome
            .detections
            .into_iter()
            .enumerate()
            .map(|(i, hit)| {
                let rank = Rank {
                    attempt: index,
                    source: match hit.engine {
                        EngineKind::Rxing => source::RXING,
                        #[expect(deprecated, reason = "one reader, two names")]
                        EngineKind::QrGrid | EngineKind::Rqrr => source::QR_GRID,
                        EngineKind::Rescue => source::RESCUE,
                    },
                    index: u32::try_from(i).unwrap_or(u32::MAX),
                };
                self.read_of(hit, rank, dims, inverts)
            })
            .collect();
        // recorded before the re-reads: a read they withhold is not re-read
        for refusal in outcome.refused {
            let refusal = Refusal {
                place: refusal.place.map(|place| self.placed(place, dims)),
                grid: refusal
                    .grid
                    .map(|grid| grid.mapped(|outer| self.placed(outer, dims))),
                ..refusal
            };
            self.store.refuse(refusal, index);
        }
        let mut refusals = Vec::new();
        self.reread(img, &mut reads, &mut refusals);
        for refusal in refusals {
            self.store.refuse(refusal, index);
        }
        for (read, _) in reads {
            self.store.collect(read);
        }
        self.collect_rescue(outcome.rescue, dims, inverts);
        delivered
    }

    /// The confirmation decodes after an attempt (07-pipeline
    /// § Acceptance): for each (symbology, bytes) of `pending` — reads of a
    /// symbology the readers invent from noise — that no read at an
    /// independent scale confirms yet, one decode of that symbology alone on
    /// `plane` at three quarters of its size, collected as an attempt of its
    /// own (its reads in no stage count). At most one per content and
    /// [`MAX_CONFIRMATIONS`] per walk, whatever the budget left, never after
    /// cancellation. The contents of one symbology in `pending` share theirs:
    /// each would be the same decode of the same plane. Together they read
    /// [`CONFIRMING_PIXELS`] and no more, whatever the clock says: the same
    /// regions on every machine, so the report stays final. The pinned rxing
    /// includes the RSS-14 padding underflow fix, so small `DataBar` images
    /// receive this independent read too.
    fn confirm(&mut self, plane: &LumaImage, pending: Vec<(Symbology, Vec<u8>)>, inverts: bool) {
        let mut decoded = Vec::new();
        for (symbology, raw) in pending {
            if self.cancel.is_cancelled() || self.confirmations.len() >= MAX_CONFIRMATIONS {
                return;
            }
            if self
                .confirmations
                .iter()
                .any(|(own, bytes)| *own == symbology && *bytes == raw)
                || self.store.confirmed(symbology, &raw)
            {
                continue;
            }
            self.confirmations.push((symbology, raw));
            if decoded.contains(&symbology) {
                continue;
            }
            decoded.push(symbology);
            let longest = plane.width().max(plane.height());
            let small = transform::downscale_to(plane, longest * 3 / 4);
            let only = engine::FormatFilter::Only(symbology);
            // no clock (spec/02 § Budget semantics): `CONFIRMING_PIXELS`
            // bounds what the confirmations of a walk read
            let ends = engine::Ends {
                cancelled: &|| self.cancel.is_cancelled(),
                late: &|| true,
                over: &|| false,
                shared: Some(&self.confirming),
            };
            let mut outcome = engine::decode_within(&small, only, ends);
            // not the deadline's doing: `trace.budget_exhausted` stays
            outcome.cut = false;
            let _ = self.hold_to_second_line(&small, &mut outcome);
            let _ = self.collect_attempt(&small, outcome, inverts);
        }
    }

    /// The second line of each read that needs one (07-pipeline
    /// § Acceptance, rule 3): a read of `outcome` that the rule does not
    /// keep ([`engine::scan_line::keeps`]) leaves the outcome before
    /// anything caches, collects or confirms it, and so does one made on a
    /// copy of the working plane whose own light says another number there
    /// ([`engine::scan_line::its_plane_says_another_number`]). Returns how many left:
    /// reads the adapters delivered, which the trace still counts. Decoder
    /// panics caught on the second lines join those of the pass. Once the
    /// walk is cancelled no line is looked for, and a read still held is not
    /// kept.
    fn hold_to_second_line(&self, img: &LumaImage, outcome: &mut engine::EngineOutcome) -> u32 {
        let mut panics = 0u8;
        let delivered = outcome.detections.len();
        let cancelled = || self.cancel.is_cancelled();
        let side = |img: &LumaImage| img.width().max(img.height());
        let own_size = match self.window {
            Some(window) => side(img) >= window.size.0.max(window.size.1),
            None => self.plane.is_none_or(|plane| side(img) >= side(plane)),
        };
        #[cfg(feature = "engine-rxing")]
        let laid = self.along.is_some();
        #[cfg(not(feature = "engine-rxing"))]
        let laid = false;
        outcome.detections.retain(|hit| {
            engine::scan_line::keeps(img, hit, (own_size, laid), &cancelled, &mut panics)
                && !self.plane.is_some_and(|plane| {
                    engine::scan_line::its_plane_says_another_number(plane, img, hit)
                })
        });
        // the readers of EAN and UPC ask for little light around a symbol, and bars
        // that were looked for can have as much in them: what they read is no part
        // of those. An ITF has no check digit and no fixed length: it runs over all
        // of them, and is read at two scales
        #[cfg(feature = "engine-rxing")]
        if let Some(bars) = &self.along {
            outcome.detections.retain_mut(|hit| {
                let is_itf = hit.symbology == Symbology::Itf;
                hit.needs_confirmation |= is_itf;
                match line_of(hit, img.width()) {
                    Some((line, near)) if is_itf => bars.holds(line, near),
                    Some((line, near)) if hit.symbology.is_retail_gtin() => {
                        !bars.run_past(line, near)
                    }
                    _ => !is_itf,
                }
            });
        }
        outcome.panics = outcome.panics.saturating_add(panics);
        u32::try_from(delivered - outcome.detections.len()).unwrap_or(u32::MAX)
    }

    /// The engines' pass over `img` under `filter`, the passes that read
    /// no QR-family symbol left out where nothing but QR-family symbols can
    /// be read ([`Run::nothing_but_qr_codes`], 07-pipeline property 8), as
    /// `narrowed` answers. `qr_grid`'s pass over `img` is part of that question,
    /// so it runs first ([`engine::decode_narrowed`]). The attempts of the
    /// deep stage look for flat codes alone: they undo what a drawing or a
    /// light does to the modules of a code, and one that bends has been
    /// looked for in the attempts before them.
    fn decode(&self, img: &LumaImage, filter: engine::FormatFilter) -> engine::EngineOutcome {
        if self.deep {
            return self.within(|ends| engine::decode_flat(img, filter, ends));
        }
        #[cfg(feature = "engine-rxing")]
        if let Some(narrowed) = narrowed(filter) {
            return self.within(|ends| {
                engine::decode_narrowed(img, filter, ends, |qr_grid| {
                    if self.nothing_but_qr_codes(img, qr_grid) {
                        narrowed
                    } else {
                        Some(engine::RxingPass::Whole(filter))
                    }
                })
            });
        }
        self.within(|ends| engine::decode_within(img, filter, ends))
    }

    /// `pass` under the walk's own ends: its cancellation, its deadline.
    fn within<T>(&self, pass: impl FnOnce(engine::Ends<'_>) -> T) -> T {
        pass(engine::Ends {
            cancelled: &|| self.cancel.is_cancelled(),
            late: &|| self.out_of_budget(),
            over: &|| engine::overdue(self.deadline),
            shared: None,
        })
    }

    /// Whether every pixel of `img` outside the QR-family symbols known in
    /// it has one value. The symbols are those the walk admitted
    /// ([`ReadStore::qr_regions`]) and the grids measured in this pass
    /// (`qr_grid`): read, refused, or located with format information that
    /// reads. Each is grown by one of its modules ([`grown`]). Pixels
    /// of one value hold no transition, so no reader reads a symbol out of
    /// them: whatever another family would read in `img` lies over a
    /// QR-family symbol or within one module of its edge.
    fn nothing_but_qr_codes(&self, img: &LumaImage, qr_grid: &engine::EngineOutcome) -> bool {
        let dims = (img.width(), img.height());
        let admitted = self
            .store
            .qr_regions()
            .into_iter()
            .map(|region| region.mapped(|corners| self.seen(corners, dims)));
        let read = qr_grid
            .detections
            .iter()
            .filter_map(|hit| hit.matrix_region);
        let refused = qr_grid.refused.iter().filter_map(|refusal| {
            refusal.place.map(|corners| engine::MatrixRegion {
                corners,
                grid: refusal.grid,
            })
        });
        let located = qr_grid.rescue.iter().map(located_region);
        let regions: Vec<([Point; 4], f32)> = admitted
            .chain(read)
            .chain(refused)
            .chain(located)
            .map(grown)
            .collect();
        flat_outside(img, &regions)
    }

    /// The engines' pass over one attempt image under `filter`.
    ///
    /// Several attempts of a walk can build the same image: a contrast
    /// stretch leaves a plane that already spans 0 to 255 as it is, a grey
    /// source stored as RGB has three channels equal to its luma, a
    /// two-level plane is its own binarization. The engines read the image
    /// and the filter and nothing else, so the pass over the walk's working
    /// plane is made once per filter: an attempt whose image is that plane,
    /// byte for byte, gets the outcome the first one read. The attempt is
    /// still collected, counted and followed by its confirmation decodes
    /// like any other — only the engines' time is not spent twice. (Where a
    /// reader is not a function of its image — rxing's PDF417 tie-break,
    /// spec/04 § Determinism — the first pass's answer stands for the
    /// plane, and so it does where the QR-family symbols the walk had
    /// admitted by then left out the passes that read no QR-family symbol
    /// ([`Run::decode`]).)
    ///
    /// The second lines of the pass's reads are part of it
    /// ([`Run::hold_to_second_line`]): they are looked for once, before the
    /// outcome is kept for the plane, and the number of reads they refused
    /// comes back beside it, the first time and every time after.
    fn engine_pass(
        &mut self,
        img: &LumaImage,
        filter: engine::FormatFilter,
    ) -> (engine::EngineOutcome, u32) {
        let plain = self.plane.is_some_and(|plane| plane == img);
        #[cfg(test)]
        let plain = plain && !EVERY_PASS_RUNS.with(std::cell::Cell::get);
        if plain
            && let Some((_, outcome, single_line)) =
                self.plane_passes.iter().find(|(own, ..)| *own == filter)
        {
            return (outcome.clone(), *single_line);
        }
        #[cfg(test)]
        {
            ENGINE_PASSES.with(|passes| passes.set(passes.get() + 1));
            if CANCELLED_IN.get() == Some(ENGINE_PASSES.get()) {
                self.cancel.cancel();
            }
        }
        let mut outcome = self.decode(img, filter);
        let single_line = self.hold_to_second_line(img, &mut outcome);
        if plain {
            self.plane_passes
                .push((filter, outcome.clone(), single_line));
        }
        (outcome, single_line)
    }

    /// Keep an image for the second look, if it ranks before the one kept.
    fn keep(&mut self, kept: Kept) {
        if self
            .kept
            .as_ref()
            .is_none_or(|own| kept.rank() > own.rank())
        {
            let before = self.kept.replace(kept);
            if let Some(last) = self.last.as_mut().filter(|last| last.is_empty()) {
                last.extend(before);
            }
        }
    }

    /// The reads of a look at `kept`, collected as those of an attempt past
    /// every other: how many. None when too many of its patterns lie in codes
    /// read since for the look to find one, or when the deadline prevents it.
    #[cfg(feature = "engine-qr-grid")]
    fn look(&mut self, kept: &Kept, what: Look) -> Result<u32> {
        self.check_cancel()?;
        let dims = (kept.image.width(), kept.image.height());
        let places = self.store.qr_places().into_iter();
        let read: Vec<[Point; 4]> = places.map(|at| rescaled(at, self.orig, dims)).collect();
        let least = match what {
            Look::Again => 1,
            Look::Past => 2,
        };
        if !kept.unread.is_outside(&read, least) || !self.admit() {
            return Ok(0);
        }
        #[cfg(test)]
        DONE.with_borrow_mut(|done| {
            done.push(match what {
                Look::Again => "look",
                Look::Past => "past",
            });
        });
        let look = |ends: engine::Ends<'_>| match what {
            Look::Again => engine::look_again(&kept.image, &kept.unread, &read, ends),
            Look::Past => engine::look_past(&kept.image, &kept.unread, &read, ends),
        };
        let outcome = self.within(look);
        self.check_cancel()?;
        Ok(self.collect_attempt(&kept.image, outcome, kept.inverts))
    }

    /// The reads of the look for small and blurred codes at the working plane,
    /// `luma` with a longest side of `side`, collected as those of an attempt
    /// past every other: how many. None when the deadline prevents it, and the
    /// plane is not made then.
    #[cfg(feature = "engine-qr-grid")]
    fn look_closer(&mut self, luma: &LumaImage, side: u32) -> Result<u32> {
        self.check_cancel()?;
        if !self.admit() {
            return Ok(0);
        }
        #[cfg(test)]
        DONE.with_borrow_mut(|done| done.push("closer"));
        let work = transform::downscale_to(luma, side);
        let outcome = self.within(|ends| engine::look_closer(&work, ends));
        self.check_cancel()?;
        Ok(self.collect_attempt(&work, outcome, false))
    }

    /// The outlines of the QR Codes read, on the working plane `plane`, and
    /// whether each has one.
    #[cfg(feature = "engine-rxing")]
    fn qr_places(&self, plane: &LumaImage) -> (Vec<Vec<Point>>, bool) {
        // a Micro QR has one finder pattern: one read by mistake on that of a label
        // would hide the code there
        let (mut read, every) = self.store.places_of(|own| own == Symbology::QrCode);
        for point in read.iter_mut().flatten() {
            *point = rescaled_pixel(*point, self.orig, (plane.width(), plane.height()));
        }
        (read, every)
    }

    /// The reads of the look for the codes `shown` on `plane`, each on a ground of
    /// its own: how many. They are drawn in black on white in one image, those of
    /// a light ink in another ([`crate::ground::page`]), and each image is read
    /// for the QR family as an attempt past every other.
    ///
    /// Like the look around the QR Codes ([`Run::look_around`]) it adds codes
    /// and takes none away.
    #[cfg(feature = "engine-rxing")]
    fn look_at_grounds(
        &mut self,
        plane: &LumaImage,
        shown: &[crate::ground::Shown],
        reads: engine::FormatFilter,
    ) -> Result<u32> {
        let before = self.store.clone();
        let mut stages = Vec::new();
        for is_light in [false, true] {
            let codes = shown.iter().filter(|code| code.is_light() == is_light);
            let codes: Vec<_> = codes.collect();
            let part = crate::ground::around(plane, &codes);
            if part.iter().any(std::ops::Range::is_empty) {
                continue;
            }
            self.window = Some(laid_over(&part, (plane.width(), plane.height()), self.orig));
            #[cfg(test)]
            DONE.with_borrow_mut(|done| done.push("ground"));
            // drawn once the time lets it be read
            let build = || crate::ground::page(plane, &part, &codes);
            let attempt = if is_light {
                Attempt::inverting(build)
            } else {
                Attempt::plain(build)
            };
            if self.stage("direct", vec![attempt], reads, &mut stages)? {
                break;
            }
        }
        // a scan cancelled while the last image was read says so
        self.check_cancel()?;
        if !self.store.publishes_all_of(&before) {
            self.store = before;
            return Ok(0);
        }
        Ok(stages.iter().map(|stage| stage.detections_found).sum())
    }

    /// The reads of the look at the picture itself, `luma`, where the working
    /// plane shows a code too fine for it: how many. Each place is read once, as
    /// an attempt past every other over that part of the picture, for the family
    /// that what shows there belongs to, with the codes already read painted
    /// over. The smallest come first, [`FINER_PIXELS`] in all.
    ///
    /// Like the look around the QR Codes ([`Run::look_around`]) it adds codes
    /// and takes none away.
    #[cfg(feature = "engine-rxing")]
    fn look_finer(&mut self, luma: &LumaImage, finer: &Finer) -> Result<u32> {
        self.check_cancel()?;
        // the question takes a while of its own: none is asked past the deadline
        if !self.admit() {
            return Ok(0);
        }
        let plane = (finer.plane.width(), finer.plane.height());
        let (mut read, every) = self.store.places();
        for place in &mut read {
            for point in place {
                *point = rescaled_pixel(*point, self.orig, plane);
            }
        }
        let left: Vec<Finder> = finer
            .patterns
            .iter()
            .map(|&(Point { x, y }, module)| Finder { x, y, module })
            .collect();
        // the bars of a code read at a place no reader measured would be taken
        // for another's
        let bars = every && finer.others.is_some();
        let before = self.store.clone();
        let mut pixels = FINER_PIXELS;
        let mut stages = Vec::new();
        for place in crate::fine::places(&finer.plane, &read, &left, bars) {
            let filter = if place.bars {
                finer.others
            } else {
                finer.qr_family
            };
            let window = over(&place, plane, self.orig);
            let side = read_side(window.size, plane, self.orig);
            let read = pixels_at(window.size, side);
            let Some((filter, rest)) = filter.zip(pixels.checked_sub(read)) else {
                continue;
            };
            pixels = rest;
            self.window = Some(window);
            #[cfg(test)]
            DONE.with_borrow_mut(|done| done.push("finer"));
            let own = window.of(luma, window.size);
            let known = self.known_places(&own);
            let part = || transform::downscale_to(&exclude_matrix_regions(&own, &known), side);
            if self.stage("direct", vec![Attempt::plain(part)], filter, &mut stages)? {
                break;
            }
        }
        // a scan cancelled while the last part was read says so
        self.check_cancel()?;
        if !self.store.publishes_all_of(&before) {
            self.store = before;
            return Ok(0);
        }
        Ok(stages.iter().map(|stage| stage.detections_found).sum())
    }

    /// Read the places of the working plane `luma` that show bars on a slant
    /// ([`crate::slant`]) in the picture itself, `source`, each laid along its
    /// own bars (07-pipeline property 13), the largest first,
    /// [`SLANTED_PIXELS`] in all.
    ///
    /// Asked by a walk that has read nothing, by one that looks beside what it
    /// read, and by any that read an ITF: a row that leaves its bars by their
    /// side can read a part of it.
    ///
    /// Like the look around the QR Codes ([`Run::look_around`]) it adds codes
    /// and takes none away, but for such a part. A walk that has read nothing goes
    /// on after it as it would have: what it read waits for the end of that walk
    /// ([`ReadStore::set_aside`]).
    #[cfg(feature = "engine-rxing")]
    fn look_along(
        &mut self,
        images: (&LumaImage, &LumaImage),
        reads: &StageFormats,
        config: &ScanConfig,
        stages: &mut Vec<StageTrace>,
    ) -> Result<()> {
        let Some(bars) = reads.bars(config) else {
            return Ok(());
        };
        let itf = self.store.itf_lines();
        let goes_on = !self.store.settled();
        let asks = goes_on || StageFormats::looks_again(config) || !itf.is_empty();
        // the bars of a code read at a place no reader measured would be taken
        // for another's
        let (mut read, every) = self.store.places();
        if !(asks && every) {
            return Ok(());
        }
        self.check_cancel()?;
        read.retain(|line| !itf.contains(line));
        let size = (images.0.width(), images.0.height());
        for point in read.iter_mut().flatten() {
            *point = rescaled_pixel(*point, self.orig, size);
        }
        let places = crate::slant::places(images.0, &read);
        // a walk that has nothing to read here is not cut, however late it is
        if places.is_empty() || !self.admit() {
            return Ok(());
        }
        let (before, first) = (self.store.clone(), self.attempts);
        // its parts are no copy of the plane, and what is read on them is
        // confirmed there
        let whole = self.plane.take();
        let confirmations = std::mem::take(&mut self.confirmations);
        let mut pixels = SLANTED_PIXELS;
        let mut look = Vec::new();
        for place in places {
            // what is left holds the place at its size and at three quarters of it
            let place = Slanted::of(place, images, pixels / 25 * 16);
            // each place has its own confirmations: what it holds bounds them
            self.confirmations.clear();
            if self.read_along(&place, (bars, config.enhance), &mut pixels, &mut look)? {
                break;
            }
        }
        self.along = None;
        self.window = None;
        self.plane = whole;
        self.confirmations = confirmations;
        if !self.store.publishes_all_of(&before) {
            self.store = before;
        } else if goes_on {
            let read = std::mem::replace(&mut self.store, before);
            self.store.set_aside(read, first);
        }
        joined(stages, look);
        Ok(())
    }

    /// Read `place` for the symbologies `formats`, where two of its rows cross the
    /// same bars: as it lies in the picture, at twice that size when its bars
    /// are fine, and, when neither gives anything and the walk plans that stage
    /// (`enhance`), as two transforms of S3 have it. An ITF is read
    /// at two sizes: once more, at a size of its own, when one alone gave it.
    /// Takes what it reads from `pixels`; whether the walk has no time left
    /// ([`Run::stage`]).
    #[cfg(feature = "engine-rxing")]
    #[expect(clippy::cast_precision_loss, reason = "a part of a bounded image")]
    fn read_along(
        &mut self,
        place: &Slanted<'_>,
        (formats, enhance): (engine::FormatFilter, bool),
        pixels: &mut u64,
        stages: &mut Vec<StageTrace>,
    ) -> Result<bool> {
        if place.size.0 < SLANTED_LEAST {
            return Ok(false);
        }
        let Some(bars) = crate::slant::crossed(&place.window, place.of, place.size) else {
            return Ok(false);
        };
        // two modules of the bars, as a part of their place
        let rows = 2.0 * bars.module / place.size.0 as f32;
        let finer = place.scaled(2.0, pixels.saturating_sub(place.pixels()));
        let fine = bars.module < FINE_MODULE && finer.size.0 > place.size.0;
        self.along = Some(bars);
        let first = self.attempts;
        let as_it_is: fn(&LumaImage) -> LumaImage = LumaImage::clone;
        let ways = [
            (true, place, as_it_is),
            (fine, &finer, as_it_is),
            (enhance, place, transform::otsu_threshold),
            (enhance, place, transform::contrast_stretch),
        ];
        for (at, (planned, read, enhanced)) in ways.into_iter().enumerate() {
            if at > 1 && self.store.reads_since(first) {
                break;
            }
            if !planned {
                continue;
            }
            if self.read_laid(read, (rows, enhanced), formats, pixels, stages)? {
                return Ok(true);
            }
            let others: &[f32] = match at {
                // twice the size comes next
                0 if fine => &[],
                1 => &[3.0],
                _ => &[0.75, 2.0],
            };
            for &times in others {
                let again = place.scaled(times, *pixels);
                if !(again.is_another_than(read) && self.store.waits(Symbology::Itf)) {
                    break;
                }
                let only = engine::Formats::of(&[Symbology::Itf]);
                let only = engine::FormatFilter::Laid(only);
                if self.read_laid(&again, (rows, enhanced), only, pixels, stages)? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// Read `place`, each pixel the mean of `rows` of its width along the bars,
    /// then `enhanced`, for `formats`; not at all when it holds more than
    /// `pixels`, from which it is taken. Whether the walk has no time left.
    #[cfg(feature = "engine-rxing")]
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss,
        clippy::cast_sign_loss,
        reason = "a few pixels of a part of a bounded image"
    )]
    fn read_laid(
        &mut self,
        place: &Slanted<'_>,
        (rows, enhanced): (f32, fn(&LumaImage) -> LumaImage),
        formats: engine::FormatFilter,
        pixels: &mut u64,
        stages: &mut Vec<StageTrace>,
    ) -> Result<bool> {
        let Some(rest) = pixels.checked_sub(place.pixels()) else {
            return Ok(false);
        };
        *pixels = rest;
        self.window = Some(place.in_the_picture);
        #[cfg(test)]
        DONE.with_borrow_mut(|done| done.push("along"));
        let rows = (rows * place.size.0 as f32) as u32;
        let laid = || enhanced(&place.window.along_the_bars(place.of, place.size, rows));
        self.stage("direct", vec![Attempt::plain(laid)], formats, stages)
    }

    /// Such a look is planned with every reader only.
    #[cfg(not(feature = "engine-rxing"))]
    fn look_finer(&mut self, _: &LumaImage, _: &Finer) -> Result<u32> {
        self.check_cancel().map(|()| 0)
    }

    /// Without the scanner's own reader there is no such look.
    #[cfg(not(feature = "engine-qr-grid"))]
    fn look_closer(&mut self, _: &LumaImage, _: u32) -> Result<u32> {
        self.check_cancel().map(|()| 0)
    }

    /// Without the scanner's own reader no pass leaves a pattern.
    #[cfg(not(feature = "engine-qr-grid"))]
    fn look(&mut self, _: &Kept, _: Look) -> Result<u32> {
        self.check_cancel().map(|()| 0)
    }

    /// Run one stage as a fixed sequence of lazily-built attempts, each
    /// collected ([`Run::collect_attempt`]) and followed by its confirmation
    /// decodes ([`Run::confirm`]). Returns `Ok(true)` when the ladder should
    /// stop (budget mid-stage: an attempt did not run).
    fn stage(
        &mut self,
        name: &str,
        attempts: Vec<Attempt<'_>>,
        filter: engine::FormatFilter,
        stages: &mut Vec<StageTrace>,
    ) -> Result<bool> {
        let started = Instant::now();
        let mut tried = 0u32;
        let mut found_total = 0u32;
        let mut stop = false;
        for attempt in attempts {
            self.check_cancel()?;
            if !self.admit() {
                stop = true;
                break;
            }
            #[cfg(test)]
            DONE.with_borrow_mut(|done| done.push("attempt"));
            let img = (attempt.build)();
            let (mut outcome, single_line) = self.engine_pass(&img, filter);
            let unread = outcome.unread.take();
            let pending: Vec<(Symbology, Vec<u8>)> = outcome
                .detections
                .iter()
                // an ITF waits for another scale of its place ([`Run::read_along`])
                .filter(|hit| hit.needs_confirmation && hit.symbology != Symbology::Itf)
                .map(|hit| (hit.symbology, hit.raw.clone()))
                .collect();
            // the trace counts the reads the adapters delivered, those a
            // second line refused included
            found_total = found_total
                .saturating_add(self.collect_attempt(&img, outcome, attempt.inverts))
                .saturating_add(single_line);
            tried += 1;
            self.confirm(&img, pending, attempt.inverts);
            if let Some(unread) = unread.filter(|_| self.looks_twice) {
                self.keep(Kept {
                    image: img,
                    unread,
                    inverts: attempt.inverts,
                    stage: stages.len(),
                });
            }
        }
        stages.push(StageTrace {
            stage: name.to_owned(),
            transforms_tried: tried,
            ms: started.elapsed().as_secs_f64() * 1_000.0,
            detections_found: found_total,
        });
        Ok(stop)
    }

    /// The measured places of the QR Codes the walk has read, on the plane
    /// `work`.
    fn known_places(&self, work: &LumaImage) -> Vec<[Point; 4]> {
        let size = (work.width(), work.height());
        self.store
            .qr_regions()
            .iter()
            .map(|region| self.seen(region.corners, size))
            .collect()
    }

    /// Read the working plane once more for the QR family (`qr_family`;
    /// `None` where the walk plans no such pass), around the codes the walk
    /// has read, `least` of them or more: each is painted over, as in the
    /// completion of the other families. The last transform of the direct
    /// stage (07-pipeline property 2), not run where the page holds nothing
    /// but those codes.
    ///
    /// It adds codes, and copies of a code already read. It takes none away:
    /// a code the walk read at a smaller size without measuring its place is
    /// not painted over, and this pass can read it again with a margin the
    /// acceptance refuses. The reads are then what they were before it.
    fn look_around(
        &mut self,
        luma: &LumaImage,
        qr_family: Option<engine::FormatFilter>,
        least: usize,
        stages: &mut Vec<StageTrace>,
    ) -> Result<()> {
        let Some(qr_family) = qr_family else {
            return Ok(());
        };
        let known = self.known_places(luma);
        // a code read at a place no reader measured is one too
        let codes = known.len().max(usize::from(self.store.reads_a_qr_code()));
        if codes < least || self.nothing_but_qr_codes(luma, &engine::EngineOutcome::default()) {
            return Ok(());
        }
        let before = self.store.clone();
        let candidates = self.rescue_candidates.len();
        let kept = self.kept.take();
        let mut look = Vec::new();
        self.stage(
            "direct",
            vec![Attempt::plain(|| exclude_matrix_regions(luma, &known))],
            qr_family,
            &mut look,
        )?;
        // what S5 reads stays the walk's own
        self.rescue_candidates.truncate(candidates);
        if !self.store.publishes_all_of(&before) {
            self.store = before;
        }
        joined(stages, look);
        let around = std::mem::replace(&mut self.kept, kept);
        if let Some(around) = around {
            self.keep(Kept {
                stage: stages.len() - 1,
                ..around
            });
        }
        Ok(())
    }

    /// Read the working plane at its size after a pyramid that read codes and
    /// no QR Code among them, where the plane shows, beside them, the finder
    /// patterns of a QR Code or the bars of a linear one, too fine for the
    /// copy that read the others ([`crate::beside`]). One of them is enough to
    /// read the plane for everything: what shows does not tell what else
    /// stands there. A page that shows neither ends on the copy, as it did.
    ///
    /// Like the look around the QR Codes ([`Run::look_around`]) it adds codes
    /// and takes none away, and what the rescue reads stays the walk's own.
    #[cfg(feature = "engine-rxing")]
    fn read_beside(
        &mut self,
        luma: &LumaImage,
        reads: &StageFormats,
        config: &ScanConfig,
        stages: &mut Vec<StageTrace>,
    ) -> Result<()> {
        // the question takes a while of its own: none is asked past the deadline
        if !StageFormats::looks_again(config)
            || self.store.reads_a_qr_code()
            || self.out_of_budget()
        {
            return Ok(());
        }
        let (mut places, every) = self.store.places();
        let size = (luma.width(), luma.height());
        #[expect(
            clippy::cast_precision_loss,
            reason = "dimensions bounded by Limits::max_dimension — exact in f32"
        )]
        let (across, down, copies) = (
            size.0 as f32 / self.orig.0 as f32,
            size.1 as f32 / self.orig.1 as f32,
            size.0.max(size.1) as f32 / config.pyramid_side as f32,
        );
        for point in places.iter_mut().flatten() {
            point.x *= across;
            point.y *= down;
        }
        // the bars of a code read at a place no reader measured would be
        // taken for another's; a retail mode may have had them read already
        let bars = every && stages.iter().all(|stage| stage.stage != "direct");
        let shows = reads.qr_family.is_some()
            && crate::beside::shows_a_qr_code(luma, &places, copies)
            || bars && reads.non_qr.is_some() && crate::beside::shows_bars(luma, &places, copies);
        if !shows {
            return Ok(());
        }
        let before = self.store.clone();
        let candidates = self.rescue_candidates.len();
        let full = vec![Attempt::plain(|| luma.clone())];
        self.stage("direct", full, reads.every, stages)?;
        self.rescue_candidates.truncate(candidates);
        if !self.store.publishes_all_of(&before) {
            self.store = before;
        }
        Ok(())
    }

    /// Read the small copy of `work`, [`SMALL_SIDE`] pixels at most, for the
    /// QR family (`qr_family`) and nothing else: averaged down that far, the
    /// texture drawn into the modules of an artistic code is gone and the
    /// modules stay. No linear reader sees it: a number that only the smaller
    /// size gives is too often wrong.
    ///
    /// The last read of a walk that published no matrix code
    /// ([`Run::finish`]). Its reads are taken in like those of any attempt
    /// (refused, re-read and reconciled the same way), with their margins
    /// measured on the copy whatever a stage measured of the same content: a
    /// stage that read it past the reserve does not decide for the copy. What
    /// the walk would publish with them comes back, `None` where they add no
    /// QR-family symbol, and the walk's own reads and re-reads stay as they
    /// were for a walk over the opposite background.
    ///
    /// It reads [`SMALL_PIXELS`] at most, whatever the deadline: counted and
    /// not timed, it is no planned unit the deadline could cut.
    fn small_copy(
        &mut self,
        work: &LumaImage,
        qr_family: engine::FormatFilter,
        luma: &LumaImage,
        stages: &mut Vec<StageTrace>,
    ) -> Result<Option<(Published, ReadStore)>> {
        self.check_cancel()?;
        #[cfg(test)]
        DONE.with_borrow_mut(|done| done.push("attempt"));
        let started = Instant::now();
        let img = transform::downscale_to(work, SMALL_SIDE);
        let pixels = std::cell::Cell::new(SMALL_PIXELS);
        let ends = engine::Ends {
            cancelled: &|| self.cancel.is_cancelled(),
            late: &|| self.out_of_budget(),
            over: &|| false,
            shared: Some(&pixels),
        };
        let mut outcome = engine::decode_within(&img, qr_family, ends);
        self.check_cancel()?;
        // the count ended the pass, not the deadline: `trace.budget_exhausted`
        // says nothing of it
        outcome.cut = false;
        let (store, rereads) = (self.store.clone(), self.rereads);
        let measured = std::mem::take(&mut self.margin_rereads);
        let found = self.collect_attempt(&img, outcome, false);
        let all = (found > 0).then(|| self.published(luma)).transpose()?;
        let read = std::mem::replace(&mut self.store, store);
        (self.rereads, self.margin_rereads) = (rereads, measured);
        stages.push(StageTrace {
            stage: "small".to_owned(),
            transforms_tried: 1,
            ms: started.elapsed().as_secs_f64() * 1_000.0,
            detections_found: found,
        });
        Ok(all
            .filter(|all| all.reads(Symbology::is_qr_family))
            .map(|all| (all, read)))
    }
}

/// Count the passes of a look, `look`, with the direct stage of the walk, the
/// last of `stages`, or as one stage of their own where it had none.
fn joined(stages: &mut Vec<StageTrace>, look: Vec<StageTrace>) {
    let mut look = look.into_iter();
    if stages.last().is_none_or(|last| last.stage != "direct") {
        stages.extend(look.next());
    }
    let Some(direct) = stages.last_mut() else {
        return;
    };
    for pass in look {
        direct.transforms_tried += pass.transforms_tried;
        direct.ms += pass.ms;
        direct.detections_found = direct
            .detections_found
            .saturating_add(pass.detections_found);
    }
}

/// One lazily-built decode attempt: the transform closure plus whether its
/// chain photometrically INVERTS the symbol. The flag travels with adopted
/// geometry — structural/ISO sampling on the ORIGINAL luma must flip its
/// dark-test for grids that were measured on an inverted attempt (otherwise
/// a clean light-on-dark symbol reads finder integrity ≈ 0.33 and earns
/// bogus caps + hints — the review-found polarity lie).
struct Attempt<'a> {
    inverts: bool,
    build: Box<dyn Fn() -> LumaImage + 'a>,
}

impl<'a> Attempt<'a> {
    /// A polarity-preserving attempt (the common case).
    fn plain(build: impl Fn() -> LumaImage + 'a) -> Self {
        Self {
            inverts: false,
            build: Box::new(build),
        }
    }

    /// An attempt whose chain flips dark/light.
    fn inverting(build: impl Fn() -> LumaImage + 'a) -> Self {
        Self {
            inverts: true,
            build: Box::new(build),
        }
    }
}

/// The fixed transforms of S3 over the working plane `luma` of `planes`, no side
/// longer than `cap`.
fn enhance_attempts<'a>(
    planes: &'a SourcePlanes,
    luma: &'a LumaImage,
    cap: u32,
) -> Vec<Attempt<'a>> {
    let mut attempts = vec![
        Attempt::plain(|| transform::otsu_threshold(luma)),
        Attempt::inverting(|| transform::invert(luma)),
        Attempt::plain(|| transform::contrast_stretch(luma)),
    ];
    if planes.has_color() {
        for channel in [Channel::R, Channel::G, Channel::B] {
            // LAZY: channel extraction walks the full-res RGB buffer
            // — built only when this attempt actually runs, so the
            // cost lands AFTER the per-attempt budget check
            attempts.push(Attempt::plain(move || {
                let plane = planes.channel(channel).unwrap_or_else(|| luma.clone());
                transform::downscale_to(&plane, cap)
            }));
        }
    }
    attempts
}

/// S4 attempt list: the deep rungs (boosts + morphological closes), then
/// the size × contrast × binarization grid in fixed declared order (grid
/// combos duplicating S3 are skipped).
fn deep_attempts(luma: &LumaImage, longest: u32) -> Vec<Attempt<'_>> {
    type Op = fn(&LumaImage) -> LumaImage;
    let mut attempts: Vec<Attempt<'_>> = Vec::new();
    for rung in DEEP_RUNGS {
        // no deep rung flips polarity (boosts/morph-closes preserve it)
        attempts.push(Attempt::plain(move || rung.apply(luma)));
    }
    for size in [Some(512u32), Some(800), None] {
        if let Some(side) = size
            && side >= longest
        {
            continue;
        }
        for stretch in [false, true] {
            if size.is_none() && !stretch {
                continue; // duplicates S3 otsu/invert at full res
            }
            for (op, inverts) in [
                (transform::otsu_threshold as Op, false),
                (transform::invert as Op, true),
            ] {
                let build = move || {
                    let scaled = match size {
                        Some(side) => transform::downscale_to(luma, side),
                        None => luma.clone(),
                    };
                    let based = if stretch {
                        transform::contrast_stretch(&scaled)
                    } else {
                        scaled
                    };
                    op(&based)
                };
                attempts.push(Attempt {
                    inverts,
                    build: Box::new(build),
                });
            }
        }
    }
    attempts
}

/// The part of an image of the size `orig` that the place `at` of its working
/// plane, of the size `plane`, covers.
#[cfg(feature = "engine-rxing")]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    reason = "places inside an image whose sides Limits::max_dimension bounds"
)]
fn over(at: &crate::fine::Place, plane: (u32, u32), orig: (u32, u32)) -> Laid {
    let span = |low: f32, high: f32, own: u32, whole: u32| {
        let times = whole as f32 / own as f32;
        let from = ((low * times) as u32).min(whole - 1);
        let to = ((high * times).ceil() as u32).clamp(from + 1, whole);
        (from, to - from)
    };
    let (x, width) = span(at.low.x, at.high.x, plane.0, orig.0);
    let (y, height) = span(at.low.y, at.high.y, plane.1, orig.1);
    Laid {
        from: Point {
            x: x as f32,
            y: y as f32,
        },
        along: Point { x: 1.0, y: 0.0 },
        size: (width, height),
    }
}

/// The part of an image of the size `orig` that these columns and rows of its
/// working plane, of the size `plane`, cover.
#[cfg(feature = "engine-rxing")]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    reason = "a part of an image whose sides Limits::max_dimension bounds"
)]
fn laid_over(
    [columns, rows]: &[std::ops::Range<u32>; 2],
    plane: (u32, u32),
    orig: (u32, u32),
) -> Laid {
    let (across, down) = (
        orig.0 as f32 / plane.0 as f32,
        orig.1 as f32 / plane.1 as f32,
    );
    let length = |own: &std::ops::Range<u32>, times: f32| {
        (((own.end - own.start) as f32 * times).round() as u32).max(1)
    };
    Laid {
        from: Point {
            x: columns.start as f32 * across,
            y: rows.start as f32 * down,
        },
        along: Point { x: 1.0, y: 0.0 },
        size: (length(columns, across), length(rows, down)),
    }
}

/// The longest side at which a part of the size `own` of an image of the size
/// `orig` is read: its own, or what it has in the image [`FINER`] times the
/// working plane, of the size `plane`.
#[cfg(feature = "engine-rxing")]
#[expect(
    clippy::cast_possible_truncation,
    reason = "no longer than the side it is part of"
)]
fn read_side(own: (u32, u32), plane: (u32, u32), orig: (u32, u32)) -> u32 {
    let own = own.0.max(own.1);
    let most = u64::from(plane.0.max(plane.1)) * u64::from(FINER);
    let side = u64::from(own) * most / u64::from(orig.0.max(orig.1));
    own.min(side.max(1) as u32)
}

/// The line of `hit`, read along the rows of an image `width` wide: where it starts
/// and ends, from left to right and as parts of that width, and the width of one of
/// its digits. A part of an ITF lacks two digits at least.
#[cfg(feature = "engine-rxing")]
#[expect(clippy::cast_precision_loss, reason = "a width and a count of digits")]
fn line_of(hit: &engine::RawDetection, width: u32) -> Option<([f32; 2], f32)> {
    let [from, to, ..] = hit.footprint.points.as_slice() else {
        return None;
    };
    let (from, to) = (from.x.min(to.x), from.x.max(to.x));
    let line = [from, to].map(|x| x / width as f32);
    Some((line, (line[1] - line[0]) / hit.raw.len().max(1) as f32))
}

/// A place of the working plane that shows bars on a slant, as it is read.
#[cfg(feature = "engine-rxing")]
#[derive(Clone, Copy)]
struct Slanted<'p> {
    /// What its pixels come from: the picture, or the working plane when it is
    /// read no larger than there.
    of: &'p LumaImage,
    /// The place in that image, and in the picture.
    window: Laid,
    in_the_picture: Laid,
    /// The size it is read at.
    size: (u32, u32),
}

#[cfg(feature = "engine-rxing")]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    reason = "a part of an image whose sides Limits::max_dimension bounds"
)]
impl<'p> Slanted<'p> {
    /// The place `at` of the working plane `luma` of `source`, read as large as
    /// in the picture, [`FINER`] times the plane at most, and in no more than
    /// `pixels`.
    fn of(at: Laid, (luma, source): (&'p LumaImage, &'p LumaImage), pixels: u64) -> Self {
        let side = |img: &LumaImage| img.width().max(img.height()) as f32;
        let larger = side(source) / side(luma);
        let own = u64::from(at.size.0) * u64::from(at.size.1);
        let most = (pixels as f64 / own as f64).sqrt() as f32;
        let times = larger.min(FINER as f32).min(most);
        let scaled = |times: f32| {
            let part = |own: u32| ((own as f32 * times) as u32).max(1);
            Laid {
                from: Point {
                    x: at.from.x * times,
                    y: at.from.y * times,
                },
                along: at.along,
                size: (part(at.size.0), part(at.size.1)),
            }
        };
        let in_the_picture = scaled(larger);
        let (of, window) = if times > 1.0 {
            (source, in_the_picture)
        } else {
            (luma, at)
        };
        Self {
            of,
            window,
            in_the_picture,
            size: scaled(times).size,
        }
    }

    /// The same at `times` the size, in no more than `pixels`.
    fn scaled(&self, times: f32, pixels: u64) -> Self {
        let most = (pixels as f64 / self.pixels() as f64).sqrt() as f32;
        let part = |own: u32| ((own as f32 * most.min(times)) as u32).max(1);
        Self {
            size: (part(self.size.0), part(self.size.1)),
            ..*self
        }
    }

    /// Whether it is read at another size than `read`: a quarter more on a side
    /// at least, or as much less (07-pipeline § Acceptance, rule 2).
    fn is_another_than(&self, read: &Self) -> bool {
        let (own, other) = (u64::from(self.size.0), u64::from(read.size.0));
        own.min(other) * 5 <= own.max(other) * 4
    }

    /// The pixels it is read in.
    fn pixels(&self) -> u64 {
        u64::from(self.size.0) * u64::from(self.size.1)
    }
}

/// The pixels of a part of the size `own` read at the longest side `side`.
#[cfg(feature = "engine-rxing")]
fn pixels_at(own: (u32, u32), side: u32) -> u64 {
    let longest = u64::from(own.0.max(own.1));
    let at = |length: u32| u64::from(length) * u64::from(side) / longest;
    at(own.0) * at(own.1)
}

/// Whether two grids (original-space corners) are one symbol: the centre
/// of either inside the other's box.
fn same_grid(a: [Point; 4], b: [Point; 4]) -> bool {
    inside(Some(a), Some(b)) || inside(Some(b), Some(a))
}

/// Four corners from one image's coordinate space to another's.
fn rescaled(corners: [Point; 4], from: (u32, u32), to: (u32, u32)) -> [Point; 4] {
    if from == to {
        return corners;
    }
    corners.map(|p| rescaled_pixel(p, from, to))
}

/// A point, or a pixel's extent, from one image's coordinate space to
/// another's.
#[expect(
    clippy::cast_precision_loss,
    reason = "dimensions bounded by Limits::max_dimension — exact in f32"
)]
fn rescaled_pixel(p: Point, from: (u32, u32), to: (u32, u32)) -> Point {
    if from == to {
        return p;
    }
    Point {
        x: p.x * (to.0 as f32 / from.0 as f32),
        y: p.y * (to.1 as f32 / from.1 as f32),
    }
}

/// What is left out of an rxing pass under `filter` where nothing but
/// QR-family symbols can be read ([`Run::decode`]), if anything: the whole
/// pass (`Some(None)`) when `filter` reads no QR-family symbology; the
/// `DataBar` Expanded reader's own pass over the image when `filter` reads
/// that symbology and the QR family (that pass reads `DataBar` Expanded
/// alone); `None` otherwise. What stays is the pass under `filter`, so
/// every QR-family read stays. Single-symbology passes never come here.
#[cfg(feature = "engine-rxing")]
#[expect(clippy::option_option, reason = "as is (None), no rxing (Some(None))")]
fn narrowed(filter: engine::FormatFilter) -> Option<Option<engine::RxingPass>> {
    use engine::FormatFilter as F;
    match filter {
        F::All => Some(Some(engine::RxingPass::WithoutExpanded(filter))),
        F::NonQr | F::Laid(_) => Some(None),
        F::Set(set) if set.qr_family().is_empty() && !set.non_qr().is_empty() => Some(None),
        F::Set(set) if !set.qr_family().is_empty() && set.contains(Symbology::DataBarExpanded) => {
            Some(Some(engine::RxingPass::WithoutExpanded(filter)))
        }
        F::QrFamily | F::Only(_) | F::Set(_) => None,
    }
}

/// The most modules along a side of a QR-family symbol: a version 40 QR
/// Code's 177 (an rMQR has at most 139 along its long side, a Micro QR 17).
const MOST_MODULES: u16 = 177;

/// The QR-family symbol measured at `region` and how far past it one of
/// its modules reaches: its grid's outer corners and their mean side over
/// its modules, or, where no reader measured a grid, the region's corners
/// and their mean side over [`MOST_MODULES`] — never more than one of its
/// mean modules, whatever the symbol (under perspective, a module along the
/// far edge is smaller than the mean).
fn grown(region: engine::MatrixRegion) -> ([Point; 4], f32) {
    let (corners, modules) = region.grid.map_or((region.corners, MOST_MODULES), |grid| {
        (grid.outer, grid.modules)
    });
    (corners, mean_side(corners) / f32::from(modules))
}

/// The grid `qr_grid` located at `candidate` by format information that reads:
/// its corners, and its 17 + 4 × version modules along a side.
fn located_region(candidate: &crate::rescue::RescueCandidate) -> engine::MatrixRegion {
    let modules = 17 + 4 * usize::from(candidate.version);
    engine::MatrixRegion {
        corners: candidate.corners,
        grid: engine::Grid::of_bounds(candidate.corners, modules, candidate.pixel),
    }
}

/// The mean length of the four sides of `quad`.
pub(crate) fn mean_side(quad: [Point; 4]) -> f32 {
    (0..4)
        .map(|i| {
            let (a, b) = (quad[i], quad[(i + 1) % 4]);
            (b.x - a.x).hypot(b.y - a.y)
        })
        .sum::<f32>()
        / 4.0
}

/// Whether every pixel of `img` whose centre lies outside each of `regions`
/// has one value — true when none does. A region is a convex quad grown
/// outward by its distance: a centre is inside when it is no farther than
/// that outside each of the quad's four sides. A region that is no convex
/// quad of finite points, or whose distance is not finite, holds no pixel.
fn flat_outside(img: &LumaImage, regions: &[([Point; 4], f32)]) -> bool {
    let width = img.width() as usize;
    let sides: Vec<[[f32; 3]; 4]> = regions
        .iter()
        .filter_map(|&(quad, grown)| half_planes(quad, grown))
        .collect();
    let mut value = None;
    let mut spans = Vec::new();
    for (y, row) in img.data().chunks_exact(width.max(1)).enumerate() {
        #[expect(
            clippy::cast_precision_loss,
            reason = "a row of the validated, engine-capped image: exact in f32"
        )]
        let centre = y as f32 + 0.5;
        spans.clear();
        spans.extend(sides.iter().map(|planes| row_span(planes, centre, width)));
        spans.push((width, width));
        spans.sort_unstable();
        let mut x = 0;
        for &(start, end) in &spans {
            if start > x {
                let outside = &row[x..start];
                let one = *value.get_or_insert(outside[0]);
                if outside.iter().any(|&pixel| pixel != one) {
                    return false;
                }
            }
            x = x.max(end);
        }
    }
    true
}

/// The four sides of a convex quad grown by `grown`, each as `[a, b, c]`: a
/// point (x, y) is inside when `a·x + b·y + c ≥ 0` for each. `None` for a
/// quad that is not convex, a point or a distance that is not finite.
fn half_planes(quad: [Point; 4], grown: f32) -> Option<[[f32; 3]; 4]> {
    if !grown.is_finite() {
        return None;
    }
    let turns: [f32; 4] = std::array::from_fn(|i| {
        let (a, b, c) = (quad[i], quad[(i + 1) % 4], quad[(i + 2) % 4]);
        (b.x - a.x) * (c.y - b.y) - (b.y - a.y) * (c.x - b.x)
    });
    let sign = if turns.iter().all(|v| v.is_finite() && *v > 0.0) {
        1.0
    } else if turns.iter().all(|v| v.is_finite() && *v < 0.0) {
        -1.0
    } else {
        return None;
    };
    // no corner is infinite or NaN (its turns would be too), no side a point (two would be 0)
    let mut planes = [[0.0; 3]; 4];
    for (i, plane) in planes.iter_mut().enumerate() {
        let (a, b) = (quad[i], quad[(i + 1) % 4]);
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let length = dx.hypot(dy);
        // the signed distance of (x, y) to the side, positive inward:
        // sign · (dx · (y - a.y) - dy · (x - a.x)) / length
        let (along_x, along_y) = (-sign * dy / length, sign * dx / length);
        *plane = [along_x, along_y, grown - along_x * a.x - along_y * a.y];
    }
    Some(planes)
}

/// The pixels of the row at `centre` whose centres are inside `planes`
/// ([`half_planes`]), as `start..end` within `0..width`, empty when none is.
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a column of the validated, engine-capped image, clamped to it"
)]
fn row_span(planes: &[[f32; 3]; 4], centre: f32, width: usize) -> (usize, usize) {
    let (mut low, mut high) = (f32::NEG_INFINITY, f32::INFINITY);
    for &[a, b, c] in planes {
        // a · x + rest ≥ 0. A side along the row has a = ±0: the bound is
        // then -∞ or +∞ (the whole row or none of it), or NaN on the
        // boundary itself, which max and min pass over (the row is inside)
        let rest = b * centre + c;
        if a.is_sign_positive() {
            low = low.max(-rest / a);
        } else {
            high = high.min(-rest / a);
        }
    }
    // a pixel x is inside when low ≤ x + 0.5 ≤ high
    let start = (low - 0.5).ceil().clamp(0.0, width as f32) as usize;
    let end = ((high - 0.5).floor() + 1.0).clamp(0.0, width as f32) as usize;
    (start, end.max(start))
}

/// The passes around the codes a walk has read search outside those symbols.
/// Preserve every pixel outside the actual convex footprint: its bounding
/// rectangle could also contain a genuine adjacent barcode. This plane is
/// never used to measure or score the original symbols.
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "finite pixel bounds clamped to the validated, engine-capped image"
)]
fn exclude_matrix_regions(img: &LumaImage, regions: &[[Point; 4]]) -> LumaImage {
    let mut data = img.data().to_vec();
    for region in regions {
        if !region.iter().all(|p| p.x.is_finite() && p.y.is_finite()) {
            continue;
        }
        let turns: [f32; 4] = std::array::from_fn(|i| {
            let (a, b, c) = (region[i], region[(i + 1) % 4], region[(i + 2) % 4]);
            (b.x - a.x) * (c.y - b.y) - (b.y - a.y) * (c.x - b.x)
        });
        if !turns.iter().all(|v| v.is_finite() && *v > 0.0)
            && !turns.iter().all(|v| v.is_finite() && *v < 0.0)
        {
            continue;
        }
        let bounds = |axis: fn(&Point) -> f32, limit: u32| {
            let lo = region.iter().map(axis).fold(f32::INFINITY, f32::min);
            let hi = region.iter().map(axis).fold(f32::NEG_INFINITY, f32::max);
            (
                lo.floor().clamp(0.0, limit as f32) as u32,
                hi.ceil().clamp(0.0, limit as f32) as u32,
            )
        };
        let (left, right) = bounds(|p| p.x, img.width());
        let (top, bottom) = bounds(|p| p.y, img.height());
        for y in top..bottom {
            for x in left..right {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let sides: [f32; 4] = std::array::from_fn(|i| {
                    let (a, b) = (region[i], region[(i + 1) % 4]);
                    (b.x - a.x) * (py - a.y) - (b.y - a.y) * (px - a.x)
                });
                if sides.iter().all(|v| *v >= 0.0) || sides.iter().all(|v| *v <= 0.0) {
                    data[(y * img.width() + x) as usize] = 255;
                }
            }
        }
    }
    LumaImage::new(data, img.width(), img.height())
}

/// Execute the ladder over normalized planes. `deadline` is the WHOLE-scan
/// wall-clock bound, shared with the scoring stage (computed by the caller).
pub(crate) fn run(
    planes: &SourcePlanes,
    config: &ScanConfig,
    cancel: &CancelToken,
    deadline: Option<Instant>,
) -> Result<LadderOutcome> {
    run_seeded(planes, config, cancel, deadline, Seed::default())
}

/// The symbologies the look along bars on a slant is read for.
#[cfg(feature = "engine-rxing")]
const SLANTED: [Symbology; 10] = [
    Symbology::Ean13,
    Symbology::Ean8,
    Symbology::UpcA,
    Symbology::UpcE,
    Symbology::Code128,
    Symbology::Code39,
    Symbology::Code93,
    Symbology::Codabar,
    Symbology::Itf,
    Symbology::Telepen,
];

/// What each stage of a walk reads: everything, or the listed symbologies
/// and their part inside or outside the QR family (`None`: the stage has
/// nothing to read and is not planned).
struct StageFormats {
    /// The symbologies [`ScanConfig::formats`] lists; `None`: unrestricted.
    listed: Option<engine::Formats>,
    /// The stages that read every family.
    every: engine::FormatFilter,
    /// The QR-calibrated recovery stage.
    qr_family: Option<engine::FormatFilter>,
    /// The native-resolution completion after a pyramid read.
    #[cfg(feature = "engine-rxing")]
    non_qr: Option<engine::FormatFilter>,
}

impl StageFormats {
    fn of(config: &ScanConfig) -> Self {
        let listed = (!config.formats.is_empty()).then(|| engine::Formats::of(&config.formats));
        Self {
            listed,
            every: listed.map_or(engine::FormatFilter::All, engine::FormatFilter::Set),
            qr_family: match listed {
                None => Some(engine::FormatFilter::QrFamily),
                Some(set) => (!set.qr_family().is_empty())
                    .then(|| engine::FormatFilter::Set(set.qr_family())),
            },
            #[cfg(feature = "engine-rxing")]
            non_qr: match listed {
                None => Some(engine::FormatFilter::NonQr),
                Some(set) => {
                    (!set.non_qr().is_empty()).then(|| engine::FormatFilter::Set(set.non_qr()))
                }
            },
        }
    }

    /// Whether a walk looks for more codes near those it has read: around the
    /// QR Codes ([`Run::look_around`]) and beside the others
    /// (`Run::read_beside`). It belongs to the direct stage of a walk that
    /// goes on past it. A camera's walk (`frame`) ends there: its next
    /// picture is the second look, and a person waits for each one.
    fn looks_again(config: &ScanConfig) -> bool {
        config.direct && (config.enhance || config.deep)
    }

    /// What the look around the codes already read ([`Run::look_around`]) is
    /// read for.
    fn look_around(&self, config: &ScanConfig) -> Option<engine::FormatFilter> {
        self.qr_family.filter(|_| Self::looks_again(config))
    }

    /// What the look along bars on a slant ([`Run::look_along`]) is read for: the
    /// symbologies whose bars a second line of the same image confirms.
    #[cfg(feature = "engine-rxing")]
    fn bars(&self, config: &ScanConfig) -> Option<engine::FormatFilter> {
        let set = engine::Formats::of(&SLANTED);
        let set = self.listed.map_or(set, |listed| listed.both(set));
        (config.direct && !set.is_empty()).then_some(engine::FormatFilter::Laid(set))
    }

    /// Whether the walk keeps an image for the second look of the scan
    /// ([`LadderOutcome::look_again`]). Like the look around the codes read,
    /// it is not for a camera's walk.
    fn looks_twice(config: &ScanConfig) -> bool {
        config.enhance || config.deep
    }

    /// Whether the scan takes a last look for the codes with a finder pattern
    /// out of sight ([`LadderOutcome::look_past`]): the one that goes the
    /// farthest does.
    fn looks_past(config: &ScanConfig) -> bool {
        config.deep
    }

    /// Has a walk keep what the looks that the scan takes last are at.
    fn plan_looks(&self, config: &ScanConfig, run: &mut Run<'_>) {
        run.looks_twice = Self::looks_twice(config);
        run.last = Self::looks_past(config).then(Vec::new);
        run.closer = self.looks_closer(config);
    }

    /// The longest side of the image that the scan looks closer at when it has
    /// read nothing ([`LadderOutcome::look_closer`]): the one that goes the
    /// farthest does, unless it is for other symbologies than QR Code.
    fn looks_closer(&self, config: &ScanConfig) -> Option<u32> {
        let is_for_them = |set: engine::Formats| set.contains(Symbology::QrCode);
        let looks = config.deep && self.listed.is_none_or(is_for_them);
        looks.then_some(config.max_engine_side)
    }

    /// What the look for the codes on a ground of their own starts from
    /// ([`LadderOutcome::look_at_grounds`]): every walk that looks at its working
    /// plane, `plane`, asks it, and those that look for more codes near the ones
    /// they read ([`StageFormats::looks_again`]) read what it shows.
    #[cfg(feature = "engine-rxing")]
    fn looks_at_grounds(&self, config: &ScanConfig, plane: &Arc<LumaImage>) -> Option<Grounds> {
        let is_for_them = |set: engine::Formats| set.contains(Symbology::QrCode);
        let asks = config.direct && self.listed.is_none_or(is_for_them);
        asks.then(|| Grounds {
            plane: Arc::clone(plane),
            reads: self.qr_family.filter(|_| Self::looks_again(config)),
        })
    }

    /// Such a look is planned with every reader only.
    #[cfg(not(feature = "engine-rxing"))]
    #[expect(clippy::unused_self, reason = "called as with every reader")]
    fn looks_at_grounds(&self, _: &ScanConfig, _: &Arc<LumaImage>) -> Option<Grounds> {
        None
    }

    /// What the look at the picture itself starts from
    /// ([`LadderOutcome::look_finer`]): the scan that goes the farthest takes it,
    /// at a picture larger than its working plane, `plane`.
    #[cfg(feature = "engine-rxing")]
    fn looks_finer(
        &self,
        config: &ScanConfig,
        plane: Arc<LumaImage>,
        orig: &LumaImage,
    ) -> Option<Finer> {
        let looks = config.direct && config.deep && plane.data().len() < orig.data().len();
        looks.then(|| Finer {
            plane,
            patterns: Vec::new(),
            qr_family: self.qr_family,
            others: self.non_qr,
        })
    }

    /// Such a look is planned with every reader only.
    #[cfg(not(feature = "engine-rxing"))]
    #[expect(clippy::unused_self, reason = "called as with every reader")]
    fn looks_finer(&self, _: &ScanConfig, _: Arc<LumaImage>, _: &LumaImage) -> Option<Finer> {
        None
    }

    /// What the small copy ([`Run::small_copy`]) is read for, on a working
    /// plane whose longest side is `longest`. It belongs to the pyramid: one
    /// switch for both, and none where the pyramid's own copy, or the plane,
    /// is as small.
    fn small_copy(&self, config: &ScanConfig, longest: u32) -> Option<engine::FormatFilter> {
        self.qr_family
            .filter(|_| config.pyramid && config.pyramid_side.min(longest) > SMALL_SIDE)
    }

    /// What the scan looked for, as the trace states it: each listed
    /// symbology once, in declaration order (an unrestricted scan says
    /// nothing).
    fn listed(&self) -> Option<Vec<crate::report::Symbology>> {
        self.listed.map(|set| {
            crate::report::Symbology::ALL
                .into_iter()
                .filter(|symbology| set.contains(*symbology))
                .collect()
        })
    }
}

/// [`run`], starting from another walk's refusals, the contents its parses
/// read and the re-reads it spent — the opposite-background walk of an
/// alpha fallback.
pub(crate) fn run_seeded(
    planes: &SourcePlanes,
    config: &ScanConfig,
    cancel: &CancelToken,
    deadline: Option<Instant>,
    seed: Seed,
) -> Result<LadderOutcome> {
    let started = Instant::now();
    // The walk reads nothing bigger than max_engine_side: one reading of a
    // huge image is an unbounded, uninterruptible burn.
    let work = transform::downscale_to(&planes.luma, config.max_engine_side);
    let mut run = Run::new(
        cancel,
        deadline,
        (planes.luma.width(), planes.luma.height()),
        seed,
    );
    let mut stages = Vec::new();
    let luma = &work;
    run.plane = Some(luma);
    let longest = luma.width().max(luma.height());
    let reads = StageFormats::of(config);
    reads.plan_looks(config, &mut run);

    // Each gate admits a stage the walk reaches and plans (`Run::admit`):
    // one the deadline already prevents is a cut, not a skip.
    'ladder: {
        // S1 — pyramid: a ≤pyramid_side downscale is the cheapest decode AND
        // often the most effective one on artistic codes.
        if config.pyramid && longest > config.pyramid_side && run.admit() {
            let side = config.pyramid_side;
            let stop = run.stage(
                "pyramid",
                vec![Attempt::plain(move || transform::downscale_to(luma, side))],
                reads.every,
                &mut stages,
            )?;
            if stop || run.store.settled() {
                // A QR surviving the thumbnail says nothing about a nearby
                // barcode or matrix code: its narrow bars or small modules
                // may have disappeared in that downscale. Complete the enabled
                // direct stage for non-QR families before accepting the exit.
                // This remains a planned, budgeted attempt, with ordinary
                // cancellation and trace accounting. A thumbnail that read
                // only other symbologies gets it where a retail mode asks for
                // its GS1 2D read (07-pipeline property 2).
                #[cfg(feature = "engine-rxing")]
                if let Some(non_qr) = reads.non_qr
                    && !stop
                    && config.direct
                    && run
                        .store
                        .reconcile()
                        .iter()
                        .any(|d| d.symbology.is_qr_family() || crate::retail::completes(d, config))
                {
                    let known = run.known_places(luma);
                    let _ = run.stage(
                        "direct",
                        vec![Attempt::plain(|| exclude_matrix_regions(luma, &known))],
                        non_qr,
                        &mut stages,
                    )?;
                }
                // the downscale loses a small QR Code beside a large one the
                // same way
                if !stop {
                    run.look_around(luma, reads.look_around(config), 1, &mut stages)?;
                }
                // and any fine code beside one that is not a QR Code
                #[cfg(feature = "engine-rxing")]
                if !stop {
                    run.read_beside(luma, &reads, config, &mut stages)?;
                    run.look_along((luma, &planes.luma), &reads, config, &mut stages)?;
                }
                break 'ladder;
            }
        }

        // S2 — direct full resolution, and once more around the codes read.
        if config.direct && run.admit() {
            let stop = run.stage(
                "direct",
                vec![Attempt::plain(|| luma.clone())],
                reads.every,
                &mut stages,
            )?;
            if stop || run.store.settled() {
                // This pass saw the whole page at its size: what it can have
                // missed is a neighbor of a code it read, where it goes on in
                // straight cuts beside each one. Two codes read say that the
                // page may hold more of them.
                if !stop {
                    run.look_around(luma, reads.look_around(config), 2, &mut stages)?;
                    #[cfg(feature = "engine-rxing")]
                    run.look_along((luma, &planes.luma), &reads, config, &mut stages)?;
                }
                break 'ladder;
            }
            // no row crosses the bars of a code that lies on a slant
            #[cfg(feature = "engine-rxing")]
            run.look_along((luma, &planes.luma), &reads, config, &mut stages)?;
        }

        // S3 — enhance: fixed transform set at full resolution.
        if config.enhance && run.admit() {
            let attempts = enhance_attempts(planes, luma, config.max_engine_side);
            let stop = run.stage("enhance", attempts, reads.every, &mut stages)?;
            if stop || run.store.settled() {
                break 'ladder;
            }
        }

        // S4 — deep: the curated boost rungs (v0.2 empirical known-good)
        // first, then the size × contrast × binarization grid.
        if let Some(qr_family) = reads.qr_family
            && config.deep
            && run.admit()
        {
            // deep is QR-calibrated recovery: the multi-format detectors on
            // 17 rungs would starve the budget for nothing. The last stage to
            // decode: a flat pass kept for the plane serves no other
            run.deep = true;
            let _ = run.stage("deep", deep_attempts(luma, longest), qr_family, &mut stages)?;
        }

        // S5 — rescue: erasure-aware RS over grids the engines detected
        // but could not decode (the logo-occlusion class). Only when the
        // ladder published nothing — a decoded symbol never needs rescuing.
        run.rescue_stage(luma, &mut stages)?;
    }
    let small = reads.small_copy(config, longest).map(|qr| (luma, qr));
    let mut outcome = run.finish(stages, started, &planes.luma, small)?;
    outcome.trace.formats = reads.listed();
    let plane = Arc::new(work);
    outcome.grounds = reads.looks_at_grounds(config, &plane);
    outcome.finer = reads.looks_finer(config, plane, &planes.luma);
    Ok(outcome)
}

impl Run<'_> {
    /// End of the walk, every early exit included: after a last cancellation
    /// check, the reconciliation of the whole read set, each content
    /// interpreted ONCE and its observations grouped into occurrences over
    /// the original `luma` (whatever the deadline: bounded comparisons).
    ///
    /// Without a matrix code in it, the walk reads the small copy of its
    /// working plane (`small`, with the QR-family filter; `None` where the
    /// walk plans none) and keeps what it adds beside its own reads: the scan
    /// decides ([`LadderOutcome::adopt_small_copy`]). A walk that never
    /// started reads nothing here either, and one that its first stage ended
    /// (a barcode, read at once) stays that short. What the look along bars on a
    /// slant had set aside is taken in first, and decides nothing of that.
    fn finish(
        mut self,
        mut stages: Vec<StageTrace>,
        started: Instant,
        luma: &LumaImage,
        small: Option<(&LumaImage, engine::FormatFilter)>,
    ) -> Result<LadderOutcome> {
        self.check_cancel()?;
        let found = self.store.found();
        let aside = self.store.take_in();
        let own = self.published(luma)?;
        self.cut |= own.late;
        let ended = match stages.len() {
            0 => true,
            1 => found,
            _ => own.reads(|symbology| !symbology.is_linear()),
        };
        let with_small_copy = match small {
            Some((work, qr_family)) if !ended => {
                self.small_copy(work, qr_family, luma, &mut stages)?
            }
            _ => None,
        };
        Ok(LadderOutcome {
            merged: own.merged,
            contents: own.contents,
            with_small_copy,
            rereads: self.rereads,
            trace: PipelineTrace {
                stages,
                engine_panics: self.panics,
                total_ms: started.elapsed().as_secs_f64() * 1_000.0,
                budget_exhausted: Some(self.cut),
                saturation: Some(own.saturation),
                formats: None,
            },
            store: self.store,
            attempts: self.attempts,
            found,
            aside,
            without_margin: self.without_margin,
            kept: self.kept,
            last: self.last,
            closer: self.closer,
            grounds: None,
            finer: None,
        })
    }

    /// The reads collected so far, reconciled, each content interpreted
    /// ONCE and its observations grouped into occurrences over `luma`, where
    /// the outline of each copy of a QR Code is laid.
    fn published(&self, luma: &LumaImage) -> Result<Published> {
        // PRIMARY-detection contract: QR family first, then by earliest
        // read — on a flyer carrying a QR + a retail barcode, the scored
        // "primary" (detections[0]) never depends on detector order
        let (reconciled, detections_saturated) = self.store.reconcile_counted(luma);
        let contents: Vec<(ContentKey, Reading)> = reconciled
            .iter()
            .map(|detection| {
                let reading = content::read(
                    &detection.key.raw,
                    &detection.key.eci,
                    &detection.segments,
                    detection.engine_reading,
                    detection.symbology.is_qr_family(),
                );
                (detection.key.clone(), reading)
            })
            .collect();
        let mut occurrences_saturated = false;
        let mut copies: Vec<Vec<Grouped>> = reconciled
            .iter()
            .map(|detection| {
                let (occurrences, saturated) =
                    occurrence::group(detection.symbology, detection.observations.clone(), luma);
                occurrences_saturated |= saturated | detection.observations_dropped;
                occurrences
            })
            .collect();
        let late = self.lay_outlines(&reconciled, &mut copies, luma)?;
        let merged = reconciled
            .iter()
            .zip(&contents)
            .zip(copies)
            .map(|((detection, (_, reading)), copies)| {
                let copies = copies.into_iter().map(|copy| copy.footprint);
                merged_detection(detection, reading, copies.collect())
            })
            .collect();
        Ok(Published {
            merged,
            contents,
            saturation: Saturation {
                reads: self.store.dropped > 0 || self.store.failed_closed(),
                detections: detections_saturated,
                occurrences: occurrences_saturated,
            },
            late,
        })
    }

    /// Lays the outline of each copy of a QR Code on the picture
    /// ([`Outlines`]), in the order they were read: which copies come first does
    /// not depend on what is read after them. The first ones are laid whatever
    /// the deadline, and none once the scan is cancelled. Returns whether the
    /// deadline left one as its reader measured it.
    fn lay_outlines(
        &self,
        reconciled: &[Reconciled],
        copies: &mut [Vec<Grouped>],
        luma: &LumaImage,
    ) -> Result<bool> {
        let mut codes: Vec<(&mut Grouped, Option<u8>)> = reconciled
            .iter()
            .zip(copies)
            .filter(|(detection, _)| detection.symbology == Symbology::QrCode)
            .flat_map(|(detection, copies)| {
                let stream = detection.geometry.stream.as_ref();
                let version = stream.map(|(_, version, ..)| *version);
                copies.iter_mut().map(move |copy| (copy, version))
            })
            .filter(|(copy, _)| copy.footprint.kind == Kind::Quad)
            .collect();
        codes.sort_by_key(|(copy, _)| copy.rank);
        let mut outlines = Outlines::on(luma);
        for (copy, version) in codes {
            self.check_cancel()?;
            if outlines.wait_for_time() && self.out_of_budget() {
                return Ok(true);
            }
            outlines.lay(&mut copy.footprint, version);
        }
        Ok(false)
    }
}

#[cfg(test)]
impl Run<'_> {
    /// [`Run::finish`] over a blank plane of the original size: for walks
    /// built from reads without an image. Linear footprints compare as
    /// inconclusive there (one symbol); matrix grouping never reads pixels.
    fn finish_blank(self, stages: Vec<StageTrace>, started: Instant) -> Result<LadderOutcome> {
        let (width, height) = self.orig;
        let blank = LumaImage::new(vec![255; width as usize * height as usize], width, height);
        self.finish(stages, started, &blank, None)
    }
}

/// A reconciled content as the score and the report see it, with its
/// occurrences (earliest observed first).
pub(crate) fn merged_detection(
    detection: &Reconciled,
    reading: &Reading,
    occurrences: Vec<Footprint>,
) -> MergedDetection {
    let (masked_stream, version, ec, mask) = match &detection.geometry.stream {
        Some((stream, version, ec, mask)) => {
            (stream.clone(), Some(*version), Some(*ec), Some(*mask))
        }
        None => (None, None, detection.geometry.ec, None),
    };
    MergedDetection {
        symbology: detection.symbology,
        raw: detection.key.raw.clone(),
        text: reading.text.clone(),
        charset: reading.charset,
        masked_stream,
        corners: detection.geometry.corners.map(|(corners, _)| corners),
        version,
        ec,
        mask,
        fnc1: detection.key.fnc1 == Fnc1::First,
        photometric_inverted: detection
            .geometry
            .corners
            .is_some_and(|(_, inverted)| inverted),
        engines: detection.engines.clone(),
        occurrences,
        linked_composite: detection.linked_composite,
        identifier: engine::identifier::published(
            detection.symbology,
            detection.key.fnc1,
            detection.identifier,
        ),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::input::{ImageInput, Limits};
    use crate::transform::normalize;

    #[test]
    fn profile_presets_pinned() {
        let full = ScanProfile::Full.config();
        assert!(full.pyramid && full.direct && full.enhance && full.deep);
        assert_eq!(full.budget_ms, Some(4_000));
        assert_eq!(full.pyramid_side, 512);
        // the pass over the small copy reads as many pixels as such a copy holds
        assert_eq!(SMALL_PIXELS, u64::from(full.pyramid_side).pow(2));

        let fast = ScanProfile::Fast.config();
        assert!(fast.pyramid && fast.direct && fast.enhance && !fast.deep);
        assert_eq!(fast.budget_ms, Some(800));

        let frame = ScanProfile::Frame.config();
        assert!(frame.pyramid && frame.direct && !frame.enhance && !frame.deep);
        assert_eq!(frame.budget_ms, Some(80));
        assert_eq!(full.score_depth, ScoreDepth::Full);
        assert_eq!(fast.score_depth, ScoreDepth::Reduced);
        assert_eq!(frame.score_depth, ScoreDepth::Off);

        assert_eq!(ScanProfile::default(), ScanProfile::Full);
    }

    /// Arbitrary-angle robustness is a measured engine CAPABILITY — pin it.
    /// The 2026-07-08 H-12 probes could not construct a failing synthetic:
    /// clean and degraded renders decode at every angle down to 2 px
    /// modules (the real-photo qrcode-5 losses at 15–45° need photo noise
    /// our synthesis cannot reproduce, and a derotate rung was REFUTED as
    /// untestable). This test freezes that capability: if a change to the
    /// search of grids or an rxing upgrade breaks diagonal detection, this is
    /// the tripwire — not a corpus re-run six weeks later.
    #[test]
    fn rotated_synthetic_decodes_at_arbitrary_angles() {
        let text = "arbitrary-angle capability pin";
        let code = qrcode::QrCode::with_version(
            text.as_bytes(),
            qrcode::Version::Normal(5),
            qrcode::EcLevel::M,
        )
        .unwrap();
        let img = code
            .render::<image::Luma<u8>>()
            .module_dimensions(3, 3)
            .build();
        let base = LumaImage::new(img.to_vec(), img.width(), img.height());
        for angle in [15.0_f32, 30.0, 45.0] {
            let rotated = crate::score::warp::rotate(&base, angle);
            let planes = normalize(
                &ImageInput::luma8(rotated.data(), rotated.width(), rotated.height()),
                &Limits::default(),
            )
            .unwrap();
            // budget-free: capability, not latency, is what this pins
            let mut config = ScanConfig::full();
            config.budget_ms = None;
            let outcome = run(&planes, &config, &CancelToken::new(), None).unwrap();
            assert!(
                outcome.merged.iter().any(|m| m.text == text),
                "{angle}°: engines lost arbitrary-angle detection — an engine \
                 regression, not an image problem (rotation is synthetic-clean)"
            );
        }
    }

    #[test]
    fn precancelled_token_short_circuits() {
        let data = vec![255u8; 64 * 64];
        let planes = normalize(&ImageInput::luma8(&data, 64, 64), &Limits::default()).unwrap();
        let cancel = CancelToken::new();
        cancel.cancel();
        let err = run(&planes, &ScanConfig::full(), &cancel, None).unwrap_err();
        assert_eq!(err.code(), "QRS-005");
    }

    #[test]
    fn zero_budget_returns_empty_without_attempts() {
        let data = vec![255u8; 64 * 64];
        let planes = normalize(&ImageInput::luma8(&data, 64, 64), &Limits::default()).unwrap();
        let mut config = ScanConfig::full();
        config.budget_ms = Some(0);
        let deadline = Some(Instant::now());
        let outcome = run(&planes, &config, &CancelToken::new(), deadline).unwrap();
        assert!(outcome.merged.is_empty());
        let attempts: u32 = outcome
            .trace
            .stages
            .iter()
            .map(|s| s.transforms_tried)
            .sum();
        assert_eq!(attempts, 0, "zero budget must not run engine attempts");
        assert_eq!(
            outcome.trace.budget_exhausted,
            Some(true),
            "every planned stage was cut at its gate: not a final no-QR"
        );
    }

    #[test]
    fn white_image_walks_the_whole_ladder_and_stays_empty() {
        let data = vec![255u8; 64 * 64];
        let planes = normalize(&ImageInput::luma8(&data, 64, 64), &Limits::default()).unwrap();
        let mut config = ScanConfig::full();
        config.budget_ms = None;
        let outcome = run(&planes, &config, &CancelToken::new(), None).unwrap();
        assert!(outcome.merged.is_empty());
        // 64px image: pyramid skipped (≤512), direct + enhance + deep ran.
        let names: Vec<&str> = outcome
            .trace
            .stages
            .iter()
            .map(|s| s.stage.as_str())
            .collect();
        assert_eq!(names, vec!["direct", "enhance", "deep"]);
        // luma-only source: no channel attempts in enhance.
        assert_eq!(outcome.trace.stages[1].transforms_tried, 3);
        // deep on a small image: 15 deep rungs (12 boost + 3 morph) +
        // full-res stretch×{otsu,invert}.
        assert_eq!(outcome.trace.stages[2].transforms_tried, 17);
        assert_eq!(
            outcome.trace.budget_exhausted,
            Some(false),
            "an unbounded walk never cuts"
        );
    }

    #[test]
    fn profile_wire_names_round_trip() {
        // THE cross-language name mapping — bindings and CLI all parse
        // through here (drift in any arm breaks a published flag).
        assert_eq!(ScanProfile::from_name("full"), Some(ScanProfile::Full));
        assert_eq!(ScanProfile::from_name("fast"), Some(ScanProfile::Fast));
        assert_eq!(ScanProfile::from_name("frame"), Some(ScanProfile::Frame));
        assert_eq!(ScanProfile::from_name("FULL"), None);
        assert_eq!(ScanProfile::from_name(""), None);
    }

    #[test]
    fn score_checks_parse_from_their_wire_names_only() {
        // the bindings' and the CLI's `score_skip_checks` seam: every
        // section from its report field name, nothing from any other
        // spelling
        for (name, check) in [
            ("uec", ScoreCheck::Uec),
            ("iso15415", ScoreCheck::Iso15415),
            ("alpha_envelope", ScoreCheck::AlphaEnvelope),
        ] {
            assert_eq!(ScoreCheck::from_name(name), Some(check), "{name}");
        }
        for name in ["", "UEC", "iso_15415", "alpha-envelope", "envelope"] {
            assert_eq!(ScoreCheck::from_name(name), None, "{name}");
        }
    }

    #[test]
    fn boost_rung_resize_zero_keeps_native_resolution() {
        // resize: 0 means "work at native res" — NOT a 0-px downscale.
        let img = LumaImage::new(vec![128u8; 64 * 32], 64, 32);
        let rung = Rung::Boost {
            resize: 0,
            contrast: 2.5,
            brightness: 1.0,
            blur: 0.0,
        };
        let out = rung.apply(&img);
        assert_eq!((out.width(), out.height()), (64, 32));
    }

    #[test]
    fn boost_rung_blurs_only_above_sigma_point_three() {
        let mut pixels = vec![0; 5 * 3];
        pixels[7] = 255;
        let img = LumaImage::new(pixels, 5, 3);
        let apply = |blur| {
            Rung::Boost {
                resize: 0,
                contrast: 1.0,
                brightness: 1.0,
                blur,
            }
            .apply(&img)
        };

        let at_threshold = apply(0.3);
        assert_eq!((at_threshold.width(), at_threshold.height()), (5, 3));
        assert_eq!(at_threshold.data(), img.data());

        // A sharp impulse makes even the smallest admitted blur observable.
        let sigma = f32::from_bits(0.3_f32.to_bits() + 1);
        let above_threshold = apply(sigma);
        let blurred = transform::gaussian_blur(&img, sigma);
        assert_eq!((above_threshold.width(), above_threshold.height()), (5, 3));
        assert_ne!(blurred.data(), img.data());
        assert_eq!(above_threshold.data(), blurred.data());
    }

    #[test]
    fn morph_rungs_close_gaps_and_hit_their_target_size() {
        // checkerboard of 2px dark dots with 2px gaps — a close with a
        // big-enough kernel turns the dark quadrant solid black.
        let side = 840u32;
        let mut data = vec![255u8; (side * side) as usize];
        for y in 0..side {
            for x in 0..side {
                if (x / 2 + y / 2) % 2 == 0 {
                    data[(y * side + x) as usize] = 0;
                }
            }
        }
        let img = LumaImage::new(data, side, side);
        let rung = Rung::MorphCloseDark {
            divisor: 93, // k = 840/93 = 9 ≥ gap span
            target: 360,
        };
        let out = rung.apply(&img);
        assert_eq!((out.width(), out.height()), (360, 360));
        assert!(
            out.data().iter().all(|&p| p == 0),
            "close must merge the dot grid into solid dark"
        );
    }

    /// The calibration of the score leaves no deep rung out and moves one: the
    /// strongest contrast, to the end.
    #[test]
    fn the_calibration_tries_every_deep_rung_and_the_strongest_contrast_last() {
        let order: Vec<Rung> = calibration_rungs().collect();
        let (last, before) = order.split_last().unwrap();
        let others: Vec<Rung> = DEEP_RUNGS.into_iter().filter(|rung| rung != last).collect();
        assert_eq!(before, others);
        assert_eq!(order.len(), DEEP_RUNGS.len());
        let contrast = |rung: &Rung| match rung {
            Rung::Boost { contrast, .. } => *contrast,
            Rung::MorphCloseDark { .. } | Rung::MorphCloseLight { .. } => 0.0,
        };
        assert!(others.iter().all(|rung| contrast(rung) < contrast(last)));
    }
}

#[cfg(test)]
mod probe {
    //! Dev diagnostics — `cargo nextest run probe_ --run-ignored all --no-capture`.
    //! Sweeps the transform space over a corpus image to inform ladder order.
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::input::{ImageInput, Limits};
    use crate::transform::normalize;

    #[test]
    #[ignore = "dev diagnostic, not a contract"]
    fn probe_artistic_transform_space() {
        let path = format!(
            "{}/../../fixtures/artistic/OK_1069ms_85_8b6a54b3.png",
            env!("CARGO_MANIFEST_DIR")
        );
        let bytes = std::fs::read(path).unwrap();
        let planes = normalize(&ImageInput::encoded(&bytes), &Limits::default()).unwrap();
        let luma = &planes.luma;
        println!("image {}x{}", luma.width(), luma.height());

        let sizes: [Option<u32>; 5] = [None, Some(800), Some(512), Some(384), Some(256)];
        let mut planes_set: Vec<(String, LumaImage)> = vec![("luma".into(), luma.clone())];
        for channel in [Channel::R, Channel::G, Channel::B] {
            if let Some(p) = planes.channel(channel) {
                planes_set.push((format!("{channel:?}"), p));
            }
        }
        for (plane_name, plane) in &planes_set {
            for size in sizes {
                let scaled = match size {
                    Some(s) => transform::downscale_to(plane, s),
                    None => plane.clone(),
                };
                let variants: Vec<(&str, LumaImage)> = vec![
                    ("plain", scaled.clone()),
                    ("otsu", transform::otsu_threshold(&scaled)),
                    ("invert", transform::invert(&scaled)),
                    ("stretch", transform::contrast_stretch(&scaled)),
                    (
                        "stretch+otsu",
                        transform::otsu_threshold(&transform::contrast_stretch(&scaled)),
                    ),
                ];
                for (op_name, img) in variants {
                    let outcome = engine::decode_all(&img);
                    if !outcome.detections.is_empty() {
                        let engines: Vec<_> = outcome.detections.iter().map(|d| d.engine).collect();
                        println!(
                            "HIT plane={plane_name} size={size:?} op={op_name} engines={engines:?}"
                        );
                    }
                }
            }
        }
        println!("probe done");
    }

    #[test]
    #[ignore = "dev diagnostic, not a contract"]
    fn probe_artistic_v02_known_good_combos() {
        let path = format!(
            "{}/../../fixtures/artistic/OK_1069ms_85_8b6a54b3.png",
            env!("CARGO_MANIFEST_DIR")
        );
        let bytes = std::fs::read(path).unwrap();
        let planes = normalize(&ImageInput::encoded(&bytes), &Limits::default()).unwrap();
        let luma = &planes.luma;

        // THE canonical rungs — the probe must never drift from the ladder.
        for rung in DEEP_RUNGS {
            let img = rung.apply(luma);
            let outcome = engine::decode_all(&img);
            if !outcome.detections.is_empty() {
                let engines: Vec<_> = outcome.detections.iter().map(|d| d.engine).collect();
                println!("HIT rung={rung:?} engines={engines:?}");
            }
        }
        println!("v02 probe done");
    }

    #[test]
    #[ignore = "dev diagnostic, not a contract"]
    fn probe_monkey_morph_variants() {
        let path = format!(
            "{}/../../fixtures/artistic/blob-style-monkey-logo.webp",
            env!("CARGO_MANIFEST_DIR")
        );
        let bytes = std::fs::read(path).unwrap();
        let planes = normalize(&ImageInput::encoded(&bytes), &Limits::default()).unwrap();
        let luma = &planes.luma;
        println!("luma {}x{}", luma.width(), luma.height());
        for k in [5u32, 7, 9, 11, 13] {
            for target in [256u32, 290, 320, 360, 420, 512] {
                let closed = transform::min_filter(luma, k);
                let img = transform::downscale_to(&closed, target);
                let outcome = engine::decode_all(&img);
                if !outcome.detections.is_empty() {
                    println!(
                        "HIT k={k} target={target} engines={:?}",
                        outcome
                            .detections
                            .iter()
                            .map(|d| d.engine)
                            .collect::<Vec<_>>()
                    );
                }
            }
        }
        println!("probe done");
    }
}

#[cfg(test)]
mod kanji_merge_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::input::{ImageInput, Limits};
    use crate::transform::normalize;

    /// Kanji-MODE symbols: both engines report the original Shift-JIS
    /// bytes (rxing's re-encoded text is never the payload). Same symbol
    /// MUST merge into one detection, raw = the original SJIS bytes.
    #[test]
    fn kanji_mode_merges_across_engines_with_sjis_raw() {
        // こんにちは in Shift-JIS — the qrcode crate's optimizer emits
        // kanji-mode segments for SJIS pairs.
        let sjis: &[u8] = &[0x82, 0xB1, 0x82, 0xF1, 0x82, 0xC9, 0x82, 0xBF, 0x82, 0xCD];
        let code = qrcode::QrCode::with_error_correction_level(sjis, qrcode::EcLevel::Q).unwrap();
        let img = code
            .render::<image::Luma<u8>>()
            .module_dimensions(6, 6)
            .build();
        let mut png = Vec::new();
        image::DynamicImage::ImageLuma8(img)
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();

        let planes = normalize(&ImageInput::encoded(&png), &Limits::default()).unwrap();
        let outcome = run(&planes, &ScanConfig::full(), &CancelToken::new(), None).unwrap();

        assert_eq!(
            outcome.merged.len(),
            1,
            "one symbol must merge to ONE detection — got {:?}",
            outcome
                .merged
                .iter()
                .map(|m| (&m.engines, &m.raw))
                .collect::<Vec<_>>()
        );
        let d = &outcome.merged[0];
        assert_eq!(d.raw, sjis, "raw must be the ORIGINAL bytes");
        assert_eq!(d.text, "こんにちは");
        assert_eq!(d.charset, crate::report::Charset::ShiftJis);
        assert_eq!(d.engines, vec![EngineKind::Rxing, EngineKind::QrGrid]);
    }
}

#[cfg(test)]
mod content_readings {
    //! The ladder's account of each detection's content, on symbols encoded
    //! from explicit segment streams: one reading per detection, its label
    //! on the wire.
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::input::{ImageInput, Limits};
    use crate::report::Charset;
    use crate::transform::normalize;

    /// Walk the camera-frame stages over a v3-M symbol built from `push`.
    fn walk(
        push: impl FnOnce(&mut qrcode::bits::Bits) -> qrcode::types::QrResult<()>,
    ) -> LadderOutcome {
        let mut bits = qrcode::bits::Bits::new(qrcode::Version::Normal(3));
        push(&mut bits).unwrap();
        bits.push_terminator(qrcode::EcLevel::M).unwrap();
        let code = qrcode::QrCode::with_bits(bits, qrcode::EcLevel::M).unwrap();
        let img = code
            .render::<image::Luma<u8>>()
            .module_dimensions(6, 6)
            .build();
        let planes = normalize(
            &ImageInput::luma8(img.as_raw(), img.width(), img.height()),
            &Limits::default(),
        )
        .unwrap();
        let mut config = ScanConfig::frame();
        config.budget_ms = None;
        run(&planes, &config, &CancelToken::new(), None).unwrap()
    }

    /// The one detection of a single-symbol walk, with its content key.
    fn single(outcome: &LadderOutcome) -> (&MergedDetection, &ContentKey) {
        assert_eq!(outcome.merged.len(), 1, "{:?}", outcome.merged);
        assert_eq!(outcome.contents.len(), 1);
        let (key, reading) = &outcome.contents[0];
        let d = &outcome.merged[0];
        // the published triple is the one reading of the reconciled content
        assert_eq!(
            (&key.raw, &reading.text, reading.charset),
            (&d.raw, &d.text, d.charset)
        );
        (d, key)
    }

    fn located(marks: &[(u32, usize)]) -> EciEvidence {
        EciEvidence::Located(
            marks
                .iter()
                .map(|&(value, start)| content::EciMark { value, start })
                .collect(),
        )
    }

    #[test]
    fn declared_eci_text_is_labelled_eci_not_legacy() {
        let outcome = walk(|b| {
            b.push_eci_designator(4)?;
            b.push_byte_data(&[0xA1])
        });
        let (d, key) = single(&outcome);
        assert_eq!(
            (d.raw.as_slice(), d.text.as_str()),
            (&[0xA1][..], "\u{104}")
        );
        assert_eq!(
            key.eci,
            located(&[(4, 0)]),
            "the grid's own parse located it"
        );
        assert_eq!(d.charset, Charset::Eci, "no decoder label reads ISO 8859-2");
    }

    #[test]
    fn eci3_c1_bytes_are_eci_without_a_windows_1252_claim() {
        let outcome = walk(|b| {
            b.push_eci_designator(3)?;
            b.push_byte_data(&[0x35, 0x80])
        });
        let (d, _) = single(&outcome);
        assert_eq!(d.text, "5\u{80}");
        assert_eq!(d.charset, Charset::Eci, "latin1 would decode 0x80 as '€'");
    }

    #[test]
    fn declarations_without_a_reading_are_marked_unknown() {
        let cases: [(&str, u32, &[u8], &str); 3] = [
            ("unsupported", 999, &[0xA1], "\u{FFFD}"),
            ("undecodable", 26, &[0xA1], "\u{FFFD}"),
            (
                "binary",
                899,
                &[0x00, 0xFF, 0x80, 0x7F],
                "\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}",
            ),
        ];
        for (name, value, bytes, text) in cases {
            let outcome = walk(|b| {
                b.push_eci_designator(value)?;
                b.push_byte_data(bytes)
            });
            let (d, _) = single(&outcome);
            assert_eq!(d.raw, bytes, "{name}");
            assert_eq!(d.text, text, "{name}: marked, never transcribed");
            assert_eq!(d.charset, Charset::Unknown, "{name}");
        }
    }

    #[test]
    fn kanji_after_eci26_is_marked_not_shift_jis() {
        let outcome = walk(|b| {
            b.push_eci_designator(26)?;
            b.push_byte_data("é".as_bytes())?;
            b.push_kanji_data(&[0x82, 0xB1, 0x82, 0xF1])
        });
        let (d, _) = single(&outcome);
        assert_eq!(d.raw, vec![0xC3, 0xA9, 0x82, 0xB1, 0x82, 0xF1]);
        // WHATWG UTF-8: one U+FFFD per maximal ill-formed subpart
        assert_eq!(d.text, String::from_utf8_lossy(&d.raw));
        assert!(d.text.starts_with('é') && d.text.contains('\u{FFFD}'));
        assert_eq!(d.charset, Charset::Unknown);
    }

    #[test]
    fn kanji_before_the_first_designator_is_iso_8859_1() {
        // the Kanji pair travels as Shift_JIS bytes, but a symbol with a
        // designator reads every byte before it as ISO/IEC 8859-1
        let outcome = walk(|b| {
            b.push_kanji_data(&[0x82, 0xB1])?;
            b.push_eci_designator(26)?;
            b.push_byte_data(b"a")
        });
        let (d, key) = single(&outcome);
        assert_eq!(d.raw, vec![0x82, 0xB1, b'a']);
        assert_eq!(key.eci, located(&[(26, 2)]));
        assert_eq!(d.text, "\u{82}\u{B1}a");
        assert_eq!(d.charset, Charset::Eci, "utf8 cannot reproduce it");
    }

    #[test]
    fn unmarked_payloads_keep_the_legacy_resolver() {
        let outcome = walk(|b| b.push_byte_data(&[0x35, 0x80]));
        let (d, key) = single(&outcome);
        assert_eq!(d.text, "5€");
        assert_eq!(key.eci, EciEvidence::NoEci, "both engines observed none");
        assert_eq!(d.charset, Charset::Latin1);
        assert_eq!(d.engines, vec![EngineKind::Rxing, EngineKind::QrGrid]);
    }

    #[test]
    fn kanji_segments_choose_shift_jis() {
        // the parse observes the Kanji segment: Shift_JIS over all of raw
        let outcome = walk(|b| {
            b.push_byte_data(b"QR:")?;
            b.push_kanji_data(&[0x93, 0xFA, 0x96, 0x7B])
        });
        let (d, key) = single(&outcome);
        assert_eq!(key.eci, EciEvidence::NoEci);
        assert_eq!((d.text.as_str(), d.charset), ("QR:日本", Charset::ShiftJis));
    }
}

#[cfg(test)]
mod ladder_mutant_kills {
    //! Surgical traps for the weekly mutation survivors on the decode ladder
    //! (the product's critical path). Each test names the mutant(s) it kills
    //! by `line:col` where one exists. The candidate, re-read, rescue and
    //! book-keeping logic is exercised directly (private methods, reachable
    //! from this in-crate child module); the stage-gating booleans in `run`
    //! are driven through synthetic in-memory planes with `budget_ms: None`
    //! so the walk is deterministic — never wall-clock-dependent.
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::float_cmp)]

    use super::*;
    use crate::engine::content::EciMark;
    use crate::input::{ImageInput, Limits};
    use crate::report::EcLevel;
    use crate::transform::normalize;

    fn fresh_run(cancel: &CancelToken, orig: (u32, u32)) -> Run<'_> {
        Run::new(cancel, None, orig, Seed::default())
    }

    #[test]
    #[cfg(feature = "engine-rxing")]
    fn matrix_exclusion_preserves_the_pixels_outside_a_rotated_quad() {
        let original = LumaImage::new(vec![17; 25], 5, 5);
        let diamond = [
            Point { x: 2.5, y: 0.5 },
            Point { x: 4.5, y: 2.5 },
            Point { x: 2.5, y: 4.5 },
            Point { x: 0.5, y: 2.5 },
        ];
        let expected = [
            17, 17, 255, 17, 17, 17, 255, 255, 255, 17, 255, 255, 255, 255, 255, 17, 255, 255, 255,
            17, 17, 17, 255, 17, 17,
        ];
        let mut reversed = diamond;
        reversed.reverse();
        for region in [diamond, reversed] {
            assert_eq!(
                exclude_matrix_regions(&original, &[region]).data(),
                expected
            );
        }
        assert_eq!(original.data(), [17; 25]);
    }

    #[test]
    #[cfg(feature = "engine-rxing")]
    fn invalid_matrix_regions_never_exclude_pixels() {
        let original = LumaImage::new(vec![17; 25], 5, 5);
        for region in [
            [Point { x: 1.0, y: 1.0 }; 4],
            [
                Point { x: 0.0, y: 0.0 },
                Point { x: 4.0, y: 4.0 },
                Point { x: 4.0, y: 0.0 },
                Point { x: 0.0, y: 4.0 },
            ],
            [Point {
                x: f32::NAN,
                y: 1.0,
            }; 4],
        ] {
            assert_eq!(exclude_matrix_regions(&original, &[region]), original);
        }
    }

    fn qr_png(content: &str, module: u32) -> Vec<u8> {
        let code =
            qrcode::QrCode::with_error_correction_level(content, qrcode::EcLevel::Q).unwrap();
        let img = code
            .render::<image::Luma<u8>>()
            .module_dimensions(module, module)
            .build();
        let mut buf = Vec::new();
        image::DynamicImage::ImageLuma8(img)
            .write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png)
            .unwrap();
        buf
    }

    fn stage_names(outcome: &LadderOutcome) -> Vec<&str> {
        outcome
            .trace
            .stages
            .iter()
            .map(|s| s.stage.as_str())
            .collect()
    }

    fn eci_mark(value: u32, start: usize) -> EciEvidence {
        EciEvidence::Located(vec![EciMark { value, start }])
    }

    /// The engine reads of one decode pass as reads of `run`'s attempt
    /// `attempt` (full-resolution, upright).
    fn reads_of(
        run: &Run<'_>,
        detections: Vec<RawDetection>,
        attempt: u32,
        dims: (u32, u32),
    ) -> Vec<(Read, Option<LocateHint>)> {
        detections
            .into_iter()
            .enumerate()
            .map(|(i, hit)| {
                let rank = Rank {
                    attempt,
                    source: 0,
                    index: u32::try_from(i).unwrap(),
                };
                run.read_of(hit, rank, dims, false)
            })
            .collect()
    }

    // ---- Run::read_of ----

    #[test]
    fn photometry_travels_with_the_corners_only() {
        // `&&` -> `||` on the photometry: an upright attempt with corners is
        // not inverted; an inverting one is; a read without corners carries
        // no photometry at all
        let cancel = CancelToken::new();
        let run = fresh_run(&cancel, (100, 100));
        let mut hit = RawDetection::qr(b"x", EciEvidence::NoEci, Fnc1::None, EngineKind::QrGrid);
        hit.corners = Some([Point { x: 2.0, y: 3.0 }; 4]);
        let rank = Rank::default();
        let (upright, _) = run.read_of(hit.clone(), rank, (100, 100), false);
        let (inverted, _) = run.read_of(hit.clone(), rank, (100, 100), true);
        assert_eq!(upright.geometry.corners.map(|(_, i)| i), Some(false));
        assert_eq!(inverted.geometry.corners.map(|(_, i)| i), Some(true));
        hit.corners = None;
        let (bare, _) = run.read_of(hit, rank, (100, 100), true);
        assert!(bare.geometry.corners.is_none());
    }

    #[test]
    fn a_read_is_placed_in_original_space() {
        // orig 200x100 over an attempt of 50x50: fx = 4, fy = 2
        let cancel = CancelToken::new();
        let run = fresh_run(&cancel, (200, 100));
        let mut hit = RawDetection::qr(b"x", EciEvidence::NoEci, Fnc1::None, EngineKind::Rxing);
        hit.location = Some([Point { x: 10.0, y: 10.0 }; 4]);
        hit.ec = Some(EcLevel::Q);
        let (read, _) = run.read_of(hit, Rank::default(), (50, 50), false);
        let corner = read.location.unwrap()[0];
        assert!((corner.x - 40.0).abs() < 1e-3 && (corner.y - 20.0).abs() < 1e-3);
        assert_eq!(read.places.len(), 1);
        assert_eq!(read.geometry.ec, Some(EcLevel::Q), "the port's EC level");
    }

    // ---- the grid reader's reads in a walk ----

    /// The ECI 26 + FNC1-first GTIN symbol.
    fn eci26_gs1() -> LumaImage {
        crate::rescue::test_symbols::from_segments(
            qrcode::Version::Normal(3),
            qrcode::EcLevel::M,
            |b| {
                b.push_eci_designator(26)?;
                b.push_fnc1_first_position()?;
                b.push_numeric_data(b"0109506000134352")
            },
        )
    }

    /// The reads of `luma` in one attempt of a walk, by the readers `keep`
    /// admits, as the walk publishes them.
    fn walked(luma: &LumaImage, keep: impl Fn(EngineKind) -> bool) -> LadderOutcome {
        let dims = (luma.width(), luma.height());
        let mut outcome = engine::decode_filtered(luma, engine::FormatFilter::All);
        outcome.detections.retain(|hit| keep(hit.engine));
        let cancel = CancelToken::new();
        let mut run = fresh_run(&cancel, dims);
        run.collect_attempt(luma, outcome, false);
        run.finish_blank(Vec::new(), Instant::now()).unwrap()
    }

    #[test]
    fn a_gs1_symbol_is_read_by_both_readers() {
        // ECI 26 + FNC1 first: the grid reader parses the stream itself, so
        // it publishes the content alone, and with the port one detection
        // carries both readers and the located declaration
        let luma = eci26_gs1();
        let alone = walked(&luma, |engine| engine == EngineKind::QrGrid);
        let both = walked(&luma, |_| true);
        for (outcome, engines) in [
            (&alone, vec![EngineKind::QrGrid]),
            (&both, vec![EngineKind::Rxing, EngineKind::QrGrid]),
        ] {
            let [detection] = &outcome.merged[..] else {
                panic!("{:?}", outcome.merged);
            };
            assert_eq!(detection.text, "0109506000134352");
            assert_eq!(detection.engines, engines);
            assert!(detection.fnc1 && detection.corners.is_some());
            assert_eq!(outcome.contents[0].0.eci, eci_mark(26, 0));
            assert_eq!(outcome.contents[0].0.fnc1, Fnc1::First);
        }
        assert_eq!(both.rereads, 0, "the parse carries the port's read");
    }

    /// A first detection of the same symbology and of another content is
    /// another one: the report judges it, and takes nothing from the one before.
    #[test]
    fn a_look_that_puts_another_content_first_is_news() {
        let (before, after) = (eci26_gs1(), byte_symbol());
        let look = |outcome: &mut LadderOutcome, luma: &LumaImage| {
            let cancel = CancelToken::new();
            let read = |run: &mut Run<'_>| {
                let found = engine::decode_filtered(luma, engine::FormatFilter::All);
                run.collect_attempt(luma, found, false);
                Ok(1)
            };
            outcome.look(0, luma, &cancel, None, read).unwrap()
        };
        let mut outcome = walked(&before, |_| true);
        assert!(!look(&mut outcome, &before), "the same one once more");
        assert_eq!(outcome.merged[0].text, "0109506000134352");
        // the walk that read it gave nothing to the store of this one
        outcome.store = ReadStore::default();
        assert!(look(&mut outcome, &after));
        assert_eq!(outcome.merged.len(), 1);
        assert_eq!(outcome.merged[0].symbology, Symbology::QrCode);
        assert_eq!(outcome.merged[0].text, "batch 7");
    }

    /// A code of the text `batch 7` and nothing more.
    fn byte_symbol() -> LumaImage {
        crate::rescue::test_symbols::from_segments(
            qrcode::Version::Normal(3),
            qrcode::EcLevel::M,
            |b| b.push_byte_data(b"batch 7"),
        )
    }

    #[test]
    fn both_readers_give_one_content_for_every_kind_of_stream() {
        // the bytes the grid reader parses are the bytes rxing's port
        // reports, whatever the modes: one detection, never two spellings
        type Push = fn(&mut qrcode::bits::Bits) -> qrcode::types::QrResult<()>;
        let streams: [(&str, Push); 7] = [
            ("gs1 alphanumeric, separators", |b| {
                b.push_fnc1_first_position()?;
                b.push_alphanumeric_data(b"0109506000134352%10ABC%%5%21X")
            }),
            ("fnc1 second, a letter", |b| {
                b.push_fnc1_second_position(b'a' + 100)?;
                b.push_byte_data(b"batch 7")
            }),
            ("fnc1 second, two digits", |b| {
                b.push_fnc1_second_position(37)?;
                b.push_alphanumeric_data(b"AB%C%%D")
            }),
            ("kanji and bytes", |b| {
                b.push_kanji_data(&[0x93, 0xFA, 0x96, 0x7B])?;
                b.push_byte_data(b"-jp")
            }),
            ("eci 20 then bytes", |b| {
                b.push_eci_designator(20)?;
                b.push_byte_data(&[0x93, 0xFA])
            }),
            ("two declarations", |b| {
                b.push_byte_data(b"a")?;
                b.push_eci_designator(26)?;
                b.push_byte_data("é".as_bytes())?;
                b.push_eci_designator(4)?;
                b.push_byte_data(&[0xA1])
            }),
            ("bytes under no declaration", |b| {
                b.push_byte_data(&[0xE9, 0x20, 0xFF])
            }),
        ];
        for (name, push) in streams {
            let luma = crate::rescue::test_symbols::from_segments(
                qrcode::Version::Normal(5),
                qrcode::EcLevel::M,
                push,
            );
            let outcome = walked(&luma, |_| true);
            let [detection] = &outcome.merged[..] else {
                panic!("{name}: {:?}", outcome.merged);
            };
            assert_eq!(
                detection.engines,
                [EngineKind::Rxing, EngineKind::QrGrid],
                "{name}"
            );
        }
    }

    #[test]
    fn a_malformed_stream_withholds_the_port_s_read_of_it() {
        // FNC1 second then first: the grid proves the stream malformed and
        // withholds the port's GS1 read where the grid is, in the attempt
        // that read both and across attempts
        let data = crate::rescue::test_symbols::stream(
            "1001 00100101 0101 0100 00000011 01100001 01100010 01100011 0000",
        );
        let luma = crate::rescue::test_symbols::from_codewords(
            qrcode::Version::Normal(1),
            qrcode::EcLevel::M,
            &data,
        );
        let dims = (luma.width(), luma.height());
        let outcome = engine::decode_filtered(&luma, engine::FormatFilter::All);
        assert_eq!(outcome.refused.len(), 1, "{:?}", outcome.refused);
        let cancel = CancelToken::new();
        let mut run = fresh_run(&cancel, dims);
        for (read, _) in reads_of(&run, outcome.detections, 0, dims) {
            run.store.collect(read);
        }
        assert_eq!(run.store.reconcile().len(), 1, "the port's GS1 read");
        let later = engine::EngineOutcome {
            refused: outcome.refused,
            ..engine::EngineOutcome::default()
        };
        run.collect_attempt(&luma, later, false);
        let after = run.finish_blank(Vec::new(), Instant::now()).unwrap();
        assert!(after.merged.is_empty(), "{:?}", after.merged);
        assert!(walked(&luma, |_| true).merged.is_empty());
    }

    #[test]
    fn a_cancel_is_honoured_before_the_end_of_the_walk() {
        // the walk ends after the last attempt's cancel check: a cancel
        // raised by then is honoured first (every stage off here, so no
        // attempt checks it at all)
        let data = vec![255u8; 64 * 64];
        let planes = normalize(&ImageInput::luma8(&data, 64, 64), &Limits::default()).unwrap();
        let mut config = ScanConfig::full();
        (config.pyramid, config.direct, config.enhance, config.deep) = (false, false, false, false);
        let cancel = CancelToken::new();
        cancel.cancel();
        let err = run(&planes, &config, &cancel, None).unwrap_err();
        assert_eq!(err.code(), "QRS-005");
    }

    // ---- Run::reread ----

    #[test]
    fn the_re_read_locates_a_port_read_no_parse_of_the_attempt_carries() {
        // ECI 4 [A1]: rxing's port read signals a designator; the re-read at
        // its corners locates it — unless qr_grid's parsed read of the same
        // attempt carries the content already
        let luma = crate::rescue::test_symbols::from_segments(
            qrcode::Version::Normal(3),
            qrcode::EcLevel::M,
            |b| {
                b.push_eci_designator(4)?;
                b.push_byte_data(&[0xA1])
            },
        );
        let dims = (luma.width(), luma.height());
        let outcome = engine::decode_filtered(&luma, engine::FormatFilter::All);
        let cancel = CancelToken::new();
        let port: Vec<RawDetection> = outcome
            .detections
            .iter()
            .filter(|d| d.engine == EngineKind::Rxing)
            .cloned()
            .collect();
        let mut run = fresh_run(&cancel, dims);
        let mut reads = reads_of(&run, port.clone(), 0, dims);
        let mut refusals = Vec::new();
        run.reread(&luma, &mut reads, &mut refusals);
        assert_eq!(run.rereads, 1);
        assert!(refusals.is_empty());
        let (read, _) = &reads[0];
        assert_eq!(read.key.eci, eci_mark(4, 0));
        assert!(read.parsed && read.engines == vec![(EngineKind::Rxing, read.rank)]);
        assert!(
            read.geometry.corners.is_none(),
            "its geometry stays internal"
        );
        // carried by qr_grid's parse of the same attempt: no re-read spent
        let mut run = fresh_run(&cancel, dims);
        let mut reads = reads_of(&run, outcome.detections, 0, dims);
        run.reread(&luma, &mut reads, &mut refusals);
        assert_eq!(run.rereads, 0);
        // the scan's re-reads are bounded
        let mut run = fresh_run(&cancel, dims);
        run.rereads = MAX_REREADS;
        let mut reads = reads_of(&run, port, 0, dims);
        run.reread(&luma, &mut reads, &mut refusals);
        assert_eq!(reads[0].0.key.eci, EciEvidence::Signalled, "none left");
        assert_eq!(run.rereads, MAX_REREADS);
    }

    /// v1-M: ECI 1000000 (above the register) then byte "abc" — rxing's
    /// port signals a designator and reads "abc", the scanner's parser
    /// refuses the stream.
    fn eci_above_the_register_abc() -> LumaImage {
        let data = crate::rescue::test_symbols::stream(
            "0111 11001111 01000010 01000000 0100 00000011 01100001 01100010 01100011 0000",
        );
        crate::rescue::test_symbols::from_codewords(
            qrcode::Version::Normal(1),
            qrcode::EcLevel::M,
            &data,
        )
    }

    #[test]
    fn a_read_a_recorded_refusal_withholds_is_not_re_read() {
        // the port read of a refused symbol is withheld anyway — re-reading
        // it in every attempt would spend the scan's re-reads on one
        // malformed symbol. The grid's refusal is recorded (the port's
        // reading, at the grid's bounds); a later attempt's port read lies
        // inside: no re-read is spent on it
        let luma = eci_above_the_register_abc();
        let dims = (luma.width(), luma.height());
        let outcome = engine::decode_filtered(&luma, engine::FormatFilter::All);
        let [refusal] = &outcome.refused[..] else {
            panic!("the refused grid: {:?}", outcome.refused);
        };
        let port: Vec<RawDetection> = outcome
            .detections
            .into_iter()
            .filter(|d| d.engine == EngineKind::Rxing)
            .collect();
        assert!(
            !port.is_empty() && port.iter().all(|d| d.locate.is_some()),
            "the port's read is a re-read candidate: {port:?}"
        );
        let cancel = CancelToken::new();
        let mut run = fresh_run(&cancel, dims);
        run.store.refuse(refusal.clone(), 0);
        let mut reads = reads_of(&run, port.clone(), 1, dims);
        let mut refusals = Vec::new();
        run.reread(&luma, &mut reads, &mut refusals);
        assert_eq!(run.rereads, 0, "withheld anyway");
        assert!(refusals.is_empty() && reads.len() == port.len());
        // without that record, the re-read runs — and refuses it
        let mut run = fresh_run(&cancel, dims);
        let mut reads = reads_of(&run, port, 1, dims);
        run.reread(&luma, &mut reads, &mut refusals);
        assert_eq!(run.rereads, 1);
        assert_eq!(refusals.len(), 1, "{refusals:?}");
    }

    #[test]
    fn a_low_version_port_read_is_re_read_once_for_its_margin() {
        // v2-L, no ECI: rxing's port read has nothing to locate, but its
        // word's margin is unknown. One re-read at its corners measures it,
        // ⌊(10 − 2)/2⌋ − 0 = 4, and changes nothing else of the read
        let luma = crate::rescue::test_symbols::from_segments(
            qrcode::Version::Normal(2),
            qrcode::EcLevel::L,
            |b| b.push_byte_data(b"https://qrc-ai.com/v2l"),
        );
        let dims = (luma.width(), luma.height());
        let outcome = engine::decode_filtered(&luma, engine::FormatFilter::All);
        let port: Vec<RawDetection> = outcome
            .detections
            .iter()
            .filter(|d| d.engine == EngineKind::Rxing)
            .cloned()
            .collect();
        let cancel = CancelToken::new();
        let mut run = fresh_run(&cancel, dims);
        let mut reads = reads_of(&run, port.clone(), 0, dims);
        let before = reads[0].0.clone();
        let mut refusals = Vec::new();
        run.reread(&luma, &mut reads, &mut refusals);
        assert_eq!(run.rereads, 1);
        assert!(refusals.is_empty());
        let (read, _) = &reads[0];
        assert_eq!(read.margin, Margin::Known(4));
        assert_eq!(
            (&read.key, read.parsed, &read.segments),
            (&before.key, before.parsed, &before.segments)
        );
        // once per content: the next attempt's read of it is not re-read
        let mut again = reads_of(&run, port.clone(), 1, dims);
        run.reread(&luma, &mut again, &mut refusals);
        assert_eq!((run.rereads, again[0].0.margin), (1, Margin::Unknown));
        // qr_grid's read of the same attempt measured its own word: none spent
        let mut run = fresh_run(&cancel, dims);
        let mut reads = reads_of(&run, outcome.detections, 0, dims);
        run.reread(&luma, &mut reads, &mut refusals);
        assert_eq!(run.rereads, 0);
        // nor when the walk holds a read of the content with a known margin
        let mut run = fresh_run(&cancel, dims);
        let mut measured = before;
        measured.margin = Margin::Known(0);
        run.store.collect(measured);
        let mut reads = reads_of(&run, port, 1, dims);
        run.reread(&luma, &mut reads, &mut refusals);
        assert_eq!(run.rereads, 0);
    }

    #[test]
    fn a_symbol_refused_in_every_attempt_spends_no_re_read() {
        // the whole walk over that symbol: qr_grid refuses it wherever it
        // decodes it and the port reads it in every attempt — the refusal is
        // recorded before the attempt's re-reads, so none is spent on it
        let luma = eci_above_the_register_abc();
        let planes = normalize(
            &ImageInput::luma8(luma.data(), luma.width(), luma.height()),
            &Limits::default(),
        )
        .unwrap();
        let mut config = ScanConfig::full();
        config.budget_ms = None;
        let outcome = run(&planes, &config, &CancelToken::new(), None).unwrap();
        assert!(outcome.merged.is_empty(), "{:?}", outcome.merged);
        assert_eq!(outcome.rereads, 0, "{:?}", outcome.trace.stages);
        // refused at every attempt scale, one record
        assert_eq!(outcome.store.records(), 1, "{:?}", outcome.trace.stages);
    }

    /// A 100 px square at `x`.
    fn square_at(x: f32) -> [Point; 4] {
        [
            Point { x, y: 0.0 },
            Point {
                x: x + 100.0,
                y: 0.0,
            },
            Point {
                x: x + 100.0,
                y: 100.0,
            },
            Point { x, y: 100.0 },
        ]
    }

    #[test]
    fn only_a_parse_where_the_read_lies_carries_it() {
        // a parsed read of the attempt carries a port read only where it
        // contains it. ECI 4 [A1]: a parse of the same content made
        // elsewhere (another symbol) leaves the port read to its own
        // re-read, which locates it; a parse where the read lies carries it
        let luma = crate::rescue::test_symbols::from_segments(
            qrcode::Version::Normal(3),
            qrcode::EcLevel::M,
            |b| {
                b.push_eci_designator(4)?;
                b.push_byte_data(&[0xA1])
            },
        );
        let dims = (luma.width(), luma.height());
        let port: Vec<RawDetection> = engine::decode_filtered(&luma, engine::FormatFilter::All)
            .detections
            .into_iter()
            .filter(|d| d.engine == EngineKind::Rxing)
            .collect();
        let parse_at = |place: Option<[Point; 4]>| {
            let key = ContentKey {
                raw: vec![0xA1],
                eci: eci_mark(4, 0),
                fnc1: Fnc1::None,
            };
            let rank = Rank {
                attempt: 0,
                source: source::QR_GRID,
                index: 0,
            };
            let mut parse = Read::new(Symbology::QrCode, key, EngineKind::QrGrid, rank).at(place);
            parse.parsed = true;
            // a parse measures its own word: v3-M, no error, ⌊26/2⌋ = 13
            parse.margin = Margin::Known(13);
            (parse, None)
        };
        let cancel = CancelToken::new();
        let mut refusals = Vec::new();
        let mut run = fresh_run(&cancel, dims);
        let mut reads = reads_of(&run, port.clone(), 0, dims);
        reads.push(parse_at(Some(square_at(5_000.0))));
        run.reread(&luma, &mut reads, &mut refusals);
        assert_eq!(run.rereads, 1, "a parse elsewhere carries nothing");
        assert_eq!(reads[0].0.key.eci, eci_mark(4, 0), "located by its re-read");
        let mut run = fresh_run(&cancel, dims);
        let mut reads = reads_of(&run, port, 0, dims);
        let here = reads[0].0.location;
        reads.push(parse_at(here));
        run.reread(&luma, &mut reads, &mut refusals);
        assert_eq!(run.rereads, 0, "the parse where it lies carries it");
        assert!(refusals.is_empty());
    }

    /// v1-M: FNC1 in first position, then the GTIN element string
    /// 0109506000134352 in numeric mode, its data codewords at `corrupt`
    /// inverted after the RS parity was computed.
    fn fnc1_gtin_v1m(corrupt: &[usize]) -> LumaImage {
        let data = crate::rescue::test_symbols::stream(
            "0101 0001 0000010000 0000001010 1110110110 1001011000 0000001101 0110110011 0010 0000",
        );
        crate::rescue::test_symbols::from_corrupted_codewords(
            qrcode::Version::Normal(1),
            qrcode::EcLevel::M,
            &data,
            corrupt,
        )
    }

    #[test]
    fn a_port_read_a_parse_carries_is_still_re_read_for_its_margin() {
        // the grid reader's parse carries the port read's declarations and
        // measures its own word. Five corrected errors at v1-M leave that
        // word one error past the reserve (⌊(10 − 2)/2⌋ − 5 = −1): no read
        // of the content keeps a margin of zero or more, so the port read is
        // still re-read at its corners, for its margin only, once. Four
        // errors leave the parse a margin of zero: no re-read is spent.
        for (corrupt, margin, rereads) in [
            (&[6, 8, 10, 12, 14][..], -1, 1),
            (&[6, 8, 10, 12][..], 0, 0),
        ] {
            let luma = fnc1_gtin_v1m(corrupt);
            let dims = (luma.width(), luma.height());
            let outcome = engine::decode_filtered(&luma, engine::FormatFilter::All);
            let cancel = CancelToken::new();
            let mut run = fresh_run(&cancel, dims);
            let mut reads = reads_of(&run, outcome.detections, 0, dims);
            let [(port, Some(hint)), (parse, None)] = &reads[..] else {
                panic!("the port's read and the grid's: {reads:?}");
            };
            assert!(parse.parsed);
            assert_eq!(parse.margin, Margin::Known(margin), "{corrupt:?}");
            assert!(
                hint.declarations && port.key.fnc1 == Fnc1::First,
                "{hint:?}"
            );
            let before = port.clone();
            let mut refused = Vec::new();
            run.reread(&luma, &mut reads, &mut refused);
            assert!(refused.is_empty(), "{refused:?}");
            assert_eq!(run.rereads, rereads, "{corrupt:?}");
            let (port, _) = &reads[0];
            let measured = if rereads == 1 {
                Margin::Known(-1)
            } else {
                Margin::Unknown
            };
            assert_eq!(port.margin, measured, "{corrupt:?}");
            assert_eq!(
                (&port.key, port.parsed, &port.segments),
                (&before.key, before.parsed, &before.segments),
                "a margin re-read changes nothing else"
            );
        }
    }

    /// v3-M, ECI 4 then byte A1: rxing's port signals the designator.
    fn eci4_a1() -> LumaImage {
        crate::rescue::test_symbols::from_segments(
            qrcode::Version::Normal(3),
            qrcode::EcLevel::M,
            |b| {
                b.push_eci_designator(4)?;
                b.push_byte_data(&[0xA1])
            },
        )
    }

    #[test]
    fn an_unverified_re_read_spends_one_re_read_and_moves_on() {
        // 921:68: the port read's hint two modules off the symbol — nothing
        // verifies there: one re-read is spent and the read stays as read
        let luma = eci4_a1();
        let dims = (luma.width(), luma.height());
        let port: Vec<RawDetection> = engine::decode_filtered(&luma, engine::FormatFilter::All)
            .detections
            .into_iter()
            .filter(|d| d.engine == EngineKind::Rxing)
            .collect();
        let cancel = CancelToken::new();
        let mut run = fresh_run(&cancel, dims);
        let mut reads = reads_of(&run, port, 0, dims);
        let Some((_, Some(hint))) = reads.first_mut() else {
            panic!("the port's read is a re-read candidate");
        };
        for point in &mut hint.points {
            point.x += 12.0;
            point.y += 12.0;
        }
        let mut refusals = Vec::new();
        run.reread(&luma, &mut reads, &mut refusals);
        assert_eq!(run.rereads, 1);
        assert!(refusals.is_empty());
        assert_eq!(reads[0].0.key.eci, EciEvidence::Signalled);
        assert!(!reads[0].0.parsed);
    }

    #[test]
    fn a_located_re_read_is_not_repeated_for_its_negative_margin() {
        // 911:23: ECI 4 then A1 at v1-M, five codewords corrected — one past
        // the reserve, ⌊(10 − 2)/2⌋ − 5 = −1. The declarations re-read
        // locates the designator and measures that word: one re-read, the
        // margin measured once
        let data = crate::rescue::test_symbols::stream("0111 00000100 0100 00000001 10100001 0000");
        let luma = crate::rescue::test_symbols::from_corrupted_codewords(
            qrcode::Version::Normal(1),
            qrcode::EcLevel::M,
            &data,
            &[6, 8, 10, 12, 14],
        );
        let dims = (luma.width(), luma.height());
        let port: Vec<RawDetection> = engine::decode_filtered(&luma, engine::FormatFilter::All)
            .detections
            .into_iter()
            .filter(|d| d.engine == EngineKind::Rxing)
            .collect();
        let cancel = CancelToken::new();
        let mut run = fresh_run(&cancel, dims);
        let mut reads = reads_of(&run, port, 0, dims);
        assert!(
            matches!(&reads[..], [(_, Some(hint))] if hint.declarations),
            "{reads:?}"
        );
        let mut refusals = Vec::new();
        run.reread(&luma, &mut reads, &mut refusals);
        assert_eq!(run.rereads, 1);
        assert!(refusals.is_empty());
        let (read, _) = &reads[0];
        assert_eq!(read.key.eci, eci_mark(4, 0));
        assert_eq!(read.margin, Margin::Known(-1));
        assert!(run.margin_rereads.is_empty(), "no margin re-read");
    }

    #[test]
    fn a_margin_re_read_that_refuses_changes_nothing() {
        // 913:46: the port's read of the ECI-above-the-register symbol,
        // carried by a parse of its content where it lies, is re-read for its
        // margin only — at v1-M the stream it samples refuses, and a margin
        // re-read changes nothing: no read removed, no refusal recorded
        let luma = eci_above_the_register_abc();
        let dims = (luma.width(), luma.height());
        let port: Vec<RawDetection> = engine::decode_filtered(&luma, engine::FormatFilter::All)
            .detections
            .into_iter()
            .filter(|d| d.engine == EngineKind::Rxing)
            .collect();
        let cancel = CancelToken::new();
        let mut run = fresh_run(&cancel, dims);
        let mut reads = reads_of(&run, port, 0, dims);
        assert!(
            matches!(&reads[..], [(read, Some(hint))] if hint.declarations
                && read.key.eci == EciEvidence::Signalled),
            "{reads:?}"
        );
        let mut parse = Read::new(
            Symbology::QrCode,
            ContentKey {
                raw: b"abc".to_vec(),
                eci: eci_mark(3, 0),
                fnc1: Fnc1::None,
            },
            EngineKind::QrGrid,
            Rank {
                source: source::QR_GRID,
                ..Rank::default()
            },
        )
        .at(reads[0].0.location);
        parse.parsed = true;
        reads.push((parse, None));
        let mut refusals = Vec::new();
        run.reread(&luma, &mut reads, &mut refusals);
        assert_eq!(run.rereads, 1, "its margin re-read");
        assert_eq!(run.margin_rereads.len(), 1);
        assert!(refusals.is_empty(), "{refusals:?}");
        assert_eq!(reads.len(), 2, "nothing removed");
        assert_eq!(reads[0].0.key.eci, EciEvidence::Signalled);
    }

    #[test]
    fn a_re_read_learns_from_its_own_content_only() {
        // 943:62 · 958:66: a parse of other bytes where the port read lies
        // carries nothing, and a margin measured for other bytes measures
        // nothing — each content is asked about on its own
        let cancel = CancelToken::new();
        let mut run = fresh_run(&cancel, (400, 400));
        let at = square_at(100.0);
        let key = |raw: &[u8], eci| ContentKey {
            raw: raw.to_vec(),
            eci,
            fnc1: Fnc1::None,
        };
        let port = Read::new(
            Symbology::QrCode,
            key(b"abc", EciEvidence::Signalled),
            EngineKind::Rxing,
            Rank::default(),
        )
        .at(Some(at));
        let declarations = LocateHint {
            points: at,
            inverted: false,
            ec: EcLevel::L,
            versions: 1..=40,
            modifier: 2,
            declarations: true,
        };
        let mut other = Read::new(
            Symbology::QrCode,
            key(b"xyz", eci_mark(4, 0)),
            EngineKind::QrGrid,
            Rank {
                source: source::QR_GRID,
                ..Rank::default()
            },
        )
        .at(Some(at));
        other.parsed = true;
        other.margin = Margin::Known(0);
        let reads = vec![(port.clone(), Some(declarations.clone())), (other, None)];
        assert_eq!(
            run.reread_hint(&port, &declarations, &reads),
            Some(declarations.clone())
        );
        // a margin re-read: another content's earlier one leaves it to run
        let margin = LocateHint {
            versions: crate::engine::locate::MARGIN_VERSIONS,
            modifier: 1,
            declarations: false,
            ..declarations
        };
        let plain = Read::new(
            Symbology::QrCode,
            key(b"abc", EciEvidence::NoEci),
            EngineKind::Rxing,
            Rank::default(),
        )
        .at(Some(at));
        run.margin_rereads
            .push((Symbology::QrCode, key(b"xyz", EciEvidence::NoEci)));
        let alone = vec![(plain.clone(), Some(margin.clone()))];
        assert_eq!(
            run.reread_hint(&plain, &margin, &alone),
            Some(margin.clone())
        );
        // its own content's: none
        run.margin_rereads
            .push((Symbology::QrCode, key(b"abc", EciEvidence::NoEci)));
        assert_eq!(run.reread_hint(&plain, &margin, &alone), None);
    }

    // ---- LadderOutcome::fold_fallback ----

    #[test]
    fn a_folded_fallback_walk_adds_its_time_and_keeps_either_cut() {
        // 659:29: the two walks' times add up — whichever found the content
        let outcome = |total_ms, cut| LadderOutcome {
            merged: Vec::new(),
            contents: Vec::new(),
            store: ReadStore::default(),
            with_small_copy: None,
            rereads: 0,
            attempts: 0,
            found: false,
            aside: Vec::new(),
            without_margin: ReadStore::default(),
            kept: None,
            last: None,
            closer: None,
            grounds: None,
            finer: None,
            trace: PipelineTrace {
                stages: Vec::new(),
                engine_panics: 1,
                total_ms,
                budget_exhausted: Some(cut),
                saturation: Some(Saturation::default()),
                formats: None,
            },
        };
        let mut first = outcome(1.5, false);
        assert!(!first.fold_fallback(outcome(2.25, true)), "nothing found");
        assert_eq!(first.trace.total_ms, 3.75);
        assert_eq!(first.trace.engine_panics, 2);
        assert_eq!(first.trace.budget_exhausted, Some(true));
        let mut cut = outcome(4.0, true);
        cut.fold_fallback(outcome(0.5, false));
        assert_eq!(cut.trace.total_ms, 4.5);
        assert_eq!(cut.trace.budget_exhausted, Some(true));
    }

    // ---- Run::collect_attempt ----

    #[test]
    fn an_attempt_s_reads_and_refusals_are_placed_in_original_space() {
        // the ECI 26 GS1 symbol seen by an inverting attempt at half the
        // original size: the grid reader's read lies at the grid's corners
        // in original space, stamped with the attempt's photometry, and
        // lends them to the detection; a refusal of the attempt is recorded
        // at its place in original space
        let luma = eci26_gs1();
        let dims = (luma.width(), luma.height());
        let mut outcome = engine::decode_filtered(&luma, engine::FormatFilter::All);
        let grid = outcome
            .detections
            .iter()
            .find_map(|hit| hit.corners)
            .expect("the grid read");
        let elsewhere = [
            Point { x: 1.0, y: 2.0 },
            Point { x: 3.0, y: 2.0 },
            Point { x: 3.0, y: 4.0 },
            Point { x: 1.0, y: 4.0 },
        ];
        let zzz = ContentKey {
            raw: b"zzz".to_vec(),
            eci: EciEvidence::Signalled,
            fnc1: Fnc1::None,
        };
        outcome.refused.push(Refusal {
            port: Some(zzz.clone()),
            place: Some(elsewhere),
            grid: None,
        });
        let doubled = |corners: [Point; 4]| {
            corners.map(|p| Point {
                x: p.x * 2.0,
                y: p.y * 2.0,
            })
        };
        let cancel = CancelToken::new();
        let mut run = fresh_run(&cancel, (dims.0 * 2, dims.1 * 2));
        run.collect_attempt(&luma, outcome, true);
        let places: Vec<_> = run
            .store
            .seed(0)
            .refusals
            .into_iter()
            .filter(|refusal| refusal.port.as_ref() == Some(&zzz))
            .map(|refusal| refusal.place)
            .collect();
        assert_eq!(places, [Some(doubled(elsewhere))]);
        let found = run.store.reconcile();
        let [detection] = &found[..] else {
            panic!("one detection: {found:?}");
        };
        assert_eq!(detection.key.eci, eci_mark(26, 0), "the grid's parse");
        assert_eq!(detection.geometry.corners, Some((doubled(grid), true)));
    }

    // ---- Run::collect_rescue ----

    #[test]
    fn collect_rescue_dedupes_by_symbol_identity() {
        // `==` -> `!=` (dedup identity). Two candidates with identical
        // (version, ec, mask, inverts) collapse to one.
        let cancel = CancelToken::new();
        let mut run = fresh_run(&cancel, (100, 100));
        let twin = || crate::rescue::RescueCandidate {
            stream: engine::MaskedStream {
                bits: vec![0u8; 8],
                bit_len: 64,
            },
            corners: [Point { x: 5.0, y: 5.0 }; 4],
            pixel: crate::engine::occurrence::UNIT_PIXEL,
            version: 3,
            ec: EcLevel::Q,
            mask: 2,
            inverted: false,
            transposed: false,
        };
        run.collect_rescue(vec![twin(), twin()], (100, 100), false);
        assert_eq!(run.rescue_candidates.len(), 1, "`!=` keeps the duplicate");
        // the same identity at another place is a twin: another input
        let mut elsewhere = twin();
        elsewhere.corners = [Point { x: 60.0, y: 60.0 }; 4];
        run.collect_rescue(vec![elsewhere], (100, 100), false);
        assert_eq!(run.rescue_candidates.len(), 2, "a twin elsewhere is kept");
    }

    #[test]
    fn collect_rescue_rescales_corners_into_original_space() {
        // orig 200x100 over an attempt of 50x50 gives fx=4, fy=2
        // (deliberately distinct); a (10,10) corner must land at (40,20).
        let cancel = CancelToken::new();
        let mut run = fresh_run(&cancel, (200, 100));
        let candidate = crate::rescue::RescueCandidate {
            stream: engine::MaskedStream {
                bits: vec![0u8; 8],
                bit_len: 64,
            },
            corners: [Point { x: 10.0, y: 10.0 }; 4],
            pixel: crate::engine::occurrence::UNIT_PIXEL,
            version: 1,
            ec: EcLevel::M,
            mask: 0,
            inverted: false,
            transposed: false,
        };
        run.collect_rescue(vec![candidate], (50, 50), false);
        assert_eq!(run.rescue_candidates.len(), 1);
        let corner = run.rescue_candidates[0].corners[0];
        assert!((corner.x - 40.0).abs() < 1e-3, "{}", corner.x);
        assert!((corner.y - 20.0).abs() < 1e-3, "{}", corner.y);
    }

    #[test]
    fn collect_rescue_leaves_full_res_corners_untouched() {
        let cancel = CancelToken::new();
        let mut run = fresh_run(&cancel, (120, 90));
        let candidate = crate::rescue::RescueCandidate {
            stream: engine::MaskedStream {
                bits: vec![0u8; 8],
                bit_len: 64,
            },
            corners: [Point { x: 12.0, y: 7.0 }; 4],
            pixel: crate::engine::occurrence::UNIT_PIXEL,
            version: 1,
            ec: EcLevel::M,
            mask: 0,
            inverted: false,
            transposed: false,
        };
        run.collect_rescue(vec![candidate], (120, 90), false);
        let corner = run.rescue_candidates[0].corners[0];
        assert!((corner.x - 12.0).abs() < 1e-3 && (corner.y - 7.0).abs() < 1e-3);
    }

    // ---- Run::rescue_stage ----

    #[test]
    fn rescue_stage_counts_and_times_every_candidate() {
        // `tried += 1` -> `*=` (freezes at 0) + `ms * 1000` -> `+ 1000`.
        // Three version-0 candidates fail `rescue::attempt` at its 1..=40
        // range check (no parsing, no panic): each TRIED, none FOUND.
        let cancel = CancelToken::new();
        let luma = LumaImage::new(vec![255u8; 100 * 100], 100, 100);
        let dud = || crate::rescue::RescueCandidate {
            stream: engine::MaskedStream {
                bits: Vec::new(),
                bit_len: 0,
            },
            corners: [Point { x: 0.0, y: 0.0 }; 4],
            pixel: crate::engine::occurrence::UNIT_PIXEL,
            version: 0,
            ec: EcLevel::M,
            mask: 0,
            inverted: false,
            transposed: false,
        };
        let mut run = fresh_run(&cancel, (100, 100));
        run.rescue_candidates = vec![dud(), dud(), dud()];
        let mut stages = Vec::new();
        run.rescue_stage(&luma, &mut stages).unwrap();
        let rescue = stages
            .iter()
            .find(|s| s.stage == "rescue")
            .expect("rescue stage pushed");
        assert_eq!(rescue.transforms_tried, 3, "`*=` freezes tried at 0");
        assert_eq!(rescue.detections_found, 0);
        assert!(rescue.ms < 100.0, "`+ 1000` reads ~1000ms ({})", rescue.ms);
        // a walk that published something never runs it
        let mut run = fresh_run(&cancel, (100, 100));
        run.rescue_candidates = vec![dud()];
        let rank = Rank::default();
        let key = ContentKey {
            raw: b"x".to_vec(),
            eci: EciEvidence::NoEci,
            fnc1: Fnc1::None,
        };
        run.store
            .collect(Read::new(Symbology::QrCode, key, EngineKind::Rxing, rank));
        let mut stages = Vec::new();
        run.rescue_stage(&luma, &mut stages).unwrap();
        assert_eq!(stages.len(), 0);
    }

    #[test]
    fn rescue_stage_reports_a_real_recovery() {
        // `found += 1` -> `*=` (freezes at 0). The occluded fixture is
        // recovered ONLY by S5 rescue; with budget_ms None the walk is fully
        // deterministic (no wall-clock cut).
        let bytes = std::fs::read(format!(
            "{}/../../fixtures/degraded/logo-occluded-rescue.png",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap();
        let planes = normalize(&ImageInput::encoded(&bytes), &Limits::default()).unwrap();
        let mut config = ScanConfig::full();
        config.budget_ms = None;
        let outcome = run(&planes, &config, &CancelToken::new(), None).unwrap();
        assert_eq!(outcome.merged.len(), 1, "S5 recovers the occluded symbol");
        assert_eq!(outcome.merged[0].engines, vec![EngineKind::Rescue]);
        let rescue = outcome
            .trace
            .stages
            .iter()
            .find(|s| s.stage == "rescue")
            .expect("rescue stage ran");
        assert_eq!(rescue.detections_found, 1, "`*=` freezes found at 0");
        assert!(
            rescue.transforms_tried >= 1,
            "the winning candidate was tried"
        );
    }

    // ---- Run::stage ----

    #[test]
    fn stage_accumulates_raw_detections_found() {
        // `found_total += ..` -> `*=` (freezes at 0). A clean QR decodes,
        // so the deciding stage reports at least one raw hit.
        let bytes = qr_png("https://qrcode-ai.com/found-count-pin", 6);
        let planes = normalize(&ImageInput::encoded(&bytes), &Limits::default()).unwrap();
        let mut config = ScanConfig::full();
        config.budget_ms = None;
        let outcome = run(&planes, &config, &CancelToken::new(), None).unwrap();
        assert_eq!(outcome.merged.len(), 1);
        let found: u32 = outcome
            .trace
            .stages
            .iter()
            .map(|s| s.detections_found)
            .sum();
        assert!(
            found >= 1,
            "`*=` freezes every stage's detections_found at 0"
        );
    }

    #[test]
    fn the_trace_counts_every_hit_past_the_read_bound() {
        // one attempt delivering 65 distinct hits — the trace counts
        // all 65 (what `stage` adds to `detections_found`), 64 distinct
        // reads are reconciled (the 65th counted), at most 16 published
        let cancel = CancelToken::new();
        let img = LumaImage::new(vec![255u8; 64 * 64], 64, 64);
        let mut run = fresh_run(&cancel, (64, 64));
        let outcome = engine::EngineOutcome {
            detections: (0..65)
                .map(|i| {
                    RawDetection::qr(
                        format!("symbol-{i}").as_bytes(),
                        EciEvidence::NoEci,
                        Fnc1::None,
                        EngineKind::Rxing,
                    )
                })
                .collect(),
            ..engine::EngineOutcome::default()
        };
        assert_eq!(run.collect_attempt(&img, outcome, false), 65);
        assert_eq!(run.store.dropped, 1, "the 65th distinct read is counted");
        let walked = run.finish_blank(Vec::new(), Instant::now()).unwrap();
        assert_eq!(
            walked.merged.len(),
            crate::engine::reconcile::MAX_DETECTIONS
        );
    }

    #[test]
    fn stage_ms_stays_within_total_ms() {
        // stage `ms * 1000` -> `+ 1000` and total `ms * 1000` -> `+ 1000` /
        // `/ 1000`. Structural invariant: every stage is a sub-interval of
        // the whole run.
        let data = vec![255u8; 96 * 96];
        let planes = normalize(&ImageInput::luma8(&data, 96, 96), &Limits::default()).unwrap();
        let mut config = ScanConfig::full();
        config.budget_ms = None;
        let outcome = run(&planes, &config, &CancelToken::new(), None).unwrap();
        let total = outcome.trace.total_ms;
        assert!((0.0..1_000.0).contains(&total), "{total}");
        for s in &outcome.trace.stages {
            assert!(
                s.ms >= 0.0 && s.ms <= total,
                "stage {} ms {} must sit within total {}",
                s.stage,
                s.ms,
                total
            );
        }
    }

    // ---- LadderOutcome::fold_fallback ----

    #[test]
    fn the_fallback_walk_starts_from_the_first_walks_refusals() {
        // walk 1 refused "abc" (its port content); walk 2 reads only a port
        // read of it there, and a plain detection — the refused one is not
        // published, the plain one replaces the empty walk 1
        let cancel = CancelToken::new();
        let place = [
            Point { x: 0.0, y: 0.0 },
            Point { x: 100.0, y: 0.0 },
            Point { x: 100.0, y: 100.0 },
            Point { x: 0.0, y: 100.0 },
        ];
        let mut walk1 = fresh_run(&cancel, (100, 100));
        walk1.store.refuse(
            engine::Refusal {
                port: Some(ContentKey {
                    raw: b"abc".to_vec(),
                    eci: EciEvidence::Signalled,
                    fnc1: Fnc1::None,
                }),
                place: Some(place),
                grid: None,
            },
            0,
        );
        let mut first = walk1.finish_blank(Vec::new(), Instant::now()).unwrap();
        let mut walk2 = Run::new(&cancel, None, (100, 100), first.seed());
        let signalled = ContentKey {
            raw: b"abc".to_vec(),
            eci: EciEvidence::Signalled,
            fnc1: Fnc1::None,
        };
        let plain = ContentKey {
            raw: b"hello".to_vec(),
            eci: EciEvidence::NoEci,
            fnc1: Fnc1::None,
        };
        let rank = |index| Rank {
            attempt: 0,
            source: 0,
            index,
        };
        let at = Some([Point { x: 50.0, y: 50.0 }; 4]);
        walk2.store.collect(
            Read::new(
                Symbology::QrCode,
                signalled.clone(),
                EngineKind::Rxing,
                rank(0),
            )
            .at(at),
        );
        walk2.store.collect(Read::new(
            Symbology::QrCode,
            plain,
            EngineKind::Rxing,
            rank(1),
        ));
        let second = walk2.finish_blank(Vec::new(), Instant::now()).unwrap();
        assert_eq!(
            second.merged.len(),
            1,
            "the seed withholds the refused read"
        );
        assert!(first.fold_fallback(second));
        assert_eq!(first.merged.len(), 1);
        assert_eq!(first.merged[0].raw, b"hello");
        assert_eq!(first.contents[0].0.raw, b"hello", "aligned");
        // a walk-2 parse protecting that content keeps it: walk 2's own
        // seeded protection
        let mut walk1 = fresh_run(&cancel, (100, 100));
        walk1.store.refuse(
            engine::Refusal {
                port: Some(signalled.clone()),
                place: None,
                grid: None,
            },
            0,
        );
        let mut first = walk1.finish_blank(Vec::new(), Instant::now()).unwrap();
        let mut walk2 = Run::new(&cancel, None, (100, 100), first.seed());
        walk2.store.collect(Read::new(
            Symbology::QrCode,
            signalled,
            EngineKind::Rxing,
            rank(0),
        ));
        let mut located = Read::new(
            Symbology::QrCode,
            ContentKey {
                raw: b"abc".to_vec(),
                eci: eci_mark(26, 0),
                fnc1: Fnc1::None,
            },
            EngineKind::QrGrid,
            rank(1),
        );
        located.parsed = true;
        walk2.store.collect(located);
        let second = walk2.finish_blank(Vec::new(), Instant::now()).unwrap();
        assert!(first.fold_fallback(second));
        assert_eq!(
            first.merged[0].engines,
            vec![EngineKind::Rxing, EngineKind::QrGrid]
        );
    }

    #[test]
    fn a_fallback_read_made_outside_the_refused_symbol_stands() {
        // walk 1 refused "abc" at A; walk 2 reads it at A first, then at B
        // outside it — one folded read, which stands there. Folding the
        // fallback walk in keeps it: walk 2 already applied walk 1's
        // refusals and protection, place by place, so the fold needs no
        // guard of its own
        let cancel = CancelToken::new();
        let signalled = ContentKey {
            raw: b"abc".to_vec(),
            eci: EciEvidence::Signalled,
            fnc1: Fnc1::None,
        };
        let mut walk1 = fresh_run(&cancel, (400, 100));
        walk1.store.refuse(
            engine::Refusal {
                port: Some(signalled.clone()),
                place: Some(square_at(0.0)),
                grid: None,
            },
            0,
        );
        let mut first = walk1.finish_blank(Vec::new(), Instant::now()).unwrap();
        assert!(first.merged.is_empty());
        let mut walk2 = Run::new(&cancel, None, (400, 100), first.seed());
        for (attempt, x) in [(0, 1.0), (1, 250.0)] {
            let rank = Rank {
                attempt,
                source: source::RXING,
                index: 0,
            };
            walk2.store.collect(
                Read::new(
                    Symbology::QrCode,
                    signalled.clone(),
                    EngineKind::Rxing,
                    rank,
                )
                .at(Some(square_at(x))),
            );
        }
        let second = walk2.finish_blank(Vec::new(), Instant::now()).unwrap();
        assert_eq!(second.merged.len(), 1, "walk 2 publishes it");
        assert!(first.fold_fallback(second), "and the fold keeps it");
        assert_eq!(first.merged.len(), 1);
        assert_eq!(first.contents[0].0, signalled);
    }

    #[test]
    fn a_walk_the_deadline_cut_leaves_the_folded_trace_partial() {
        // a walk whose deadline already passed plans an attempt it cannot
        // run (no wall clock decides it): folded with another walk, the
        // trace says the report is partial, whichever of the two was cut
        let cancel = CancelToken::new();
        let blank = LumaImage::new(vec![255u8; 64 * 64], 64, 64);
        let walk = |late: bool| {
            let mut run = if late {
                late_run(&cancel, (64, 64))
            } else {
                fresh_run(&cancel, (64, 64))
            };
            let mut stages = Vec::new();
            let attempts = vec![Attempt::plain(|| blank.clone())];
            run.stage("direct", attempts, engine::FormatFilter::All, &mut stages)
                .unwrap();
            run.finish_blank(stages, Instant::now()).unwrap()
        };
        for (first_cut, second_cut) in [(false, true), (true, false), (false, false), (true, true)]
        {
            let mut first = walk(first_cut);
            let second = walk(second_cut);
            assert_eq!(
                (first.trace.budget_exhausted, second.trace.budget_exhausted),
                (Some(first_cut), Some(second_cut))
            );
            assert!(!first.fold_fallback(second), "a blank plane: nothing found");
            assert_eq!(
                first.trace.budget_exhausted,
                Some(first_cut || second_cut),
                "first walk cut {first_cut}, second walk cut {second_cut}"
            );
            assert_eq!(first.trace.stages.len(), 2, "both walks stay in the trace");
        }
    }

    // ---- deep_attempts ----

    #[test]
    fn deep_attempts_full_res_grid_uses_the_stretch_variant() {
        // delete `!`. The (size=None, stretch=false) grid combo is SKIPPED
        // (it duplicates the S3 otsu/invert at full res); only (None,
        // stretch=true) survives. The lone inverting full-res grid attempt
        // must therefore build invert(contrast_stretch(luma)).
        let side = 64u32;
        let mut data = vec![0u8; (side * side) as usize];
        for (i, px) in data.iter_mut().enumerate() {
            *px = if i % 2 == 0 { 60 } else { 190 }; // bimodal, NOT full range
        }
        let luma = LumaImage::new(data, side, side);
        let attempts = deep_attempts(&luma, side);
        let inverting: Vec<&Attempt<'_>> = attempts.iter().filter(|a| a.inverts).collect();
        assert_eq!(
            inverting.len(),
            1,
            "one inverting full-res grid combo survives"
        );
        let got = (inverting[0].build)();
        let expected = transform::invert(&transform::contrast_stretch(&luma));
        assert_eq!(got.data(), expected.data());
    }

    // ---- run: stage gating + early exit ----

    #[test]
    fn pyramid_skipped_when_image_not_larger_than_pyramid_side() {
        // `>` -> `==`/`>=`. longest == pyramid_side means downscaling to
        // pyramid_side is a no-op, so the strict `>` skips the pyramid.
        let data = vec![255u8; 128 * 128];
        let planes = normalize(&ImageInput::luma8(&data, 128, 128), &Limits::default()).unwrap();
        let mut config = ScanConfig::full();
        config.pyramid_side = 128; // == longest
        config.budget_ms = None;
        let outcome = run(&planes, &config, &CancelToken::new(), None).unwrap();
        assert!(
            !stage_names(&outcome).contains(&"pyramid"),
            "{:?}",
            stage_names(&outcome)
        );
    }

    #[test]
    fn pyramid_runs_when_image_exceeds_pyramid_side() {
        // the gate's `run.admit()` replaced by `false`: with an available
        // budget the pyramid MUST run on an oversized image.
        let data = vec![255u8; 700 * 700];
        let planes = normalize(&ImageInput::luma8(&data, 700, 700), &Limits::default()).unwrap();
        let mut config = ScanConfig::full(); // pyramid_side = 512
        config.budget_ms = None;
        let outcome = run(&planes, &config, &CancelToken::new(), None).unwrap();
        assert_eq!(stage_names(&outcome).first().copied(), Some("pyramid"));
    }

    /// A page with a code that a reader has half a square off, on three of its
    /// corners.
    fn read_beside_its_corners(run: &mut Run<'_>, symbology: Symbology) -> LumaImage {
        let planes = normalize(
            &ImageInput::encoded(&qr_png("late", 20)),
            &Limits::default(),
        );
        let place = [(90.0, 80.0), (500.0, 90.0), (490.0, 490.0), (80.0, 500.0)];
        let place = place.map(|(x, y)| Point { x, y });
        let rank = Rank::default();
        let key = ContentKey {
            raw: b"late".to_vec(),
            eci: EciEvidence::NoEci,
            fnc1: Fnc1::None,
        };
        let mut read = Read::new(symbology, key, EngineKind::Rxing, rank);
        read.observations = vec![Observation {
            footprint: Footprint::candidate(Kind::Quad, place.to_vec(), EngineKind::Rxing),
            rank,
            side: 580,
        }];
        run.store.collect(read);
        planes.unwrap().luma
    }

    fn place(outcome: &[MergedDetection]) -> Vec<(f32, f32)> {
        let points = outcome[0].occurrences[0].points.iter();
        points.map(|p| (p.x, p.y)).collect()
    }

    /// The side of a cell of a sheet, in pixels: a code of the version 1 with
    /// its quiet zone, four pixels a square.
    const CELL: u16 = 116;

    /// A sheet of so many codes, ten in a row, read row by row: a reader has each
    /// of them half a square off, on three of its corners. They say `texts`
    /// contents in turn.
    fn sheet_read_beside_its_corners(run: &mut Run<'_>, codes: u16, texts: u16) -> LumaImage {
        let code = qr_png("late", 4);
        let code = normalize(&ImageInput::encoded(&code), &Limits::default());
        let code = code.unwrap().luma;
        assert_eq!((code.width(), code.height()), (116, 116));
        let (wide, high) = (codes.min(10) * CELL, codes.div_ceil(10) * CELL);
        let [side, across] = [CELL, wide].map(usize::from);
        let mut sheet = vec![255; across * usize::from(high)];
        for cell in 0..codes {
            let (x, y) = (cell % 10 * CELL, cell / 10 * CELL);
            let rows = sheet.chunks_mut(across).skip(usize::from(y));
            for (row, own) in rows.zip(code.data().chunks(side)) {
                row[usize::from(x)..][..side].copy_from_slice(own);
            }
        }
        for text in 0..texts.min(codes) {
            let key = ContentKey {
                raw: format!("late {text}").into_bytes(),
                eci: EciEvidence::NoEci,
                fnc1: Fnc1::None,
            };
            let rank = |cell: u16| Rank {
                index: u32::from(cell),
                ..Rank::default()
            };
            let mut read = Read::new(Symbology::QrCode, key, EngineKind::Rxing, rank(text));
            read.geometry.stream = Some((None, 1, EcLevel::Q, 0));
            let observed = (text..codes).step_by(usize::from(texts));
            let observed = observed.map(|cell| Observation {
                footprint: Footprint::candidate(Kind::Quad, beside(cell), EngineKind::Rxing),
                rank: rank(cell),
                side: 1160,
            });
            read.observations = observed.collect();
            run.store.collect(read);
        }
        LumaImage::new(sheet, u32::from(wide), u32::from(high))
    }

    fn in_cell(cell: u16, place: [(f32, f32); 4]) -> Vec<Point> {
        let corner = [cell % 10, cell / 10].map(|at| f32::from(at * CELL));
        let place = place.map(|(x, y)| Point {
            x: corner[0] + x,
            y: corner[1] + y,
        });
        place.to_vec()
    }

    /// Where the reader has the code of a cell.
    fn beside(cell: u16) -> Vec<Point> {
        let place = [(18.0, 16.0), (100.0, 18.0), (98.0, 98.0), (16.0, 100.0)];
        in_cell(cell, place)
    }

    /// The cells of a sheet of so many codes whose code is laid where it is
    /// drawn. The others are where the reader has them.
    fn cells_laid(outcome: &[MergedDetection], codes: u16) -> Vec<u16> {
        let drawn = [(16.0, 16.0), (100.0, 16.0), (100.0, 100.0), (16.0, 100.0)];
        let copies = outcome.iter().flat_map(|one| &one.occurrences);
        let copies: Vec<&Vec<Point>> = copies.map(|copy| &copy.points).collect();
        let (laid, left): (Vec<u16>, Vec<u16>) =
            (0..codes).partition(|cell| copies.contains(&&in_cell(*cell, drawn)));
        assert_eq!(copies.len(), usize::from(codes));
        assert!(left.iter().all(|cell| copies.contains(&&beside(*cell))));
        laid
    }

    #[test]
    fn the_outline_of_a_code_is_laid_on_the_picture_and_no_other_symbol_is() {
        let cancel = CancelToken::new();
        let read = [(90.0, 80.0), (500.0, 90.0), (490.0, 490.0), (80.0, 500.0)];
        let drawn = [(80.0, 80.0), (500.0, 80.0), (500.0, 500.0), (80.0, 500.0)];
        for deadline in [None, Some(Instant::now())] {
            // the patterns of another kind of symbol are others
            for (symbology, laid) in [(Symbology::QrCode, drawn), (Symbology::DataMatrix, read)] {
                let mut run = fresh_run(&cancel, (580, 580));
                run.deadline = deadline;
                let page = read_beside_its_corners(&mut run, symbology);
                let ended = run.finish(Vec::new(), Instant::now(), &page, None).unwrap();
                assert_eq!(place(&ended.merged), laid);
                assert_eq!(ended.trace.budget_exhausted, Some(false));
            }
        }
    }

    /// The outlines of the first codes that were read are laid whatever the
    /// deadline. Only a page of many codes says that it was cut there.
    #[test]
    fn the_first_codes_have_their_outline_whatever_the_deadline() {
        let cancel = CancelToken::new();
        let ended = |codes, texts, deadline| {
            let mut run = fresh_run(&cancel, (1160, 1160));
            run.deadline = deadline;
            let page = sheet_read_beside_its_corners(&mut run, codes, texts);
            let ended = run.finish(Vec::new(), Instant::now(), &page, None).unwrap();
            (
                cells_laid(&ended.merged, codes),
                ended.trace.budget_exhausted,
            )
        };
        let all = |codes| (0..codes).collect::<Vec<u16>>();
        for deadline in [None, Some(Instant::now())] {
            for texts in [1, 3] {
                assert_eq!(ended(3, texts, deadline), (all(3), Some(false)));
            }
        }
        assert_eq!(ended(100, 10, None), (all(100), Some(false)));
        // past the deadline: the ones that were read first, whatever they say
        let (laid, is_cut) = ended(100, 10, Some(Instant::now()));
        assert!((20..60).contains(&laid.len()), "{laid:?}");
        assert!(
            laid.iter().copied().eq((0..100).take(laid.len())),
            "{laid:?}"
        );
        assert_eq!(is_cut, Some(true));
        // as many of them whatever else is read
        assert_eq!(ended(80, 8, Some(Instant::now())), (laid, Some(true)));
    }

    #[test]
    fn a_cancelled_scan_lays_no_outline() {
        let cancel = CancelToken::new();
        let mut run = fresh_run(&cancel, (1160, 1160));
        let page = sheet_read_beside_its_corners(&mut run, 3, 3);
        assert_eq!(
            cells_laid(&run.published(&page).unwrap().merged, 3),
            [0, 1, 2]
        );
        cancel.cancel();
        let ended = run.published(&page);
        assert!(matches!(ended, Err(ScanError::Cancelled)), "{ended:?}");
    }

    #[test]
    fn a_small_copy_published_past_the_deadline_says_so() {
        let cancel = CancelToken::new();
        let late = Some(Instant::now());
        for (codes, deadline, said) in [(100, None, false), (3, late, false), (100, late, true)] {
            let mut run = fresh_run(&cancel, (1160, 1160));
            let page = sheet_read_beside_its_corners(&mut run, codes, 10);
            run.deadline = deadline;
            let published = run.published(&page).unwrap();
            let mut outcome = fresh_run(&cancel, (1160, 1160))
                .finish(Vec::new(), Instant::now(), &page, None)
                .unwrap();
            outcome.with_small_copy = Some((published, run.store));
            // what nobody asks for cuts nothing
            assert_eq!(outcome.trace.budget_exhausted, Some(false));
            assert!(outcome.adopt_small_copy());
            assert_eq!(outcome.trace.budget_exhausted, Some(said));
        }
    }

    #[test]
    fn a_later_look_published_past_the_deadline_says_so() {
        let cancel = CancelToken::new();
        let late = Some(Instant::now());
        for (codes, deadline, said) in [(100, None, false), (3, late, false), (100, late, true)] {
            let mut unread = fresh_run(&cancel, (1160, 1160));
            let page = sheet_read_beside_its_corners(&mut unread, codes, 10);
            let mut outcome = fresh_run(&cancel, (1160, 1160))
                .finish(Vec::new(), Instant::now(), &page, None)
                .unwrap();
            assert_eq!(outcome.trace.budget_exhausted, Some(false));
            let is_new = outcome.look(0, &page, &cancel, deadline, |run| {
                sheet_read_beside_its_corners(run, codes, 10);
                Ok(1)
            });
            assert!(is_new.unwrap(), "a first detection");
            assert_eq!(outcome.trace.budget_exhausted, Some(said));
        }
    }

    #[test]
    fn a_small_copy_follows_the_cancellation_and_not_the_deadline() {
        let png = qr_png("late", 20);
        let page = normalize(&ImageInput::encoded(&png), &Limits::default())
            .unwrap()
            .luma;
        let cancel = CancelToken::new();
        let family = engine::FormatFilter::QrFamily;
        // late, it reads its count of pixels all the same, and nothing says
        // that the deadline cut the walk
        let mut late = fresh_run(&cancel, (page.width(), page.height()));
        late.deadline = Some(Instant::now());
        let mut stages = Vec::new();
        let added = late.small_copy(&page, family, &page, &mut stages).unwrap();
        let (added, _) = added.expect("the code");
        assert_eq!(added.merged.len(), 1);
        assert_eq!(added.contents[0].0.raw, b"late");
        assert!(!late.cut);
        assert_eq!(stages.len(), 1);
        assert_eq!(
            (stages[0].stage.as_str(), stages[0].transforms_tried),
            ("small", 1)
        );
        // what it read is not the walk's
        assert!(!late.store.found());
        assert_eq!(late.rereads, 0);
        // cancelled, it reads nothing
        cancel.cancel();
        let end = late.small_copy(&page, family, &page, &mut stages);
        assert!(matches!(end, Err(ScanError::Cancelled)));
        assert_eq!(stages.len(), 1, "no other pass ran");
    }

    /// What a look along bars on a slant read counts for nothing there: here the one
    /// of the walk over the other background, before this one of a single stage.
    #[test]
    #[cfg(feature = "engine-rxing")]
    fn a_walk_of_one_stage_reads_its_small_copy_whatever_was_set_aside() {
        let png = qr_png("small", 20);
        let page = normalize(&ImageInput::encoded(&png), &Limits::default())
            .unwrap()
            .luma;
        let key = ContentKey {
            raw: b"4006381333931".to_vec(),
            eci: EciEvidence::NoEci,
            fnc1: Fnc1::None,
        };
        let rank = Rank {
            attempt: 0,
            source: 0,
            index: 0,
        };
        let aside = Read::new(Symbology::Ean13, key, EngineKind::Rxing, rank);
        let cancel = CancelToken::new();
        for (is_aside, reads) in [(true, true), (false, false)] {
            let mut run = fresh_run(&cancel, (page.width(), page.height()));
            if is_aside {
                run.store = ReadStore::seeded(Seed {
                    aside: vec![aside.clone()],
                    ..Seed::default()
                });
            } else {
                run.store.collect(aside.clone());
            }
            let stage = StageTrace {
                stage: "pyramid".to_owned(),
                transforms_tried: 1,
                ms: 0.0,
                detections_found: 0,
            };
            let small = Some((&page, engine::FormatFilter::QrFamily));
            let mut outcome = run
                .finish(vec![stage], Instant::now(), &page, small)
                .unwrap();
            assert_eq!(outcome.is_bare(), is_aside);
            assert_eq!(outcome.merged.len(), 1);
            assert_eq!(outcome.adopt_small_copy(), reads);
            assert_eq!(outcome.merged.len(), 1 + usize::from(reads));
            assert!(!outcome.is_bare());
        }
    }

    #[test]
    fn a_small_copy_measures_the_margins_of_its_own_reads() {
        // v2-L, light on dark, which the port alone reads. The walk has read
        // the same content past the reserve and has spent its margin re-read
        // of it: it is refused, and a read of unknown margin would be too
        let text = b"https://qrc-ai.com/v2l";
        let code = crate::rescue::test_symbols::from_segments(
            qrcode::Version::Normal(2),
            qrcode::EcLevel::L,
            |b| b.push_byte_data(text),
        );
        let (width, height) = (code.width(), code.height());
        let light = code.data().iter().map(|v| 255 - v).collect();
        let page = LumaImage::new(light, width, height);
        let key = ContentKey {
            raw: text.to_vec(),
            eci: EciEvidence::NoEci,
            fnc1: Fnc1::None,
        };
        let cancel = CancelToken::new();
        let mut run = fresh_run(&cancel, (width, height));
        let rank = Rank {
            attempt: run.next_attempt(),
            ..Rank::default()
        };
        let engine = EngineKind::Rxing;
        let mut past = Read::new(Symbology::QrCode, key.clone(), engine, rank);
        past.margin = Margin::Known(-1);
        run.store.collect(past);
        run.rereads = 1;
        run.margin_rereads.push((Symbology::QrCode, key));
        assert!(run.published(&page).unwrap().merged.is_empty(), "refused");
        let family = engine::FormatFilter::QrFamily;
        let added = run.small_copy(&page, family, &page, &mut Vec::new());
        let (added, store) = added.unwrap().expect("its own margin keeps the content");
        assert_eq!(added.merged.len(), 1);
        assert_eq!(added.merged[0].engines, [EngineKind::Rxing]);
        assert_eq!(added.contents[0].0.raw, text);
        assert!(store.reads_a_qr_code(), "its reads come with it");
        // and the walk is as it was
        assert_eq!((run.rereads, run.margin_rereads.len()), (1, 1));
        assert!(run.published(&page).unwrap().merged.is_empty());
    }

    #[test]
    fn a_look_around_never_takes_back_what_the_walk_published() {
        // v1-L with three corrupted codewords: read, its word is one error
        // past the reserve and the acceptance refuses the content. The walk
        // has read it before, at a size that measured neither its margin nor
        // its place
        let data =
            crate::rescue::test_symbols::stream("0100 00000011 01100001 01100010 01100011 0000");
        let page = crate::rescue::test_symbols::from_corrupted_codewords(
            qrcode::Version::Normal(1),
            qrcode::EcLevel::L,
            &data,
            &[0, 2, 4],
        );
        let dims = (page.width(), page.height());
        let cancel = CancelToken::new();
        let read_before = || {
            let mut run = fresh_run(&cancel, dims);
            let rank = Rank {
                attempt: run.next_attempt(),
                ..Rank::default()
            };
            let key = ContentKey {
                raw: b"abc".to_vec(),
                eci: EciEvidence::NoEci,
                fnc1: Fnc1::None,
            };
            let engine = EngineKind::Rxing;
            run.store
                .collect(Read::new(Symbology::QrCode, key, engine, rank));
            run
        };
        let texts = |run: &Run<'_>| -> Vec<String> {
            let merged = run.published(&page).unwrap().merged;
            merged.into_iter().map(|d| d.text).collect()
        };
        let family = engine::FormatFilter::QrFamily;

        // the pass on its own withdraws it
        let mut run = read_before();
        assert_eq!(texts(&run), ["abc"]);
        let pass = vec![Attempt::plain(|| page.clone())];
        run.stage("direct", pass, family, &mut Vec::new()).unwrap();
        assert_eq!(texts(&run), Vec::<String>::new());

        // the look keeps it, and leaves nothing to the end of the walk
        let mut run = read_before();
        let mut stages = Vec::new();
        run.look_around(&page, Some(family), 1, &mut stages)
            .unwrap();
        assert_eq!(texts(&run), ["abc"]);
        assert!(run.rescue_candidates.is_empty());
        assert_eq!(stages[0].transforms_tried, 1);
        assert!(stages[0].detections_found > 0, "{stages:?}");
    }

    #[test]
    fn a_look_around_follows_the_deadline_and_the_cancellation() {
        let code = crate::rescue::test_symbols::from_segments(
            qrcode::Version::Normal(2),
            qrcode::EcLevel::L,
            |b| b.push_byte_data(b"https://qrc-ai.com/v2l"),
        );
        let dims = (code.width(), code.height());
        let family = Some(engine::FormatFilter::QrFamily);
        // a planned unit like any other: past the deadline it does not run,
        // and the walk says that it was cut
        let cancel = CancelToken::new();
        let mut run = late_run(&cancel, dims);
        let mut stages = Vec::new();
        run.look_around(&code, family, 0, &mut stages).unwrap();
        assert_eq!((stages.len(), stages[0].transforms_tried), (1, 0));
        assert!(run.cut && !run.store.found());
        // in time it reads, and the direct stage counts its work and its time
        let mut run = fresh_run(&cancel, dims);
        let mut stages = vec![StageTrace {
            stage: "direct".to_owned(),
            transforms_tried: 1,
            ms: 1_000_000.0,
            detections_found: 1,
        }];
        let started = Instant::now();
        run.look_around(&code, family, 0, &mut stages).unwrap();
        let most = 1_000_000.0 + started.elapsed().as_secs_f64() * 1_000.0;
        assert!(!run.cut && run.store.found());
        assert_eq!((stages.len(), stages[0].transforms_tried), (1, 2));
        assert!(stages[0].detections_found > 1, "{stages:?}");
        assert!(
            (1_000_000.0..=most).contains(&stages[0].ms),
            "{stages:?}, {most} ms at most"
        );
        // with fewer codes read than it asks for, it is not planned at all
        let mut run = late_run(&cancel, dims);
        run.look_around(&code, family, 1, &mut Vec::new()).unwrap();
        assert!(!run.cut);
        // and once cancelled, the walk ends there
        cancel.cancel();
        let ended = fresh_run(&cancel, dims).look_around(&code, family, 0, &mut Vec::new());
        assert!(matches!(ended, Err(ScanError::Cancelled)), "{ended:?}");
    }

    /// A Code 128 of 8 px a module, as a walk over its small copy reads it,
    /// and a QR Code of 3 px a module below it: the page and the QR Code's
    /// text.
    #[cfg(feature = "engine-rxing")]
    fn small_code_under_a_barcode() -> (LumaImage, &'static str) {
        let url = "https://qrcode-ai.com/under";
        let bars =
            image::load_from_memory(include_bytes!("../../../fixtures/symbology/code128.png"))
                .unwrap()
                .to_luma8();
        let (width, height) = (bars.width() * 4, bars.height() * 4);
        let bars =
            image::imageops::resize(&bars, width, height, image::imageops::FilterType::Nearest);
        let code = qrcode::QrCode::new(url)
            .unwrap()
            .render::<image::Luma<u8>>()
            .module_dimensions(3, 3)
            .build();
        let mut page = image::GrayImage::from_pixel(width, height + 200, image::Luma([255]));
        image::imageops::replace(&mut page, &bars, 0, 0);
        image::imageops::replace(&mut page, &code, 60, i64::from(height) + 20);
        (LumaImage::new(page.into_raw(), width, height + 200), url)
    }

    #[cfg(feature = "engine-rxing")]
    #[test]
    fn what_stands_beside_a_barcode_is_read_within_the_deadline_and_the_cancellation() {
        let (page, url) = small_code_under_a_barcode();
        let config = ScanConfig::fast();
        let reads = StageFormats::of(&config);
        let dims = (page.width(), page.height());
        let cancel = CancelToken::new();
        // a run whose pyramid has read the barcode, then given `deadline`
        let read_before = |late: bool| {
            let mut run = fresh_run(&cancel, dims);
            let mut stages = Vec::new();
            let side = config.pyramid_side;
            let copy = vec![Attempt::plain(|| transform::downscale_to(&page, side))];
            run.stage("pyramid", copy, reads.every, &mut stages)
                .unwrap();
            assert!(run.store.settled() && !run.store.reads_a_qr_code());
            if late {
                run.deadline = Some(Instant::now());
            }
            (run, stages)
        };
        let texts = |run: &Run<'_>| -> Vec<String> {
            let merged = run.published(&page).unwrap().merged;
            merged.into_iter().map(|d| d.text).collect()
        };
        // in time, the finder patterns are seen and the plane read
        let (mut run, mut stages) = read_before(false);
        run.read_beside(&page, &reads, &config, &mut stages)
            .unwrap();
        assert_eq!(stages.len(), 2, "{stages:?}");
        assert_eq!(
            (stages[1].stage.as_str(), stages[1].transforms_tried),
            ("direct", 1)
        );
        let found = texts(&run);
        assert!(found.len() == 2 && found.iter().any(|text| text == url));
        assert!(!run.cut && run.rescue_candidates.is_empty());
        // past the deadline nothing is asked, and nothing planned is cut
        let (mut run, mut stages) = read_before(true);
        run.read_beside(&page, &reads, &config, &mut stages)
            .unwrap();
        assert_eq!((stages.len(), texts(&run).len(), run.cut), (1, 1, false));
        // a walk without a direct stage has none here either, nor has the
        // walk of a camera, whose next picture is its second look
        let mut without = config.clone();
        without.direct = false;
        for config in [without, ScanConfig::frame()] {
            let (mut run, mut stages) = read_before(false);
            run.read_beside(&page, &reads, &config, &mut stages)
                .unwrap();
            assert_eq!(stages.len(), 1);
        }
        // and once cancelled, the walk ends there
        let (mut run, mut stages) = read_before(false);
        cancel.cancel();
        let ended = run.read_beside(&page, &reads, &config, &mut stages);
        assert!(matches!(ended, Err(ScanError::Cancelled)), "{ended:?}");
    }

    #[cfg(feature = "engine-rxing")]
    #[test]
    fn bars_beside_a_barcode_are_read_once_and_its_own_are_not() {
        // bars of 2 px a module, which the copy of a page this wide may not
        // tell apart: along the rows, then along the columns
        let bars =
            image::load_from_memory(include_bytes!("../../../fixtures/symbology/code128.png"))
                .unwrap()
                .to_luma8();
        for upright in [true, false] {
            let turned = image::imageops::rotate90(&bars);
            let bars = if upright { &bars } else { &turned };
            let page = |tops: &[i64]| {
                let mut page = image::GrayImage::from_pixel(1600, 1600, image::Luma([255]));
                for &top in tops {
                    let (x, y) = if upright { (500, top) } else { (top, 500) };
                    image::imageops::replace(&mut page, bars, x, y);
                }
                LumaImage::new(page.into_raw(), 1600, 1600)
            };
            let (alone, two) = (page(&[300]), page(&[300, 900]));
            let config = ScanConfig::fast();
            let reads = StageFormats::of(&config);
            let cancel = CancelToken::new();
            // the stages after a walk that read the first barcode alone, on a
            // picture `times` as large as the plane, looked at `plane`
            let stages = |times: u32, first: &str, plane: &LumaImage| {
                let mut run = fresh_run(&cancel, (1600 * times, 1600 * times));
                let mut stages = Vec::new();
                let own = vec![Attempt::plain(|| alone.clone())];
                run.stage(first, own, reads.every, &mut stages).unwrap();
                let (places, every) = run.store.places();
                assert!(every && !places.is_empty(), "{places:?}");
                run.read_beside(plane, &reads, &config, &mut stages)
                    .unwrap();
                stages.into_iter().map(|s| s.stage).collect::<Vec<_>>()
            };
            for times in [1, 3] {
                let context = format!("upright {upright}, {times} times");
                assert_eq!(stages(times, "pyramid", &alone), ["pyramid"], "{context}");
                assert_eq!(
                    stages(times, "pyramid", &two),
                    ["pyramid", "direct"],
                    "{context}"
                );
                // a walk that has read the plane for them reads it once
                assert_eq!(stages(times, "direct", &two), ["direct"], "{context}");
            }
            // without the place of the first, its own bars would show
            assert!(crate::beside::shows_bars(&alone, &[], 1600.0 / 512.0));
        }
    }

    #[cfg(feature = "engine-rxing")]
    #[test]
    fn finder_patterns_the_copy_tells_apart_are_left_to_it() {
        let bars =
            image::load_from_memory(include_bytes!("../../../fixtures/symbology/code128.png"))
                .unwrap()
                .to_luma8();
        let config = ScanConfig::fast();
        let reads = StageFormats::of(&config);
        let cancel = CancelToken::new();
        // a plane twice the side of the copy: modules of 6 pixels at most
        for (module, read) in [(4, true), (8, false)] {
            let mut page = image::GrayImage::from_pixel(1024, 1024, image::Luma([255]));
            image::imageops::replace(&mut page, &bars, 300, 100);
            for left in [200, 600] {
                let own = image::GrayImage::from_fn(7 * module, 7 * module, |x, y| {
                    let far = (x / module).abs_diff(3).max((y / module).abs_diff(3));
                    image::Luma([if far == 2 { 255 } else { 0 }])
                });
                image::imageops::replace(&mut page, &own, left, 700);
            }
            let page = LumaImage::new(page.into_raw(), 1024, 1024);
            let mut run = fresh_run(&cancel, (1024, 1024));
            let mut stages = Vec::new();
            let own = vec![Attempt::plain(|| page.clone())];
            run.stage("pyramid", own, reads.every, &mut stages).unwrap();
            assert!(run.store.places().1 && !run.store.places().0.is_empty());
            run.read_beside(&page, &reads, &config, &mut stages)
                .unwrap();
            let read_again = stages.iter().any(|stage| stage.stage == "direct");
            assert_eq!((stages.len() == 2, read_again), (read, read), "{module}");
        }
    }

    #[cfg(feature = "engine-rxing")]
    #[test]
    fn what_stands_beside_a_barcode_is_read_for_the_listed_symbologies_alone() {
        let (page, url) = small_code_under_a_barcode();
        let planes = SourcePlanes::luma_only(page);
        let names = |formats: Vec<Symbology>| -> (Vec<Symbology>, Vec<String>) {
            let mut config = ScanConfig::fast();
            config.budget_ms = None;
            config.formats = formats;
            let outcome = run(&planes, &config, &CancelToken::new(), None).unwrap();
            (
                outcome.merged.iter().map(|d| d.symbology).collect(),
                stage_names(&outcome)
                    .into_iter()
                    .map(str::to_owned)
                    .collect(),
            )
        };
        let (both, code, qr) = (Vec::new(), Symbology::Code128, Symbology::QrCode);
        let (found, stages) = names(both);
        assert_eq!(found.len(), 2, "{url}: {found:?}");
        assert_eq!(stages[..2], ["pyramid", "direct"]);
        assert_eq!(names(vec![code, qr]).0.len(), 2);
        // nobody asked for the QR Code: its finder patterns are not looked for
        assert_eq!(names(vec![code]), (vec![code], vec!["pyramid".to_owned()]));
    }

    #[test]
    fn ladder_completes_linear_reads_after_pyramid_qr_then_stops() {
        // A successful QR thumbnail still requires the enabled linear-only
        // direct pass, then ends the walk without artistic QR recovery.
        let bytes = qr_png("https://qrcode-ai.com/pyr", 24); // > 512px longest
        let planes = normalize(&ImageInput::encoded(&bytes), &Limits::default()).unwrap();
        let mut config = ScanConfig::full();
        config.budget_ms = None;
        let outcome = run(&planes, &config, &CancelToken::new(), None).unwrap();
        assert_eq!(outcome.merged.len(), 1, "pyramid decodes the symbol");
        #[cfg(feature = "engine-rxing")]
        assert_eq!(stage_names(&outcome), ["pyramid", "direct"]);
        #[cfg(not(feature = "engine-rxing"))]
        assert_eq!(stage_names(&outcome), ["pyramid"]);
    }

    #[test]
    fn ladder_stops_after_direct_finds_a_symbol() {
        let bytes = qr_png("https://qrcode-ai.com/direct-stop-pin", 6); // < 512px
        let planes = normalize(&ImageInput::encoded(&bytes), &Limits::default()).unwrap();
        let mut config = ScanConfig::full();
        config.budget_ms = None;
        let outcome = run(&planes, &config, &CancelToken::new(), None).unwrap();
        assert_eq!(outcome.merged.len(), 1);
        assert!(
            !stage_names(&outcome).contains(&"pyramid"),
            "{:?}",
            stage_names(&outcome)
        );
        assert!(
            !stage_names(&outcome).contains(&"enhance"),
            "{:?}",
            stage_names(&outcome)
        );
    }

    #[test]
    fn enhance_stage_is_gated_by_its_config_flag() {
        let data = vec![255u8; 64 * 64];
        let planes = normalize(&ImageInput::luma8(&data, 64, 64), &Limits::default()).unwrap();
        let mut config = ScanConfig::full();
        config.enhance = false;
        config.budget_ms = None;
        let outcome = run(&planes, &config, &CancelToken::new(), None).unwrap();
        assert!(
            !stage_names(&outcome).contains(&"enhance"),
            "{:?}",
            stage_names(&outcome)
        );
    }

    #[test]
    fn ladder_stops_after_enhance_finds_a_symbol() {
        let bytes = qr_png("https://qrcode-ai.com/enhance-stop-pin", 6);
        let planes = normalize(&ImageInput::encoded(&bytes), &Limits::default()).unwrap();
        let mut config = ScanConfig::full();
        config.pyramid = false;
        config.direct = false;
        config.budget_ms = None;
        let outcome = run(&planes, &config, &CancelToken::new(), None).unwrap();
        assert_eq!(outcome.merged.len(), 1, "enhance decodes the symbol");
        assert!(
            !stage_names(&outcome).contains(&"deep"),
            "{:?}",
            stage_names(&outcome)
        );
    }

    #[test]
    fn deep_stage_is_gated_by_its_config_flag() {
        let data = vec![255u8; 64 * 64];
        let planes = normalize(&ImageInput::luma8(&data, 64, 64), &Limits::default()).unwrap();
        let mut config = ScanConfig::full();
        config.deep = false;
        config.budget_ms = None;
        let outcome = run(&planes, &config, &CancelToken::new(), None).unwrap();
        assert!(
            !stage_names(&outcome).contains(&"deep"),
            "{:?}",
            stage_names(&outcome)
        );
    }

    // ---- the budget flag (trace.budget_exhausted) ----

    /// A walk whose deadline has already passed.
    fn late_run(cancel: &CancelToken, orig: (u32, u32)) -> Run<'_> {
        Run::new(cancel, Some(Instant::now()), orig, Seed::default())
    }

    /// A rescue candidate `rescue::attempt` rejects at its version check.
    fn dud_candidate() -> crate::rescue::RescueCandidate {
        crate::rescue::RescueCandidate {
            stream: engine::MaskedStream {
                bits: Vec::new(),
                bit_len: 0,
            },
            corners: [Point { x: 0.0, y: 0.0 }; 4],
            pixel: crate::engine::occurrence::UNIT_PIXEL,
            version: 0,
            ec: EcLevel::M,
            mask: 0,
            inverted: false,
            transposed: false,
        }
    }

    #[test]
    fn an_attempt_the_deadline_prevents_is_flagged() {
        // the stage stops before its first attempt and the walk says so
        let cancel = CancelToken::new();
        let luma = LumaImage::new(vec![255u8; 64 * 64], 64, 64);
        let mut run = late_run(&cancel, (64, 64));
        let mut stages = Vec::new();
        let stop = run
            .stage(
                "direct",
                vec![Attempt::plain(|| luma.clone())],
                engine::FormatFilter::All,
                &mut stages,
            )
            .unwrap();
        assert!(stop, "a cut stage stops the ladder");
        assert_eq!(stages[0].transforms_tried, 0);
        let walked = run.finish_blank(stages, Instant::now()).unwrap();
        assert_eq!(walked.trace.budget_exhausted, Some(true));
    }

    #[test]
    fn a_rescue_candidate_the_deadline_skips_is_flagged() {
        let cancel = CancelToken::new();
        let luma = LumaImage::new(vec![255u8; 100 * 100], 100, 100);
        let mut run = late_run(&cancel, (100, 100));
        run.rescue_candidates = vec![dud_candidate()];
        let mut stages = Vec::new();
        run.rescue_stage(&luma, &mut stages).unwrap();
        assert!(stages.is_empty(), "no candidate was tried: {stages:?}");
        let walked = run.finish_blank(stages, Instant::now()).unwrap();
        assert_eq!(walked.trace.budget_exhausted, Some(true));
        // nothing planned, nothing cut: S5 has no candidate to try
        let mut run = late_run(&cancel, (100, 100));
        run.rescue_stage(&luma, &mut Vec::new()).unwrap();
        let walked = run.finish_blank(Vec::new(), Instant::now()).unwrap();
        assert_eq!(walked.trace.budget_exhausted, Some(false));
    }

    #[test]
    fn the_reread_never_sets_the_flag() {
        // the re-read belongs to the attempt that read: past the deadline it
        // still runs, locates the declaration, and leaves the report final
        let luma = crate::rescue::test_symbols::from_segments(
            qrcode::Version::Normal(3),
            qrcode::EcLevel::M,
            |b| {
                b.push_eci_designator(4)?;
                b.push_byte_data(&[0xA1])
            },
        );
        let dims = (luma.width(), luma.height());
        let port: Vec<RawDetection> = engine::decode_filtered(&luma, engine::FormatFilter::All)
            .detections
            .into_iter()
            .filter(|d| d.engine == EngineKind::Rxing)
            .collect();
        assert!(!port.is_empty(), "precondition: the port reads the symbol");
        let cancel = CancelToken::new();
        let mut run = late_run(&cancel, dims);
        let outcome = engine::EngineOutcome {
            detections: port,
            ..engine::EngineOutcome::default()
        };
        run.collect_attempt(&luma, outcome, false);
        assert_eq!(run.rereads, 1, "the re-read ran past the deadline");
        // an outline left for want of time is another thing, and says so
        run.deadline = None;
        let walked = run.finish_blank(Vec::new(), Instant::now()).unwrap();
        assert_eq!(walked.contents[0].0.eci, eci_mark(4, 0));
        assert_eq!(walked.trace.budget_exhausted, Some(false));
    }

    #[test]
    #[cfg(feature = "engine-rxing")]
    fn the_scan_ends_a_pass_over_a_page_of_codes() {
        // an attempt in flight ends with the scan: past the deadline what it
        // read stays and the report is partial; cancelled, no report is made
        let page = engine::sheet_of_qr_codes(6);
        let dims = (page.width(), page.height());
        let cancel = CancelToken::new();
        let mut run = late_run(&cancel, dims);
        let outcome =
            engine::reading_little(&page, || run.decode(&page, engine::FormatFilter::All));
        assert!(outcome.cut, "the pass went on past the deadline");
        assert!(run.collect_attempt(&page, outcome, false) > 0);
        let walked = run.finish_blank(Vec::new(), Instant::now()).unwrap();
        assert!(!walked.merged.is_empty(), "what was read stays");
        assert_eq!(walked.trace.budget_exhausted, Some(true));

        // long past the deadline, rxing reads nothing more
        let long_ago = Instant::now().checked_sub(std::time::Duration::from_secs(60));
        if let Some(deadline) = long_ago {
            let run = Run::new(&cancel, Some(deadline), dims, Seed::default());
            let outcome = run.decode(&page, engine::FormatFilter::All);
            assert!(outcome.cut, "the pass went on long past the deadline");
            let ours = |hit: &RawDetection| hit.engine == EngineKind::QrGrid;
            assert!(outcome.detections.iter().all(ours));
        }

        cancel.cancel();
        let mut run = fresh_run(&cancel, dims);
        let outcome = run.decode(&page, engine::FormatFilter::All);
        assert!(outcome.cut, "the pass went on once cancelled");
        run.collect_attempt(&page, outcome, false);
        let walked = run.finish_blank(Vec::new(), Instant::now());
        assert!(matches!(walked, Err(ScanError::Cancelled)), "{walked:?}");
    }

    // ---- acceptance (07-pipeline § Acceptance) ----

    #[test]
    fn a_read_one_error_past_the_reserve_publishes_nothing_and_reaches_s5() {
        // v1-L with three corrupted codewords at contrast 120/150: its reads
        // correct three errors, one past the reserve (⌊(7 − 3)/2⌋ − 3 = −1).
        // The stage that reads it does not end the walk, nothing is
        // published, and S5 tries its grid (no erasure there: the rescue's
        // guard refuses it too)
        let data =
            crate::rescue::test_symbols::stream("0100 00000011 01100001 01100010 01100011 0000");
        let sharp = crate::rescue::test_symbols::from_corrupted_codewords(
            qrcode::Version::Normal(1),
            qrcode::EcLevel::L,
            &data,
            &[0, 2, 4],
        );
        let low = LumaImage::new(
            sharp
                .data()
                .iter()
                .map(|&px| if px < 128 { 120 } else { 150 })
                .collect(),
            sharp.width(),
            sharp.height(),
        );
        let planes = normalize(
            &ImageInput::luma8(low.data(), low.width(), low.height()),
            &Limits::default(),
        )
        .unwrap();
        let mut config = ScanConfig::full();
        config.budget_ms = None;
        let outcome = run(&planes, &config, &CancelToken::new(), None).unwrap();
        assert!(outcome.merged.is_empty(), "{:?}", outcome.merged);
        let names = stage_names(&outcome);
        assert!(names.contains(&"enhance"), "{names:?}");
        let rescue = outcome
            .trace
            .stages
            .iter()
            .find(|s| s.stage == "rescue")
            .expect("S5 runs");
        assert!(rescue.transforms_tried >= 1, "{:?}", outcome.trace);
        // the stages counted the hits they delivered: read, not published
        let delivered: u32 = outcome
            .trace
            .stages
            .iter()
            .map(|s| s.detections_found)
            .sum();
        assert!(delivered >= 1, "{:?}", outcome.trace);
    }

    #[test]
    fn confirmation_decodes_are_bounded_clock_free_and_cancellable() {
        // At most one per content and four per walk, including DataBar, those
        // of one symbology sharing theirs; past the deadline too, never after
        // cancellation.
        let plane = LumaImage::new(vec![255; 64 * 64], 64, 64);
        let upce = |raw: &[u8]| (Symbology::UpcE, raw.to_vec());
        let cancel = CancelToken::new();
        let mut run = Run::new(&cancel, Some(Instant::now()), (64, 64), Seed::default());
        assert!(run.out_of_budget());
        let pending = vec![
            upce(b"1"),
            upce(b"1"),
            (Symbology::DataBar, b"2".to_vec()),
            upce(b"3"),
            upce(b"4"),
            upce(b"5"),
            upce(b"6"),
        ];
        let attempts = run.attempts;
        run.confirm(&plane, pending, false);
        assert_eq!(
            run.confirmations,
            [
                upce(b"1"),
                (Symbology::DataBar, b"2".to_vec()),
                upce(b"3"),
                upce(b"4")
            ]
        );
        assert_eq!(run.attempts, attempts + 2, "one rank per decode");
        cancel.cancel();
        let mut run = fresh_run(&cancel, (64, 64));
        run.confirm(&plane, vec![upce(b"7")], false);
        assert_eq!(run.confirmations.len(), 0);
    }

    #[test]
    #[cfg(feature = "engine-rxing")]
    fn the_confirmations_of_a_walk_read_a_count_of_pixels_and_ask_no_clock() {
        // a page of codes side by side, each of them asked again at three
        // quarters of the size: past the deadline as before it, the decode
        // reads the same regions, and the report it gives is final
        let page = engine::sheet_of_qr_codes(6);
        let dims = (page.width(), page.height());
        let cancel = CancelToken::new();
        let confirmed = |mut run: Run<'_>, pixels: u64| {
            run.confirming.set(pixels);
            let mut left = Vec::new();
            for raw in [&b"CODE 35"[..], b"none of them"] {
                run.confirm(&page, vec![(Symbology::QrCode, raw.to_vec())], false);
                left.push(run.confirming.get());
            }
            // an outline left for want of time is another thing, and says so
            run.deadline = None;
            let walked = run.finish_blank(Vec::new(), Instant::now()).unwrap();
            assert_eq!(walked.trace.budget_exhausted, Some(false));
            (walked.merged.len(), left)
        };
        let whole = confirmed(fresh_run(&cancel, dims), u64::MAX);
        let read: Vec<u64> = whole.1.iter().map(|left| u64::MAX - left).collect();
        assert_eq!(read[1], 2 * read[0], "each takes what it read off");
        // two contents one attempt read share one decode
        let mut run = fresh_run(&cancel, dims);
        run.confirming.set(u64::MAX);
        let pending = [&b"CODE 35"[..], b"none of them"];
        let pending = pending
            .map(|raw| (Symbology::QrCode, raw.to_vec()))
            .to_vec();
        run.confirm(&page, pending, false);
        assert_eq!(run.confirmations.len(), 2, "each counts");
        assert_eq!(u64::MAX - run.confirming.get(), read[0]);
        // the page takes more than the bound given here: the first decode
        // spends all of it but a remainder no region fits in
        let little = read[0] / 2;
        let in_time = confirmed(fresh_run(&cancel, dims), little);
        assert!(in_time.0 > 1, "{in_time:?}: the page is read");
        assert!(in_time.1[0] < read[0] / 8, "{in_time:?} of {little}");
        assert_eq!(in_time.1[1], 0, "the second reads its image alone");
        assert_eq!(confirmed(late_run(&cancel, dims), little), in_time);
    }

    #[test]
    fn a_retail_read_on_the_pyramid_settles_with_no_confirmation_decode() {
        // EAN-13 is no symbology the readers invent: its attempt ends the
        // walk and no confirmation decode runs
        let bytes = std::fs::read(format!(
            "{}/../../fixtures/symbology/ean13.png",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap();
        let img = image::load_from_memory(&bytes).unwrap().to_luma8();
        let img = image::imageops::resize(
            &img,
            img.width() * 2,
            img.height() * 2,
            image::imageops::FilterType::Nearest,
        );
        let luma = LumaImage::new(img.as_raw().clone(), img.width(), img.height());
        let cancel = CancelToken::new();
        let mut run = fresh_run(&cancel, (luma.width(), luma.height()));
        let mut stages = Vec::new();
        let attempts = vec![Attempt::plain(|| transform::downscale_to(&luma, 512))];
        run.stage("pyramid", attempts, engine::FormatFilter::All, &mut stages)
            .unwrap();
        assert!(run.store.settled());
        assert_eq!(run.confirmations.len(), 0);
    }

    #[test]
    #[cfg(feature = "engine-rxing")]
    fn matrix_exclusion_whitens_the_covered_pixels_of_convex_regions_only() {
        // an upright square (the port's usual corners) on a plane wider than
        // high: exactly the pixels whose centres it covers, in rows of the
        // plane's own width; regions past the plane's edges are clipped to
        // it, and every region of the call applies. A concave or a flat
        // outline is no symbol's and excludes nothing
        let at = |pairs: [(f32, f32); 4]| pairs.map(|(x, y)| Point { x, y });
        let original = LumaImage::new(vec![17; 7 * 5], 7, 5);
        let upright = at([(1.0, 1.0), (5.0, 1.0), (5.0, 4.0), (1.0, 4.0)]);
        #[rustfmt::skip]
        let covered = [
            17, 17, 17, 17, 17, 17, 17,
            17, 255, 255, 255, 255, 17, 17,
            17, 255, 255, 255, 255, 17, 17,
            17, 255, 255, 255, 255, 17, 17,
            17, 17, 17, 17, 17, 17, 17,
        ];
        assert_eq!(
            exclude_matrix_regions(&original, &[upright]).data(),
            covered
        );
        let past_top_left = at([(-3.0, -2.0), (2.0, -2.0), (2.0, 2.0), (-3.0, 2.0)]);
        let past_bottom_right = at([(4.0, 2.0), (9.0, 2.0), (9.0, 8.0), (4.0, 8.0)]);
        #[rustfmt::skip]
        let clipped = [
            255, 255, 17, 17, 17, 17, 17,
            255, 255, 17, 17, 17, 17, 17,
            17, 17, 17, 17, 255, 255, 255,
            17, 17, 17, 17, 255, 255, 255,
            17, 17, 17, 17, 255, 255, 255,
        ];
        let both = [past_top_left, past_bottom_right];
        assert_eq!(exclude_matrix_regions(&original, &both).data(), clipped);
        let concave = at([(0.0, 0.0), (4.0, 2.0), (0.0, 4.0), (1.0, 2.0)]);
        let flat = at([(0.0, 0.0), (1.0, 1.0), (4.0, 4.0), (2.0, 2.0)]);
        for region in [concave, flat] {
            assert_eq!(exclude_matrix_regions(&original, &[region]), original);
        }
    }

    // ---- Run::finish ----

    #[test]
    fn the_reads_saturate_when_a_read_was_dropped_or_the_walk_failed_closed() {
        // (01-report § PipelineTrace) distinct reads past the walk's
        // capacity, or refused streams past every record (the walk failed
        // closed), leave reads unreconciled: what they held is unknown, not
        // absent. Neither: not saturated
        let cancel = CancelToken::new();
        let saturation = |dropped: u32, closed: bool| {
            let seed = Seed {
                closed,
                ..Seed::default()
            };
            let mut run = Run::new(&cancel, None, (8, 8), seed);
            run.store.dropped = dropped;
            let walked = run.finish_blank(Vec::new(), Instant::now()).unwrap();
            walked.trace.saturation
        };
        let reads = |reads| {
            Some(Saturation {
                reads,
                detections: false,
                occurrences: false,
            })
        };
        assert_eq!(saturation(0, false), reads(false));
        assert_eq!(saturation(1, false), reads(true));
        assert_eq!(saturation(0, true), reads(true));
        assert_eq!(saturation(3, true), reads(true));
    }

    #[test]
    fn the_occurrences_saturate_past_sixteen_copies_whatever_the_footprints_kept() {
        // (01-report § Occurrences) one content read at more places than it
        // publishes occurrences (16) is flagged, and still flagged when its
        // footprints also passed what one read keeps (128): either capacity
        // leaves copies unknown. A single copy is complete
        let cancel = CancelToken::new();
        let plane = LumaImage::new(vec![255; 200 * 120], 200, 120);
        let walk = |copies: u16| {
            let mut run = fresh_run(&cancel, (200, 120));
            let detections = (0..copies)
                .map(|i| {
                    // ten-pixel squares twelve pixels apart, sixteen a row
                    let x = f32::from(i % 16) * 12.0 + 1.0;
                    let y = f32::from(i / 16) * 12.0 + 1.0;
                    let corners = vec![
                        Point { x, y },
                        Point { x: x + 10.0, y },
                        Point {
                            x: x + 10.0,
                            y: y + 10.0,
                        },
                        Point { x, y: y + 10.0 },
                    ];
                    let mut hit = RawDetection::qr(
                        b"copy",
                        EciEvidence::NoEci,
                        Fnc1::None,
                        EngineKind::Rxing,
                    );
                    hit.footprint = Footprint::candidate(Kind::Quad, corners, EngineKind::Rxing);
                    hit
                })
                .collect();
            let outcome = engine::EngineOutcome {
                detections,
                ..engine::EngineOutcome::default()
            };
            run.collect_attempt(&plane, outcome, false);
            let walked = run.finish_blank(Vec::new(), Instant::now()).unwrap();
            assert_eq!(walked.merged.len(), 1, "{copies} copies of one content");
            let occurrences = walked.merged[0].occurrences.len();
            (occurrences, walked.trace.saturation.map(|s| s.occurrences))
        };
        assert_eq!(walk(1), (1, Some(false)));
        assert_eq!(walk(17), (16, Some(true)));
        assert_eq!(walk(129), (16, Some(true)));
    }

    /// The axis-aligned box from `(from, from)` to `(to, to)`, its corners
    /// in order from the first.
    fn axis_box(from: f32, to: f32) -> [Point; 4] {
        [
            Point { x: from, y: from },
            Point { x: to, y: from },
            Point { x: to, y: to },
            Point { x: from, y: to },
        ]
    }

    /// A grid of `version` bounded at `bounds` on its unit pixel.
    fn grid_candidate(version: u8, bounds: [Point; 4]) -> RescueCandidate {
        RescueCandidate {
            stream: engine::MaskedStream {
                bits: Vec::new(),
                bit_len: 0,
            },
            corners: bounds,
            pixel: occurrence::UNIT_PIXEL,
            version,
            ec: EcLevel::M,
            mask: 0,
            inverted: false,
            transposed: false,
        }
    }

    /// A quadrilateral footprint `qr_grid`'s grid measured.
    fn grid_quad(corners: [Point; 4]) -> Footprint {
        Footprint {
            kind: Kind::Quad,
            points: corners.to_vec(),
            detector: Some(EngineKind::QrGrid),
        }
    }

    // ---- candidate_observation ----

    #[test]
    fn a_candidate_observes_the_outer_corners_of_its_version_s_grid() {
        // qr_grid's bounds frame one module past an N-module symbol, N = 4 ·
        // version + 17; the observation keeps the symbol's own N modules.
        // Upright at four pixels a module from (40, 40), version 1 (21
        // modules, bounds to 128) ends at 124, version 7 (45, to 224) at 220
        let rank = Rank {
            attempt: 3,
            source: source::RESCUE,
            index: 1,
        };
        for (version, bounds_end, symbol_end) in [(1, 128.0, 124.0), (7, 224.0, 220.0)] {
            let candidate = grid_candidate(version, axis_box(40.0, bounds_end));
            let observation = candidate_observation(&candidate, rank, (400, 400), 300)
                .expect("a grid inside the image is observed");
            assert_eq!(
                observation,
                Observation {
                    footprint: grid_quad(axis_box(40.0, symbol_end)),
                    rank,
                    side: 300,
                },
                "version {version}"
            );
        }
    }

    // ---- Run::collect_attempt (candidate geometry) ----

    #[test]
    fn a_collected_grid_is_observed_off_its_anchor_in_original_pixels() {
        // a half-turned grid is anchored one pixel of its plane short of
        // the symbol's corner along each axis, and the observation moves the
        // bounds back by that pixel in original space. An attempt at half
        // the original size bounds the grid from (61, 61) back to (17, 17):
        // (122, 122) to (34, 34) in the original, moved back by two original
        // pixels to (124, 124) and (36, 36), of which the version 1 symbol
        // keeps 21 of 22 modules: (124, 124) to (40, 40)
        let half_turned = [
            Point { x: 61.0, y: 61.0 },
            Point { x: 17.0, y: 61.0 },
            Point { x: 17.0, y: 17.0 },
            Point { x: 61.0, y: 17.0 },
        ];
        let outcome = engine::EngineOutcome {
            rescue: vec![grid_candidate(1, half_turned)],
            ..engine::EngineOutcome::default()
        };
        let cancel = CancelToken::new();
        let mut run = fresh_run(&cancel, (200, 200));
        let plane = LumaImage::new(vec![255; 100 * 100], 100, 100);
        run.collect_attempt(&plane, outcome, false);
        let [candidate] = &run.rescue_candidates[..] else {
            panic!("one candidate: {:?}", run.rescue_candidates);
        };
        let observed = candidate_observation(candidate, Rank::default(), (200, 200), 100)
            .expect("a grid inside the image is observed");
        let symbol = [
            Point { x: 124.0, y: 124.0 },
            Point { x: 40.0, y: 124.0 },
            Point { x: 40.0, y: 40.0 },
            Point { x: 124.0, y: 40.0 },
        ];
        assert_eq!(
            (observed.footprint, observed.side),
            (grid_quad(symbol), 100)
        );
    }

    // ---- Run::collect_rescue (one symbol) ----

    #[test]
    fn a_grid_centred_in_a_collected_grid_of_its_identity_is_that_symbol() {
        // whichever of a large grid and a small one inside it comes first,
        // only the centre of the small one lies in the other's box: they are
        // one symbol, and the first is kept; a grid beside them is another
        let (large, small, beside) = (
            axis_box(0.0, 100.0),
            axis_box(0.0, 20.0),
            axis_box(150.0, 170.0),
        );
        let cancel = CancelToken::new();
        for (first, second) in [(large, small), (small, large)] {
            let mut run = fresh_run(&cancel, (200, 200));
            let both = vec![grid_candidate(2, first), grid_candidate(2, second)];
            run.collect_rescue(both, (200, 200), false);
            run.collect_rescue(vec![grid_candidate(2, beside)], (200, 200), false);
            let kept: Vec<[Point; 4]> = run.rescue_candidates.iter().map(|c| c.corners).collect();
            assert_eq!(kept, [first, beside]);
        }
    }
}

#[cfg(test)]
mod plane_pass_reuse {
    //! An attempt that rebuilds the walk's working plane reuses the engine
    //! pass made over it ([`Run::engine_pass`]): the walk reads, counts and
    //! traces what the walk that runs every pass does, in fewer passes.
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::input::{ImageInput, Limits};
    use crate::transform::normalize;
    use pretty_assertions::assert_eq;

    /// An unbounded walk as it ends, wall time left out, and the engine
    /// passes it ran. `every_pass`: no attempt reuses one.
    fn walked(planes: &SourcePlanes, config: &ScanConfig, every_pass: bool) -> (String, u32) {
        EVERY_PASS_RUNS.with(|flag| flag.set(every_pass));
        ENGINE_PASSES.with(|passes| passes.set(0));
        let outcome = run(planes, config, &CancelToken::new(), None);
        EVERY_PASS_RUNS.with(|flag| flag.set(false));
        let mut outcome = outcome.unwrap();
        outcome.trace.total_ms = 0.0;
        for stage in &mut outcome.trace.stages {
            stage.ms = 0.0;
        }
        (
            format!("{outcome:#?}"),
            ENGINE_PASSES.with(std::cell::Cell::get),
        )
    }

    fn unbounded() -> ScanConfig {
        let mut config = ScanConfig::full();
        config.budget_ms = None;
        config
    }

    /// A 64 px plane no reader decodes, spanning 0 to 255.
    fn full_range_noise() -> Vec<u8> {
        let data: Vec<u8> = (0..64u32 * 64)
            .map(|i| u8::try_from((i % 64 * 7 + i / 64 * 13) % 256).unwrap())
            .collect();
        assert!(data.contains(&0) && data.contains(&255));
        data
    }

    #[test]
    fn a_stretch_that_changes_nothing_reuses_the_direct_pass() {
        let data = full_range_noise();
        let planes = normalize(&ImageInput::luma8(&data, 64, 64), &Limits::default()).unwrap();
        // the identity the reuse stands on: this stretch is the plane itself
        assert_eq!(transform::contrast_stretch(&planes.luma), planes.luma);
        let (reference, every) = walked(&planes, &unbounded(), true);
        let (reused, fewer) = walked(&planes, &unbounded(), false);
        assert_eq!(reused, reference);
        // one attempt in the walk rebuilds the plane: the enhance stretch
        assert_eq!(every - fewer, 1, "{fewer} of {every}");
    }

    #[test]
    fn a_grey_source_stored_as_rgb_reads_its_plane_once() {
        let grey = full_range_noise();
        let rgba: Vec<u8> = grey.iter().flat_map(|&v| [v, v, v, 255]).collect();
        let planes = normalize(&ImageInput::rgba8(&rgba, 64, 64), &Limits::default()).unwrap();
        assert!(planes.has_color());
        assert_eq!(planes.channel(Channel::G).unwrap(), planes.luma);
        let (reference, every) = walked(&planes, &unbounded(), true);
        let (reused, fewer) = walked(&planes, &unbounded(), false);
        assert_eq!(reused, reference);
        // the stretch and the three channels are the plane the direct
        // stage read
        assert_eq!(every - fewer, 4, "{fewer} of {every}");
    }

    /// One stage of `attempts` under `filter`: the attempts and the reads
    /// its trace counts.
    fn staged(
        run: &mut Run<'_>,
        attempts: Vec<Attempt<'_>>,
        filter: engine::FormatFilter,
    ) -> (u32, u32) {
        let mut stages = Vec::new();
        run.stage("pin", attempts, filter, &mut stages).unwrap();
        (stages[0].transforms_tried, stages[0].detections_found)
    }

    fn passes() -> u32 {
        ENGINE_PASSES.with(std::cell::Cell::get)
    }

    #[test]
    fn a_pass_is_reused_for_the_same_plane_under_the_same_filter_only() {
        let code = qrcode::QrCode::with_error_correction_level(
            "https://qrcode-ai.com/plane-pass-pin",
            qrcode::EcLevel::Q,
        )
        .unwrap();
        let img = code
            .render::<image::Luma<u8>>()
            .module_dimensions(4, 4)
            .build();
        let dims = (img.width(), img.height());
        let plane = LumaImage::new(img.into_raw(), dims.0, dims.1);
        let other = transform::invert(&plane);
        let twice = || {
            vec![
                Attempt::plain(|| plane.clone()),
                Attempt::plain(|| plane.clone()),
            ]
        };
        let cancel = CancelToken::new();

        // the walk held to: no working plane, every attempt runs the engines
        ENGINE_PASSES.with(|count| count.set(0));
        let mut bare = Run::new(&cancel, None, dims, Seed::default());
        let every = staged(&mut bare, twice(), engine::FormatFilter::All);
        assert_eq!(passes(), 2);
        assert_eq!(every.0, 2);
        assert!(every.1 >= 2, "each attempt delivers the symbol: {every:?}");

        ENGINE_PASSES.with(|count| count.set(0));
        let mut run = Run::new(&cancel, None, dims, Seed::default());
        run.plane = Some(&plane);
        // the second attempt is collected and counted from the first's pass
        assert_eq!(staged(&mut run, twice(), engine::FormatFilter::All), every);
        assert_eq!(passes(), 1);
        assert_eq!(run.attempts, 2);
        // another filter is another pass over the plane, made once as well
        let family = staged(&mut run, twice(), engine::FormatFilter::QrFamily);
        assert_eq!(passes(), 2);
        assert_eq!(family.0, 2);
        assert!(
            family.1 >= 2,
            "each attempt delivers the symbol: {family:?}"
        );
        // another image never takes the plane's pass
        let inverted = staged(
            &mut run,
            vec![Attempt::inverting(|| other.clone())],
            engine::FormatFilter::All,
        );
        assert_eq!(passes(), 3);
        assert_eq!(inverted.0, 1);
        // and both filters' passes are still the plane's
        assert_eq!(staged(&mut run, twice(), engine::FormatFilter::All), every);
        assert_eq!(
            staged(&mut run, twice(), engine::FormatFilter::QrFamily),
            family
        );
        assert_eq!(passes(), 3);
    }

    /// The committed fixtures under `dir`, the PDF417 ones left out: rxing's
    /// PDF417 reader is the one documented reader that is not a function of
    /// its image (spec/04 § Determinism).
    fn fixtures(dir: &str) -> Vec<std::path::PathBuf> {
        let dir = format!("{}/../../fixtures/{dir}", env!("CARGO_MANIFEST_DIR"));
        let mut paths: Vec<std::path::PathBuf> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| {
                let image = path.extension().is_some_and(|ext| {
                    ["png", "jpg", "webp"]
                        .iter()
                        .any(|own| ext.eq_ignore_ascii_case(own))
                });
                let pdf417 = path
                    .file_name()
                    .is_some_and(|name| name.to_string_lossy().starts_with("pdf417"));
                image && !pdf417
            })
            .collect();
        paths.sort();
        assert!(!paths.is_empty(), "no fixture under {dir}");
        paths
    }

    /// Both walks of every fixture under `dir` agree; returns the engine
    /// passes of (the walk that runs every pass, the walk that reuses).
    fn walks_agree(dir: &str, config: &ScanConfig) -> (u32, u32) {
        let (mut every_total, mut fewer_total) = (0, 0);
        for path in fixtures(dir) {
            let bytes = std::fs::read(&path).unwrap();
            let planes = normalize(&ImageInput::encoded(&bytes), &Limits::default()).unwrap();
            let (reference, every) = walked(&planes, config, true);
            let (reused, fewer) = walked(&planes, config, false);
            assert_eq!(reused, reference, "{}", path.display());
            assert!(fewer <= every, "{}", path.display());
            every_total += every;
            fewer_total += fewer;
        }
        (every_total, fewer_total)
    }

    #[test]
    fn symbology_fixtures_walk_the_same_with_and_without_reuse() {
        let (every, fewer) = walks_agree("symbology", &unbounded());
        assert!(fewer <= every, "{fewer} of {every}");
        // read as QR Code only, most of these walk the whole ladder: the
        // comparison covers reused passes
        let qr_only = ScanConfig {
            formats: vec![Symbology::QrCode],
            ..unbounded()
        };
        let (every, fewer) = walks_agree("symbology", &qr_only);
        assert!(fewer < every, "{fewer} of {every}");
    }

    #[test]
    fn qr_fixtures_walk_the_same_with_and_without_reuse() {
        let qr_only = ScanConfig {
            formats: vec![Symbology::QrCode],
            ..unbounded()
        };
        for dir in ["clean", "degraded", "eci", "payloads"] {
            walks_agree(dir, &qr_only);
        }
    }
}

#[cfg(test)]
mod second_line {
    //! A UPC-E, EAN-8, EAN-13 or UPC-A read is held to a second scan line
    //! (07-pipeline § Acceptance, rule 3): where the two bands lie, and what
    //! they keep and refuse.
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    #[cfg(feature = "engine-rxing")]
    use crate::engine::scan_line::{
        EAN8, EAN13, SECOND_LINE_TURN, SecondLines, ask_the_second_lines, bars, needs_second_line,
    };
    use crate::engine::scan_line::{ScanLine, UPCE};
    use pretty_assertions::assert_eq;

    /// Whether one of the second lines of `hit` reads its bytes again.
    #[cfg(feature = "engine-rxing")]
    fn reads_on_a_second_line(
        img: &LumaImage,
        hit: &RawDetection,
        cancelled: &dyn Fn() -> bool,
        panics: &mut u8,
    ) -> bool {
        ask_the_second_lines(img, hit, cancelled, panics) == SecondLines::Same
    }

    /// A plane whose every pixel says where it is: `x + 16 * y`, modulo 251.
    fn addressed(width: u32, height: u32) -> LumaImage {
        let data = (0..height)
            .flat_map(|y| (0..width).map(move |x| u8::try_from((x + 16 * y) % 251).unwrap()))
            .collect();
        LumaImage::new(data, width, height)
    }

    /// The rectangle of `plane` from `(left, top)`, `width` by `height`.
    fn rectangle(plane: &LumaImage, left: u32, top: u32, width: u32, height: u32) -> LumaImage {
        let data = (top..top + height)
            .flat_map(|y| (left..left + width).map(move |x| (x, y)))
            .map(|(x, y)| plane.data()[(y * plane.width() + x) as usize])
            .collect();
        LumaImage::new(data, width, height)
    }

    fn at(x: f32, y: f32) -> Point {
        Point { x, y }
    }

    /// The pixel of `plane` at `(x, y)`.
    fn pixel(plane: &LumaImage, x: u32, y: u32) -> u8 {
        plane.data()[(y * plane.width() + x) as usize]
    }

    /// The two bands beside the scan line through `a` and `b`: after it,
    /// then before it.
    fn second_line_bands(plane: &LumaImage, a: Point, b: Point) -> [Option<LumaImage>; 2] {
        let line = ScanLine::through(a, b, UPCE).unwrap();
        [line.beside(plane, true), line.beside(plane, false)]
    }

    #[test]
    fn the_bands_lie_three_to_eight_modules_from_a_row_and_fourteen_past_its_points() {
        // points 93 px apart: a module of 2 px. Along the row, 28 px before
        // the first point and 28 px past the second; across it, the rows 6
        // to 15 below row 50 and the rows 6 to 15 above it
        let plane = addressed(200, 100);
        let [below, above] = second_line_bands(&plane, at(40.0, 50.5), at(133.0, 50.5));
        assert_eq!(below.unwrap(), rectangle(&plane, 12, 56, 149, 10));
        assert_eq!(above.unwrap(), rectangle(&plane, 12, 35, 149, 10));
        // the points in the other order: the same bands
        let [below, above] = second_line_bands(&plane, at(133.0, 50.5), at(40.0, 50.5));
        assert_eq!(below.unwrap(), rectangle(&plane, 12, 56, 149, 10));
        assert_eq!(above.unwrap(), rectangle(&plane, 12, 35, 149, 10));
    }

    #[test]
    fn the_bands_of_a_column_lie_to_its_right_and_to_its_left() {
        let plane = addressed(100, 200);
        let [right, left] = second_line_bands(&plane, at(50.5, 40.0), at(50.5, 133.0));
        assert_eq!(right.unwrap(), rectangle(&plane, 56, 12, 10, 149));
        assert_eq!(left.unwrap(), rectangle(&plane, 35, 12, 10, 149));
    }

    #[test]
    fn a_band_stops_at_the_edges_of_the_plane_and_a_band_outside_it_is_none() {
        // row 9, a module of 2 px: the band above would hold rows -6 to 3,
        // and holds rows 0 to 3; along the row the plane ends first
        let plane = addressed(100, 30);
        let [below, above] = second_line_bands(&plane, at(3.0, 9.5), at(96.0, 9.5));
        assert_eq!(below.unwrap(), rectangle(&plane, 0, 15, 100, 10));
        assert_eq!(above.unwrap(), rectangle(&plane, 0, 0, 100, 4));
        // row 20: the band below would hold rows 26 to 35, and holds 26 to 29
        let [below, above] = second_line_bands(&plane, at(3.0, 20.5), at(96.0, 20.5));
        assert_eq!(below.unwrap(), rectangle(&plane, 0, 26, 100, 4));
        assert_eq!(above.unwrap(), rectangle(&plane, 0, 5, 100, 10));
        // row 5: no row lies six rows above it
        let [below, above] = second_line_bands(&plane, at(3.0, 5.5), at(96.0, 5.5));
        assert_eq!(below.unwrap(), rectangle(&plane, 0, 11, 100, 10));
        assert_eq!(above, None);
        // row 6: one does
        let [_, above] = second_line_bands(&plane, at(3.0, 6.5), at(96.0, 6.5));
        assert_eq!(above.unwrap(), rectangle(&plane, 0, 0, 100, 1));
        // row 24: none lies six rows below it; row 23: one does
        let [below, above] = second_line_bands(&plane, at(3.0, 24.5), at(96.0, 24.5));
        assert_eq!(below, None);
        assert_eq!(above.unwrap(), rectangle(&plane, 0, 9, 100, 10));
        let [below, _] = second_line_bands(&plane, at(3.0, 23.5), at(96.0, 23.5));
        assert_eq!(below.unwrap(), rectangle(&plane, 0, 29, 100, 1));
    }

    #[test]
    fn a_module_counts_for_one_pixel_at_least() {
        // points 20 px apart: under half a pixel per module, counted as one
        let plane = addressed(100, 30);
        let [below, above] = second_line_bands(&plane, at(40.0, 10.5), at(60.0, 10.5));
        assert_eq!(below.unwrap(), rectangle(&plane, 26, 13, 48, 5));
        assert_eq!(above.unwrap(), rectangle(&plane, 26, 3, 48, 5));
    }

    #[test]
    fn a_line_that_is_no_row_and_no_column_is_no_scan_line() {
        for (a, b) in [
            // a slope
            (at(10.0, 10.5), at(60.0, 40.5)),
            // one pixel off the row at its far end
            (at(10.0, 10.5), at(60.0, 11.5)),
            // one pixel off the column at its far end
            (at(10.5, 10.0), at(11.5, 60.0)),
            // no length
            (at(10.0, 10.5), at(10.5, 10.5)),
            (at(f32::NAN, 10.5), at(60.0, 10.5)),
            (at(10.0, 10.5), at(f32::INFINITY, 10.5)),
        ] {
            assert_eq!(ScanLine::through(a, b, UPCE), None, "{a:?} {b:?}");
        }
    }

    /// The 51 modules of the UPC-E symbol `01234565`.
    #[cfg(feature = "engine-rxing")]
    const UPCE_01234565: &str = "101011001100100110111101001110101110010101111010101";

    /// The 47 modules of the five-digit add-on `12345`: its guard, then the
    /// digits with a separator between them, in the parities of its check
    /// value 1 (even, odd, even, odd, odd).
    #[cfg(feature = "engine-rxing")]
    const ADD_ON_12345: &str = "10110110011010010011010100001010100011010110001";

    /// A plane of `height` rows whose rows `bars` hold `modules`, 4 px per
    /// module, 40 px of white before and after them.
    #[cfg(feature = "engine-rxing")]
    fn barred(modules: &str, height: u32, bars: std::ops::Range<u32>) -> LumaImage {
        let width = u32::try_from(modules.len()).unwrap() * 4 + 80;
        let data = (0..height)
            .flat_map(|y| {
                let bars = bars.clone();
                (0..width).map(move |x| {
                    let module = x.checked_sub(40).map(|inside| (inside / 4) as usize);
                    let bar = bars.contains(&y)
                        && module.and_then(|i| modules.as_bytes().get(i)) == Some(&b'1');
                    if bar { 0 } else { 255 }
                })
            })
            .collect();
        LumaImage::new(data, width, height)
    }

    /// That plane for the UPC-E symbol alone.
    #[cfg(feature = "engine-rxing")]
    fn upce(height: u32, bars: std::ops::Range<u32>) -> LumaImage {
        barred(UPCE_01234565, height, bars)
    }

    /// The UPC-E reads of a pass over `plane`.
    #[cfg(feature = "engine-rxing")]
    fn upce_reads(plane: &LumaImage) -> Vec<RawDetection> {
        engine::decode_filtered(plane, engine::FormatFilter::Only(Symbology::UpcE)).detections
    }

    #[test]
    #[cfg(feature = "engine-rxing")]
    fn a_upce_with_bars_reads_beside_its_line_and_one_drawn_on_a_single_row_does_not() {
        // 100 rows of bars: every row reads, the bands beside the first too
        let tall = upce(140, 20..120);
        let reads = upce_reads(&tall);
        assert_eq!(reads.len(), 1);
        assert_eq!(reads[0].raw, b"01234565");
        assert_eq!(reads[0].footprint.kind, Kind::Segment);
        let mut panics = 0;
        assert!(reads_on_a_second_line(
            &tall,
            &reads[0],
            &|| false,
            &mut panics
        ));
        // the same symbol on the one row the reader starts with: it reads
        // there, and no band holds it
        let flat = upce(140, 70..71);
        let reads = upce_reads(&flat);
        assert_eq!(reads.len(), 1);
        assert_eq!(reads[0].raw, b"01234565");
        assert!(!reads_on_a_second_line(
            &flat,
            &reads[0],
            &|| false,
            &mut panics
        ));
        // bars thirteen rows tall around that row, three modules and a
        // quarter: the rows that read lie under two modules from the first,
        // as the two sides of a round module do, and the bands start past
        // them
        let low = upce(140, 64..77);
        let reads = upce_reads(&low);
        assert_eq!(reads.len(), 1);
        assert_eq!(reads[0].raw, b"01234565");
        assert!(!reads_on_a_second_line(
            &low,
            &reads[0],
            &|| false,
            &mut panics
        ));
        // a band that reads other digits keeps nothing: the read's own bytes
        // are asked for
        let mut other = reads[0].clone();
        other.raw = b"01234572".to_vec();
        assert!(!reads_on_a_second_line(
            &tall,
            &other,
            &|| false,
            &mut panics
        ));
        // nothing measured, nothing kept
        let mut unmeasured = upce_reads(&tall).remove(0);
        unmeasured.footprint = Footprint::unavailable();
        assert!(!reads_on_a_second_line(
            &tall,
            &unmeasured,
            &|| false,
            &mut panics
        ));
        assert_eq!(panics, 0);
    }

    /// The 95 modules of the EAN-13 symbol `4006381333931`.
    #[cfg(feature = "engine-rxing")]
    const EAN13_4006381333931: &str = "10100011010100111010111101111010001001011001101010100001010000101000010111010010000101100110101";

    /// The 67 modules of the EAN-8 symbol `96385074`.
    #[cfg(feature = "engine-rxing")]
    const EAN8_96385074: &str =
        "1010001011010111101111010110111010101001110111001010001001011100101";

    #[test]
    #[cfg(feature = "engine-rxing")]
    fn an_ean_with_bars_reads_beside_its_line_and_one_drawn_on_a_single_row_does_not() {
        // the module of an EAN-13 and of an EAN-8 read is their points'
        // distance over their own span: 4 px, as drawn
        for (symbology, modules, text) in [
            (Symbology::Ean13, EAN13_4006381333931, "4006381333931"),
            (Symbology::Ean8, EAN8_96385074, "96385074"),
        ] {
            let reads_of = |plane: &LumaImage| {
                engine::decode_filtered(plane, engine::FormatFilter::Only(symbology)).detections
            };
            let tall = barred(modules, 140, 20..120);
            let reads = reads_of(&tall);
            assert_eq!(reads.len(), 1, "{symbology:?}");
            assert_eq!(reads[0].raw, text.as_bytes(), "{symbology:?}");
            let [a, b] = reads[0].footprint.points[..] else {
                panic!("{symbology:?}: a scan line has two points");
            };
            let line = ScanLine::through(a, b, bars(symbology, b"").unwrap()).unwrap();
            assert!((line.module - 4.0).abs() < 0.1, "{symbology:?}: {line:?}");
            let mut panics = 0;
            assert!(reads_on_a_second_line(
                &tall,
                &reads[0],
                &|| false,
                &mut panics
            ));
            // on the one row the reader starts with: no band holds it
            let flat = barred(modules, 140, 70..71);
            let reads = reads_of(&flat);
            assert_eq!(reads.len(), 1, "{symbology:?}");
            assert!(!reads_on_a_second_line(
                &flat,
                &reads[0],
                &|| false,
                &mut panics
            ));
            assert_eq!(panics, 0);
        }
    }

    #[test]
    #[cfg(feature = "engine-rxing")]
    fn a_upce_turned_a_quarter_reads_beside_its_column() {
        let tall = upce(140, 20..120);
        // the transpose: bars along the rows, read down a column
        let turned = LumaImage::new(
            (0..tall.width())
                .flat_map(|x| (0..tall.height()).map(move |y| (x, y)))
                .map(|(x, y)| tall.data()[(y * tall.width() + x) as usize])
                .collect(),
            tall.height(),
            tall.width(),
        );
        let reads = upce_reads(&turned);
        assert_eq!(reads.len(), 1);
        let [a, b] = reads[0].footprint.points[..] else {
            panic!("a scan line has two points");
        };
        assert!((a.x - b.x).abs() < 1.0 && (a.y - b.y).abs() > 100.0);
        assert!(reads_on_a_second_line(
            &turned,
            &reads[0],
            &|| false,
            &mut 0
        ));
    }

    #[test]
    #[cfg(feature = "engine-rxing")]
    fn every_linear_read_but_a_databar_is_held_to_a_second_line_and_a_refused_read_is_still_counted()
     {
        let of_one_length = [
            (Symbology::UpcE, UPCE),
            (Symbology::Ean8, EAN8),
            (Symbology::Ean13, EAN13),
            (Symbology::UpcA, EAN13),
        ];
        let of_any_length = [
            Symbology::Code128,
            Symbology::Code39,
            Symbology::Code93,
            Symbology::Codabar,
            Symbology::Itf,
            Symbology::Telepen,
        ];
        for symbology in crate::report::Symbology::ALL {
            let own = of_one_length
                .iter()
                .find(|(s, _)| *s == symbology)
                .map(|(_, b)| *b);
            let held = own.is_some() || of_any_length.contains(&symbology);
            assert_eq!(needs_second_line(symbology, b"0"), held, "{symbology:?}");
            if let Some(own) = own {
                // the same whatever it carries
                assert_eq!(bars(symbology, b"0"), Some(own), "{symbology:?}");
            }
        }
        // a symbol of any length: about the modules its content takes
        let span = |symbology, raw| bars(symbology, raw).map(|bars| bars.span);
        assert_eq!(span(Symbology::Itf, b"12345678"), Some(64.0));
        assert_eq!(span(Symbology::Code128, b"12345678"), Some(66.0));
        assert_eq!(span(Symbology::Code128, b"ABCDEFGH"), Some(110.0));
        assert_eq!(span(Symbology::Code93, b"ABCDEFGH"), Some(99.0));
        // the modules between the points of each symbology's reads
        assert_eq!((UPCE.span, EAN8.span, EAN13.span), (46.5, 64.0, 92.0));
        // a pass that delivered the single-row UPC-E and another read: the
        // first leaves the outcome and is counted, the second stays
        let flat = upce(140, 70..71);
        let mut outcome = engine::decode_filtered(&flat, engine::FormatFilter::All);
        assert_eq!(outcome.detections.len(), 1);
        let mut kept = outcome.detections[0].clone();
        // a read rule 3 asks nothing of
        kept.symbology = Symbology::DataBar;
        outcome.detections.push(kept);
        let cancel = CancelToken::new();
        let run = Run::new(
            &cancel,
            None,
            (flat.width(), flat.height()),
            Seed::default(),
        );
        assert_eq!(run.hold_to_second_line(&flat, &mut outcome), 1);
        assert_eq!(outcome.detections.len(), 1);
        assert_eq!(outcome.detections[0].symbology, Symbology::DataBar);
        // a read that has its second line is not counted out
        let tall = upce(140, 20..120);
        let mut outcome = engine::decode_filtered(&tall, engine::FormatFilter::All);
        assert_eq!(run.hold_to_second_line(&tall, &mut outcome), 0);
        assert_eq!(outcome.detections.len(), 1);
    }

    #[test]
    #[cfg(feature = "engine-rxing")]
    fn a_stage_counts_a_read_its_second_line_refused_and_confirms_nothing_for_it() {
        // the single-row UPC-E, read on the stage's plane: counted in the
        // trace, never collected, and no confirmation decode is spent on it
        let flat = upce(140, 70..71);
        let cancel = CancelToken::new();
        let mut run = Run::new(
            &cancel,
            None,
            (flat.width(), flat.height()),
            Seed::default(),
        );
        let mut stages = Vec::new();
        let attempts = vec![Attempt::plain(|| flat.clone())];
        run.stage("direct", attempts, engine::FormatFilter::All, &mut stages)
            .unwrap();
        assert_eq!(stages[0].detections_found, 1);
        assert_eq!(run.confirmations.len(), 0);
        assert!(!run.store.settled());
        assert!(!run.store.confirmed(Symbology::UpcE, b"01234565"));
        // with its bars, the same stage collects it and confirms it
        let tall = upce(140, 20..120);
        let mut run = Run::new(
            &cancel,
            None,
            (tall.width(), tall.height()),
            Seed::default(),
        );
        let mut stages = Vec::new();
        let attempts = vec![Attempt::plain(|| tall.clone())];
        run.stage("direct", attempts, engine::FormatFilter::All, &mut stages)
            .unwrap();
        assert_eq!(stages[0].detections_found, 1);
        assert_eq!(run.confirmations.len(), 1);
        assert!(run.store.confirmed(Symbology::UpcE, b"01234565"));
        assert!(run.store.settled());
    }

    #[test]
    #[cfg(feature = "engine-rxing")]
    fn a_upce_read_with_its_add_on_keeps_its_second_line() {
        // rxing appends the two points of a five-digit add-on to the
        // symbol's own: four points, no scan line by their count. The
        // symbol's line is the first two, and the bands beside it stop
        // before the add-on: they read the symbol's digits
        let modules = format!("{UPCE_01234565}000000000{ADD_ON_12345}");
        let tall = barred(&modules, 140, 20..120);
        let reads = upce_reads(&tall);
        assert_eq!(reads.len(), 1);
        assert_eq!(reads[0].raw, b"01234565");
        assert_eq!(reads[0].footprint.kind, Kind::Partial);
        assert_eq!(reads[0].footprint.points.len(), 4);
        assert!(reads_on_a_second_line(&tall, &reads[0], &|| false, &mut 0));
        // on a single row it has none, add-on or not
        let flat = barred(&modules, 140, 70..71);
        let reads = upce_reads(&flat);
        assert_eq!(reads.len(), 1);
        assert_eq!(reads[0].footprint.points.len(), 4);
        assert!(!reads_on_a_second_line(&flat, &reads[0], &|| false, &mut 0));
        // one point is no line
        let mut pointed = upce_reads(&tall).remove(0);
        pointed.footprint.points.truncate(1);
        assert!(!reads_on_a_second_line(&tall, &pointed, &|| false, &mut 0));
    }

    #[test]
    fn a_line_past_the_plane_has_no_second_line() {
        // both points past the last column: the plane holds nothing along
        // the line
        let plane = addressed(100, 30);
        let line = ScanLine::through(at(300.0, 10.5), at(393.0, 10.5), UPCE).unwrap();
        assert_eq!(line.beside(&plane, true), None);
        assert_eq!(line.beside(&plane, false), None);
        assert_eq!(line.turned(&plane, 0.125), None);
    }

    #[test]
    fn a_turned_line_rises_about_the_middle_of_its_points_a_module_deep_either_way() {
        // points 93 px apart on row 50: a module of 2 px, the middle at
        // column 86.5, the columns 12 to 160 of the bands. Five lines, from
        // two rows above the turned one to two below it, an eighth of a
        // pixel across per pixel along
        let plane = addressed(200, 100);
        let line = ScanLine::through(at(40.0, 50.5), at(133.0, 50.5), UPCE).unwrap();
        for (turn, way) in [(0.125f32, 1i64), (-0.125, -1)] {
            let band = line.turned(&plane, turn).unwrap();
            assert_eq!((band.width(), band.height()), (149, 5));
            for (x, y) in (0..149u32).flat_map(|x| (0..5u32).map(move |y| (x, y))) {
                // eighths of the distance to the middle, rounded away from it
                let along = i64::from(x) - 74;
                let rise = way * along.signum() * ((along.abs() + 4) / 8);
                let row = u32::try_from(48 + i64::from(y) + rise).unwrap();
                assert_eq!(
                    pixel(&band, x, y),
                    pixel(&plane, 12 + x, row),
                    "{turn} {x} {y}"
                );
            }
        }
        // the middle line of the five: nine rows up at its first column,
        // on the row at its middle, nine rows down at its last
        let down = line.turned(&plane, 0.125).unwrap();
        assert_eq!(pixel(&down, 0, 2), pixel(&plane, 12, 41));
        assert_eq!(pixel(&down, 74, 2), pixel(&plane, 86, 50));
        assert_eq!(pixel(&down, 148, 2), pixel(&plane, 160, 59));
        assert_eq!(pixel(&down, 74, 0), pixel(&plane, 86, 48));
        assert_eq!(pixel(&down, 74, 4), pixel(&plane, 86, 52));
        let up = line.turned(&plane, -0.125).unwrap();
        assert_eq!(pixel(&up, 0, 2), pixel(&plane, 12, 59));
        assert_eq!(pixel(&up, 148, 2), pixel(&plane, 160, 41));
    }

    #[test]
    fn a_turned_column_leans_about_the_middle_of_its_points() {
        let plane = addressed(100, 200);
        let line = ScanLine::through(at(50.5, 40.0), at(50.5, 133.0), UPCE).unwrap();
        for (turn, way) in [(0.125f32, 1i64), (-0.125, -1)] {
            let band = line.turned(&plane, turn).unwrap();
            assert_eq!((band.width(), band.height()), (5, 149));
            for (x, y) in (0..5u32).flat_map(|x| (0..149u32).map(move |y| (x, y))) {
                let along = i64::from(y) - 74;
                let lean = way * along.signum() * ((along.abs() + 4) / 8);
                let column = u32::try_from(48 + i64::from(x) + lean).unwrap();
                assert_eq!(
                    pixel(&band, x, y),
                    pixel(&plane, column, 12 + y),
                    "{turn} {x} {y}"
                );
            }
        }
    }

    #[test]
    fn a_turned_line_is_a_module_deep_on_either_side() {
        // points 186 px apart: a module of 4 px, nine lines. Points 20 px
        // apart: a module counted as one pixel, three lines
        let plane = addressed(300, 60);
        let line = ScanLine::through(at(57.0, 30.5), at(243.0, 30.5), UPCE).unwrap();
        let band = line.turned(&plane, 0.125).unwrap();
        assert_eq!((band.width(), band.height()), (298, 9));
        let line = ScanLine::through(at(140.0, 30.5), at(160.0, 30.5), UPCE).unwrap();
        let band = line.turned(&plane, 0.125).unwrap();
        assert_eq!((band.width(), band.height()), (48, 3));
        // the same down a column
        let plane = addressed(60, 300);
        let line = ScanLine::through(at(30.5, 57.0), at(30.5, 243.0), UPCE).unwrap();
        let band = line.turned(&plane, 0.125).unwrap();
        assert_eq!((band.width(), band.height()), (9, 298));
        let line = ScanLine::through(at(30.5, 140.0), at(30.5, 160.0), UPCE).unwrap();
        let band = line.turned(&plane, 0.125).unwrap();
        assert_eq!((band.width(), band.height()), (3, 48));
    }

    #[test]
    fn a_turned_line_reads_the_edge_of_the_plane_where_it_leaves_it() {
        // row 5 of twelve: nine rows up at the first column of the line and
        // nine down at its last, both past the plane
        let plane = addressed(200, 12);
        let line = ScanLine::through(at(40.0, 5.5), at(133.0, 5.5), UPCE).unwrap();
        let band = line.turned(&plane, 0.125).unwrap();
        assert_eq!((band.width(), band.height()), (149, 5));
        for y in 0..5 {
            assert_eq!(pixel(&band, 0, y), pixel(&plane, 12, 0), "{y}");
            assert_eq!(pixel(&band, 148, y), pixel(&plane, 160, 11), "{y}");
        }
    }

    /// The UPC-E symbol `01234565`, 4 px per module in a plane of 284 by
    /// 140, its bars cut to a strip 27 rows deep that crosses the plane
    /// 21 rows per 200 columns: downward to the right when `way` is 1,
    /// upward when it is -1.
    #[cfg(feature = "engine-rxing")]
    fn slanted(way: i64) -> LumaImage {
        let data = (0..140u32)
            .flat_map(|y| (0..284u32).map(move |x| (x, y)))
            .map(|(x, y)| {
                let centre = 70 + way * (i64::from(x) - 142) * 21 / 200;
                let module = x.checked_sub(40).map(|inside| (inside / 4) as usize);
                let bar = (i64::from(y) - centre).abs() <= 13
                    && module.and_then(|i| UPCE_01234565.as_bytes().get(i)) == Some(&b'1');
                if bar { 0 } else { 255 }
            })
            .collect();
        LumaImage::new(data, 284, 140)
    }

    #[test]
    #[cfg(feature = "engine-rxing")]
    fn bars_that_hold_no_line_beside_the_first_hold_it_turned_their_way() {
        for (way, turn) in [(1, SECOND_LINE_TURN), (-1, -SECOND_LINE_TURN)] {
            // five rows cross every bar of the strip, and no row three
            // modules from one of them does
            let plane = slanted(way);
            let reads = upce_reads(&plane);
            assert!(!reads.is_empty(), "{way}");
            for read in &reads {
                assert_eq!(read.raw, b"01234565");
                let [a, b] = read.footprint.points[..] else {
                    panic!("a scan line has two points");
                };
                let line = ScanLine::through(a, b, UPCE).unwrap();
                let holds = |band: Option<LumaImage>| {
                    upce_reads(&band.unwrap())
                        .iter()
                        .any(|again| again.raw == read.raw)
                };
                assert!(!holds(line.beside(&plane, true)), "{way}");
                assert!(!holds(line.beside(&plane, false)), "{way}");
                // the line turned the strip's way reads it, the other does
                // not
                assert!(holds(line.turned(&plane, turn)), "{way}");
                assert!(!holds(line.turned(&plane, -turn)), "{way}");
                assert!(reads_on_a_second_line(&plane, read, &|| false, &mut 0));
            }
        }
    }

    #[test]
    #[cfg(feature = "engine-rxing")]
    fn the_first_line_that_reads_ends_the_search_and_a_cancelled_walk_looks_for_none() {
        // the question is asked before each line: once when the first band
        // reads, four times when no line does
        let asked = std::cell::Cell::new(0u32);
        let ask = || {
            asked.set(asked.get() + 1);
            false
        };
        let tall = upce(140, 20..120);
        let reads = upce_reads(&tall);
        assert!(reads_on_a_second_line(&tall, &reads[0], &ask, &mut 0));
        assert_eq!(asked.replace(0), 1);
        let flat = upce(140, 70..71);
        let single = upce_reads(&flat);
        assert!(!reads_on_a_second_line(&flat, &single[0], &ask, &mut 0));
        assert_eq!(asked.replace(0), 4);
        // cancelled: no line is looked for, and the read is not kept
        assert!(!reads_on_a_second_line(&tall, &reads[0], &|| true, &mut 0));
        let cancel = CancelToken::new();
        cancel.cancel();
        let run = Run::new(
            &cancel,
            None,
            (tall.width(), tall.height()),
            Seed::default(),
        );
        let mut outcome = engine::decode_filtered(&tall, engine::FormatFilter::All);
        assert_eq!(outcome.detections.len(), 1);
        assert_eq!(run.hold_to_second_line(&tall, &mut outcome), 1);
        assert_eq!(outcome.detections.len(), 0);
    }

    #[test]
    #[cfg(feature = "engine-rxing")]
    fn a_pass_kept_for_the_plane_keeps_what_its_second_lines_left_and_their_count() {
        // the single-row UPC-E on the walk's working plane: the pass is made
        // once, its read refused once, and the pass an attempt reuses says
        // the same as the first
        let flat = upce(140, 70..71);
        let cancel = CancelToken::new();
        let mut run = Run::new(
            &cancel,
            None,
            (flat.width(), flat.height()),
            Seed::default(),
        );
        run.plane = Some(&flat);
        let before = ENGINE_PASSES.with(std::cell::Cell::get);
        let (first, refused) = run.engine_pass(&flat, engine::FormatFilter::All);
        assert_eq!((first.detections.len(), refused), (0, 1));
        assert_eq!(run.plane_passes.len(), 1);
        assert_eq!(run.plane_passes[0].1.detections.len(), 0);
        assert_eq!(run.plane_passes[0].2, 1);
        let (again, refused) = run.engine_pass(&flat, engine::FormatFilter::All);
        assert_eq!((again.detections.len(), refused), (0, 1));
        assert_eq!(ENGINE_PASSES.with(std::cell::Cell::get), before + 1);
        // an image that is not the plane is read for itself, and kept for
        // no one
        let tall = upce(140, 20..120);
        let (other, refused) = run.engine_pass(&tall, engine::FormatFilter::All);
        assert_eq!((other.detections.len(), refused), (1, 0));
        assert_eq!(run.plane_passes.len(), 1);
    }
}

#[cfg(all(test, feature = "engine-rxing"))]
mod qr_codes_alone {
    //! An attempt runs the rxing passes that read no QR-family symbol only
    //! where something else than QR-family symbols can be read
    //! ([`Run::decode`]): outside the QR Codes known in it, a plane of one
    //! value holds nothing.
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::input::{ImageInput, Limits};
    use crate::transform::normalize;
    use engine::FormatFilter as F;
    use engine::RxingPass::{Whole, WithoutExpanded};
    use pretty_assertions::assert_eq;

    fn point(x: f32, y: f32) -> Point {
        Point { x, y }
    }

    /// A `width` x `height` plane of `value`, the listed pixels at 0.
    fn plane(width: u32, height: u32, value: u8, dark: &[(u32, u32)]) -> LumaImage {
        let mut data = vec![value; (width * height) as usize];
        for &(x, y) in dark {
            data[(y * width + x) as usize] = 0;
        }
        LumaImage::new(data, width, height)
    }

    /// The square from (10, 10) to (30, 30).
    fn square() -> [Point; 4] {
        [
            point(10.0, 10.0),
            point(30.0, 10.0),
            point(30.0, 30.0),
            point(10.0, 30.0),
        ]
    }

    #[test]
    fn a_region_reaches_its_distance_past_each_side_and_no_farther() {
        let square = square();
        let reversed = [square[3], square[2], square[1], square[0]];
        for quad in [square, reversed] {
            // grown by 1.5: a pixel centre exactly that far out is inside,
            // the corners grow square
            let holds = |x, y| flat_outside(&plane(40, 40, 255, &[(x, y)]), &[(quad, 1.5)]);
            for (x, y) in [
                (20, 20),
                (10, 10),
                (31, 20),
                (8, 20),
                (20, 8),
                (20, 31),
                (31, 31),
                (8, 8),
            ] {
                assert!(holds(x, y), "({x}, {y}) is inside {quad:?}");
            }
            for (x, y) in [
                (32, 20),
                (7, 20),
                (20, 7),
                (20, 32),
                (0, 0),
                (39, 39),
                (39, 20),
                (20, 0),
            ] {
                assert!(!holds(x, y), "({x}, {y}) is outside {quad:?}");
            }
        }
    }

    #[test]
    fn a_turned_region_holds_the_pixels_of_its_own_shape() {
        let diamond = [
            point(20.0, 4.0),
            point(36.0, 20.0),
            point(20.0, 36.0),
            point(4.0, 20.0),
        ];
        let holds = |x, y, grown| flat_outside(&plane(40, 40, 255, &[(x, y)]), &[(diamond, grown)]);
        // the centre and a pixel by each corner
        for (x, y) in [(20, 20), (20, 5), (34, 19), (19, 34), (5, 20)] {
            assert!(holds(x, y, 0.0), "({x}, {y}) is inside");
        }
        // the corners of its bounding box
        for (x, y) in [(5, 5), (34, 5), (34, 34), (5, 34)] {
            assert!(!holds(x, y, 0.0), "({x}, {y}) is outside");
        }
        // the centre of (5, 5) is 13 / √2 ≈ 9.19 px out of its nearest side
        assert!(holds(5, 5, 9.5));
        assert!(!holds(5, 5, 9.0));
    }

    #[test]
    fn a_plane_is_flat_outside_its_regions_when_the_pixels_left_have_one_value() {
        // no region: the whole plane, whatever its one value
        assert!(flat_outside(&plane(16, 9, 255, &[]), &[]));
        assert!(flat_outside(&plane(16, 9, 7, &[]), &[]));
        for pixel in [(0, 0), (15, 0), (0, 8), (15, 8), (7, 4)] {
            assert!(!flat_outside(&plane(16, 9, 7, &[pixel]), &[]), "{pixel:?}");
        }
        // a region over the whole plane leaves no pixel to compare
        let noise: Vec<u8> = (0..16u32 * 9)
            .map(|i| u8::try_from(i * 37 % 256).unwrap())
            .collect();
        let everything = [
            point(-1.0, -1.0),
            point(17.0, -1.0),
            point(17.0, 10.0),
            point(-1.0, 10.0),
        ];
        assert!(flat_outside(
            &LumaImage::new(noise, 16, 9),
            &[(everything, 0.0)]
        ));
        // two regions apart, in either order, and a third over both
        let left = [
            point(2.0, 2.0),
            point(6.0, 2.0),
            point(6.0, 7.0),
            point(2.0, 7.0),
        ];
        let right = [
            point(9.0, 2.0),
            point(13.0, 2.0),
            point(13.0, 7.0),
            point(9.0, 7.0),
        ];
        let over = [
            point(4.0, 2.0),
            point(11.0, 2.0),
            point(11.0, 7.0),
            point(4.0, 7.0),
        ];
        let inside = plane(16, 9, 255, &[(3, 3), (10, 5), (12, 6)]);
        assert!(flat_outside(&inside, &[(left, 0.0), (right, 0.0)]));
        assert!(flat_outside(&inside, &[(right, 0.0), (left, 0.0)]));
        for pixel in [(7, 4), (1, 4), (0, 4), (14, 4), (15, 4), (3, 8), (3, 1)] {
            let one = plane(16, 9, 255, &[pixel]);
            assert!(
                !flat_outside(&one, &[(left, 0.0), (right, 0.0)]),
                "{pixel:?}"
            );
        }
        let regions = [(left, 0.0), (over, 0.0), (right, 0.0)];
        assert!(flat_outside(
            &plane(16, 9, 255, &[(5, 3), (8, 4)]),
            &regions
        ));
        assert!(!flat_outside(&plane(16, 9, 255, &[(14, 4)]), &regions));
    }

    #[test]
    fn a_region_that_is_no_convex_quad_of_finite_points_holds_no_pixel() {
        let dark = plane(40, 40, 255, &[(14, 25)]);
        let square = square();
        assert!(flat_outside(&dark, &[(square, 0.0)]));
        let bowtie = [square[0], square[2], square[1], square[3]];
        // three points on one line, or one point twice
        let triangle = [square[0], point(10.0, 20.0), square[3], square[2]];
        let repeated = [square[0], square[0], square[2], square[3]];
        let infinite = [square[0], square[1], point(f32::INFINITY, 30.0), square[3]];
        let unknown = [square[0], square[1], point(f32::NAN, 30.0), square[3]];
        for quad in [bowtie, triangle, repeated, infinite, unknown] {
            assert!(!flat_outside(&dark, &[(quad, 0.0)]), "{quad:?}");
        }
        for grown in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(!flat_outside(&dark, &[(square, grown)]), "{grown}");
        }
    }

    #[test]
    fn a_symbol_is_grown_by_the_mean_side_of_its_grid_over_its_modules() {
        let close = |a: f32, b: f32| (a - b).abs() < 1e-4;
        let square = [
            point(0.0, 0.0),
            point(290.0, 0.0),
            point(290.0, 290.0),
            point(0.0, 290.0),
        ];
        // qr_grid's frame, one module of 10 px past the last row and column
        let frame = [
            point(0.0, 0.0),
            point(300.0, 0.0),
            point(300.0, 300.0),
            point(0.0, 300.0),
        ];
        let measured = |outer, modules| engine::MatrixRegion {
            corners: frame,
            grid: Some(engine::Grid { outer, modules }),
        };
        let (corners, grown_by) = grown(measured(square, 29));
        assert_eq!(corners, square);
        assert!(close(grown_by, 10.0));
        // no grid measured: the region's corners, over the most modules a
        // QR-family symbol has
        let outline = engine::MatrixRegion {
            corners: square,
            grid: None,
        };
        let (corners, grown_by) = grown(outline);
        assert_eq!(corners, square);
        assert!(close(grown_by, 290.0 / 177.0));
        let oblong = [
            point(0.0, 0.0),
            point(290.0, 0.0),
            point(290.0, 145.0),
            point(0.0, 145.0),
        ];
        assert!(close(grown(measured(oblong, 29)).1, 7.5));
        // four sides of 500 px, turned
        let turned = [
            point(0.0, 0.0),
            point(300.0, 400.0),
            point(-100.0, 700.0),
            point(-400.0, 300.0),
        ];
        assert!(close(grown(measured(turned, 177)).1, 500.0 / 177.0));
        assert!(close(grown(measured(turned, 25)).1, 20.0));
        assert!(close(mean_side(turned), 500.0));
    }

    #[test]
    fn only_the_passes_that_read_no_qr_family_symbol_are_left_out() {
        let qr = engine::Formats::of(&[Symbology::QrCode]);
        let both = engine::Formats::of(&[Symbology::QrCode, Symbology::Ean13]);
        let expanded = engine::Formats::of(&[Symbology::QrCode, Symbology::DataBarExpanded]);
        let micro = engine::Formats::of(&[Symbology::MicroQrCode, Symbology::DataBarExpanded]);
        let linear = engine::Formats::of(&[Symbology::Ean13]);
        let linears = engine::Formats::of(&[Symbology::Ean13, Symbology::DataBarExpanded]);
        // the DataBar Expanded reader's own pass, where a QR-family reader
        // runs; every pass, where none does
        assert_eq!(narrowed(F::All), Some(Some(WithoutExpanded(F::All))));
        for set in [expanded, micro] {
            assert_eq!(
                narrowed(F::Set(set)),
                Some(Some(WithoutExpanded(F::Set(set))))
            );
        }
        assert_eq!(narrowed(F::NonQr), Some(None));
        assert_eq!(narrowed(F::Set(linear)), Some(None));
        assert_eq!(narrowed(F::Set(linears)), Some(None));
        // nothing to leave out: the pass reads QR-family symbols and no
        // DataBar Expanded, or one symbology, or nothing at all
        for filter in [
            F::Set(both),
            F::QrFamily,
            F::Set(qr),
            F::Set(engine::Formats::of(&[])),
            F::Only(Symbology::QrCode),
            F::Only(Symbology::Ean13),
            F::Only(Symbology::DataBarExpanded),
        ] {
            assert_eq!(narrowed(filter), None, "{filter:?}");
        }
    }

    /// A QR Code of `url`, `scale` px a module, four modules of margin.
    fn qr_code(url: &str, scale: u32) -> LumaImage {
        let code = qrcode::QrCode::with_error_correction_level(url, qrcode::EcLevel::M).unwrap();
        let img = code
            .render::<image::Luma<u8>>()
            .module_dimensions(scale, scale)
            .build();
        let dims = (img.width(), img.height());
        LumaImage::new(img.into_raw(), dims.0, dims.1)
    }

    /// The rxing passes `work` runs on this thread, and what it returns.
    fn rxing_passes<T>(work: impl FnOnce() -> T) -> (Vec<engine::RxingPass>, T) {
        engine::RXING_PASSES.with(|passes| passes.replace(Some(Vec::new())));
        let value = work();
        let passes = engine::RXING_PASSES.with(|passes| passes.replace(None));
        (passes.unwrap(), value)
    }

    /// An unbounded walk of `luma` for `formats`: its rxing passes, what it
    /// publishes and the stages it ran.
    fn walked(
        luma: &LumaImage,
        formats: &[Symbology],
    ) -> (
        Vec<engine::RxingPass>,
        Vec<(Symbology, String)>,
        Vec<String>,
    ) {
        let input = ImageInput::luma8(luma.data(), luma.width(), luma.height());
        let planes = normalize(&input, &Limits::default()).unwrap();
        let mut config = ScanConfig::full();
        config.budget_ms = None;
        config.formats = formats.to_vec();
        let (passes, outcome) =
            rxing_passes(|| run(&planes, &config, &CancelToken::new(), None).unwrap());
        let published = outcome
            .merged
            .iter()
            .map(|d| (d.symbology, d.text.clone()))
            .collect();
        let stages = outcome
            .trace
            .stages
            .iter()
            .map(|s| s.stage.clone())
            .collect();
        (passes, published, stages)
    }

    #[test]
    fn a_qr_code_on_a_plain_background_leaves_out_what_reads_no_qr_code() {
        let url = "https://qrcode-ai.com/qr-codes-alone";
        let luma = qr_code(url, 20);
        assert!(luma.width() > 512, "the pyramid runs");
        let (passes, published, stages) = walked(&luma, &[]);
        // the pyramid's pass leaves out the DataBar Expanded reader's own
        // pass, and the completion of the other families outside the QR
        // Code finds one value there: no pass
        assert_eq!(passes, [WithoutExpanded(F::All)]);
        assert_eq!(published, [(Symbology::QrCode, url.to_owned())]);
        assert_eq!(stages, ["pyramid", "direct"]);
        // what a scan for QR Code alone reads, and stops at
        let qr = engine::Formats::of(&[Symbology::QrCode]);
        let (passes, alone, stages) = walked(&luma, &[Symbology::QrCode]);
        assert_eq!(passes, [Whole(F::Set(qr))]);
        assert_eq!(alone, published);
        assert_eq!(stages, ["pyramid"]);
        // a list of QR Code and EAN-13 reads both at the pyramid, nothing
        // to leave out there; its completion for EAN-13 finds one value
        let both = engine::Formats::of(&[Symbology::QrCode, Symbology::Ean13]);
        let (passes, listed, stages) = walked(&luma, &[Symbology::QrCode, Symbology::Ean13]);
        assert_eq!(passes, [Whole(F::Set(both))]);
        assert_eq!(listed, published);
        assert_eq!(stages, ["pyramid", "direct"]);
    }

    /// A white picture ruled with black lines, one row in four: nothing to
    /// read, and no part of one value.
    fn ruled_page(side: u32) -> LumaImage {
        let data = (0..side)
            .flat_map(|y| vec![if y % 4 == 0 { 0u8 } else { 255 }; side as usize])
            .collect();
        LumaImage::new(data, side, side)
    }

    #[test]
    fn the_small_copy_is_read_for_the_qr_family_alone() {
        let page = ruled_page(600);
        let input = ImageInput::luma8(page.data(), 600, 600);
        let planes = normalize(&input, &Limits::default()).unwrap();
        let mut config = ScanConfig::frame();
        config.budget_ms = None;
        let walk = |config: &ScanConfig| {
            let (passes, outcome) =
                rxing_passes(|| run(&planes, config, &CancelToken::new(), None).unwrap());
            let stages = outcome.trace.stages.iter().map(|s| s.stage.as_str());
            assert_eq!(stages.collect::<Vec<_>>(), ["pyramid", "direct", "small"]);
            passes
        };
        assert_eq!(
            walk(&config),
            [Whole(F::All), Whole(F::All), Whole(F::QrFamily)]
        );
        // under a list, the listed symbologies of that family alone
        config.formats = vec![Symbology::Ean13, Symbology::QrCode];
        let both = F::Set(engine::Formats::of(&config.formats));
        let qr = F::Set(engine::Formats::of(&[Symbology::QrCode]));
        assert_eq!(walk(&config), [Whole(both), Whole(both), Whole(qr)]);
    }

    #[test]
    fn a_qr_code_with_one_other_pixel_beside_it_is_read_with_every_family() {
        let url = "https://qrcode-ai.com/qr-codes-alone";
        let mut data = qr_code(url, 20).data().to_vec();
        let side = qr_code(url, 20).width();
        // one pixel of the margin, a step darker
        data[(side * side - 1) as usize] = 254;
        let luma = LumaImage::new(data, side, side);
        let (passes, published, stages) = walked(&luma, &[]);
        // the other families, then the QR family, around the code
        assert_eq!(passes, [Whole(F::All), Whole(F::NonQr), Whole(F::QrFamily)]);
        assert_eq!(published, [(Symbology::QrCode, url.to_owned())]);
        assert_eq!(stages, ["pyramid", "direct"]);
    }

    #[test]
    fn two_qr_codes_read_at_full_size_are_looked_around_and_one_is_not() {
        let urls = ["https://qrcode-ai.com/one", "https://qrcode-ai.com/two"];
        // under the pyramid's size, so that the direct stage reads first
        let codes = urls.map(|url| qr_code(url, 4));
        let (side, width) = (codes[0].width() as usize, 2 * codes[0].width() as usize);
        assert!(width <= 512);
        for shown in [1, 2] {
            let mut data = vec![255; width * side];
            for (n, code) in codes.iter().take(shown).enumerate() {
                for (row, line) in code.data().chunks(side).enumerate() {
                    let at = row * width + n * side;
                    data[at..at + side].copy_from_slice(line);
                }
            }
            // one pixel of the margin, a step darker: the page holds
            // something else than the codes
            data[width * side - 1] = 254;
            let page = LumaImage::new(data, 2 * codes[0].width(), codes[0].height());
            let (passes, mut published, stages) = walked(&page, &[]);
            let expected = [Whole(F::All), Whole(F::QrFamily)];
            assert_eq!(passes, expected[..shown], "{shown} shown");
            published.sort_by(|a, b| a.1.cmp(&b.1));
            let read: Vec<&str> = published.iter().map(|(_, text)| text.as_str()).collect();
            assert_eq!(read, urls[..shown]);
            assert_eq!(stages, ["direct"]);
        }
    }

    #[test]
    fn a_qr_code_beside_a_barcode_is_read_with_every_family() {
        let bytes = include_bytes!("../../../fixtures/symbology/mixed-code128-qr.png");
        let planes = normalize(&ImageInput::encoded(bytes), &Limits::default()).unwrap();
        let (passes, mut published, _) = walked(&planes.luma, &[]);
        assert_eq!(passes.first(), Some(&Whole(F::All)), "{passes:?}");
        published.sort_by(|a, b| a.1.cmp(&b.1));
        assert_eq!(
            published,
            [
                (Symbology::Code128, "STOCK-4827".to_owned()),
                (Symbology::QrCode, "https://qrc-ai.com/76xMa".to_owned())
            ]
        );
    }

    #[test]
    fn a_qr_code_the_walk_admitted_leaves_out_what_reads_no_qr_code_in_a_later_attempt() {
        let url = "https://qrcode-ai.com/qr-codes-alone";
        let luma = qr_code(url, 4);
        let dims = (luma.width(), luma.height());
        let inverted = transform::invert(&luma);
        let cancel = CancelToken::new();
        let mut stages = Vec::new();
        // the inverted plane alone: qr_grid measures no grid there, and rxing
        // reads every family
        let mut alone = Run::new(&cancel, None, dims, Seed::default());
        let (passes, stop) = rxing_passes(|| {
            alone.stage(
                "pin",
                vec![Attempt::inverting(|| inverted.clone())],
                F::All,
                &mut stages,
            )
        });
        assert!(!stop.unwrap());
        assert_eq!(passes, [Whole(F::All)]);
        // after the plain plane, whose QR Code the walk admitted
        let mut run = Run::new(&cancel, None, dims, Seed::default());
        let (passes, stop) = rxing_passes(|| {
            run.stage(
                "pin",
                vec![
                    Attempt::plain(|| luma.clone()),
                    Attempt::inverting(|| inverted.clone()),
                ],
                F::All,
                &mut stages,
            )
        });
        assert!(!stop.unwrap());
        assert_eq!(passes, [WithoutExpanded(F::All), WithoutExpanded(F::All)]);
    }

    /// A QR Code of `version` for `url` at EC level M, `scale` px a module,
    /// four modules of margin, with one dark pixel at mid-height `out` px
    /// right of its right edge; and its modules along a side.
    fn qr_code_dotted(url: &str, version: i16, scale: u32, out: u32) -> (LumaImage, u32) {
        let code =
            qrcode::QrCode::with_version(url, qrcode::Version::Normal(version), qrcode::EcLevel::M)
                .unwrap();
        let img = code
            .render::<image::Luma<u8>>()
            .module_dimensions(scale, scale)
            .build();
        let (width, height) = (img.width(), img.height());
        let mut data = img.into_raw();
        let modules = u32::try_from(code.width()).unwrap();
        let edge = (4 + modules) * scale;
        data[((height / 2) * width + edge + out) as usize] = 0;
        (LumaImage::new(data, width, height), modules)
    }

    #[test]
    fn a_dark_pixel_half_a_module_out_of_a_qr_code_leaves_out_what_reads_no_qr_code() {
        // version 6 at 10 px a module: 490 px, no pyramid. The pixel
        // centre 5.5 px out is inside the grid grown by one module (10 px);
        // 15.5 px out, outside it. Over 21 modules instead of the grid's 41
        // the growth would be 19.5 px and hold both
        let url = "https://qrcode-ai.com/one-module";
        for (out, pass) in [(5, WithoutExpanded(F::All)), (15, Whole(F::All))] {
            let (luma, modules) = qr_code_dotted(url, 6, 10, out);
            assert_eq!((luma.width(), modules), (490, 41));
            let (passes, published, stages) = walked(&luma, &[]);
            assert_eq!(passes, [pass], "{out} px out");
            assert_eq!(published, [(Symbology::QrCode, url.to_owned())]);
            assert_eq!(stages, ["direct"]);
        }
    }

    #[test]
    fn a_region_the_walk_admitted_is_grown_by_one_module_of_its_own_grid() {
        // the plane read, then the plane inverted, where qr_grid measures no
        // grid: only the region the walk admitted out of the first attempt
        // decides, grown by one module of the 41 qr_grid measured — the pixel
        // 5.5 px out inside it, 15.5 px out outside
        let url = "https://qrcode-ai.com/one-module";
        for (out, pass) in [(5, WithoutExpanded(F::All)), (15, Whole(F::All))] {
            let (luma, _) = qr_code_dotted(url, 6, 10, out);
            let dims = (luma.width(), luma.height());
            let inverted = transform::invert(&luma);
            let cancel = CancelToken::new();
            let mut run = Run::new(&cancel, None, dims, Seed::default());
            let mut stages = Vec::new();
            let (passes, stop) = rxing_passes(|| {
                run.stage(
                    "pin",
                    vec![
                        Attempt::plain(|| luma.clone()),
                        Attempt::inverting(|| inverted.clone()),
                    ],
                    F::All,
                    &mut stages,
                )
            });
            assert!(!stop.unwrap());
            assert_eq!(passes, [pass, pass], "{out} px out");
            let modules: Vec<_> = run
                .store
                .qr_regions()
                .iter()
                .map(|region| region.grid.map(|grid| grid.modules))
                .collect();
            assert_eq!(modules, [Some(41)]);
        }
    }

    #[test]
    fn a_region_rxing_alone_outlined_is_grown_by_its_side_over_177() {
        // a Micro QR M3, 15 modules of 6 px from x = 24 to 114: qr_grid reads
        // no Micro QR, so the walk admits rxing's outline of it, with no
        // grid, and grows it by 90 / 177 px. The plane read (nothing known
        // yet: every pass), then the plane inverted: a pixel just past the
        // symbol (centre 114.5) lies inside the region, one a pixel farther
        // (115.5) outside; over the symbol's own 15 modules the growth would
        // be 6 px and hold the pixel 3 px out too
        let micro = crate::rescue::test_symbols::from_segments(
            qrcode::Version::Micro(3),
            qrcode::EcLevel::M,
            |b| b.push_byte_data(b"micro"),
        );
        for (out, pass) in [
            (0, WithoutExpanded(F::All)),
            (1, Whole(F::All)),
            (3, Whole(F::All)),
        ] {
            let (width, height) = (micro.width(), micro.height());
            let mut data = micro.data().to_vec();
            data[(height / 2 * width + 114 + out) as usize] = 0;
            let luma = LumaImage::new(data, width, height);
            let inverted = transform::invert(&luma);
            let cancel = CancelToken::new();
            let mut run = Run::new(&cancel, None, (width, height), Seed::default());
            let mut stages = Vec::new();
            let (passes, stop) = rxing_passes(|| {
                run.stage(
                    "pin",
                    vec![
                        Attempt::plain(|| luma.clone()),
                        Attempt::inverting(|| inverted.clone()),
                    ],
                    F::All,
                    &mut stages,
                )
            });
            assert!(!stop.unwrap());
            assert_eq!(passes, [Whole(F::All), pass], "{out} px out");
            let regions: Vec<_> = run
                .store
                .qr_regions()
                .iter()
                .map(|region| (region.corners[0], region.grid))
                .collect();
            assert_eq!(regions, [(Point { x: 24.5, y: 24.5 }, None)]);
        }
    }

    #[test]
    fn a_dark_pixel_past_one_module_of_a_large_qr_code_lets_every_family_read() {
        // version 20 at 4 px a module: 97 modules, 420 px. The pixel centre
        // 6.5 px out is past one module (4 px); over 21 modules the growth
        // would be 18.5 px and leave out what reads no QR code. 2.5 px out, it
        // is within one module
        let url = "https://qrcode-ai.com/version-twenty";
        for (out, pass) in [(6, Whole(F::All)), (2, WithoutExpanded(F::All))] {
            let (luma, modules) = qr_code_dotted(url, 20, 4, out);
            assert_eq!((luma.width(), modules), (420, 97));
            let (passes, published, _) = walked(&luma, &[]);
            assert_eq!(passes.first(), Some(&pass), "{out} px out: {passes:?}");
            assert_eq!(published, [(Symbology::QrCode, url.to_owned())]);
        }
    }

    /// The one attempt of `luma` under every format: its rxing passes, and
    /// the modules along a side of each grid `qr_grid` located there, as the
    /// narrowing question measures them.
    fn one_attempt(luma: &LumaImage) -> (Vec<engine::RxingPass>, Vec<Option<u16>>) {
        let cancel = CancelToken::new();
        let run = Run::new(
            &cancel,
            None,
            (luma.width(), luma.height()),
            Seed::default(),
        );
        let (passes, outcome) = rxing_passes(|| run.decode(luma, F::All));
        let modules = outcome
            .rescue
            .iter()
            .map(|candidate| located_region(candidate).grid.map(|grid| grid.modules))
            .collect();
        (passes, modules)
    }

    /// The data codewords of a version 2-M symbol and the 12 of them to
    /// invert: more than its 8 correctable errors.
    fn unreadable() -> (Vec<u8>, Vec<usize>) {
        let data =
            crate::rescue::test_symbols::stream("0100 00000011 01100001 01100010 01100011 0000");
        (data, (0..12).collect())
    }

    #[test]
    fn a_grid_qr_grid_locates_on_white_is_a_qr_code_known_in_the_attempt() {
        // a version 2 grid past its error correction: qr_grid reads nothing and
        // locates the grid by its format information, 25 modules a side
        let (data, corrupt) = unreadable();
        // the premise: clean, the stream reads "abc", and its corrupted
        // codewords, distinct ones of the symbol's 44, are more than the 8
        // errors its 16 error correction codewords correct
        let clean = crate::rescue::test_symbols::from_codewords(
            qrcode::Version::Normal(2),
            qrcode::EcLevel::M,
            &data,
        );
        let (_, published, _) = walked(&clean, &[]);
        assert_eq!(published, [(Symbology::QrCode, "abc".to_owned())]);
        let distinct: std::collections::BTreeSet<usize> = corrupt.iter().copied().collect();
        assert!(distinct.len() > 8, "{corrupt:?}");
        assert!(distinct.iter().all(|&index| index < 44), "{corrupt:?}");
        let luma = crate::rescue::test_symbols::from_corrupted_codewords(
            qrcode::Version::Normal(2),
            qrcode::EcLevel::M,
            &data,
            &corrupt,
        );
        let read = engine::decode_filtered(&luma, F::All);
        assert_eq!(read.detections.len(), 0, "{:?}", read.detections);
        assert_eq!(
            one_attempt(&luma),
            (vec![WithoutExpanded(F::All)], vec![Some(25)])
        );
    }

    #[test]
    fn a_grid_whose_format_information_does_not_read_is_no_qr_code_known() {
        // the same grid, both copies of its format information light (five
        // bits from any format word, past the three a reader corrects): no
        // grid located, nothing known, every pass runs
        let (data, corrupt) = unreadable();
        // the premise: clean, the stream reads "abc", and its corrupted
        // codewords, distinct ones of the symbol's 44, are more than the 8
        // errors its 16 error correction codewords correct
        let clean = crate::rescue::test_symbols::from_codewords(
            qrcode::Version::Normal(2),
            qrcode::EcLevel::M,
            &data,
        );
        let (_, published, _) = walked(&clean, &[]);
        assert_eq!(published, [(Symbology::QrCode, "abc".to_owned())]);
        let distinct: std::collections::BTreeSet<usize> = corrupt.iter().copied().collect();
        assert!(distinct.len() > 8, "{corrupt:?}");
        assert!(distinct.iter().all(|&index| index < 44), "{corrupt:?}");
        let (mut colors, width) = crate::rescue::test_symbols::codeword_colors(
            qrcode::Version::Normal(2),
            qrcode::EcLevel::M,
            &data,
            &corrupt,
        );
        let far = width - 1;
        let format = (0..=8)
            .filter(|&i| i != 6)
            .flat_map(|i| [(i, 8), (8, i)])
            .chain((0..7).map(|i| (8, far - i)))
            .chain((0..8).map(|i| (far - i, 8)));
        for (x, y) in format {
            colors[y * width + x] = qrcode::Color::Light;
        }
        let luma = crate::rescue::test_symbols::render(&colors, width);
        assert_eq!(one_attempt(&luma), (vec![Whole(F::All)], vec![]));
    }

    #[test]
    fn a_grid_qr_grid_refuses_on_white_is_a_qr_code_known_in_the_attempt() {
        // a 111xxxxx designator: the grid verifies and its stream is refused
        let data = crate::rescue::test_symbols::stream(
            "0111 11100000 0100 00000011 01100001 01100010 01100011 0000",
        );
        let luma = crate::rescue::test_symbols::from_codewords(
            qrcode::Version::Normal(1),
            qrcode::EcLevel::M,
            &data,
        );
        let cancel = CancelToken::new();
        let run = Run::new(
            &cancel,
            None,
            (luma.width(), luma.height()),
            Seed::default(),
        );
        let (passes, outcome) = rxing_passes(|| run.decode(&luma, F::All));
        assert_eq!(passes, [WithoutExpanded(F::All)]);
        let modules: Vec<_> = outcome
            .refused
            .iter()
            .map(|refusal| refusal.grid.map(|grid| grid.modules))
            .collect();
        assert_eq!(modules, [Some(21)]);
    }
}

#[cfg(all(test, feature = "engine-qr-grid", feature = "engine-rxing"))]
mod second_look {
    //! The second look at an image is the last thing a scan does
    //! (07-pipeline property 6), but for the look for a code with a pattern
    //! out of sight (property 10) and the one for a small or blurred code
    //! (property 11): what comes before each, which images they are at, and
    //! what they change.
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::rescue::test_symbols::{code_of, inked};
    use crate::transform::{gaussian_blur, normalize};
    use crate::{ImageInput, Limits, ScanReport, Scanner};

    fn unbounded() -> ScanConfig {
        // not a struct expression: cargo-mutants lists the fields of one even
        // in the code that .cargo/mutants.toml leaves out
        let mut config = ScanConfig::full();
        config.budget_ms = None;
        config
    }

    /// The report of a scan and what it did, in order.
    fn scanned(input: ImageInput<'_>, config: ScanConfig) -> (ScanReport, Vec<&'static str>) {
        DONE.with_borrow_mut(Vec::clear);
        let scanner = Scanner::builder().profile(ScanProfile::Custom(config));
        let report = scanner.build().scan(input).unwrap();
        (report, DONE.take())
    }

    fn texts(report: &ScanReport) -> Vec<&str> {
        let read = report.detections.iter();
        read.map(|read| read.content.text.as_str()).collect()
    }

    /// A code beside a lamp, in a light that falls to a fifth from its left to
    /// the lamp: a second look alone reads it.
    fn at_dusk() -> LumaImage {
        let even = inked(&[(&code_of(b"beside a lamp", 8), true)], 70);
        let (width, height) = (even.width(), even.height());
        let data = even.data().iter().zip((0..width).cycle());
        let data = data.map(|(&pixel, x)| match pixel {
            255 => 255,
            ink => u8::try_from(u32::from(ink) * 2 * (5 * width - 4 * x) / (5 * width)).unwrap(),
        });
        LumaImage::new(data.collect(), width, height)
    }

    /// A code that the walk reads beside one that it does not.
    fn a_pair() -> LumaImage {
        let codes = [
            (&code_of(b"in the shade", 2)[..], false),
            (&code_of(b"beside a lamp", 7)[..], true),
        ];
        inked(&codes, 70)
    }

    fn input(luma: &LumaImage) -> ImageInput<'_> {
        ImageInput::luma8(luma.data(), luma.width(), luma.height())
    }

    /// The walk of an image alone, without a limit of time.
    fn walked(luma: &LumaImage) -> LadderOutcome {
        let planes = normalize(&input(luma), &Limits::default()).unwrap();
        run(&planes, &unbounded(), &CancelToken::new(), None).unwrap()
    }

    /// Every attempt of every stage comes before a second look, those over
    /// the opposite background too, and the judgment of a detection that the
    /// walk read. Whatever a scan plans is then as early as without the look.
    #[test]
    fn a_second_look_is_the_last_thing_a_scan_does() {
        let stages = |report: &ScanReport| -> Vec<(String, u32)> {
            let stages = report.trace.stages.iter();
            let tried = stages.map(|one| (one.stage.clone(), one.transforms_tried));
            tried.collect()
        };
        let order = |report: &ScanReport, last: [&'static str; 2]| -> Vec<&'static str> {
            let tried: u32 = stages(report).iter().map(|(_, tried)| tried).sum();
            let attempts = std::iter::repeat_n("attempt", tried as usize);
            attempts.chain(last).collect()
        };
        let every = ["direct", "enhance", "deep", "small"];

        let dusk = at_dusk();
        let (report, done) = scanned(input(&dusk), unbounded());
        assert_eq!(texts(&report), ["beside a lamp"]);
        assert!(report.score.is_some(), "the new primary is judged");
        assert!(stages(&report).iter().map(|(name, _)| name).eq(every));
        assert_eq!(done, order(&report, ["look", "judge"]));

        // one clear pixel in the corner: a scan that reads nothing over one
        // background walks over the other
        let mut rgba: Vec<u8> = dusk
            .data()
            .iter()
            .flat_map(|&luma| [luma, luma, luma, 255])
            .collect();
        rgba[3] = 0;
        let clear = ImageInput::rgba8(&rgba, dusk.width(), dusk.height());
        let (report, done) = scanned(clear, unbounded());
        assert_eq!(texts(&report), ["beside a lamp"]);
        let names = every.iter().chain(&every);
        assert!(stages(&report).iter().map(|(name, _)| name).eq(names));
        assert_eq!(done, order(&report, ["look", "judge"]));

        // the two transforms of the second stage are the pass for the other
        // families and the look around the code read: its image is the larger
        let (report, done) = scanned(input(&a_pair()), unbounded());
        assert_eq!(texts(&report), ["in the shade", "beside a lamp"]);
        let walk = [("pyramid".to_owned(), 1), ("direct".to_owned(), 2)];
        assert_eq!(stages(&report), walk);
        assert_eq!(done, order(&report, ["judge", "look"]));
        let found = report.trace.stages.iter().map(|one| one.detections_found);
        assert!(found.eq([1, 1]), "its read counts where its image is");
    }

    /// A walk that ends with the direct stage, as that of the camera profile
    /// does, keeps no image and plans no second look: none is missing then,
    /// whatever the time.
    #[test]
    fn a_camera_takes_no_second_look() {
        let (dusk, pair) = (at_dusk(), a_pair());
        let frame = ScanProfile::Frame.config();
        for (luma, read) in [(&dusk, &[][..]), (&pair, &["in the shade"][..])] {
            for budget_ms in [None, frame.budget_ms] {
                let config = ScanConfig {
                    budget_ms,
                    ..frame.clone()
                };
                let (report, done) = scanned(input(luma), config);
                assert!(!done.contains(&"look"), "{done:?}");
                if budget_ms.is_none() {
                    assert_eq!(texts(&report), read);
                    assert_eq!(report.trace.budget_exhausted, Some(false));
                }
            }
        }
        // either of the later stages makes it a walk that goes on
        for (enhance, deep) in [(true, false), (false, true)] {
            let config = ScanConfig {
                budget_ms: None,
                enhance,
                deep,
                ..frame.clone()
            };
            let (report, done) = scanned(input(&pair), config);
            assert_eq!(texts(&report), ["in the shade", "beside a lamp"]);
            assert_eq!(done.last(), Some(&"look"));
        }
    }

    /// What the small copy read is among the reads a second look adds to: it
    /// stays, and its place asks for no look.
    #[test]
    fn a_second_look_adds_to_the_small_copy() {
        let dusk = at_dusk();
        let one = code_of(b"on the small copy", 8);
        let small = walked(&inked(&[(&one, true)], 0));
        assert_eq!(small.merged.len(), 1);
        let mut outcome = walked(&dusk);
        let saturation = Saturation::default();
        let published = Published {
            merged: small.merged,
            contents: small.contents,
            saturation,
            late: false,
        };
        outcome.with_small_copy = Some((published, small.store));
        assert!(outcome.adopt_small_copy());
        let read = outcome.merged.iter().map(|one| &one.text[..]);
        assert!(read.eq(["on the small copy"]));
        assert!(outcome.store.reads_a_qr_code(), "its reads come along");
        // the first code stands where the second would: nothing is outside it
        let is_new = outcome.look_again(&dusk, &CancelToken::new(), None);
        assert!(!is_new.unwrap());
        assert_eq!(outcome.merged.len(), 1);

        // beside a code of the small copy, the other one is read too
        let pair = a_pair();
        let mut first = walked(&pair);
        let kept = first.kept.take();
        let mut late = walked(&LumaImage::new(vec![255; 200 * 200], 200, 200));
        late.kept = kept;
        late.with_small_copy = Some((
            Published {
                merged: first.merged,
                contents: first.contents,
                saturation,
                late: false,
            },
            first.store,
        ));
        assert!(late.adopt_small_copy());
        late.look_again(&pair, &CancelToken::new(), None).unwrap();
        let read = late.merged.iter().map(|one| &one.text[..]);
        assert!(read.eq(["in the shade", "beside a lamp"]));
    }

    /// The codes read by their light rings alone come after what a scan read, as
    /// far as there is room, and change nothing before them. One whose content was
    /// read is none more. They are the first ones only where nothing was read.
    #[test]
    fn codes_without_a_margin_come_last() {
        let page = inked(&[(&code_of(b"in its margin", 8), true)], 0);
        let blank = LumaImage::new(vec![255; 200 * 200], 200, 200);
        let without = |names: &[String]| {
            let mut store = ReadStore::default();
            for (name, attempt) in names.iter().zip(0..) {
                let key = ContentKey {
                    raw: name.clone().into_bytes(),
                    eci: EciEvidence::NoEci,
                    fnc1: Fnc1::None,
                };
                let rank = Rank {
                    attempt,
                    ..Rank::default()
                };
                store.collect(Read::new(Symbology::QrCode, key, EngineKind::QrGrid, rank));
            }
            store
        };
        let names = |count: u32| (0..count).map(|n| format!("bare {n}")).collect::<Vec<_>>();
        let max = u32::try_from(engine::reconcile::MAX_DETECTIONS).unwrap();
        let read = "in its margin".to_owned();
        let known = vec![read.clone()];
        let past = Some(Instant::now());
        for (image, bare, added, is_full) in [
            (&page, vec![], 0, false),
            (&page, known.clone(), 0, false),
            (&page, [known, names(2)].concat(), 2, false),
            (&page, names(max - 1), max - 1, false),
            (&page, names(max), max - 1, true),
            (&blank, vec![], 0, false),
            (&blank, names(2), 2, false),
        ] {
            let mut outcome = walked(image);
            let before: Vec<_> = outcome.merged.iter().map(|one| one.text.clone()).collect();
            let direct = |outcome: &LadderOutcome| {
                let mut stages = outcome.trace.stages.iter();
                let direct = stages.find(|one| one.stage == "direct");
                direct.map(|stage| stage.detections_found)
            };
            let found = direct(&outcome).unwrap();
            outcome.without_margin = without(&bare);
            // they are read already: the time that has passed ends nothing
            let is_new = outcome.add_without_margin(image, &CancelToken::new(), past);
            assert_eq!(is_new.unwrap(), before.is_empty() && added > 0);
            let bare = bare.into_iter().filter(|name| *name != read);
            let want = before.iter().cloned().chain(bare.take(added as usize));
            let now: Vec<_> = outcome.merged.iter().map(|one| one.text.clone()).collect();
            assert_eq!(now, want.collect::<Vec<_>>());
            let told = outcome.contents.iter().map(|(key, _)| &key.raw[..]);
            assert!(told.eq(now.iter().map(String::as_bytes)));
            assert_eq!(direct(&outcome), Some(found + added));
            assert_eq!(outcome.trace.saturation.unwrap().detections, is_full);
            // the same bytes in another character set are another content
            let key = ContentKey {
                raw: read.clone().into_bytes(),
                eci: EciEvidence::Signalled,
                fnc1: Fnc1::None,
            };
            let other = Read::new(Symbology::QrCode, key, EngineKind::QrGrid, Rank::default());
            let mut with_other = walked(image);
            with_other.without_margin.collect(other);
            let is_new = with_other.add_without_margin(image, &CancelToken::new(), None);
            assert_eq!(is_new.unwrap(), before.is_empty());
            assert_eq!(with_other.merged.len(), before.len() + 1);
            // once
            let again = outcome.add_without_margin(image, &CancelToken::new(), None);
            assert!(!again.unwrap() && outcome.merged.len() == now.len());
        }
    }

    /// The walk over the opposite background publishes what this one had set
    /// aside too. That alone is no read of it: this walk stays the one of the
    /// scan, with what its small copy read.
    #[test]
    fn a_walk_that_reads_what_was_set_aside_adds_nothing() {
        let read = |bytes: &[u8]| walked(&inked(&[(&code_of(bytes, 8), true)], 0));
        let of = |outcome: &LadderOutcome| {
            let read = outcome.merged.iter().map(|one| one.text.clone());
            read.collect::<Vec<_>>()
        };
        for (other, has_small_copy, want) in [
            (&b"set aside"[..], true, "on the small copy"),
            (b"set aside", false, "set aside"),
            (b"over there", true, "over there"),
        ] {
            let (mut first, small) = (read(b"set aside"), read(b"on the small copy"));
            first.found = false;
            let published = Published {
                merged: small.merged,
                contents: small.contents,
                saturation: Saturation::default(),
                late: false,
            };
            first.with_small_copy = has_small_copy.then_some((published, small.store));
            assert_eq!(first.fold_fallback(read(other)), want == "over there");
            assert_eq!(of(&first), [want]);
        }
    }

    /// Past the deadline no second look starts, and the report says that a
    /// planned part of the scan is missing; a cancelled scan gives no report.
    #[test]
    fn no_second_look_starts_past_the_deadline() {
        let dusk = at_dusk();
        let cancel = CancelToken::new();
        for is_late in [true, false] {
            let mut outcome = walked(&dusk);
            assert_eq!(outcome.trace.budget_exhausted, Some(false));
            assert!(outcome.merged.is_empty() && outcome.kept.is_some());
            DONE.with_borrow_mut(Vec::clear);
            let deadline = is_late.then(Instant::now);
            let is_new = outcome.look_again(&dusk, &cancel, deadline).unwrap();
            assert_eq!(is_new, !is_late);
            assert_eq!(outcome.merged.len(), usize::from(!is_late));
            assert_eq!(outcome.contents.len(), usize::from(!is_late));
            assert_eq!(outcome.trace.budget_exhausted, Some(is_late));
            assert_eq!(DONE.take().len(), usize::from(!is_late));
            assert!(outcome.kept.is_none(), "one look at most");
        }
        cancel.cancel();
        let cancelled = walked(&dusk).look_again(&dusk, &cancel, None);
        assert_eq!(cancelled.unwrap_err().code(), "QRS-005");
    }

    /// Patterns that a code read since holds ask for no second look, and none
    /// is missing then, whatever the time.
    #[test]
    fn a_code_read_since_takes_no_second_look() {
        let cancel = CancelToken::new();
        let past = Some(Instant::now());
        for (at, look, is_planned) in [
            ((60, 60), Look::Again, false),
            ((60, 5), Look::Again, true),
            ((60, 5), Look::Past, false),
        ] {
            let mut run = Run::new(&cancel, past, (200, 200), Seed::default());
            let key = ContentKey {
                raw: b"read".to_vec(),
                eci: EciEvidence::NoEci,
                fnc1: Fnc1::None,
            };
            let corners = [(50.0, 50.0), (150.0, 50.0), (150.0, 150.0), (50.0, 150.0)];
            let read = Read::new(Symbology::QrCode, key, EngineKind::QrGrid, Rank::default());
            let mut read = read.at(Some(corners.map(|(x, y)| Point { x, y })));
            read.parsed = true;
            run.store.collect(read);
            // the image is half as large as the original one
            let half = |(x, y): (i32, i32)| (x / 2, y / 2);
            let kept = Kept {
                image: LumaImage::new(vec![255; 100 * 100], 100, 100),
                unread: engine::Unread::at(&[half((100, 100)), half(at)], 1 << 20),
                inverts: false,
                stage: 0,
            };
            assert_eq!(run.look(&kept, look).unwrap(), 0);
            assert_eq!(run.cut, is_planned, "{at:?}, {look:?}");
        }
    }

    /// The first detection was judged before the second look: it stays as the
    /// judgment left it ([`MergedDetection::adopt`]).
    #[test]
    fn a_second_look_leaves_the_judged_detection() {
        let pair = a_pair();
        let mut outcome = walked(&pair);
        assert_eq!(outcome.merged.len(), 1);
        let adopted = Some([Point { x: 1.0, y: 2.0 }; 4]);
        outcome.merged[0].corners = adopted;
        let is_new = outcome.look_again(&pair, &CancelToken::new(), None);
        assert!(!is_new.unwrap());
        let read: Vec<_> = outcome.merged.iter().map(|one| &one.text[..]).collect();
        assert_eq!(read, ["in the shade", "beside a lamp"]);
        assert_eq!(outcome.contents.len(), 2);
        let first = &outcome.merged[0];
        assert_eq!((first.corners, first.occurrences.len()), (adopted, 1));
    }

    /// The image looked at is one over the background that the scan keeps:
    /// the opposite one when a detection was read there.
    #[test]
    fn a_second_look_is_over_the_background_kept() {
        let dusk = at_dusk();
        let mut first = walked(&dusk);
        let stage = first.kept.as_ref().unwrap().stage;
        let white = LumaImage::new(vec![255; 200 * 200], 200, 200);
        assert!(!first.fold_fallback(walked(&white)), "nothing read there");
        assert_eq!(first.kept.as_ref().unwrap().stage, stage);
        let (mut first, pair) = (walked(&dusk), a_pair());
        let second = first.trace.stages.len() + 1;
        assert!(first.fold_fallback(walked(&pair)));
        assert_eq!(first.kept.as_ref().unwrap().stage, second);
        // what it reads joins what was read over that background
        let is_new = first.look_again(&pair, &CancelToken::new(), None);
        assert!(!is_new.unwrap());
        let read: Vec<_> = first.merged.iter().map(|one| &one.text[..]).collect();
        assert_eq!(read, ["in the shade", "beside a lamp"]);
        let found = [second - 1, second].map(|at| first.trace.stages[at].detections_found);
        assert_eq!(found, [1, 1], "one each");
    }

    /// A code of `version` whose corner pattern at the end of its first row is
    /// painted over.
    fn covered(version: i16) -> Vec<qrcode::Color> {
        let mut code = code_of(b"under a sticker", version);
        let side = code.len().isqrt();
        for row in code.chunks_mut(side).take(7) {
            row[side - 7..].fill(qrcode::Color::Light);
        }
        code
    }

    /// What `config` reads of codes side by side, each beside a lamp or not,
    /// and the looks and judgments after the stages of its walk.
    fn at_the_end(
        codes: &[(&[qrcode::Color], bool)],
        ink: u8,
        config: ScanConfig,
    ) -> (Vec<String>, Vec<&'static str>) {
        let (report, done) = scanned(input(&inked(codes, ink)), config);
        let end = done.iter().rposition(|&what| what == "attempt").unwrap();
        let read = texts(&report).into_iter().map(str::to_owned).collect();
        (read, done[end + 1..].to_vec())
    }

    /// The look for a code that shows two of its corner patterns comes after
    /// every stage, every judgment and the second look, in the scan that plans
    /// the deep stage and in no other.
    #[test]
    fn a_code_with_a_pattern_out_of_sight_is_looked_for_last() {
        let (hidden, plain) = (covered(5), code_of(b"in the shade", 2));
        let alone = [(&hidden[..], false)];
        assert_eq!(
            at_the_end(&alone, 0, unbounded()),
            (
                vec!["under a sticker".to_owned()],
                vec!["look", "past", "judge"]
            )
        );
        for (enhance, deep, last) in [
            (false, false, &[][..]),
            (true, false, &["look"]),
            (false, true, &["look", "past", "judge"]),
        ] {
            let config = ScanConfig {
                enhance,
                deep,
                ..unbounded()
            };
            let (read, done) = at_the_end(&alone, 0, config);
            assert_eq!(read.len(), usize::from(deep));
            assert_eq!(done, last, "enhance {enhance}, deep {deep}");
        }

        // beside a code that the walk read, which stays the one judged
        let beside = [(&plain[..], false), (&hidden[..], false)];
        let (read, done) = at_the_end(&beside, 0, unbounded());
        assert_eq!(read, ["in the shade", "under a sticker"]);
        assert_eq!(done, ["judge", "look", "past"]);

        // and beside one that the second look reads
        let (left, right) = (inked(&[(&covered(8), false)], 0), at_dusk());
        let (one, other) = (left.width() as usize, right.width() as usize);
        assert_eq!(left.height(), right.height());
        let rows = left.data().chunks(one).zip(right.data().chunks(other));
        let page = rows.flat_map(|(one, other)| [one, other].concat());
        let page = LumaImage::new(page.collect(), left.width() + right.width(), left.height());
        let (report, done) = scanned(input(&page), unbounded());
        assert_eq!(texts(&report), ["beside a lamp", "under a sticker"]);
        assert!(done.ends_with(&["attempt", "look", "judge", "past"]));

        // two of a code's patterns are asked for: none is left of these
        let (read, done) = at_the_end(&[(&plain[..], false)], 0, unbounded());
        assert_eq!(read, ["in the shade"]);
        assert_eq!(done, ["judge"]);
    }

    /// Its images are the first that left patterns and the one of the second
    /// look; it reads in the small one here, and leaves the other alone.
    #[test]
    fn the_last_look_is_at_two_images_at_most() {
        let page = inked(&[(&covered(20), false)], 0);
        assert!(page.width() > 512);
        let mut outcome = walked(&page);
        let widths = |images: &Option<Vec<Kept>>| -> Vec<u32> {
            let images = images.iter().flatten();
            images.map(|kept| kept.image.width()).collect()
        };
        assert_eq!(widths(&outcome.last), [512]);
        let cancel = CancelToken::new();
        assert!(!outcome.look_again(&page, &cancel, None).unwrap());
        assert_eq!(widths(&outcome.last), [512, page.width()]);
        DONE.with_borrow_mut(Vec::clear);
        assert!(outcome.look_past(&page, &cancel, None).unwrap());
        assert_eq!(DONE.take(), ["past"]);
        assert_eq!(outcome.trace.stages[0].detections_found, 1);
        let read = outcome.merged.iter().map(|one| &one.text[..]);
        assert!(read.eq(["under a sticker"]));
        assert!(!outcome.look_past(&page, &cancel, None).unwrap());
        assert!(DONE.take().is_empty(), "one last look");
    }

    /// Past the deadline it does not start, and the report says that a planned
    /// part of the scan is missing; a cancelled scan gives no report.
    #[test]
    fn no_last_look_starts_past_the_deadline() {
        let page = inked(&[(&covered(5), false)], 0);
        let cancel = CancelToken::new();
        let walked = || {
            let mut outcome = walked(&page);
            assert!(!outcome.look_again(&page, &cancel, None).unwrap());
            outcome
        };
        for is_late in [true, false] {
            let mut outcome = walked();
            let deadline = is_late.then(Instant::now);
            let is_new = outcome.look_past(&page, &cancel, deadline).unwrap();
            assert_eq!(is_new, !is_late);
            assert_eq!(outcome.merged.len(), usize::from(!is_late));
            assert_eq!(outcome.trace.budget_exhausted, Some(is_late));
        }
        let mut outcome = walked();
        let stopped = CancelToken::new();
        stopped.cancel();
        let stopped = outcome.look_past(&page, &stopped, None);
        assert_eq!(stopped.unwrap_err().code(), "QRS-005");
    }

    /// The last look too is over the background that the scan keeps.
    #[test]
    fn the_last_look_is_over_the_background_kept() {
        let codes = [
            (&code_of(b"in the shade", 2)[..], false),
            (&covered(20)[..], false),
        ];
        let page = inked(&codes, 0);
        let white = LumaImage::new(vec![255; 200 * 200], 200, 200);
        let stages = |outcome: &LadderOutcome| -> Vec<usize> {
            let images = outcome.last.iter().flatten();
            images.map(|kept| kept.stage).collect()
        };
        let mut first = walked(&page);
        assert_eq!(stages(&first), [0]);
        assert!(!first.fold_fallback(walked(&white)), "nothing read there");
        assert_eq!(stages(&first), [0]);
        let mut first = walked(&white);
        let walk = first.trace.stages.len();
        assert!(walk > 0 && stages(&first).is_empty());
        assert!(first.fold_fallback(walked(&page)));
        assert_eq!(stages(&first), [walk]);
    }

    /// A code out of focus: no pass of the walk reads it.
    fn out_of_focus() -> LumaImage {
        gaussian_blur(&inked(&[(&code_of(b"out of focus", 2), false)], 0), 3.2)
    }

    /// The look for a small or blurred code comes after everything else, in the
    /// scan that plans the deep stage and in no other.
    #[test]
    fn a_blurred_code_is_looked_for_when_nothing_else_reads() {
        let blurred = out_of_focus();
        for (enhance, deep) in [(true, true), (false, true), (true, false), (false, false)] {
            let config = ScanConfig {
                enhance,
                deep,
                ..unbounded()
            };
            let (report, done) = scanned(input(&blurred), config);
            let what = format!("enhance {enhance}, deep {deep}: {done:?}");
            if deep {
                assert_eq!(texts(&report), ["out of focus"], "{what}");
                assert!(done.ends_with(&["closer", "judge"]), "{what}");
                assert!(report.score.is_some(), "it is judged");
                let looks = done.iter().filter(|it| **it == "closer");
                assert_eq!(looks.count(), 1, "{what}");
            } else {
                assert!(texts(&report).is_empty(), "{what}");
                assert!(!done.contains(&"closer"), "{what}");
            }
            // its reads count with the stage that looks at the same image
            for stage in &report.trace.stages {
                let reads = u32::from(deep && stage.stage == "direct");
                assert_eq!(stage.detections_found, reads, "{what}, {}", stage.stage);
            }
            assert_eq!(report.trace.budget_exhausted, Some(false));
        }
    }

    /// Beside a code that something else reads it is not looked for: neither
    /// after one that the walk reads, nor after one that the look before does.
    #[test]
    fn a_blurred_code_beside_one_read_is_not_looked_for() {
        let blurred = out_of_focus();
        for (other, text) in [
            (
                inked(&[(&code_of(b"in the shade", 2), false)], 0),
                "in the shade",
            ),
            (inked(&[(&covered(5), false)], 0), "under a sticker"),
        ] {
            let (one, two) = (other.width() as usize, blurred.width() as usize);
            let high = other.height().max(blurred.height());
            let row = |luma: &LumaImage, y: u32| -> Vec<u8> {
                let width = luma.width() as usize;
                let row = luma.data().chunks(width).nth(y as usize);
                row.map_or_else(|| vec![90; width], <[u8]>::to_vec)
            };
            let page = (0..high).flat_map(|y| [row(&other, y), row(&blurred, y)].concat());
            let width = u32::try_from(one + two).unwrap();
            let page = LumaImage::new(page.collect(), width, high);
            let (report, done) = scanned(input(&page), unbounded());
            assert_eq!(texts(&report), [text]);
            assert!(!done.contains(&"closer"), "{done:?}");
        }
    }

    /// It is one for QR Codes, in a scan that may read them.
    #[test]
    fn a_scan_for_barcodes_alone_takes_no_closer_look() {
        let blurred = out_of_focus();
        for (formats, reads) in [
            (vec![], true),
            (vec![Symbology::Ean13, Symbology::QrCode], true),
            (vec![Symbology::Ean13], false),
            (vec![Symbology::MicroQrCode], false),
        ] {
            let config = ScanConfig {
                formats: formats.clone(),
                ..unbounded()
            };
            let (report, done) = scanned(input(&blurred), config);
            assert_eq!(texts(&report).len(), usize::from(reads), "{formats:?}");
            assert_eq!(done.contains(&"closer"), reads, "{formats:?}");
        }
    }

    /// Past the deadline it does not start, and the report says that a planned
    /// part of the scan is missing; a cancelled scan gives no report.
    #[test]
    fn no_closer_look_starts_past_the_deadline() {
        let blurred = out_of_focus();
        let cancel = CancelToken::new();
        for is_late in [true, false] {
            let mut outcome = walked(&blurred);
            assert_eq!(outcome.closer, Some(ScanConfig::full().max_engine_side));
            DONE.with_borrow_mut(Vec::clear);
            transform::SCALED.set(0);
            let deadline = is_late.then(Instant::now);
            let is_new = outcome.look_closer(&blurred, &cancel, deadline).unwrap();
            assert_eq!(is_new, !is_late);
            // nor is the image that it would be at made
            assert_eq!(transform::SCALED.get(), u32::from(!is_late));
            assert_eq!(outcome.merged.len(), usize::from(!is_late));
            assert_eq!(outcome.trace.budget_exhausted, Some(is_late));
            assert_eq!(DONE.take().len(), usize::from(!is_late));
            assert!(!outcome.look_closer(&blurred, &cancel, None).unwrap());
            assert!(DONE.take().is_empty(), "one look at most");
        }
        cancel.cancel();
        let mut outcome = walked(&blurred);
        transform::SCALED.set(0);
        let cancelled = outcome.look_closer(&blurred, &cancel, None);
        assert_eq!(cancelled.unwrap_err().code(), "QRS-005");
        assert_eq!(transform::SCALED.get(), 0);
    }

    /// Its time is of the scan and of the stage that looks at the same image,
    /// the second one here, and of no other.
    #[test]
    fn the_time_of_a_closer_look_counts_with_the_direct_stage() {
        let blurred = out_of_focus();
        let config = ScanConfig {
            pyramid_side: 48,
            ..unbounded()
        };
        let cancel = CancelToken::new();
        let planes = normalize(&input(&blurred), &Limits::default()).unwrap();
        let mut outcome = run(&planes, &config, &cancel, None).unwrap();
        let times = |outcome: &LadderOutcome| -> (f64, Vec<(String, f64)>) {
            let stages = outcome.trace.stages.iter();
            let stages = stages.map(|one| (one.stage.clone(), one.ms));
            (outcome.trace.total_ms, stages.collect())
        };
        let (total, stages) = times(&outcome);
        let started = Instant::now();
        assert!(outcome.look_closer(&blurred, &cancel, None).unwrap());
        let spent = started.elapsed().as_secs_f64() * 1_000.0;
        let (total_after, stages_after) = times(&outcome);
        let took = total_after - total;
        assert!(
            took > spent / 100.0 && took <= spent,
            "{took} ms of {spent}"
        );
        assert_eq!(stages[0].0, "pyramid");
        assert_eq!(stages[1].0, "direct");
        assert_eq!(stages.len(), stages_after.len());
        for ((stage, before), (_, after)) in stages.iter().zip(stages_after) {
            let of_the_look = if stage == "direct" { took } else { 0.0 };
            assert!((after - before - of_the_look).abs() < 1e-6, "{stage}");
        }
    }

    /// It is at the image that the readers of the walk see, no larger one, and
    /// its places are those of the original.
    #[test]
    fn a_closer_look_is_at_the_working_plane() {
        let blurred = out_of_focus();
        let side = blurred.width().max(blurred.height()) * 2 / 3;
        let config = ScanConfig {
            max_engine_side: side,
            ..unbounded()
        };
        let (report, _) = scanned(input(&blurred), config);
        let half = report.detections[0].corners.unwrap();
        let (report, _) = scanned(input(&blurred), unbounded());
        let whole = report.detections[0].corners.unwrap();
        for (one, other) in half.iter().zip(whole) {
            let off = (one.x - other.x).hypot(one.y - other.y);
            assert!(off > 0.0 && off < 8.0, "{half:?}, {whole:?}");
        }
    }

    /// The image kept has the most pixels, then the most patterns that no code
    /// read holds, then comes first.
    #[test]
    fn one_image_of_a_walk_is_kept() {
        let cancel = CancelToken::new();
        let mut run = Run::new(&cancel, None, (100, 100), Seed::default());
        for (stage, (patterns, side, is_kept)) in [
            (1, 40, true),
            (1, 40, false),
            (9, 30, false),
            (2, 40, true),
            (1, 50, true),
            (1, 50, false),
            (9, 40, false),
        ]
        .into_iter()
        .enumerate()
        {
            run.keep(Kept {
                image: LumaImage::new(vec![255; (side * side) as usize], side, side),
                unread: engine::Unread::at(&vec![(5, 5); patterns], 1),
                inverts: false,
                stage,
            });
            let kept = run.kept.as_ref().unwrap();
            assert_eq!(kept.stage == stage, is_kept, "{stage}");
            assert!(run.last.is_none(), "this scan takes no last look");
        }
    }

    /// The first image that left patterns is kept beside it, in a walk that
    /// takes a last look.
    #[test]
    fn the_first_image_of_a_walk_is_kept_too() {
        let cancel = CancelToken::new();
        let mut run = Run::new(&cancel, None, (100, 100), Seed::default());
        run.last = Some(Vec::new());
        for (stage, (side, first)) in [(20, None), (10, None), (30, Some(0)), (40, Some(0))]
            .into_iter()
            .enumerate()
        {
            run.keep(Kept {
                image: LumaImage::new(vec![255; (side * side) as usize], side, side),
                unread: engine::Unread::at(&[(5, 5)], 1),
                inverts: false,
                stage,
            });
            let last = run.last.iter().flatten().map(|kept| kept.stage);
            assert!(last.eq(first), "{stage}");
        }
    }

    /// Codes side by side on white paper, each on a label of its own ground, in
    /// black, eight pixels a module.
    fn on_labels(labels: &[(&[u8], u8)]) -> LumaImage {
        let side = (25 + 8) * 8;
        let (width, height) = (labels.len() * (side + 20) + 20, side + 40);
        let mut data = vec![255u8; width * height];
        for (nth, &(text, ground)) in labels.iter().enumerate() {
            let code = code_of(text, 2);
            for (at, pixel) in data.iter_mut().enumerate() {
                let (x, y) = (at % width, at / width);
                let (x, y) = (x.wrapping_sub(20 + nth * (side + 20)), y.wrapping_sub(20));
                if x < side && y < side {
                    let (column, row) = ((x / 8).wrapping_sub(4), (y / 8).wrapping_sub(4));
                    let is_ink =
                        column < 25 && row < 25 && code[row * 25 + column] == qrcode::Color::Dark;
                    *pixel = if is_ink { 0 } else { ground };
                }
            }
        }
        let side = |length: usize| u32::try_from(length).unwrap();
        LumaImage::new(data, side(width), side(height))
    }

    fn copies(outcome: &LadderOutcome) -> Vec<(&str, usize)> {
        let read = outcome.merged.iter();
        read.map(|one| (&one.text[..], one.occurrences.len()))
            .collect()
    }

    /// The codes on labels darker than the paper are read after every stage and
    /// every judgment, once, and what is judged stays judged.
    #[test]
    fn a_label_of_its_own_ground_is_read_after_the_judgment() {
        let labels = [(&b"one"[..], 255), (b"one", 112), (b"another", 80)];
        let (report, done) = scanned(input(&on_labels(&labels)), unbounded());
        assert_eq!(texts(&report), ["one", "another"]);
        assert_eq!(report.detections[0].occurrences.len(), 2);
        assert_eq!(done.iter().filter(|&&what| what == "ground").count(), 1);
        let end = done.iter().position(|&what| what == "judge").unwrap();
        // the read is an attempt of its own
        assert_eq!(done[end..], ["judge", "ground", "attempt"]);
        // what it reads counts where its image is, and no transform with it
        let direct = &report.trace.stages[1];
        assert_eq!(
            (direct.stage.as_str(), direct.transforms_tried),
            ("direct", 2)
        );
        let before = walked(&on_labels(&labels)).trace.stages[1].clone();
        assert_eq!(
            (before.stage.as_str(), before.detections_found + 4),
            ("direct", direct.detections_found),
            "two readers read each"
        );

        // where every label is read as before there is none, nor where nothing is
        for labels in [&[(&b"one"[..], 255), (b"one", 255)][..], &[]] {
            let (report, done) = scanned(input(&on_labels(labels)), unbounded());
            assert_eq!(report.detections.len(), labels.len().min(1));
            assert!(!done.contains(&"ground"), "{done:?}");
        }
    }

    /// A camera's walk asks and says; any later stage makes it one that reads.
    #[test]
    fn a_camera_leaves_a_label_of_its_own_ground() {
        let page = on_labels(&[(b"one", 255), (b"one", 112)]);
        let frame = ScanProfile::Frame.config();
        for (enhance, deep) in [(false, false), (true, false), (false, true)] {
            let config = ScanConfig {
                budget_ms: None,
                enhance,
                deep,
                ..frame.clone()
            };
            let (report, done) = scanned(input(&page), config);
            let reads = enhance || deep;
            assert_eq!(done.contains(&"ground"), reads);
            assert_eq!(
                report.detections[0].occurrences.len(),
                1 + usize::from(reads)
            );
            let saturation = report.trace.saturation.unwrap();
            assert_eq!(saturation.occurrences, !reads);
        }
        // a scan for other codes than these, or one that never looks at its
        // working plane, says nothing of them
        for (formats, direct) in [
            (vec![Symbology::QrCode], false),
            (vec![Symbology::MicroQrCode, Symbology::Ean13], true),
        ] {
            let config = ScanConfig {
                budget_ms: None,
                formats,
                direct,
                ..frame.clone()
            };
            let (report, _) = scanned(input(&page), config);
            assert_eq!(report.trace.saturation, Some(Saturation::default()));
        }
        // nor does one that read nothing, here on a label so dark that its light
        // rings do not show: there is no count to be short
        let config = ScanConfig {
            budget_ms: None,
            ..frame
        };
        let (report, _) = scanned(input(&on_labels(&[(b"one", 64)])), config);
        assert_eq!(texts(&report), [] as [&str; 0]);
        assert_eq!(report.trace.saturation, Some(Saturation::default()));
    }

    /// A scan asks for these codes when it looks at its working plane and QR Code
    /// is among the symbologies it reads.
    #[test]
    fn a_scan_for_other_symbols_does_not_ask_for_a_label() {
        let plane = Arc::new(on_labels(&[(b"one", 112)]));
        for (formats, direct, asks) in [
            (vec![], true, true),
            (vec![Symbology::Ean13, Symbology::QrCode], true, true),
            (vec![Symbology::QrCode], false, false),
            (vec![Symbology::Ean13, Symbology::Code128], true, false),
            (vec![Symbology::MicroQrCode], true, false),
        ] {
            let config = ScanConfig {
                direct,
                formats,
                ..unbounded()
            };
            let grounds = StageFormats::of(&config).looks_at_grounds(&config, &plane);
            assert_eq!(grounds.is_some(), asks, "{:?}, {direct}", config.formats);
        }
    }

    /// A read of `symbology` that no other agrees with, at `place`.
    fn read_at(symbology: Symbology, text: &str, place: Option<[(f32, f32); 4]>) -> Read {
        let key = ContentKey {
            raw: text.as_bytes().to_vec(),
            eci: EciEvidence::NoEci,
            fnc1: Fnc1::None,
        };
        let mut read = Read::new(symbology, key, EngineKind::Rxing, Rank::default());
        read.observations.extend(place.map(|place| {
            let place = place.map(|(x, y)| Point { x, y }).to_vec();
            Observation {
                footprint: Footprint::candidate(Kind::Quad, place, EngineKind::Rxing),
                rank: Rank::default(),
                side: 600,
            }
        }));
        read
    }

    /// A code read at a place that no reader measured would be taken for one more:
    /// a page with one is not asked.
    #[test]
    fn a_page_with_a_code_at_no_place_is_not_asked() {
        let page = on_labels(&[(b"one", 255), (b"one", 112)]);
        let somewhere = [(0.0, 0.0), (9.0, 0.0), (9.0, 9.0), (0.0, 9.0)];
        for (place, is_asked) in [(None, false), (Some(somewhere), true)] {
            let mut outcome = walked(&page);
            outcome
                .store
                .collect(read_at(Symbology::QrCode, "elsewhere", place));
            DONE.with_borrow_mut(Vec::clear);
            outcome
                .look_at_grounds(&page, &CancelToken::new(), None)
                .unwrap();
            assert_eq!(DONE.take().contains(&"ground"), is_asked);
            let one = copies(&outcome).into_iter().find(|own| own.0 == "one");
            assert_eq!(one, Some(("one", 1 + usize::from(is_asked))));
            assert!(!outcome.trace.saturation.unwrap().occurrences);
        }
    }

    /// A Micro QR read by mistake on one finder pattern of a label does not hide
    /// the QR Code there.
    #[test]
    fn a_micro_qr_read_on_a_label_does_not_hide_its_code() {
        let page = on_labels(&[(b"one", 255), (b"one", 112)]);
        // the finder pattern of the second label, and four modules more
        let (left, top) = (20.0 + 284.0 + 32.0, 20.0 + 32.0);
        let (right, bottom) = (left + 88.0, top + 88.0);
        let place = [(left, top), (right, top), (right, bottom), (left, bottom)];
        let mut outcome = walked(&page);
        let read = read_at(Symbology::MicroQrCode, "409256", Some(place));
        outcome.store.collect(read);
        outcome
            .look_at_grounds(&page, &CancelToken::new(), None)
            .unwrap();
        assert!(copies(&outcome).contains(&("one", 2)));
        assert!(!outcome.trace.saturation.unwrap().occurrences);
    }

    /// The question is asked whatever the time, and the read it calls for does not
    /// start past the deadline: the report then says that it is missing. A page
    /// that calls for none misses none.
    #[test]
    fn no_label_is_read_past_the_deadline() {
        for (ground, calls) in [(112, true), (255, false)] {
            let cancel = CancelToken::new();
            let page = on_labels(&[(b"one", 255), (b"one", ground)]);
            for is_late in [true, false] {
                let mut outcome = walked(&page);
                DONE.with_borrow_mut(Vec::clear);
                let before = copies(&outcome)[0].1;
                assert_eq!(before, 1 + usize::from(!calls));
                let deadline = is_late.then(Instant::now);
                let is_new = outcome.look_at_grounds(&page, &cancel, deadline);
                assert!(!is_new.unwrap(), "its first detection is what it was");
                let is_read = calls && !is_late;
                assert_eq!(copies(&outcome), [("one", before + usize::from(is_read))]);
                assert_eq!(outcome.trace.budget_exhausted, Some(calls && is_late));
                // the code that shows is not in the report: it can be a copy
                let saturation = outcome.trace.saturation.unwrap();
                assert_eq!(saturation.occurrences, calls && is_late);
                assert_eq!(DONE.take().contains(&"attempt"), is_read);
                assert!(outcome.grounds.is_none(), "it is asked once");
            }
            cancel.cancel();
            let cancelled = walked(&page).look_at_grounds(&page, &cancel, None);
            assert_eq!(cancelled.unwrap_err().code(), "QRS-005");
        }
    }

    /// Two inks make two images. Whenever the deadline falls, one that is started
    /// is read whole and the next one is not, and the report says so.
    #[test]
    fn a_label_is_read_whole_or_not_at_all() {
        let dark = on_labels(&[(b"one", 255), (b"two", 112)]);
        let light = on_labels(&[(b"two", 112), (b"one", 255)]);
        let light = light.data().iter().map(|&pixel| 255 - pixel);
        let data = dark.data().iter().copied().chain(light).collect();
        let page = LumaImage::new(data, dark.width(), 2 * dark.height());
        let mut seen = [false; 3];
        for micros in (0..40).map(|step| step * step * 50).chain([10_000_000]) {
            let mut outcome = walked(&page);
            assert_eq!(copies(&outcome), [("one", 2)]);
            DONE.with_borrow_mut(Vec::clear);
            let deadline = Instant::now() + std::time::Duration::from_micros(micros);
            let cancel = CancelToken::new();
            outcome
                .look_at_grounds(&page, &cancel, Some(deadline))
                .unwrap();
            let images = DONE
                .take()
                .iter()
                .filter(|&&what| what == "attempt")
                .count();
            let read = copies(&outcome).get(1).map_or(0, |own| own.1);
            assert_eq!(read, images, "after {micros} us");
            assert_eq!(outcome.trace.budget_exhausted, Some(images < 2));
            assert_eq!(outcome.trace.saturation.unwrap().occurrences, images < 2);
            seen[images] = true;
        }
        assert!(seen[0] && seen[2], "{seen:?}");
    }

    /// On a page made smaller for the readers, the copy is where it lies in the
    /// original.
    #[test]
    fn a_label_read_on_a_smaller_plane_lies_where_it_is() {
        let page = on_labels(&[(b"one", 255), (b"one", 112)]);
        let config = ScanConfig {
            max_engine_side: 400,
            pyramid_side: 200,
            ..unbounded()
        };
        let (report, _) = scanned(input(&page), config);
        let places: Vec<_> = report.detections[0]
            .occurrences
            .iter()
            .map(|copy| (copy.geometry.points[0].x, copy.geometry.points[0].y))
            .collect();
        assert_eq!(places.len(), 2, "{places:?}");
        for ((x, y), left) in places.into_iter().zip([20.0, 20.0 + 33.0 * 8.0 + 20.0]) {
            assert!(
                (x - left - 32.0).abs() < 6.0 && (y - 52.0).abs() < 6.0,
                "({x}, {y})"
            );
        }
    }

    /// A label whose margin the code beside it has eaten into is read as well: what
    /// is read already is not drawn next to it.
    #[test]
    fn a_label_is_read_beside_the_code_that_touches_it() {
        let page = on_labels(&[(b"one", 255), (b"one", 112)]);
        // seven modules of paper and labels are taken out from between the two
        let (from, to) = (20 + 30 * 8, 20 + 33 * 8 + 20 + 2 * 8);
        let rows = page.data().chunks_exact(page.width() as usize);
        let data = rows.flat_map(|row| [&row[..from], &row[to..]].concat());
        let width = page.width() - u32::try_from(to - from).unwrap();
        let page = LumaImage::new(data.collect(), width, page.height());
        let (report, _) = scanned(input(&page), unbounded());
        assert_eq!(texts(&report), ["one"]);
        assert_eq!(report.detections[0].occurrences.len(), 2);
        assert!(!report.trace.saturation.unwrap().occurrences);
    }

    /// Where there is much to ask the deadline ends it, and the report says that it
    /// was cut. It says nothing of a code: none was seen.
    #[test]
    fn a_long_question_ends_at_the_deadline() {
        let page = on_labels(&[(b"one", 255)]);
        let (width, height) = (1_200, 600);
        // beside the code, much that is no finder pattern
        let pixel = |at: usize| {
            let (x, y) = (at % width, at / width);
            let own = [page.width(), page.height()].map(|side| side as usize);
            if x < own[0] && y < own[1] {
                page.data()[y * own[0] + x]
            } else {
                255 * u8::from(x / 3 % 2 == 0)
            }
        };
        let page = LumaImage::new((0..width * height).map(pixel).collect(), 1_200, 600);
        for is_late in [true, false] {
            let mut outcome = walked(&page);
            assert_eq!(copies(&outcome), [("one", 1)]);
            let deadline = is_late.then(Instant::now);
            outcome
                .look_at_grounds(&page, &CancelToken::new(), deadline)
                .unwrap();
            assert_eq!(copies(&outcome), [("one", 1)]);
            assert_eq!(outcome.trace.budget_exhausted, Some(is_late));
            assert!(!outcome.trace.saturation.unwrap().occurrences);
        }
    }

    /// It is at the plane over the background that the scan keeps.
    #[test]
    fn a_label_is_looked_for_over_the_background_kept() {
        let blank = LumaImage::new(vec![255; 300 * 304], 300, 304);
        let page = on_labels(&[(b"one", 255), (b"one", 112)]);
        let mut first = walked(&blank);
        assert!(first.fold_fallback(walked(&page)));
        assert_eq!(copies(&first), [("one", 1)]);
        first
            .look_at_grounds(&page, &CancelToken::new(), None)
            .unwrap();
        assert_eq!(copies(&first), [("one", 2)]);
    }
}

#[cfg(test)]
#[cfg(all(feature = "engine-rxing", feature = "engine-qr-grid"))]
mod finer_look {
    //! The look at a picture larger than its working plane (07-pipeline
    //! property 12): what it reads and where, what comes before it, and what
    //! bounds it.
    #![allow(clippy::unwrap_used, clippy::cast_precision_loss)]

    use super::*;
    use crate::rescue::test_symbols::code_of;
    use crate::transform::normalize;
    use crate::{ImageInput, Limits, ScanReport, Scanner};

    /// The pixels of a module too fine for the plane, and where such codes are.
    const FINE: u32 = 3;
    const CODE: (u32, u32) = (700, 520);
    const BARS: (u32, u32) = (503, 303);

    /// The bars and spaces of the EAN-13 4006381333931.
    const EAN13: &str = "10100011010100111010111101111010001001011001101010100001010000101000010111010010000101100110101";

    /// A light picture.
    struct Page {
        data: Vec<u8>,
        size: (u32, u32),
    }

    impl Page {
        fn of(size: (u32, u32)) -> Self {
            let data = vec![235; size.0 as usize * size.1 as usize];
            Self { data, size }
        }

        /// The dark pixels that `drawn` names in the box of the size `of` at
        /// `at`.
        fn with(
            mut self,
            at: (u32, u32),
            of: (u32, u32),
            drawn: impl Fn(u32, u32) -> bool,
        ) -> Self {
            for y in 0..of.1 {
                for x in (0..of.0).filter(|&x| drawn(x, y)) {
                    self.data[((at.1 + y) * self.size.0 + at.0 + x) as usize] = 40;
                }
            }
            self
        }

        /// A QR Code of 25 modules a side, `module` pixels each.
        fn code(self, text: &str, module: u32, at: (u32, u32)) -> Self {
            let code = code_of(text.as_bytes(), 2);
            self.with(at, (25 * module, 25 * module), |x, y| {
                code[(y / module * 25 + x / module) as usize] == qrcode::Color::Dark
            })
        }

        /// The bars of [`EAN13`], 100 pixels high.
        fn bars(self, module: u32, at: (u32, u32), upright: bool) -> Self {
            let dark = |x: u32| EAN13.as_bytes()[(x / module) as usize] == b'1';
            let long = 95 * module;
            if upright {
                self.with(at, (long, 100), |x, _| dark(x))
            } else {
                self.with(at, (100, long), |_, y| dark(y))
            }
        }

        /// A finder pattern alone.
        fn finder(self, module: u32, at: (u32, u32)) -> Self {
            self.with(at, (7 * module, 7 * module), |x, y| {
                let far = (x / module).abs_diff(3).max((y / module).abs_diff(3));
                far < 2 || far == 3
            })
        }

        fn luma(&self) -> LumaImage {
            LumaImage::new(self.data.clone(), self.size.0, self.size.1)
        }

        fn input(&self) -> ImageInput<'_> {
            ImageInput::luma8(&self.data, self.size.0, self.size.1)
        }

        /// The walk alone, as [`config`] has it.
        fn walked(&self) -> LadderOutcome {
            let planes = normalize(&self.input(), &Limits::default()).unwrap();
            run(&planes, &config(), &CancelToken::new(), None).unwrap()
        }

        /// The report of a scan and what it did, in order.
        fn scanned(&self, config: ScanConfig) -> (ScanReport, Vec<&'static str>) {
            DONE.with_borrow_mut(Vec::clear);
            let scanner = Scanner::builder().profile(ScanProfile::Custom(config));
            let report = scanner.build().scan(self.input()).unwrap();
            (report, DONE.take())
        }
    }

    /// `full` over a working plane of 700 pixels a side, without a time limit.
    fn config() -> ScanConfig {
        ScanConfig {
            budget_ms: None,
            max_engine_side: 700,
            ..ScanConfig::full()
        }
    }

    fn texts(report: &ScanReport) -> Vec<&str> {
        let read = report.detections.iter();
        read.map(|read| read.content.text.as_str()).collect()
    }

    /// The reads that the trace counts with the direct stage.
    fn direct_reads(trace: &PipelineTrace) -> u32 {
        let stages = trace.stages.iter().filter(|one| one.stage == "direct");
        stages.map(|one| one.detections_found).sum()
    }

    fn looks(done: &[&str]) -> usize {
        done.iter().filter(|&&what| what == "finer").count()
    }

    /// A large code, and one beside it whose modules take a pixel of the plane.
    fn a_pair() -> Page {
        let page = Page::of((1200, 800)).code("large", 8, (60, 60));
        page.code("small", FINE, CODE)
    }

    #[test]
    fn a_code_too_fine_for_the_plane_is_read_in_the_picture() {
        let page = a_pair();
        let (report, done) = page.scanned(config());
        assert_eq!(texts(&report), ["large", "small"]);
        assert_eq!(looks(&done), 1, "{done:?}");
        assert!(done.ends_with(&["finer", "attempt"]), "{done:?}");
        // its place is that of the original
        let corners = report.detections[1].corners.unwrap();
        for (own, (x, y)) in corners.iter().zip([(0, 0), (75, 0), (75, 75), (0, 75)]) {
            let off = (own.x - (CODE.0 + x) as f32).hypot(own.y - (CODE.1 + y) as f32);
            assert!(off < 2.0 * FINE as f32, "{corners:?}");
        }
        // it counts with the direct stage, one read a reader
        let (without, _) = page.scanned(ScanConfig {
            deep: false,
            ..config()
        });
        assert_eq!(texts(&without), ["large"]);
        let reads = [&report, &without].map(|report| direct_reads(&report.trace));
        assert_eq!(reads[0], reads[1] + 2);
    }

    #[test]
    fn bars_too_fine_for_the_plane_are_read_in_the_picture() {
        for upright in [true, false] {
            let page = Page::of((1200, 800)).code("large", 8, (60, 60));
            let page = page.bars(FINE, BARS, upright);
            let (report, done) = page.scanned(config());
            assert_eq!(texts(&report), ["large", "4006381333931"], "{upright}");
            assert_eq!(looks(&done), 1, "{done:?}");
            let (without, _) = page.scanned(ScanConfig {
                deep: false,
                ..config()
            });
            assert_eq!(texts(&without), ["large"], "{upright}");
        }
    }

    /// Every condition of the plan: the deep stage, the direct one, and a
    /// picture larger than the plane.
    #[test]
    fn the_scan_that_goes_the_farthest_takes_it_at_a_large_picture() {
        let page = a_pair();
        let is_planned = |change: fn(&mut ScanConfig)| {
            let mut config = config();
            change(&mut config);
            let (report, done) = page.scanned(config);
            assert_eq!(texts(&report).len(), 1 + looks(&done), "{done:?}");
            looks(&done) == 1
        };
        assert!(is_planned(|_| {}));
        assert!(!is_planned(|config| config.deep = false));
        assert!(!is_planned(|config| config.direct = false));
        for profile in [ScanProfile::Frame, ScanProfile::Fast] {
            let config = ScanConfig {
                budget_ms: None,
                max_engine_side: 700,
                ..profile.config()
            };
            let (report, done) = page.scanned(config);
            assert_eq!((texts(&report), looks(&done)), (vec!["large"], 0));
        }
        // at its own size the direct stage reads both, and none is planned
        let planes = |side: u32| {
            let config = ScanConfig {
                max_engine_side: side,
                ..config()
            };
            let planes = normalize(&page.input(), &Limits::default()).unwrap();
            let outcome = run(&planes, &config, &CancelToken::new(), None).unwrap();
            outcome.finer.map(|own| own.plane.width())
        };
        assert_eq!([1199, 1200, 1201].map(planes), [Some(1199), None, None]);
    }

    /// A place is read for the symbologies that what shows there belongs to,
    /// among those that the scan may read.
    #[test]
    fn it_reads_what_the_scan_is_for() {
        let page = Page::of((1200, 800)).code("large", 8, (60, 60));
        let page = page.code("small", FINE, CODE).bars(FINE, BARS, true);
        for (formats, read) in [
            (vec![], &["large", "small", "4006381333931"][..]),
            (vec![Symbology::QrCode], &["large", "small"]),
            (vec![Symbology::Ean13], &["4006381333931"]),
            (vec![Symbology::Code39], &[]),
        ] {
            let config = ScanConfig {
                formats: formats.clone(),
                ..config()
            };
            let (report, _) = page.scanned(config);
            assert_eq!(texts(&report), read, "{formats:?}");
        }
    }

    /// A code already read is painted over in the parts that hold it: they
    /// give the codes on both sides of it, twice each, one read a reader.
    #[test]
    fn a_code_already_read_is_not_read_again() {
        let page = Page::of((1200, 800)).code("read", 4, (363, 101));
        let mut outcome = page.walked();
        assert_eq!(outcome.merged.len(), 1);
        // a walk that would have missed the two others
        let page = page.code("left", FINE, (274, 101));
        let page = page.code("right", FINE, (478, 101));
        outcome.finer = page.walked().finer;
        let before = direct_reads(&outcome.trace);
        let is_new = outcome.look_finer(&page.luma(), &CancelToken::new(), None);
        assert!(!is_new.unwrap(), "the first detection is the same");
        let mut read: Vec<&str> = outcome.merged.iter().map(|one| &one.text[..]).collect();
        read[1..].sort_unstable();
        assert_eq!(read, ["read", "left", "right"]);
        assert_eq!(direct_reads(&outcome.trace), before + 4);
    }

    /// The place of a code already read is that of the picture: the plane
    /// shows it elsewhere, half as far from the corner here, and its finder
    /// patterns there are its own.
    #[test]
    fn a_fine_code_already_read_opens_no_part() {
        let page = Page::of((2000, 1600)).code("read", 5, (1238, 938));
        let half = ScanConfig {
            max_engine_side: 1000,
            ..config()
        };
        let (report, done) = page.scanned(half);
        assert_eq!(texts(&report), ["read"]);
        assert_eq!(looks(&done), 0, "{done:?}");
    }

    /// What it reads is left out when a code published before would be so no
    /// more: here the last of the sixteen that a report holds.
    #[test]
    fn it_takes_no_code_away() {
        for (others, is_added) in [(14, true), (15, false)] {
            let page = a_pair();
            let mut outcome = page.walked();
            for index in (0..).take(others) {
                let key = ContentKey {
                    raw: format!("{index:02}").into_bytes(),
                    eci: EciEvidence::NoEci,
                    fnc1: Fnc1::None,
                };
                let rank = Rank {
                    attempt: 0,
                    source: 0,
                    index,
                };
                let read = Read::new(Symbology::Code39, key, EngineKind::Rxing, rank);
                outcome.store.collect(read);
            }
            let before = direct_reads(&outcome.trace);
            let is_new = outcome.look_finer(&page.luma(), &CancelToken::new(), None);
            assert!(!is_new.unwrap());
            let published = outcome.store.reconcile();
            assert_eq!(published.len(), 1 + others + usize::from(is_added));
            let small = published.iter().filter(|own| own.key.raw == b"small");
            assert_eq!(small.count(), usize::from(is_added));
            let read = direct_reads(&outcome.trace) - before;
            assert_eq!(read, if is_added { 2 } else { 0 });
        }
    }

    /// The bars of a code read at a place that no reader measured would be taken
    /// for those of another one.
    #[test]
    fn no_bars_are_looked_for_beside_a_code_without_a_place() {
        let page = Page::of((1200, 800)).code("large", 8, (60, 60));
        let page = page.bars(FINE, BARS, true);
        for has_place in [true, false] {
            let mut outcome = page.walked();
            if !has_place {
                let key = ContentKey {
                    raw: b"4006381333931".to_vec(),
                    eci: EciEvidence::NoEci,
                    fnc1: Fnc1::None,
                };
                let rank = Rank {
                    attempt: 0,
                    source: 0,
                    index: 0,
                };
                let read = Read::new(Symbology::Ean13, key, EngineKind::Rxing, rank);
                outcome.store.collect(read);
            }
            DONE.with_borrow_mut(Vec::clear);
            outcome
                .look_finer(&page.luma(), &CancelToken::new(), None)
                .unwrap();
            assert_eq!(looks(&DONE.take()), usize::from(has_place));
        }
    }

    /// The code that a scan reads first of all is judged then.
    #[test]
    fn a_first_detection_is_judged() {
        let alone = Page::of((1200, 800)).bars(FINE, BARS, true);
        let (report, done) = alone.scanned(config());
        assert_eq!(texts(&report), ["4006381333931"]);
        assert!(done.ends_with(&["finer", "attempt", "judge"]), "{done:?}");
        assert!(report.score.is_some());
    }

    /// A copy of the first code that only the picture shows joins the one
    /// already judged, and so do the readers that found it.
    #[test]
    fn a_first_detection_gains_its_other_copies() {
        let page = Page::of((1200, 800)).code("twice", 8, (60, 60));
        let mut outcome = page.walked();
        assert_eq!(outcome.merged.len(), 1);
        assert_eq!(outcome.merged[0].occurrences.len(), 1);
        let page = page.code("twice", FINE, CODE);
        outcome.finer = page.walked().finer;
        let readers = std::mem::take(&mut outcome.merged[0].engines);
        assert_eq!(readers, [EngineKind::Rxing, EngineKind::QrGrid]);
        let is_new = outcome.look_finer(&page.luma(), &CancelToken::new(), None);
        assert!(!is_new.unwrap(), "the first detection is the same");
        assert_eq!(outcome.merged.len(), 1);
        assert_eq!(outcome.merged[0].occurrences.len(), 2);
        assert_eq!(outcome.merged[0].engines, readers);
    }

    /// The parts read hold a count of pixels between them, whatever the image
    /// shows, and one that is too large leaves room for a smaller one after it.
    #[test]
    fn a_count_bounds_the_parts_read() {
        // ten finder patterns of three pixels a module on the plane, each with
        // 384 pixels a side around it: seven parts take a megapixel, less 16,384
        let places = (0..10u32).map(|i| (171 + i % 4 * 420, 171 + i / 4 * 420));
        let page = places.fold(Page::of((1800, 1300)), |page, at| page.finder(6, at));
        let half = ScanConfig {
            max_engine_side: 900,
            ..config()
        };
        let (report, done) = page.scanned(half.clone());
        assert_eq!(texts(&report), [""; 0]);
        assert_eq!(looks(&done), 7, "{done:?}");
        assert_eq!(FINER_PIXELS / (384 * 384), 7);
        // nine that make one place of 1,104 pixels a side, which is more, and
        // bars beside them
        let wall = (0..9u32).map(|i| (171 + i % 3 * 360, 171 + i / 3 * 360));
        let page = wall.fold(Page::of((1800, 1300)), |page, at| page.finder(6, at));
        let (_, done) = page.scanned(half.clone());
        assert_eq!(looks(&done), 0, "{done:?}");
        let (report, done) = page.bars(FINE, (1301, 801), true).scanned(half);
        assert_eq!(texts(&report), ["4006381333931"]);
        assert_eq!(looks(&done), 1, "{done:?}");
    }

    /// Past the deadline it does not start, and the report says that a planned
    /// part of the scan is missing; a cancelled scan gives no report.
    #[test]
    fn no_look_at_the_picture_starts_past_the_deadline() {
        let page = a_pair();
        let (luma, cancel) = (page.luma(), CancelToken::new());
        for is_late in [true, false] {
            let mut outcome = page.walked();
            assert_eq!(outcome.trace.budget_exhausted, Some(false));
            DONE.with_borrow_mut(Vec::clear);
            let deadline = is_late.then(Instant::now);
            assert!(!outcome.look_finer(&luma, &cancel, deadline).unwrap());
            assert_eq!(outcome.merged.len(), 1 + usize::from(!is_late));
            assert_eq!(outcome.trace.budget_exhausted, Some(is_late));
            assert_eq!(looks(&DONE.take()), usize::from(!is_late));
            assert!(!outcome.look_finer(&luma, &cancel, None).unwrap());
            assert!(DONE.take().is_empty(), "one look at most");
        }
        cancel.cancel();
        // before a part is read, and before the plane is asked for one
        for page in [page, Page::of((1200, 800))] {
            let cancelled = page.walked().look_finer(&page.luma(), &cancel, None);
            assert_eq!(cancelled.unwrap_err().code(), "QRS-005");
        }
    }

    /// Cancelled while it reads its last part, the scan gives no report: one
    /// without the codes of that part would say that there are none.
    #[test]
    fn a_scan_cancelled_in_the_last_part_gives_no_report() {
        let page = a_pair();
        ENGINE_PASSES.set(0);
        let (_, done) = page.scanned(config());
        assert!(done.ends_with(&["finer", "attempt"]), "{done:?}");
        let passes = ENGINE_PASSES.take();
        let profile = ScanProfile::Custom(config());
        let scanner = Scanner::builder().profile(profile).build();
        let cancel = CancelToken::new();
        CANCELLED_IN.set(Some(passes));
        let ended = scanner.scan_cancellable(page.input(), &cancel);
        CANCELLED_IN.set(None);
        assert_eq!(ENGINE_PASSES.get(), passes, "the pass of that part ran");
        let done = DONE.take();
        assert!(done.ends_with(&["finer", "attempt"]), "{done:?}");
        assert_eq!(ended.unwrap_err().code(), "QRS-005");
    }

    /// The patterns that a walk left on its working plane are places to look
    /// at, and those of another image of the walk are not.
    #[test]
    fn the_patterns_left_on_the_plane_are_looked_around() {
        let blank = LumaImage::new(vec![255; 700 * 466], 700, 466);
        for (size, taken) in [((700, 466), 1), ((512, 342), 0)] {
            let mut outcome = a_pair().walked();
            let pixels = size.0 as usize * size.1 as usize;
            outcome.last = Some(vec![Kept {
                image: LumaImage::new(vec![255; pixels], size.0, size.1),
                unread: engine::Unread::at(&[(300, 300)], 1),
                inverts: false,
                stage: 0,
            }]);
            outcome
                .look_past(&blank, &CancelToken::new(), None)
                .unwrap();
            assert_eq!(outcome.finer.unwrap().patterns.len(), taken);
        }
    }

    /// The working plane looked at is the one of the walk whose reads the scan
    /// keeps.
    #[test]
    fn it_is_over_the_background_kept() {
        let (page, white) = (a_pair(), Page::of((1000, 1000)));
        let tall = |outcome: &LadderOutcome| outcome.finer.as_ref().unwrap().plane.height();
        let mut first = white.walked();
        assert!(first.fold_fallback(page.walked()));
        assert_eq!(tall(&first), 466);
        let mut first = white.walked();
        assert!(!first.fold_fallback(Page::of((1200, 800)).walked()));
        assert_eq!(tall(&first), 700);
    }

    /// A box along the rows of a picture.
    fn level((x, y): (f32, f32), size: (u32, u32)) -> Laid {
        Laid {
            from: Point { x, y },
            along: Point { x: 1.0, y: 0.0 },
            size,
        }
    }

    #[test]
    fn a_window_is_the_part_of_the_picture_that_a_place_covers() {
        let place = |low: (f32, f32), high: (f32, f32)| crate::fine::Place {
            low: Point { x: low.0, y: low.1 },
            high: Point {
                x: high.0,
                y: high.1,
            },
            bars: false,
        };
        let over = |place| {
            let own = super::over(&place, (400, 300), (1000, 750));
            assert_eq!(own.along, Point { x: 1.0, y: 0.0 });
            ((own.from.x, own.from.y), own.size)
        };
        // two pixels and a half for one, outwards
        assert_eq!(
            over(place((10.0, 20.0), (30.0, 60.0))),
            ((25.0, 50.0), (50, 100))
        );
        assert_eq!(
            over(place((9.0, 21.0), (31.0, 61.0))),
            ((22.0, 52.0), (56, 101))
        );
        assert_eq!(
            over(place((0.0, 0.0), (400.0, 300.0))),
            ((0.0, 0.0), (1000, 750))
        );
        assert_eq!(
            over(place((400.0, 300.0), (400.0, 300.0))),
            ((999.0, 749.0), (1, 1))
        );
        // one pixel at least
        assert_eq!(
            over(place((10.0, 20.0), (10.0, 20.0))),
            ((25.0, 50.0), (1, 1))
        );

        let own = level((2.0, 1.0), (3, 2));
        let luma = LumaImage::new((0..30).collect(), 6, 5);
        let part = own.of(&luma, own.size);
        assert_eq!((part.width(), part.height()), (3, 2));
        assert_eq!(part.data(), [8, 9, 10, 14, 15, 16]);
    }

    /// The rule of the second line takes a part at its own size for the picture
    /// itself, and a smaller copy of that part for a reduced one.
    #[test]
    fn a_part_at_its_own_size_is_no_reduction() {
        let bars = Page::of((400, 200)).bars(FINE, (40, 50), true).luma();
        let light = |(width, height)| {
            let pixels = width as usize * height as usize;
            LumaImage::new(vec![235; pixels], width, height)
        };
        // a read with the same light beside it, and nothing read there
        let held = |run: &Run<'_>, size: (u32, u32)| {
            let mut outcome = engine::decode_filtered(&bars, engine::FormatFilter::All);
            assert_eq!(outcome.detections.len(), 1);
            outcome.detections[0].second_lines = Some(engine::scan_line::SecondLines::Alike);
            run.hold_to_second_line(&light(size), &mut outcome)
        };
        let (cancel, plane) = (CancelToken::new(), light((800, 600)));
        let mut run = Run::new(&cancel, None, (4000, 3000), Seed::default());
        run.plane = Some(&plane);
        assert_eq!(
            [(799, 599), (800, 600)].map(|size| held(&run, size)),
            [1, 0]
        );
        for (part, less) in [((400, 200), (399, 199)), ((200, 400), (199, 399))] {
            run.window = Some(level((0.0, 0.0), part));
            assert_eq!([less, part].map(|size| held(&run, size)), [1, 0]);
        }
    }

    #[test]
    fn a_part_is_read_at_twice_the_plane_at_most() {
        for (orig, side, pixels) in [
            ((1500, 1000), 600, 180_000),
            ((2000, 1500), 600, 180_000),
            ((4000, 3000), 300, 45_000),
            ((3000, 8000), 150, 11_250),
        ] {
            assert_eq!(read_side((600, 300), (1000, 750), orig), side, "{orig:?}");
            assert_eq!(pixels_at((600, 300), side), pixels, "{orig:?}");
        }
        assert_eq!(read_side((1, 1), (10, 10), (4000, 4000)), 1);
    }

    /// What an attempt over a part measures is in the pixels of the original
    /// picture, at the scale of the whole of it.
    #[test]
    fn the_geometry_of_a_part_is_that_of_the_picture() {
        let cancel = CancelToken::new();
        let mut run = Run::new(&cancel, None, (4000, 3000), Seed::default());
        let square = |x: f32, y: f32, side: f32| {
            [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].map(|(u, v)| Point {
                x: x + u * side,
                y: y + v * side,
            })
        };
        let whole = (
            run.placed(square(10.0, 20.0, 5.0), (2000, 1500)),
            run.side((2000, 1500)),
        );
        assert_eq!(whole, (square(20.0, 40.0, 10.0), 2000));
        run.window = Some(level((1000.0, 500.0), (400, 200)));
        assert_eq!(run.part(), (400, 200));
        // an attempt over half of the size of the part
        let placed = run.placed(square(10.0, 20.0, 5.0), (200, 100));
        assert_eq!(placed, square(1020.0, 540.0, 10.0));
        assert_eq!(run.seen(placed, (200, 100)), square(10.0, 20.0, 5.0));
        assert_eq!(run.side((200, 100)), 2000);
        assert_eq!(run.side((400, 200)), 4000);
    }
}

#[cfg(test)]
#[cfg(all(feature = "engine-rxing", feature = "engine-qr-grid"))]
mod slanted_look {
    //! The look along bars on a slant (07-pipeline property 13): when it is
    //! asked for, what it reads, and what bounds it.
    #![allow(clippy::unwrap_used, clippy::cast_precision_loss)]

    use super::*;
    use crate::rescue::test_symbols::code_of;
    use crate::transform::normalize;
    use crate::{ImageInput, Limits};

    /// The bars and spaces of the EAN-13 4006381333931.
    const EAN13: &str = "10100011010100111010111101111010001001011001101010100001010000101000010111010010000101100110101";
    /// Those of an ITF of two digits a pair, 09506000134352, as widths.
    const ITF: &str =
        "11111113313311311133131111313313111111333311331311113113133111313113311113311";

    fn blank(size: (u32, u32)) -> LumaImage {
        let data = vec![235; size.0 as usize * size.1 as usize];
        LumaImage::new(data, size.0, size.1)
    }

    /// `img` with `modules` drawn around `middle`, `module` pixels each and
    /// `tall` high, turned `degrees`.
    fn drawn(
        img: &LumaImage,
        modules: &[bool],
        middle: (f32, f32),
        (module, tall): (f32, f32),
        degrees: f32,
    ) -> LumaImage {
        let (sin, cos) = degrees.to_radians().sin_cos();
        let half = modules.len() as f32 / 2.0;
        let data = (0..).zip(img.data()).map(|(at, &light): (u32, &u8)| {
            let x = (at % img.width()) as f32 + 0.5 - middle.0;
            let y = (at / img.width()) as f32 + 0.5 - middle.1;
            let u = ((x * cos + y * sin) / module + half).floor();
            let is_in = (y * cos - x * sin).abs() <= tall / 2.0 && u >= 0.0;
            #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let bar = is_in && modules.get(u as usize) == Some(&true);
            if bar { 40 } else { light }
        });
        LumaImage::new(data.collect(), img.width(), img.height())
    }

    fn ean13() -> Vec<bool> {
        EAN13.bytes().map(|module| module == b'1').collect()
    }

    fn itf() -> Vec<bool> {
        let widths = ITF.bytes().map(|width| usize::from(width - b'0'));
        widths
            .enumerate()
            .flat_map(|(at, width)| std::iter::repeat_n(at % 2 == 0, width))
            .collect()
    }

    /// A page of 900 by 600 with an EAN-13 at 45 degrees on its right.
    fn slanted() -> LumaImage {
        drawn(
            &blank((900, 600)),
            &ean13(),
            (600.0, 300.0),
            (4.0, 90.0),
            45.0,
        )
    }

    /// The same with a QR Code on its left.
    fn a_pair() -> LumaImage {
        let (page, code) = (slanted(), code_of(b"beside", 2));
        let mut data = page.data().to_vec();
        for (at, color) in code.iter().enumerate() {
            let (x, y) = (at % 25 * 8 + 60, at / 25 * 8 + 200);
            if *color == qrcode::Color::Dark {
                for row in y..y + 8 {
                    data[row * 900 + x..][..8].fill(40);
                }
            }
        }
        LumaImage::new(data, 900, 600)
    }

    fn unbounded(profile: &ScanProfile) -> ScanConfig {
        ScanConfig {
            budget_ms: None,
            ..profile.clone().config()
        }
    }

    /// What a walk reads, and how many places it reads along their bars.
    fn walked(img: &LumaImage, config: &ScanConfig) -> (Vec<String>, usize) {
        let input = ImageInput::luma8(img.data(), img.width(), img.height());
        let planes = normalize(&input, &Limits::default()).unwrap();
        DONE.with_borrow_mut(Vec::clear);
        let outcome = run(&planes, config, &CancelToken::new(), None).unwrap();
        assert_eq!(outcome.trace.budget_exhausted, Some(false));
        let along = DONE.take().into_iter().filter(|&what| what == "along");
        let read = outcome.merged.into_iter().map(|one| one.text);
        (read.collect(), along.count())
    }

    #[test]
    fn it_is_asked_where_nothing_was_read_and_beside_a_code_where_a_walk_goes_on() {
        for profile in [ScanProfile::Frame, ScanProfile::Fast, ScanProfile::Full] {
            let config = unbounded(&profile);
            let (read, along) = walked(&slanted(), &config);
            assert_eq!((&read[..], along), (&["4006381333931".to_owned()][..], 1));
            let (read, along) = walked(&a_pair(), &config);
            let is_camera = matches!(profile, ScanProfile::Frame);
            assert_eq!(along, usize::from(!is_camera), "{profile:?}");
            assert_eq!(read.len(), 2 - usize::from(is_camera), "{profile:?}");
        }
        // it is a part of the direct stage
        let without = ScanConfig {
            direct: false,
            ..unbounded(&ScanProfile::Fast)
        };
        assert_eq!(walked(&slanted(), &without).1, 0);
    }

    #[test]
    fn it_is_asked_for_the_symbologies_it_reads() {
        for (formats, along) in [
            (vec![Symbology::QrCode, Symbology::DataMatrix], 0),
            (vec![Symbology::Ean13], 1),
            // read as the first two transforms of the enhance stage too
            (vec![Symbology::Itf], 3),
        ] {
            let config = ScanConfig {
                formats: formats.clone(),
                ..unbounded(&ScanProfile::Fast)
            };
            let (read, own) = walked(&slanted(), &config);
            assert_eq!(own, along, "{formats:?}");
            assert_eq!(read.len(), usize::from(along == 1), "{formats:?}");
        }
    }

    #[test]
    fn it_reads_no_part_of_a_plane_without_bars_on_a_slant() {
        let level = drawn(
            &blank((900, 600)),
            &ean13(),
            (450.0, 300.0),
            (4.0, 90.0),
            0.0,
        );
        for profile in [ScanProfile::Frame, ScanProfile::Fast] {
            let config = unbounded(&profile);
            assert_eq!(walked(&blank((900, 600)), &config), (vec![], 0));
            assert_eq!(walked(&level, &config).1, 0);
            // stripes are no symbol
            let stripes: Vec<bool> = (0..120).map(|at| at / 2 % 2 == 0).collect();
            let page = drawn(
                &blank((900, 600)),
                &stripes,
                (450.0, 300.0),
                (4.0, 200.0),
                45.0,
            );
            assert_eq!(walked(&page, &config), (vec![], 0));
        }
    }

    /// A row that leaves the bars of an ITF by their side reads a part of it:
    /// one that was read is asked again, in every profile.
    #[test]
    fn an_itf_read_is_asked_again() {
        let modules = itf();
        let whole = ["09506000134352".to_owned()];
        for degrees in [15.0, 35.0, 60.0] {
            let page = drawn(
                &blank((900, 600)),
                &modules,
                (450.0, 300.0),
                (4.0, 200.0),
                degrees,
            );
            let (read, along) = walked(&page, &unbounded(&ScanProfile::Frame));
            // once more at another size, where no row gives it
            let sizes = 1 + usize::from(degrees > 20.0);
            assert_eq!((&read[..], along), (&whole[..], sizes), "{degrees}");
        }
        // one along the rows is not
        let page = drawn(
            &blank((900, 600)),
            &modules,
            (450.0, 300.0),
            (4.0, 200.0),
            2.0,
        );
        let (read, along) = walked(&page, &unbounded(&ScanProfile::Frame));
        assert_eq!((&read[..], along), (&whole[..], 0));
    }

    /// No check digit guards an ITF: the look reads it at two sizes. It is given
    /// when both say one number. An EAN-13 has a check digit.
    #[test]
    fn an_itf_is_read_at_two_sizes() {
        let turned = |modules: &[bool], module: f32| {
            let (middle, tall) = ((450.0, 300.0), 15.0 * module);
            drawn(&blank((900, 600)), modules, middle, (module, tall), 45.0)
        };
        let config = unbounded(&ScanProfile::Frame);
        for (modules, module, along) in [
            (itf(), 4.0, 2),
            // its bars are fine: twice the size is the second one
            (itf(), 2.5, 2),
            (ean13(), 4.0, 1),
        ] {
            let (read, own) = walked(&turned(&modules, module), &config);
            assert_eq!((read.len(), own), (1, along), "{module}");
        }
        // the second size is still there where the first takes all it can
        let page = drawn(
            &blank((1600, 1600)),
            &itf(),
            (800.0, 800.0),
            (9.0, 700.0),
            45.0,
        );
        let (read, own) = walked(&page, &config);
        assert_eq!((&read[..], own), (&["09506000134352".to_owned()][..], 2));
    }

    fn looked(run: &mut Run<'_>, img: &LumaImage, config: &ScanConfig) -> Result<usize> {
        DONE.with_borrow_mut(Vec::clear);
        let mut stages = Vec::new();
        let done = run.look_along((img, img), &StageFormats::of(config), config, &mut stages);
        done.map(|()| DONE.take().len())
    }

    #[test]
    fn it_does_not_start_past_the_deadline_nor_once_cancelled() {
        let (img, config) = (slanted(), unbounded(&ScanProfile::Frame));
        let cancel = CancelToken::new();
        let mut late = Run::new(&cancel, Some(Instant::now()), (900, 600), Seed::default());
        assert_eq!(looked(&mut late, &img, &config).unwrap(), 0);
        assert!(late.cut, "the walk says that a planned part is missing");
        // one that has nothing to ask is not cut for it
        let mut late = Run::new(&cancel, Some(Instant::now()), (900, 600), Seed::default());
        let codes = ScanConfig {
            formats: vec![Symbology::QrCode],
            ..config.clone()
        };
        assert_eq!(looked(&mut late, &img, &codes).unwrap(), 0);
        assert!(!late.cut);
        // nor is one whose page shows no bars on a slant
        let page = LumaImage::new(vec![230; 900 * 600], 900, 600);
        let mut late = Run::new(&cancel, Some(Instant::now()), (900, 600), Seed::default());
        assert_eq!(looked(&mut late, &page, &config).unwrap(), 0);
        assert!(!late.cut);
        cancel.cancel();
        let mut run = Run::new(&cancel, None, (900, 600), Seed::default());
        let ended = looked(&mut run, &img, &config).unwrap_err();
        assert_eq!(ended.code(), "QRS-005");
    }

    /// What it reads is left out when a code published before would be so no
    /// more: here the last of the sixteen that a report holds.
    #[test]
    fn it_takes_no_code_away() {
        let (img, config) = (slanted(), unbounded(&ScanProfile::Fast));
        let cancel = CancelToken::new();
        for (others, is_added) in [(15, true), (16, false)] {
            let mut run = Run::new(&cancel, None, (900, 600), Seed::default());
            run.attempts = 1;
            for index in 0..others {
                let key = ContentKey {
                    raw: format!("{index:02}").into_bytes(),
                    eci: EciEvidence::NoEci,
                    fnc1: Fnc1::None,
                };
                // read after what the look reads, which comes before them
                let rank = Rank {
                    attempt: 9,
                    source: 0,
                    index,
                };
                let mut own = Read::new(Symbology::Code39, key, EngineKind::Rxing, rank);
                let line = [(10.0, 5.0), (90.0, 5.0)].map(|(x, y)| Point { x, y });
                own.observations = vec![Observation {
                    footprint: Footprint::candidate(
                        Kind::Segment,
                        line.to_vec(),
                        EngineKind::Rxing,
                    ),
                    rank,
                    side: 900,
                }];
                run.store.collect(own);
            }
            assert!(looked(&mut run, &img, &config).unwrap() > 0);
            let read = run.store.reconcile();
            assert_eq!(read.len(), 16);
            let own = read.iter().any(|own| own.key.raw == b"4006381333931");
            assert_eq!(own, is_added, "{others}");
            // the walk is back on its own image
            assert!(run.window.is_none());
        }
    }

    /// The bars of a code read at a place no reader measured would be taken for
    /// another's.
    #[test]
    fn it_is_not_asked_where_the_place_of_a_code_is_unknown() {
        let (img, config) = (slanted(), unbounded(&ScanProfile::Fast));
        let cancel = CancelToken::new();
        for (is_measured, is_asked) in [(true, true), (false, false)] {
            let mut run = Run::new(&cancel, None, (900, 600), Seed::default());
            let key = ContentKey {
                raw: b"01".to_vec(),
                eci: EciEvidence::NoEci,
                fnc1: Fnc1::None,
            };
            let rank = Rank {
                attempt: 0,
                source: 0,
                index: 0,
            };
            let mut own = Read::new(Symbology::Code39, key, EngineKind::Rxing, rank);
            let line = [(10.0, 5.0), (90.0, 5.0)].map(|(x, y)| Point { x, y });
            let footprint = Footprint::candidate(Kind::Segment, line.to_vec(), EngineKind::Rxing);
            own.observations = vec![Observation {
                footprint,
                rank,
                side: 900,
            }];
            own.observations.retain(|_| is_measured);
            run.store.collect(own);
            assert_eq!(looked(&mut run, &img, &config).unwrap() > 0, is_asked);
        }
    }

    #[test]
    fn its_reads_count_as_one_direct_stage() {
        let stage = |stage: &str, transforms_tried, detections_found| StageTrace {
            stage: stage.to_owned(),
            transforms_tried,
            ms: 2.0,
            detections_found,
        };
        let told = |own: Vec<StageTrace>, look: Vec<StageTrace>| {
            let mut stages = own;
            joined(&mut stages, look);
            let told = stages.into_iter();
            let told = told.map(|own| {
                let ms = own.ms.to_bits();
                (own.stage, own.transforms_tried, ms, own.detections_found)
            });
            told.collect::<Vec<_>>()
        };
        let pyramid = || stage("pyramid", 1, 0);
        let line = |stage: &str, tried: u32, ms: f64, found: u32| {
            (stage.to_owned(), tried, ms.to_bits(), found)
        };
        let look = || {
            vec![
                stage("direct", 1, 1),
                stage("direct", 1, 0),
                stage("direct", 1, 2),
            ]
        };
        let first = line("pyramid", 1, 2.0, 0);
        assert_eq!(
            told(vec![pyramid()], look()),
            [first.clone(), line("direct", 3, 6.0, 3)]
        );
        assert_eq!(
            told(vec![pyramid(), stage("direct", 1, 4)], look()),
            [first.clone(), line("direct", 4, 8.0, 7)]
        );
        assert_eq!(told(vec![pyramid()], vec![]), [first]);
        assert_eq!(told(vec![], vec![]), []);
        // an ITF that the first stage read is asked again at two sizes
        let page = drawn(
            &blank((900, 600)),
            &itf(),
            (450.0, 300.0),
            (4.0, 200.0),
            35.0,
        );
        let input = ImageInput::luma8(page.data(), 900, 600);
        let planes = normalize(&input, &Limits::default()).unwrap();
        let config = unbounded(&ScanProfile::Frame);
        let outcome = run(&planes, &config, &CancelToken::new(), None).unwrap();
        let stages = outcome.trace.stages.iter();
        let direct = stages.filter(|own| own.stage == "direct");
        assert_eq!(direct.count(), 1, "{:?}", outcome.trace);
    }

    #[test]
    fn a_count_of_pixels_bounds_what_it_reads() {
        // bars of chance on a slant over all of a page: the place takes all the
        // pixels there are, and is read once
        let mut seed = 7u32;
        let mut modules = vec![true];
        while modules.len() < 200 {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            let dark = !modules[modules.len() - 1];
            modules.extend(std::iter::repeat_n(dark, 1 + (seed >> 16) as usize % 4));
        }
        let page = drawn(
            &blank((1800, 1800)),
            &modules,
            (900.0, 900.0),
            (6.0, 1100.0),
            45.0,
        );
        let config = unbounded(&ScanProfile::Fast);
        assert_eq!(walked(&page, &config).1, 1);

        let source = blank((3000, 3000));
        let coarse = blank((1000, 1000));
        let place = |size: (u32, u32)| Laid {
            from: Point { x: 200.0, y: 100.0 },
            along: Point { x: 0.6, y: 0.8 },
            size,
        };
        let of = |size, pixels| Slanted::of(place(size), (&coarse, &source), pixels);
        // twice the plane at most, though the picture has three pixels for one
        let own = of((300, 100), SLANTED_PIXELS);
        assert_eq!((own.size, own.of.width()), ((600, 200), 3000));
        assert_eq!(own.window, own.in_the_picture);
        assert_eq!(own.window.from, Point { x: 600.0, y: 300.0 });
        assert_eq!(own.window.size, (900, 300));
        // in the pixels that are left, of the plane when it has as many
        for pixels in [100_000, 30_000, 5_000] {
            let own = of((300, 100), pixels);
            assert!(own.pixels() <= pixels && own.pixels() * 10 > pixels * 9);
            assert_eq!(own.of.width(), if pixels > 30_000 { 3000 } else { 1000 });
            assert_eq!(own.in_the_picture.size, (900, 300));
        }
        // and twice its own size, in no more than those left after it
        assert_eq!(own.scaled(2.0, SLANTED_PIXELS).size, (1200, 400));
        // a second size is a quarter more on a side at least, or as much less
        assert_eq!(own.scaled(0.75, SLANTED_PIXELS).size, (450, 150));
        for (times, pixels, is_another) in [
            (0.75, SLANTED_PIXELS, true),
            (2.0, SLANTED_PIXELS, true),
            (2.0, 190_000, true),
            (2.0, 180_000, false),
            (1.0, SLANTED_PIXELS, false),
        ] {
            let again = own.scaled(times, pixels);
            assert_eq!(again.is_another_than(&own), is_another, "{times} {pixels}");
        }
        let less = own.scaled(2.0, 300_000);
        assert!(
            less.pixels() <= 300_000 && less.size.0 > 900,
            "{:?}",
            less.size
        );
        assert_eq!(less.window, own.window);
    }
}
