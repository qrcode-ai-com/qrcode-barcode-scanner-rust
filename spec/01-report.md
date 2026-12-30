# 01 · ScanReport — the wire contract

One JSON object per scan, identical shape on every surface (Rust serde,
CLI stdout, Node, WASM). Evolution is **additive only**: fields are never
renamed or removed within a major; new fields/variants may appear (parse
leniently). `None`/absent serializes as `null` on ALL surfaces (the wasm
serializer is configured `serialize_missing_as_null` to match serde_json).

```jsonc
{
  "detections": [Detection],   // empty = no QR found (a RESULT, not an error)
  "score":      Score | null,  // null when no judgment was published — § score: null
  "hints":      [Hint],        // machine-actionable, stable order (06-hints.md)
  "alpha":      AlphaReport,   // § Alpha — ABSENT (not null) for opaque inputs
  "retail":     RetailReport,  // § Retail — ABSENT (not null) unless the option asks
  "trace":      PipelineTrace, // why the scan succeeded or came back empty
  "versions":   Versions       // contract markers (spec/README.md)
}
```

Six keys are deliberately OMITTED instead of serialized as `null`, so that
reports that do not need them keep their exact bytes. Parse them as optional
keys:
- `alpha`: opaque inputs and `alpha_background: "none"` (§ Alpha);
- `retail`: the retail option is `off`, its default (§ Retail);
- `score.axes[].refined_failed_at`: no knee refinement ran (04-score.md);
- `content.eci`: no ECI designator observed (§ Content);
- `content.fnc1`: no FNC1 observed, or not reported by the symbology
  (§ Content);
- `content.symbology_identifier`: the symbology identifier is unknown
  (§ Content).

## Detection

```jsonc
{
  "symbology": "qr_code" | "micro_qr_code" | "rectangular_micro_qr_code"
             | "data_matrix" | "aztec" | "pdf417" | "maxi_code"
             | "ean13" | "ean8" | "upc_a" | "upc_e"
             | "code128" | "code39" | "code93" | "codabar" | "itf"
             | "data_bar" | "data_bar_expanded" | "telepen"
             | "data_bar_limited",
  "content": {                   // § Content
    "text":    string,           // raw decoded as charset states
    "raw":     string,           // payload bytes, base64 — QR family: ORIGINAL bytes
    "charset": "utf8" | "shift_jis" | "latin1" | "gb18030" | "eci" | "unknown",
    "eci":     [{ "designator": number, "start": number }],   // OPTIONAL KEY
    "fnc1":    "first" | "second",                            // OPTIONAL KEY
    "symbology_identifier": string                            // OPTIONAL KEY, "]Q3"
  },
  "payload":  Payload,           // typed classification — 05-payloads.md
  "corners":  [Point,Point,Point,Point] | null, // clockwise from top-left,
                                 // ORIGINAL-image pixel coords, sub-pixel
  "meta": {
    "version":  1..40 | null,    // measured, never guessed
    "ec_level": "l"|"m"|"q"|"h" | null,
    "mask":     0..7 | null,
    "modules":  number | null,   // version*4+17, derived
    "inverted": boolean | null   // light-on-dark, measured; null = no geometry
  },
  "engines": ["rxing"|"qr_grid"|"rescue", ...], // consensus surface, ≥1 entry
  "occurrences": [Occurrence, ...] // § Occurrences — where each physical copy
                                 // was measured: 1..16, earliest observed first.
                                 // Pipeline ≥ 5; ABSENT on older reports
}
```

Semantics that bite:

- **Detections are the distinct contents the scanner can tell apart**, not
  a count of physical symbols. Every read of every attempt is reconciled
  before publication (07-pipeline.md property 6): reads with the same
  symbology, `raw` and FNC1 position and compatible ECI evidence denote one
  content and become one detection, which keeps the most specific
  evidence.
  - Identical copies of a symbol are one detection; corners come from the
    first read of that detection that carries them. Where each copy was
    measured is its `occurrences` (§ Occurrences): two printed copies of one
    content are one detection with two occurrences, never two detections.
  - Reads the scanner cannot tell apart (same bytes and FNC1 position,
    declarations not located, nothing in their position to separate them)
    may collapse into one detection. A read that fits more than one
    detection and lies inside none of them, or inside several, joins none.
  - A different `raw`, a different FNC1 position or contradicting ECI
    declarations always stay separate detections, even with identical
    `text`. An EAN-13 and a QR carrying identical digits stay two.
  - No two detections of a report denote the same content (§ Comparing
    contents). At most 16 detections per report.
- **Only the QR family** (`qr_code` · `micro_qr_code` ·
  `rectangular_micro_qr_code`) can carry `meta` geometry, the UEC margin,
  the ISO 15415 card and the `rescue` engine. Other symbologies decode
  content + payload classification (all `meta` fields `null`).
- `content` is the scanner's ONE reading of the symbol's data
  (§ Content); for other charset politics, decode `raw` yourself (under
  `content.eci` when present).
- `engines: ["rescue"]` means BOTH decoders failed and the
  errors-and-erasures stage recovered the stream (07-pipeline.md §S5).
  The content passed an RS syndrome re-check — but treat any accompanying
  `low_correction_margin` hint as the distrust signal it is: with `rescue`
  among the engines, `score.uec` and that hint carry the errors-only count
  of the stream, which errors alone need not correct — a distrust marker,
  typically margin 0, not errors corrected (04-score.md § Synthetic UEC).
- `qr_grid` was `rqrr` in the reports of 0.15 and older, in `engines` and as
  the `reader` of an occurrence. The types keep that value, so they still read
  an old report; no newer report holds it. As ever, the schema to check a
  report with is the one of the version that wrote it (§ Machine-readable
  mirrors).
- `corners`/`meta.version`/`ec_level`/`mask` come from `qr_grid`, the
  scanner's reader of QR Code grids (07-pipeline.md § Engine roles), or
  from the S5 rescue candidate. A symbol that only read on a curved surface
  (07-pipeline.md property 6) carries `null` corners and `inverted`: no flat
  grid fits it, its place is in `occurrences`, and its score holds no
  structural or ISO section. It states its version, level and mask. The
  errors met on that surface are those of following it, not what the design
  leaves of the correction, so they give no `uec` margin: only a sampling
  that verifies does (below).
  `rxing` measures no geometry: a symbol only `rxing` read carries `null`
  corners, version and mask, and the EC level its decoder states —
  `ec_level` is the one `meta` field such a read fills. (Micro QR/rMQR
  decode via `rxing` only, so they carry no geometry today.) One exception,
  score_contract ≥ 6: a scan that computes a score samples its primary QR
  Code detection where it lies in the image (04-score.md § The correction
  margin). When a sampling verifies, a symbol only `rxing` read states the
  `version`, `ec_level` and `mask` that sampling verified under, and
  `modules` — beside `null` `corners` and `inverted`. It gains a `uec`
  margin and still no structural or ISO section, which need `corners`. A
  configuration that computes no score (the `frame` profile, every stress
  axis skipped) samples nothing: the same symbol keeps `null` there. For a
  symbol decoded mirrored, `ec_level` and `mask` are those of
  the orientation that decoded, and the score measures that orientation
  (04-score.md § UEC). The scanner also
  samples symbols internally (the re-read, 07-pipeline.md property 6) and
  uses every engine's corner points to keep the reads of different symbols
  apart; it publishes no re-read. What every reader measured of each copy
  is published separately, as `occurrences` (§ Occurrences, pipeline ≥ 5):
  `corners` and `meta` keep exactly the meaning above.
- **Detections are ordered QR-family first** (stable within each group) —
  the scored "primary" (`detections[0]`) is contract, not detector
  iteration order. On a flyer with a QR + a retail barcode, the QR leads.
  Only a QR Code read without its light margin, by the light rings of its
  patterns alone (07-pipeline.md property 1), comes after all the others,
  barcodes included, and leads where nothing else was read.
- **EXIF orientation is NOT applied**: decode is rotation-robust anyway
  (pinned by tests), but `corners` are in STORED pixel space — a browser
  that displays the JPEG EXIF-rotated will disagree with them.

## Content

`content` is one exact reading of a symbol's data: `raw` is the bytes;
`eci`, when present, lists the ECI designators the symbol declares and
where each takes effect; `fnc1`, when present, says the data is in GS1 mode
(`first`) or AIM application mode (`second`); `symbology_identifier`, when
present, is the symbol's ISO/IEC 15424 identifier; `text` is `raw` decoded
once, and `charset` says how:

