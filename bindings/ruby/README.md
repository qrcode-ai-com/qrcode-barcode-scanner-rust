<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-ruby-dark.gif?v=852d7881eb2e">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-ruby-light.gif?v=b7563264996c" alt="QR Code &amp; Barcode Scanner for Ruby: the Ruby logo, the quick start in Ruby, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner for Ruby

Read QR codes and barcodes from an image in Ruby or Rails. Give the scanner the bytes of a file and get the text and the format of each code: QR Code, Data Matrix, PDF417, EAN-13, UPC-A, Code 128 and more. The decoder is a native library inside the gem. It runs in your process, and no image leaves your server.

```sh
gem install qrcode-barcode-scanner
```

In a Rails application, or any project with a `Gemfile`, run `bundle add qrcode-barcode-scanner`.

## Read five codes in one picture

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/README.md">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-dark.jpg?v=c7f0a8f02ed0">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-light.jpg?v=49a6a7bb0f1f" alt="A market table seen from above and the five codes the scanner read in it: a QR code on a pesto tag, a Data Matrix on a basil card, an Aztec code and a Code 128 on a receipt, and an EAN-13 on a lime sticker" width="100%">
    </picture>
  </a>
</p>

Download the picture:

```sh
curl -fLO https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg
```

Save this as `scan.rb`:

```ruby
require 'qrcode_barcode_scanner'

report = QrcodeBarcodeScanner.scan(File.binread('market.jpg'))

report.detections.each do |code|
  puts "#{code['symbology']} #{code.dig('content', 'text')}"
end
```

`ruby scan.rb` prints the five values:

```text
qr_code https://qrcode-ai.com
data_matrix CRATE-07
aztec PAID 14.50
ean13 2400612002405
code128 48120612
```

An image without a code is not an error: `report.found?` is `false` and nothing is raised.

## Ruby versions and systems

