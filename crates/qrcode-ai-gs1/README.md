# GS1 Element Strings and Digital Link for Rust

<!-- qrcode-ai-readme-actions:v2 -->

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=Help%20me%20understand%20GS1%20Element%20Strings%20and%20Digital%20Link%20for%20Rust%20%28crates%2Fqrcode-ai-gs1%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Use%20this%20crate%20when%20your%20program%20holds%20GS1%20data%20as%20text%20and%20needs%20its%20elements%2C%20the%20problems%20a%20conformant%20reader%20would%20report%2C%20and%20its%20GS1%20Digital%20Link%20form.%20It%20reads%20the%20element%20string%20a%20scanner%20transmits%20for%20a%20GS1%20symbol%2C%20checks%20every%20value%20against%20the%20GS1%20Barcode%20Syntax%20Dictionary%2C%20and%20converts%20between%20element%20strings%20and%20Digital%20Link%20URIs%20without%20a%20network%20request.%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fcrates%2Fqrcode-ai-gs1%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Frust%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Frust%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=Help%20me%20understand%20GS1%20Element%20Strings%20and%20Digital%20Link%20for%20Rust%20%28crates%2Fqrcode-ai-gs1%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Use%20this%20crate%20when%20your%20program%20holds%20GS1%20data%20as%20text%20and%20needs%20its%20elements%2C%20the%20problems%20a%20conformant%20reader%20would%20report%2C%20and%20its%20GS1%20Digital%20Link%20form.%20It%20reads%20the%20element%20string%20a%20scanner%20transmits%20for%20a%20GS1%20symbol%2C%20checks%20every%20value%20against%20the%20GS1%20Barcode%20Syntax%20Dictionary%2C%20and%20converts%20between%20element%20strings%20and%20Digital%20Link%20URIs%20without%20a%20network%20request.%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fcrates%2Fqrcode-ai-gs1%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Frust%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Frust%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=Help%20me%20understand%20GS1%20Element%20Strings%20and%20Digital%20Link%20for%20Rust%20%28crates%2Fqrcode-ai-gs1%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Use%20this%20crate%20when%20your%20program%20holds%20GS1%20data%20as%20text%20and%20needs%20its%20elements%2C%20the%20problems%20a%20conformant%20reader%20would%20report%2C%20and%20its%20GS1%20Digital%20Link%20form.%20It%20reads%20the%20element%20string%20a%20scanner%20transmits%20for%20a%20GS1%20symbol%2C%20checks%20every%20value%20against%20the%20GS1%20Barcode%20Syntax%20Dictionary%2C%20and%20converts%20between%20element%20strings%20and%20Digital%20Link%20URIs%20without%20a%20network%20request.%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fcrates%2Fqrcode-ai-gs1%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Frust%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Frust%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=Help%20me%20understand%20GS1%20Element%20Strings%20and%20Digital%20Link%20for%20Rust%20%28crates%2Fqrcode-ai-gs1%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Use%20this%20crate%20when%20your%20program%20holds%20GS1%20data%20as%20text%20and%20needs%20its%20elements%2C%20the%20problems%20a%20conformant%20reader%20would%20report%2C%20and%20its%20GS1%20Digital%20Link%20form.%20It%20reads%20the%20element%20string%20a%20scanner%20transmits%20for%20a%20GS1%20symbol%2C%20checks%20every%20value%20against%20the%20GS1%20Barcode%20Syntax%20Dictionary%2C%20and%20converts%20between%20element%20strings%20and%20Digital%20Link%20URIs%20without%20a%20network%20request.%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fcrates%2Fqrcode-ai-gs1%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Frust%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Frust%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

Choose an AI assistant to explain this destination using its public sources. Gemini opens gemini.google.com. Gemini, Copilot, DeepSeek, Meta AI and Qwen require pasting the prompt below; the other links include it in their URL. Sign-in or a manual paste may still be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
Help me understand GS1 Element Strings and Digital Link for Rust (crates/qrcode-ai-gs1/README.md) for QR Code & Barcode Scanner, the open-source scanner. Source documentation; publication is not implied. Provided README context (verify against the sources): Use this crate when your program holds GS1 data as text and needs its elements, the problems a conformant reader would report, and its GS1 Digital Link form. It reads the element string a scanner transmits for a GS1 symbol, checks every value against the GS1 Barcode Syntax Dictionary, and converts between element strings and Digital Link URIs without a network request. Read the public documentation below. Explain what this destination does, its documented installation or access steps, a minimal example if supported, prerequisites, limitations and license. Distinguish published packages from working source and preparation. Cite your sources; if a page is unavailable or a fact cannot be checked, say so. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/crates/qrcode-ai-gs1/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/sdk/rust https://qrcode-ai.com/en-US/barcode-scanner/sdk/rust https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

