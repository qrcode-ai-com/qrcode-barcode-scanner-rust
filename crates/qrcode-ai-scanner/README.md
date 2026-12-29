<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-rust-dark.gif?v=a8e6affc1437">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-rust-light.gif?v=abefda481dbc" alt="QR Code &amp; Barcode Scanner for Rust: the Rust logo, the quick start in Rust, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner for Rust

Read QR codes and barcodes from an image or a camera frame in Rust. One scan returns the text, the format and the position of each code it finds: QR Code, Data Matrix, PDF417, EAN-13, UPC-A, Code 128 and more. The decoder is Rust code inside your program and makes no network request.

Add it to your project. For a new one, run `cargo new first-scan` and `cd first-scan` first:

```sh
cargo add qrcode-barcode-scanner
```

## Scan an image

Download this sample picture of a parcel, whose label holds a QR code and a Code 128 barcode:

```sh
curl -fsSL -o label.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg
```

Put this in `src/main.rs`:

```rust,no_run
use qrcode_barcode_scanner::{ImageInput, Scanner};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let image = std::fs::read("label.jpg")?;
    let report = Scanner::default().scan(ImageInput::encoded(&image))?;

    for code in &report.detections {
        // Escaped: a stranger wrote this text, and it can hold terminal control sequences.
        println!("{} {}", code.symbology.name(), code.content.text.escape_debug());
    }
    Ok(())
}
```

`cargo run --release` prints both values:

```text
qr_code https://qrc-ai.com/76xMa
code128 STOCK-4827
```

An image without a code is not an error: `scan` returns `Ok` with an empty `detections` list, so this
program prints nothing.

<!-- qrcode-ai-readme-actions:v2 -->

