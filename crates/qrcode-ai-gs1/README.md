# GS1 barcode data for Rust: element strings and Digital Link

Read the data inside GS1 barcodes and GS1 QR codes: the GTIN, the batch, the expiry date and the serial number. This crate parses the text a scanner returns for a GS1-128, GS1 DataMatrix, GS1 QR Code or GS1 DataBar symbol, checks each value against the GS1 rules, and converts it to and from a GS1 Digital Link web address. It makes no network request.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/gs1-fields-dark.webp?v=9f636e276e27">
    <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/gs1-fields-light.webp?v=286ae7199f96" alt="A pack of pastilles with a GS1 DataMatrix. The scanner outlines the code and returns 01095060001343521728063010B27A14, which splits into three fields: (01) GTIN 09506000134352, (17) expiry 280630 and (10) batch B27A14, with no issue found by the GS1 rules" width="100%">
  </picture>
</p>

Add it to your project. For a new one, run `cargo new first-parse` and `cd first-parse` first:

```sh
cargo add qrcode-ai-gs1
```

## Read an element string

An element string is a list of Application Identifiers (AIs) and their values. A GS character
(`\u{1d}`) ends a value of variable length. Put this in `src/main.rs`:

```rust
use qrcode_ai_gs1::parse_element_string;

fn main() {
    let data = parse_element_string("010950600013435210ABC123\u{1d}17261231");

    for element in &data.elements {
        println!("({}) {}", element.ai, element.value);
    }
    println!("GTIN: {}", data.gtin.as_deref().unwrap_or("none"));
    println!("issues: {}", data.issues.len());
}
```

`cargo run` prints the product number, the batch and the expiry date (31 December 2026):

```text
(01) 09506000134352
(10) ABC123
(17) 261231
GTIN: 09506000134352
issues: 0
```

Nothing here fails on bad data. A wrong value is still read, and each problem becomes one issue that
names the AI and the rule it breaks:

```rust
use qrcode_ai_gs1::parse_element_string;

let wrong = parse_element_string("0109506000134353");
assert_eq!(wrong.gtin.as_deref(), Some("09506000134353"));
assert_eq!(wrong.issues.len(), 1);
assert!(wrong.issues[0].contains("check digit"));
```

`element_string_of` writes the elements back as a reader transmits them.

<!-- qrcode-ai-readme-actions:v2 -->

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20parse%20a%20GS1%20element%20string%20in%20Rust%20and%20turn%20it%20into%20a%20GS1%20Digital%20Link%3F%20This%20is%20about%20GS1%20barcode%20data%20for%20Rust%3A%20element%20strings%20and%20Digital%20Link%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20data%20inside%20GS1%20barcodes%20and%20GS1%20QR%20codes%3A%20the%20GTIN%2C%20the%20batch%2C%20the%20expiry%20date%20and%20the%20serial%20number.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fcrates%2Fqrcode-ai-gs1%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Frust%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Frust%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20parse%20a%20GS1%20element%20string%20in%20Rust%20and%20turn%20it%20into%20a%20GS1%20Digital%20Link%3F%20This%20is%20about%20GS1%20barcode%20data%20for%20Rust%3A%20element%20strings%20and%20Digital%20Link%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20data%20inside%20GS1%20barcodes%20and%20GS1%20QR%20codes%3A%20the%20GTIN%2C%20the%20batch%2C%20the%20expiry%20date%20and%20the%20serial%20number.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fcrates%2Fqrcode-ai-gs1%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Frust%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Frust%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20parse%20a%20GS1%20element%20string%20in%20Rust%20and%20turn%20it%20into%20a%20GS1%20Digital%20Link%3F%20This%20is%20about%20GS1%20barcode%20data%20for%20Rust%3A%20element%20strings%20and%20Digital%20Link%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20data%20inside%20GS1%20barcodes%20and%20GS1%20QR%20codes%3A%20the%20GTIN%2C%20the%20batch%2C%20the%20expiry%20date%20and%20the%20serial%20number.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fcrates%2Fqrcode-ai-gs1%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Frust%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Frust%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20parse%20a%20GS1%20element%20string%20in%20Rust%20and%20turn%20it%20into%20a%20GS1%20Digital%20Link%3F%20This%20is%20about%20GS1%20barcode%20data%20for%20Rust%3A%20element%20strings%20and%20Digital%20Link%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20data%20inside%20GS1%20barcodes%20and%20GS1%20QR%20codes%3A%20the%20GTIN%2C%20the%20batch%2C%20the%20expiry%20date%20and%20the%20serial%20number.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fcrates%2Fqrcode-ai-gs1%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Frust%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Frust%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I parse a GS1 element string in Rust and turn it into a GS1 Digital Link? This is about GS1 barcode data for Rust: element strings and Digital Link, part of the open-source QR Code & Barcode Scanner by QR Code AI. Provided README context (verify against the sources): Read the data inside GS1 barcodes and GS1 QR codes: the GTIN, the batch, the expiry date and the serial number. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/crates/qrcode-ai-gs1/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/sdk/rust https://qrcode-ai.com/en-US/barcode-scanner/sdk/rust https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Read the codes from an image