Use this crate when your program holds GS1 data as text and needs its elements, the problems a conformant reader would report, and its GS1 Digital Link form. It reads the element string a scanner transmits for a GS1 symbol, checks every value against the GS1 Barcode Syntax Dictionary, and converts between element strings and Digital Link URIs without a network request.

`qrcode-ai-gs1` is the GS1 layer of the [QR Code & Barcode Scanner](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust) engine, packaged as a crate of its own so that it works without the scanner, an image or a decoder.

The [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) are QR Code AI’s browser scanning entry points. For the corresponding development route, the [QR code scanner Rust guide](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/rust) and [barcode scanner Rust guide](https://qrcode-ai.com/en-US/barcode-scanner/sdk/rust) describe the scanner engine that reads GS1 data with this crate. If a product page is unavailable, the instructions and references in this README remain the starting point for this crate.

To prepare a test symbol with a known payload, use the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator). Keep the original element string with the exported image so that you can compare what a scan reports with the data you intended to encode.

## What it reads

- **Element strings**, as a reader transmits them for GS1-128, GS1 DataMatrix, GS1 QR Code and
  GS1 DataBar: Application Identifiers (AIs) and their values concatenated, with a GS character
  (`\u{1d}`, the transmitted FNC1) after each variable-length value that another follows.
  `parse_gtin` reads the GTIN that GS1 DataBar and ITF-14 symbols carry under AI (01) by
  definition, `parse_ean_upc` the digits of an EAN/UPC symbol.
- **Every value**, checked against the AI table of the GS1 Barcode Syntax Dictionary: its
  length, its character set and the GS1 Barcode Syntax Tests the dictionary names for it (check
  digits, dates, country and currency codes and the others).
- **The AIs of one symbol together**, against the dictionary's association rules: a pair that
  must not appear together, an AI that another one requires.
- **Restricted Circulation Numbers**: only an EAN-13, EAN-8, UPC-A or UPC-E symbol may carry
  one, and no AI (GS1 General Specifications 1.2.2.2.1). A GTIN-keyed AI, (01), (02), (03) and
  the GTIN part of (8006) and (8026), whose GS1 Prefix is that of an RCN is an issue, in an
  element string and in a Digital Link URI alike; `parse_ean_upc` reports none.
- **GS1 Digital Link URIs**, on any host and below any path prefix, read and written offline:
  the primary key and its qualifiers in the path, the data attributes in the query string, the
  element string the URI states and its canonical form on `https://id.gs1.org`.
- **GS1 Prefixes**: what the GS1 Prefix of a GTIN says the number is for, a GS1 Company
  Prefix, a GTIN-8, a Restricted Circulation Number, books, coupons or a reserved range.

Nothing here fails: each problem becomes one issue string that names the AI and cites the rule
it breaks. A requirement that another symbol on the same item may meet is reported apart, in
`requisites`. Nothing reads the clock or the network.

## Install

```sh
cargo add qrcode-ai-gs1
```

