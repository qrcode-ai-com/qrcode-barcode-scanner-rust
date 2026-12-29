// Canonical TypeScript contract for the ScanReport wire format — the ONE
// source both npm packages ship (node re-exports it; the wasm patch script
// copies it into pkg/). The Rust side of this contract is pinned by the
// insta schema snapshots in crates/qrcode-ai-scanner/src/report.rs.

/** Stored-pixel image coordinates, y down: pixel (i, j) spans [i, i+1) × [j, j+1). */
export interface Point { x: number; y: number }
/**
 * Barcode symbology. The QR family (qr_code · micro_qr_code ·
 * rectangular_micro_qr_code) is the only one that can carry QrMeta
 * geometry, the UEC margin, the ISO 15415 card and the rescue stage.
 */
export type Symbology =
  | "qr_code" | "micro_qr_code" | "rectangular_micro_qr_code"
  | "data_matrix" | "aztec" | "pdf417" | "maxi_code"
  | "ean13" | "ean8" | "upc_a" | "upc_e"
  | "code128" | "code39" | "code93" | "codabar" | "itf"
  | "data_bar" | "data_bar_expanded" | "telepen" | "data_bar_limited";
/**
 * "rescue" = the S5 errors-and-erasures stage: a grid the engines detected
 * but could not decode, recovered by treating low-confidence (logo/texture)
 * codewords as half-price erasures (e + 2t ≤ d − p).
 */
/** `"rqrr"` is the name of `"qr_grid"` in reports of 0.15 and older: no newer report holds it. */
export type EngineKind = "rxing" | "qr_grid" | "rescue" | "rqrr";
/**
 * Error correction level a QR symbol states, from `l`, which repairs the least damage, through `m`
 * and `q`, to `h`, which repairs the most.
 */
export type EcLevel = "l" | "m" | "q" | "h";
/**
 * How content.text relates to content.raw (spec/01 § Content). utf8 · shift_jis · latin1 · gb18030 (latin1 = WHATWG
 * windows-1252, gb18030 = WHATWG gb18030): text is EXACTLY raw decoded with that decoder. eci: raw decoded under
 * content.eci. unknown: NOT a complete decoding (each U+FFFD = one unread byte or maximal ill-formed sequence; use raw).
 * "unknown" is the ONLY lossy value, now and later: any other value, even one newer than these types, is a complete
 * decoding the scanner checked (the declared interpretation only when content.eci lists it). Test === "unknown".
 */
export type Charset = "utf8" | "shift_jis" | "latin1" | "gb18030" | "eci" | "unknown";
/** FNC1 position: first = GS1 mode; second = AIM application mode (raw starts with the application indicator). */
export type Fnc1Position = "first" | "second";
/**
 * Band of `score.value`: `excellent` from 80, `good` 70 to 79, `acceptable` 60 to 69, `fair` 40 to
 * 59, `poor` under 40.
 */
export type Grade = "excellent" | "good" | "acceptable" | "fair" | "poor";
/**
 * Band of the correction margin `score.uec.margin`: `a` from 0.62, `b` from 0.50, `c` from 0.37,
 * `d` from 0.25, `f` under 0.25.
 */
export type UecGrade = "a" | "b" | "c" | "d" | "f";
/**
 * A way the score degrades the image before it reads the code again. Its weight in the score, out
 * of 100: `resolution` 22, `blur` 18, `contrast` 15, `perspective` 20, `rotation` 10, `lighting`
 * 15.
 */
export type StressAxis = "resolution" | "blur" | "contrast" | "perspective" | "rotation" | "lighting";

/** One GS1 `(AI, value)` element string. */
export interface Gs1Element { ai: string; value: string }

/**
 * Where a Restricted Circulation Number is valid (GenSpecs 1.2.2.2.1):
 * `region`, one geographic region under rules its GS1 Member Organisation
 * sets (GS1 Prefixes 02 and 20 to 29); `company`, one company for its own
 * use (GS1 Prefixes 04 and 0000000, GS1-8 Prefixes 000 to 099 and 200 to
 * 299, and the UPC-E numbers GenSpecs 2.1.11.3 keeps for it).
 */
