# 07 · The decode pipeline v8 (normative behavior)

```
ImageInput (Encoded | Opened | Rgba8 | Luma8)
  → validate Limits
  → alpha flatten (pipeline v2 — 01-report § Alpha): transparent pixels
    composite over the declared background BEFORE luma/RGB extraction;
    opaque inputs take the historical path bit for bit
  → luma (+ lazy RGB planes): BT.601 weights for Rgba8 pixels and for a
    picture with transparency, BT.709 weights for an opaque picture file
  → cap to max_engine_side (engines never see larger, but for the parts of
    the picture that properties 12 and 13 bound; corners rescale back)
  → S1 pyramid   ≤512px downscale (cheapest, often best on artistic)
  → S2 direct    full-resolution luma; where S1 read codes, only what may
                 stand beside them, and once more around the QR Codes
                 already read (`full` and `fast`, property 2); then the
                 barcodes laid on a slant (property 13)
  → S3 enhance   otsu · invert · contrast stretch · R/G/B channel planes
  → S4 deep      15 rungs (12 contrast boosts + 3 morphological closes)
                 + size × stretch × {otsu, invert} grid
  → S5 rescue    errors-and-erasures RS over undecoded grids (below)
  → small copy   ≤224px downscale, QR family alone, where the walk found no
                 matrix code (property 9)
  → (alpha auto only, zero detections) re-flatten over the OPPOSITE
    background → one more ladder walk within the same budget — both
    walks stay in the trace; `alpha.fallback_used` marks a rescue
  → merge        reconcile reads (property 6) → content interpreted once per
                 detection (01-report § Content)
  → occurrences  each detection's footprints grouped by physical copy
                 (01-report § Occurrences)
  → margin       the primary QR Code sampled where it lies in the image
                 (04-score.md § The correction margin) — only when a score
                 is computed
  → score        contract v6 (04-score.md) — Full/Fast only
  → alpha placement envelope (Full only) — 01-report § Alpha
  → ScanReport
```

Normative properties:

1. **Fixed attempt order** — no RNG anywhere. Same input + config +
   version ⇒ same attempt sequence, bit for bit (per platform; see the
   determinism caveats in 04-score.md).
2. **Stage early-exit** — a stage that finds something still COMPLETES
   (within-stage consensus preserved). When a downscaled pyramid finds a QR
   code, the enabled direct stage first completes a non-QR read at input
   resolution, within the ordinary budget and cancellation checks. Narrow
   barcode bars and small matrix modules lost during downscaling must not be
   suppressed by that QR success. This pass excludes all three QR formats and
   does not rerun `qr_grid`; it covers the retained linear and other matrix families.
   A pyramid that reads only other symbologies gets it unasked in one case:
   the retail option is on (02-profiles.md § Retail transmit mode) and one of
   its reads is a GS1 2D symbol, a Data Matrix whose payload is `gs1` or
   `gs1_digital_link` (05-payloads.md; a GS1 QR Code already has the pass),
   since a host that asks for an item's pack pays for its completeness. The
   pass roughly multiplied by eight the time of a 1280×720 frame holding a
   single EAN-13. Everywhere else the walk first asks the question below.

   **What stands beside a code that is not a QR Code.** After a pyramid that
   read codes and no QR-family symbol among them, a walk that goes on past the
   direct stage (`enhance` or `deep` on: `full` and `fast`) looks at the
   working plane, and reads nothing yet. It looks at one row in five for two
   finder patterns of one QR Code, and at one row and one column in eight for
   the bars of a linear symbol: many changes of light along a line, found
   again at the same places on the lines that follow. What lies in the outline
   of a matrix code it has read does not count, nor do the bars of a linear
   one, followed line by line from where they were read, nor modules and bars
   wide enough for the pyramid's copy to show them. Where it sees finder
   patterns or bars, it reads the plane once, for every symbology the scan
   looks for: a `direct` stage like any other, within the budget and the
   cancellation. One drawing is enough for all of them, because a page that
   shows one can hold another these lines miss: a QR Code whose modules are
   under two pixels wide, beside the bars of a small label. Where it sees
   neither, the walk ends on the pyramid's reads: a barcode alone does not pay
   for the pass, unless something else on the plane is drawn like fine bars
   (the binding of a notebook). Past the deadline the question is not asked,
   and the walk is not marked as cut for it. Like the look around below, the
   pass only adds. The report of a scan that made it is in the example
   `small-beside-barcode.json`.

   Some neighbors stay unreported where nothing else shows, a known loss: a
   small matrix code that is not a QR Code (Data Matrix, Aztec, PDF417); a QR
   Code whose modules are under two pixels wide, where the rows looked at pass
   beside the middle of its finder patterns; a linear symbol under about 40
   pixels high, or one whose bars the copy shows but did not read; any linear
   symbol beside a read whose place no reader measured. `frame` ends on the
   pyramid's reads and leaves every neighbor out: the next picture of a camera
   is its second look, and a person waits for each one.

   **The look around the codes already read.** The downscale loses a small
   QR Code beside a large one the same way. A walk that goes on past the
   direct stage (`enhance` or `deep` on: `full` and `fast`) therefore reads
   the working plane once more, for the QR-family symbologies the scan looks
   for and no other, with the measured regions of the QR Codes it has read
   masked as below. It is the last transform of the `direct` stage. It runs
   in two cases: after a pyramid that read a QR-family symbol, behind the
   non-QR pass above; and after a direct stage that read two QR-family
   symbols or more at places a reader measured, because the general engine
   goes on beside each symbol it read in straight cuts, and a cut can run
   through a neighbor. It does not run where every pixel outside the known
   QR Codes has one value (property 8): a code alone on a plain background
   pays nothing for it. It only adds: a content the walk had not read,
   another copy of one it had, or what the full size tells of a code read at
   a place no reader measured (its outline, its version, a second engine).
   Where a content published before it would no longer be published after it
   (a code read at the pyramid's size, read again past its correction
   reserve), the walk keeps the reads it had before it. The `frame` profile
   ends at the direct stage and has no such pass: a small QR Code beside one
   its pyramid read is not read there, a known loss, because the pass would
   take the milliseconds of the next picture. The report says that such a code
   shows (property 14). The report of a scan
   that made the pass is in the example `small-beside-large.json`.

   The pyramid's reads and those of these two passes enter the same content
   reconciliation; both use the existing `direct` trace stage, and run no
   reader where property 8 finds pixels of one value outside the QR Codes.
   Only during these passes, the measured convex regions of already admitted
   QR reads are masked on their cloned work plane, so their module texture
   cannot become a neighboring detection (at most 16 regions per content,
   256 in all). The regions require four points measured by a reader;
   reconstructed finder-center quadrilaterals are excluded. The original
   plane and scoring input stay unchanged. The ladder then stops, unless
   among the reads collected so far (refused and withheld reads excluded)
   there is a QR Code read and every QR Code read only signals an ECI it
   could not locate: then the later enabled stages run, within the budget,
   so that a stage can parse the symbol and locate its declarations. Reads
   of other symbologies (Micro QR, rMQR
   and retail barcodes included) neither stop nor prolong the walk. A stage
   whose reads the acceptance holds (§ Acceptance) does not end the walk
   either; held reads do not count for S5's trigger. S5 runs only when S1–S4
   published nothing: hits the scanner refused or withheld do not count, so
   `trace.stages[].detections_found` may be non-zero on a walk that went on
   (read `detections`, not the counter).

   **Under a `formats` restriction** (02-profiles.md § Formats) every stage
   reads the listed symbologies only, and a stage that exists for the
   others is not planned: the complementary non-QR pass above runs only
   when a listed symbology is outside the QR family, and the look around the
   codes already read, S4 and the small copy (property 9) only when one is
   inside it. The stages keep their order
   and their attempts, and the exit rule above reads what the listed readers
   found: a restricted walk can go further than an unrestricted one that
   stopped on a symbology the restriction leaves out.
3. **Budget + cancel checked between attempts**, and between the regions
   the general engine reads inside one: a cancelled scan reads no other, and
   one past its deadline no other once the attempt has read a fixed number of
   pixels, or one second later (02-profiles.md § Budget semantics) — one
   reading is not interruptible; inputs are size-capped instead. The search
   for QR Code grids and their reading stop at a cancellation and, past the
   deadline, at counts of their own.
4. **Engines are panic-isolated, and each reader inside one** — a panic of
   a third-party decoder increments `trace.engine_panics` and loses what
   that reader was reading in that image, or that region of it: the other
   readers still run, their reads stand and the ladder continues. The
   linear readers share their rows, so where one of them panics the image is
   read again one linear format at a time, each asked of the budget and of
   the cancellation first, and each panic met there counts. All of it needs
   panics that unwind: in a build whose panics abort, WebAssembly among
   them, a reader that panics ends the scan, and none of this applies. The
   call then throws, and the browser package runs the next one on a fresh
   instance of its module.
5. **Photometric polarity travels with geometry** — a grid decoded on an
   INVERTED attempt is sampled/scored in that polarity and reports
   `meta.inverted: true`.
