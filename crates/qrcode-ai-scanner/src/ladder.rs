//! Deterministic decode ladder — S1 pyramid → S2 direct → S3 enhance → S4
//! deep → S5 rescue.
//!
//! Replaces the v0.2 RNG brute force: the attempt sequence is a fixed,
//! declared order, so the same input under the same config always walks the
//! same path. Budget (wall clock) and cooperative cancellation are checked
//! between attempts, and between the regions an rxing pass reads
//! ([`engine::Ends`]): one reading is not interruptible.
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
//! Every attempt runs the engines, re-derives the grids rqrr detected but
//! could not decode (at most `MAX_RESCUE_CANDIDATES`, while a QR Code read
//! the scanner has not parsed is in play — rqrr's adapter already decided
//! the first four grids' orientation: per grid at most one extra raw read
//! of its own grid and two plain RS passes, no image sampling), records the
//! refusals they prove, re-reads the reads no parse of the attempt carries
//! where they lie and no recorded refusal withholds (`engine::locate`, at
//! most `MAX_REREADS` per scan) and collects the reads
//! (`engine::reconcile`). Nothing is decided per attempt: the walk ends
//! with one more pass over the rescue candidates collected in every
//! attempt — clean RS, no sampling, past the deadline too (a refusal stays a
//! refusal; cancellation is checked before it) — and the reconciliation of
//! the whole read set.
//!
//! A walk that ends without a matrix code reads a small copy of the picture
//! last, for the QR family alone ([`SMALL_SIDE`], the `small` stage): a count
//! of pixels bounds it and the deadline does not, so it takes no time from a
//! stage, and a picture that a stage reads never pays for it.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use web_time::Instant;

use crate::engine::content::{self, ContentKey, EciEvidence, Fnc1, Reading, Segments};
use crate::engine::locate::{LocateHint, Located};
use crate::engine::occurrence::{self, Footprint, Kind, Observation};
use crate::engine::reconcile::{Geometry, Rank, Read, ReadStore, Reconciled, Seed, inside, source};
use crate::engine::{self, RawDetection, Refusal};
use crate::error::{Result, ScanError};
use crate::input::LumaImage;
use crate::report::{EngineKind, PipelineTrace, Point, Saturation, StageTrace, Symbology};
use crate::rescue::{Acceptance, Margin, Rederived, RescueCandidate};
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
    /// S2 — decode the full-resolution luma.
    pub direct: bool,
    /// S3 — enhance set: otsu · invert · contrast · R/G/B channels.
    pub enhance: bool,
    /// S4 — curated deep grid (size × contrast × binarization).
    pub deep: bool,
    /// Longest side of the S1 pyramid attempt.
    pub pyramid_side: u32,
    /// Hard cap on the longest side of ANY image handed to the engines —
    /// the wall-clock of one reading is otherwise unbounded (a single rxing
    /// `TryHarder` reading of 64MP is not interruptible). Detections are
    /// rescaled to original coordinates.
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
    /// symbology is outside the QR family, the deep stage and the small copy
    /// when none is inside it. A listed symbology is read by the same readers,
    /// judged and reported as in an unrestricted scan, with the one difference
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
    /// the two hints it drives (the thin-margin priority path of
    /// `raise_error_correction`, and `low_correction_margin`). The margin is
    /// still measured: it caps the composite either way.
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

/// Rescue candidates kept per walk (S5 cost is per candidate) and
/// re-derived per attempt.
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
    /// ([`LadderOutcome::adopt_small_copy`]).
    with_small_copy: Option<Published>,
    /// Re-reads the scan spent.
    rereads: usize,
    pub trace: PipelineTrace,
}

/// The reads of a walk as its report publishes them.
#[derive(Debug)]
struct Published {
    merged: Vec<MergedDetection>,
    /// Aligned with `merged` ([`LadderOutcome::contents`]).
    contents: Vec<(ContentKey, Reading)>,
    saturation: Saturation,
}

impl Published {
    /// Whether one of the detections `family` names is published.
    fn reads(&self, family: impl Fn(Symbology) -> bool) -> bool {
        self.merged.iter().any(|d| family(d.symbology))
    }
}

impl LadderOutcome {
    /// What the opposite-background walk starts from: this walk's
    /// refusals (those past capacity included), the contents its parses
    /// read, and the re-reads already spent.
    pub(crate) fn seed(&self) -> Seed {
        self.store.seed(self.rereads)
    }

    /// Publish what the walk's small copy adds to its reads, if anything.
    /// The scan asks once no other walk can answer. Returns whether it added
    /// something.
    pub(crate) fn adopt_small_copy(&mut self) -> bool {
        let Some(published) = self.with_small_copy.take() else {
            return false;
        };
        self.merged = published.merged;
        self.contents = published.contents;
        self.trace.saturation = Some(published.saturation);
        true
    }