- `utf8` · `shift_jis` · `latin1` · `gb18030`: exactly that decoder over all
  of `raw`. `latin1` is the WHATWG windows-1252 decoder, NOT strict ISO/IEC
  8859-1; `gb18030` is the WHATWG gb18030 decoder, which reads GB 2312 and
  GBK unchanged.
- `eci`: `raw` decoded under the listed designators.
- `unknown`: `text` is not a complete decoding.

`unknown` is the only `charset` value whose `text` is not a complete
decoding, in this version and every later one. Every other value, including
values added later, states that `text` is a complete decoding of `raw` that
the scanner checked byte for byte; it states the encoder's declared
interpretation only when `eci` lists the designators (rule 2), otherwise the
observed Kanji/Hanzi segments, the decoding engine's mode-aware reading or
the legacy reading chose it (rule 1). Lossy detail can only arrive as new
optional fields.

### `raw`

For the QR family (`qr_code` · `micro_qr_code` ·
`rectangular_micro_qr_code`), `raw` is the original payload on every decode
path (`rxing`, `qr_grid`, `rescue`), as ISO/IEC 18004 defines the data:

- ECI designators, mode indicators and character counts are excluded;
- numeric and alphanumeric data appear as ASCII, byte data verbatim;
- Kanji data appears as its Shift_JIS byte pairs (§7.4.6) and Hanzi data
  (GB/T 18284, subset 1) as its GB 2312 byte pairs, whatever ECI is in
  force;
- under FNC1 (either position), an alphanumeric `%` is 0x1D (GS) and `%%`
  is a literal `%` (§7.4.8);
- with FNC1 in second position, the application indicator comes first: two
  ASCII digits (`00`–`99`) or one ASCII letter (encoded value − 100);
- structured-append headers are consumed; symbols are not reassembled.

`raw` is never an engine's text re-encoded. When the scanner can
error-correct and parse the very grid an engine decoded, its own parse
decides the bytes, even where that engine's conversion differs (Kanji
values 5949–5951, which one decoder writes as DF FD–DF FF, are published as
9F FD–9F FF). When the grid verifies in both orientations with different
results, the scanner keeps the engine's bytes and treats the declarations
as unobserved. A QR-family read whose original bytes cannot be established
is not published.

Other symbologies carry the bytes of their decoding engine's reading: the
ISO/IEC 8859-1 encoding of the engine's text when every character is at
most U+00FF — exactly the symbol's bytes on the engine's paths without ECI
(Data Matrix ASCII, upper shift and Base256; PDF417 byte compaction; Aztec
binary data) — and otherwise the UTF-8 encoding of that text. Under an ECI
the engine's reading can omit a segment its decoder cannot read; `raw` is
that reading and its label is not downgraded for it. The original-bytes
guarantee covers the QR family only.

### `eci` (optional key)

The ECI designators observed in the symbol, in stream order, duplicates
kept. `designator` is the assignment number as encoded (ISO/IEC 18004
§7.4.2, Table 4: one to three codewords, 0–999999), listed whether or not
the scanner can interpret it. `start` is the byte offset into `raw` where
it takes effect; a designator governs `raw` from its `start` up to the next
entry's `start`, or to the end. Offsets never decrease and never exceed the
length of `raw`. A designator whose span is empty governs no byte.

| Wire | Meaning |
|---|---|
| key absent | No designator observed: the scanner parsed the data and found none; the decoding engine reported none (`]Q0`/`]Q1`/`]Q3`/`]Q5`); the symbology has no ECI mode (Micro QR); or the scanner could not observe it — every non-QR symbology, and the rare QR read neither the scanner nor its engine could check (rule 1u). Absent means "none observed", not "verified none". |
| `[]` | The symbol signals ECI use (AIM `]Q2`/`]Q4`/`]Q6`), but no stream of it could be verified, so its designators could not be located. Every rMQR read that signals ECI is in this case. |
| entries | Designators located by the scanner's own parse of the error-corrected data codewords. |

### Refused streams

A read is refused, and produces no detection, when the scanner
error-corrects the grid it was read from and its parse finds one of these
structures, none of which ISO/IEC 18004 (with GB/T 18284 for Hanzi)
defines:

- an ECI designator whose first codeword is `111xxxxx`, whose value exceeds
  999999, or that is cut short;
- FNC1 in second position after any data, after FNC1 in first position, or
  twice; FNC1 in first position after FNC1 in second position;
- an FNC1-second application indicator outside 0–99, 165–190 and 197–222;
- a numeric group of three digits ≥ 1000 (two digits ≥ 100, one digit
  ≥ 10), an alphanumeric pair value ≥ 2025 or a final single value ≥ 45;
- a Hanzi subset other than GB 2312, an unassigned mode indicator, or a
  character count longer than the data.

This list is what the parser checks, not every irregular stream: FNC1 in
first position after data or given twice, and an ECI designator after an
FNC1 indicator, are accepted and read as transmitted.

A refusal also withholds the other QR reads of the same scan that report
what a more tolerant decoder reports for the refused stream (same bytes,
same ECI signal, same FNC1 position), that were read where the refused
symbol is, and that the scanner could not check itself — unless a read the
scanner did check carries that content too: then they may belong to a
well-formed symbol and are reconciled normally. A read of that content made
elsewhere in the image belongs to another symbol and is never withheld for
it. Reads whose stream the scanner could not error-correct in any way, and
that match no refusal, are not checked.

### `fnc1` (optional key)

| Wire | Meaning |
|---|---|
| key absent | No FNC1 observed, or the symbology does not report it. |
| `first` | FNC1 in first position (QR `]Q3`/`]Q4`, Data Matrix `]d2`/`]d5`, Code 128 `]C1` = GS1-128, Aztec Code `]z1`): `raw` holds GS1 element-string data. QR, Data Matrix, GS1-128 and Aztec Code transmit 0x1D between fields. |
| `second` | FNC1 in second position (QR `]Q5`/`]Q6`, Data Matrix `]d3`/`]d6`, Code 128 `]C2`, Aztec Code `]z2`): `raw` starts with the AIM application indicator (two ASCII digits, or one ASCII letter). |

For the QR family the position is observed on every decode path. Other
symbologies report the positions their identifiers above carry; GS1 DataBar
and DataBar Limited (whose decoded text is the GTIN without its application
identifier), PDF417 and the rest leave the key absent.

Data Matrix, Code 128 and Aztec Code place an FNC1 the same way, read from
the symbol's codewords or corrected data bits: an FNC1 before any data
character is FNC1 in first position; an FNC1 right after one letter or one
pair of digits (the application indicator) is FNC1 in second position;
neither is transmitted. Every other FNC1 is the byte 0x1D (GS), and the key
stays absent: an FNC1 after a single digit or a punctuation mark, or after
two or more characters. In Data Matrix the letter or digit pair is one
ASCII codeword, a structured-append header does not count as data, and an
FNC1 right after the one in first position is a GS. In Code 128 the letter
is a Code A or B character `A`-`Z` or `a`-`z`, not extended by FNC4, with
the FNC1 read in Code A or B; the digit pair is two digits with the FNC1
read in Code C, one Code C character or two Code A or B digits before a
change to Code C, as zxing-cpp reads them; code-set changes, SHIFT, FNC2,
FNC3 and FNC4 are not data characters. In Aztec Code the FNC1 is FLG(0)
(ISO/IEC 24778); ECI and table changes are not data characters, and a
symbol that opens with a structured-append header leaves the key absent. A
GS character that the symbol carries as data stays in `text` and `raw`.

A Code 128 symbol's FNC1 characters appear in `text` and `raw` as ISO/IEC
15417 transmits them (GS1 General Specifications 5.4.6.4 and 5.4.7.4 for
GS1-128): an FNC1 in first position is not transmitted, the `]C1`
identifier states it; an FNC1 right after an application indicator (one
letter read in Code A or B, or two digits with the FNC1 read in Code C) is
not transmitted either, the `]C2` identifier states it; every other FNC1 is
the byte 0x1D (GS), one after a lone digit or a punctuation mark included.
`(01)09506000134352(10)ABC123(21)SER42` printed as GS1-128 is
`010950600013435210ABC123` GS `21SER42`.