6. **One read set, one content per distinguishable symbol (pipeline v3).**
   Engines report reads, never text. A read carries its payload bytes
   (01-report § Content), its FNC1 position (none · first · second · not
   observable), its ECI evidence, the Kanji and Hanzi segments the scanner
   observed when it parsed the data itself, and the corner points of the
   symbol it read (internal).

   **Parsing what an engine read.** The scanner error-corrects and parses
   streams itself, with its own parser (01-report § Content), from four
   sources:
   - the grids of QR Codes, which the scanner finds, samples and reads
     itself. This reader is `qr_grid` in a report; up to pipeline 6 it was
     `rqrr`, the name of the library that read the same grids. Every grid
     is read in every attempt, in score cells and probes too, as sampled and, when that does
     not error-correct, transposed (a mirrored symbol). The orientation
     that error-corrects is the read: its bytes, declarations, FNC1
     position and segments, FNC1, Hanzi and structured-append symbols
     included, and the published stream and geometry come from it. When it
     parses malformed, the grid is refused (below). When the sampled grid
     parses malformed, the transposed grid is checked too: if it
     error-corrects to another result, nothing is decided. A grid where
     nothing is decided, or that neither orientation error-corrects, is no
     read and no refusal: it is an input of S5, as sampled, when its format
     information decodes there.

     A finder pattern is looked for as a dark ring around a light one around a
     dark stone. A code printed to the edge of a dark ground, with no light
     margin, melts its dark rings into that ground, and what is whole of each is
     the light ring. So once the grids above have been read, each stone that a
     row crosses with a module of light on both sides, and that is in no dark
     ring of its own, is looked at once. The pixels lighter than the gray
     halfway from that stone to that light form one region, from the lightest
     one of the row on, which has to end within twice the width of the stone
     from its middle. The square laid on its four sides, a module wider on each,
     holds the colors of a finder pattern but for four of its 49 modules at
     most. These patterns make grids with one another and with those that no
     grid took, the largest first. A pixel is dark there where the bitmap says
     so, and where it is no lighter than the darkest of the grays a quarter of
     the way from each stone to its light: the threshold calls an even black
     ground light. The grids are read as above, in every attempt. The look takes
     five pixels for each one of the image at most, and none from the other
     looks: what a grid that reads took is given back, and the one that goes
     past the bound is still read. A page of light letters on a dark ground
     takes them all: an `o` looks like one of these patterns. So a grid that
     does not read is no input of S5 and refuses nothing, and what follows in the
     attempt is given all the patterns with a dark ring of their own that no grid
     above took.

     A read of this look with a correction margin of zero or more (§
     Acceptance) is kept apart, and nothing asks for it before the end of the
     scan: every stage, every look, the walk over the opposite background, the
     small copy of property 9 and the judgment are what they are without it.
     The last step of the scan, after the look of property 12, adds these QR
     Codes to the report: those of the walk whose background the report keeps,
     after all the other detections, barcodes included, and while there are
     fewer than 16. The `retail` block reads them as it reads the others. One
     whose content (the bytes, the ECI account and the FNC1 position) is among
     the detections is left out, and is none of its copies. The first of them
     is the primary detection where the scan read nothing else, and is judged
     then, in the time that is left. The score cells and probes take no such
     look: they say how a code reads without what is recovered here.

     Outside S4, score cells and probes, and once both engines have read
     the image, a grid that gave no read with a correction margin of
     zero or more (§ Acceptance) and no refusal is sampled once more, as
     a surface that is not flat bends it, unless one of its finder
     patterns lies in a QR Code that rxing read there. A read of rxing's
     whose margin is negative, which the acceptance refuses, does not
     count for that: the margin is asked then, as the re-read below
     measures it, of at most 16 reads of the pass. From the three finder
     patterns outward, each module is put beside the ones already placed
     and moved to where the edges around it lie on the lines between
     modules, whatever the modules say. Then the finder patterns no grid
     took, outside those codes too, are tried as the first of a code:
     the timing patterns beside it and below it are followed the same
     way, and when each ends at another of these patterns, as many
     modules away, the grid of the three is sampled so. A grid of more
     than 57 modules a side is not sampled so when its finder patterns
     stand less than three pixels a module apart, along the row and down
     the column alike. A grid sampled so is a read when it parses with a
     correction margin of zero or more, and nothing otherwise, neither a
     refusal nor an input of S5.

     A finder pattern left then, in no QR Code read there, says that the
     light may hide a code from the threshold, which holds a pixel to the
     mean of an eighth of its row on either side. A walk that goes on past
     the direct stage (`enhance` or `deep` on: `full` and `fast`) keeps one
     such image: the one with the most pixels, then the one with the most of
     these patterns, then the first. The `frame` profile keeps none: the
     next picture of a camera is its second look. The last thing a scan
     does, after the walks, the score and the envelope and before nothing but
     the looks of properties 10 and 11, is a second look at
     it, when one of its patterns still lies in no QR-family symbol read. A
     pixel is dark there under 95 % of the mean of the square of 21 pixels a
     side around it, or of the part of that square inside the image, and the
     grids of that bitmap are found and sampled as above, flat ones first,
     past the patterns that lie in those symbols. Then a lamp, its
     reflection or a window beside a code is taken away. The paper of a
     pattern is the lightest of sixteen pixels on a circle of two modules
     around its middle, and that of the image the lightest of the patterns
     still in no code, or of those that bitmap put in a code when it put
     them all in one. Where a pixel of the image is more than a third
     lighter than this paper, every pixel is cut to a fifth above it, held
     to the mean of an eighth of its row on either side as at first, and
     the grids are found and sampled once more, in what is left of the same
     count of pixels. They are reads and no
     refusals under the same rule as the grids of a bent surface, and are
     published after the reads of the walk, the QR family first as ever:
     only a scan whose first detection becomes another one is scored then,
     or again. A second look takes no time from what comes before it: it
     does not start past the deadline, and ends there. Its reads and its
     time count with the stage of its image in `trace.stages[]`;
   - the codewords of `rxing`'s ZXing-lineage reader, which runs only when
     its zxing-cpp-port reader finds nothing, accepted only when the
     byte-mode segments equal the reader's own;
   - rescue streams (S5);
   - the **re-read** (below).

   **Read checks.** A QR Code read of `rxing`'s zxing-cpp-port reader with
   identifier `]Q1` and a non-empty ASCII text is kept only when its bytes
   are that text (or, behind a byte-order mark, decode to it the way
   `rxing` decodes them); an empty text — `rxing`'s rendering of a segment
   its decoder rejects, such as a Kanji pair 5949–5951 — says nothing of
   the bytes. A `]Q1` read whose bytes mix ASCII with such a pair keeps a
   partial ASCII text and is refused; the read of its grid still publishes
   that content. A DataBar (RSS-14) read is its GTIN-14: fourteen ASCII digits,
   or fifteen whose first is the `1` rxing 0.9.4 wrote for a set linkage
   flag (ISO/IEC 24724), read as the thirteen data digits that follow and
   the GTIN check digit computed from them (rxing's last digit was its
   check over the flag and those digits, not the GTIN's). The pinned
   decoder takes the flag off and writes fourteen digits for every
   DataBar. Any other DataBar text is refused. A DataBar Limited read is its GTIN-14 too: fourteen ASCII
   digits, any other text refused.

   Error correction accepts any correctable block (2t ≤ the parity
   codewords) on every source except S5 rescue, which keeps the Annex B
   reserve (and, in a block it corrects with erasures, two more parity
   codewords — § S5) because no engine decoded that stream. In each
   attempt: the engines run (`qr_grid`, then `rxing`); the refusals of the
   grids are recorded; the re-read runs for the reads no parse of the
   attempt carries and no recorded refusal withholds, and records its own
   refusals; the reads are collected.

   **ECI evidence.** *located*: a parse above found the designators.
   *no-ECI*: a parse found no designator; modifier `]Q0`/`]Q1`/`]Q3`/`]Q5`;
   or no ECI mode (Micro QR). *signalled*: `]Q2`/`]Q4`/`]Q6` and no stream
   of the symbol verified (every rMQR read that signals ECI). *unobserved*:
   non-QR symbologies; a QR read whose identifier does not parse.

   **The re-read.** It runs for a QR Code read of `rxing`'s zxing-cpp-port
   reader (Micro QR and rMQR excluded) whose modifier is `]Q2`–`]Q6`, or
   `]Q0`/`]Q1` with a payload that is not valid UTF-8 — unless a read the
   scanner parsed in the same attempt carries the same content (same bytes,
   a matching account) where the read lies (the read lies inside it), or a
   recorded refusal withholds the read (below). At most 16 re-reads per
   scan, those of a small copy's reads (property 9) apart: they have what
   their walk left of the 16 and take nothing from the next walk.

   It also runs, for its correction margin only, for a QR Code port read
   at EC level L or M that no other read of its content measured with a
   margin of zero or more (§ Acceptance): candidates are versions 1 and 2
   only (at most 12 format probes and 12 error-correction attempts), once
   per content in a walk and once more in its small copy (property 9),
   within the 16 re-reads per scan. Such a re-read
   changes nothing else of the read; a re-read that locates a read records
   the margin of the word it read. A margin of zero or more that the look
   for bent codes asked for (above) is not measured again, and is none of
   the 16.
   - The scanner samples the attempt image at the four outer symbol
     corners the engine reports. Candidates are versions 1–40 in both
     orientations, through three sampler passes
     (the engine's binarized image in the polarity it read, the other
     polarity, luma with a local threshold); a version whose module pitch
     would be below one pixel is skipped.
   - The format information must decode, within three bit errors, to the
     read's error-correction level, and from version 7 the version
     information must decode to the candidate version. Blocks error-correct
     within their parity. The parse must reproduce the read's payload bytes
     exactly and agree with its modifier: ECI present if and only if
     `]Q2`/`]Q4`/`]Q6`, and the same FNC1 position.
   - At most 240 format probes and 240 error-correction attempts per
     re-read; the first accepted parse ends it. It is deterministic, has no
     time budget, runs inside the read's attempt under its own panic
     boundary, adds no engine, detection, attempt or trace entry, is never
     run by score cells or probes, and keeps its geometry internal. A
     re-read that cannot verify leaves the engine's evidence.

   **Refusal.** A grid the scanner error-corrects and parses as malformed is
   refused (01-report § Refused streams); that refusal is final. The
   re-read refuses an `rxing` read when its parse is malformed and a parse
   with that decoder's tolerances (designators up to 2097151, FNC1 in both
   positions) reproduces the payload exactly. A refusal names what a
   tolerant decoder reports for that stream — payload bytes, whether it
   signals an ECI, FNC1 position — and where the refused symbol is (its
   grid's corner points, or the refused read's); a stream no tolerant
   decoder reads has no name, and withholds nothing. Every QR Code read of the scan that the scanner did
   not parse, whose account matches such a name and that lies inside the
   refused symbol — the centre of its corner points inside the box of the
   refused symbol's, wherever the read was made; a read or a refusal
   without corner points never fails this test — is withheld,
   retroactively and for the rest of the scan, unless a read the scanner
   parsed carries a matching account. A refused stream is one record per
   name, whatever the attempt or place it was refused in: the record keeps
   the distinct places — a place whose centre lies inside a recorded one is the same
   symbol — at most 8; past that it withholds wherever its names match. A
   walk keeps 16 records that withhold for the whole scan, then 16 more
   that each withhold the reads collected up to the latest attempt that
   refused their stream; past those it fails closed: every QR Code read
   the scanner did not parse, collected up to that attempt, is withheld
   unless a parse carries a matching account. Within these bounds what is
   withheld depends on the refusals and reads, not their order. The
   opposite-background walk starts with the first walk's records, each
   withholding for its whole walk (failing closed throughout when the
   first walk did), and with the parsed contents that protect reads.
   Withheld reads still count in `detections_found`.

   **Reconciliation.** Reads identical in symbology, `raw`, FNC1 position,
   evidence, observed segments and engine reading are kept once: engines
   are united; the earliest attempt, the first corners and the first
   geometry are kept, with the distinct places it was read at — a place
   whose centre lies inside a recorded one is the same symbol — at most 8.
   At most 64 such distinct reads are kept per walk, in attempt order;
   later distinct reads are counted, not reconciled. A kept read also
   keeps the footprints its reads measured — its 128 earliest distinct
   ones by rank (01-report § Occurrences) — apart from its places.

   After the ladder completes, withheld reads are dropped. Reads are
   grouped by (symbology, `raw`).
   A read *lies inside* a detection when the centre of its corner points
   lies inside the box of the detection's corner points (those of the
   earliest read that formed it); reads or detections without corners
   never fail this test. In each group:
   1. reads with located or no-ECI evidence and an observed FNC1 position
      form one detection per distinct (evidence, FNC1 position);
   2. a signalled read can join only the step-1 detections with a located
      list and its FNC1 position: if exactly one of those contains it, it
      joins that one; if several do, or none does, it joins nothing; if the
      group has no such detection at all, it joins the group's signalled
      detection for its FNC1 position, which the first such read opens;
   3. then reads with unobserved evidence and an observed FNC1 position,
      and after them reads with an unobserved FNC1 position, each against
      the detections formed before: a read joins the one detection with an
      agreeing account that contains it; with several it joins nothing;
      with none, the reads of that kind form one detection per published
      identity, unless a detection with that identity already exists — then
      they join nothing.

   The result depends on the set of reads, not their order. Geometry comes
   from the detection's earliest read that carries it; engines are the
   union of its reads (`rescue` means the S5 stage only); its Kanji/Hanzi segments are the one distinct non-empty
   observation of its parsed reads (several distinct ones conflict,
   01-report rule 1d; none parsed → not observed). Each detection's content
   is interpreted once: located → `eci` entries; signalled → `eci: []`;
   otherwise no key; FNC1 first/second → `fnc1`. At most 16 detections are
   published: QR family first, then by earliest read, then the QR Codes read by
   light rings alone (property 1).

   Each published detection then groups its reads' footprints into
   occurrences (01-report § Occurrences). An unparsed QR Code read that
   stands drops every footprint whose centre lies inside the place of a
   refusal naming its content: a refused copy is never an occurrence.
   Distinct reads past a walk's 64, a walk that failed closed, contents past
   the 16 published and incomplete occurrences set `trace.saturation`
   (01-report § PipelineTrace).