export type RestrictedCirculation = "region" | "company";

/**
 * What the content is for. Test `kind`, then read the fields of that kind. Text fields are not
 * percent-decoded, except the GS1 values of a Digital Link. A later version can add a kind: treat
 * one you do not know as `text`.
 *
 * ```ts
 * const { payload, content } = report.detections[0];
 * const label = payload.kind === "wifi" ? payload.ssid : content.text;
 * ```
 */
export type Payload =
  /** An `http` or `https` address, as written. The scanner never opens it. */
  | { kind: "url"; url: string }
  /**
   * `security` is the word the code holds, such as `WPA`, or `nopass` when it holds none.
   * `password` is null when the code holds none.
   */
  | { kind: "wifi"; ssid: string; security: string; password: string | null; hidden: boolean }
  /** `subject` and `body` are null when the code holds none. */
  | { kind: "email"; to: string; subject: string | null; body: string | null }
  /** `body` is null when the code holds none. */
  | { kind: "sms"; number: string; body: string | null }
  | { kind: "tel"; number: string }
  /** Decimal degrees: `lat` from -90 to 90, `lon` from -180 to 180. */
  | { kind: "geo"; lat: number; lon: number }
  /**
   * GS1 element string: an FNC1-in-first-position symbol (QR ]Q3/]Q4,
   * Data Matrix, GS1-128, or a symbology that is no GS1 carrier, such as
   * Aztec ]z1) or a GS1 linear carrier (EAN/UPC, DataBar, DataBar Expanded,
   * ITF-14). `conformant` = no issue: validator-clean against the GS1
   * Barcode Syntax Dictionary; every issue string names its violated
   * criterion. `requisites`: the requirements of the trade item that this
   * symbol does not meet (GenSpecs 4.13.2), which another symbol on the
   * same item may carry; they do not affect `conformant`. Absent when empty.
   * `digital_link`: the GS1 Digital Link URI of the element string on
   * https://id.gs1.org (DL URI Syntax 1.7.0 §4.12), absent when the element
   * string has an issue, no primary key, an AI a Digital Link does not
   * carry as a data attribute, a key without the qualifier its path
   * requires (a payment slip, 415, without its reference, 8020), or a key
   * of four digits and nothing after them (§6.1.1), and for a Restricted
   * Circulation Number.
   * `restricted_circulation`: an EAN-13, EAN-8, UPC-A or UPC-E symbol whose
   * digits are a Restricted Circulation Number, not a GTIN (GenSpecs
   * 1.2.2.2.1): the scope it is valid in. Only these four symbols may carry
   * one, so it is no issue there; under an AI (any other GS1 carrier, a
   * Digital Link URI) it is an issue. A UPC-E also carries numbers for one
   * company's own use that are a GTIN in a UPC-A (2.1.11.3, 7.10). `gtin`
   * keeps the digits zero-filled to 14. Absent otherwise.
   */
  | { kind: "gs1"; elements: Gs1Element[]; gtin: string | null; restricted_circulation?: RestrictedCirculation; conformant: boolean; issues: string[]; requisites?: string[]; digital_link?: string }
  /**
   * GS1 Digital Link URI (DL URI Syntax 1.7.0) on any host and under any
   * path prefix: the rightmost primary key with a valid value roots its
   * path. Still an openable URL. Element values are percent-decoded.
   * `element_string`: what a reader transmits for the URI (a GS, 0x1D,
   * after a variable-length value that another follows); `canonical`: the
   * URI on https://id.gs1.org with the data attributes in the lexical order
   * of their AIs. Both absent when the URI's GS1 data has an issue, and
   * for a compressed URI.
   * `ignored`: the query parameters that are no AI, as written (every
   * parameter of a compressed URI), absent when empty. `compressed`: the
   * final path segment is an EPC binary string (SGTIN-96) the scanner
   * decompressed offline to `elements`, an issue of the URI's form, so the
   * URI is not conformant; the compressed form carries no check digit, so
   * the keys are unverified and nothing is derived from them: `gtin` is
   * null, `requisites`, `element_string` and `canonical` are absent;
   * absent when false.
   */
  | { kind: "gs1_digital_link"; url: string; elements: Gs1Element[]; gtin: string | null; conformant: boolean; issues: string[]; requisites?: string[]; element_string?: string; canonical?: string; ignored?: string[]; compressed?: true }
  /** A contact in the MeCard format. A field that is missing or empty is null. */
  | { kind: "me_card"; name: string | null; tel: string | null; email: string | null; url: string | null }
  /**
   * `scheme` is `bitcoin` or `ethereum`. `amount` is the payment amount as written, null when the
   * code states none.
   */
  | { kind: "crypto"; scheme: string; address: string; amount: string | null }
  /** `raw` is the whole contact card, not parsed. */
  | { kind: "v_card"; raw: string }
  /** `raw` is the whole calendar entry, not parsed. */
  | { kind: "v_event"; raw: string }
  /** Everything else: read `content.text`. */
  | { kind: "text" };