    /// Fold a second walk (the alpha fallback) in: both walks stay in the
    /// trace — their stages, panics and time, and the cut of either (the
    /// report is partial when the deadline prevented a planned unit of one
    /// of them) — and its detections replace these only when it found some.
    /// It started from this walk's refusals and protection ([`run_seeded`])
    /// and applied them place by place, so whatever it publishes already
    /// stands against them. The small copies come after both: this walk's
    /// where the fallback read nothing, else the fallback's. Returns whether
    /// the fallback found a detection.
    pub(crate) fn fold_fallback(&mut self, mut fallback: LadderOutcome) -> bool {
        if !fallback.merged.is_empty() || !self.adopt_small_copy() {
            fallback.adopt_small_copy();
        }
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
        // the fallback runs after a walk that published nothing: its
        // detection and occurrence capacities held; a read left out by
        // either walk is left out of the scan
        self.trace.saturation = Some(Saturation::either(
            self.trace.saturation.unwrap_or_default(),
            fallback.trace.saturation.unwrap_or_default(),
        ));
        let found = !fallback.merged.is_empty();
        if found {
            self.merged = fallback.merged;
            self.contents = fallback.contents;
        }
        found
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
    /// Grids detected but not decoded (rqrr stream readable) — S5 inputs
    /// and the end-of-walk pass's grids. Corners already rescaled to
    /// original space; capped to bound cost.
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
    /// Engine passes the walks of this thread ran ([`Run::engine_pass`]) —
    /// the witness that an attempt reused one.
    static ENGINE_PASSES: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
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
            candidate.stream.clone(),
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

/// The footprint of a candidate's grid (rqrr detected it; original-space
/// bounds) as the observation of its parse or rescue.
fn candidate_observation(
    candidate: &RescueCandidate,
    rank: Rank,
    orig: (u32, u32),
    side: u32,
) -> Option<Observation> {
    let modules = usize::from(candidate.version) * 4 + 17;
    observation(
        occurrence::rqrr_footprint(candidate.corners, modules, candidate.pixel),
        rank,
        orig,
        side,
    )
}

/// An engine read the scanner has not parsed, of a QR Code symbol.
fn unparsed_qr(read: &Read) -> bool {
    !read.engines.is_empty() && read.symbology == Symbology::QrCode && !read.parsed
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
            rescue_candidates: Vec::new(),
            attempts: 0,
            rereads,
            margin_rereads: Vec::new(),
            confirmations: Vec::new(),
            confirming: std::cell::Cell::new(CONFIRMING_PIXELS),
            panics: 0,
            cut: false,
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
        let place = |corners: [Point; 4]| rescaled(corners, dims, self.orig);
        let stream = match (hit.masked_stream, hit.version, hit.ec, hit.mask) {
            (Some(stream), Some(version), Some(ec), Some(mask)) => {
                Some((stream, version, ec, mask))
            }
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
        let mut read =
            Read::new(hit.symbology, key, Some(hit.engine), rank).at(hit.location.map(place));
        read.segments = hit.segments;
        read.engine_reading = hit.engine_reading;
        read.parsed = hit.parsed;
        read.margin = hit.margin;
        read.needs_confirmation = hit.needs_confirmation;
        read.linked_composite = hit.linked_composite;
        read.identifier = hit.identifier;
        let side = dims.0.max(dims.1);
        read.scales = Some((side, side));
        read.geometry = geometry;
        read.matrix_regions
            .extend(hit.matrix_region.map(|region| region.mapped(place)));
        read.observations.extend(observation(
            hit.footprint.rescaled(dims, self.orig),
            rank,
            self.orig,
            side,
        ));
        (read, hit.locate)
    }

    /// Re-derive grids rqrr detected but did not decode (plain RS, no luma
    /// sampling — or the re-derivation the engine pass already chose their
    /// orientation with): a stream that parses is a candidate parse — its
    /// declarations, FNC1 position, segments, geometry and the correction
    /// margin of the word it corrected, no engine; one proven malformed is a
    /// refusal at the grid's place. At most `MAX_RESCUE_CANDIDATES`, in the
    /// order given (original-space corners, photometry stamped); a parse
    /// observes its grid's footprint in the `orig` image, measured on a
    /// plane whose longest side is `side` (0: not known).
    fn rederive(
        candidates: &[RescueCandidate],
        attempt: u32,
        orig: (u32, u32),
        side: u32,
    ) -> (Vec<Read>, Vec<Refusal>) {
        let mut reads = Vec::new();
        let mut refusals = Vec::new();
        for (index, candidate) in candidates.iter().take(MAX_RESCUE_CANDIDATES).enumerate() {
            let derived = candidate.rederived.clone().unwrap_or_else(|| {
                crate::rescue::rederive(
                    &candidate.stream,
                    candidate.version,
                    candidate.ec,
                    candidate.mask,
                    Acceptance::Engine,
                )
            });
            match derived {
                Rederived::Parsed { parsed, margin } => {
                    let key = ContentKey {
                        raw: parsed.bytes,
                        eci: EciEvidence::from_marks(parsed.eci),
                        fnc1: parsed.fnc1,
                    };
                    let rank = Rank {
                        attempt,
                        source: source::CANDIDATE,
                        index: u32::try_from(index).unwrap_or(u32::MAX),
                    };
                    let mut read =
                        Read::new(Symbology::QrCode, key, None, rank).at(Some(candidate.corners));
                    read.segments = Segments::Observed(parsed.segments);
                    read.parsed = true;
                    // the scanner error-corrected this word itself: the
                    // acceptance weighs its margin like any read's (an
                    // FNC1 or Hanzi symbol has no other measured word)
                    read.margin = Margin::Known(margin);
                    read.geometry = candidate_geometry(candidate);
                    read.observations
                        .extend(candidate_observation(candidate, rank, orig, side));
                    reads.push(read);
                }
                Rederived::Malformed { port } => {
                    refusals.extend(Refusal::new(port, None, Some(candidate.corners)));
                }
                Rederived::Unverified(_) => {}
            }
        }
        (reads, refusals)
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
                        rqrr: None,
                        place: read.location,
                        grid: None,
                    });
                }
                Located::Refused { .. } | Located::Unverified => i += 1,
            }
        }
    }

    /// The re-read a read can still learn from, if any: its declarations
    /// re-read unless a parsed read or candidate parse of the attempt
    /// carries the read where it lies; otherwise — or once such a parse
    /// carries it — the margin re-read of a port read at EC level L or M
    /// ([`LocateHint::for_margin`]), once per content, while no read of that
    /// content — the attempt's or the walk's — has a known margin of zero or
    /// more. The parse that carries the declarations may have corrected its
    /// own word past the Annex B reserve (rqrr's sampling of the grid): the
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
                let mut read = Read::new(Symbology::QrCode, key, Some(EngineKind::Rescue), rank)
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
                candidate.corners = rescaled(candidate.corners, attempt_dims, self.orig);
                candidate.pixel = rescaled_pixel(candidate.pixel, attempt_dims, self.orig);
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

    /// One attempt's engine pass, collected: its candidates re-derived while
    /// an unparsed QR Code read is in play, the refusals they prove
    /// recorded, the re-reads (which record their own), then the reads.
    /// Returns the reads the adapters delivered — what the trace counts.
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
        let mut reads: Vec<(Read, Option<LocateHint>)> = outcome
            .detections
            .into_iter()
            .enumerate()
            .map(|(i, hit)| {
                let rank = Rank {
                    attempt: index,
                    source: match hit.engine {
                        EngineKind::Rxing => source::RXING,
                        EngineKind::Rqrr => source::RQRR,
                        EngineKind::Rescue => source::RESCUE,
                    },
                    index: u32::try_from(i).unwrap_or(u32::MAX),
                };
                self.read_of(hit, rank, dims, inverts)
            })
            .collect();
        let mut refusals: Vec<Refusal> = outcome
            .refused
            .into_iter()
            .map(|refusal| Refusal {
                place: refusal.place.map(|place| rescaled(place, dims, self.orig)),
                grid: refusal
                    .grid
                    .map(|grid| grid.mapped(|outer| rescaled(outer, dims, self.orig))),
                ..refusal
            })
            .collect();
        // the attempt's grids in original space, photometry stamped,
        // re-derived while an unparsed QR read is in play
        if reads.iter().any(|(read, _)| unparsed_qr(read)) || self.store.unparsed_qr() {
            let candidates: Vec<RescueCandidate> = outcome
                .rescue
                .iter()
                .map(|candidate| RescueCandidate {
                    corners: rescaled(candidate.corners, dims, self.orig),
                    pixel: rescaled_pixel(candidate.pixel, dims, self.orig),
                    inverted: inverts,
                    ..candidate.clone()
                })
                .collect();
            let (parses, refused) =
                Self::rederive(&candidates, index, self.orig, dims.0.max(dims.1));
            reads.extend(parses.into_iter().map(|read| (read, None)));
            refusals.extend(refused);
        }
        // recorded before the re-reads: a read they withhold is not re-read
        for refusal in refusals {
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
    /// § Acceptance, rule 3): a read of `outcome` whose bytes no second line
    /// reads again ([`reads_on_a_second_line`]) leaves the outcome before
    /// anything caches, collects or confirms it. Returns how many left:
    /// reads the adapters delivered, which the trace still counts. Decoder
    /// panics caught on the second lines join those of the pass. Once the
    /// walk is cancelled no line is looked for, and a read still held is not
    /// kept.
    fn hold_to_second_line(&self, img: &LumaImage, outcome: &mut engine::EngineOutcome) -> u32 {
        let mut panics = 0u8;
        let delivered = outcome.detections.len();
        let cancelled = || self.cancel.is_cancelled();
        outcome.detections.retain(|hit| {
            !needs_second_line(hit.symbology)
                || reads_on_a_second_line(img, hit, &cancelled, &mut panics)
        });
        outcome.panics = outcome.panics.saturating_add(panics);
        u32::try_from(delivered - outcome.detections.len()).unwrap_or(u32::MAX)
    }

    /// The engines' pass over `img` under `filter`, the passes that read
    /// no QR-family symbol left out where nothing but QR-family symbols can
    /// be read ([`Run::nothing_but_qr_codes`], 07-pipeline property 8), as
    /// `narrowed` answers. rqrr's pass over `img` is part of that question,
    /// so it runs first ([`engine::decode_narrowed`]).
    fn decode(&self, img: &LumaImage, filter: engine::FormatFilter) -> engine::EngineOutcome {
        #[cfg(feature = "engine-rxing")]
        if let Some(narrowed) = narrowed(filter) {
            return self.within(|ends| {
                engine::decode_narrowed(img, filter, ends, |rqrr| {
                    if self.nothing_but_qr_codes(img, rqrr) {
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
            shared: None,
        })
    }

    /// Whether every pixel of `img` outside the QR-family symbols known in
    /// it has one value. The symbols are those the walk admitted
    /// ([`ReadStore::qr_regions`]) and the grids rqrr measured in this pass
    /// (`rqrr`): read, refused, or located with format information that
    /// reads. Each is grown by one of its modules ([`grown`]). Pixels
    /// of one value hold no transition, so no reader reads a symbol out of
    /// them: whatever another family would read in `img` lies over a
    /// QR-family symbol or within one module of its edge.
    #[cfg(feature = "engine-rxing")]
    fn nothing_but_qr_codes(&self, img: &LumaImage, rqrr: &engine::EngineOutcome) -> bool {
        let dims = (img.width(), img.height());
        let admitted = self
            .store
            .qr_regions()
            .into_iter()
            .map(|region| region.mapped(|corners| rescaled(corners, self.orig, dims)));
        let read = rqrr.detections.iter().filter_map(|hit| hit.matrix_region);
        let refused = rqrr.refused.iter().filter_map(|refusal| {
            refusal.place.map(|corners| engine::MatrixRegion {
                corners,
                grid: refusal.grid,
            })
        });
        let located = rqrr.rescue.iter().map(located_region);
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
        ENGINE_PASSES.with(|passes| passes.set(passes.get() + 1));
        let mut outcome = self.decode(img, filter);
        let single_line = self.hold_to_second_line(img, &mut outcome);
        if plain {
            self.plane_passes
                .push((filter, outcome.clone(), single_line));
        }
        (outcome, single_line)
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
            let img = (attempt.build)();
            let (outcome, single_line) = self.engine_pass(&img, filter);
            let pending: Vec<(Symbology, Vec<u8>)> = outcome
                .detections
                .iter()
                .filter(|hit| hit.needs_confirmation)
                .map(|hit| (hit.symbology, hit.raw.clone()))
                .collect();
            // the trace counts the reads the adapters delivered, those a
            // second line refused included
            found_total = found_total
                .saturating_add(self.collect_attempt(&img, outcome, attempt.inverts))
                .saturating_add(single_line);
            tried += 1;
            self.confirm(&img, pending, attempt.inverts);
        }
        stages.push(StageTrace {
            stage: name.to_owned(),
            transforms_tried: tried,
            ms: started.elapsed().as_secs_f64() * 1_000.0,
            detections_found: found_total,
        });
        Ok(stop)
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
    ) -> Result<Option<Published>> {
        self.check_cancel()?;
        let started = Instant::now();
        let img = transform::downscale_to(work, SMALL_SIDE);
        let pixels = std::cell::Cell::new(SMALL_PIXELS);
        let ends = engine::Ends {
            cancelled: &|| self.cancel.is_cancelled(),
            late: &|| self.out_of_budget(),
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
        let all = (found > 0).then(|| self.published(luma));
        (self.store, self.rereads, self.margin_rereads) = (store, rereads, measured);
        stages.push(StageTrace {
            stage: "small".to_owned(),
            transforms_tried: 1,
            ms: started.elapsed().as_secs_f64() * 1_000.0,
            detections_found: found,
        });
        Ok(all.filter(|all| all.reads(Symbology::is_qr_family)))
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

/// Whether a read of `symbology` is collected only once its bytes read
/// again beside its scan line (07-pipeline § Acceptance, rule 3): the
/// UPC/EAN symbologies, UPC-E, EAN-8, EAN-13 and UPC-A. rxing reads their
/// digits out of one line across a matrix symbol drawn with round or
/// heart-shaped modules, and reads them there at every scale of the image:
/// a read at an independent scale confirms them, and a check digit is one
/// chance in ten.
fn needs_second_line(symbology: Symbology) -> bool {
    bars(symbology).is_some()
}

/// What the second line of a read knows of its symbol's bars.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Bars {
    /// Modules between the two points rxing 0.9.4 reports for a read
    /// (`upc_ean_reader.rs`): the middle of the start guard, three modules
    /// wide, and the middle of the end pattern.
    span: f32,
}

/// UPC-E: 51 modules, the last six its end pattern.
const UPCE: Bars = Bars { span: 46.5 };

/// EAN-8: 67 modules, the last three its end guard.
const EAN8: Bars = Bars { span: 64.0 };

/// EAN-13, and UPC-A, which is an EAN-13 led by a zero: 95 modules, the
/// last three its end guard.
const EAN13: Bars = Bars { span: 92.0 };

/// The bars of a read of `symbology`; `None` for every symbology but the
/// UPC/EAN ones.
fn bars(symbology: Symbology) -> Option<Bars> {
    match symbology {
        Symbology::UpcE => Some(UPCE),
        Symbology::Ean8 => Some(EAN8),
        Symbology::Ean13 | Symbology::UpcA => Some(EAN13),
        _ => None,
    }
}

/// Where a second line is looked for, in modules of the read.
///
/// Along the scan line, [`SECOND_LINE_REACH`] modules past each of its
/// points: half the end pattern, the quiet zone the reader requires after
/// it, and five modules for a symbol turned from the line, which slides
/// along it from one line to the next.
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
const SECOND_LINE_REACH: f32 = 14.0;
const SECOND_LINE_NEAR: f32 = 3.0;
const SECOND_LINE_FAR: f32 = 8.0;
const SECOND_LINE_TURN: f32 = 0.105;

/// The second lines of a read, in the order they are tried: the two bands
/// beside its scan line, then the line turned either way.
const SECOND_LINES: [fn(&ScanLine, &LumaImage) -> Option<LumaImage>; 4] = [
    |line, img| line.beside(img, true),
    |line, img| line.beside(img, false),
    |line, img| line.turned(img, SECOND_LINE_TURN),
    |line, img| line.turned(img, -SECOND_LINE_TURN),
];

/// Whether `hit` reads again on a second line ([`SECOND_LINES`]): a pass of
/// its symbology alone over one of them, ended at the first read that
/// carries its bytes. The bars of a linear symbol are many modules tall, so
/// every line across them reads the same digits; digits read out of the
/// modules of a matrix symbol hold on one line, or on two that cross the
/// same modules. The scan line is the read's first two points: those of a
/// five-digit add-on, when rxing reads one after the symbol, follow them on
/// the same line. A read with fewer points, or whose line is no row and no
/// column of the image, has no second line and is not kept. Each line is
/// cut out of `img` when its turn comes, and none once `cancelled` answers
/// yes. Decoder panics caught on the lines are added to `panics`.
fn reads_on_a_second_line(
    img: &LumaImage,
    hit: &RawDetection,
    cancelled: &dyn Fn() -> bool,
    panics: &mut u8,
) -> bool {
    // a line is read to its end whatever the scan's time (spec/02 § Budget
    // semantics); only a cancellation ends it
    let ends = engine::Ends {
        cancelled,
        late: &|| false,
        shared: None,
    };
    let ([a, b, ..], Some(bars)) = (hit.footprint.points.as_slice(), bars(hit.symbology)) else {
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
            let same = |read: &RawDetection| read.raw == hit.raw;
            let probe = engine::probe(&band, hit.symbology, EngineKind::Rxing, &same, ends);
            *panics = panics.saturating_add(probe.panics);
            probe.accepted
        })
    })
}

/// The scan line of a read in its image: a row or a column, where its two
/// points lie along it, and a module of the read.
#[derive(Debug, Clone, Copy, PartialEq)]
struct ScanLine {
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
    module: f32,
}

impl ScanLine {
    /// The line through `a` and `b`, the points of a read of a symbol with
    /// these `bars`, when it is a row or a column of the image: rxing's
    /// linear readers read the rows of an image and of its quarter turn, and
    /// nothing else.
    fn through(a: Point, b: Point, bars: Bars) -> Option<Self> {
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
        })
    }

    /// The pixels of `img` a second line holds along this one, from
    /// [`SECOND_LINE_REACH`] modules before the first point to as many past
    /// the second, the latter excluded; then how many pixels the image
    /// holds across the line.
    fn extent(&self, img: &LumaImage) -> (u32, u32, u32) {
        let (along, across) = if self.row {
            (img.width(), img.height())
        } else {
            (img.height(), img.width())
        };
        let reach = SECOND_LINE_REACH * self.module;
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
    fn beside(&self, img: &LumaImage, after: bool) -> Option<LumaImage> {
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
    fn turned(&self, img: &LumaImage, turn: f32) -> Option<LumaImage> {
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
        F::NonQr => Some(None),
        F::Set(set) if set.qr_family().is_empty() && !set.non_qr().is_empty() => Some(None),
        F::Set(set) if !set.qr_family().is_empty() && set.contains(Symbology::DataBarExpanded) => {
            Some(Some(engine::RxingPass::WithoutExpanded(filter)))
        }
        F::QrFamily | F::Only(_) | F::Set(_) => None,
    }
}

/// The most modules along a side of a QR-family symbol: a version 40 QR
/// Code's 177 (an rMQR has at most 139 along its long side, a Micro QR 17).
#[cfg(feature = "engine-rxing")]
const MOST_MODULES: u16 = 177;

/// The QR-family symbol measured at `region` and how far past it one of
/// its modules reaches: its grid's outer corners and their mean side over
/// its modules, or, where no reader measured a grid, the region's corners
/// and their mean side over [`MOST_MODULES`] — never more than one of its
/// mean modules, whatever the symbol (under perspective, a module along the
/// far edge is smaller than the mean).
#[cfg(feature = "engine-rxing")]
fn grown(region: engine::MatrixRegion) -> ([Point; 4], f32) {
    let (corners, modules) = region.grid.map_or((region.corners, MOST_MODULES), |grid| {
        (grid.outer, grid.modules)
    });
    (corners, mean_side(corners) / f32::from(modules))
}

/// The grid rqrr located at `candidate` by format information that reads:
/// its corners, and its 17 + 4 × version modules along a side.
#[cfg(feature = "engine-rxing")]
fn located_region(candidate: &crate::rescue::RescueCandidate) -> engine::MatrixRegion {
    let modules = 17 + 4 * usize::from(candidate.version);
    engine::MatrixRegion {
        corners: candidate.corners,
        grid: engine::Grid::of_rqrr(candidate.corners, modules, candidate.pixel),
    }
}

/// The mean length of the four sides of `quad`.
#[cfg(feature = "engine-rxing")]
fn mean_side(quad: [Point; 4]) -> f32 {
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
#[cfg(feature = "engine-rxing")]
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
#[cfg(feature = "engine-rxing")]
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
#[cfg(feature = "engine-rxing")]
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

/// The non-QR completion searches outside already decoded QR symbols.
/// Preserve every pixel outside the actual convex footprint: its bounding
/// rectangle could also contain a genuine adjacent barcode. This plane is
/// never used to measure or score the original symbols.
#[cfg(feature = "engine-rxing")]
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
    // Engines never see anything bigger than max_engine_side: one reading of
    // a huge image is an unbounded, uninterruptible burn.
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
                // only other symbologies ends the walk (07-pipeline property 2,
                // the known loss) unless a retail mode asks for its GS1 2D read.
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
                    let regions = run.store.qr_regions();
                    let original = run.orig;
                    let _ = run.stage(
                        "direct",
                        vec![Attempt::plain(move || {
                            let work = (luma.width(), luma.height());
                            let regions: Vec<_> = regions
                                .iter()
                                .map(|region| rescaled(region.corners, original, work))
                                .collect();
                            exclude_matrix_regions(luma, &regions)
                        })],
                        non_qr,
                        &mut stages,
                    )?;
                }
                break 'ladder;
            }
        }

        // S2 — direct full resolution.
        if config.direct && run.admit() {
            let stop = run.stage(
                "direct",
                vec![Attempt::plain(|| luma.clone())],
                reads.every,
                &mut stages,
            )?;
            if stop || run.store.settled() {
                break 'ladder;
            }
        }

        // S3 — enhance: fixed transform set at full resolution.
        if config.enhance && run.admit() {
            let mut attempts: Vec<Attempt<'_>> = vec![
                Attempt::plain(|| transform::otsu_threshold(luma)),
                Attempt::inverting(|| transform::invert(luma)),
                Attempt::plain(|| transform::contrast_stretch(luma)),
            ];
            if planes.has_color() {
                let cap = config.max_engine_side;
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
            // 17 rungs would starve the budget for nothing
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
    Ok(outcome)
}