7. **Probes match content identity, not text.** A score stress cell or an
   alpha envelope/palette probe counts as decoded when one of its reads
   would join the primary detection under property 6's accounts: same
   symbology, `raw` and agreeing FNC1 position, and compatible evidence —
   unobserved with anything; no-ECI with no-ECI; signalled with signalled
   or located; located with an identical list or with signalled. Corners
   are not compared. A step passes when any of its images reads under any
   reader of the symbology, and the first read ends it; the passes are
   tried cheapest expected first, from the wall time of the judgment's
   earlier passes. That order decides what a step costs, never whether it
   passes.
8. **What reads no QR-family symbol is left out where nothing else can be
   read.** Two rules, both exact for the QR family: every QR-family read the
   whole pass makes, the attempt makes too, and no other. A reader left out
   takes its panics with it and no read (property 4).
   - *A node of one value is not read.* The recursion of the `rxing` pass
     (the root image, and each crop a read opens around it) reads nothing
     and opens nothing at a node whose pixels all have one value. Each crop
     is binarized on its own, so every reader the pass dispatches to sees
     one colour there, plain or inverted, and reads nothing: pinned for
     each of them (each 1D reader, DataBar, DataBar Limited and DataBar
     Expanded, PDF417, Data Matrix, Aztec, MaxiCode, the QR readers) on
     black, grey and white planes and crops from 1×1 to 2048×2048, the
     largest side the engines are given, none reading and none panicking.
   - *A pass that reads no QR-family symbol runs only where something else
     can be read.* An attempt runs `qr_grid` first. When every pixel of the
     attempt image outside the QR-family symbols known in it has one value,
     the attempt leaves out the parts of its `rxing` pass that read no
     QR-family symbology: the whole pass when its stage reads none (the
     complementary pass of property 2, or a `formats` list without a
     QR-family symbology), and the DataBar Expanded reader's own pass over
     the image when its stage reads that symbology and a QR-family one (an
     unrestricted stage, or a `formats` list holding `data_bar_expanded`
     and one of `qr_code`, `micro_qr_code`, `rectangular_micro_qr_code`).
     The general pass, where every reader of the stage runs, DataBar
     Expanded included, always runs whole. A `formats` list holding a
     QR-family symbology and other ones without `data_bar_expanded` leaves
     nothing out; one listing only QR-family symbologies has nothing to
     leave out.

   The symbols known are those the walk admitted before the attempt (the
   regions property 2 masks) and the grids `qr_grid` measured in it: read,
   refused, or located with format information that reads. Each is grown
   outward by one of its modules: a grid `qr_grid` measured, from its outer
   corners by their mean side over its 17 + 4 × version modules; a region
   no reader measured a grid of (`rxing` states no version), from its
   corners by their mean side over 177, the most modules along a side of
   any QR-family symbol, so by at most one of its mean modules. Pixels of
   one value outside those regions hold no bar, module or finder edge, so
   no reader reads a symbol out of them. What is given up is a symbol of
   another family drawn entirely inside a QR Code or within one module of
   its edge (inside its quiet zone), or under a located grid that is no QR
   Code, that only the left-out part would have read: a DataBar Expanded
   that only the reader's own pass reads, or a symbol the complementary
   pass alone would find. A symbol with a single pixel outside those
   regions is read as before.

   The limit: the general pass is never restricted to the QR family, though
   on a QR Code alone the other readers only walk its modules there. Its
   recursion opens crops around the reads of other families, and a
   QR-family symbol can be read in such a crop and in no other part of the
   pass, so a pass without those readers can read fewer QR-family symbols.
   On 2,806 such attempts over the synthetic, repository and private sets
   the QR-family reads were the same, but nothing makes that exact, so it
   is not done.

   What a report can show: the reads, refused ones included, that a
   left-out part would have made are not counted in
   `trace.stages[].detections_found`, nor its panics in
   `trace.engine_panics`, nor its reads towards `trace.saturation.reads`,
   and `trace.stages[].ms` and `trace.total_ms` are shorter. Under
   a time budget the time saved can let later attempts and stages run, so
   `trace.stages`, `trace.stages[].transforms_tried`,
   `trace.budget_exhausted` and the detections can differ, as with any
   faster build. An attempt that rebuilds the walk's working plane reuses
   the pass made over it, and with it the answer that pass had. Score
   cells, envelope probes and confirmation decodes read one symbology and
   leave nothing out.