Check on [crates.io](https://crates.io/crates/qrcode-ai-gs1) that the version you select exists
before installation: a source revision and a registry release are available separately. The
minimum Rust version is the `rust-version` of the crate's manifest. The `serde` feature derives
`Serialize` and `Deserialize` for `Gs1Element`, `DigitalLinkRefusal` (tagged by `reason`) and
`Gs1PrefixRange` (a snake-case string).

## Read an element string

```rust
use qrcode_ai_gs1::{element_string_of, parse_element_string};

// (01) GTIN, (10) batch ended by a GS, (17) expiry date.
let data = parse_element_string("010950600013435210ABC123\u{1d}17261231");
assert!(data.issues.is_empty());
assert_eq!(data.gtin.as_deref(), Some("09506000134352"));
let pairs: Vec<(&str, &str)> = data
    .elements
    .iter()
    .map(|element| (element.ai.as_str(), element.value.as_str()))
    .collect();
assert_eq!(pairs, [("01", "09506000134352"), ("10", "ABC123"), ("17", "261231")]);

// And back: the elements written as a reader transmits them.
assert_eq!(element_string_of(&data.elements), "010950600013435210ABC123\u{1d}17261231");

// A wrong check digit is an issue that cites its rule; the elements are still read.
let wrong = parse_element_string("0109506000134353");
assert_eq!(wrong.issues.len(), 1);
assert!(wrong.issues[0].contains("check digit"));
assert_eq!(wrong.gtin.as_deref(), Some("09506000134353"));
```

## Classify a GS1 Prefix

```rust
use qrcode_ai_gs1::{Gs1PrefixRange, gs1_prefix_range};

// An EAN-13 under GS1 Prefix 20 to 29 is a Restricted Circulation Number, valid only in the
// area its GS1 Member Organisation defines: no GTIN, and no AI may carry it.
let range = gs1_prefix_range("2012345000008");
assert_eq!(range, Some(Gs1PrefixRange::RestrictedWithinRegion));
assert!(range.is_some_and(Gs1PrefixRange::is_restricted_circulation));

// A GTIN-8 keeps its range in every length that holds it, AI (01) included.
assert_eq!(gs1_prefix_range("95012346"), Some(Gs1PrefixRange::Gtin8));
assert_eq!(gs1_prefix_range("00000095012346"), Some(Gs1PrefixRange::Gtin8));
```

`gs1_prefix_range` reads 8, 12, 13 or 14 digits after Tables 1-4 and 1-5 of the GS1 General
Specifications, without checking the check digit. The `serde` feature serializes the range as a
snake-case string.

## Convert a Digital Link URI

```rust
use qrcode_ai_gs1::{digital_link_of, parse_digital_link};

// A Digital Link URI, on any host, to the element string it states and its canonical form.
let uri = "https://example.com/01/19523123123336/22/TEST/10/ABC/21/XYZ";
let link = parse_digital_link(uri, false).expect("a GS1 Digital Link URI");
assert!(link.issues.is_empty());
assert_eq!(
    link.element_string.as_deref(),
    Some("011952312312333622TEST\u{1d}10ABC\u{1d}21XYZ")
);
let canonical = "https://id.gs1.org/01/19523123123336/22/TEST/10/ABC/21/XYZ";
assert_eq!(link.canonical.as_deref(), Some(canonical));

// And back: the Digital Link URI of a set of elements, on the canonical resolver.
assert_eq!(digital_link_of(&link.elements).as_deref(), Some(canonical));

// A URL whose path names no GS1 key is no Digital Link.
assert!(parse_digital_link("https://example.com/about", false).is_none());
```

The second argument of `parse_digital_link` also reads the forms that URI Syntax 1.3.0
removed (the convenience alphas such as `/gtin/`), each with an issue.

`digital_link_refusal` says why a URI is not read, with the same arguments: no allowed
scheme or host, a path that does not end in `/AI/value` pairs, an AI that is no Digital Link
primary key, a primary key whose value fails a check (with that check's issue), or a removed
form. It answers `None` exactly when `parse_digital_link` reads the URI.

```rust
use qrcode_ai_gs1::{DigitalLinkRefusal, digital_link_refusal};

// An SSCC whose check digit is wrong: the address names a GS1 key it cannot read.
let reason = digital_link_refusal("https://example.com/00/195201234567891235", false);
assert!(matches!(reason, Some(DigitalLinkRefusal::KeyValueRefused { ref ai, .. }) if ai == "00"));
```

## Standards

| Standard | Version | What it gives this crate |
|---|---|---|
| GS1 General Specifications | Release 26.0 (January 2026) | The AIs, the check digit (7.9.1), the GS1 Prefix ranges (Tables 1-4 and 1-5) and the section each issue cites |
| GS1 Barcode Syntax Dictionary and GS1 Barcode Syntax Tests | Release 2026-01-27, also `DICTIONARY_RELEASE` | The AI table, the linters and the association rules |
| GS1 Digital Link URI Syntax | 1.7.0 | Reading, checking and writing Digital Link URIs |

## Licensing and trademarks

The crate's own code is under the MIT License. It vendors the GS1 Barcode Syntax Dictionary
(Copyright GS1 AISBL and its named contributors, Apache License 2.0) unchanged in
`third_party/gs1-syntax-dictionary/`, and holds the AI table generated from it and a Rust
rewrite of the reference linters, so a package of it is `MIT AND Apache-2.0`. It carries
`LICENSE`, `LICENSE-APACHE-2.0` and the
[NOTICE](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/crates/qrcode-ai-gs1/third_party/gs1-syntax-dictionary/NOTICE)
that names that material and how it was changed. Read the
[licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md)
and the license packaged with the exact version you install.

GS1 is a registered trademark of GS1 AISBL. This crate is not an official GS1 product and is
not endorsed by GS1.

<!-- qrscan-source-license:v1 -->

## Source license

Project-authored scanner code and documentation in this checkout are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute this source in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version. A pinned engine, adapter or bundle may therefore have different terms from this working source. Read its packaged license and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) before reuse. The source change does not replace an archive or publish a new version.

<!-- /qrscan-source-license:v1 -->
