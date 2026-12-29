"""Type stubs for qrcode-barcode-scanner (PyO3 native bindings).

Read QR codes and barcodes from images, and score how well a QR design scans. Every call returns the same versioned ScanReport (the cross-surface
contract — full schema: spec/scan-report.schema.json).
"""
from typing import Any, TypedDict

# A stub is read by type checkers, never imported: NotRequired (typing 3.11+)
# comes from typing_extensions so that Python 3.10 targets read it too.
from typing_extensions import NotRequired

__version__: str

class ScanReport(TypedDict):
    """The versioned scan result. Full contract: spec/scan-report.schema.json."""

    detections: list[dict[str, Any]]
    """Empty = no QR found — final only when ``trace["budget_exhausted"]`` is
    ``False``. Each detection's ``content``: ``raw`` (the payload bytes,
    base64), ``text`` and ``charset`` — ``"utf8"`` | ``"shift_jis"`` |
    ``"latin1"`` | ``"gb18030"`` | ``"eci"`` | ``"unknown"``. ``"unknown"``, the
    only lossy value, means there is no verified reading: use ``raw``; treat
    any other value, one you do not know included, as a complete reading of
    ``raw``. The optional ``eci`` key lists the ECI designators
    (``[{"designator": int, "start": int}]``; ``[]`` when signalled but not
    located) and ``fnc1`` is ``"first"`` or ``"second"`` when present.
    ``symbology_identifier``, when known, is the ISO/IEC 15424 identifier of
    the symbol as read (``"]Q3"`` for a GS1 QR Code). Outside the QR family
    ``raw`` is the decoding engine's reading, which under an ECI can omit a
    segment the engine could not read. Two detections denote the same
    content by ``symbology``, ``raw``, ``fnc1`` and ``eci``, never by
    ``text`` or the identifier (spec/01 § Content). ``occurrences`` (pipeline 5) lists where
    each physical copy of that content was measured, earliest first, as
    ``{"geometry": {"kind", "points", "reader"}}``: ``kind`` is ``"quad"``,
    ``"segment"``, ``"partial"`` or ``"unavailable"`` (no point, ``reader``
    ``None``). Never read a segment as the symbol's extent or height. The
    optional ``red_ratio`` key of an occurrence is the red light its dark
    part sends back over the red light its light part does (``0.0`` for
    black on white), estimated from the picture and not a measure of ink;
    absent when it was not measured. A ``"quad"`` of a QR Code can also have
    a ``surface``, what the picture shows there: ``{"light_on_dark": bool,
    "dark_reflectance": float, "light_reflectance": float, "quiet_zone":
    [{"clear", "seen"}] * 4}``, the last in modules, side by side from the
    top of an upright symbol, without ``"clear"`` where a pale print or a
    shadow stands (spec/01 § Occurrences)."""
    score: dict[str, Any] | None
    """The judgment of ``detections[0]``. ``None`` when no judgment was
    published: no detection · a configuration that computes no score
    (``profile="frame"``, every stress axis skipped) · a judgment the wall-clock
    budget interrupted (``trace["budget_exhausted"]`` is ``True``: not judged —
    retry with a larger budget or ``budget_ms=0``) · a contained internal fault.
    Never partial; never read ``None`` as ``0``."""
    hints: list[Any]
    alpha: NotRequired[dict[str, Any]]
    """Alpha-transparency handling — the key is ABSENT for opaque inputs and
    under ``alpha_background="none"`` (spec/01 § alpha)."""
    retail: NotRequired[dict[str, Any]]
    """What a point-of-sale scanner in a GS1 retail mode transmits for each
    item of the image — the key is ABSENT unless the scan's retail mode is
    ``"mode1"``, ``"mode2"`` or ``"mode3"`` (spec/01 § Retail): ``mode``,
    ``gtin_conflict`` and ``packs``, one per GTIN-14, whose ``members`` and
    ``source`` index ``detections`` (in mode 3 each with its ``label`` and
    ``transmissions``), and ``restricted_circulation``, the EAN/UPC symbols
    of a Restricted Circulation Number set aside (absent when none)."""
    trace: dict[str, Any]
    """Why the scan succeeded or came back empty. ``trace["budget_exhausted"]``:
    ``True`` when the budget prevented planned work (the report is partial),
    ``False`` when every planned unit ran (final, equal to the unbounded
    report); absent on reports older than score_contract 5 (unknown, never
    ``False``). ``trace["saturation"]`` (pipeline 5): ``reads``,
    ``detections`` and ``occurrences`` booleans, ``True`` when that capacity
    was reached and something past it is unknown. ``occurrences`` is also
    ``True`` when a QR Code shows beside those read and is not one of them,
    if only because the time ended before it was read."""
    versions: dict[str, Any]

class Capabilities(TypedDict):
    """The readers compiled into this extension (spec/01-report.md
    § Capabilities). Says which readers are included, not that an image will
    decode."""

    versions: dict[str, Any]
    """The markers every report of this build carries: ``scanner``,
    ``pipeline`` and ``score_contract``."""
    engines: list[str]
    """Decode engines compiled in, in this order: ``"rxing"``; ``"qr_grid"`` and
    its ``"rescue"`` stage."""
    symbologies: list[str]
    """Every symbology a compiled reader can return, in the schema's
    ``Symbology`` order."""