9. **A walk that finds no matrix code reads a small copy last.** After the
   last stage that ran, S5 included, a walk with no matrix code to publish
   reads a copy of the image of 224 pixels a side at most, for the QR-family
   symbologies the scan looks for and for no other. Averaged down that far,
   the texture drawn into the modules of an artistic code is gone and the
   modules stay. It is the `small` stage of the trace, one transform. Its
   reads join the walk's (property 6, with the same refusals and the same
   acceptance): a QR-family symbol then comes before the linear ones, as
   always. Their correction margins are measured on the copy: a content that
   a stage read past the reserve, and that the walk therefore refuses, is
   published when the copy reads it within. No linear reader sees the copy: a
   number that only so small a copy gives is too often wrong.

   It is not planned when the image is no larger than 224 pixels, when
   `pyramid` is off, when `pyramid_side` is 224 or less, or under a `formats`
   list without a QR-family symbology. Nor is it read by a walk that never
   started, or by one its first stage ended (it read a barcode at once).

   A transparent input's walk over the opposite background comes before what
   the first walk's small copy read, and publishes instead of it when it finds
   anything.

   A walk whose stages read a matrix code has no `small` stage: what it
   publishes, the score of it and its time are what they are without one. For
   the others the pass is one more, over at most 262,144 pixels, counted and
   not timed: it takes no time from a stage before it, runs in a scan whose
   deadline has passed (02-profiles.md § Budget semantics) and stops when the
   scan is cancelled.

   The copy is often readable long before S3 or S4 reads the same code, and
   is still read last: the geometry, and with it the correction margin and
   the score, would come from the copy instead (measured: another score for
   14 of 126 such pictures, another margin for 30).

10. **A QR Code with one of its three finder patterns out of sight is read
   from the two others, after everything else.** A sticker, a torn corner, a
   reflection or the edge of the picture hides one, and three are what a grid
   is found by. A scan that plans S4 (`deep` on: the `full` profile) looks for
   these codes once everything else is done but the looks of properties 11 and 12, the
   second look of property 6 and the score after it among the rest. It looks
   at two images at most, each of a pass that left finder patterns in no QR
   Code read (property 6): the first that a second look could have been at,
   then the one that it is at. In each, it goes on when two of these patterns
   or more still lie in no QR-family symbol read. `qr_grid` takes them in the bitmap of the first
   threshold (property 6), the 8 largest at most, and tries them two by two,
   the third one at the corner, beside it or below it.

   Nothing waits for this look: it takes the time that is left, does not
   start past the deadline, and ends there. What it looks at is counted as
   well, 4,194,304 pixels an image at most, so that it ends on a page of
   patterns whatever the time left. A scan whose codes hold all the patterns
   but one pays nothing for it. Its reads are published after all the others,
   the QR family first as ever, and one of a content that the walk withheld
   (§ Acceptance) in the place of the read withheld: only a scan whose first
   detection becomes another one is scored then, or again. They and its time
   count with the stage of the image in `trace.stages[]`.

   The two patterns give the place of the grid. Its size is what their
   timing pattern counts when they share a side, and otherwise the size
   whose two timing patterns stand best where it puts them. The alignment
   patterns met on the way, the nearest first, correct the place. Nothing is
   asked of the pattern out of sight. The rest is held to more than in a
   grid that three patterns place:
   - at most one in seven of the modules of each timing pattern is of the
     wrong color;
   - the format information is the copy that lies away from the pattern out
     of sight, within three wrong bits, and no other;
   - from version 7 on, the version information reads, and names the size of
     the grid;
   - the correction margin of the read (§ Acceptance, rule 1) is zero or
     more, and the read holds one byte at least: a regular drawing that
     repeats a mask is a grid of zeros, which verifies and holds nothing.

   A grid that fails gives no read, no refusal and nothing to S5. The two
   patterns of one that reads are of no other. The quiet zone is not asked
   for: a printed code that lost a corner has often lost its margin too.

   No attempt of a walk looks for these codes, nor do the small copy
   (property 9), the confirmations (§ Acceptance, rule 2) and the probes
   (property 7): a stress test passes when a reader that needs the three
   patterns passes it, so a code read this way often scores low.

   The report is that of any read of `qr_grid`: the four `corners` are those
   of the whole grid, the corner out of sight included, which can lie past
   the edge of the image.

11. **A QR Code too small or too blurred to be cut in black and white is read
   from its light, when nothing else was.** Every other reader paints an
   image black and white, then looks for a symbol in it. Where a module takes
   a pixel or two, or where its light runs into the modules around it, many
   modules have no pixel of their own color left, and no threshold gives it
   back. A scan that plans S4 (`deep` on: the `full` profile), that may read
   QR Codes and that has read nothing at all, but for barcodes on a slant
   (property 13), looks for these codes last, at the working plane, whose light
   it keeps. A scan with another read pays nothing for it, and leaves such a code
   beside the one it read.

   This look too takes the time that is left, does not start past the
   deadline and ends there, or when the scan is cancelled. In a transparent
   picture it is at the image over the first background, the one that a scan
   without a read keeps. What it tries is
   counted, whatever the image shows, in the working plane and in each copy
   of it half as large as the one before, down to 20 pixels:
   - *finder patterns*, 64 at most, the first ones from the top. Along a row,
     the light turns at distances of about 1:1:3:1:1, and along the column
     through the middle of these too, with modules of about the same size. Each turn is placed in fractions of a pixel, where the light
     passes halfway to the next one. A module takes 0.8 to 4 pixels: a code
     of larger ones is found in a copy. Around the middle the light line is
     lighter than the middle in seven of eight directions;
   - *codes*, 64 at most: three patterns alike, two of them as far from the
     third and at about a right angle. The two timing patterns say which of
     three sizes the code has. At least 60 % of their modules must stand out
     from their neighbors the right way;
   - *places*: the grid is laid where the modules with the same color in every
     code of that size stand best, the finder, timing and alignment patterns.
     The light of these modules must follow their color (a correlation of 0.5
     or more). The look at a copy ends with the eighth grid that does not;
   - *reads*: these modules say what the blur did to the light, so how to undo
     it. The weights that give each its color back, from its light and that
     of the 24 modules around it (least squares), color the others. A grid
     that does not read is colored once more by the weights that all of its
     modules give. The look at a copy ends with the fourth grid that reads
     neither time.

   A grid reads as any other of `qr_grid`: its codewords verify, with a
   correction margin of zero or more (§ Acceptance, rule 1), and it holds one
   byte at least. One that fails gives no read, no refusal and nothing to S5.
   The look ends with the first copy where a grid reads, and reads the other
   codes of that copy too; a finder pattern is of one code only.

   The scan is scored after this look when it reads, for the first time then.
   Its time and its reads count with the direct stage of the first walk in
   `trace.stages[]`, the one that sees the same image. The small copy
   (property 9), the confirmations and the probes do not look for these
   codes, so one read this way often scores low. A light code on a dark ground
   is not looked for, nor is one bent far from a plane.

