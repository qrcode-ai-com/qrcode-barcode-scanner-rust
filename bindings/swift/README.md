<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-ios-dark.gif?v=8060548471eb">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-ios-light.gif?v=648182fad41f" alt="QR Code &amp; Barcode Scanner for iOS: the Swift logo, the quick start in Swift, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner for iOS: the binding source

This folder holds the source of the Swift binding: it reads QR codes and barcodes from an image or from camera pixels, on iOS and macOS, with the decoder compiled into an xcframework. To use it in an app, install the published package below. To change it, build it from this folder.

## Install

Add the published package by its repository URL, in Xcode or in a `Package.swift`:

```swift
.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.15.0")
```

Link its library to your target with
`.product(name: "QRCodeBarcodeScanner", package: "qrcode-barcode-scanner-swift")`, then
`import QRCodeBarcodeScanner`. SwiftPM fetches the prebuilt xcframework that the package's
`Package.swift` pins by its checksum, so no Rust toolchain is needed. The package supports
iOS 13 and macOS 11.

## Scan an image

`scan` takes the bytes of a PNG, JPEG, WebP or GIF file and returns the report as a JSON string. Call it
off the main thread: it returns when the scan is done.

```swift
import QRCodeBarcodeScanner  // the local source package: import QrcodeAiScanner

let json = try scan(image: imageData, profile: "full")
```

For the [sample picture of a parcel](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg), the report lists a
`qr_code` with the text `https://qrc-ai.com/76xMa` and a `code128` with `STOCK-4827`. An image without
a code gives an empty `detections` array, not an error.

The [package README](package/README.md) has a complete program that decodes this JSON, and the
[mobile guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.14.0/docs/api/mobile.mdx) covers camera frames, formats and errors. Three
rules for your `Codable` types:

- Make new keys optional, and read values such as `geometry.kind` as `String`: new versions add keys
  and values, and a `Codable` enum throws on a value it does not know.
- When `content.charset` is `"unknown"`, use the bytes in `content.raw` (base64) instead of the text.
- When `trace.budget_exhausted` is `true`, the time limit cut the scan: a code can be missing, and a
  `null` score means "not judged", never zero.

`retail: "mode1"`, `"mode2"` or `"mode3"`, as in `try scan(image: imageData, profile: "full", retail: "mode2")`,
adds a `retail` key that groups GS1 codes by product number, the way a checkout scanner sends them.