def capabilities() -> Capabilities:
    """The readers compiled into this extension: its report ``versions``,
    decode ``engines`` and the ``symbologies`` they can return."""
    ...

def scan(
    image: bytes,
    profile: str = "full",
    max_dimension: int | None = None,
    max_pixels: int | None = None,
    budget_ms: int | None = None,
    score_skip_axes: list[str] | None = None,
    score_skip_checks: list[str] | None = None,
    alpha_background: str | None = None,
    alpha_palette: list[str] | None = None,
    score_preset: str | None = None,
    formats: list[str] | None = None,
    retail: str | None = None,
) -> ScanReport:
    """Decode + score an encoded image (PNG, JPEG, WebP, GIF).

    profile: ``"full"`` (quality gate) | ``"fast"`` (upload) | ``"frame"`` (no scoring).
    max_dimension / max_pixels: optional input-size caps (defaults 10000 px / 64M px) —
    raise for huge images, lower to harden a server against adversarial input. A zero
    cap raises ``ValueError`` ending ``[QRS-006]`` before the image is read.
    budget_ms: overrides the profile's wall-clock budget; ``0`` = unbounded (NOT a
    zero-millisecond budget); above 4294967295 raises ``[QRS-006]``. Unset keeps the
    profile default (full 4000 · fast 800 · frame 80 ms). With a budget, where the run cuts is machine-dependent and a
    cut report says so (``trace["budget_exhausted"]``) — strictly reproducible
    reports need ``budget_ms=0`` (spec/02).
    score_skip_axes: stress axes excluded from scoring, engine-side (wire names,
    e.g. ``["perspective", "rotation"]`` for generated previews with no capture
    geometry) — their cells never run, the composite renormalizes, ``score.axes``
    omits them; an unknown name raises (spec/04 § skipping axes).
    score_skip_checks: report sections withheld (``["uec", "iso15415",
    "alpha_envelope"]``) — the wire carries ``None``, the section-driven hints
    never fire; the UEC margin is still measured and caps the value, so the
    composite never moves; an unknown name raises (spec/04 § skipping checks).
    alpha_palette: theme/brand colors (``["white", "black", "#rrggbb", ...]``)
    probed by the placement envelope inside the same scan — per-color verdicts in
    ``report["alpha"]["envelope"]["palette"]`` (request order); an unknown value raises.
    score_preset: named axis posture — ``"design"`` (generated previews: skips
    perspective+rotation, keeps lighting) | ``"capture"`` (all six axes). Mutually
    exclusive with score_skip_axes (raises). The report carries ``score.weights_run``
    (Σ weights of the axes that ran) so a partial score says how much contract
    stands behind it.
    alpha_background: the background flattened under transparent pixels —
    ``"auto"`` (default: the design's own content picks it, with an opposite-
    background retry on zero detections) | ``"white"`` | ``"black"`` |
    ``"#rrggbb"`` (the host's real placement surface) | ``"none"`` (pre-0.9
    drop-the-channel behavior). Opaque inputs are untouched; transparent inputs
    report the resolved background + placement envelope in ``report["alpha"]``.
    An unknown value raises (spec/01 § alpha).
    formats: the symbologies to look for, by wire name (``["qr_code"]``,
    ``["ean13", "upc_a"]``). No reader of another symbology runs — faster for a
    caller that handles only some — and the report says what was looked for
    (``report["trace"]["formats"]``). Unset or empty = every symbology; an unknown
    name raises ``ValueError`` ending ``[QRS-006]``.
    retail: the GS1 retail transmit mode — ``"mode1"`` adds ``report["retail"]``
    with each item's GTIN, ``"mode2"`` with its richest GS1 data, ``"mode3"``
    with every symbol under the item's label identification (spec/02
    § Retail transmit mode). Unset or ``"off"`` = no ``retail`` key; an unknown
    mode raises ``ValueError`` ending ``[QRS-006]``.
    "No QR found" returns a report with empty ``detections``; raises ``ValueError``
    on invalid input, an oversized image, or an unknown profile.
    """
    ...

def scan_frame(
    rgba: bytes,
    width: int,
    height: int,
    profile: str = "frame",
    max_dimension: int | None = None,
    max_pixels: int | None = None,
    budget_ms: int | None = None,
    score_skip_axes: list[str] | None = None,
    score_skip_checks: list[str] | None = None,
    alpha_background: str | None = None,
    alpha_palette: list[str] | None = None,
    score_preset: str | None = None,
    formats: list[str] | None = None,
    retail: str | None = None,
) -> ScanReport:
    """Decode + score a raw RGBA frame (e.g. a camera frame) — no image-format roundtrip.

    ``rgba`` must be ``width * height * 4`` bytes. max_dimension / max_pixels: optional
    input-size caps (see ``scan``). budget_ms: per-frame wall-clock bound
    (``0`` = unbounded, see ``scan``). score_skip_axes / score_skip_checks /
    alpha_background / formats / retail: see ``scan``.
    Raises ``ValueError`` on invalid input.
    """
    ...
