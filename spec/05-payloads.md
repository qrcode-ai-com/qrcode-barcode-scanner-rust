# 05 · Payload classification

`detection.payload` is an internally-tagged union (`"kind"` discriminator,
snake_case). Classification is TOTAL — anything unparseable is
`{"kind":"text"}`, never an error. Values are split structurally but NOT
percent-decoded (presentation belongs to the consumer), except the GS1
element values of a Digital Link, which its grammar percent-encodes and
which are checked as GS1 data (below). Parse leniently:
new kinds may appear (additive evolution) — treat an unknown `kind` as
`text`.

## Symbology-aware routing

Classification starts from the detection's symbology and content. The first
matching row wins:

| Condition | Route |
|---|---|
| FNC1 in first position (`content.fnc1` `first`: QR `]Q3`/`]Q4` · Data Matrix `]d2`/`]d5` · Code 128 `]C1` = GS1-128 · Aztec Code `]z1`) | `gs1` element string over `content.text`. When `content.charset` is `unknown`, no element string is parsed: `{"kind":"gs1","elements":[],"gtin":null,"conformant":false,"issues":["content has no verified text reading (charset unknown): element string not parsed"]}`. In a symbology that is no GS1 data carrier (GS1 General Specifications 5.1.1: anything but QR Code, Data Matrix, GS1-128 and the GS1 linear symbologies; Micro QR Code is excluded by name, 5.7.1), the elements are read, `conformant` is `false` and the first issue is the carrier issue, e.g. `"Aztec Code is not a GS1 data carrier: its FNC1 data is read as GS1 element strings, but GS1 applications expect a GS1 carrier such as GS1 DataMatrix or GS1 QR Code (GenSpecs 5.1.1)"` (stable wording; the name is the symbology's, and Micro QR Code cites `GenSpecs 5.1.1, 5.7.1`). |
| retail 1D (`ean13` · `ean8` · `upc_a` · `upc_e`) | `gs1` — the symbol IS a GTIN: AI 01, value zero-padded to 14, checked as the element string `01` + those 14 digits (the mod-10 check digit). **UPC-E is first expanded to its 12-digit UPC-A**: its check digit and GTIN are defined by the expansion. |
| `data_bar` (GS1 DataBar Omnidirectional, Truncated, Stacked, Stacked Omnidirectional; `content.text` is always 14 digits) | `gs1`, as the retail row: AI 01 = the 14 digits. GS1 General Specifications 5.5.4.1: these symbols always carry AI (01), transmitted as `]e0` `01` + the 14 digits. The scanner does not read a 2D composite component. The pinned decoder takes the linkage flag (ISO/IEC 24724) off the symbol value without reporting it, so a symbol printed with a composite component is its GTIN-14 like any other. When a decoder reports the flag, the payload is not conformant and carries the issue `"linked composite component not read: the element string continues in the 2D component (ISO/IEC 24723; linkage flag, ISO/IEC 24724)"` (stable wording); `content` is the GTIN-14 alone. |
| `data_bar_limited` (GS1 DataBar Limited; `content.text` is always 14 digits, the indicator digit 0 or 1) | `gs1`, as the `data_bar` row: AI 01 = the 14 digits (ISO/IEC 24724; transmitted as `]e0` `01` + the 14 digits). |
| `data_bar_expanded` whose `content.text` starts with a bracket marker (`(` + 2 to 4 ASCII digits + `)`, the decoding engine's rendering, e.g. `(01)09506000134352(10)ABC123`) | `gs1` — the element string the markers denote (each AI followed by its value, a GS between elements), classified as FNC1 data (first row). A value containing a marker-shaped sequence is ambiguous in that form and is split there. Any other `data_bar_expanded` text: the rows below. GS1 General Specifications 5.5: DataBar Expanded carries GS1 element strings only. |
| `itf` whose `content.text` is exactly 14 ASCII digits with a valid mod-10 check digit (ITF-14) | `gs1`: AI 01 = the 14 digits, checked as the retail row. Any other ITF text, a 14-digit one with a wrong check digit included: the rows below. GS1 General Specifications 5.3 (ITF-14); the AIM identifier `]I1` states the validated check digit. |
| `content.charset` is `unknown` | `{"kind":"text"}`. No structured reading (URL, Wi-Fi credentials, crypto address, vCard…) is ever built from bytes the scanner could not read. |
| FNC1 in second position (`content.fnc1` `second`: QR `]Q5`/`]Q6` · Data Matrix `]d3`/`]d6` · Code 128 `]C2`) | the text classifier below WITHOUT the no-FNC1 GS1 sniff: the data (application indicator first, e.g. `37abc`) belongs to an AIM-assigned application, never to GS1. |
| everything else | the text classifier below; its no-FNC1 GS1 sniff names the symbology's criterion (§ The GS1 situations a consumer must distinguish) |

Text read under a declared ECI, or with a decoder label (`eci`, `gb18030`,
or any label with `content.eci` present), classifies like any other text.
Whatever the route, a GS1 Digital Link read from a symbology other than QR
Code and Data Matrix is not conformant, with the carrier issue first
(§ GS1 Digital Link).

## Kinds

| `kind` | Trigger | Fields |
|---|---|---|
| `url` | `http://` / `https://` (case-insensitive) | `url` |
| `gs1_digital_link` | URL whose path holds a GS1 Digital Link (below) | `url`, `elements[]`, `gtin`, `conformant`, `issues[]`, `requisites[]?`, `element_string?`, `canonical?`, `ignored[]?`, `compressed?` |
| `gs1` | FNC1-in-first-position symbol (`content.fnc1` `first`), a GS1 linear carrier (EAN/UPC, DataBar, DataBar Limited, bracketed DataBar Expanded, ITF-14: routing above) OR sniffed element string (symbols without FNC1 only) | `elements[]`, `gtin`, `restricted_circulation?`, `conformant`, `issues[]`, `requisites[]?`, `digital_link?` |
| `wifi` | `WIFI:` | `ssid`, `security`, `password?`, `hidden` |
| `email` | `mailto:` / `MATMSG:` | `to`, `subject?`, `body?` |
| `sms` | `sms:` / `SMSTO:` | `number`, `body?` |
| `tel` | `tel:` | `number` |
| `geo` | `geo:lat,lon` (validated ranges) | `lat`, `lon` |
| `me_card` | `MECARD:` | `name?`, `tel?`, `email?`, `url?` |
| `crypto` | `bitcoin:` (BIP-21) / `ethereum:` (ERC-681) | `scheme`, `address`, `amount?`¹ |
| `v_card` | `BEGIN:VCARD` | `raw` |
| `v_event` | `BEGIN:VEVENT` | `raw` |
| `text` | fallback | — |

¹ `amount` is the BIP-21 display value as written; ERC-681 `value` (wei
notation) is deliberately NOT mapped to it.

## GS1 — the conformance verdict

Both GS1 kinds carry the same verdict shape:

- `elements`: parsed `{ai, value}` pairs in symbol order. An AI that the
  dictionary does not define is left out (its issue says so).
- `gtin`: the AI 01 value when present — **as written**; check
  `conformant`/`issues` before trusting it. For an EAN/UPC symbol, its
  digits zero-filled to 14, also when they are a Restricted Circulation
  Number (`restricted_circulation`).
- `restricted_circulation`: an EAN-13, EAN-8, UPC-A or UPC-E symbol whose
  digits are a **Restricted Circulation Number** (RCN), not a GTIN
  (GenSpecs 1.2.2.2.1): the scope it is valid in, `region` (GS1 Prefixes
  02 and 20 to 29: one geographic region, under rules its GS1 Member
  Organisation sets, such as variable-measure items) or `company` (GS1
  Prefixes 04 and 0000000, GS1-8 Prefixes 000 to 099 and 200 to 299: one
  company, for its own use). A UPC-E also carries company numbers that its
  digits alone do not show (GenSpecs 2.1.11.3: local assigned, retailer
  zero-suppression and velocity codes): those that the test of 7.10
  (Figure 7-16) calls restricted, such as `00100052` and `00799997`, are
  `company`. The same twelve digits in a UPC-A (`001000000052`) are a GTIN:
  2.1.11.3 gives these numbers to the UPC-E alone, and Tables 1-4 and 1-6
  give their prefixes to companies, though the overview of Figure 7-6 marks
  U.P.C. 001 to 007 as restricted in both symbols. These four symbols are the
  only ones that may carry an RCN, so it is no issue there and the payload
  stays conformant, with `elements` and `gtin` as for a GTIN; it has no
  `digital_link`, since no AI may carry an RCN. The key is absent for any
  other number and any other payload, so a report without an RCN keeps its
  bytes.
- `conformant`: `true` exactly when `issues` is empty: every element was
  read and validated against the GS1 Barcode Syntax Dictionary (below),
  the elements of the symbol satisfy the association rules that hold
  within one symbol, the data is
  in a GS1 data carrier, and the element string is the symbol's whole
  message (a GS1 DataBar whose decoder reports a linkage flag is not
  conformant: routing above). A Digital Link also obeys
  its URI grammar and is read from a QR Code or a Data Matrix (below).
- `issues`: human-readable strings, **each citing its violated criterion**
  in parentheses at the end (e.g. `"AI (01) value '09506000134353': the
  numeric check digit is incorrect (GenSpecs 7.9.1; GS1 Barcode Syntax
  Tests: csum)"`). Show them verbatim — they are the regenerate-guidance.
  Section numbers are those of the GS1 General Specifications, Release
  26.0; a linter is named as the GS1 Barcode Syntax Tests name it.
- `requisites`: the requirements of the **trade item** that this symbol
  does not meet, in the same form as `issues` (e.g. `"AI (37) requires
  (00): none is in this symbol; another symbol on the same item may carry
  it (GenSpecs 4.13.2, Table 4-5)"`). GS1 states the mandatory
  associations per trade item (GenSpecs 4.13.2) and a scanner reads one
  symbol, so another symbol on the same item may meet them: they never
  change `conformant`. The key is absent when the list is empty, so a
  report with no requisite keeps its bytes. A consumer that sees every
  symbol of the item (a label, a pallet) can check them across symbols.

### GS1 syntax

Element strings (FNC1 data, the bracketed text of DataBar Expanded, the
GTIN of a linear carrier) are checked against the GS1 Barcode Syntax
Dictionary, release 2026-01-27 (541 AIs; Apache-2.0, vendored in
`crates/qrcode-ai-gs1/third_party/gs1-syntax-dictionary/`), as the GS1
Syntax Engine checks them:

- **AIs.** An AI the dictionary does not define is an error, `"AI (418)
  is not defined in the GS1 Barcode Syntax Dictionary 2026-01-27 (GenSpecs
  3.2, Table 3-1)"`; the element is left out. Where the AI prefix fixes
  the element's length (GenSpecs 7.8.4, Table 7-6), parsing reads on after
  it; otherwise after the next separator.
- **Values.** Length, character set (CSET N, 82, 39, 64; CSET 64 data is
  a canonical base64url encoding, RFC 4648 §5 with optional padding, as
  the reference linter checks it since commit 022da73 of the dictionary
  repository, after the release), component structure and every linter
  the dictionary names: check digits, dates
  (`yymmdd`, and `yymmd0` where day 00 means the end of the month: 31
  February is an error, there is no century or reference-year rule),
  times, country and currency codes, and the rest. Implied decimal
  positions may not exceed the digits of the field (GenSpecs 7.8.7).
- **Associations within one symbol** (GenSpecs 4.13), issues: AIs that
  must not appear together (`ex=`, 4.13.1), repeated AIs with different
  values, a serial component required beside a digital signature
  (8030, which signs the symbol's own data), and a made-to-order variation
  number (242) beside a GTIN, in (01), (02), (8006) or (8026), whose first
  digit is not 9: `"AI (242) goes only with the GTIN of a made-to-order
  trade item, whose first digit is 9: the GTIN of AI (01) is
  '09520123456788' (GenSpecs 4.13.2, Table 4-5)"`. The dictionary asks (242)
  for one of these AIs without looking at the digit, so this rule is read
  from Table 4-5 (and 2.6.8.1.5, 3.5.7). It is an issue, not a requisite: the
  GTIN of an item is the same in each of its symbols (4.13), so none of
  them can meet it.
- **Restricted Circulation Numbers** (GenSpecs 1.2.2.2.1), issues: only an
  EAN-13, EAN-8, UPC-A or UPC-E symbol may carry an RCN, never an AI. A
  GTIN-keyed AI, (01), (02), (03) and the GTIN part of (8006) and (8026),
  whose GS1 Prefix after the indicator digit is that of an RCN (Tables 1-4
  and 1-5) gets one issue, `"AI (01) value '02012345000001' is a Restricted
  Circulation Number for use within a geographic region, not a GTIN: no AI
  may carry one (GenSpecs 1.2.2.2.1)"`, in a GS1 DataBar, an ITF-14, an
  FNC1 element string and a Digital Link URI alike. The GS1 Syntax Engine
  does not check GS1 Prefix ranges: this is the scanner's own rule, and the
  reference's test GTIN `12312312312333` (GS1 Prefix 23 after its indicator
  digit) is one such number.
- **Requirements of the trade item** (GenSpecs 4.13.2), requisites: the
  required companions of an AI (`req=`: a lot or a date without the key
  it qualifies, a count (37) without its SSCC (00)), and the measure that
  a GTIN with indicator digit 9 (variable measure) requires. A required
  companion may be printed in another symbol on the same item, so these
  go to `requisites` and the symbol stays conformant. A Digital Link is
  checked by the same rules over all of its elements, path and query
  string. The dictionary leaves out one companion that Table 4-5 states,
  so the scanner adds it: an amount payable with its currency (393n) and
  an amount payable per unit of measure (395n) require the GTIN (01) they
  are the price of, as (392n) does (3.6.9, 3.6.11).
- **Separators** (GenSpecs 7.8.6.3): two separators in a row are an
  error; data that starts with a separator gets an issue (the elements are
  still read).
- **No cap** on the number of elements.

A split logistic label (GenSpecs 4.13.2: the SSCC in one GS1-128, the
content, its count and the lot in another) reads as two conformant
symbols, the second with the requisite its partner meets:

```json
{"kind":"gs1","elements":[{"ai":"00","value":"106141411234567897"}],"gtin":null,"conformant":true,"issues":[]}
{"kind":"gs1","elements":[{"ai":"02","value":"09506000134352"},{"ai":"37","value":"024"},{"ai":"10","value":"LOT9"}],"gtin":null,"conformant":true,"issues":[],"requisites":["AI (37) requires (00): none is in this symbol; another symbol on the same item may carry it (GenSpecs 4.13.2, Table 4-5)"]}
```

### GS1 Digital Link

A `http://` or `https://` URL is a Digital Link when its path holds one,
per GS1 Digital Link URI Syntax 1.7.0:

- **Recognition.** The scheme is `http` or `https` in any case (RFC 3986
  §3.1), and any host is accepted. The host ends at the first `/`, `?` or
  `#` (RFC 3986 §3.2): a query or a fragment right after it leaves no path,
  so `https://example.com?u=/01/…` is a plain `url`. The path is walked
  from its end as `/AI/value` pairs; the walk stops at the first segment
  that names no AI. The rightmost primary key whose value passes its
  checks (14-digit GTIN, check digit, length, character set) roots the
  Digital Link, and the segments before it are the path stem. A URL whose
  walk finds no such key is a plain `url`, whatever its look: `/2024/01/`
  followed by fourteen digits whose check digit fails, a 13-digit GTIN,
  `/gtin/`. A trailing slash after the last value is read, with an issue.
  The fragment is ignored.
- **Keys and qualifiers.** The 16 primary keys and the order of their
  key qualifiers come from the `dlpkey` attributes of the dictionary
  (`01` → `[22] [10] [21]`, or `[235]`; `414` → `[254]`, or `[7040]`;
  `8006` → `[22] [10] [21]`; …); a payment slip (`415`) requires its
  payment reference (`8020`) in the path. Another sequence is an issue.
  The free-text keys (`401`, `8004`, `8010`) take any value of their
  character set that starts with four digits and goes on, so a path that
  only looks like one (`/reports/8004/2024-q3`) is a conformant Digital
  Link: nothing in the URI tells the two apart. Four digits and nothing
  after them are no key of a path (URI Syntax 1.7.0 §6.1.1: a URI that
  its RE1 does not match is no uncompressed Digital Link URI), so
  `/reports/8004/2024` is a plain `url`, whatever query string follows.
  This rule is the scanner's reading of the URI Syntax, not of the
  dictionary: the reference GS1 Syntax Engine reads such a path. In an
  element string or a data attribute the same four digits are read as the
  dictionary reads them.
- **Query string.** Parameters are separated by `&` or `;`, the two
  delimiters of the URI grammar (URI Syntax 1.7.0 §4.11,
  `queryStringDelim`), where the reference GS1 Syntax Engine splits on
  `&` alone; a `;` inside a value is written `%3B`, as `canonical`
  writes it, and empty parameters are skipped. A
  parameter whose key is all digits is an AI, its value empty when it has
  no `=` (`?17`, an issue): one the dictionary does not define is an
  issue, one the dictionary does not permit as a data attribute (its
  `?` flag) is an issue, and a qualifier of the path's key belongs in the
  path (an issue). Any other parameter (`linkType`, `src=mail`, a lone
  word) is ignored and listed in `ignored`, as written.
- **Values.** Each value is percent-decoded (`%` and two hexadecimal
  digits; `+` is a literal in the path and a space in the query string; an
  invalid escape such as `%4g` stays literal, with an issue of the URI's
  form), then checked as an element string value (above). A decoded NUL
  is an issue, and so is an AI stated twice.
- **The URI's form.** A character outside the URI character set, an
  invalid escape, a sign that a value writes as it is and that the URI must
  percent-encode, a host character no domain holds, the trailing slash and
  a compressed path are issues of the URI's form: they leave the GS1 data
  readable. A retail mode takes a link that has no other issue into its
  pack, the compressed one excepted (01-report.md § Retail).
- **Signs to percent-encode** (DL URI Syntax 1.7.0 §4.2): `!`, `&`, `'`,
  `(`, `)`, `*`, `+`, `,`, `/`, `:`, `;`, `=` and `?` in the value of an AI,
  in the path or the query string. One issue for a value, with each sign once
  and its escape: `"AI (10) value 'A+B': the URI must percent-encode '+' as
  '%2B' (DL URI Syntax 1.7.0 §4.2)"`. The value is read as its encoded form
  would be, and `canonical` holds that form. The reference engine reads these
  signs without a word; the issue is for whoever is about to print the URI,
  since the software that finds an address in a text may cut it at one of
  them. No issue for `+` in the query string (a space there), for the `/` of a
  birth sequence (7258), which the grammar writes as it is (§4.10), nor
  outside the AI values: the path before the key, a parameter in `ignored`,
  the fragment.
- **Conversion, offline.** When the GS1 data has no issue (an issue of
  the URI's form alone allows it) and the path is not compressed,
  `element_string` is what a reader
  transmits for the URI (the AIs in the URI's order, a GS after a
  variable-length value that another follows) and `canonical` the URI on
  `https://id.gs1.org`: the path as the URI orders it, the data attributes
  in the lexical order of their AIs (4.12). A `gs1` element string with no
  issue, other than an EAN/UPC symbol's RCN, gets `digital_link`, its URI
  on `https://id.gs1.org`: the first
  primary key, the longest sequence of its qualifiers in the path (the
  first in lexical order on a tie), every other AI in the query string in
  the lexical order of the AIs, as in `canonical` (the reference engine
  writes the predefined-length ones first); absent without a primary key,
  when an AI is no data attribute, or when the key lacks a qualifier its
  path requires (no Digital Link URI states a payment slip (`415`) without
  its payment reference (`8020`)), or when the key is four digits and
  nothing after them.
- **Compressed URIs.** A final path segment of `eh` and 24 lower-case
  hexadecimal digits, or `ex` and 16 base64url characters, can carry a
  96-bit EPC binary string (GS1 Digital Link compression of EPC binary
  strings 1.0.0). The scanner decompresses an SGTIN-96 offline (header
  `0x30`, a filter value other than the reserved 5, a partition value of
  the table, a prefix and an item reference within their digits; GS1 EPC
  Tag Data Standard 2.3) to the path `/01/{gtin}/21/{serial}`, read as
  written: `compressed` is `true`, the compressed path is an issue of the
  URI's form, and a trailing slash after the segment is read as for an
  uncompressed path. Nothing in the 96 bits checks the keys, and the
  decoder computes the GTIN's check digit itself, so the decoded keys are
  unverified: an ordinary word such as `/exMAGAZINEARCHIVES` decodes to
  (01) `44127384414729`, (21) `70986584338`. Only `elements`, `issues`
  and `compressed` are filled: `gtin` is `null`, and `requisites`,
  `element_string` and `canonical` are absent. The issue says to verify
  the keys.
  The query string is no part of the compression: each of its parameters
  goes to `ignored`. Any other final segment (another EPC scheme, the
  legacy compression of Digital Link 1.1, a word such as
  `/exPloreOurProducts`) leaves a plain `url`.
- **Legacy option.** `ScanConfig::gs1_digital_link_legacy` (CLI
  `--gs1-digital-link-legacy`, off by default) also reads a GTIN of 8, 12
  or 13 digits, zero-filled to 14, and the convenience alphas of Digital
  Link 1.1 (`/gtin/`, `/ser/`, …), each with an issue of the URI's form.
- **Carriers.** The GS1 General Specifications name two carriers of GS1
  Digital Link URI syntax, QR Code and Data Matrix (5.1.1, 5.9, 5.10). The
  URI is read the same way from both: a QR Code (`]Q1`) and a Data Matrix
  (`]d1`) carrying it give the same payload. A
  Digital Link read from any other symbology (Aztec Code, PDF417, Code 128,
  Micro QR Code, rMQR, …), whatever its route, keeps its
  `gs1_digital_link` payload but is not conformant, with one issue first:
  `"Aztec Code is not a GS1 Digital Link carrier: a GS1 Digital Link URI is
  read from it, but GS1 applications expect one in a QR Code or a Data
  Matrix (GenSpecs 5.1.1, 5.9, 5.10)"` (stable wording; the name is the
  symbology's, as in the FNC1 carrier issue). Every other field stays as
  read: the URI's own issues follow, and `element_string` and `canonical`,
  when present, are the data to print in a QR Code or a Data Matrix.
- **No network.** Nothing is fetched to read a URI.

```json
{"kind":"gs1_digital_link","url":"https://example.com/01/09506000134352/10/LOT1?17=271231&src=mail","elements":[{"ai":"01","value":"09506000134352"},{"ai":"10","value":"LOT1"},{"ai":"17","value":"271231"}],"gtin":"09506000134352","conformant":true,"issues":[],"element_string":"010950600013435210LOT1\u001d17271231","canonical":"https://id.gs1.org/01/09506000134352/10/LOT1?17=271231","ignored":["src=mail"]}
```

### The GS1 situations a consumer must distinguish

| Situation | `kind` | `conformant` | Machine discriminator | Meaning |
|---|---|---|---|---|
| FNC1 in first position (QR, Data Matrix, GS1-128), every element valid | `gs1` | `true` | `content.fnc1` = `first` | an element string whose every element passed the syntax checks above; `fnc1: first` says the symbol signals GS1 mode, not where its indicator stands |
| FNC1 in first position in a symbology that is no GS1 data carrier (Aztec Code `]z1`) | `gs1` | `false` + the carrier issue first | `content.fnc1` = `first` and `symbology` | the data is GS1 element strings, read and checked, in a symbol GS1 applications do not expect: print it as GS1 DataMatrix or GS1 QR Code |
| GS1 linear carrier (EAN/UPC, DataBar, DataBar Limited, DataBar Expanded, ITF-14), every element valid | `gs1` | `true` | `symbology` (`content.fnc1` absent) | the symbology carries GS1 data by definition: no FNC1 to signal. A DataBar whose decoder reports a linkage flag is `false`, with that issue: read the 2D component with another reader. The pinned decoder does not report the flag, so a DataBar printed with a composite component is its GTIN, `true`. Never advise regenerating these. |
| EAN/UPC symbol whose digits are a Restricted Circulation Number | `gs1` | `true` | `restricted_circulation` (`region` or `company`) | a number valid only in its region or company (variable-measure or in-store items), not a GTIN: no `digital_link`. The same number under an AI (a GS1 DataBar, an ITF-14, an element string, a Digital Link URI) is `false`, with the RCN issue: GS1 permits it in EAN/UPC symbols only. |
| GS1 Digital Link URI, valid | `gs1_digital_link` | `true` | — | the Sunrise-2027 retail form; also a working URL |
| GS1 Digital Link URI in a symbology that is no Digital Link carrier (Aztec Code, PDF417, Code 128, rMQR …) | `gs1_digital_link` | `false` + the carrier issue first | `symbology` | the URI works as a link, but GS1 applications expect a Digital Link in a QR Code or a Data Matrix only: print `canonical` in one of them |
| GS1 Digital Link URI, valid data in a nonconformant form (an illegal character, an invalid escape, a sign to percent-encode, a trailing slash, a legacy form read by the option) | `gs1_digital_link` | `false` | `element_string` and `canonical` present | the GS1 data is sound: `canonical` is the URI to encode instead |
| compressed GS1 Digital Link URI (an SGTIN-96) | `gs1_digital_link` | `false` | `compressed` = `true`, `gtin` `null`, `requisites`, `element_string` and `canonical` absent | decompressed offline, keys unverified: the compressed form has no check digit, so an ordinary word can decode to a GTIN. Verify the keys before using them. |
| GS1 SYNTAX in a plain QR Code (no FNC1) | `gs1` | `false` + the FNC1 issue | `symbology` `qr_code` and `content.fnc1` absent | the classic generator mistake: the issue advises "regenerate with GS1 mode enabled" (ISO 18004 §7.4.9) |
| GS1 SYNTAX without FNC1 in another symbology | `gs1` | `false` + the FNC1 issue, citing the symbology's criterion | `symbology` and `content.fnc1` absent | the same sentence with no advice: other symbologies may leave `fnc1` absent because they do not report it, so never advise regenerating them from this row alone |
| GS1 mode, no verified text reading | `gs1` | `false`, `elements` `[]`, the not-parsed issue | `content.fnc1` = `first` and `content.charset` = `unknown` | the symbol IS in GS1 mode but its data could not be read as text (unsupported or unlocated ECI, undecodable bytes). Never advise "regenerate with GS1 mode"; use `content.raw`. |

The no-FNC1 sniff is conservative: the whole payload must parse
issue-free with no requisite open either (a production date and a lot
with no key they qualify stay `text`), AND carry a check-digit-valid GTIN or an
**interior** GS byte (0x1D). A leading GS is a stripped transmission artifact and does NOT
count as evidence, so plain numeric text (phone numbers, dates, order
IDs) — with or without a leading GS — stays `text`.

A sniffed element string carries one issue, `"FNC1-in-first-position mode
header missing — valid GS1 element syntax in a non-GS1 carrier (…)"`
(stable wording), whose parenthesis is the symbology's: `ISO 18004 §7.4.9;
regenerate with GS1 mode enabled` for a QR Code, `GenSpecs 5.6` for a Data
Matrix, `GenSpecs 5.4` for Code 128, `GenSpecs 5.1.1` for the GS1 linear
symbologies, and for a symbology that is no GS1 data carrier its exclusion
and name, e.g. `GenSpecs 5.1.1; Aztec Code is not a GS1 data carrier`
(Micro QR Code cites `GenSpecs 5.1.1, 5.7.1`).

### Scope honesty

The validator covers every AI of the GS1 Barcode Syntax Dictionary.
Unknown AIs are flagged as issues and force `conformant: false` — never
silently accepted. This is a SYNTAX validator: it does not look a GS1
Company Prefix or a key up in any registry, does not compare dates with
today, and judges one symbol at a time: what the trade item requires
beyond the symbol is listed in `requisites`, not judged.