<!-- qrcode-ai-readme-actions:v2 -->

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20build%20the%20Swift%20binding%20of%20this%20scanner%2C%20and%20when%20should%20I%20install%20the%20Swift%20package%20instead%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20iOS%3A%20the%20binding%20source%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20folder%20holds%20the%20source%20of%20the%20Swift%20binding%3A%20it%20reads%20QR%20codes%20and%20barcodes%20from%20an%20image%20or%20from%20camera%20pixels%2C%20on%20iOS%20and%20macOS%2C%20with%20the%20decoder%20compiled%20into%20an%20xcframework.%20To%20use%20it%20in%20an%20app%2C%20install%20the%20published%20package%20below.%20To%20change%20it%2C%20build%20it%20from%20this%20folder.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-swift%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fmobile.mdx%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fios%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fios%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20build%20the%20Swift%20binding%20of%20this%20scanner%2C%20and%20when%20should%20I%20install%20the%20Swift%20package%20instead%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20iOS%3A%20the%20binding%20source%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20folder%20holds%20the%20source%20of%20the%20Swift%20binding%3A%20it%20reads%20QR%20codes%20and%20barcodes%20from%20an%20image%20or%20from%20camera%20pixels%2C%20on%20iOS%20and%20macOS%2C%20with%20the%20decoder%20compiled%20into%20an%20xcframework.%20To%20use%20it%20in%20an%20app%2C%20install%20the%20published%20package%20below.%20To%20change%20it%2C%20build%20it%20from%20this%20folder.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-swift%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fmobile.mdx%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fios%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fios%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20build%20the%20Swift%20binding%20of%20this%20scanner%2C%20and%20when%20should%20I%20install%20the%20Swift%20package%20instead%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20iOS%3A%20the%20binding%20source%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20folder%20holds%20the%20source%20of%20the%20Swift%20binding%3A%20it%20reads%20QR%20codes%20and%20barcodes%20from%20an%20image%20or%20from%20camera%20pixels%2C%20on%20iOS%20and%20macOS%2C%20with%20the%20decoder%20compiled%20into%20an%20xcframework.%20To%20use%20it%20in%20an%20app%2C%20install%20the%20published%20package%20below.%20To%20change%20it%2C%20build%20it%20from%20this%20folder.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-swift%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fmobile.mdx%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fios%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fios%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20build%20the%20Swift%20binding%20of%20this%20scanner%2C%20and%20when%20should%20I%20install%20the%20Swift%20package%20instead%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20iOS%3A%20the%20binding%20source%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20folder%20holds%20the%20source%20of%20the%20Swift%20binding%3A%20it%20reads%20QR%20codes%20and%20barcodes%20from%20an%20image%20or%20from%20camera%20pixels%2C%20on%20iOS%20and%20macOS%2C%20with%20the%20decoder%20compiled%20into%20an%20xcframework.%20To%20use%20it%20in%20an%20app%2C%20install%20the%20published%20package%20below.%20To%20change%20it%2C%20build%20it%20from%20this%20folder.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-swift%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fmobile.mdx%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fios%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fios%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I build the Swift binding of this scanner, and when should I install the Swift package instead? This is about QR Code & Barcode Scanner for iOS: the binding source, open source and published by QR Code AI. Provided README context (verify against the sources): This folder holds the source of the Swift binding: it reads QR codes and barcodes from an image or from camera pixels, on iOS and macOS, with the decoder compiled into an xcframework. To use it in an app, install the published package below. To change it, build it from this folder. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/api/mobile.mdx https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/sdk/ios https://qrcode-ai.com/en-US/barcode-scanner/sdk/ios https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## What it returns

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#examples">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-dark.png?v=f17e7cda09dd">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-light.png?v=8f49f18f6114" alt="A QR code and Code 128 decoded from the same image, each outlined where the engine measured it" width="100%">
    </picture>
  </a>
</p>

This is a recorded scan of a parcel that holds the same two codes: each one comes back with its
format and the place where the engine measured it. The [report format](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.14.0/spec/01-report.md) describes every field.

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

Codes of different formats in one image come back in one report. The
[supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats) section of the repository states the known limits.

## See the result in finished apps