12. **A code too fine for the working plane of a large picture is read in the
   picture itself, where the plane shows it.** Every stage reads the image at
   `max_engine_side` pixels a side at most. A small code in a large photograph
   can have modules of a pixel and a half there: the plane still shows that a
   code is drawn, and no longer what it says. A scan that plans S2 and S4
   (`direct` and `deep` on: the `full` profile), at an image larger than its
   working plane, takes one more look when everything else is done, that of
   property 11 included. It names places on the plane, outside the codes read:
   - *around a finder pattern* of modules of 3 pixels of the plane at most, 32
     of its modules on each side of its middle: one that `qr_grid` found in the
     working plane and left in no code read (property 6), or one that a row in
     two crosses as property 2 has it. They are read for the QR family;
   - *bars*, as property 2 tells them from print, of 12 changes of light or
     more in 64 pixels of the plane, with 64 pixels of ground at both ends. They
     are read for the other symbologies. No bars are looked for where a code was
     read at a place that no reader measured.

   Places of one kind that meet are one. Each is read once, those around finder
   patterns first and the smallest first in each kind, in the pixels of the
   image, with the QR-family symbols already read painted over. Where the image
   is more than twice as large as the plane, the part is reduced to twice the
   plane's scale. The parts read hold 1,048,576 pixels between them at most, and
   one that would take more than what is left is not read, so a large sheet of
   small codes close together, which is one place, gains nothing. That count
   bounds the look whatever the image shows; it does not start past the deadline
   either, no part is read after it, and a scan cancelled while a part is read
   gives no report. The `formats` option holds for both kinds.

   A read of a part is one of any attempt: the same refusals, the same
   acceptance, and geometry in the pixels of the original image. The look has
   four confirmation decodes of its own at most (§ Acceptance), each at three
   quarters of the size of its part, which that count leaves out. A piece of an
   ITF can be published from a part as from any other image (§ Acceptance,
   rule 3). The look adds codes, copies of a code already read, the place of one
   that had none, and readers of one; when what it reads would withhold a content
   that was published, all of it is left out. The scan is scored after it only
   when its first detection becomes another one. Its time and its reads count
   with the direct stage in `trace.stages[]`, or with the first stage of a walk
   that had none. A scan at an image no larger than the plane has no such look,
   and one whose plane shows no such place pays for the question alone.

   What the plane does not show is not looked for: a Data Matrix, an Aztec or a
   MaxiCode symbol too fine for it, bars that no row and no column of the plane
   crosses from end to end, a QR Code whose finder patterns the plane blurs,
   which happens more and more often under a pixel and a half a module. The
   rows look for finder patterns that are dark on light: beside a code that was
   read, a light QR Code on a dark ground opens no part. A QR Code of version 14
   or more, 73 modules a side and up, is wider than the part around each of its
   finder patterns, and these parts do not meet: it is rarely read this way.

13. **A barcode on a slant is read along its own bars.** The linear readers
   follow the rows and the columns of an image. Bars turned away from both are
   read as long as one of these lines still crosses every one of them, so up to
   a turn that the height of the bars decides: past it no line of the image
   holds the whole symbol, however sharp the picture. A walk that plans S2
   (`direct` on: every profile) therefore asks its working plane where bars are
   laid on a slant and which way, and reads them that way.

   It asks:
   - in every profile, after S2, when S1 and S2 have read nothing;
   - in a walk that goes on past the direct stage (`enhance` or `deep` on:
     `full` and `fast`), when S1 or S2 has read codes, after the passes of
     property 2: another code can lie on a slant beside them;
   - in every profile when one of these codes is an ITF: a line that leaves the
     bars of a turned one by their side can read a part of its number
     (§ Acceptance, rule 3).

   It does not ask where a code was read at a place that no reader measured,
   for the bars of that one would be taken for another's, nor when `formats`
   names none of the symbologies below. `frame` thus leaves a barcode on a slant
   beside another code to the next picture. Past the deadline no place is read,
   and the report says so (`trace.budget_exhausted`) where the plane shows one: a
   walk that has nothing to read here is not cut for it.

   - *Where bars lie.* The plane is cut in squares of 16 pixels a side, and one
     row in two of each is looked at. A square counts when its light changes
     enough, and more than three quarters of it along one direction: across the
     bars.
     Squares that change one way, within fifteen degrees, and lie two squares
     apart at most are one place, of four squares or more. A place within two
     degrees of the rows or the columns is left to them, and so is one within six
     whose bars are high enough: a row that crosses them all goes down half of
     their height at most. So is one that a code already read stands in: between
     its first bar and its last is the middle of the outline of a matrix code, or
     that of a line over two thirds of its bars, an ITF apart. The ground kept past
     the bars is no part of them: a code can stand there. The 32 largest are kept.
   - *Whether they are a barcode.* Boards, blinds, cloth and print change one
     way too. Of seven lines laid across the place, two must cross the same
     bars, which start and end alike on both and change two times in three at
     the same places: twenty changes of light or more, some bars or some spaces
     half as wide again as others, and at each end a light space three and a
     half times as wide as the mean of the twelve bars and spaces beside it. The
     edge of the picture can cut one of these two.
   - *The read.* The pixels of the place are taken from the picture itself, or
     from the working plane when it shows them as large, along that direction, at
     twice the scale of that plane at most, and each is the mean of those one
     module above and below it: along the bars
     that takes the noise and leaves the edges. Past the edge of the picture
     stands the darkest of them, for light there would close a symbol that the
     edge cuts in one of its spaces. The place is then read for EAN-13, EAN-8,
     UPC-A, UPC-E, Code 128, Code 39, Code 93, Codabar, ITF and Telepen: once at
     that size, and once at twice that size where a module is under three
     pixels. Its rows are read, and not its columns, which run along the bars,
     nor its opposite, for the light spaces above say that the bars are dark.
     When neither size gives a read and the walk plans S3, two transforms of
     that stage follow, its threshold and its contrast stretch.
     The places are read the largest first, and hold 1,048,576 pixels between
     them at most, every read of each counted: a place that would take more than
     16/25 of what is left is read smaller, and a read that would take more than
     what is left is left out. That count bounds the look whatever the image
     shows.
   - *A part of the bars.* The readers of EAN and UPC ask for three modules of
     light around a symbol, and an ITF has as much between two of its bars. A
     read of one of the four whose line lies in the bars that two of the seven
     lines crossed, and which go on past it by more than one of its digits, is
     refused.
   - *An ITF.* It has no check digit and no fixed length, so a part of one, or a
     blurred one read wrong, looks as good as the whole. Here it is given on two
     conditions more. Two of the seven lines crossed the bars it is read on, and
     its line runs over all of them, from the first to the last, the width of
     one of its digits more or less. And two sizes of its place agree on the
     number, one a quarter larger than the other at least, as for the
     symbologies that wait for an independent confirmation (§ Acceptance, rule
     2), or a read of S1 or S2 does. The size that is missing is three quarters
     of the place, then twice the place, and three times the place where twice
     it was read already. That tells a part from the whole, not a worn symbol
     from a sound one: a bar printed too wide or too narrow can give another
     digit at both sizes, as it can to a row of an upright ITF.

   - *The light of its bars.* An EAN-13, a UPC-A, an EAN-8, a UPC-E or a Code
     128 explains its row as one read without a quiet zone does: when its modules
     leave more than 10 % of the variation of the row, it is refused (§ Acceptance,
     rule 3). On a round product the bars come nearer to each other toward one
     end. Where the modules leave more than that laid evenly between the two ends,
     the middle of the symbol is looked for up to six modules to each side.

   Such a read is one of any attempt: the same refusals, the same acceptance,
   and geometry in the pixels of the original image.
   Each place has four confirmation decodes of its own at most (§ Acceptance),
   at three quarters of the size it is read at, which the count leaves out. The
   look adds codes, and copies of one already read; the only reads it takes away
   are the part of an ITF and a symbol across another (§ Acceptance, rule 3).
   When what it reads would withhold another content that was published, all of
   it is left out. A read of it ends no walk: when S1 and S2 gave nothing, what
   it reads waits for the end of the walk and counts for nothing until then. S3,
   S4 and S5 run as they would have, and so do the small copy (property 9), the
   second looks (properties 6 and 10 to 12) and the walk over the opposite
   background of a transparent picture, which publishes it too: another code of
   the picture is not lost to it. Its time and its reads count with the direct
   stage in `trace.stages[]`.

   What it does not read: the DataBar family, which is read as far as rows and
   columns cross it; light bars on a dark ground; a symbol whose quiet zone the
   edge of the picture cuts; bars that turn along the symbol, on a bottle or a
   crumpled bag; bars that fill too few of these squares, lower than some 20
   pixels of the working plane; and a sheet of many small labels on one slant
   close together, which is one place, read smaller than it is when it is larger
   than the count.