/** One ECI designator observed in the symbol data (ISO/IEC 18004 §7.4.2). */
export interface EciSegment {
  /** ECI assignment number as encoded, 0–999999. */
  designator: number;
  /** Byte offset into raw where it takes effect (until the next entry's start, or the end). */
  start: number;
}

/** One exact reading of a symbol's data. Compare by identity (symbology, raw, fnc1, compatible eci), never text. */
export interface DecodedContent {
  /** raw decoded as charset states; empty if and only if raw is empty. */
  text: string;
  /**
   * Payload bytes, base64. QR family: the original bytes; other symbologies: the bytes of the engine's reading
   * (under an ECI it can omit a segment the engine could not decode).
   */
  raw: string;
  charset: Charset;
  /** ECI designators in symbol order. ABSENT: none observed; []: ECI use signalled but not located. */
  eci?: EciSegment[];
  /** FNC1 position; absent when none was observed or the symbology does not report it. */
  fnc1?: Fnc1Position;
  /**
   * ISO/IEC 15424 symbology identifier of the symbol as read, `]Q3` for a GS1 QR Code: the symbology and the options
   * of its transmission, which carries no ECI escape, so never an ECI modifier. raw keeps the decoding engine's form
   * for DataBar, DataBar Expanded, UPC-A, UPC-E and Codabar (spec/01). Not part of the content identity; absent when
   * unknown.
   */
  symbology_identifier?: string;
}

/**
 * version · mask · modules are measured, never guessed: by the geometry engine or, from score_contract 6, by the
 * scanner's own sampling of the primary QR Code detection where it lies in the image, when that sampling verifies
 * (spec/04-score.md § The correction margin). That detection can state them beside null corners.
 */
export interface QrMeta {
  /** 1 to 40, null when not measured. */
  version: number | null;
  /** Level the symbol states. It can be known while the other three are null. */
  ec_level: EcLevel | null;
  /** 0 to 7, null when not measured. */
  mask: number | null;
  /** Modules on one side: `version * 4 + 17`, null when not measured. */
  modules: number | null;
  /**
   * Symbol is photometrically inverted (light-on-dark), measured from the
   * geometry source's decode path; null when no geometry was measured.
   */
  inverted: boolean | null;
}

/**
 * One distinct content of the image, with what was measured of it. Two printed copies of one
 * content are one detection with two `occurrences`. The first detection of a report is the one the
 * score judges: the QR family first, then the earliest read.
 */
export interface Detection {
  /** The symbology this detection was read as. */
  symbology: Symbology;
  /** One reading of the symbol's data; detections are the distinct contents the scanner can tell apart. */
  content: DecodedContent;
  /** What the content is for: a link, a contact, a GS1 element string, or plain text. */
  payload: Payload;
  /**
   * Clockwise from the top left of the symbol, in stored pixels (EXIF orientation is not applied).
   * null for a QR Code whose grid no reader measured, and for every other symbology: `occurrences`
   * says where those were seen.
   */
  corners: [Point, Point, Point, Point] | null;
  /** Facts of a QR symbol. Every field is null outside the QR family. */
  meta: QrMeta;
  /**
   * The readers that agree on this content, at least one. With `rescue` alone, both decoders failed
   * and error correction rebuilt the data: check it before you use it.
   */
  engines: EngineKind[];
  /**
   * Where each physical copy of this content was measured (spec/01 § Occurrences): 1 to 16, earliest observed
   * first. Two printed copies of one content are ONE detection with two occurrences. Pipeline 5 always writes it;
   * absent on older reports. Independent of corners (qr_grid's grid frame, the score's sampling input).
   */
  occurrences?: Occurrence[];
}