The [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) and the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app)
of QR Code AI show what a camera screen can look like on an iPhone, and the web pages
[QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) do the same in Safari.
The iOS guides for [QR codes](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/ios) and for
[barcodes](https://qrcode-ai.com/en-US/barcode-scanner/sdk/ios) cover the published package.

To test a change to the binding, scan something new: a link from the
[link QR code generator](https://qrcode-ai.com/en-US/qr-code-generator/link), a label from the
[Code 128 generator](https://qrcode-ai.com/en-US/barcode-generator/code-128), or a type you did not try yet from the
[QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator).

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
[Android](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) and
[Deno](https://jsr.io/@qrcode-ai-com/qrcode-barcode-scanner).

<sub>Language and platform names and logos belong to their owners. They identify a runtime or a destination and imply no endorsement.</sub>

## The Swift package repository

The package SwiftPM reads lives in its own repository,
[`qrcode-ai-com/qrcode-barcode-scanner-swift`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift),
with `Package.swift` at its root, the library product and module `QRCodeBarcodeScanner`, and
the engine compiled for iOS devices, the iOS simulator and macOS. Version 0.15.0 is its tag
`0.15.0`, whose `Package.swift` pins `QrcodeAiScannerFFI.xcframework.zip` of this repository's
release [`swift-v0.15.0`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/swift-v0.15.0)
by its sha256. Nothing in it is edited by hand:
[`scripts/stage-swift-package.py`](../../scripts/stage-swift-package.py) writes it from
[`package/`](package/) and the engine tag `package/satellite.json` pins, and the workflow
[Swift package](../../.github/workflows/swift-package.yml) builds it, compares that repository
with its stage and installs it in a clean Swift package on macOS, where it reads both codes of
the mixed fixture in the fast, full and frame profiles. On 26 December 2026 a clean SwiftPM
consumer on macOS resolved the tag `0.15.0` by its URL, built it and read both codes of that
fixture in the three profiles, with no time budget; a scan on an iOS simulator or device is not yet qualified. The package is listed on the
[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift). The release steps and the index submission are the
owner's, in [LISTING.md](LISTING.md).

## Build the xcframework locally

The Swift code and the xcframework are generated, so a fresh checkout does not open in Xcode until you
run these commands on a Mac. Then add this `bindings/swift` folder to your app as a local package and
link its `QrcodeAiScanner` library. The local package keeps the original spelling: the
`QrcodeAiScanner` module, and the `QrcodeAiScannerFFI` binary target that the published package also
uses.

```bash
# from repo root: the uniffi crate is EXCLUDED from the workspace, so always
# address it with --manifest-path and read its crate-local target/ dir (NOT -p,
# NOT the root target/). This mirrors the `ios` job in .github/workflows/mobile.yml.
rustup target add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios
MP=crates/qrcode-ai-scanner-uniffi/Cargo.toml
T=crates/qrcode-ai-scanner-uniffi/target
# Without default features, the library leaves out uniffi's generator, which only
# the uniffi-bindgen-swift bin needs.
cargo build --release --manifest-path "$MP" --no-default-features --lib --target aarch64-apple-ios
cargo build --release --manifest-path "$MP" --no-default-features --lib --target aarch64-apple-ios-sim
cargo build --release --manifest-path "$MP" --no-default-features --lib --target x86_64-apple-ios

mkdir -p bindings/swift/Sources/QrcodeAiScanner build/swift/Modules
cargo run --manifest-path "$MP" --bin uniffi-bindgen-swift -- \
  "$T/aarch64-apple-ios/release/libqrcode_ai_scanner_uniffi.a" \
  bindings/swift/Sources/QrcodeAiScanner --swift-sources
cargo run --manifest-path "$MP" --bin uniffi-bindgen-swift -- \
  "$T/aarch64-apple-ios/release/libqrcode_ai_scanner_uniffi.a" \
  build/swift/Modules --headers --modulemap --module-name qrcode_ai_scanner_uniffiFFI \
  --modulemap-filename module.modulemap --link-frameworks CoreFoundation

mkdir -p build/sim
lipo -create \
  "$T/aarch64-apple-ios-sim/release/libqrcode_ai_scanner_uniffi.a" \
  "$T/x86_64-apple-ios/release/libqrcode_ai_scanner_uniffi.a" \
  -output build/sim/libqrcode_ai_scanner_uniffi.a
xcodebuild -create-xcframework \
  -library "$T/aarch64-apple-ios/release/libqrcode_ai_scanner_uniffi.a" -headers build/swift/Modules \
  -library build/sim/libqrcode_ai_scanner_uniffi.a -headers build/swift/Modules \
  -output bindings/swift/build/QrcodeAiScannerFFI.xcframework
```

## Cutting a release (iOS)

A SwiftPM binary target resolves a remote consumer via `url + checksum`, and the
checksum must match the **exact** asset the release serves. `release.sh` is the
one place that produces a matching pair: it builds the xcframework, computes its
checksum, and pins `Package.swift` from a single local build. Run it on a mac:

```bash
bindings/swift/release.sh vX.Y.Z   # the tag being released
```

It mutates only the working tree (rewrites `Package.swift`, fills `build/`) and
prints the exact `git` + `gh release` commands: the network steps stay in your
hands. The tag then fires `mobile.yml`, where two guards make a broken release
impossible: **Guard A** rejects a tag whose `Package.swift` is still in dev
(`path:`) mode, and **Guard B** re-downloads the published asset and fails if its
checksum ≠ the pin. So a tagged release either resolves cleanly for consumers or
never ships.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**. The license of each component is stated in its own license files.

## License

The source is under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). The xcframework also holds the reader code
derived from rxing and the GS1 Barcode Syntax Dictionary, both under Apache-2.0, and the QR code
search derived from quirc, under ISC, so it is
`MIT AND Apache-2.0 AND ISC`; it carries `LICENSE`, `LICENSING.md` and the notices inside its bundle. The
[licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) lists each part.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**. The license of each component is stated in its own license files.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