### `symbology_identifier` (optional key)

The symbol's ISO/IEC 15424 symbology identifier: `]`, a code character for
the symbology and a modifier character, as a reader would prefix it to its
transmission (`]Q3` for a GS1 QR Code). It names the symbology and the
options of that transmission, which carries no ECI escape sequence: a
reader that transmits ECI escape sequences would report the ECI modifier,
and the ECI designators are `eci`. These are the identifiers zxing-cpp
reports by default, except where this table differs.

`raw` is that transmission, except where it keeps the decoding engine's
form:

- GS1 DataBar and DataBar Limited: the 14 digits of the GTIN, without the
  AI (01) that the transmission starts with;
- GS1 DataBar Expanded: the element string in bracketed form,
  `(01)…(10)…`, where the transmission has no brackets and a GS after a
  variable-length field that another follows;
- UPC-A and UPC-E: the 12 digits of the UPC-A symbol and the 8 of the
  UPC-E symbol, where the `]E0` transmission is the 13 digits of the
  EAN-13 form;
- Codabar: without the start and stop characters, which zxing-cpp 3.1.1
  transmits.

| Symbology | Identifier |
|---|---|
| QR Code, Micro QR Code, rMQR | `]Q1`; `]Q3` with `fnc1` `first`; `]Q5` with `fnc1` `second`; `]Q0` for a QR Code Model 1 symbol. The key is absent when the FNC1 position could not be observed. |
| Data Matrix | `]d1`; `]d2` with `fnc1` `first`; `]d3` with `fnc1` `second`. The scanner does not tell a DMRE (rectangular extension) symbol apart and gives it the same modifiers, where zxing-cpp adds 6. |
| Aztec Code | `]z0`; `]z1` with `fnc1` `first`; `]z2` with `fnc1` `second`. |
| Code 128 | `]C0`; `]C1` with `fnc1` `first` (GS1-128); `]C2` with `fnc1` `second`. An FNC2 symbol is `]C0`: the scanner does not buffer messages. |
| GS1 DataBar, DataBar Limited, DataBar Expanded | `]e0` |
| EAN-13, UPC-A, UPC-E | `]E0`, without the add-on |
| EAN-8 | `]E4` |
| ITF | `]I1` when `raw` is 14 digits with a valid GS1 check digit (ITF-14), else `]I0` |
| Code 39 | `]A0`: the scanner neither checks a check character nor reads full ASCII |
| Code 93 | `]G0` |
| Codabar | `]F0` |
| PDF417 | `]L2` |
| MaxiCode | `]U1` in modes 2 and 3; `]U0` in modes 4 and 5. ISO/IEC 16023 gives mode 6 (reader programming) no identifier: the key is absent. |
| Telepen | `]B0` |

The key is absent when the scanner cannot state the identifier: a QR-family
read whose FNC1 position was not observed, or reads of one content whose
engines state different identifiers. It is not part of the content identity
(§ Comparing contents): reports from scanners without it, or that lack it
for a read, still denote the same contents.

### `text` and `charset`

When `raw` is empty, `text` is empty and `charset` is `utf8`, whichever rule
applies. Otherwise exactly one rule applies.

1. **`eci` absent — the unmarked reading.** The scanner knows a symbol's
   Kanji segments (ISO/IEC 18004 §7.4.6) and Hanzi segments (GB/T 18284)
   only when it parsed the error-corrected data itself (07-pipeline.md
   property 6).
   - u. QR family, the scanner could not observe whether the symbol
     declares an ECI (property 6, *unobserved*), and `raw` has a byte
     ≥ 0x80: `unknown`; ASCII bytes stay, every other byte becomes one
     U+FFFD.

   Segments observed:
   - a. No Kanji or Hanzi segment — the legacy reading: strict UTF-8 →
     `utf8`; else, when every non-ASCII byte sits alone between ASCII bytes,
     windows-1252 → `latin1`; else an error-free Shift_JIS decode →
     `shift_jis`; else windows-1252 → `latin1`. No decoder sniffs a
     byte-order mark.
   - b. Kanji segments and no Hanzi segment: if `raw` is valid UTF-8,
     `utf8` (some encoders put UTF-8 bytes in Kanji mode); otherwise
     `shift_jis`, `text` the Shift_JIS decoding of all of `raw`, provided
     all three hold: that decoder reads every Kanji segment as well-formed
     pairs; it reads every maximal run of bytes outside the Kanji segments
     on its own; no such run containing a byte ≥ 0x80 is valid UTF-8.
   - c. Hanzi segments and no Kanji segment: `gb18030` (the gb18030
     decoding of all of `raw`), under the conditions of b without its UTF-8
     step.
   - d. Otherwise — Kanji and Hanzi segments together, or a segment or run
     that b and c reject: `unknown`, `eci` absent. Kanji pairs read as
     Shift_JIS and Hanzi pairs as gb18030, an ill-formed pair getting the
     WHATWG replacement; ASCII bytes outside the segments stay; every other
     byte becomes one U+FFFD. When the reads of one detection observed
     different non-empty segments, no pair is read: ASCII bytes stay,
     every other byte becomes one U+FFFD.

   Segments not observed (Micro QR and rMQR always; a QR symbol only one
   engine read and that the scanner could not re-read): if `raw` is valid
   UTF-8, `utf8`;
   - e. otherwise, when the decoding engine's own reading equals the
     Shift_JIS decoding of all of `raw` — or else its gb18030 decoding —
     without error and with at least one character decoded from a byte
     pair, that label and that decoding. The engine read the symbol mode by
     mode; its reading only chooses between the scanner's own complete
     decodings. Where the engine itself guessed Shift_JIS for byte-mode
     data, this reading follows that guess. When the reads of one detection
     carry different engine readings, rule e does not apply;

   otherwise rule a.
2. **`eci` has entries — the declared reading.** Bytes before the first
   designator use the ISO/IEC 18004 default interpretation, ISO/IEC 8859-1
   (ECI 000003), whatever mode encoded them. From each designator to the
   next, bytes decode with that designator's character set from the table
   below. Under an ECI every mode, Kanji and Hanzi included, is byte
   compaction (§7.4.2.1). Decoders are strict: no byte-order-mark handling,
   no normalization.
   - A designator whose span is empty governs no byte: it is listed in
     `eci` but neither decodes nor affects `charset`.
   - If some governed byte does not decode, `charset` is `unknown`: each
     byte governed by 899 (binary data) or by a designator outside the
     table becomes one U+FFFD; an ill-formed sequence in a supported set
     becomes U+FFFD (WHATWG: one per maximal ill-formed UTF-8 subpart; a
     Shift_JIS or gb18030 lead with a non-ASCII bad trail is one U+FFFD, a
     lead with an ASCII trail is U+FFFD followed by that character); every
     other byte keeps its declared reading.
   - Otherwise `charset` is the first of `utf8`, `shift_jis`, `latin1`,
     `gb18030` that meets both: (a) its family contains every
     interpretation that governs at least one byte — each designator whose
     span is not empty, plus the default ISO/IEC 8859-1 when a byte before
     the first designator is not ASCII (families: `utf8` ← 26, 27 ·
     `shift_jis` ← 20 · `latin1` ← 1, 3, 23 and the default · `gb18030` ←
     29, 31, 32); (b) its decoder applied to all of `raw` yields `text`
     exactly. If none qualifies, `eci`.
3. **`eci` is `[]` — an unlocated declaration.** No reading of `raw` is
   verifiable without the designators: any designator could govern any
   byte, ECI 000899 binary data included. So `charset` is `unknown` and
   `text` is one U+FFFD per byte of `raw`. The decoding engine's own
   reading is never published.

### ECI decode table (pipeline v3)

Changing this table is a `versions.pipeline` change.

| Designator | Character set |
|---|---|
| 1, 3 | ISO/IEC 8859-1 (byte b → U+00b) |
| 4–10, 12, 15–18 | ISO/IEC 8859-2 … -8, -10, -13 … -16 (WHATWG: 0x80–0x9F → U+0080–U+009F; undefined positions are invalid) |
| 11, 13 | ISO/IEC 8859-9, 8859-11 (exact in-crate tables: 0x80–0x9F → U+0080–U+009F; undefined positions are invalid) |
| 20 | Shift_JIS (WHATWG) |
| 21, 22, 23, 24 | windows-1250, -1251, -1252, -1256 |
| 25, 33 | UTF-16BE, UTF-16LE |
| 26 | UTF-8 |
| 27 | US-ASCII (bytes ≥ 0x80 are invalid) |
| 28 | Big5 (WHATWG) |
| 29, 31, 32 | GB 2312, GBK, GB 18030 (the WHATWG gb18030 decoder) |
| 30 | EUC-KR (WHATWG) |
| 34, 35 | UTF-32BE, UTF-32LE |
| 899 | binary data — never decoded as text |
| any other (0 and 2 CP437, 14, 19, 170, …) | unsupported — listed in `eci`, never decoded |