impl Run<'_> {
    /// End of the walk, every early exit included: the candidates collected
    /// in other attempts than the reads they locate or refuse (at most
    /// `MAX_RESCUE_CANDIDATES` clean re-derivations, no sampling — past the
    /// deadline too, after a last cancellation check), then the
    /// reconciliation of the whole read set, each content interpreted
    /// ONCE and its observations grouped into occurrences over the original
    /// `luma` (whatever the deadline: bounded comparisons).
    ///
    /// Without a matrix code in it, the walk reads the small copy of its
    /// working plane (`small`, with the QR-family filter; `None` where the
    /// walk plans none) and keeps what it adds beside its own reads: the scan
    /// decides ([`LadderOutcome::adopt_small_copy`]). A walk that never
    /// started reads nothing here either, and one that its first stage ended
    /// (a barcode, read at once) stays that short.
    fn finish(
        mut self,
        mut stages: Vec<StageTrace>,
        started: Instant,
        luma: &LumaImage,
        small: Option<(&LumaImage, engine::FormatFilter)>,
    ) -> Result<LadderOutcome> {
        self.check_cancel()?;
        let attempt = self.next_attempt();
        let (parses, refusals) = Self::rederive(&self.rescue_candidates, attempt, self.orig, 0);
        for refusal in refusals {
            self.store.refuse(refusal, attempt);
        }
        for read in parses {
            self.store.collect(read);
        }
        let own = self.published(luma);
        let ended = match stages.len() {
            0 => true,
            1 => !own.merged.is_empty(),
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
        })
    }

    /// The reads collected so far, reconciled, each content interpreted
    /// ONCE and its observations grouped into occurrences over `luma`.
    fn published(&self, luma: &LumaImage) -> Published {
        // PRIMARY-detection contract: QR family first, then by earliest
        // read — on a flyer carrying a QR + a retail barcode, the scored
        // "primary" (detections[0]) never depends on detector order
        let (reconciled, detections_saturated) = self.store.reconcile_counted();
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
        let merged = reconciled
            .iter()
            .zip(&contents)
            .map(|(detection, (_, reading))| {
                let (occurrences, saturated) =
                    occurrence::group(detection.symbology, detection.observations.clone(), luma);
                occurrences_saturated |= saturated | detection.observations_dropped;
                merged_detection(
                    detection,
                    reading,
                    occurrences.into_iter().map(|o| o.footprint).collect(),
                )
            })
            .collect();
        Published {
            merged,
            contents,
            saturation: Saturation {
                reads: self.store.dropped > 0 || self.store.failed_closed(),
                detections: detections_saturated,
                occurrences: occurrences_saturated,
            },
        }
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
            (Some(stream.clone()), Some(*version), Some(*ec), Some(*mask))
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
    /// untestable). This test freezes that capability against engine bumps:
    /// if an rqrr/rxing upgrade breaks diagonal detection, this is the
    /// tripwire — not a corpus re-run six weeks later.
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
    fn probe_rescue_viability_occluded_disk() {
        // does rqrr still hand us grid + raw stream where decode fails?
        for pct in [20u32, 22, 26, 30] {
            let path = format!("/tmp/rescue-h-{pct}.png");
            let Ok(bytes) = std::fs::read(&path) else {
                continue;
            };
            let planes = normalize(&ImageInput::encoded(&bytes), &Limits::default()).unwrap();
            let luma = &planes.luma;
            let width = luma.width() as usize;
            let data = luma.data();
            let mut prepared = rqrr::PreparedImage::prepare_from_greyscale(
                width,
                luma.height() as usize,
                |x, y| data[y * width + x],
            );
            for grid in prepared.detect_grids() {
                let mut raw = Vec::new();
                let decode_ok = grid.decode_to(&mut raw).is_ok();
                let raw_data = grid.get_raw_data();
                println!(
                    "disk {pct}%: decode_to={} get_raw_data={} meta={:?}",
                    decode_ok,
                    raw_data.is_ok(),
                    raw_data
                        .as_ref()
                        .ok()
                        .map(|(m, _)| (m.version.0, m.ecc_level, m.mask)),
                );
            }
        }
        println!("probe done");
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
        assert_eq!(d.engines, vec![EngineKind::Rxing, EngineKind::Rqrr]);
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
            "rqrr's re-derivation located it"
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
        assert_eq!(d.engines, vec![EngineKind::Rxing, EngineKind::Rqrr]);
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
        let mut hit = RawDetection::qr(b"x", EciEvidence::NoEci, Fnc1::None, EngineKind::Rqrr);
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

    // ---- Run::rederive (candidates) ----

    /// The ECI 26 + FNC1-first GTIN symbol (rqrr's grid is a candidate).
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

    #[test]
    fn a_rederived_candidate_locates_a_signalled_read_and_nothing_else() {
        // ECI 26 + FNC1 first: rqrr cannot decode FNC1 (its grid is a
        // candidate), rxing's port signals the ECI
        let luma = eci26_gs1();
        let dims = (luma.width(), luma.height());
        let outcome = engine::decode_filtered(&luma, engine::FormatFilter::All);
        assert_eq!(outcome.rescue.len(), 1, "rqrr's grid");
        let (parses, refusals) = Run::rederive(&outcome.rescue, 0, dims, 0);
        assert!(refusals.is_empty());
        let [parse] = &parses[..] else {
            panic!("one candidate parse: {parses:?}");
        };
        assert_eq!(parse.key.eci, eci_mark(26, 0));
        assert_eq!(parse.key.fnc1, Fnc1::First);
        assert!(
            parse.parsed && parse.engines.is_empty(),
            "a parse, no engine"
        );
        // alone it publishes nothing; with the port's read it locates it
        let cancel = CancelToken::new();
        let mut run = fresh_run(&cancel, dims);
        run.store.collect(parse.clone());
        assert!(run.store.reconcile().is_empty());
        for (read, _) in reads_of(&run, outcome.detections, 0, dims) {
            run.store.collect(read);
        }
        let found = run.store.reconcile();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].key.eci, eci_mark(26, 0), "located over signalled");
        assert_eq!(found[0].engines, vec![EngineKind::Rxing]);
        assert!(found[0].geometry.corners.is_some() && found[0].geometry.stream.is_some());
    }

    #[test]
    fn at_most_four_candidates_are_re_derived_per_pass() {
        // five candidates, only the fifth would parse: nothing is parsed
        let luma = eci26_gs1();
        let outcome = engine::decode_filtered(&luma, engine::FormatFilter::All);
        let dud = crate::rescue::RescueCandidate {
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
            rederived: None,
        };
        let mut candidates = vec![dud; MAX_RESCUE_CANDIDATES];
        candidates.push(outcome.rescue[0].clone());
        let dims = (luma.width(), luma.height());
        let (parses, refusals) = Run::rederive(&candidates, 0, dims, 0);
        assert!(parses.is_empty() && refusals.is_empty());
        // fourth, it does
        candidates.remove(0);
        assert_eq!(Run::rederive(&candidates, 0, dims, 0).0.len(), 1);
    }

    #[test]
    fn the_end_of_walk_pass_locates_and_refuses_across_attempts() {
        // rqrr's grid collected in one attempt, rxing's read in another:
        // only the end-of-walk pass brings them together
        let cancel = CancelToken::new();
        let luma = eci26_gs1();
        let dims = (luma.width(), luma.height());
        let outcome = engine::decode_filtered(&luma, engine::FormatFilter::All);
        let mut run = fresh_run(&cancel, dims);
        run.collect_rescue(outcome.rescue, dims, false);
        for (read, _) in reads_of(&run, outcome.detections, 1, dims) {
            run.store.collect(read);
        }
        let walked = run.finish_blank(Vec::new(), Instant::now()).unwrap();
        assert_eq!(walked.merged.len(), 1);
        let d = &walked.merged[0];
        assert_eq!(d.text, "0109506000134352");
        assert_eq!(d.engines, vec![EngineKind::Rxing]);
        assert!(d.fnc1 && d.corners.is_some());
        assert_eq!(walked.contents[0].0.eci, eci_mark(26, 0));
        // FNC1 second then first: the collected grid proves the stream
        // malformed and withholds the port's GS1 read where the grid is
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
        let mut run = fresh_run(&cancel, dims);
        run.collect_rescue(outcome.rescue, dims, false);
        for (read, _) in reads_of(&run, outcome.detections, 1, dims) {
            run.store.collect(read);
        }
        assert_eq!(run.store.reconcile().len(), 1, "the port's GS1 read");
        let walked = run.finish_blank(Vec::new(), Instant::now()).unwrap();
        assert!(walked.merged.is_empty(), "{:?}", walked.merged);
        // and a cancel raised by then is honoured first
        let cancelled = CancelToken::new();
        cancelled.cancel();
        let err = fresh_run(&cancelled, dims)
            .finish_blank(Vec::new(), Instant::now())
            .unwrap_err();
        assert_eq!(err.code(), "QRS-005");
    }

    #[test]
    fn a_cancel_is_honoured_before_the_end_of_walk_pass() {
        // the end-of-walk re-derivation runs after the last attempt's
        // cancel check: a cancel raised by then is honoured first (every
        // stage off here, so no attempt checks it at all)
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
        // its corners locates it — unless rqrr's parsed read of the same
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
        // carried by rqrr's parse of the same attempt: no re-read spent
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

    /// v1-M: ECI 1000000 (above the register) then byte "abc" — rqrr
    /// decodes "abc", rxing's port signals a designator and reads "abc",
    /// the scanner's parser refuses the stream.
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
        // malformed symbol. rqrr's refused decode is recorded (the port's
        // reading and rqrr's bytes, at rqrr's bounds); a later attempt's
        // port read lies inside: no re-read is spent on it
        let luma = eci_above_the_register_abc();
        let dims = (luma.width(), luma.height());
        let outcome = engine::decode_filtered(&luma, engine::FormatFilter::All);
        let [refusal] = &outcome.refused[..] else {
            panic!("rqrr's refused decode: {:?}", outcome.refused);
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
        // rqrr's read of the same attempt measured its own word: none spent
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
        // the whole walk over that symbol: rqrr refuses it wherever it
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
                source: source::RQRR,
                index: 0,
            };
            let mut parse =
                Read::new(Symbology::QrCode, key, Some(EngineKind::Rqrr), rank).at(place);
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
    fn a_port_read_its_candidate_carries_is_still_re_read_for_its_margin() {
        // rqrr cannot decode FNC1: its grid is re-derived (a candidate parse)
        // that carries the port read's declarations and measures its own
        // word. Five corrected errors at v1-M leave that word one error past
        // the reserve (⌊(10 − 2)/2⌋ − 5 = −1): no read of the content keeps a
        // margin of zero or more, so the port read is still re-read at its
        // corners, for its margin only, once. Four errors leave the candidate
        // a margin of zero: no re-read is spent.
        for (corrupt, margin, rereads) in [
            (&[6, 8, 10, 12, 14][..], -1, 1),
            (&[6, 8, 10, 12][..], 0, 0),
        ] {
            let luma = fnc1_gtin_v1m(corrupt);
            let dims = (luma.width(), luma.height());
            let outcome = engine::decode_filtered(&luma, engine::FormatFilter::All);
            let (parses, refusals) = Run::rederive(&outcome.rescue, 0, dims, 0);
            assert!(refusals.is_empty(), "{refusals:?}");
            let [parse] = &parses[..] else {
                panic!("one candidate parse: {parses:?}");
            };
            assert_eq!(parse.margin, Margin::Known(margin), "{corrupt:?}");
            let cancel = CancelToken::new();
            let mut run = fresh_run(&cancel, dims);
            let mut reads = reads_of(&run, outcome.detections, 0, dims);
            let [(port, Some(hint))] = &reads[..] else {
                panic!("the port's read alone: {reads:?}");
            };
            assert!(
                hint.declarations && port.key.fnc1 == Fnc1::First,
                "{hint:?}"
            );
            let before = port.clone();
            reads.push((parse.clone(), None));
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
            Some(EngineKind::Rqrr),
            Rank {
                source: source::RQRR,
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
            Some(EngineKind::Rxing),
            Rank::default(),
        )
        .at(Some(at));
        let declarations = LocateHint {
            points: at,
            frame: crate::engine::locate::Frame::OuterCorners,
            inverted: false,
            ec: EcLevel::L,
            versions: 1..=40,
            modifier: Some(2),
            declarations: true,
        };
        let mut other = Read::new(
            Symbology::QrCode,
            key(b"xyz", eci_mark(4, 0)),
            Some(EngineKind::Rqrr),
            Rank {
                source: source::RQRR,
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
            modifier: Some(1),
            declarations: false,
            ..declarations
        };
        let plain = Read::new(
            Symbology::QrCode,
            key(b"abc", EciEvidence::NoEci),
            Some(EngineKind::Rxing),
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

    // ---- unparsed_qr ----

    #[test]
    fn an_unparsed_qr_read_is_an_engine_read_of_a_qr_code_no_parse_read() {
        // 715: what keeps an attempt's candidates re-derived
        let read = |symbology, engine, parsed| {
            let key = ContentKey {
                raw: b"abc".to_vec(),
                eci: EciEvidence::NoEci,
                fnc1: Fnc1::None,
            };
            let mut read = Read::new(symbology, key, engine, Rank::default());
            read.parsed = parsed;
            read
        };
        assert!(unparsed_qr(&read(
            Symbology::QrCode,
            Some(EngineKind::Rxing),
            false
        )));
        assert!(unparsed_qr(&read(
            Symbology::QrCode,
            Some(EngineKind::Rqrr),
            false
        )));
        assert!(
            !unparsed_qr(&read(Symbology::QrCode, Some(EngineKind::Rxing), true)),
            "parsed"
        );
        assert!(
            !unparsed_qr(&read(Symbology::QrCode, None, false)),
            "no engine"
        );
        assert!(
            !unparsed_qr(&read(
                Symbology::MicroQrCode,
                Some(EngineKind::Rxing),
                false
            )),
            "another symbology"
        );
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
    fn an_attempt_s_refusals_and_candidates_are_placed_in_original_space() {
        // 1099:17 · 1105:60 · 1110:21 · 1111:21: the ECI 26 GS1 symbol seen
        // by an inverting attempt at half the original size — rxing's port
        // read is unparsed, rqrr's grid a candidate. The attempt's own
        // unparsed QR read has the candidate re-derived (no read stands yet):
        // its parse lies at the grid's corners in original space, stamped
        // with the attempt's photometry, and lends them to the detection; a
        // refusal of the attempt is recorded at its place in original space
        let luma = eci26_gs1();
        let dims = (luma.width(), luma.height());
        let mut outcome = engine::decode_filtered(&luma, engine::FormatFilter::All);
        let [candidate] = &outcome.rescue[..] else {
            panic!("rqrr's grid: {:?}", outcome.rescue);
        };
        let grid = candidate.corners;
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
            rqrr: None,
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
        assert_eq!(detection.key.eci, eci_mark(26, 0), "the candidate's parse");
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
            rederived: None,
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
            rederived: None,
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
            rederived: None,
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
            rederived: None,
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
        run.store.collect(Read::new(
            Symbology::QrCode,
            key,
            Some(EngineKind::Rxing),
            rank,
        ));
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
                rqrr: None,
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
                Some(EngineKind::Rxing),
                rank(0),
            )
            .at(at),
        );
        walk2.store.collect(Read::new(
            Symbology::QrCode,
            plain,
            Some(EngineKind::Rxing),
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
                rqrr: None,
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
            Some(EngineKind::Rxing),
            rank(0),
        ));
        let mut located = Read::new(
            Symbology::QrCode,
            ContentKey {
                raw: b"abc".to_vec(),
                eci: eci_mark(26, 0),
                fnc1: Fnc1::None,
            },
            Some(EngineKind::Rqrr),
            rank(1),
        );
        located.parsed = true;
        walk2.store.collect(located);
        let second = walk2.finish_blank(Vec::new(), Instant::now()).unwrap();
        assert!(first.fold_fallback(second));
        assert_eq!(
            first.merged[0].engines,
            vec![EngineKind::Rxing, EngineKind::Rqrr]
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
                rqrr: None,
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
                    Some(EngineKind::Rxing),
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
        let added = added.expect("the code");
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
        let engine = Some(EngineKind::Rxing);
        let mut past = Read::new(Symbology::QrCode, key.clone(), engine, rank);
        past.margin = Margin::Known(-1);
        run.store.collect(past);
        run.rereads = 1;
        run.margin_rereads.push((Symbology::QrCode, key));
        assert!(run.published(&page).merged.is_empty(), "refused");
        let family = engine::FormatFilter::QrFamily;
        let added = run.small_copy(&page, family, &page, &mut Vec::new());
        let added = added.unwrap().expect("its own margin keeps the content");
        assert_eq!(added.merged.len(), 1);
        assert_eq!(added.merged[0].engines, [EngineKind::Rxing]);
        assert_eq!(added.contents[0].0.raw, text);
        // and the walk is as it was
        assert_eq!((run.rereads, run.margin_rereads.len()), (1, 1));
        assert!(run.published(&page).merged.is_empty());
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
            rederived: None,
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

        cancel.cancel();
        let mut run = fresh_run(&cancel, dims);
        let outcome = run.decode(&page, engine::FormatFilter::All);
        assert!(outcome.cut, "the pass went on once cancelled");
        run.collect_attempt(&page, outcome, false);
        let walked = run.finish_blank(Vec::new(), Instant::now());
        assert!(matches!(walked, Err(ScanError::Cancelled)), "{walked:?}");
    }

    #[test]
    fn the_end_of_walk_pass_runs_past_the_deadline_unflagged() {
        // rqrr's grid from one attempt, rxing's read from another: the pass
        // that brings them together has no budget and cuts nothing
        let cancel = CancelToken::new();
        let luma = eci26_gs1();
        let dims = (luma.width(), luma.height());
        let outcome = engine::decode_filtered(&luma, engine::FormatFilter::All);
        let mut run = late_run(&cancel, dims);
        run.collect_rescue(outcome.rescue, dims, false);
        for (read, _) in reads_of(&run, outcome.detections, 1, dims) {
            run.store.collect(read);
        }
        let walked = run.finish_blank(Vec::new(), Instant::now()).unwrap();
        assert_eq!(walked.merged.len(), 1);
        assert!(walked.merged[0].fnc1 && walked.merged[0].corners.is_some());
        assert_eq!(walked.trace.budget_exhausted, Some(false));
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

    /// A grid of `version` rqrr bounded at `bounds` on its unit pixel, not
    /// re-derived by the engine pass.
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
            rederived: None,
        }
    }

    /// A quadrilateral footprint rqrr's grid measured.
    fn rqrr_quad(corners: [Point; 4]) -> Footprint {
        Footprint {
            kind: Kind::Quad,
            points: corners.to_vec(),
            detector: Some(EngineKind::Rqrr),
        }
    }

    // ---- candidate_observation ----

    #[test]
    fn a_candidate_observes_the_outer_corners_of_its_version_s_grid() {
        // rqrr's bounds frame one module past an N-module symbol, N = 4 ·
        // version + 17; the observation keeps the symbol's own N modules.
        // Upright at four pixels a module from (40, 40), version 1 (21
        // modules, bounds to 128) ends at 124, version 7 (45, to 224) at 220
        let rank = Rank {
            attempt: 3,
            source: source::CANDIDATE,
            index: 1,
        };
        for (version, bounds_end, symbol_end) in [(1, 128.0, 124.0), (7, 224.0, 220.0)] {
            let candidate = grid_candidate(version, axis_box(40.0, bounds_end));
            let observation = candidate_observation(&candidate, rank, (400, 400), 300)
                .expect("a grid inside the image is observed");
            assert_eq!(
                observation,
                Observation {
                    footprint: rqrr_quad(axis_box(40.0, symbol_end)),
                    rank,
                    side: 300,
                },
                "version {version}"
            );
        }
    }

    // ---- Run::collect_attempt (candidate geometry) ----

    #[test]
    fn a_re_derived_grid_is_observed_off_rqrr_s_anchor_in_original_pixels() {
        // rqrr anchors a half-turned grid one pixel of its plane short of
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
        let mut candidate = grid_candidate(1, half_turned);
        candidate.rederived = Some(Rederived::Parsed {
            parsed: crate::rescue::bitstream::Parsed {
                bytes: b"abc".to_vec(),
                eci: Vec::new(),
                fnc1: Fnc1::None,
                structured_append: false,
                segments: Vec::new(),
                byte_segments: std::iter::once(0..3).collect(),
            },
            margin: 13,
        });
        let outcome = engine::EngineOutcome {
            detections: vec![RawDetection::qr(
                b"abc",
                EciEvidence::NoEci,
                Fnc1::None,
                EngineKind::Rxing,
            )],
            rescue: vec![candidate],
            ..engine::EngineOutcome::default()
        };
        let cancel = CancelToken::new();
        let mut run = fresh_run(&cancel, (200, 200));
        let plane = LumaImage::new(vec![255; 100 * 100], 100, 100);
        run.collect_attempt(&plane, outcome, false);
        let found = run.store.reconcile();
        let [detection] = &found[..] else {
            panic!("one detection: {found:?}");
        };
        let observed: Vec<(&Footprint, u32)> = detection
            .observations
            .iter()
            .map(|observation| (&observation.footprint, observation.side))
            .collect();
        let symbol = [
            Point { x: 124.0, y: 124.0 },
            Point { x: 40.0, y: 124.0 },
            Point { x: 40.0, y: 40.0 },
            Point { x: 124.0, y: 40.0 },
        ];
        assert_eq!(observed, [(&rqrr_quad(symbol), 100)]);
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
    use pretty_assertions::assert_eq;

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
            let line = ScanLine::through(a, b, bars(symbology).unwrap()).unwrap();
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
    fn only_upc_ean_reads_are_held_to_a_second_line_and_a_refused_read_is_still_counted() {
        let held = [
            (Symbology::UpcE, UPCE),
            (Symbology::Ean8, EAN8),
            (Symbology::Ean13, EAN13),
            (Symbology::UpcA, EAN13),
        ];
        for symbology in crate::report::Symbology::ALL {
            let own = held.iter().find(|(s, _)| *s == symbology).map(|(_, b)| *b);
            assert_eq!(bars(symbology), own, "{symbology:?}");
            assert_eq!(needs_second_line(symbology), own.is_some(), "{symbology:?}");
        }
        // the modules between the points of each symbology's reads
        assert_eq!((UPCE.span, EAN8.span, EAN13.span), (46.5, 64.0, 92.0));
        // a pass that delivered the single-row UPC-E and another read: the
        // first leaves the outcome and is counted, the second stays
        let flat = upce(140, 70..71);
        let mut outcome = engine::decode_filtered(&flat, engine::FormatFilter::All);
        assert_eq!(outcome.detections.len(), 1);
        let mut kept = outcome.detections[0].clone();
        kept.symbology = Symbology::Code128;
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
        assert_eq!(outcome.detections[0].symbology, Symbology::Code128);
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
        // the question is asked before each line, and again by the pass that
        // reads one: twice when the first band reads. When no line does, it
        // is asked before all four, and by the passes over the two that are
        // turned: the bands beside a row alone are blank, and none reads them
        let asked = std::cell::Cell::new(0u32);
        let ask = || {
            asked.set(asked.get() + 1);
            false
        };
        let tall = upce(140, 20..120);
        let reads = upce_reads(&tall);
        assert!(reads_on_a_second_line(&tall, &reads[0], &ask, &mut 0));
        assert_eq!(asked.replace(0), 2);
        let flat = upce(140, 70..71);
        let single = upce_reads(&flat);
        assert!(!reads_on_a_second_line(&flat, &single[0], &ask, &mut 0));
        assert_eq!(asked.replace(0), 4 + 2);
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
        // rqrr's frame, one module of 10 px past the last row and column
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
        assert_eq!(passes, [Whole(F::All), Whole(F::NonQr)]);
        assert_eq!(published, [(Symbology::QrCode, url.to_owned())]);
        assert_eq!(stages, ["pyramid", "direct"]);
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
        // the inverted plane alone: rqrr measures no grid there, and rxing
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
        // the plane read, then the plane inverted, where rqrr measures no
        // grid: only the region the walk admitted out of the first attempt
        // decides, grown by one module of the 41 rqrr measured — the pixel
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
        // a Micro QR M3, 15 modules of 6 px from x = 24 to 114: rqrr reads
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
    /// the modules along a side of each grid rqrr located there, as the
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
    fn a_grid_rqrr_locates_on_white_is_a_qr_code_known_in_the_attempt() {
        // a version 2 grid past its error correction: rqrr reads nothing and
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
    fn a_grid_rqrr_refuses_on_white_is_a_qr_code_known_in_the_attempt() {
        // a 111xxxxx designator rqrr decodes and the scanner refuses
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