/**
 * quad: four outer corners — finite, strictly convex, clockwise in image space (y down), inside the image within
 * max(2 px, 2% of its longer side); for the QR family the first corner is the symbol's origin (its top-left
 * finder's outer corner) in every rotation, mirrored or not. segment: two points along the scan line, x-then-y
 * ordered — neither the symbol's extent nor its height. partial: points forming no validated quad or segment.
 * unavailable: nothing measured. Parse leniently: later versions may add kinds.
 */
export type GeometryKind = "quad" | "segment" | "partial" | "unavailable";

/**
 * What was measured of one symbol, never completed, extended or reconstructed. The quad of a QR Code is the one its
 * reader measured, laid on the picture where the picture shows its outline.
 */
export interface OccurrenceGeometry {
  kind: GeometryKind;
  /** quad 4 · segment 2 · partial 1–8 · unavailable none. */
  points: Point[];
  /** The decoder that measured the points (never "rescue": a rescued grid is qr_grid's). null exactly when unavailable. */
  reader: EngineKind | null;
}

/** One physical copy of a detection's content. */
export interface Occurrence {
  geometry: OccurrenceGeometry;
  /**
   * The red light its dark part sends back over the red light its light part does: 0 for black on white, near 1 when
   * the two hold the same red, over 1 when the dark part holds more. An estimate from the red channel of this picture,
   * in linear light and to a thousandth, not a measure of ink. Absent when the picture has no colour or a transparent
   * background, when kind is neither quad nor segment, and when the pixels cannot be parted or hold no red to compare.
   */
  red_ratio?: number;
  /**
   * What the pixels of the picture say of this copy of a QR Code. Absent for another symbology, a geometry that is no
   * quad, a transparent picture, an outline on which the symbol's function patterns are not found, and older reports.
   */
  surface?: OccurrenceSurface;
}

/** What the picture shows of one copy of a QR Code: a description, with no grade and no limit. */
export interface OccurrenceSurface {
  /** The symbol is light on a dark ground. */
  light_on_dark: boolean;
  /**
   * The median reflectance of the darker of its two tones, 0 to 1: the linear light of the picture's grey, not what a
   * verifier measures of a print.
   */
  dark_reflectance: number;
  /** The median reflectance of the lighter of its two tones, the same way. */
  light_reflectance: number;
  /**
   * The space beside each side of the symbol: side i runs from geometry.points[i] to the next point, so the first is
   * the top of an upright symbol and the others follow clockwise.
   */
  quiet_zone: [QuietSide, QuietSide, QuietSide, QuietSide];
}

/** The space beside one side of a QR Code, in modules of the symbol, 0 to 4. */
export interface QuietSide {
  /**
   * How far out it keeps the tone of the symbol's ground: equal to seen when
   * nothing else stands there. ABSENT when what stands there has neither of
   * the symbol's two tones: a pale print or a shadow, not told apart.
   */
  clear?: number;
  /** How far out it lies in the picture. Under 4, the picture ends before the quiet zone: what follows is unknown. */
  seen: number;
}

/** How far one stress axis goes before the code stops reading. */
export interface AxisScore {
  axis: StressAxis;
  /**
   * Steps the code survived. An axis stops at its first failure, except `lighting`, whose defects
   * have no order.
   */
  passed: number;
  /** Steps planned: 5 in the `full` profile, 2 in `fast`. */
  total: number;
  /** Wire label of the first failed cell ("blur 2.5", "glare", "128px"…) — null when every cell passed. */
  failed_at: string | null;
  /**
   * The knee bisected once (Full depth, ordered ramps): the tightest
   * TESTED failing intensity ("blur 2.25"…). ABSENT when no refinement
   * ran — a budget cut included (the score stands; trace.budget_exhausted
   * is then true). Informational — the composite never reads it.
   */
  refined_failed_at?: string;
}
/**
 * The two parts of a QR symbol that a design breaks most often. Each caps the score when it fails.
 */