The WHATWG Shift_JIS, Big5, gb18030 and EUC-KR decoders accept supersets of
the registered character sets.

### Invariants

Pinned by tests; the JSON Schema enforces the first three.

- `charset` `eci` ⇒ `eci` has at least one entry.
- `eci` is `[]` and `raw` is not empty ⇒ `unknown`, one U+FFFD per byte.
- `text` is empty if and only if `raw` is empty, and then `charset` is
  `utf8`.
- `utf8` · `shift_jis` · `latin1` · `gb18030` ⇒ that decoder over all of
  `raw` yields `text` exactly.
- `eci` ⇒ the declared reading (rule 2) yields `text` exactly, with no
  replacement.
- `unknown` ⇒ each U+FFFD the scanner inserted stands for one byte or one
  maximal ill-formed sequence it could not read; a U+FFFD the data encodes
  is a character. Positions cannot be recovered from `text`.
- Removing a designator whose span is empty, while another remains,
  changes neither `text` nor `charset`.
- No two detections of a report denote the same content.
- Same input, configuration and scanner build ⇒ same content (04-score.md
  § Determinism states the PDF417 exception).

`unknown` appears with `eci` (rules 2 and 3) or without it (rules 1u and
1d). Never infer one from the other.

### Comparing contents

`text` is never an identity: undecodable bytes become U+FFFD, and one
printed symbol can come back with or without a reading. Two detections
denote the same content when all four hold: (1) equal `symbology`; (2)
equal `content.raw` bytes; (3) equal `content.fnc1` (both absent, or the
same value); (4) compatible `content.eci`: both absent, or both present and
either one is `[]` or both lists are equal (same designators, same
`start`s, same order).

No two detections of one report denote the same content. Across reads,
attempts, profiles, budgets, engine versions and scans, one printed symbol
may come back with different specificity: `eci: []` is the same content as
the located list. Under one `versions.pipeline`, two same contents with
equal located `eci` lists carry the same `text` and `charset` (rule 2 is a
function of `raw` and `eci`). Readings of `eci`-absent content also depend
on the segments the scanner observed and on the engine's reading (rule 1),
so they can differ; `eci: []` carries none. Across pipeline versions,
compare identity only. Outside the QR family `raw` is the engine's reading,
so identity there is only as exact as the engine.

- **To deduplicate or cache:** key on (`symbology`, `raw`, `fnc1`, whether
  `eci` is present), never on `symbology_identifier`; within a key, merge `[]` into the located list only
  when exactly one located list exists; the located content wins.
- **To check a symbol you generated:** compare `content.raw` (and `eci`,
  `fnc1`) with what you encoded, never `text`.
- The scanner applies this identity itself: to reconcile reads
  (07-pipeline.md property 6) and to match score stress cells and alpha
  probes (property 7).

### Reading content

- `unknown` is the only lossy value, forever. For every other value,
  including one you do not recognize, show or classify `text` and never
  re-decode `raw` from a label you do not know. For `unknown`, say the
  content has no verified text reading and use `raw` (with `eci`).
- `eci: []` means the symbol declares an ECI the scanner could not locate.
  Decoding `raw` under your own knowledge of the encoder's declaration is
  your claim, not the scanner's.
- Never infer the presence of `eci` from `charset`, or the reverse. When
  `eci` has entries, never re-decode `raw` from `charset` alone: use
  `text`, or decode `raw` under `eci` with the table above.

## Point

`{ "x": number, "y": number }` — pixels in the ORIGINAL input image
(detections found on internal downscales are rescaled back). Continuous
coordinates, y down: pixel (i, j) spans [i, i+1) × [j, j+1), so the
top-left corner of the image is (0, 0) and the centre of its first pixel
(0.5, 0.5).

## Occurrences

A detection is one content (§ Comparing contents). Its `occurrences` say
where each physical copy of that content was measured: at least one, at most
16, earliest observed first (pipeline ≥ 5; absent from older reports).

```jsonc
// Occurrence
{
  "geometry": {
    "kind":   "quad" | "segment" | "partial" | "unavailable",
    "points": [Point],            // quad 4 · segment 2 · partial 1..8 · unavailable 0
    "reader": "rxing" | "qr_grid" | null  // the reader that measured the points;
                                  // null exactly when "unavailable"
  },
  "red_ratio": number,            // optional: "The red of a copy", below
  "surface": {                    // optional: "The surface of a copy", below
    "light_on_dark":     boolean,
    "dark_reflectance":  number,  // 0 to 1
    "light_reflectance": number,  // 0 to 1
    "quiet_zone": [{ "clear": number, "seen": number }]  // 4 sides, in modules, 0 to 4;
                                  // "clear" optional: "Shadows", below
  }
}
```

Geometry is measured on the image, never completed, extended, reconstructed
or inferred from text. A reader measures it, and the outline of a QR Code is
then laid on the picture itself ("The outline of a QR Code", below):

| `kind` | Points | Meaning |
|---|---|---|
| `quad` | 4 | The symbol's outer corners, validated: finite; inside the image within max(2 px, 2% of its longer side); strictly convex; area at least 4 px²; clockwise in image space (y down). For the QR family the first point is the symbol's origin corner — the outer corner of the finder pattern at module (0, 0), the top-left of the upright symbol — in every rotation, mirrored or not. For other symbologies the first point is the reader's first corner and means nothing more. |
| `segment` | 2 | Two points along the image row (or line) the reader decoded, ordered by x then y: no direction is claimed. They are neither the symbol's extent nor its height. |
| `partial` | 1–8 | Points that form no validated quad or segment: finder centres or finder edges, a corner set with a point missing, or the in-image points of a quad or segment that failed validation. |
| `unavailable` | 0 | The reader measured nothing. |

What each reader measures, before any outline is laid, pinned by tests on
clean renders (§ Point conventions):

| Symbology · reader | Geometry |
|---|---|
| QR Code · `qr_grid` | `quad`: the outer corners of the grid it found, for a read and for the S5 rescue. Exact (within 0.01 px) at the four quarter turns, mirrored or not; between them a fit: mean offset 0.4–0.64 px from the true corners, worst ≈ 3 px, over 576 renders (0–360°, 3–8 px modules). |
| QR Code · `rxing` | `quad` from its sampler's corners, exact (within 0.01 px) at the four quarter turns, mirrored or not. A read of the ZXing-lineage fallback reader (07-pipeline.md § Engine roles): its finder centres as `partial`. |
| Micro QR, rMQR · `rxing` | `quad` from the same sampler corners, exact upright. |
| Data Matrix, Aztec · `rxing` | `quad` within one module of the symbol's corners. |
| PDF417 · `rxing` | `quad` within one module of the symbol's corners when the reader returns all eight vertices; otherwise `partial`. |
| EAN/UPC, Code 128, Code 39, Code 93, ITF · `rxing` | `segment` on the centre of the pixel row it decoded, inside the start and stop patterns (EAN/UPC: the centres of the outer guards; Code 128: of the start pattern and of the stop character's first eleven modules). Turned or reversed symbols move with the image. An EAN/UPC symbol read with its two- or five-digit add-on (whose digits are not published) is `partial`: the main symbol's two points, then the add-on's two (its start guard's centre and the end of its last bar), on the same row. |
| DataBar, DataBar Expanded · `rxing` | `partial`: the edges of its finder patterns on the decoded row, upright and upside down. |
| DataBar Limited · `rxing` | `segment` on the centre of the pixel row it decoded: the outer edges of its first and last bars. Turned or reversed symbols move with the image. |
| Codabar, Telepen · `rxing` | `unavailable`: the pinned decoder (`qrcode-ai-rxing` 0.10.1, as rxing 0.9.3) measures both from the row's first light pixel and past the stop character, so no point lies on the symbol. |
| MaxiCode · `rxing` | `unavailable`: the pinned decoder (`qrcode-ai-rxing` 0.10.1, as rxing 0.9.3) reports no points. |