Ruby 3.3 or later, tested on Ruby 3.3 and 4.0. The gem depends on
[ffi](https://rubygems.org/gems/ffi) 1.17 and needs no compiler. Each system has its own gem:

| System | Platform gem | Needs |
| --- | --- | --- |
| Linux | `x86_64-linux-gnu`, `aarch64-linux-gnu` | glibc 2.28 or later. Alpine and other musl systems are not covered. |
| macOS | `x86_64-darwin`, `arm64-darwin` | macOS 10.15 on Intel, macOS 11 on Apple silicon |
| Windows | `x64-mingw-ucrt` | The UCRT Ruby of RubyInstaller |

## Scan uploads, pixels and one format only

`QrcodeBarcodeScanner.scan` takes the bytes of a PNG, JPEG, WebP or GIF file, as a binary String. In
Rails, pass `params[:image].read`. `scan_frame` takes raw pixels, four bytes per pixel in red, green,
blue, alpha order, with the width and the height. Both are safe to call from several threads.

```ruby
report = QrcodeBarcodeScanner.scan(image, profile: :fast, formats: %i[qr_code ean13], budget_ms: 0)
```

| Option | Meaning |
| --- | --- |
| `profile:` | `:full` reads the codes and judges how well a QR code scans; it is the default of `scan`. `:fast` judges less. `:frame` only reads; it is the default of `scan_frame`. |
| `formats:` | The formats to look for, by the names a report uses. Left out, every format is read. |
| `budget_ms:` | The time limit in milliseconds. `0` removes it, so the result does not depend on how busy the machine is. |
| `max_dimension:`, `max_pixels:` | The largest image accepted. A larger one is refused before it is decoded: set both for files that people upload. |
| `retail:` | `:mode1`, `:mode2` or `:mode3` groups GS1 codes by product number, the way a checkout scanner sends them. |
| `score_skip_axes:`, `score_skip_checks:`, `score_preset:` | Which QR quality tests are left out. A preset and skipped axes cannot be given together. |
| `alpha_background:`, `alpha_palette:` | What a transparent image is laid over, and the backgrounds a transparent code must scan over. |

The [option reference](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.15.0/spec/02-profiles.md) gives the values each one takes.

<!-- qrcode-ai-readme-actions:v2 -->

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20Ruby%20or%20Rails%2C%20and%20which%20platforms%20have%20a%20prebuilt%20gem%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Ruby%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20Ruby%20or%20Rails.%20Give%20the%20scanner%20the%20bytes%20of%20a%20file%20and%20get%20the%20text%20and%20the%20format%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20decoder%20is%20a%20native%20library%20inside%20the%20gem.%20It%20runs%20in%20your%20process%2C%20and%20no%20image%20leaves%20your%20server.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fbindings%2Fruby%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fruby%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fruby%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20Ruby%20or%20Rails%2C%20and%20which%20platforms%20have%20a%20prebuilt%20gem%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Ruby%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20Ruby%20or%20Rails.%20Give%20the%20scanner%20the%20bytes%20of%20a%20file%20and%20get%20the%20text%20and%20the%20format%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20decoder%20is%20a%20native%20library%20inside%20the%20gem.%20It%20runs%20in%20your%20process%2C%20and%20no%20image%20leaves%20your%20server.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fbindings%2Fruby%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fruby%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fruby%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20Ruby%20or%20Rails%2C%20and%20which%20platforms%20have%20a%20prebuilt%20gem%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Ruby%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20Ruby%20or%20Rails.%20Give%20the%20scanner%20the%20bytes%20of%20a%20file%20and%20get%20the%20text%20and%20the%20format%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20decoder%20is%20a%20native%20library%20inside%20the%20gem.%20It%20runs%20in%20your%20process%2C%20and%20no%20image%20leaves%20your%20server.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fbindings%2Fruby%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fruby%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fruby%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20Ruby%20or%20Rails%2C%20and%20which%20platforms%20have%20a%20prebuilt%20gem%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Ruby%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20Ruby%20or%20Rails.%20Give%20the%20scanner%20the%20bytes%20of%20a%20file%20and%20get%20the%20text%20and%20the%20format%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20decoder%20is%20a%20native%20library%20inside%20the%20gem.%20It%20runs%20in%20your%20process%2C%20and%20no%20image%20leaves%20your%20server.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fbindings%2Fruby%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fruby%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fruby%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I read QR codes and barcodes from an image in Ruby or Rails, and which platforms have a prebuilt gem? This is about QR Code & Barcode Scanner for Ruby, open source and published by QR Code AI. Provided README context (verify against the sources): Read QR codes and barcodes from an image in Ruby or Rails. Give the scanner the bytes of a file and get the text and the format of each code: QR Code, Data Matrix, PDF417, EAN-13, UPC-A, Code 128 and more. The decoder is a native library inside the gem. It runs in your process, and no image leaves your server. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/bindings/ruby/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/sdk/ruby https://qrcode-ai.com/en-US/barcode-scanner/sdk/ruby https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Read the report

[![A QR code and Code 128 decoded from the same image, each outlined where the engine measured it](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-light.png?v=8f49f18f6114)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#examples)

This is a recorded scan of a parcel with a QR code and a Code 128: each one comes back with its
format and the place where the engine measured it.

| Method | Meaning |
| --- | --- |
| `found?` | At least one code was read. |
| `detections` | One Hash for each distinct content: `'symbology'`, and `'content'` with `'text'` and `'raw'`, the exact bytes in base64. |
| `score` | How well a QR code will scan, from 0 to 100. `nil` means it was not measured, never zero. |
| `complete?` | `false` when the time limit cut the scan. A code can then be missing: scan again with a larger `budget_ms:`, or with `0`. |
| `json`, `to_h` | The whole report, as the text the engine wrote and as a Hash with string keys. |
| `engine_version` | The engine that wrote the report. |

The [report format](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.15.0/spec/01-report.md) describes every field. A code can hold any
text, so check a link before your application follows it.

## When something fails

Every refusal of the engine is a `QrcodeBarcodeScanner::ScanError`:

```ruby
begin
  QrcodeBarcodeScanner.scan(File.binread('notes.txt'))
rescue QrcodeBarcodeScanner::ScanError => e
  warn "#{e.kind} #{e.code}: #{e.message}"
end
```

| `kind` | When | `code` |
| --- | --- | --- |
| `'ScanFailed'` | The engine refused the image or a limit: bytes that are not an image, an image above a limit, a frame whose size does not match its pixels, a limit of zero. | The engine's code, such as `'QRS-001'` for bytes that are not an image. |
| `'UnknownProfile'`, `'UnknownAlphaBackground'`, `'UnknownPaletteColor'`, `'UnknownScorePreset'`, `'UnknownStressAxis'`, `'UnknownScoreCheck'`, `'PaletteTooLarge'`, `'ScorePresetConflict'` | An option holds a value the engine does not know, or two options that cannot go together. | `nil` |
| `'EngineFault'` | A fault inside the engine itself, not a refusal of your input. | `nil` |

A profile that is not one of the three raises `ArgumentError`, and an image that is not a String
raises `TypeError`, before the engine is called. The
[error list](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.15.0/docs/api/errors.mdx) explains each code.

## What it reads

[![The code families the engine reads: QR codes, matrix and stacked codes such as Data Matrix, retail barcodes such as EAN-13, and other linear barcodes such as Code 128](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-light.gif?v=e1461b6e7066)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats)

| Family | Formats |
|---|---|
| QR | QR Code, Micro QR, rectangular Micro QR (rMQR) |
| Matrix and stacked | Data Matrix, Aztec, PDF417, MaxiCode |
| Retail | EAN-13, EAN-8, UPC-A, UPC-E |
| Other linear | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

Codes of different formats in one image come back in one report. The
[supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats) section of the repository states the known limits.

## Fixtures for your specs

A spec is only as good as its images. Encode a stock number in the
[Code 128 generator](https://qrcode-ai.com/en-US/barcode-generator/code-128), a product number in the
[barcode generator](https://qrcode-ai.com/en-US/barcode-generator), and a URL in the
[link QR code generator](https://qrcode-ai.com/en-US/qr-code-generator/link); the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) also
makes Wi-Fi and contact codes. Save them under `spec/fixtures` and compare the text.

To check an image outside your application, use the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or
[barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner), and for a printed label the
[QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app).
QR Code AI also has a guide to [scan QR codes in Ruby](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/ruby) and one to
[scan barcodes in Ruby](https://qrcode-ai.com/en-US/barcode-scanner/sdk/ruby).

## The same engine in other languages

[![One engine in the language you write: Rust on crates.io, Node.js and the browser on npm, Python on PyPI, Go, PHP, and the qrscan command line](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/runtimes-light.png?v=6dbd5a8cf5ba)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#get-started)

| Runtime | Package | How it scans |
|---|---|---|
| Rust | [`qrcode-barcode-scanner`](https://crates.io/crates/qrcode-barcode-scanner) on crates.io | In process |
| Node.js | [`@qrcode-ai-com/qrcode-barcode-scanner`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) on npm | In process, native |
| Browser | [`@qrcode-ai-com/qrcode-barcode-scanner-wasm`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm) on npm | In the page, WebAssembly |
| Python | [`qrcode-barcode-scanner`](https://pypi.org/project/qrcode-barcode-scanner/) on PyPI | In process |
| Go | [`qrcode-barcode-scanner-go`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | Through the installed `qrscan` |
| PHP | [`qrcode-barcode-scanner-php`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-php) | Through the installed `qrscan` |
| Command line | [`qrscan`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#command-line) | One command, one JSON report |

The Rust, Node.js, browser and Python packages hold the engine. The Go and PHP packages start the
installed `qrscan` command and hand you its report. Packages also exist for
[.NET](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner),
[Flutter](https://pub.dev/packages/qr_barcode_scanner),
[Swift](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift),
[Android](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) and
[Deno](https://jsr.io/@qrcode-ai-com/qrcode-barcode-scanner).

Language and platform names and logos belong to their owners. They identify a runtime or a destination
and imply no endorsement.

## Build the gem

The gem holds two generated parts that are not in the repository: the native library, built from
`crates/qrcode-ai-scanner-uniffi`, and the Ruby that its `uniffi-bindgen` writes from that library.
The workflow [`ruby.yml`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/.github/workflows/ruby.yml) shows the exact commands. It builds
the five platform gems, installs each one in a clean Ruby and scans a test image with it.

## License

The gem is `MIT AND Apache-2.0 AND ISC`. Our source is under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE); the
reader code derived from rxing and the GS1 Barcode Syntax Dictionary are under Apache-2.0, and the QR
code search derived from quirc is under ISC. Each gem ships `LICENSE`, `LICENSE-NOTES.md`, `LICENSE-APACHE-2.0`, the GS1 `NOTICE` and `THIRD-PARTY.md`, and
the [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) lists each part.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**. The license of each component is stated in its own license files.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
