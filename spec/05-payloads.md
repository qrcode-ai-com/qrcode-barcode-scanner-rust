# 05 · Payload classification

`detection.payload` is an internally-tagged union (`"kind"` discriminator,
snake_case). Classification is TOTAL — anything unparseable is
`{"kind":"text"}`, never an error. Values are split structurally but NOT
percent-decoded (presentation belongs to the consumer). Parse leniently:
new kinds may appear (additive evolution) — treat an unknown `kind` as
`text`.

## Symbology-aware routing

Classification starts from the detection's symbology and content. The first
matching row wins:

| Condition | Route |
|---|---|
| FNC1 in first position (`content.fnc1` `first`: QR `]Q3`/`]Q4` · Data Matrix `]d2`/`]d5` · Code 128 `]C1` = GS1-128) | `gs1` element string over `content.text`. When `content.charset` is `unknown`, no element string is parsed: `{"kind":"gs1","elements":[],"gtin":null,"conformant":false,"issues":["content has no verified text reading (charset unknown): element string not parsed"]}` |
| retail 1D (`ean13` · `ean8` · `upc_a` · `upc_e`) | `gs1` — the symbol IS a GTIN: AI 01, value zero-padded to 14, `conformant` = the mod-10 check digit. **UPC-E is first expanded to its 12-digit UPC-A**: its check digit and GTIN are defined by the expansion. |
| `data_bar` (GS1 DataBar Omnidirectional, Truncated, Stacked, Stacked Omnidirectional; `content.text` is always 14 digits) | `gs1`, as the retail row: AI 01 = the 14 digits. GS1 General Specifications 5.5.4.1: these symbols always carry AI (01), transmitted as `]e0` `01` + the 14 digits. When the symbol's linkage flag (ISO/IEC 24724) announces a 2D composite component, which the scanner does not read: `conformant` `false` and the issue `"linked composite component not read: the element string continues in the 2D component (ISO/IEC 24723; linkage flag, ISO/IEC 24724)"` (stable wording); `content` is the GTIN-14 alone. |
| `data_bar_expanded` whose `content.text` starts with a bracket marker (`(` + 2 to 4 ASCII digits + `)`, the decoding engine's rendering, e.g. `(01)09506000134352(10)ABC123`) | `gs1` — the element string the markers denote (each AI followed by its value, a GS between elements), classified as FNC1 data (first row). A value containing a marker-shaped sequence is ambiguous in that form and is split there. Any other `data_bar_expanded` text: the rows below. GS1 General Specifications 5.5: DataBar Expanded carries GS1 element strings only. |
| `itf` whose `content.text` is exactly 14 ASCII digits with a valid mod-10 check digit (ITF-14) | `gs1`: AI 01 = the 14 digits, `conformant` `true`. Any other ITF text, a 14-digit one with a wrong check digit included: the rows below. GS1 General Specifications 5.3 (ITF-14); the AIM identifier `]I1` states the validated check digit. |
| `content.charset` is `unknown` | `{"kind":"text"}`. No structured reading (URL, Wi-Fi credentials, crypto address, vCard…) is ever built from bytes the scanner could not read. |
| FNC1 in second position (`content.fnc1` `second`: QR `]Q5`/`]Q6` · Data Matrix `]d3`/`]d6` · Code 128 `]C2`) | the text classifier below WITHOUT the no-FNC1 GS1 sniff: the data (application indicator first, e.g. `37abc`) belongs to an AIM-assigned application, never to GS1. |
| everything else | the text classifier below |

Text read under a declared ECI, or with a decoder label (`eci`, `gb18030`,
or any label with `content.eci` present), classifies like any other text.

## Kinds

| `kind` | Trigger | Fields |
|---|---|---|
| `url` | `http://` / `https://` (case-insensitive) | `url` |
| `gs1_digital_link` | URL whose path matches GS1 DL grammar (below) | `url`, `elements[]`, `gtin`, `conformant`, `issues[]` |
| `gs1` | FNC1-in-first-position symbol (`content.fnc1` `first`), a GS1 linear carrier (EAN/UPC, DataBar, bracketed DataBar Expanded, ITF-14: routing above) OR sniffed element string (symbols without FNC1 only) | `elements[]`, `gtin`, `conformant`, `issues[]` |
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

- `elements`: parsed `{ai, value}` pairs in symbol order.
- `gtin`: the AI 01 value when present — **as written**; check
  `conformant`/`issues` before trusting it.
- `conformant`: `true` iff EVERY element parsed and validated against the
  GenSpecs subset (check digits §7.2.7, YYMMDD dates §3.4, CSET 82
  charset, predefined lengths §7.8.4; for Digital Link additionally: path
  order 01→22→10→21, 14-digit GTIN law, qualifier formats per DL URI
  Syntax 1.6) AND the element string is the symbol's whole message: a GS1
  DataBar linked to a composite component the scanner did not read is not
  conformant (routing above). `conformant` is `true` exactly when `issues`
  is empty.
- `issues`: human-readable strings, **each citing its violated criterion**
  (e.g. `"AI 01: check digit invalid for '…' (GenSpecs 7.2.7)"`). Show
  them verbatim — they are the regenerate-guidance.

### The GS1 situations a consumer must distinguish

| Situation | `kind` | `conformant` | Machine discriminator | Meaning |
|---|---|---|---|---|
| FNC1 in first position (QR, Data Matrix, GS1-128), every element valid | `gs1` | `true` | `content.fnc1` = `first` | an element string whose every element passed the syntax checks above; `fnc1: first` says the symbol signals GS1 mode, not where its indicator stands |
| GS1 linear carrier (EAN/UPC, DataBar, DataBar Expanded, ITF-14), every element valid | `gs1` | `true` | `symbology` (`content.fnc1` absent) | the symbology carries GS1 data by definition: no FNC1 to signal. A DataBar linked to a composite component the scanner did not read is `false`, with that issue: read the 2D component with another reader. Never advise regenerating these. |
| GS1 Digital Link URI, valid | `gs1_digital_link` | `true` | — | the Sunrise-2027 retail form; also a working URL |
| GS1 SYNTAX in a plain QR (no FNC1) | `gs1` | `false` + FNC1 issue | QR family and `content.fnc1` absent | the classic generator mistake: flag "regenerate with GS1 mode". Other symbologies may leave `fnc1` absent because they do not report it: never advise regenerating them from this row alone. |
| GS1 mode, no verified text reading | `gs1` | `false`, `elements` `[]`, the not-parsed issue | `content.fnc1` = `first` and `content.charset` = `unknown` | the symbol IS in GS1 mode but its data could not be read as text (unsupported or unlocated ECI, undecodable bytes). Never advise "regenerate with GS1 mode"; use `content.raw`. |

The no-FNC1 sniff is conservative: the whole payload must parse
issue-free AND carry a check-digit-valid GTIN or an **interior** GS byte
(0x1D). A leading GS is a stripped transmission artifact and does NOT
count as evidence, so plain numeric text (phone numbers, dates, order
IDs) — with or without a leading GS — stays `text`.

### Scope honesty

The validator covers the retail/product AI subset (00·01·02·10-22·30·37·
240/241/250/251·310n-369n·41x·8005·8011·8019·8020·8200·90-99). Unknown
AIs are flagged as issues and force `conformant: false` — never silently
accepted. This is a SYNTAX validator, not a full GenSpecs engine.