`reader` names the decoder that measured the geometry; it is never
`rescue`. A rescued symbol is measured by `qr_grid`, whose grid it is. `engines` (the consensus surface) and `reader`
answer different questions.

**Grouping.** The footprints of every read of a detection, over every
attempt of the walk that published it, are grouped into copies when the
report is assembled (the opposite-background walk publishes only when the
first walk published nothing, § Alpha):

- Matrix symbologies (QR family, Data Matrix, Aztec, PDF417, MaxiCode): two
  footprints are one copy when the centre of either lies inside the other —
  a quad's own outline, the box of any other points — within one pixel of
  the coarser plane that measured them, plus one pixel. A small copy in the
  empty corner of a rotated one is another copy.
- Linear symbologies: footprints compare by their scan axes (each one's two
  farthest points). Axes that cross are one copy (two printed copies cannot
  overlap); axes more than 20° apart, or sharing less than half of the
  shorter one's stretch, are two copies; parallel axes at most 1.5 px apart
  are one. Otherwise the source pixels between the two lines decide: the
  bar pattern lost over a run of at least max(4 px, 8% of the shared
  stretch) — a quiet zone, text or background between copies — makes two
  copies; a pattern that runs through makes one. A line between the two
  holds the pattern when it crosses half as many bars, at their contrast or
  at its own when that is half of theirs or more: bars out of focus are
  paler at their ends.
- The pixels decide as well for two axes 2° to 88° apart that do not cross
  and end at the same place seen along one of them, within 15 % of its
  length: a row and a line along the bars of one turned symbol. The lines
  compared between them run from the ends of one to the ends of the other.
- Grouping links proven pairs (single linkage) and depends on the set of
  footprints, not on their order. A pair the scanner cannot decide — bars
  under 32 grey levels of contrast or too few, pixels outside the image, or
  past 256 pixel comparisons for the detection — never invents a copy: the
  footprint stays with the earliest copy it may belong to, without joining
  copies together, and `trace.saturation.occurrences` is set.
- Known limit: glare that washes the bars out across one copy reads as a
  gap, so that copy can be published as two occurrences. A detection never
  merges two contents, and copies are never told apart by `text`.

**Representative.** Each occurrence publishes one of its footprints: the
most specific kind (a `quad` or `segment` before `partial`), then the one
measured on the finest plane, then the earliest read.

**The outline of a QR Code.** A reader measures a symbol in the image it
reads: black and white, often a smaller copy of the picture, and to a pixel of
it. The code is read all the same, and its corners are as far from the true
ones as such a pixel is wide. So the `quad` of each copy that is published is
laid on the picture itself, in its own greys and at its own size.

- *How.* The three finders, the two timing lines and the alignment patterns
  are drawn the same in every symbol of a version, so the outline says where
  each edge of them should be. Each is looked for across half a module on both
  sides, at a part of a pixel, where the light is half way between those of the
  two modules it parts. The outline goes where they lie together, and they are
  looked for again from there, eight times at most. A corner is given to a
  sixty-fourth of a pixel.
- *When it is laid.* Each finder has to agree by itself: 85 % of its edges
  within a quarter of a module, and none of the three beside the outline or
  turned from it. The alignment pattern near the fourth corner has to agree
  too, and 85 % of the other edges that show. No corner goes farther than
  4 modules. The edges do not vote together, because the timing lines repeat
  every two modules: an outline two modules off agrees with half of what is
  looked at. The two sides that meet at the fourth corner hold no pattern. They
  judge the outline: the dark modules may not end farther from it than from
  the one of the reader. A version 1 has no alignment pattern, so only these two
  sides say where its fourth corner is: when the outline moves that corner by
  half a module or more, the dark modules of both, three at least among the last
  ten, have to end within a tenth of a module of it.
- *When it is not.* The `quad` is then the one its reader measured, and the
  report does not tell the two apart. That is so for a symbol that bends with
  what it is printed on, for finders drawn round, for an alignment pattern near
  the fourth corner that something hides, and where the picture is too blurred
  to say. It is often so for a symbol enlarged without smoothing, whose modules
  are not all as many pixels wide.
- *How many are laid.* Edges are counted, each time a report is made, and the
  copies are taken in the order they were read. The first ones are laid whatever
  the time, until 16,384 edges have been looked for: about five symbols whatever
  their version, some thirty of a version 1 that a reader measured. So a deadline
  that passes once a few codes are read cuts nothing there. The others are laid
  in the time that is left: when the deadline leaves one as its reader measured
  it, the report says so (`trace.budget_exhausted` is `true`). Past 131,072 edges
  no other one is laid, and the report says nothing of it: some 340 copies of a
  version 1 spend them, some thirty of a version 40 whose version no reader
  measured, and fewer in a picture that is blurred. A cancelled scan lays none
  and has no report.
- *What it changes.* The outline alone, and what is measured from it: the
  `surface` and the `red_ratio` of the copy, the margin of the score
  (04-score.md), and the hints that follow from these (06-hints.md). No content,
  no `corners` and no number of copies depends on it.
- *How close.* On whole pixels a symbol comes out on whole pixels. On 8,933
  symbols read by `full` in drawn pictures of 2, 8 and 24 megapixels,
  versions 1 to 10, at every five degrees, sharp and blurred, one in four
  of them seen at an angle, the farthest corner of a symbol was 0.18
  modules from where it is drawn for half of them, and is 0.01; it was 0.50
  for one in twenty, and is 0.075. It was farther than a quarter of a module
  for 2,830, and is for 70: 68 of these keep the outline of their reader.

**Order and retention.** Occurrences are ordered by their earliest read
(attempt order; within an attempt rxing, qr_grid, rescue).
A read keeps its 128 earliest distinct footprints and a detection groups
its 256 earliest; it publishes the 16 earliest copies. A detection no
reader located has exactly one `unavailable` occurrence. Whatever a
capacity leaves out sets `trace.saturation.occurrences`: what is missing
is unknown, not absent. So does a QR Code that shows beside those read and is not
one of them (07-pipeline.md property 14): it can be a copy.

**Refusals.** Only reads that are published contribute footprints. A
refused, withheld or held read (07-pipeline.md property 6, § Acceptance)
publishes no occurrence, and a footprint whose centre lies inside the place
of a refused symbol naming that content is dropped even when the read
stands on a parse made elsewhere: a refused copy is never an occurrence.

**Independence.** `corners` and `alpha` are unchanged by occurrences:
`corners` keep the frame of the grid as `qr_grid` finds it (the score's
sampling input), while an occurrence's `quad` carries the symbol's outer
corners, corrected for the anchor of that frame. The two can differ by
a module or more; never derive one from the other. The score reads its margin
on the `quad` of a copy too (04-score.md § The correction margin). So the
margin, the value of the score, the hints, and a version or a mask that no
reader measured depend on that outline. A content that is reconciled once has
one primary score whatever its number of copies.

**The red of a copy.** `red_ratio` is the red light the dark part of a copy
sends back over the red light its light part does. It is 0 for black on
white, 0.631 for `#d00000` on white, near 1 when the two parts hold the same
red, and over 1 when the dark part holds more (a red on a light green). The
dark part is the darker one in grey: the bars of an ordinary code, the ground
of a code printed light on dark.

- *Where.* On the pixels the caller gave: the row a `segment` lies on and two
  on each side, or an even grid inside a `quad`. The other kinds are not
  measured.