export interface StructuralReport {
  /**
   * Integrity of the finder pattern at the top left, top right and bottom left, from 0 to 1. Under
   * 0.5, the score is at most 40.
   */
  finder_integrity: [number, number, number];
  /**
   * true when the border of 2 modules around the symbol is clear. When false, the score is at most
   * 60.
   */
  quiet_zone_ok: boolean;
}
/**
 * Synthetic ISO 15415 unused-error-correction margin (1 − 2t/d, worst RS
 * block), measured on the stream of the orientation the decode verified,
 * only when every block error-corrects errors-only under the detection's
 * version, EC level and mask (an S5 rescue stream keeps its own count).
 * From score_contract 6 a QR Code is also sampled by the scanner where it
 * lies in the image, and the widest margin a verified sampling reads is the
 * one published (spec/04-score.md § The correction margin).
 * ISO measures against d − p: the Annex B reserve p of v1, v2-L and v3-L is
 * not subtracted, so there a block with errors reads above ISO's margin
 * (spec/04-score.md § Synthetic UEC).
 */
export interface UecReport {
  /**
   * Share of the correction still unused in the worst block, from 0 (none left) to 1. At 0 the
   * report carries the warning `low_correction_margin`.
   */
  margin: number;
  grade: UecGrade;
  /**
   * Errors the worst RS block corrected — or, for a detection whose engines
   * include "rescue", the errors-only count of its stream: a distrust
   * marker (typically margin 0), not errors corrected.
   */
  worst_block_errors: number;
  /** Correction codewords of that block. It repairs half as many errors. */
  worst_block_capacity: number;
}

/** ISO 15415 letter grade (4=A … 0=F). */
export type IsoGrade = "a" | "b" | "c" | "d" | "f";
/** One measured ISO 15415 parameter: raw value + grade band. */
export interface IsoParameter { value: number; grade: IsoGrade }

/**
 * ISO/IEC 15415-INFORMED grade card — the software-measurable subset.
 * Standards-based diagnostics, NOT a certified verifier grade (that
 * requires calibrated optics + ISO 15426-2 hardware conformance).
 * Grid Nonuniformity and Reflectance Margin are deliberately absent.
 */
export interface Iso15415Report {
  /** (R_high − R_low)/255 over module means. A ≥0.70 · B ≥0.55 · C ≥0.40 · D ≥0.20. */
  symbol_contrast: IsoParameter;
  /** Robust min of per-module 2·|R−GT|/SC. A ≥0.50 · B ≥0.40 · C ≥0.30 · D ≥0.20. */
  modulation: IsoParameter;
  /** |X̄−Ȳ|/mean of axis pitches. A ≤0.06 · B ≤0.08 · C ≤0.10 · D ≤0.12. */
  axial_nonuniformity: IsoParameter;
  /** Worst finder integrity; quiet-zone violation caps at D. */
  fixed_pattern_damage: IsoParameter;
  /**
   * Synthetic UEC margin in ISO bands — null without a measured margin, or
   * withheld when the uec check is skipped (its grade still counts in overall).
   */
  unused_error_correction: IsoParameter | null;
  /** The ISO rule: lowest MEASURED parameter — a withheld one counts too, so a skip never moves it. */
  overall: IsoGrade;
}

/** A complete judgment: its calibration and every planned stress cell ran, so no budget moves it. */
export interface Score {
  /** Composite 0-100: weighted survival, then the structural caps and the UEC margin cap. */
  value: number;
  grade: Grade;
  /**
   * Σ contract weights of the axes that RAN (100 = the full six-axis
   * contract · 70 with perspective+rotation skipped). The honesty
   * integer: two 85s with different weights_run are different promises.
   * Only skipped axes lower it, never the budget. Absent on pre-0.9 reports.
   */
  weights_run: number;
  axes: AxisScore[];
  structural: StructuralReport | null;
  /**
   * Synthetic ISO 15415 unused-error-correction margin — null when no stream
   * error-corrects errors-only, or when the uec check is skipped (the
   * measured margin still caps value).
   */
  uec: UecReport | null;
  /** ISO 15415-informed grade card — null when no geometry was measured. */
  iso15415: Iso15415Report | null;
}

