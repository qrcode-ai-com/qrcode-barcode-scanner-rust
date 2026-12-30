# 02 · Profiles, budgets, limits

## The three profiles (wire names: `full` · `fast` · `frame`)

| | `full` (default) | `fast` | `frame` |
|---|---|---|---|
| Use case | generator quality gate | upload tool | live camera frames |
| Budget (default) | 4000 ms | 800 ms | 80 ms |
| S1 pyramid (≤512px) | ✓ | ✓ | ✓ |
| S2 direct (full res) | ✓ | ✓ | ✓ |
| S2, once more around the QR Codes already read (07-pipeline.md property 2) | ✓ | ✓ | — |
| S2, barcodes on a slant when S1 and S2 read nothing or an ITF (07-pipeline.md property 13) | ✓ | ✓ | ✓ |
| S2, barcodes on a slant beside the codes already read (07-pipeline.md property 13) | ✓ | ✓ | — |
| S3 enhance (otsu·invert·stretch·RGB) | ✓ | ✓ | — |
| S4 deep (15 rungs + grid) | ✓ | — | — |
| S5 rescue (errors-and-erasures) | ✓ | ✓¹ | ✓¹ |
| Small copy (≤224px, QR family, last: 07-pipeline.md property 9) | ✓ | ✓ | ✓ |
| Second look at an image, after everything else (07-pipeline.md property 6) | ✓ | ✓ | — |
| QR Codes with a finder pattern out of sight, after the second look (07-pipeline.md property 10) | ✓ | — | — |
| QR Codes too small or too blurred for a threshold, when nothing else reads (07-pipeline.md property 11) | ✓ | — | — |
| QR Codes on a label darker than the paper, beside the codes already read (07-pipeline.md property 14) | ✓ | ✓ | said, not read |
| Codes too fine for the working plane of a larger picture, where it shows them, last (07-pipeline.md property 12) | ✓ | — | — |
| Scoring depth | Full (5 cells/axis) | Reduced (2 cells/axis) | Off (`score: null`) |
| Alpha placement envelope (01-report § Alpha) | ✓ | — | — |

Format coverage per stage: S1-S3 decode ALL symbologies; S4 (the
QR-calibrated deep rungs) and S5 restrict to the QR family — paying the
1D/PDF417/DataMatrix detectors on 17 recovery rungs would starve the
budget for nothing. After an S1 that read codes and no QR Code among them, S2
runs in `full` and `fast` where the working plane shows something finer beside
them (07-pipeline.md property 2). The look around the QR Codes already read is
for the QR family alone: the pass before it has read the other symbologies
there. The small copy is read for the QR family alone too: a linear number
that only so small a copy gives is too often wrong. The `formats` option
narrows every stage to the symbologies a host names (§ Formats).

¹ S5 runs on EVERY profile whenever a rescue candidate was collected, the
ladder came up empty and budget remains — `fast` collects candidates from
S1-S3; under `frame`'s 80 ms budget the stage is usually cut before it
attempts (the budget, not the profile, is the gate — and the cut report
says so, `trace.budget_exhausted: true`).

**Profile choice rule of thumb:** the blob/dot pixel template class (a
qrcode-ai.com generator OUTPUT) only decodes in S4 — a verify flow for
generator output must use `full` (bound it with `budget_ms`, below). `fast`
reading "NO" on valid product output is the documented trap. `frame` answers
with the codes it sees first: a picture that may hold a small QR Code beside
a large one needs `fast` or `full`.

## Budget semantics

- ONE wall-clock budget covers the scan from the moment its input is
  ready: the clock starts after the image is decoded, validated and
  normalized (alpha flattened, luma computed), and the ladder walks,
  scoring and the envelope share that deadline. Decoding and normalizing
  the image are bounded by the input limits (§ Anti-DoS limits), not by
  the budget.
- Granularity is the ATTEMPT/CELL, and inside one the REGION. The general
  engine reads an attempt's image, then the regions beside each code it
  found, and is asked before each: it stops once the scan is cancelled
  and, past the deadline, once it has read 16,777,216 pixels, four
  pictures of 2,048 by 2,048. One second past the deadline it reads nothing
  more, whatever it has read, and it is then asked before each of its
  readers as well. The attempt keeps the codes read until then.
  What one reader does in a region is not interruptible (which is why engine
  inputs are size-capped — see Limits). The search for QR Code grids is
  asked as well: it stops once the scan is cancelled and, past the deadline,
  once it has looked at 33,554,432 pixels, eight for each of the same
  picture. The grids found are then read, for as many again. The second look
  at an image, which a scan takes last (07-pipeline.md property 6), has no
  such share: it stops at the deadline.