- *How.* The greys of those pixels are parted in two (Otsu's method); the
  darkest quarter of the dark pixels and the lightest quarter of the light
  ones are kept, away from the edges a blur mixes; the ratio is that of the
  median red of each, through the sRGB curve (IEC 61966-2-1), rounded to a
  thousandth.
- *What it is not.* An estimate from a picture, never a measure of ink. The
  red of a picture is a wide band, and the colours were chosen, photographed
  or converted before they came here: a deep red ink can look dark on a
  screen and still reflect most of a red light, so a low number proves
  nothing about a print. A JPEG that
  stores colour at half size can lower the ratio of a red symbol, the more so
  when its modules are small (0.51 for that `#d00000` in the fixture
  `symbology/qr-red-half-chroma.jpg`, whose modules are 3 pixels wide).
- *Absent*, never 0, when the picture has no colour (grey pixels, a file
  whose format holds none), when it is partly transparent (its background is
  the scanner's choice, § Alpha), when the copy is `partial` or
  `unavailable`, when a part has fewer than 8 pixels or the two are less than
  16 grey levels apart, when the light part has less than 8 of red out of
  255, and in the reports of versions before this field. A grey picture saved
  with three equal channels cannot be told from a colour picture of a black
  code: it has the ratio of its greys.
- *What reads it.* Nothing in the scanner: no detection, score, grade or hint
  depends on it, and the scanner states no limit for it. A reader who needs
  one can compare it with the half that the
  [GS1 General Specifications](https://ref.gs1.org/standards/genspecs/) give
  for a linear barcode measured by a verifier (release 26, section
  5.12.5.11.1: the reflectance of at least one bar is at most half the
  highest reflectance), keeping in mind that a verifier measures the print
  with its own light.

**The surface of a copy.** `surface` is what the pixels of the picture say of
one copy of a QR Code, read inside its `quad` and around it. It describes and
never grades: the scanner states no limit for any of its numbers, and no
detection, score or grade reads them. One hint does: `restore_quiet_zone` is
not given when `quiet_zone` is clear for two modules on every side
(06-hints.md).

- *How.* The three finders and the two timing lines are drawn the same in
  every QR Code, so their modules say which tone is the dark one and which the
  light one. At least 85 % of them must read as ISO/IEC 18004 draws them, in
  one polarity, or nothing is said: the outline, or the version, is then not
  the symbol's. When no engine measured the version, the one whose function
  patterns fit the picture best is used, and is not published.
- `light_on_dark`: the modules drawn dark are the lighter ones in this
  picture. It is said of every copy with a surface, also when the engine that
  read the symbol does not say it (`meta.inverted` is then `null`).
- `dark_reflectance`, `light_reflectance`: the median of the darker tone and of
  the lighter one, as the linear light of the picture's grey (BT.601 grey, sRGB
  curve of IEC 61966-2-1), to a thousandth. Black on white is `0` and `1`, a
  `#d8d8d8` on white `0.687` and `1`. They are what the picture holds, after
  its lamp, its camera or its drawing tool, and not what a verifier measures of
  a print.
- `quiet_zone`: the space beside each side of the symbol, to the four modules
  of its quiet zone. Side `i` runs from `geometry.points[i]` to the next point:
  the first is the top of an upright symbol, and the others follow clockwise.
  `seen` is how far out the space lies in the picture along the whole side, but
  for a tenth of a module at each end, and to the nearest tenth of a module: a
  symbol that touches the edge of the picture keeps the space of the two sides
  that meet that edge.
  `clear` is how far out it keeps the tone of the symbol's ground: up to the
  first mark, in halves of a module, or all of `seen` when there is none. A
  mark covers a whole module of the side, and has gone three quarters of the
  way from the ground's tone to the other one, by the two tones the symbol has
  beside that place. A line is a mark however thin it is, where the pixels along
  it have gone that far, twice as far from the ground as the grain of the picture
  goes. On a ribbed or a ruled ground, a rib as dark as the ink is a line too. A
  line as thin as a pixel that lies across two, each half as dark, may be missed.
  So may a mark in a corner between two sides, and one that touches the symbol
  where its own outer modules have that tone; at one or two pixels a module, one
  that touches the symbol may be told a module out. What lies outside the picture
  is not clear: it was not seen.
- *Shadows.* What darkens little by little on the way out is light that falls,
  and no mark. What darkens at once, past about halfway between the two tones,
  and does not go three quarters of the way, may be a shadow or a pale print, and
  the picture does not tell one from the other: `clear` is then absent, unless
  a mark stands in the same space, and it is then the distance of that mark. A
  shadow that takes more than three quarters of the light at once is a mark
  like ink.
- *Absent*, never a default, for another symbology, a geometry that is not a
  `quad`, a picture that is transparent in part (its background is the
  scanner's choice, § Alpha), two tones less than 16 grey levels apart, an
  outline on which the function patterns are not found, and in the reports of
  versions before this field.

## PipelineTrace

```jsonc
{
  "stages": [{
    "stage":            "pyramid"|"direct"|"enhance"|"deep"|"rescue"|"small",
    "transforms_tried": number,  // attempts executed in this stage
    "ms":               number,  // wall-clock (NOT deterministic), with that of a second
                                 // look at an image of this stage (07-pipeline.md property 6)
    "detections_found": number   // RAW engine hits, PRE-merge (rxing+qr_grid on one symbol = 2),
                                 // before the re-read, refusals of other reads and
                                 // reconciliation — it includes hits the scanner later
                                 // refuses or holds for confirmation. Not hits: a decode
                                 // refused inside the decoder step (its own grid parses
                                 // malformed, or a read check refuses it — 07-pipeline.md
                                 // property 6) and the reads of a confirmation decode
  }],
  "engine_panics":    number,    // third-party decoder panics caught + isolated
  "total_ms":         number,    // wall clock of the ladder walk(s) and the looks after them only
  "budget_exhausted": boolean,   // score_contract ≥ 5: true = the budget prevented planned work,
                                 // the report is partial; false = final (02-profiles.md § Budget).
                                 // ABSENT on older reports: unknown, never false
  "saturation": {                // pipeline ≥ 5: the capacities the scan reached.
                                 // `occurrences` alone can also be true for want of time: a
                                 // QR Code shows that was not read. ABSENT on older reports:
                                 // unknown, never false
    "reads":       boolean,      // distinct reads past a walk's 64 were counted, not reconciled,
                                 // or the refusal records failed closed (07-pipeline.md property 6)
    "detections":  boolean,      // contents past the 16 published detections were left out
    "occurrences": boolean       // some detection's occurrences are incomplete (§ Occurrences),
                                 // or a QR Code shows beside those read that is not one
                                 // of them (07-pipeline.md property 14)
  },
  "formats": [Symbology, ...]    // OPTIONAL KEY: the symbologies the scan was restricted to
                                 // (the `formats` option, 02-profiles.md § Formats), each once,
                                 // in Symbology order. ABSENT: no restriction, every symbology
                                 // the build reads was looked for — and every older report
}
```

`formats` says what the scan looked for, never what it found: a restricted
scan that reads nothing still lists them. A consumer that receives a report
without the key cannot tell an unrestricted scan from a scanner older than
the option; one that sent the option and reads the key back knows it was
applied.

A flag is the OR over both walks when the opposite-background walk ran
(§ Alpha). A set flag means what was left out is unknown, not absent: a
report with `saturation.detections` may miss contents, one with
`saturation.occurrences` may miss copies or keep two together. The last one also
says that a QR Code shows beside those read and is not one of them, for want of
time, of a read that gives it, or because `frame` leaves it to the next picture,
or that the count of what is compared to find one was reached (07-pipeline.md
property 14): the count of copies is then the least there can be. Where the
deadline ended that search and no such code was seen, `trace.budget_exhausted`
alone says so.

One limit has no flag. The readers of the symbols that are not QR Codes go from
one symbol to the regions left of, above, right of and below it, four of them one
inside the other, so they meet five symbols at most in one row, and fewer in each
row where there are several. A wider sheet of labels can hold a copy, or a content,
that the report lacks. Of 30 drawn sheets of 1 to 16 equal EAN-13, `fast` lacks a
label on five: one row of six, two rows of five or six, three of five, four of four.
`full` lacks one on three of these five. A program that counts the barcodes of such
a sheet compares the count with the one it expects. QR Codes have a reader of their
own, without that limit.

Stage names are stable identifiers, and new ones can appear: `small` (the
small copy a walk without a matrix code reads last, 07-pipeline.md property
9) joined them in 0.15.0. A stage that found something still
completes (consensus within the stage is preserved); the ladder stops at
stage boundaries, except while every QR Code read so far only signals an
ECI it could not locate (07-pipeline.md property 2). `detections_found`
includes hits the scanner refuses after collecting them or holds for
confirmation, so a stage can count hits with no published detection —
read `detections`, not this counter, to know what was found. It leaves out
what the decoder step itself refuses: a grid that parses malformed, and an `rxing` read a read check refuses (a DataBar or DataBar
Limited text that is no GTIN-14, a `]Q1` read whose bytes are not its text —
07-pipeline.md property 6) or whose original bytes the adapter cannot
establish; a confirmation decode's reads are counted nowhere
(07-pipeline.md § Acceptance).

## Versions

```jsonc
// `scanner` is illustrative — it carries whatever workspace release produced
// the report. `pipeline` and `score_contract` are the normative compatibility
// anchors (bumped only on breaking / semantic change).
{ "scanner": "0.16.0", "pipeline": 8, "score_contract": 6 }
```

## Capabilities

A build descriptor, never part of a report: each runtime returns the
readers compiled into the build it loaded — Rust
`Capabilities::current()`, WASM, Node and Python `capabilities()`, UniFFI
`capabilities()` as a JSON string, and `qrscan --capabilities`. The
Flutter binding does not expose it in 0.12.

```jsonc
{
  "versions":    Versions,      // the markers every report of this build carries
  "engines":     [EngineKind],  // compiled in, in this order: rxing; qr_grid, rescue
  "symbologies": [Symbology]    // every symbology a compiled reader can return
}
```

- `engines` lists `rxing` with the `engine-rxing` feature, then `qr_grid`
  and `rescue` with `engine-qr-grid` (`engine-rqrr`, its name up to 0.15, is
  the same feature): the rescue stage only reconstructs grids `qr_grid`
  located, so it is present exactly when `qr_grid` is.
- `symbologies` follows the `Symbology` order of the schema: all of them
  with rxing, `qr_code` alone in a build with `qr_grid` only. `Symbology` names
  every symbology in every build; this list is what the build can return.
- A listed symbology says that a reader for it is compiled in. It does not
  say that a given image decodes, which profile reaches it, or how well
  that reader measures its geometry (§ Occurrences).
- A published package is a default build: both engines, every symbology.
- Later releases can add keys: ignore the keys you do not know.

## Score — see [04-score.md](04-score.md) for full semantics

```jsonc
{
  "value":       0..100,
  "weights_run": 0..100,     // Σ contract weights of the axes that ran (100 = all six)
  "grade":       "excellent"|"good"|"acceptable"|"fair"|"poor",
  "axes":        [{ "axis": StressAxis, "passed": n, "total": n,
                    "failed_at": string | null,  // label of the first failed cell
                    "refined_failed_at": string  // OPTIONAL KEY: the bisected knee
                 }],
  "structural":  { "finder_integrity": [f,f,f], "quiet_zone_ok": bool } | null,
  "uec":         { "margin": f, "grade": "a".."f",
                   "worst_block_errors": n, "worst_block_capacity": n } | null,
  "iso15415":    Iso15415Report | null
}
```

`uec.worst_block_errors` is the number of errors the worst block corrects
errors-only, of its `worst_block_capacity` parity codewords — except for a
detection whose `engines` include `rescue`, where it is the errors-only
count of its stream: a distrust marker, typically margin 0, not errors
corrected. The margin does not subtract the ISO/IEC 18004 Annex B reserve,
so on version 1, v2-L and v3-L a block with errors reads above ISO's UEC
(04-score.md § Synthetic UEC). From score_contract 6 the stream counted is
the widest-margin one among the engine's and the scanner's own verified
samplings of the image (04-score.md § The correction margin): the count is
of that sampling, not necessarily of the read that decoded the symbol.

`score` evaluates the PRIMARY detection, `detections[0]`: QR family
first, then the detection whose earliest read came first (07-pipeline.md
property 6) — not detector iteration order — and a QR Code read without its
light margin only where nothing else was read (07-pipeline.md property 1).

## `score: null`

`score` judges `detections[0]`. It is `null` exactly when no judgment was
published:

1. there is no detection;
2. the configuration computes no score: score depth off (the `frame`
   profile), or every stress axis skipped;
3. the wall-clock budget interrupted the judgment, and
   `trace.budget_exhausted` is `true` (score_contract ≥ 5; released
   versions with an earlier contract published a partial composite
   instead);
4. a contained internal fault occurred in the score computation (native
   builds; on wasm the call throws).

A judgment is never partial: a present `score` ran its calibration and
every planned stress cell, so its `value`, `grade`, `weights_run` and
`axes[].passed` / `total` / `failed_at` do not depend on the budget; only
`axes[].refined_failed_at` may be missing (and `trace.budget_exhausted`
then says the budget cut it). Never read `null` as `0`. With detections
and `trace.budget_exhausted: true`, `null` means "not judged": re-scan
with a larger budget or none. It says nothing about the symbol.

## Alpha — transparent-input handling

Present ONLY when the input carried at least one pixel with alpha < 255
AND `alpha_background` was not `"none"`. A transparent asset has no one
background — before v0.9 the engine read the RGB *stored under* the
transparency, an exporter-dependent verdict (canvas exports store black
under full transparency, editors often white: the same visual design
scored 100, 74 or nothing depending on the exporting tool). Since
pipeline v2 the input is composited over a DECLARED background before
luma conversion and RGB extraction; every downstream stage (ladder ·
score · UEC · ISO) sees the flattened image.

```jsonc
{
  "coverage":     0.612,    // fraction of pixels with alpha < 255 (3 decimals)
  "content_luma": 34,       // alpha-weighted mean BT.601 luma of the content
  "mode":         "auto" | "white" | "black" | "custom",   // config echo
  "background":   "white" | "black" | "#rrggbb",  // what the verdict used
  "fallback_used": false,   // auto only: the opposite background rescued
                            // a zero-detection scan (both walks in trace)
  "envelope": {             // Full profile only; null when skipped
                            // (score_skip_checks: ["alpha_envelope"]),
                            // budget-exhausted, nothing decoded, or after
                            // a contained fault of the score computation
    "probes": [             // ordered by luma: 5 fixed rungs (0·64·128·192·255)
      { "background_luma": 0,   "decoded": false },   // + one bisection probe
      { "background_luma": 255, "decoded": true }     //   per verdict boundary
    ],
    "safe_luma": [[160, 255]], // contiguous decoded bands — every endpoint
                               // is a TESTED background, never interpolation
    "placement": "any" | "light_only" | "dark_only" | "mixed" | "none",
    "palette": [               // HOST-requested colors (`alpha_palette`
                               // config), request order — [] when none;
                               // never distorts probes/safe_luma/placement
      { "background": "#f5f5f4", "background_luma": 245, "decoded": true }
    ]
  }
}
```

Semantics, normative:

- **`auto`** (the default): content with alpha-weighted mean luma < 128
  flattens over white, else over black — the design is measured on its
  intended placement. A zero-detection scan, or one that read nothing but
  barcodes on a slant (07-pipeline.md property 13) and QR Codes with no light
  margin on a dark ground (property 1), re-flattens over the opposite
  background and walks the ladder once more within the same budget
  (`fallback_used: true` when that walk produced a detection). Forced
  modes (`white` · `black` · `#rrggbb`) never retry: the host's declared
  surface is the truth being measured.
- **The envelope** answers "over which backgrounds does this design keep
  decoding": quick decode probes (the primary symbol's own decode class,
  never the full ladder's recovery power) on neutral backgrounds. It is
  informational — it never moves `score.value` (surface truth, not score
  surgery) — and drives the `alpha_background_dependent` +
  `add_background_plate` hints. A probe counts as decoded when one of its
  reads denotes the same content as the primary detection (07-pipeline.md
  property 7).
- **The palette** (`alpha_palette` config, `white` · `black` · `#rrggbb`)
  lets the host probe ITS theme/brand colors inside the same scan —
  per-color verdicts in request order, evaluated at each color's BT.601
  luma (the sweep is luma-space by construction). Every binding rejects
  more than 32 colors loudly (anti-DoS: each entry costs a composite +
  up to three decode attempts).
- **Exporter invariance**: the RGB stored under fully transparent pixels
  never influences the report.
- **Opaque inputs** (or `"none"`): the historical path bit for bit, no
  `alpha` key.

## Retail — what a point-of-sale scanner transmits

Present ONLY when the scan's `retail` option (spec/02 § Retail transmit
mode) is `mode1`, `mode2` or `mode3`. A scanner at a point of sale reads
every barcode of an item and sends its host one message per item; the GS1
General Specifications describe two modes of that message for an item that
carries a linear symbol and a 2D symbol (4.15), and the GS1 implementation
guideline for 2D barcodes at retail point of sale adds a third, which sends
every symbol of the item under one label identification (7.5.2). This block
states that message for each item of the image. It reads the published `detections`
and nothing else. The option changes the walk in one case, for the
completeness of the packs: a GS1 Data Matrix that the downscaled pyramid
reads gets the input-resolution pass of the other symbologies that a QR
Code gets (07-pipeline.md property 2), so `trace.stages` then holds that
`direct` pass and `detections` what it reads. Otherwise the walk, the
budget and the trace are those of the same scan without the option.

```jsonc
{
  "mode": "mode1" | "mode2" | "mode3",  // the option; never "off" in a report
  "gtin_conflict": false,      // more than one pack: more than one GTIN
  "packs": [                   // one per GTIN-14, by their first member
    {
      "gtin": "09506000134352",        // the GTIN-14 every member carries
      "gtin_native": "9506000134352",  // ABSENT without an EAN/UPC member
      "members": [0, 1],               // indexes in detections, ascending
      "source": 0,                     // the member transmitted
      "syntax": "plain" | "element_string",
      "data": "010950600013435210L4827\u001d17271231",
      "label": "00000001",             // mode3 only: the item's label id
      "transmissions": [               // mode3 only: every member, in order
        { "source": 0, "syntax": "plain", "data": "9506000134352" },
        { "source": 1, "syntax": "element_string",
          "data": "010950600013435210L4827\u001d17271231" }
      ],
      "conflicts": ["AI (17) differs between …"]  // ABSENT when none
    }
  ],
  "restricted_circulation": [  // ABSENT when none: EAN/UPC RCNs set aside
    {
      "source": 2,                     // its index in detections
      "scope": "region" | "company",   // as its payload names it
      "data": "2012345000001",         // the digits, at the symbol's length
      "label": "00000002"              // mode3 only, after the packs'
    }
  ]
}
```

Semantics, normative:

- **Members.** A detection joins a pack when its payload is GS1 data
  without an issue that carries a GTIN: a `gs1` payload with
  `conformant: true` and a `gtin` (an EAN/UPC symbol, a GS1 `DataBar`, an
  ITF-14, FNC1 data in a GS1 carrier), or a `gs1_digital_link` payload with
  a `gtin` and an `element_string` (spec/05) in a QR Code or a Data Matrix.
  Anything else stays out of every pack and is never transmitted: a URL,
  text, GS1 syntax read without FNC1 in first position, GS1 data or a
  Digital Link in a symbology that does not carry it, a Digital Link whose
  GS1 data has an issue, a compressed Digital Link URI, a `DataBar` known to
  continue in a 2D component that was not read (its payload is then not
  conformant), an EAN/UPC symbol whose digits are a Restricted Circulation
  Number (`restricted_circulation` below). Every detection stays in
  `detections`, members included. A `DataBar` whose decoder does not report
  that link is its GTIN alone (05-payloads.md) and joins the pack of that
  GTIN.
- **A Digital Link with issues of the URI's form alone is a member**,
  although it is not conformant: a sign to percent-encode, an invalid
  escape, a character outside the URI character set, a host that no domain
  name writes, a trailing slash, a legacy form that the option reads
  (05-payloads.md § GS1 Digital Link). Its GTIN and its other values are read
  and checked as those of a conformant link, so to leave it out would lose
  the product at the till for a fault of the address. Its payload still says
  `conformant: false` and names each issue, for whoever prints the next
  label. The compressed URI is the one form that stays out: it carries no
  check digit, so its GTIN is in doubt, and its payload states neither a
  `gtin` nor an `element_string`.
- **Grouping.** Members with the same `gtin` form one pack; packs come in
  the order of their first member, and each lists its members in
  detection order. Two physical items with the same GTIN in one image are
  one pack: a still image cannot tell them apart.
- **`gtin_native`**: the GTIN at the length of the pack's first EAN/UPC
  member: 13 digits for an EAN-13, 12 for a UPC-A or a UPC-E (its UPC-A
  expansion), 8 for an EAN-8.
- **Mode 1** sends the GTIN alone: `source` is the first EAN/UPC member,
  else the first member; `syntax` is `plain` and `data` is `gtin_native`
  when the pack has an EAN/UPC member, else the 14 digits of `gtin`.
- **Mode 2** sends the item's richest data: `source` is a QR Code or Data
  Matrix member first, then the member with the most elements, then the
  lowest index. An EAN/UPC source sends its native GTIN and an ITF-14 its
  14 digits (`plain`); any other source sends a GS1 element string
  (`element_string`): the one a Digital Link URI states (spec/05), or the
  member's elements in symbol order, with a GS (U+001D) after a value of
  no predefined length that another element follows, and nowhere else.
- **Mode 3** sends every symbol of the item (2D Barcodes at Retail POS
  7.5.2): `transmissions` lists each member once, in member order, with
  what mode 2 would send of it as a source (an EAN/UPC symbol's
  `gtin_native`, an ITF-14's 14 digits, the element string of any other
  member). A host receives each one after the pack's `label`. `source`,
  `syntax` and `data` are those mode 2 picks: the one set of data a host
  keeps for the item, since a host processes only one set of data per item
  (7.5.2).
- **`label`**: mode 3 only, the item's 8-digit label identification, which
  a scanner puts before each symbol it sends so that the host can tell
  which symbols belong to one item: the 1-based rank of the pack in
  `packs` zero-filled (`00000001`), then for each set-aside number its
  rank after the packs' (`restricted_circulation`). The same image gives
  the same labels; a label is a rank within one report, not an identifier
  that holds across images or frames.
- **`data`** carries no symbology identifier: `content.symbology_identifier`
  of the source detection is the one a reader would prefix.
- **`conflicts`**: each AI other than (01) that two members of the pack
  state with different values, once, in the order the members first state
  it: `AI (17) differs between the symbols of this item: 271231 in
  detection 0, 281231 in detection 1 (GenSpecs 4.15.1)`, each value with
  the first detection that states it. Stable wording: consumers may match
  it. An AI that one member states alone is no conflict (a 2D symbol adds
  data to the linear one), and neither is a value two members agree on.
- **`gtin_conflict`** is `packs.length > 1`: several items, or one item
  whose symbols disagree on the GTIN. A still image cannot tell which; the
  host decides. A Restricted Circulation Number never counts.
- **`restricted_circulation`**: each EAN-13, EAN-8, UPC-A or UPC-E symbol
  whose conformant digits are a Restricted Circulation Number (its payload
  names the scope, spec/05), in detection order. An RCN is no GTIN (GS1
  General Specifications 1.2.2.2.1): no pack takes it and it never sets
  `gtin_conflict`, so an item marked with an RCN linear symbol and a GTIN
  2D symbol, as a retailer may mark it while it moves from RCNs to GTINs
  (2D Barcodes at Retail POS 6.2.2), is one pack, its 2D GTIN's, and one
  number set aside. A host that prices from the RCN reads `data`, the
  digits at the symbol's length: 13 for an EAN-13, 12 for a UPC-A or a
  UPC-E (its UPC-A expansion), 8 for an EAN-8. Each symbol is listed, two
  with the same digits included. Key absent when there is none, in every
  mode, so a report without an RCN keeps its bytes.
- **Partial reports.** The block is as complete as `detections`: a cut
  report (`trace.budget_exhausted: true`) or one whose detections reached
  their capacity (`trace.saturation.detections: true`) can miss a member.
  On a wide image, the downscaled pyramid can erase a narrow symbol
  (07-pipeline.md property 2). A pyramid that reads a QR Code, or under
  the option a GS1 Data Matrix, is completed at input resolution, so a
  narrow linear symbol beside it is read and joins its pack. A pyramid
  that reads no QR Code and no GS1 Data Matrix is not: a narrow symbol
  beside what it read (a DataBar beside an EAN-13, or beside a Data Matrix
  that holds no GS1 data) can stay unread, and its pack then misses that
  member.

## Machine-readable mirrors

- JSON Schema: [`scan-report.schema.json`](scan-report.schema.json)
- TypeScript: `bindings/report-types.d.ts` (shipped in both npm packages)
- Golden examples: [`examples/`](examples/) — produced by the real binary,
  CI-validated against both the serde types and the schema.

Validate a report against the schema of the release that produced it: the
tag matching `versions.scanner`. The copy on the default branch describes
the next release, and its `const` markers reject reports of other contract
versions. A report whose `pipeline` or `score_contract` differs from the
consts of the schema at the tag its `versions.scanner` names comes from a
development build: validate it against the schema of the commit that built
it.
