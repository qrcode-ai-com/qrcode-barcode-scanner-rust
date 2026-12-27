<p align="center">
  <a href="https://pub.dev/packages/qr_barcode_scanner">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-flutter-dark.gif?v=3b4959558539">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-flutter-light.gif?v=40d29cf16c61" alt="QR Code &amp; Barcode Scanner for Flutter: the Flutter logo, the quick start in Dart, and a QR code and a barcode being read by a camera" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner for Flutter

Scan QR codes and barcodes in a Flutter app, on Android and iOS, from an image or from camera pixels. You get typed Dart objects with the text, the format and the position of each code: QR Code, Data Matrix, PDF417, EAN-13, UPC-A, Code 128 and more. The decoder is native and works offline.

Add it to your app. For a new one, run `flutter create first_scan` and `cd first_scan` first:

```sh
flutter pub add qr_barcode_scanner
```

## Scan an image

Save the [sample picture of a parcel](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg),
whose label holds a QR code and a Code 128 barcode, as `assets/label.jpg`, and list it under
`flutter: assets:` in your `pubspec.yaml`. Then:

```dart
import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';
import 'package:qr_barcode_scanner/qr_barcode_scanner.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  await QrcodeAiScanner.init(); // once, before any scan

  final label = await rootBundle.load('assets/label.jpg');
  final report = await QrcodeAiScanner.scan(label.buffer.asUint8List());

  for (final code in report.detections) {
    // A stranger wrote this text, and control characters can change a terminal.
    final text = code.content.text.replaceAll(RegExp(r'\p{C}', unicode: true), '?');
    debugPrint('${code.symbology.name} $text');
  }
}
```

The console shows both values:

```text
qrCode https://qrc-ai.com/76xMa
code128 STOCK-4827
```

An image without a code gives an empty `detections` list, not an error. The scan runs on a native
worker thread, so `await` does not block the interface.

<!-- qrcode-ai-readme-actions:v2 -->

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20scan%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20a%20Flutter%20app%2C%20and%20what%20must%20I%20set%20up%20on%20Android%20and%20iOS%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Flutter%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Scan%20QR%20codes%20and%20barcodes%20in%20a%20Flutter%20app%2C%20on%20Android%20and%20iOS%2C%20from%20an%20image%20or%20from%20camera%20pixels.%20You%20get%20typed%20Dart%20objects%20with%20the%20text%2C%20the%20format%20and%20the%20position%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20decoder%20is%20native%20and%20works%20offline.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fpub.dev%2Fpackages%2Fqr_barcode_scanner%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fflutter.mdx%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fflutter%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fflutter%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20scan%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20a%20Flutter%20app%2C%20and%20what%20must%20I%20set%20up%20on%20Android%20and%20iOS%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Flutter%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Scan%20QR%20codes%20and%20barcodes%20in%20a%20Flutter%20app%2C%20on%20Android%20and%20iOS%2C%20from%20an%20image%20or%20from%20camera%20pixels.%20You%20get%20typed%20Dart%20objects%20with%20the%20text%2C%20the%20format%20and%20the%20position%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20decoder%20is%20native%20and%20works%20offline.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fpub.dev%2Fpackages%2Fqr_barcode_scanner%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fflutter.mdx%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fflutter%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fflutter%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20scan%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20a%20Flutter%20app%2C%20and%20what%20must%20I%20set%20up%20on%20Android%20and%20iOS%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Flutter%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Scan%20QR%20codes%20and%20barcodes%20in%20a%20Flutter%20app%2C%20on%20Android%20and%20iOS%2C%20from%20an%20image%20or%20from%20camera%20pixels.%20You%20get%20typed%20Dart%20objects%20with%20the%20text%2C%20the%20format%20and%20the%20position%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20decoder%20is%20native%20and%20works%20offline.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fpub.dev%2Fpackages%2Fqr_barcode_scanner%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fflutter.mdx%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fflutter%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fflutter%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20scan%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20a%20Flutter%20app%2C%20and%20what%20must%20I%20set%20up%20on%20Android%20and%20iOS%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Flutter%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Scan%20QR%20codes%20and%20barcodes%20in%20a%20Flutter%20app%2C%20on%20Android%20and%20iOS%2C%20from%20an%20image%20or%20from%20camera%20pixels.%20You%20get%20typed%20Dart%20objects%20with%20the%20text%2C%20the%20format%20and%20the%20position%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20decoder%20is%20native%20and%20works%20offline.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fpub.dev%2Fpackages%2Fqr_barcode_scanner%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fflutter.mdx%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fflutter%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fflutter%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I scan QR codes and barcodes from an image in a Flutter app, and what must I set up on Android and iOS? This is about QR Code & Barcode Scanner for Flutter, open source and published by QR Code AI. Provided README context (verify against the sources): Scan QR codes and barcodes in a Flutter app, on Android and iOS, from an image or from camera pixels. You get typed Dart objects with the text, the format and the position of each code: QR Code, Data Matrix, PDF417, EAN-13, UPC-A, Code 128 and more. The decoder is native and works offline. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://pub.dev/packages/qr_barcode_scanner https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/api/flutter.mdx https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/sdk/flutter https://qrcode-ai.com/en-US/barcode-scanner/sdk/flutter https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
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