/**
 * One change that makes a code you produce easier to read. Test `hint`, then read its fields. A
 * later version can add a hint: ignore one you do not know.
 */
export type Hint =
  /**
   * Make the code again at a higher level than `current`: the correction margin grades `d` or `f`,
   * on squares large enough and tones far enough apart that neither explains it.
   */
  | { hint: "raise_error_correction"; current: EcLevel }
  /**
   * Darken the modules or lighten the background: fewer than 80 grey levels lie between the two
   * tones of the code.
   */
  | { hint: "increase_contrast" }
  /**
   * Render larger, or put less data in the code: its squares, or its narrowest bars, are under
   * 2.75 pixels of the picture.
   */
  | { hint: "enlarge_modules" }
  /**
   * Clear the artwork off a finder pattern: `corner` is 0 for the top left, 1 for the top right, 2
   * for the bottom left.
   */
  | { hint: "fix_finder_pattern"; corner: number }
  /**
   * Leave a clear margin around the symbol: its border of 2 modules is not clean, and the light of
   * the picture does not explain it.
   */
  | { hint: "restore_quiet_zone" }
  /**
   * Make what covers the code smaller, lighter or simpler, a logo, an image or a pattern: it
   * leaves a correction margin graded `d` or `f`, or it marks 30 % of the squares or more.
   */
  | { hint: "reduce_art_texture" }
  /**
   * The published UEC margin is 0: the worst RS block's errors spent all its
   * parity — the classic miscorrection signature — or, with "rescue" among
   * the engines, its errors-only count reached it (a distrust marker, not
   * errors corrected). Treat the decoded content as unverified. Never raised
   * by an errors-only decode at the acceptance limit of v1, v2-L or v3-L
   * (spec/04-score.md § Synthetic UEC).
   */
  | { hint: "low_correction_margin"; errors: number; capacity: number }
  /**
   * The transparent design only survives on part of the background range
   * (`alpha.envelope` narrower than "any"): pin a background layer in the
   * artwork, or constrain placement to `alpha.envelope.safe_luma`.
   */
  | { hint: "alpha_background_dependent"; placement: AlphaPlacement }
  /**
   * The canonical remedy: add an opaque plate (rounded rectangle +
   * quiet-zone margin) behind the symbol — robust everywhere, transparent
   * look preserved around it. Fires alongside alpha_background_dependent,
   * with a color the design was read over.
   */
  | { hint: "add_background_plate"; color: "white" | "black" };

/** The requested alpha-background handling (config echo). */
export type AlphaMode = "auto" | "white" | "black" | "custom";
/** Placement verdict spelled by the envelope's decoded bands. */
export type AlphaPlacement = "any" | "light_only" | "dark_only" | "mixed" | "none";

/** One neutral-background decode probe of the placement envelope. */
export interface AlphaProbe {
  /** Neutral background luma composited under the content (0-255). */
  background_luma: number;
  /** One of the composite's reads denotes the same content as the primary. */
  decoded: boolean;
}

/** One HOST-requested palette probe (`alphaPalette` option). */
export interface AlphaPaletteProbe {
  /** The requested color — "white" · "black" · "#rrggbb". */
  background: string;
  /** Its BT.601 luma (the sweep is luma-space by construction). */
  background_luma: number;
  /** One of the composite's reads denotes the same content as the primary. */
  decoded: boolean;
}

/**
 * The placement envelope — "over which backgrounds does this transparent
 * design keep decoding". Probes are quick decodes in the primary symbol's
 * own decode class; every reported endpoint is a TESTED background, never
 * interpolation.
 */
export interface AlphaEnvelope {
  /** Probes ordered by background luma (5 fixed rungs + bisection refinements). */
  probes: AlphaProbe[];
  /** Contiguous decoded bands [lo, hi]. */
  safe_luma: [number, number][];
  placement: AlphaPlacement;
  /** HOST palette verdicts, request order — [] when none requested. */
  palette: AlphaPaletteProbe[];
}