This film reads four codes on a market table with a few lines of Rust, then goes slowly inside one scan, down to six bytes lost under cherry juice and found again, in 37 seconds: [watch it on YouTube](https://www.youtube.com/watch?v=QmjS2ZhX_DE), with captions in 40 languages.

[![Film: cherry juice splashes on a QR code made of coloured blocks, beside the words Scan codes in Rust](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/rust.jpg?v=ee921a16f7d9)](https://www.youtube.com/watch?v=QmjS2ZhX_DE)

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20Rust%2C%20and%20what%20does%20the%20scan%20report%20tell%20me%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Rust%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20an%20image%20or%20a%20camera%20frame%20in%20Rust.%20One%20scan%20returns%20the%20text%2C%20the%20format%20and%20the%20position%20of%20each%20code%20it%20finds%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20decoder%20is%20Rust%20code%20inside%20your%20program%20and%20makes%20no%20network%20request.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fdocs.rs%2Fqrcode-barcode-scanner%2Flatest%2Fqrcode_barcode_scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Frust.mdx%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Frust%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Frust%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20Rust%2C%20and%20what%20does%20the%20scan%20report%20tell%20me%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Rust%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20an%20image%20or%20a%20camera%20frame%20in%20Rust.%20One%20scan%20returns%20the%20text%2C%20the%20format%20and%20the%20position%20of%20each%20code%20it%20finds%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20decoder%20is%20Rust%20code%20inside%20your%20program%20and%20makes%20no%20network%20request.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fdocs.rs%2Fqrcode-barcode-scanner%2Flatest%2Fqrcode_barcode_scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Frust.mdx%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Frust%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Frust%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20Rust%2C%20and%20what%20does%20the%20scan%20report%20tell%20me%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Rust%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20an%20image%20or%20a%20camera%20frame%20in%20Rust.%20One%20scan%20returns%20the%20text%2C%20the%20format%20and%20the%20position%20of%20each%20code%20it%20finds%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20decoder%20is%20Rust%20code%20inside%20your%20program%20and%20makes%20no%20network%20request.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fdocs.rs%2Fqrcode-barcode-scanner%2Flatest%2Fqrcode_barcode_scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Frust.mdx%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Frust%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Frust%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20Rust%2C%20and%20what%20does%20the%20scan%20report%20tell%20me%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Rust%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20an%20image%20or%20a%20camera%20frame%20in%20Rust.%20One%20scan%20returns%20the%20text%2C%20the%20format%20and%20the%20position%20of%20each%20code%20it%20finds%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20decoder%20is%20Rust%20code%20inside%20your%20program%20and%20makes%20no%20network%20request.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fdocs.rs%2Fqrcode-barcode-scanner%2Flatest%2Fqrcode_barcode_scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Frust.mdx%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Frust%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Frust%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I read QR codes and barcodes from an image in Rust, and what does the scan report tell me? This is about QR Code & Barcode Scanner for Rust, open source and published by QR Code AI. Provided README context (verify against the sources): Read QR codes and barcodes from an image or a camera frame in Rust. One scan returns the text, the format and the position of each code it finds: QR Code, Data Matrix, PDF417, EAN-13, UPC-A, Code 128 and more. The decoder is Rust code inside your program and makes no network request. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/ https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/api/rust.mdx https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/sdk/rust https://qrcode-ai.com/en-US/barcode-scanner/sdk/rust https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Read five codes in one picture

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/README.md">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-dark.jpg?v=c7f0a8f02ed0">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-light.jpg?v=49a6a7bb0f1f" alt="A market table seen from above and the five codes the scanner read in it: a QR code on a pesto tag, a Data Matrix on a basil card, an Aztec code and a Code 128 on a receipt, and an EAN-13 on a lime sticker" width="100%">
    </picture>
  </a>
</p>

One call reads the QR codes and barcodes of an image, whatever their formats. Download the
[market picture](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/README.md) under the name the program above reads, and run it again:

```sh
curl -fsSL -o label.jpg https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg
cargo run --release
```

```text
qr_code https://qrcode-ai.com
data_matrix CRATE-07
aztec PAID 14.50
ean13 2400612002405
code128 48120612
```

## When the picture holds no code

<p align="center">
  <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/objects/coffee-without-code.jpg?v=3f8d2d4cf293" alt="A flat white and a croissant on a sunny cafe table, with no code in the picture" width="440">
</p>

This picture has nothing to read. `scan` returns `Ok`, `report.detections` is empty, and the report says
whether the search was finished:

```rust
use qrcode_barcode_scanner::ScanReport;

fn answer(report: &ScanReport) -> &'static str {
    if !report.detections.is_empty() {
        "at least one code"
    } else if report.trace.budget_exhausted == Some(true) {
        "the time budget stopped the search: scan again with more time"
    } else {
        "no code in this image"
    }
}
```

## Choose the input and the profile

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#get-started">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/how-rust-dark.gif?v=fe41a1908e75">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/how-rust-light.gif?v=ad09b557b214" alt="How the Rust crate works, in three steps: add the crate, pass an image or a camera frame to the engine inside your program, and read the report" width="100%">
    </picture>
  </a>
</p>

| You have | Call |
|---|---|
| A PNG, JPEG, WebP or GIF file | `ImageInput::encoded(&bytes)` |
| A file whose pixels you also need | `let picture = scanner.open(&bytes)?`, then `ImageInput::opened(&picture)` |
| A camera frame in RGBA | `ImageInput::rgba8(&pixels, width, height)` |
| Grayscale pixels | `ImageInput::luma8(&pixels, width, height)` |

`Scanner` is `Send + Sync`: build it once and share it across threads. The profile sets how hard it
searches and how long it may take:

| Profile | Use it for | Default time budget |
|---|---|---|
| `ScanProfile::Full` (default) | Files, uploads and quality checks | 4000 ms |
| `ScanProfile::Fast` | Large batches | 800 ms |
| `ScanProfile::Frame` | Live camera frames, without a score | 80 ms |

```rust,no_run
use qrcode_barcode_scanner::{ImageInput, ScanConfig, ScanProfile, Scanner, Symbology};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut config: ScanConfig = ScanProfile::Fast.config();
    config.formats = vec![Symbology::Ean13, Symbology::Code128]; // look for these two only

    let scanner = Scanner::builder().profile(ScanProfile::Custom(config)).build();
    let image = std::fs::read("label.jpg")?;
    let report = scanner.scan(ImageInput::encoded(&image))?;

    println!("{} codes", report.detections.len());
    Ok(())
}
```

Do you already hold an image of the [`image`](https://crates.io/crates/image) crate (`cargo add image`)? Pass its pixels, without
encoding it again:

```rust,no_run
use qrcode_barcode_scanner::{ImageInput, Scanner};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let photo = image::open("label.jpg")?.to_rgba8();
    let input = ImageInput::rgba8(&photo, photo.width(), photo.height());
    let report = Scanner::default().scan(input)?;

    println!("{} codes", report.detections.len());
    Ok(())
}
```

| Cargo feature | On by default | What it adds |
|---|---|---|
| `engine-rxing` | Yes | The reader of every format of this page |
| `engine-qr-grid` | Yes | A second reader for QR codes, and the recovery of damaged ones. Its name up to 0.15, `engine-rqrr`, still works |
| `parallel` | Yes | `Scanner::scan_batch` uses every processor core |
| `serde` | Yes | `serde_json::to_string(&report)` writes the same JSON as the other packages |

## Read the report

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#examples">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-dark.png?v=f17e7cda09dd">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-light.png?v=8f49f18f6114" alt="A QR code and Code 128 decoded from the same image, each outlined where the engine measured it" width="100%">
    </picture>
  </a>
</p>

This is a recorded scan of a parcel that holds the same two codes. Each one comes back with its
format and the place where the engine measured it.

| Field | Meaning |
|---|---|
| `detections` | One entry for each distinct content, with its format and its kind (URL, Wi-Fi, GS1 and others). |
| `detections[*].occurrences` | Where each printed copy of that content is in the image. |
| `score` | How well a QR code will scan, from 0 to 100. `None` means it was not measured, never zero. |
| `hints` | What would make the QR code easier to scan. |
| `trace.budget_exhausted` | `Some(true)` when the time budget stopped the search before its end. |
| `trace.saturation` | Whether a limit was reached, such as more than sixteen different contents, or a QR code shows that was not read. |

A linear barcode can have two end points instead of four corners. The score is a software
measurement for QR codes; it does not replace a hardware barcode verifier.

<details>
<summary>Exact bytes, errors and time budgets</summary>

For the QR family, `content.raw` holds the original payload bytes. For other
symbologies it holds the decoding engine's reading, encoded as ISO/IEC 8859-1
when every character fits, otherwise UTF-8. `content.charset` describes how
`content.text` reads those bytes; `unknown` is the only lossy value, so use
`raw` in that case. Content identity includes the symbology, raw bytes, FNC1
position and compatible ECI declarations, never display text alone.

Errors cover invalid input (`QRS-001..004`), cancellation (`QRS-005`) and
invalid options (`QRS-006`); branch on `err.code()`. A zero `Limits` cap or
`ScanConfig` side, a palette above `ScanConfig::MAX_ALPHA_PALETTE`, or a budget
above `ScanConfig::MAX_BUDGET_MS` is refused before the image is read.

A report is final when `report.trace.budget_exhausted == Some(false)`: the
deadline stopped none of the planned work, so an empty report means no code was
found. It also lists every content the scan saw when no capacity was reached,
`report.trace.saturation.is_some_and(|s| !s.any())`; past the sixteen published
detections, for one, contents are left out. Set `budget_ms` to `None` for a scan
without a deadline, for example in tests that must give the same report on every
machine: `Scanner::builder().profile(ScanProfile::Full).budget_ms(None)`.
`trace.formats` repeats the formats a restricted scan looked for.

A GS1 payload's `issues` are stable sentences, and two are exported so a program
need not copy them: an element string read without FNC1 in first position starts
with `FNC1_MISSING_HEADER`, which the carrier's criterion follows, and a GS1 DataBar
whose 2D component was not read is exactly `LINKED_COMPOSITE_NOT_READ`.

The decoder combines two readers, one derived from rxing and the scanner's own for QR codes. The
[scoring guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/docs/SCORING.md) explains what each QR quality
measurement covers and when it is absent.

</details>

## What it reads

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-dark.gif?v=5ff78a54fe52">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-light.gif?v=e1461b6e7066" alt="The code families the engine reads: QR codes, matrix and stacked codes such as Data Matrix, retail barcodes such as EAN-13, and other linear barcodes such as Code 128" width="100%">
    </picture>
  </a>
</p>

| Family | Formats |
|---|---|
| QR | QR Code, Micro QR, rectangular Micro QR (rMQR) |
| Matrix and stacked | Data Matrix, Aztec, PDF417, MaxiCode |
| Retail | EAN-13, EAN-8, UPC-A, UPC-E |
| Other linear | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

All of them are on by default, and codes of different formats in one image come back in one report.
The [supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats) section of the repository states the known limits. The
crate [`qrcode-ai-gs1`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/crates/qrcode-ai-gs1/README.md) reads GS1 element strings and
GS1 Digital Link URIs from text, without an image.

## Make your own test images

Create a QR code that opens a page with the [link QR code generator](https://qrcode-ai.com/en-US/qr-code-generator/link), or
pick another content type, such as Wi-Fi or a contact card, in the
[QR code generator](https://qrcode-ai.com/en-US/qr-code-generator). For a stock label, the
[Code 128 generator](https://qrcode-ai.com/en-US/barcode-generator/code-128) accepts letters and digits such as `STOCK-4827`;
the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) also makes EAN, UPC and Data Matrix codes. Save the
image in place of `label.jpg`, run the program again and compare the output with the text you typed.

To check an image before you write any code, open it in the
[online QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or the [online barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner):
both decode it in your browser. For a printed label, use a phone with the
[QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app)
for iPhone and Android. The [QR code guide for Rust](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/rust) and the
[barcode guide for Rust](https://qrcode-ai.com/en-US/barcode-scanner/sdk/rust) follow this crate step by step.

## Common errors

| What you see | Why | What to do |
|---|---|---|
| `unsupported or corrupt image` (`QRS-001`), printed as `Error: InvalidImage` by a `main` that returns the error | The bytes are not a PNG, JPEG, WebP or GIF: a PDF, a HEIC photo, or a web page saved as `.png` | Convert the file, or decode it yourself and pass its pixels with `ImageInput::rgba8` |
| `image 12000x9000 exceeds limit 10000` (`QRS-002`), or the pixel count (`QRS-003`) | The image is larger than the default `Limits`: 10,000 pixels a side, 64 million in all | Make it smaller, or raise `Limits` in the builder for files you trust |
| `buffer length … does not match expected …` (`QRS-004`) | A camera frame with padding at the end of each row, or RGB where RGBA is expected | Send exactly `width * height * 4` bytes to `rgba8`, or `width * height` to `luma8` |
| An empty report, and `budget_exhausted` is `Some(true)` | The time budget ended first. A debug build is much slower than a release build | Run with `--release`, or give more time with `.budget_ms(Some(10_000))` |
| `could not find Cargo.toml` | The folder holds no Rust project | `cargo new first-scan`, then `cd first-scan` |
| `requires rustc 1.95`, or ``feature `edition2024` is required`` | Your toolchain is older than the crate supports, as the one of `apt` often is | `rustup update stable`, with Rust from [rustup.rs](https://rustup.rs) |

## Questions

**How do I read a QR code from a webcam or a video in Rust?** Take the frames with a camera or video
crate, such as [`nokhwa`](https://crates.io/crates/nokhwa) for a webcam, and give each one to `scan` as RGBA pixels with
`ScanProfile::Frame`. This crate reads frames; it does not open the camera.

**Do I need OpenCV, ZBar or another system library?** No. `cargo add qrcode-barcode-scanner` is the
whole installation: the readers are Rust code, compiled with your program.

**When should I use rxing or rqrr instead?** [`rxing`](https://crates.io/crates/rxing) also writes codes, and
[`rqrr`](https://crates.io/crates/rqrr) is a small reader for QR codes only: each is a good choice when that is all you need. This
crate runs a reader derived from rxing together with its own reader of QR codes, tries again on hard images, and gives one report with positions, parsed
contents such as Wi-Fi or GS1, and a score for QR codes.

**Does it work in WebAssembly?** Yes. For a web page, the
[browser package](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm) is already built. To compile the crate
yourself for `wasm32-unknown-unknown`, copy the dependency lines of
[our own WebAssembly crate](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/crates/qrcode-ai-scanner-wasm/Cargo.toml):
the `parallel` feature is off and the reader takes its clock from JavaScript.

**Can it create a QR code?** No, it only reads. Use the
[QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) for a code to print, and scan the result with this crate.

**May I use it in a commercial product?** Yes. Keep the license texts that come with the crate.

## The same engine in other languages

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#get-started">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/runtimes-dark.png?v=57c63428574b">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/runtimes-light.png?v=6dbd5a8cf5ba" alt="One engine in the language you write: Rust on crates.io, Node.js and the browser on npm, Python on PyPI, Go, PHP, and the qrscan command line" width="100%">
    </picture>
  </a>
</p>

| Runtime | Package | How it scans |
|---|---|---|
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-rust-dark.png?v=31b5deebc32e"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-rust-light.png?v=c5207721973f" alt="" width="24" height="24" align="absmiddle"></picture> Rust | [`qrcode-barcode-scanner`](https://crates.io/crates/qrcode-barcode-scanner) on crates.io | In process |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-nodejs-dark.png?v=cf2159524fc6"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-nodejs-light.png?v=6dd098480218" alt="" width="24" height="24" align="absmiddle"></picture> Node.js | [`@qrcode-ai-com/qrcode-barcode-scanner`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) on npm | In process, native |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-browser-dark.png?v=bbe2f3560a6d"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-browser-light.png?v=591e304cf9e9" alt="" width="24" height="24" align="absmiddle"></picture> Browser | [`@qrcode-ai-com/qrcode-barcode-scanner-wasm`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm) on npm | In the page, WebAssembly |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-python-dark.png?v=7469c3e0b4fb"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-python-light.png?v=308121255ab7" alt="" width="24" height="24" align="absmiddle"></picture> Python | [`qrcode-barcode-scanner`](https://pypi.org/project/qrcode-barcode-scanner/) on PyPI | In process |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-go-dark.png?v=b6dbac901176"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-go-light.png?v=1983a9eb7344" alt="" width="24" height="24" align="absmiddle"></picture> Go | [`qrcode-barcode-scanner-go`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | Through the installed `qrscan` |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-php-dark.png?v=3800932934c8"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-php-light.png?v=7bdd6884b3a4" alt="" width="24" height="24" align="absmiddle"></picture> PHP | [`qrcode-barcode-scanner-php`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-php) | Through the installed `qrscan` |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-terminal-dark.png?v=1e987f0ab278"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-terminal-light.png?v=2262d66bee6b" alt="" width="24" height="24" align="absmiddle"></picture> Command line | [`qrscan`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#command-line) | One command, one JSON report |

The Rust, Node.js, browser and Python packages hold the engine. The Go and PHP packages start the
installed `qrscan` command and hand you its report. Packages also exist for
[.NET](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner),
[Ruby](https://rubygems.org/gems/qrcode-barcode-scanner),
[Flutter](https://pub.dev/packages/qr_barcode_scanner),
[Swift](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift),
[Android](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) and
[Deno](https://jsr.io/@qrcode-ai-com/qrcode-barcode-scanner).

<sub>Language and platform names and logos belong to their owners. They identify a runtime or a destination and imply no endorsement.</sub>

## Documentation and license

[Rust guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/docs/api/rust.mdx) ·
[Report format](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/spec/01-report.md) ·
[Error codes](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/docs/api/errors.mdx) ·
[Architecture](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/docs/ARCHITECTURE.md) ·
[Changelog](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/CHANGELOG.md) ·
[Security](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/SECURITY.md) ·
[Report a bug](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues)

The minimum supported Rust version is 1.95. Releases up to 0.10.1 were published as `qrcode-ai-scanner`.

The crate is `MIT AND Apache-2.0 AND ISC`. Our source is under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE); the
reader code derived from rxing and the GS1 Barcode Syntax Dictionary are under Apache-2.0, and
the QR code search derived from quirc is under ISC. The package carries the three texts, and the [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) lists each part.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**. The license of each component is stated in its own license files.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