14. **A QR Code on a label darker than the paper around it is counted.** Every
   reader cuts dark from light by the light around a pixel. Beside a label that
   is not white, that light is the paper's: the label's own margin comes out as
   dark as its ink, the frames of its finder patterns melt into it, and no reader
   finds a whole pattern there. A label of about half the light of the
   paper is always lost so, and one of two thirds of it is lost at some sizes. A
   walk that read nothing goes on to the stages that would show it; one that read
   the same code on a white label has stopped. So a scan that has read something,
   in every profile that plans S2, asks its working plane for such codes, after
   every stage, every judgment and the looks of properties 6, 10 and 11, and
   before the one of property 12.

   - *What it asks.* A finder pattern says by itself what its ink and its ground
     are: the ring between its middle and its frame is ground, whatever lies
     around the label. One row in five is followed from each turn of its light to
     the next, 40 grey levels apart or more, and five turns in a row that stand 1,
     1, 3, 1 and 1 modules wide at the level between that ring and that middle are
     a finder pattern when the column, the diagonals and the rows beside agree
     (property 2). A large one is asked for on fewer of these rows, as many as
     cross a small one. Either can be the lighter: a light code on a label lighter
     than a dark paper is lost the same way. Those inside the outline of a QR Code
     already read do not count.
   - *What shows a code.* Three of them at the corners of a square, of modules of
     about one size and of an ink that is the darker on each or the lighter on
     each, and a timing pattern from the one at the corner to one of the two
     others, on the side of the third: light and dark in turn, one module each,
     4n + 3 of them. Print and a logo have no such line. A pattern is of one code,
     first of one that shows both its timing patterns: patterns of two labels that
     touch can stand in a square too, and a row of data look like one of them. A
     code whose middle lies in the outline of one already read, or the reverse, is
     that one, a few modules off.
   - *The read.* `full` and `fast` (`enhance` or `deep` on) draw these codes in one
     image of the size of the plane or smaller, each with four modules around it,
     in black on white at the contrast it has on its own label, and nothing else in
     it. That image is read once for the QR-family symbologies the scan looks for,
     as an attempt past every other, and a second one with the codes of a light
     ink. There is no count of grounds: each code brings its own. A code is one
     only when a reader reads it, so two codes that differ by one character stay
     two contents, and a copy lies where its own modules are.
   - *What is said.* A code that shows and that no reader has read can be one more
     copy: the report then says that it can lack one
     (`trace.saturation.occurrences`). `frame` asks and does not read, so it says
     that of every code that shows; the next picture of a camera is its second
     look. Three marks between two patterns make a side of 17 modules, which no QR
     Code has. Blur can leave a small code no more, so it is read all the same, and
     nothing is said of it: a drawing with three eyes can look like this.
   - *What bounds it.* The comparisons are bounded, by counts and not by the time,
     so an unbounded scan answers the same on every machine. At most 96 finder
     patterns outside the codes read are compared, the smallest squares first, and
     no line between two of them is asked once 65,536 places were looked at on such
     lines. A page with more can show a code that was not looked for: the report
     says that it can lack one there too. A cancelled scan stops there. Past the
     deadline the question ends once what looks like a finder pattern on its rows
     has added up to 393,216 pixels, from ring to ring and 24 more for each, and the
     read it calls for is a planned unit. Where the deadline ends the one or
     prevents the other the report says that it was cut (`trace.budget_exhausted`),
     and says that it can lack a copy only where a code was seen.

   It adds codes and takes none away, and its time and its reads count with the
   direct stage. A page that shows no such code pays for the question and for
   nothing else, and a page where nothing was read does not pay for it.

   What it does not find: a code with a finder pattern or both timing patterns out
   of sight, a Micro QR or an rMQR Code, a code whose modules are under two pixels
   of the working plane, or under four when it lies near a diagonal, some turned
   ones of modules under two and a half, one that is less than 40 grey levels from
   its ground, one so blurred, by some four tenths of a module or more, or under so
   much grain that its timing pattern no longer changes at each module, and any
   symbol that is not of the QR family: a barcode or a Data Matrix on such a label
   is read as far as before.
   Nor does it ask a page where a QR Code was read at a place no reader measured:
   it could not tell that code from one more. None of these is said either.

## Acceptance

Every read the walk collects is weighed over the whole walk before it may
settle a stage, stop S5 or be published. A held read stays in the walk: it
protects reads it agrees with.

1. **Correction margin.** A read's margin is that of its own received
   word, when the scanner error-corrected that word itself (the `qr_grid`
   grid, the re-read, S5): the least, over its blocks, of
   ⌊(npar − p − f)/2⌋ − e, with p from ISO/IEC 18004 Table 9, f erasures
   and e errors. A content — the reads
   of its symbology whose accounts agree — is refused when at least one of
   its reads has a known margin and every known margin is negative; its
   reads of unknown margin share the refusal. One read with a margin of
   zero or more admits the content. Only QR Code (Model 2) reads ever have
   a known margin, so this rule never refuses a content without one: every
   Micro QR, rMQR and non-QR content, and a QR Code content without a
   measured word. Errors alone reach a
   negative margin only on v1-L (more than 2 errors), v1-M and v2-L (more
   than 4). A margin of zero or more does not prove the correction right:
   a word miscorrected within the reserve is admitted (when the score
   measures that stream, a block whose errors spent all its parity
   codewords raises `low_correction_margin`, 06-hints.md — which on
   version 1, v2-L and v3-L no errors-only correction within the reserve
   does, 04-score.md § Synthetic UEC). The grid of a `qr_grid` read with a
   negative margin is offered to S5 like a grid that was not read.
2. **Independent confirmation.** A read of UPC-E, DataBar, DataBar
   Limited, DataBar Expanded, or PDF417 at error-correction level 0, 1 or
   none waits until a read of the same symbology and bytes was made on a
   plane whose longest side differs from its own by a factor of 1.25 or
   more (the transforms and colour channels of one plane, and an
   inverted attempt, share its size). Right after the attempt that first
   reads such a content with no confirming read yet, the scanner decodes
   that symbology alone on the attempt's plane downscaled to ⌊3L/4⌋ (L its
   longest side), once per content and at most four times per walk,
   whatever the budget left and never after cancellation; the decode is an
   attempt of its own, its time counted in the stage, its reads in no
   `detections_found`. The contents of one symbology that one attempt reads
   share their decode, and each counts as one of the four.
   The pinned decoder (`qrcode-ai-rxing` 0.10.1, like rxing 0.9.4 before
   it) permits this bounded confirmation for DataBar (RSS-14), including
   images below 640 px that the old pipeline could not confirm. A read still waiting when the walk ends is refused.