/**
 * How transparency was handled. Present ONLY when the input carried
 * transparent pixels AND `alphaBackground` was not "none" — opaque inputs
 * keep their exact pre-0.9 report bytes.
 */
export interface AlphaReport {
  /** Fraction of pixels with alpha < 255, rounded to 3 decimals. */
  coverage: number;
  /** Alpha-weighted mean BT.601 luma of the visible content. */
  content_luma: number;
  mode: AlphaMode;
  /** Background the verdict was measured over — "white" · "black" · "#rrggbb". */
  background: string;
  /** The declared flatten found nothing; the opposite background rescued the scan (auto only). */
  fallback_used: boolean;
  /** Full profile only; null when skipped, budget-exhausted, nothing decoded, or after a contained fault of the score computation. */
  envelope: AlphaEnvelope | null;
}

/**
 * A GS1 retail scanning mode (spec/02 § Retail transmit mode): "mode1" sends
 * each item's GTIN, "mode2" its richest GS1 data, "mode3" every symbol of the
 * item under its label identification; "off" (the default) adds no `retail`
 * key to the report.
 */
export type RetailMode = "off" | "mode1" | "mode2" | "mode3";
/**
 * How a pack's `data` is written: plain digits, or a GS1 element string (each
 * AI then its value, and a GS, U+001D, after a value of no predefined length
 * that another element follows).
 */
export type TransmitSyntax = "plain" | "element_string";

/** One item of the image: the GS1 symbols without a data issue that carry one GTIN (spec/01 § Retail). */
export interface RetailPack {
  /** The GTIN-14 every member carries. */
  gtin: string;
  /** The GTIN at the length of the first EAN/UPC member (13, 12 or 8 digits). ABSENT: no EAN/UPC member. */
  gtin_native?: string;
  /** Indexes in `detections` of the symbols that carry the GTIN, ascending. */
  members: number[];
  /** The member whose data is transmitted; in "mode3", the one set of data the host keeps. */
  source: number;
  syntax: TransmitSyntax;
  /** What the host receives for the item, without symbology identifier. */
  data: string;
  /**
   * "mode3" only: the item's 8-digit label identification, its 1-based rank in
   * the block zero-filled ("00000001"); a rank within one report, not an
   * identifier across images. ABSENT in "mode1" and "mode2".
   */
  label?: string;
  /** "mode3" only: what is transmitted of each member, in member order, each after `label`. ABSENT otherwise. */
  transmissions?: RetailTransmission[];
  /** Each AI other than (01) that two members state with different values. ABSENT when there is none. */
  conflicts?: string[];
}

/** One symbol a scanner in "mode3" transmits, after its item's label identification. */
export interface RetailTransmission {
  /** The member transmitted, by index in `detections`. */
  source: number;
  syntax: TransmitSyntax;
  /** What the host receives for the symbol, as "mode2" writes a source. */
  data: string;
}

/**
 * An EAN/UPC symbol whose digits are a Restricted Circulation Number, set aside
 * from the packs: an RCN is no GTIN (GS1 General Specifications 1.2.2.2.1).
 */
export interface RetailRestricted {
  /** The symbol, by index in `detections`. */
  source: number;
  /** The scope the number is valid in. */
  scope: RestrictedCirculation;
  /** The digits the host receives, at the length of the symbol (13, 12 or 8). */
  data: string;
  /** "mode3" only: its label identification, after the packs'. ABSENT otherwise. */
  label?: string;
}

/**
 * What a point-of-sale scanner in a GS1 retail mode transmits for the image:
 * its GS1 symbols without an issue of their data, one pack per GTIN-14.
 * Present ONLY when the scan's retail mode is not "off".
 */
export interface RetailReport {
  mode: Exclude<RetailMode, "off">;
  /** More than one GTIN in the image: several items, or one whose symbols disagree. An RCN never counts. */
  gtin_conflict: boolean;
  /** One pack per GTIN-14, in the order of their first member. */
  packs: RetailPack[];
  /** The EAN/UPC symbols of a Restricted Circulation Number, in detection order. ABSENT when there is none. */
  restricted_circulation?: RetailRestricted[];
}