One call reads the QR codes and barcodes of a picture, whatever their formats. The
[example app](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/bindings/flutter/example) opens on this
[market picture](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/README.md) and outlines each code:

| `symbology` | `content.text` |
|---|---|
| `qrCode` | `https://qrcode-ai.com` |
| `dataMatrix` | `CRATE-07` |
| `aztec` | `PAID 14.50` |
| `ean13` | `2400612002405` |
| `code128` | `48120612` |

## When the picture holds no code

<p align="center">
  <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/objects/coffee-without-code.jpg?v=3f8d2d4cf293" alt="A flat white and a croissant on a sunny cafe table, with no code in the picture" width="440">
</p>

This picture has nothing to read. `scan` throws nothing: the list is empty, and `trace` says whether the search was finished.

```dart
String answer(ScanReport report) {
  if (report.detections.isNotEmpty) return 'at least one code';
  if (report.trace.budgetExhausted == true) {
    return 'the time limit stopped the search: try budgetMs: 0';
  }
  return 'no code in this picture';
}
```

## Platforms and build

| | Minimum | Processors |
|---|---|---|
| Android | Android 5.0 (API 21) | `arm64-v8a`, `armeabi-v7a`, `x86_64`, `x86` |
| iOS | iOS 13 | Devices, Apple silicon simulators, Intel simulators |
| Flutter | 3.35.3, with Dart 3.9.2 | |

**You do not need Rust.** On iOS with Swift Package Manager, the library is in the package, already
built. For Android, and for iOS with CocoaPods, a machine without rustup downloads the native library
of the exact package version from its
[GitHub release](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) and checks its signature before using it. If rustup is installed, the
build compiles the library from source. To use the signed library there too, add this
`cargokit_options.yaml` next to your app's `pubspec.yaml`:

```yaml
use_precompiled_binaries: true
```

Building from source needs Rust 1.95 or later and, for Android, NDK r28 or later: NDK r28 aligns the
library for devices with 16 KB memory pages.

> **Android with Gradle 9 (Flutter 3.50).** The package builds with AGP 8 and Gradle 8, and with AGP 9
> and Gradle 9. With AGP 9, keep `android.newDsl=false` in `android/gradle.properties`: Flutter 3.50's
> template sets it.
> Versions 0.12.2 and earlier stop on Gradle 9 with `Could not find method exec()`; update the package.

## Scan camera frames

The package reads pixels; your app opens the camera, asks for the permission and shows the preview.
Convert a frame to RGBA, four bytes per pixel, and pass it on:

```dart
final report = await QrcodeAiScanner.scanFrame(rgba, width, height);
```

