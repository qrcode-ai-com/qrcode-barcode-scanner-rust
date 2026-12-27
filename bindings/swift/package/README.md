<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-ios-dark.gif?v=8060548471eb">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-ios-light.gif?v=648182fad41f" alt="QR Code &amp; Barcode Scanner for iOS: the Swift logo, the quick start in Swift, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner for Swift

Read QR codes and barcodes in an iOS or macOS app, from an image or from camera pixels. One call returns the text, the format and the position of each code: QR Code, Data Matrix, PDF417, EAN-13, UPC-A, Code 128 and more. The decoder is compiled into the package and works offline.

[![Swift versions](https://img.shields.io/endpoint?url=https%3A%2F%2Fswiftpackageindex.com%2Fapi%2Fpackages%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-swift%2Fbadge%3Ftype%3Dswift-versions)](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift)
[![Platforms](https://img.shields.io/endpoint?url=https%3A%2F%2Fswiftpackageindex.com%2Fapi%2Fpackages%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-swift%2Fbadge%3Ftype%3Dplatforms)](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift)

## Install

In Xcode, choose **File > Add Package Dependencies** and paste this repository's URL. In a
`Package.swift`, add:

```swift
.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.14.0")
```

Then link `.product(name: "QRCodeBarcodeScanner", package: "qrcode-barcode-scanner-swift")` to your
target. The library comes prebuilt, so you do not need Rust.

## Scan an image

Take the [sample picture of a parcel](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg),
whose label holds a QR code and a Code 128 barcode, and pass its bytes to `scan`:

```swift
import Foundation
import QRCodeBarcodeScanner

struct Report: Decodable {
    struct Detection: Decodable {
        struct Content: Decodable { let text: String }
        let symbology: String
        let content: Content
    }
    let detections: [Detection]
}

let image = try Data(contentsOf: URL(fileURLWithPath: "label.jpg"))
let json = try scan(image: image, profile: "full")
let report = try JSONDecoder().decode(Report.self, from: Data(json.utf8))

for code in report.detections {
    // Escaped: a stranger wrote this text, and control characters can change a terminal.
    let text = code.content.text.unicodeScalars.map { $0.escaped(asASCII: true) }.joined()
    print(code.symbology, text)
}
```

The console shows both values:

```text
qr_code https://qrc-ai.com/76xMa
code128 STOCK-4827
```

An image without a code gives an empty `detections` array, not an error. `scan` takes the bytes of a
PNG, JPEG, WebP or GIF file; convert a HEIC photo first, for example with `jpegData`. It returns when
the scan is done, so call it off the main thread, for example in a `Task.detached`.

<!-- qrcode-ai-readme-actions:v2 -->

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20scan%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20an%20iOS%20or%20macOS%20app%20written%20in%20Swift%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Swift%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20in%20an%20iOS%20or%20macOS%20app%2C%20from%20an%20image%20or%20from%20camera%20pixels.%20One%20call%20returns%20the%20text%2C%20the%20format%20and%20the%20position%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20decoder%20is%20compiled%20into%20the%20package%20and%20works%20offline.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-swift%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fmobile.mdx%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fios%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fios%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20scan%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20an%20iOS%20or%20macOS%20app%20written%20in%20Swift%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Swift%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20in%20an%20iOS%20or%20macOS%20app%2C%20from%20an%20image%20or%20from%20camera%20pixels.%20One%20call%20returns%20the%20text%2C%20the%20format%20and%20the%20position%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20decoder%20is%20compiled%20into%20the%20package%20and%20works%20offline.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-swift%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fmobile.mdx%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fios%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fios%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20scan%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20an%20iOS%20or%20macOS%20app%20written%20in%20Swift%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Swift%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20in%20an%20iOS%20or%20macOS%20app%2C%20from%20an%20image%20or%20from%20camera%20pixels.%20One%20call%20returns%20the%20text%2C%20the%20format%20and%20the%20position%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20decoder%20is%20compiled%20into%20the%20package%20and%20works%20offline.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-swift%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fmobile.mdx%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fios%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fios%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20scan%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20an%20iOS%20or%20macOS%20app%20written%20in%20Swift%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Swift%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20in%20an%20iOS%20or%20macOS%20app%2C%20from%20an%20image%20or%20from%20camera%20pixels.%20One%20call%20returns%20the%20text%2C%20the%20format%20and%20the%20position%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20decoder%20is%20compiled%20into%20the%20package%20and%20works%20offline.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-swift%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fmobile.mdx%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fios%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fios%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I scan QR codes and barcodes from an image in an iOS or macOS app written in Swift? This is about QR Code & Barcode Scanner for Swift, open source and published by QR Code AI. Provided README context (verify against the sources): Read QR codes and barcodes in an iOS or macOS app, from an image or from camera pixels. One call returns the text, the format and the position of each code: QR Code, Data Matrix, PDF417, EAN-13, UPC-A, Code 128 and more. The decoder is compiled into the package and works offline. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/api/mobile.mdx https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/sdk/ios https://qrcode-ai.com/en-US/barcode-scanner/sdk/ios https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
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

One call reads the QR codes and barcodes of a picture, whatever their formats. The same program prints for this
[market picture](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/market.jpg):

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

This picture has nothing to read. `scan` throws nothing, and `detections` is empty. Add `trace` to the `Report` above to know whether the
search was finished:

```swift
struct Trace: Decodable { let budget_exhausted: Bool? }
let trace: Trace
```

`true` means that the time limit stopped the search: scan again with `budgetMs: 0`, which removes the limit.

## Scan camera frames

Your app opens the camera with AVFoundation and asks for the permission. Ask the video output for bi-planar frames: their first
plane is the brightness of the picture, which is all the scanner needs. Repeat it as red, green and blue:

```swift
import CoreVideo

/// The brightness plane of a camera frame, as the gray RGBA pixels scanFrame takes.
func grayRGBA(_ frame: CVPixelBuffer) -> Data? {
    CVPixelBufferLockBaseAddress(frame, .readOnly)
    defer { CVPixelBufferUnlockBaseAddress(frame, .readOnly) }
    guard let plane = CVPixelBufferGetBaseAddressOfPlane(frame, 0) else { return nil }
    let luma = plane.assumingMemoryBound(to: UInt8.self)
    let width = CVPixelBufferGetWidth(frame), height = CVPixelBufferGetHeight(frame)
    let bytesPerRow = CVPixelBufferGetBytesPerRowOfPlane(frame, 0) // a row can end with padding
    var rgba = Data(count: width * height * 4)
    rgba.withUnsafeMutableBytes { (out: UnsafeMutableRawBufferPointer) in
        var at = 0
        for row in 0..<height {
            for column in 0..<width {
                let value = luma[row * bytesPerRow + column]
                out[at] = value
                out[at + 1] = value
                out[at + 2] = value
                out[at + 3] = 255
                at += 4
            }
        }
    }
    return rgba
}
```

```swift
// once, on your AVCaptureVideoDataOutput
output.videoSettings = [kCVPixelBufferPixelFormatTypeKey as String: kCVPixelFormatType_420YpCbCr8BiPlanarFullRange]
output.alwaysDiscardsLateVideoFrames = true

// in captureOutput(_:didOutput:from:), on the queue of the output
guard let frame = CMSampleBufferGetImageBuffer(sampleBuffer), let pixels = grayRGBA(frame) else { return }
let json = try scanFrame(
    rgba: pixels,
    width: UInt32(CVPixelBufferGetWidth(frame)),
    height: UInt32(CVPixelBufferGetHeight(frame))
)
```

| Profile | What it does |
|---|---|
| `"full"` | Reads the codes and judges how well a QR code scans. The default of `scan`. |
| `"fast"` | Reads the codes, with a shorter judgment. |
| `"frame"` | Only reads the codes. The default of `scanFrame`. |

An image that cannot be read, or an unknown option, throws a `ScanBindingError` whose message says
what is wrong.

## What it returns

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#examples">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-dark.png?v=f17e7cda09dd">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-light.png?v=8f49f18f6114" alt="A QR code and Code 128 decoded from the same image, each outlined where the engine measured it" width="100%">
    </picture>
  </a>
</p>

This is a recorded scan of a parcel that holds the same two codes. The report is one JSON string,
the same one that every other package of this scanner returns:

| Key | Meaning |
|---|---|
| `detections` | One entry for each distinct content. Two printed copies are one entry with two `occurrences`. |
| `score` | How well a QR code will scan, from 0 to 100. `null` means it was not measured, never zero. |
| `hints` | What would make the QR code easier to scan. |
| `trace.budget_exhausted` | `true` when the time limit stopped the search before its end. |

New versions add keys and values, so make new keys optional and read values such as `geometry.kind`
as `String`. When `content.charset` is `"unknown"`, use the bytes in `content.raw` (base64) instead of
the text. The [report format](../../../spec/01-report.md) describes every field.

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
[supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats) section of the engine states the known limits.

## Platforms

| Platform | Minimum | Slices of the xcframework |
|---|---|---|
| iOS | 13 | `arm64` |
| iOS simulator | 13 | `arm64`, `x86_64` |
| macOS | 11 | `arm64`, `x86_64` |

The library is static: there is no framework to embed or sign in your app. `Package.swift` pins the
download by its checksum, and SwiftPM refuses any other file.

## Common errors

| What you see | Why | What to do |
|---|---|---|
| `ScanFailed` with `[QRS-001]` | The bytes are not a PNG, JPEG, WebP or GIF: a HEIC photo or a PDF, for example | Take the JPEG of the photo, or pass its pixels to `scanFrame` |
| `ScanFailed` with `[QRS-004]` | The pixels are not `width * height * 4` bytes: a raw camera plane, or rows with padding | Convert the frame with `grayRGBA` above |
| `ScanFailed` with `[QRS-006]` | A format or a limit that does not exist | Use the names of the report, such as `qr_code` and `ean13` |
| `UnknownProfile` | A profile other than the three above | Use `"full"`, `"fast"` or `"frame"` |
| The build fails for visionOS, tvOS or watchOS | The library is built for iOS and macOS only | Keep the scan in the iOS or macOS target |

## Questions

**How do I scan a `UIImage`, an `NSImage` or a `CGImage`?** Draw it into RGBA pixels and pass them to `scanFrame`, without making a file. A
`UIImage` gives its `cgImage`:

```swift
import CoreGraphics

func rgba(_ image: CGImage) -> Data? {
    var pixels = Data(count: image.width * image.height * 4)
    let drawn = pixels.withUnsafeMutableBytes { buffer -> Bool in
        guard let context = CGContext(
            data: buffer.baseAddress, width: image.width, height: image.height,
            bitsPerComponent: 8, bytesPerRow: image.width * 4,
            space: CGColorSpaceCreateDeviceRGB(),
            bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
        ) else { return false }
        context.draw(image, in: CGRect(x: 0, y: 0, width: image.width, height: image.height))
        return true
    }
    return drawn ? pixels : nil
}
```

**Is there a SwiftUI camera view in the package?** No. It reads images and pixels, so you keep your own camera screen. For a ready SwiftUI
view, use [`CodeScanner`](https://swiftpackageindex.com/twostraws/CodeScanner), which reads with the camera API of Apple.

**Why not use Vision, which is already on the device?** Apple's
[`VNDetectBarcodesRequest`](https://developer.apple.com/documentation/vision/vndetectbarcodesrequest) reads codes without any package, and it is enough for many
apps. Choose this package when a Mac, an iPhone, an Android phone and a server must run the same decoder, or when you need the quality
score of a QR code or a format Vision does not list, such as MaxiCode and rectangular Micro QR.

**Does it work in the simulator?** Yes, on Apple silicon and Intel Macs. The simulator has no camera, so scan an image there.

**Can it create a QR code?** No, it only reads. Create one with the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator), then point
your app at it.

## Codes to scan while you build

Keep a code on your Mac's screen and point the iPhone at it: a link from the
[link QR code generator](https://qrcode-ai.com/en-US/qr-code-generator/link), a stock label from the
[Code 128 generator](https://qrcode-ai.com/en-US/barcode-generator/code-128), a contact or a Wi-Fi network from the
[QR code generator](https://qrcode-ai.com/en-US/qr-code-generator), or a product code from the
[barcode generator](https://qrcode-ai.com/en-US/barcode-generator).

The [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) and the
[barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) of QR Code AI are free on the App Store, useful to
compare with your own screen on the same label. Without a phone at hand, the
[QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and the [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) run in Safari. The
iOS guides for [QR codes](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/ios) and for [barcodes](https://qrcode-ai.com/en-US/barcode-scanner/sdk/ios)
cover camera capture and the JSON report.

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

## Source and support

The engine and this package are written in the
[engine repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust), which also takes [bug reports](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) and lists the changes in its
[changelog](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/CHANGELOG.md). `SOURCE.json` names the commit that each version is built from.

The package is distributed under the license of the engine version it is built from. Since engine
0.15.0 that is `MIT AND Apache-2.0 AND ISC`: `LICENSE` holds the MIT License, `LICENSE-APACHE-2.0`
the Apache License 2.0 of the GS1 Barcode Syntax Dictionary and the rxing-derived reader the engine
holds, `THIRD-PARTY.md` the ISC text of the code that comes from quirc, and `NOTICE` the GS1
notice. [LICENSE-NOTES.md](LICENSE-NOTES.md) says which part of the
package each license covers.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**. The license of each component is stated in its own license files.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