3. **A second scan line.** A read of UPC-E, EAN-8, EAN-13, UPC-A, ITF,
   Codabar, Code 128 or Telepen, a Code 39 read of up to four characters
   and a Code 93 read of one is collected only when its bytes read again
   on a second line. A longer Code 39 or Code 93 is collected as it is
   read: each of its characters is one pattern out of few, between a start
   and a stop character of their own, and none was read on the pages
   measured below that hold no code. rxing reads
   a linear symbol along one row of the attempt's image or of its quarter
   turn; the first two points of such a read lie on that row, in the
   middle of the start guard and of the end pattern: 46.5 modules apart
   for a UPC-E, 64 for an EAN-8, 92 for an EAN-13 or a UPC-A, which gives
   the module (counted as one pixel at least); the two points of an
   add-on, when rxing reads one, follow them. The points of the others lie
   about as many modules apart as their content takes: 8 a digit for an
   ITF, 11.5 a character and 22 for a Codabar, 11 a character (5.5 a digit
   when it holds digits alone) and 22 for a Code 128, 15.5 and 22 for a
   Code 39, 9 and 27 for a Code 93, 16 and 48 for a Telepen; those of a
   Codabar or of a Telepen are the edges of its bars, measured on the row
   and not published. The scanner decodes the
   read's symbology alone on up to four second lines, in this order, each
   pass ended at the first read of the same bytes, and stops at the first
   line that gives one. The lines of a read made on the inverted view of
   the image (light bars on a dark ground) are photometrically inverted and
   decoded; one that does not give the same bytes so is decoded once more
   on the view that made the read:
   - the two bands beside the row, one on each side: along it, from
     fourteen modules (twenty-four for a symbol of any length) before the
     first point to as many past the
     second; across it, the rows from three to eight modules away;
   - the row turned about the middle of its two points, one way then the
     other, by 0.105 pixel across per pixel along (six degrees): the
     turned row and the rows up to one module on either side of it, over
     the same pixels along, the edge of the image standing for what a
     turned row would read past it.

   With no such line, or when the read's first two points lie on no row of
   the image or of its quarter turn, the read is refused before rule 2
   weighs it: it confirms nothing, settles nothing, and it still counts in
   its stage's `detections_found`. This is asked of every such read, those
   of the confirmation decodes of rule 2 included, whatever the budget left
   (02-profiles.md § Budget semantics); once the scan is cancelled no line
   is looked for and the read is not kept. The bars of a linear symbol are
   many modules tall, so every row across them reads the same digits. A
   row across round or heart-shaped modules can read alike on the two
   sides of a module, so the bands start some way from the row: three
   modules of the read, for every symbology. That start is a measured
   choice, not a bound. No width of a matrix module follows from the bars
   of the read (a row can cross the two lobes of one heart and read two
   bars there), so nothing proves that a band never holds the other side
   of the module the row crossed. Measured on 1,400 synthetic QR Codes
   drawn with heart-shaped modules (full profile, no budget): a start at
   three modules refuses every UPC-E, EAN-8, EAN-13 and UPC-A read out of
   the modules, as a start at the symbol's modules over its bars (67/22
   for an EAN-8, 95/30 for an EAN-13 or a UPC-A) does, and on the real
   symbols measured below it loses 29 renders of each EAN-8, EAN-13 and
   UPC-A where the later start loses 36: it keeps bars six modules tall.
   Fourteen
   modules along are half the end pattern, the quiet zone the reader
   requires after it, and five modules for a symbol turned from the rows,
   which slides along them from one row to the next. A straight row
   crosses every bar of a turned symbol over a height that shrinks with
   the turn, and over none three modules from the row that read it once
   that height is under six modules (bars 12 modules tall turned 10
   degrees, 20 modules tall turned 20): such a symbol holds the row turned
   toward its bars. Across a QR Code the turned row ends more than two and
   a half of the read's modules from the first; that it then reads none of
   the digits found in the modules is measured, as for the bands, not
   derived. The digits rxing reads out of one row across a QR
   Code drawn with heart-shaped or round modules (the eight of a UPC-E or
   an EAN-8, the thirteen of an EAN-13) read on that row, at most on the
   other side of the same modules too, but at every scale of the image:
   rule 2 confirmed the UPC-E ones, and an EAN-8 or EAN-13 read needs no
   confirmation. The report held the digits inside the QR Code or, where no
   reader had found the QR Code yet, the digits in its place, the walk
   having ended on them. Known loss: an upright symbol with very short
   bars, read on one row only. Measured on clean renders of an EAN-8, an
   EAN-13 and a UPC-A against a build without the rule, 658 renders of
   each: bars 1 to 12, 20, 40 and 69 modules tall, turned 0 to 25 degrees,
   in the middle of the image and off its middle row, upside down and on
   their side, at 1.5 to 12 px per module. Read at mid-height (the symbol
   in the middle of its image), bars five modules tall or less are refused
   and six or more are read, except at 1.5 px per module, where six are
   refused too; read at the edge of its bars (the symbol off the middle
   row), bars three modules tall or less are refused and four or more are
   read. Those 29 renders of each symbology are the only ones lost: every
   other render read without the rule is read with it. Measured the same
   way at 4 to 12 px per module, a UPC-E loses bars five modules tall or
   less at mid-height and three or less at its edge. An ITF, a Codabar, a
   Code 128 or a Telepen, a Code 39 of up to four characters and a Code 93
   of one lose such bars too: it follows from the bands, and was not measured
   on them. The rule also refuses
   a wrong read: 18 renders of the UPC-A, turned about ten degrees, that
   the build without it read as an EAN-8 of other digits read as nothing.
   Blurred, compressed and noisy captures were not measured with these
   renders; the pages measured below hold them.

   Six more things belong to the rule.

   **Small bars.** Under three pixels a module, a row often reads by the
   luck of where its pixels fall, and no row beside it does. When none of
   the four lines reads anything in the symbology of the read, two more
   rows are read: the mean of the rows of each band, laid with the turn
   that makes it the most alike to the scan line (from −0.32 to 0.32 pixel
   along per pixel across, by steps of 0.04). Where these read nothing
   either, a Codabar of more than three characters, a Code 39, a Code 93
   or a Code 128 of more than one is kept all the same when the attempt's
   image is no reduction of the scanned one and one of the two means is the
   light of its own row: a correlation of 0.85 or more, 0.9 for a Code 39
   of up to four characters and for a Code 93 of one, from ten modules
   before the first point to ten past the second. A Code 128 of one
   character is not asked: the second character of a longer symbol can be
   the check character of the first, and a row that leaves the bars by
   their edge there reads the first alone. Nor are the other symbologies:
   their false reads are true bars read wrong, which lie beside the row as
   those of a true read do.

   **The rows that follow.** rxing returns the first row that reads. The
   scanner goes on past a read the rule refuses, on the same row without
   that symbology and then on the next rows, so that a false read does not
   hide the symbol beside it. The 32nd refused read of one pass over an
   image, its regions counted together, ends the rows it was made on, and
   so does every read after it, as rxing's does. On the pages measured
   below, on 938 pictures, 598 of them photographs, and on 100 pages of
   many small codes, a count of 23 or more loses no code that is read
   without one. A row that reads the content of a refused one again, along
   the same bars (turned at most 0.5 pixel along per pixel across), is a
   second line of it when it lies three modules or more from the first
   refused one, and says nothing new when it lies nearer; a content of up
   to three characters (four for a Code 39, one for a Code 93 or a Code
   128) is not kept on the word of another row. Its own second lines are
   looked for again on a row eight modules or more from those already
   asked, three times in all: a damaged row does not speak for the whole
   symbol. In one pass of the reader, second lines are looked for of eight
   refused contents of a symbology at most; past them the rows alone
   answer, and a short content is refused. When no row gives a read the
   rule keeps, the read whose light lies on beside its row comes back
   before one the rule refuses, whichever row came first.

   **The light of the row.** An EAN-13, a UPC-A, an EAN-8 or a UPC-E can be
   read wrong on every one of its rows: the digits 1 and 7, and 2 and 8,
   have the same four widths but for one module moved from each bar to the
   space beside it, and two or three such changes can leave the check digit
   right. The scanner lays the modules of the number read along its row and
   explains the light of each by an even light, an even dark, a slope, and
   what a module takes from a neighbour of the other colour. When the digit
   that explains each seven modules best makes another number with a right
   check digit, and that number leaves less than half of the light the
   number read leaves unexplained, the read is refused. More is asked of an
   EAN-13, a UPC-A or an EAN-8 that leaves more than 5 % of its row's
   variation unexplained. Less than nine tenths of what it leaves is enough
   where that is 30 % or less: a symbol lies there, and bars under two
   pixels a module can give four or five digits wrong, the light of such a
   row being far from either number. The modules are laid from the whole
   number read, from its digits other than 1, 2, 7 and 8, and, for such a
   read, from its guards and the edges of its digits, which are the same for
   every number. Its modules are laid from the other end of the row too,
   where the digits may make the number drawn: small bars let a reader take
   the right half of an EAN-13, read from its end, for the left half of
   another number. An EAN-13, a UPC-A or an EAN-8 read on a copy as large as
   the working plane (cut in black and white, stretched, inverted, a color)
   is also held to the light of the plane, for another number alone: the
   copy has lost the light that tells. After sixteen rows that read one
   number along the same bars and are refused so, the others that read it
   there are refused without being looked at. Refused too is an EAN-8 or a
   UPC-E whose own modules leave more than 30 % of its row's variation
   unexplained: eight digits found in the middle of a longer symbol, or in
   the bars of a DataBar, which give the same ones on every row and at every
   size. The other number is not published. A UPC-E is asked less than the
   three others: it is published once two sizes read it, and a wrong one
   asks for the look at another size that gives the right one.

   A Code 128 is asked the same question about its characters. Where a
   module is under two pixels, or where bars are printed wide or thin, a row
   can give other characters whose check character is right, and another row
   can give them again or lie beside it with the same light. The scanner lays
   the modules of the characters read along the row and takes the one that
   explains each eleven modules best. The read is refused when those
   characters make another symbol, with a start character and a right check
   character, that leaves less than half of the light the characters read
   leave unexplained. Where these explain all but 1 % of the row's variation,
   nothing more is asked. The question does not settle every misread: where
   the light lies as near to the characters read as to those drawn, or where
   the ones that explain it best make no symbol, the read stays.

   **The bars beside a short symbol.** The readers ask for three modules
   of light past a guard, and the spaces of a UPC-A are up to four wide:
   eight of its digits can lie between two such spaces and have a right
   check digit, with all of the light of an EAN-8. Where the UPC-A is
   whole it is read, and holds them. Where the picture cuts it, only the
   bars beside them tell. An EAN-8 or a UPC-E is refused when its row
   shows other bars less than six modules past one of its ends and no
   light six modules wide from there to the edge of the picture, or such
   bars at one end and a quiet zone at neither. Bars that a quiet zone
   parts from the edge refuse nothing when the other end has its own: a
   line drawn beside a label is no part of its symbol. A quiet zone found
   at one end alone must hold on the two rows three modules beside too,
   for a row that runs off the ends of the bars of a UPC-A finds light
   past the last bar it crosses; and then the read is refused when its
   own modules leave more than 10 % of its row's variation unexplained,
   for up to the first bars of its ninth digit a UPC-A has as many bars,
   spaces and modules as an EAN-8. So is one with a quiet zone at neither
   end. Known losses: an EAN-8 or a UPC-E printed that near to other bars
   at both ends, or at one end when those bars reach the edge of the
   picture without a light six modules wide.

   **The left half of an EAN-13.** Up to the first bar past its middle
   guard, an EAN-13 has the bars of a UPC-E of number system 1, whose
   sets say the check digit as those of an EAN-13 say its first digit:
   the check digit is right for one EAN-13 in ten. Where a tag, a finger
   or a tear hides a right corner of a label, or where a row leaves a
   turned label by its corner, rows hold that half alone, with light
   after it, and so do the rows beside them. A UPC-E of number system 1
   is therefore followed from its row to the rows on both sides, two
   modules apart, to where its bars end: as long as a row has the light
   of its own (a correlation of 0.6 at least over its bars, slid by half
   a module per module at most). It is refused when two rows that follow
   each other show a bar from one to five and a half modules past its
   last one, both with the same light there (a correlation of 0.6 at
   least). Refused, it leaves the walk to look for the EAN-13. Known
   limits: where every row of the label is hidden so, nothing in the
   picture says that the UPC-E is half of another number, and it is
   published; and a UPC-E of number system 1 with other bars that near
   to its last one is refused, and now and then one with a digit printed
   there, where GS1 asks for light.

   **A symbol cropped to its bars.** The readers of an EAN-13, a UPC-A, an
   EAN-8 and a UPC-E ask for light before the first bar and past the last,
   which a picture cropped to the bars does not hold. A row of the whole
   picture, or of its quarter turn, that gives no read the rule keeps is
   read once more with light added, where the edge of the picture cuts the
   quiet zone of one whole symbol and nowhere else. From an edge with less
   than six modules of light before the first bar to the first light six
   modules wide, or to the other edge, the row holds as many bars and
   spaces as the symbol does: 59 for an EAN-13 or a UPC-A, 43 for an
   EAN-8, 33 for a UPC-E. Six is a module less than the narrowest quiet
   zone of the family, for bars printed wide, and two more than its widest
   space. With one bar fewer or one more nothing is added: a reader given
   light around what is left of a symbol the picture cuts looks for the
   guards further along the row, past the bars it has no use for, and what
   is left of a UPC-A can be eight digits with a right check digit. Two
   symbols cut at the right place still have the very bars of another, and
   those are not read:
   - an EAN-8 and a UPC-E need a quiet zone of their own, six modules of
     light, at one end at least. The bars of both are found inside a longer
     symbol that the picture cuts at both ends; an EAN-13 and a UPC-A, the
     longest of the family, read with an edge at each end;
   - a UPC-E of number system 1 is not read without both quiet zones: up to
     the first bar past its middle guard, an EAN-13 has the bars of one.

   Such a read is held to the rule as the others are, with three
   differences. Its second lines are given the same light, and only a line
   read that way agrees with it. They are the two bands: a row that runs
   off the ends of the bars has light past its last bar that is no quiet
   zone, and so has a line turned beside it, while a row parallel to the
   first and three modules from it leaves them six modules or more further
   along, past a space of four at most. And it is refused when its own
   modules leave more than 10 % of its row's variation unexplained, for
   the four symbologies. Known losses: an EAN-8 or a UPC-E cropped at both
   ends, and a cropped symbol in a picture that also holds a code of
   another kind, whose regions are parts of the picture.

   **A part of an ITF.** An ITF ends in two bars and a space that its own digits
   can draw. A row that leaves the bars of a turned one by their side can read
   its first digits, or its last, as a whole number, and the rows beside it read
   them again. The short number is refused when the walk also reads a longer ITF,
   along its bars (property 13) or on another row, that holds these digits, and
   when every line of the short one runs over the bars of these very digits, from
   where they start to where they end, within a tenth of the length of the long
   one. A short number that was read at another place too is a symbol of its own
   and stays. So does a short label printed under a long one, its digits below the
   same digits. A distance does not tell the two apart, for the bars of one symbol
   can be higher than it is long. The pixels between the two lines do, as they tell
   two copies of one content (01-report.md § Occurrences): the bars go on from one
   line to the other, or are lost on the way over 4 pixels or more and 8 % of the
   length of the short one. They are asked when the reads are published, for 256
   comparisons at most. While the walk goes on, past that count, and where the
   light tells nothing, the short number is refused no further from the line of the
   long one than that one is long.

   **A symbol across another.** A row that crosses some of the bars of a turned
   EAN-13 can read a UPC-E there. Two printed symbols do not lie on each other: a
   linear read is refused when each of its lines crosses, on a slant of 2° to
   88°, the line of another content that was read, stands confirmed, and is half
   as long again or more. A read that is itself a part of a longer ITF refuses
   nothing: the row it was read on crosses the line of the whole one, and would
   take that away too.

   **What it was measured on.** Synthetic pages in random settings (one or
   two linear symbols of the symbologies above but Telepen, 1.25 to 6 px
   per module, turned up to 15 degrees or a quarter or half turn, blurred,
   noisy, low contrast, alone or on a textured page), none of which was
   used to choose a value, but the count of refused reads: 8,000 pages that
   hold 11,930 codes, and 3,000 that hold none. Against a build without
   these additions, codes nobody drew went from 142 to 8 on the first and
   from 74 to 0 on the second, and codes read from 8,135 to 8,295: 226
   newly read and 66 (0.8 %) no longer read. The loss is of small bars,
   9.6 % of the codes read at 1.25 px per module, 1.6 % at 1.5 and 1.75,
   1.0 % at 2 and 2.25, 0.4 % from 2.5 up, and of ITF first: 2.6 % of them,
   0.8 % of the Code 128 and of the EAN-8, 0.7 % of the Codabar and of the
   Code 39, 0.6 % of the EAN-13 and UPC-A, 0.4 % of the UPC-E, 0.1 % of the
   Code 93. On 4,000 of these pages photometrically inverted, 5,930 codes,
   the `frame` profile went from 2,908 codes read to 3,108, 19 no longer
   read, and `fast` from 3,862 to 3,983, 43 no longer read; codes nobody
   drew went from 51 to 3 and from 88 to 4. The light beside the row cannot give the ITF back: a part of one,
   cut where the row leaves its bars, lies beside its row as a whole one
   does, and the reader checks no digit that would tell them apart.
   Score cells and envelope probes (property 7) ask whether a published
   content still reads, and do not apply this rule.