With the [`camera`](https://pub.dev/packages/camera) package, ask for `ImageFormatGroup.yuv420` on Android and on iOS. Its first plane is the
brightness of the picture, which is all the scanner needs. Repeat it as red, green and blue:

```dart
/// The brightness plane of a camera frame, as the gray RGBA pixels scanFrame takes.
Uint8List grayRgba(Uint8List luma, int width, int height, int bytesPerRow) {
  final rgba = Uint8List(width * height * 4);
  var out = 0;
  for (var row = 0; row < height; row++) {
    var at = row * bytesPerRow; // a row can end with padding
    for (var column = 0; column < width; column++) {
      final value = luma[at++];
      rgba[out++] = value;
      rgba[out++] = value;
      rgba[out++] = value;
      rgba[out++] = 255;
    }
  }
  return rgba;
}
```

```dart
var busy = false;

// controller: a CameraController made with imageFormatGroup: ImageFormatGroup.yuv420
await controller.startImageStream((frame) async {
  if (busy) return; // one frame at a time
  busy = true;
  try {
    final luma = frame.planes.first;
    final rgba = grayRgba(luma.bytes, frame.width, frame.height, luma.bytesPerRow);
    final report = await QrcodeAiScanner.scanFrame(rgba, frame.width, frame.height);
    if (report.detections.isNotEmpty) onCode(report.detections.first);
  } finally {
    busy = false;
  }
});
```

An Aztec code away from the center can be missed in a hard frame, so ask people to center it.

## Profiles and time limits

| Profile | Use | Time limit |
|---|---|---|
| `'full'` | Reads the codes and judges how well a QR code scans. The default of `scan`. | 4000 ms |
| `'fast'` | Reads, with a shorter judgment. | 800 ms |
| `'frame'` | Only reads. The default of `scanFrame`. | 80 ms |

`budgetMs` replaces the limit of the profile, and `0` removes it:

```dart
final report = await QrcodeAiScanner.scan(bytes, profile: 'fast', budgetMs: 0);
```

When the limit cut a scan, `report.trace.budgetExhausted` is `true`: a code can be missing, and a
`null` score means "not judged", never zero. A negative `budgetMs` throws a `RangeError`. Other faults
throw a message that ends with a code such as `[QRS-006]`.

## Debug builds and scan time

Simulators and emulators run Flutter in debug mode only. The native library is optimized there too,
but an emulator is still much slower than a phone, and the 80 ms of `'frame'` can be too short. Give
`budgetMs` a larger value while you develop, then measure on a device.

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
format and the place where the engine measured it. [`ScanReport`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.15.0/bindings/flutter/lib/report.dart) is fully typed:

| Member | Meaning |
|---|---|
| `detections` | One entry for each distinct content, with `symbology`, `content` and a typed `payload` (link, Wi-Fi, contact, GS1 data and others). |
| `score` | How well a QR code will scan, from 0 to 100, with its grades. |
| `hints` | What would make the QR code easier to scan. |
| `trace` | What the scan did, and whether the time limit cut it. |

A value that a newer engine adds reads as `unknown` instead of throwing. If
`content.charset.isLossy` is `true`, use the bytes in `content.raw` instead of the text. The score is
a software measurement for QR codes; it does not replace a hardware barcode verifier.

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

## Common errors

| What you see | Why | What to do |
|---|---|---|
| `flutter_rust_bridge has not been initialized` | A scan ran before the setup | Call `await QrcodeAiScanner.init();` once, after `WidgetsFlutterBinding.ensureInitialized();` |
| A message that ends with `[QRS-001]` | The bytes are not a PNG, JPEG, WebP or GIF: a HEIC photo or a PDF, for example | Ask the image picker for a JPEG, or pass pixels to `scanFrame` |
| A message that ends with `[QRS-004]` | The pixels are not `width * height * 4` bytes: a raw camera plane, or rows with padding | Convert the frame with `grayRgba` above |
| `RangeError` | `budgetMs` is negative | Use `0` for no time limit |
| Nothing is found in the emulator | A debug build on an emulator is slow, and 80 ms is short | Give `budgetMs: 1000`, then measure on a phone |

## Questions

**Does it open the camera for me?** No. It reads images and pixels, so you keep your own camera screen. For a ready camera widget, use
[`mobile_scanner`](https://pub.dev/packages/mobile_scanner). It uses ML Kit on Android and Apple Vision on iOS. This package runs one
decoder on both systems, works on images your app already holds, and adds a quality score for QR codes.

**Does it work without a network, and without Google Play services?** Yes. The decoder is a native library inside your app.

**How do I scan a picture from the gallery?** Take the bytes from your image picker and pass them to `scan`. With
[`image_picker`](https://pub.dev/packages/image_picker), that is `QrcodeAiScanner.scan(await file.readAsBytes())`.

**Does it work with Swift Package Manager?** Yes, and you have nothing to set. Flutter 3.44 and later take the plugin as a Swift
package: it needs no CocoaPods, and Flutter no longer names it among the plugins that do not support Swift Package Manager. With an
older Flutter, or in an app that turned Swift Package Manager off, it is a [CocoaPods](https://guides.cocoapods.org/using/getting-started.html)
pod, as before. Version 0.15.0 and earlier are pods only.

**Does it run on the web or on desktop?** This package covers Android and iOS. For a web page, use the
[browser package](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm).

**Can it create a QR code?** No, it only reads. Create one with the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator), then point
your app at it.

## Codes to point your app at

You need printed or displayed codes to try a camera screen. Make a link with the
[link QR code generator](https://qrcode-ai.com/en-US/qr-code-generator/link) and a stock label with the
[Code 128 generator](https://qrcode-ai.com/en-US/barcode-generator/code-128); the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) and
the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) cover the other types.

To compare your screen with a finished product, try the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app)
and the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) of QR Code AI on the same code, or the
[QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and the [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) that run in a web
page. The Flutter guides for [QR codes](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/flutter) and for
[barcodes](https://qrcode-ai.com/en-US/barcode-scanner/sdk/flutter) explain the typed report and the native libraries.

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
[Swift](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift),
[Android](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) and
[Deno](https://jsr.io/@qrcode-ai-com/qrcode-barcode-scanner).

<sub>Language and platform names and logos belong to their owners. They identify a runtime or a destination and imply no endorsement.</sub>

## Documentation and license

[Flutter guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.15.0/docs/api/flutter.mdx) ·
[Example app](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/bindings/flutter/example) ·
[Report format](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.15.0/spec/01-report.md) ·
[Security](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.15.0/SECURITY.md) ·
[Report a bug](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues)

The package is `MIT AND Apache-2.0 AND ISC`. Our source is under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE);
the reader code derived from rxing and the GS1 Barcode Syntax Dictionary are under Apache-2.0, and
the QR code search derived from quirc is under ISC. The `LICENSE` file of the package holds the three
texts, with the GS1 `NOTICE` beside it, and the
[licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) lists each part.

Developed by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