- Override per call: Rust `ScanProfile::Custom(config)` ·
  CLI `--budget-ms` · Node `budgetMs` ·
  WASM `budget_ms` (positional arg #5 of `scan_image`, #5 of `scan_frame`) ·
  Python `budget_ms` kwarg · Kotlin/Swift (UniFFI) `budget_ms` · Flutter
  `budgetMs` (named argument of `scan` and `scanFrame`).
- CLI and bindings: `0` = **unbounded** — NOT a zero-millisecond budget —
  and an unset `budget_ms` keeps the profile default (`full` 4000 · `fast`
  800 · `frame` 80 ms), so reproducible reports need `0`. Rust
  `ScanConfig.budget_ms` is an `Option`: a preset carries its profile's
  default, `None` = **unbounded** (the reproducible mode) and `Some(0)` IS a
  zero-millisecond budget: the deadline has passed before the first stage,
  which does not run (`trace.budget_exhausted: true`). The accepted values,
  the maximum and the one mapping of a JavaScript number are in § Option
  domains.
- A planned unit the deadline prevents does not run: a ladder attempt or
  stage (including a stage the walk continues to because every QR Code
  read so far only signals an ECI it could not locate — 07-pipeline.md
  property 2), the opposite-background walk, a rescue candidate, a score
  calibration step or stress cell, a knee bisection, an envelope probe, the
  second look at an image, the look for a QR Code with a finder pattern out
  of sight, the one for a small or blurred QR Code, the one for those on a
  ground of their own that the plane shows, the question whether it shows some
  past the places asked whatever the time (07-pipeline.md property 14), the one
  at the picture itself or a part of it, a region, a reader or a QR Code grid of
  an attempt's image past what is read whatever the time (above), the outline of
  a copy of a QR Code past those that are laid whatever the time (01-report.md
  § Occurrences).
  `trace.budget_exhausted` is `true` exactly when one did not run, else
  `false`; unbounded scans are always `false`.
  - `false` = **FINAL**: the report equals the unbounded report for the
    same input, configuration and scanner build on the same platform,
    apart from `stages[].ms` and `total_ms` (PDF417: 04-score.md
    § Determinism).
  - `true` = **PARTIAL**: empty `detections` is not a final "no QR"; a
    `null` score with detections is an interrupted judgment — never a
    partial or renormalized composite, and no score hints; knee
    refinements (`refined_failed_at`) and envelope probes may be missing, and
    the outline of a copy may be the one that its reader measured.
    WHERE the cut lands is machine-dependent.
- The deadline makes a judgment ABSENT; a cancelled token is `QRS-005`
  (§ Cancellation), never an absent judgment. Every attempt, cell and
  probe checks cancellation before the deadline.
- The scanner's bounded checks have no budget and never make a report
  partial (they never set `trace.budget_exhausted`): the correction of a
  QR Code grid (at most 2 orientations), the
  re-read (at most 16 per scan, those of a small copy's reads apart, the
  margin re-read among them: versions 1 and 2 only, at most 12 format
  probes) — 07-pipeline.md property 6 —
  the count of the search for QR Code grids (whatever the time, at most 288
  pixels
  looked at for each pixel of the image while three finder patterns are
  tried together, where each grid they give also counts for its settling
  and its reading, both ways round, and up to 72 of what is left of them
  for the codes on surfaces that are not flat and for the second look at an
  image, which come last; and up to five more, taken from none of these, for the
  codes with no light margin on a dark ground, one that reads left out of the
  count; 07-pipeline.md
  property 6; counted and not timed, so the same
  image gives an unbounded scan the same grids on every machine; past it the
  grids found so
  far are kept and the other engine reads the same image: a sheet of 361
  codes with eight modules between them takes 104, a page covered with
  patterns, of codes or of none, reaches it; beside one
  pattern the 65,536 most even pairs of others are kept and tried, where a
  sheet of 361 codes has 11,254 at most, which bounds the memory of the
  search as well), the count of the look for a QR Code with a finder pattern
  out of sight (at most 4,194,304 pixels in each of two images, in a scan
  that plans S4, 07-pipeline.md property 10), the counts of the look for a
  small or blurred QR Code (07-pipeline.md property 11), the count of the look
  at the picture itself (at most 1,048,576 pixels in a scan that plans S2 and
  S4, and past them four confirmation decodes of its own, each at three quarters
  of the size of the part that it confirms, 07-pipeline.md property 12), the
  count of the look along bars on a slant (at most 1,048,576 pixels in a walk
  that plans S2, and four such confirmation decodes for each of its places, 32
  at most, 07-pipeline.md property 13), the outlines of the QR Codes read first
  (each time a report is made, those that start before 16,384 edges have been
  looked for, 01-report.md § Occurrences), the confirmation
  decode of a read the acceptance holds for
  confirmation (at most one per content and four per walk, which read
  167,772,160 pixels between them, each its whole image at least, counted
  and not timed, 07-pipeline.md § Acceptance: the count ends the case that
  nothing else would end and is no promise of time), and the second lines
  of a linear read (at most six
  decodes of its symbology alone per read, each over a strip of at most 32
  rows of the attempt's image and ended at its first matching read; in one
  pass over an image, of at most eight refused contents of a symbology,
  a short one up to three times), and the rows read past a refused linear
  read (the 32nd one of a pass over an image ends them, 07-pipeline.md
  § Acceptance rule 3), and the small copy that a walk
  without a matrix code reads last (at most 262,144 pixels, the regions
  beside a code included, counted and not timed, 07-pipeline.md property 9).
  Cancellation is checked before every confirmation decode and before every
  second line.
  A judgment whose every planned cell ran also completes its structural,
  UEC and ISO measurements (no decode) without waiting on the deadline.
  The measurement of the primary QR Code's correction margin in the image
  runs whenever a score is computed, before the judgment and whatever the
  deadline: at most six grids sampled and one registration of at most
  3 000 000 pixels, no decode engine (04-score.md § The correction margin).
  When a transparent input's first `auto` walk publishes nothing, the
  opposite background's plane is built — composited at full resolution,
  then downscaled to `max_engine_side` — before the second walk's first
  gate checks the deadline, so that work also runs past an expired one.

## Formats (the symbologies a scan looks for)

A scan looks for every symbology its build reads (01-report.md
§ Capabilities) unless `formats` names the ones the host handles. Then no
reader of another symbology runs in any stage, and a stage that exists for
the others is not planned (07-pipeline.md property 2): the
native-resolution completion for non-QR symbologies when every listed one
is in the QR family; the look around the QR Codes already read, S4 and the
small copy when none is. Every profile
takes the option, and its default is no restriction.

- **Values**: the wire names of `Symbology`, the ones a report uses —
  `qr_code` · `micro_qr_code` · `rectangular_micro_qr_code` ·
  `data_matrix` · `aztec` · `pdf417` · `maxi_code` · `ean13` · `ean8` ·
  `upc_a` · `upc_e` · `code128` · `code39` · `code93` · `codabar` · `itf` ·
  `data_bar` · `data_bar_expanded` · `telepen` · `data_bar_limited`. Order
  and repetition do not matter. Unset or empty = every symbology.
- **Surfaces**: Rust `ScanConfig.formats` (`ScanConfig::formats_from_names`
  parses wire names) · CLI `--formats` (comma-separated) · Node `formats` ·
  WASM `formats` (#11 of `scan_image`, #13 of `scan_frame`) · Python
  `formats` kwarg · Kotlin/Swift (UniFFI) `formats` · Ruby `formats:` · .NET `ScanOptions.Formats`. The Flutter package does
  not take it yet: it looks for every symbology. The Go and PHP packages
  drive the `qrscan` command and expose no `formats` argument of their own.
- **An unknown name** is `QRS-006` on each of these surfaces, before the
  input is read (§ Option domains): one parser serves them all, and a
  misspelt name never widens the scan back to every symbology. The message
  lists the accepted names; the CLI prints it on stderr and exits 2.
- **A name the build has no reader for** (`ean13` in a build with `qr_grid` only)
  is accepted and reads nothing: `capabilities().symbologies` says what a
  build reads.
- **The report says what was looked for**: `trace.formats` lists the
  restriction, each symbology once, in `Symbology` order. The key is absent
  from an unrestricted scan (01-report.md § PipelineTrace).

A listed symbology is read by the same readers, judged and reported as in
an unrestricted scan. Two differences follow from the restriction:

- An unrestricted scan sets each symbol it reads aside and reads again
  around it. A symbol that shares its rows with one of an unlisted
  symbology — two linear codes side by side — can therefore need its
  neighbour listed to be read.
- A UPC-A symbol read with `ean13` listed and `upc_a` not is reported as
  the EAN-13 it also is, with its leading zero.

An unrestricted scan leaves out only the passes that read no QR-family
symbol where nothing else can be read (07-pipeline.md property 8): the
completion for the other families, and the DataBar Expanded reader's own
pass, where the image is one value outside the QR-family symbols known in
it. Every reader of the general pass still reads the whole image, so
`formats: ["qr_code"]` stays the cheaper scan of a QR code.

The restriction also moves where the walk stops: the exit rule reads what
the listed readers found, so a scan restricted to `qr_code` goes on to the
later stages of its profile on an image where an unrestricted scan stopped
on a barcode. And it moves what `score` judges: the primary detection is
the first of those the restricted scan publishes, so on an image holding a
QR Code and a barcode a scan restricted to the barcode judges the barcode.

## GS1 Digital Link legacy forms

A URL whose path states a GTIN of 8, 12 or 13 digits, or names its AIs by
the convenience alphas of Digital Link 1.1 (`/gtin/`, `/ser/`), is a plain
`url` by default: GS1 Digital Link URI Syntax 1.3.0 removed both forms.
With `gs1_digital_link_legacy`, the scan reads them too, as earlier
resolvers do: the GTIN zero-filled to 14 digits, each alpha as its AI, and
each with an issue of the URI's form, so the payload is never conformant
and its `canonical` URI is the form to encode instead (05-payloads.md § GS1
Digital Link). Every profile takes the option, off by default.

- **Surfaces**: Rust `ScanConfig.gs1_digital_link_legacy` · CLI
  `--gs1-digital-link-legacy`. The other bindings do not take it yet.

## Retail transmit mode

A point-of-sale scanner sends its host one message per item it reads, in
one of three GS1 retail scanning modes: mode 1 sends the item's GTIN, mode 2
its richest GS1 data, mode 3 every symbol of the item under one label
identification. The `retail` option names the mode, and the report gains a
`retail` block: the image's GS1 symbols whose data has no issue, one pack per
GTIN, with the data that mode sends for each pack, and its EAN/UPC symbols
of a Restricted Circulation Number set aside, in every mode, since an RCN is
no GTIN (01-report.md § Retail).

- **`off`** (every profile's default): no `retail` key; the report is the
  report of a scan without the option, byte for byte.
- **`mode1`**: the GTIN alone, at the length of the item's EAN/UPC symbol
  when it has one (13 digits for an EAN-13, 12 for a UPC-A or UPC-E, 8 for
  an EAN-8), else as 14 digits.
- **`mode2`**: the GS1 element string of the item's QR Code or Data Matrix
  (a Digital Link URI converted to its element string), else of its
  symbol with the most elements; an EAN/UPC symbol sends its GTIN and an
  ITF-14 its 14 digits.
- **`mode3`**: every symbol of the item, each as mode 2 sends a source, each
  after the item's 8-digit label identification: its rank in the block,
  zero-filled, the same for the same image. The pack's own `data` is the one
  mode 2 picks.

The block reads the published detections, and every detection stays in
`detections`. For the completeness of the packs, a mode changes the walk
in one case: a GS1 Data Matrix (`gs1` or `gs1_digital_link` data) that the
downscaled pyramid reads gets the input-resolution pass of the other
symbologies that a QR Code gets (07-pipeline.md property 2), so a narrow
linear symbol beside it is not lost to the downscale. That pass roughly
multiplied by eight the time of a 1280×720 frame holding a single EAN-13;
a host that turns a mode on pays it on each such image, and `off` never
does. A mode name other than `off`, `mode1`, `mode2` or `mode3` is refused with
`QRS-006` before the input is read (§ Option domains); the core parses it
for every surface (`RetailMode::from_name`).

- **Surfaces**: Rust `ScanConfig.retail` (`RetailMode`) · CLI `--retail
  <off|mode1|mode2|mode3>` · Node `retail` · WASM `retail` (the last positional
  argument: #12 of `scan_image`, #14 of `scan_frame`) · Python `retail`
  kwarg · Kotlin/Swift (UniFFI) `retail` · Ruby `retail:` · .NET
  `ScanOptions.Retail`. The Flutter package does not take it yet: its
  reports never carry the key. The Go and PHP packages drive the `qrscan`
  command and expose no `retail` argument of their own.
- **Across frames**: a report answers for its own image. The WASM
  package's `/camera` entry groups the packs of consecutive reports into
  items, one message per item, in mode 1, 2 or 3 (`createRetailWindow`,
  docs/api/wasm.mdx § Retail items), a set-aside Restricted Circulation
  Number included unless a frame shows it beside a 2D pack; the other
  bindings give the packs of each image only. A mode 3 label in a report
  is a rank within that report, so it names no item across frames; the
  window numbers its own items within one session.

## Anti-DoS limits (validated BEFORE decode)

| Limit | Default | Surface knobs |
|---|---|---|
| `max_dimension` (px per side) | 10 000 | Rust `Limits` · Node `maxDimension` · WASM `scan_image` / `scan_frame` arg · Python/UniFFI `max_dimension` |
| `max_pixels` (total) | 64 000 000 | Rust `Limits` · Node `maxPixels` · WASM `scan_image` / `scan_frame` arg · Python/UniFFI `max_pixels` |
| `max_engine_side` (internal) | 2 048 | Rust `ScanConfig` only — engines NEVER see larger, but for a part of the image of 1,048,576 pixels at most (07-pipeline.md properties 12 and 13) |
| decoder allocation cap | 8 bytes × the pixels the file states, + 3 × the file + 1 MiB | automatic (decompression-bomb guard) |
| detections per report | 16 | fixed |
| rescue candidates per scan | 4 | fixed |

WASM `scan_frame` takes them after `budget_ms` (positional args #6 and #7),
followed by `scan_image`'s scoring and alpha options. Flutter takes no
limits: it scans under the defaults.
Server guidance: lower `maxDimension`/`maxPixels` for untrusted uploads
(e.g. 4096 / 16M). Violations are `QRS-002`/`QRS-003` errors — see
[03-errors.md](03-errors.md). A cap of `0` does not lift a limit or select
its default: `max_dimension: 0` and `max_pixels: 0` are refused with
`QRS-006` before the input is read (§ Option domains). Leave a cap unset to
keep its default.

A file is opened in two readings. The first asks its size, and its decoder
may hold three times the file and 1 MiB: a small file cannot unfold past
that before the limits are asked. A PNG colour profile that would is passed
over, and the picture opens without it. The second reads the pixels under
the cap above: a GIF frame that takes more, larger than its page, is
refused (`QRS-001`). So is a WebP whose picture says another size than the
page or the frame that holds it, or comes after 1,024 other chunks, before
the picture is read, and a PNG whose palette ends inside a colour. A
decoder that panics refuses its picture the same way, and the panic does not
reach the caller; a build whose panics abort, WebAssembly among them, stops
there, for a decoder as for an engine (07-pipeline.md property 4). In all,
the copies the scanner makes included, an opening holds up to 12 bytes a
pixel, for four channels of 16 bits (10 for four channels of 8 bits), and up
to 16 MiB more for a WebP: 768 MB at the default limits, 192 MB at 16M.

A caller that needs the pixels beside the scan does not open the file again
with a decoder of its own, which has none of this. It asks the scanner for the
picture it opened (Rust `Scanner::open`) and scans that (`ImageInput::opened`):

- the opening is the one above: it refuses what a scan of the bytes refuses,
  with the same codes, and each scan of the picture asks the limits of its own
  scanner again;
- the report is the one of the bytes, `stages[].ms` and `total_ms` apart, and
  the budget starts after the opening for both;
- the picture is held as its decoder gave it, 1 to 8 bytes a pixel, for as long
  as the caller keeps it, and what a scan makes of it is held beside it: up to
  18 bytes a pixel in all for four channels of 16 bits, 11 for four of 8 bits;
- the orientation its EXIF data ask for is stated, 1 to 8 as they number it and
  1 where they ask for none. It is never applied: the pixels, their width and
  height and the places of the report are those of the file as it is stored.

## Option domains (validated BEFORE the input)

Every surface that exposes an option admits the same values and refuses the
others with `QRS-006` ([03-errors.md](03-errors.md)) before a byte of the
input is read: an invalid option beside unreadable bytes is `QRS-006`, never
`QRS-001`.

| Option | Admitted | `QRS-006` |
|---|---|---|
| `budget_ms` (CLI, bindings) | unset (the profile default) · `0` (unbounded) · 1 to 4 294 967 295 ms | above 4 294 967 295 |
| `budget_ms` (Rust `ScanConfig`) | `None` (unbounded) · `Some(0)` (a zero-millisecond budget) · `Some(1)` to `Some(4 294 967 295)` ms | `Some` above 4 294 967 295 |
| `max_dimension` | 1 to 4 294 967 295 px | `0` |
| `max_pixels` | 1 to 2⁶⁴ − 1 px (JavaScript: to 2⁵³ − 1) | `0` |
| `alpha_palette` (Rust `ScanConfig`) | at most 32 colors | more |
| `formats` | unset or empty (every symbology) · wire names of `Symbology` (§ Formats) | an unknown name |
| `retail` | unset or `off` · `mode1` · `mode2` (§ Retail transmit mode) | another name |
| `pyramid_side` · `max_engine_side` (Rust `ScanConfig`) | 1 or more px | `0` |

The budget's maximum, about 49.7 days, is the one range every binding
carries exactly. The deadline is computed with checked arithmetic: a
deadline the clock cannot represent is `QRS-006`, never a panic and never
an unbounded scan (every admitted budget is representable on the supported
clocks).

Integer surfaces (Rust, the CLI, Python, Kotlin/Swift, Flutter) carry these
options as unsigned integers. A value the type cannot hold — a negative, a
larger integer, a Python float — is refused by that language's conversion
(Python `OverflowError`/`TypeError`, CLI usage error) before the scanner
sees it. Flutter's `budgetMs` is a Dart `int`: the facade refuses a negative
with a `RangeError` before the native call.

JavaScript numbers (Node, WASM) are read as doubles and mapped once, the
same way on both — never through an integer conversion that wraps modulo
2³², truncates or turns `NaN` into 0:

- `budget_ms`: `0`, `-0`, a negative, `NaN` and `±Infinity` are unbounded. A
  positive finite value is floored to whole milliseconds, so a value
  strictly between 0 and 1 IS a zero-millisecond budget: the deadline has
  passed before the first stage, which does not run
  (`trace.budget_exhausted: true`). A value whose whole part is above
  4 294 967 295 is refused.
- `max_dimension` · `max_pixels`: a whole number from 1 to 4 294 967 295 ·
  9 007 199 254 740 991 (`Number.MAX_SAFE_INTEGER`). `0`, a negative, a
  fraction, `NaN`, an infinity or a larger value is refused — never a
  wrapped, truncated, defaulted or disabled cap.
- `null` and `undefined` leave an option unset.

Unknown names (a profile, stress axis, score check, alpha background,
palette color or preset) keep each binding's own loud error, without a
`QRS` code. So does a binding's palette list above 32 colors: the bindings
refuse it before the core sees it (Kotlin/Swift: `PaletteTooLarge`). An
unknown `formats` name and an unknown `retail` mode are the names refused
with a code: the core parses them for every surface (`QRS-006`, § Formats,
§ Retail transmit mode).

## Cancellation

- Rust: `scan_cancellable(&CancelToken)` — checked between attempts/cells,
  between the regions one of them reads, and within its search for QR Code
  grids (§ Budget semantics).
- Node: `AbortSignal` rejects QUEUED tasks only; a RUNNING scan is not
  interrupted (in-flight cancel is NOT wired — by design at ≤4 s budgets):
  once its image is decoded, the budget stops its planned work at attempt
  granularity, and the work § Budget semantics lets run past the deadline
  still finishes.
- WASM: synchronous on the calling thread — the budget bounds the scan
  once the image is decoded, as for Node; the input limits bound the
  decode.
- Python / Kotlin / Swift: synchronous like WASM — `budget_ms` bounds the
  scan once the image is decoded, the input limits the decode (Python
  releases the GIL for the scan's duration; mobile callers keep the scan
  off the main thread).