## S5 — the erasure rescue (what `engines: ["rescue"]` means)

Trigger: S1–S4 published no detection (refused, withheld and held reads do
not count), but the scanner found a grid + its format info on at least one attempt
and read nothing from it. Up to 4 candidates are kept, in the
order they were found: a candidate with the version, EC level, mask,
polarity and orientation of a kept one is a duplicate only at the same
place (the centre of either grid inside the other's box) — an
identically damaged twin elsewhere is another candidate. Candidates are
tried in order, skipping a place already rescued, so that each distinct
place can be rescued.

Per candidate:

1. **Unmask + de-interleave** the sampled bitstream (ISO 18004 §8.6 —
   exact gather, not the quirc round-slip).
2. **Per-codeword confidence**: worst |sample − threshold| margin over the
   codeword's 8 modules, sampled at module centers through the detection
   homography (center-submodule idea: Halftone QR, Chu et al. 2013).
3. **Erasure marking**: lowest-margin codewords (< 0.30 of half-span)
   become erasures, at most npar − p − 2 per block (p in step 5).
4. **Errors-and-erasures RS** (Forney 1965): erasure locator Γ, modified
   syndromes Ξ = S·Γ (Berlekamp-Massey on the e-shifted Ξ), combined
   locator Ψ = Λ·Γ, Chien roots, b=0 Forney magnitudes.
5. **Hard verification**: corrected blocks must re-check to ZERO syndromes
   AND the bitstream must parse as a structurally valid mode-segment stream
   under 01-report § Content (§ Refused streams). Per block, with t errors
   located, f erasures used and npar parity codewords, the scanner's guard
   is 2t + f + p ≤ npar, where p is the misdecode-protection count of
   ISO/IEC 18004:2015 Table 9 (3 on v1-L, 2 on v1-M and v2-L, 1 on v1-Q,
   v1-H and v3-L, 0 elsewhere); a block corrected with erasures must also
   leave two more parity codewords unspent: 2t + f + p + 2 ≤ npar. These
   two spare codewords are this scanner's choice, not a value taken from
   ISO/IEC 18004. A block damaged past what it can correct still passes
   them about once in 65 536 (2⁻¹⁶ per block): the rescue is
   refusal-biased, not infallible.

Measured yield (v5-H, centered gray disk): engines die past 20% radius;
rescue decodes through 30% (≈2.2× the occlusion area) — the
logo-over-center artistic class.

Cost: rescue work is per-candidate and bounded; it adds nothing to scans
that decode normally.

## Engine roles

| | rxing (zxing-cpp port; ZXing-lineage reader only when the port finds nothing) | qr_grid (ours; its search derives from quirc) | rescue (ours) |
|---|---|---|---|
| Robustness decode | ✓ (TryHarder + AlsoInverted) | ✓ (upright and mirrored grids) | S5 beyond-t recovery (Hanzi and structured-append streams are not rescued) |
| Geometry (corners) | — (points used internally) | ✓ | from the candidate |
| version/ec/mask | ec only (version and mask stated by the scanner's sampling of the image when a score is computed — 04-score.md § The correction margin) | ✓ (the orientation that verified) | ✓ |
| Raw bitstream | — (the scanner's own sampling can supply the UEC stream, same section) | ✓ (verified orientation; feeds UEC + rescue) | consumes |
| Payload bytes (`raw`) | original: port payload · fallback-reader codewords re-parsed | original | original |
| ECI designators | located by the re-read; fallback reader parsed; else presence only (`]Q2`/`]Q4`/`]Q6`) | parsed from its grid | parsed |
| Kanji / Hanzi segments | observed by the re-read or fallback reader; else the port's reading may confirm a double-byte reading (rule 1e) | parsed | parsed |
| FNC1 symbols | ✓ (`]Q3`/`]Q4` first · `]Q5`/`]Q6` second) | ✓ | ✓ |