/**
 * One stage of the scan. Most scans stop after the first stage that finds a code, so the later ones
 * can be missing.
 */
export interface StageTrace {
  /** `pyramid`, `direct`, `enhance`, `deep` or `rescue`. */
  stage: string;
  /** Attempts made in this stage. */
  transforms_tried: number;
  /** Wall-clock milliseconds, different on each run. */
  ms: number;
  /**
   * Raw reads, before the scanner merges, checks or refuses them. To know what was found, read
   * `detections`.
   */
  detections_found: number;
}
/** What the scan did and whether it finished. Read it when a scan finds nothing. */
export interface PipelineTrace {
  /** Stages that ran, in order. */
  stages: StageTrace[];
  /**
   * Crashes of a decoding engine that the scanner caught. The scan went on without that attempt.
   */
  engine_panics: number;
  /** Wall-clock milliseconds of the ladder walk(s) and of the looks at images that a scan may take last. */
  total_ms: number;
  /** true: the budget cut planned work (partial). false: final. Absent before score_contract 5 (unknown); test === false. */
  budget_exhausted?: boolean;
  /**
   * The capacities the scan reached. `occurrences` alone can also be true for want of time: a QR Code shows that was
   * not read. Absent before pipeline 5 (unknown, never false).
   */
  saturation?: Saturation;
  /**
   * The symbologies the scan was restricted to (the `formats` option), each once, in Symbology order. ABSENT: no
   * restriction — every symbology the build reads was looked for (also any report older than this field).
   */
  formats?: Symbology[];
}

/** A true flag: what that capacity left out is unknown, not absent (spec/01 § PipelineTrace). */
export interface Saturation {
  /** Distinct reads past a walk's 64 were counted, not reconciled, or the refusal records failed closed. */
  reads: boolean;
  /** Contents past the 16 published detections were left out. */
  detections: boolean;
  /** Some detection's occurrences are incomplete: copies past a capacity, copies kept together unproven, or a QR Code that shows beside those read and is not one of them. */
  occurrences: boolean;
}
/** Which scanner and which contracts wrote a report. Store it beside a report you keep. */
export interface Versions {
  /** Release of the scanner, such as `1.2.3`. */
  scanner: string;
  /** Rises when the way codes are read changes meaning. */
  pipeline: number;
  /** Rises when the score changes meaning. */
  score_contract: number;
}

/**
 * The readers compiled into a build (spec/01 § Capabilities) — what a
 * `capabilities()` call returns, never part of a report. Says which readers
 * are included, not that an image will decode.
 */
export interface Capabilities {
  /** The markers every report of this build carries. */
  versions: Versions;
  /** Decode engines compiled in, in this order: rxing; qr_grid and its rescue stage. */
  engines: EngineKind[];
  /** Every symbology a compiled reader can return, in Symbology order. */
  symbologies: Symbology[];
}

/**
 * The result of one scan, the same JSON shape in every package. An image without a code gives an
 * empty `detections`, not an error. A later version can add fields: ignore the ones you do not
 * know.
 *
 * ```ts
 * for (const { symbology, content } of report.detections) {
 *   console.log(symbology, content.text);
 * }
 * ```
 */
export interface ScanReport {
  /** Empty = no QR found (a valid outcome, not an error) — final only when trace.budget_exhausted === false. */
  detections: Detection[];
  /**
   * Judgment of detections[0]. null when no judgment was published: no detection; a configuration that computes
   * no score (frame, every axis skipped); a judgment the budget interrupted (trace.budget_exhausted === true: retry
   * with a larger or no budget); a contained fault (native; wasm throws). Never partial; never read null as 0.
   */
  score: Score | null;
  /** What to change in a code you produce, in a stable order. Can be empty. */
  hints: Hint[];
  /** ABSENT (not null) for opaque inputs and under alphaBackground "none". */
  alpha?: AlphaReport;
  /** ABSENT (not null) while the scan's retail mode is "off". */
  retail?: RetailReport;
  trace: PipelineTrace;
  versions: Versions;
}