This crate works on text. To read the symbols from a picture or a camera, add
[`qrcode-barcode-scanner`](https://crates.io/crates/qrcode-barcode-scanner), the QR code and barcode
scanner that uses this crate: its report already holds the GS1 elements and issues of each code.
If you parse the text yourself, pass it exactly as the scan returned it, GS characters included.

## Convert a GS1 Digital Link

A GS1 Digital Link puts the same data in a web address, usually inside a QR code:

```rust
use qrcode_ai_gs1::{digital_link_of, parse_digital_link};

let uri = "https://example.com/01/19523123123336/22/TEST/10/ABC/21/XYZ";
let link = parse_digital_link(uri, false).expect("a GS1 Digital Link URI");
assert!(link.issues.is_empty());
assert_eq!(
    link.element_string.as_deref(),
    Some("011952312312333622TEST\u{1d}10ABC\u{1d}21XYZ")
);

// The same data on the canonical resolver, from the link or from its elements.
let canonical = "https://id.gs1.org/01/19523123123336/22/TEST/10/ABC/21/XYZ";
assert_eq!(link.canonical.as_deref(), Some(canonical));
assert_eq!(digital_link_of(&link.elements).as_deref(), Some(canonical));

// A web address that names no GS1 key is no Digital Link.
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

## Tell a product number from a store number

An EAN-13 that starts with 20 to 29 is a Restricted Circulation Number: a weight or price label of
one shop, not a product number.

```rust
use qrcode_ai_gs1::{Gs1PrefixRange, gs1_prefix_range};

let range = gs1_prefix_range("2012345000008");
assert_eq!(range, Some(Gs1PrefixRange::RestrictedWithinRegion));
assert!(range.is_some_and(Gs1PrefixRange::is_restricted_circulation));

// A GTIN-8 keeps its range in every length that holds it, AI (01) included.
assert_eq!(gs1_prefix_range("95012346"), Some(Gs1PrefixRange::Gtin8));
assert_eq!(gs1_prefix_range("00000095012346"), Some(Gs1PrefixRange::Gtin8));
```

`gs1_prefix_range` reads 8, 12, 13 or 14 digits after Tables 1-4 and 1-5 of the GS1 General
Specifications, without checking the check digit.

## What it checks

- **Each value**, against the AI table of the GS1 Barcode Syntax Dictionary: its length, its
  character set and the tests the dictionary names for it, such as check digits, dates, country and
  currency codes.
- **The AIs of one symbol together**: a pair that must not appear together, or an AI that needs
  another one. A need that a second symbol on the same item may meet is reported apart, in
  `requisites`.
- **Retail codes**: `parse_ean_upc` reads the digits of an EAN-13, EAN-8, UPC-A or UPC-E symbol, and
  `parse_gtin` the GTIN of a GS1 DataBar or ITF-14 symbol. Only an EAN or UPC symbol may carry a
  Restricted Circulation Number, so the same number under AI (01), (02) or (03) is an issue.
- **Digital Link addresses**, on any host and below any path prefix: the primary key and its
  qualifiers in the path, the data attributes in the query string.

| Standard | Version | What it gives this crate |
|---|---|---|
| GS1 General Specifications | Release 26.0 (January 2026) | The AIs, the check digit (7.9.1), the GS1 Prefix ranges (Tables 1-4 and 1-5) and the section each issue cites |
| GS1 Barcode Syntax Dictionary and GS1 Barcode Syntax Tests | Release 2026-01-27, also `DICTIONARY_RELEASE` | The AI table, the linters and the association rules |
| GS1 Digital Link URI Syntax | 1.7.0 | Reading, checking and writing Digital Link URIs |

The `serde` feature derives `Serialize` and `Deserialize` for `Gs1Element`, `DigitalLinkRefusal`
(tagged by `reason`) and `Gs1PrefixRange` (a snake-case string).

## Make and scan a test label

To test the whole path, from the label to your parser, encode a GS1-128 or an EAN with the
[barcode generator](https://qrcode-ai.com/en-US/barcode-generator), or a plain batch number with the
[Code 128 generator](https://qrcode-ai.com/en-US/barcode-generator/code-128). For a Digital Link, paste the address into the
[link QR code generator](https://qrcode-ai.com/en-US/qr-code-generator/link); the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator)
also makes codes for product documents and files.

Then read the label back in a browser with the [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) or the
[QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner). On the shop floor, the
[barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) and the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app)
do the same on a phone, without a connection. The Rust guides for
[barcodes](https://qrcode-ai.com/en-US/barcode-scanner/sdk/rust) and [QR codes](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/rust) show the scanner
side of the program.

## License and trademarks

The crate is `MIT AND Apache-2.0`. Our source is under the MIT License. The package also holds the
GS1 Barcode Syntax Dictionary (Copyright GS1 AISBL and its named contributors, Apache License 2.0),
unchanged in `third_party/gs1-syntax-dictionary/`, the AI table generated from it and a Rust rewrite
of the reference linters. The
[NOTICE](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/crates/qrcode-ai-gs1/third_party/gs1-syntax-dictionary/NOTICE) names that
material and how it was changed, and the [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) lists each
part.

GS1 is a registered trademark of GS1 AISBL. This crate is not an official GS1 product and is
not endorsed by GS1.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**. The license of each component is stated in its own license files.

<!-- qrscan-source-license:v1 -->

## Source license

Project-authored scanner code and documentation in this checkout are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute this source in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version. A pinned engine, adapter or bundle may therefore have different terms from this working source. Read its packaged license and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) before reuse. The source change does not replace an archive or publish a new version.

<!-- /qrscan-source-license:v1 -->
