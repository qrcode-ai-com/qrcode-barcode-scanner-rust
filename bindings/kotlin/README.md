<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-android-dark.gif?v=62de9752d54f">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-android-light.gif?v=9cf3910cb302" alt="QR Code &amp; Barcode Scanner for Android: the Kotlin logo, the quick start in Kotlin, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner for Android

Read QR codes and barcodes in an Android app, in Kotlin, from an image or from camera pixels. One call returns the text, the format and the position of each code: QR Code, Data Matrix, PDF417, EAN-13, UPC-A, Code 128 and more. The decoder is a native library inside the AAR. It works offline and needs no Google Play services.

```kotlin
// settings.gradle.kts
dependencyResolutionManagement {
    repositories {
        google()
        mavenCentral()
        maven { url = uri("https://jitpack.io") }
    }
}

// app/build.gradle.kts
dependencies {
    implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.15.0")
}
```

## Scan an image

Save the [sample picture of a parcel](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg),
whose label holds a QR code and a Code 128 barcode, as `app/src/main/assets/label.jpg`. Then, off the main
thread:

```kotlin
import org.json.JSONObject
import uniffi.qrcode_ai_scanner_uniffi.scan

val image = context.assets.open("label.jpg").use { it.readBytes() }
val report = JSONObject(scan(image, "full"))

val codes = report.getJSONArray("detections")
for (i in 0 until codes.length()) {
    val code = codes.getJSONObject(i)
    // A stranger wrote this text, and control characters can change a terminal.
    val text = code.getJSONObject("content").getString("text").filterNot { it.isISOControl() }
    println("${code.getString("symbology")} $text")
}
```

Logcat shows both values:

```text
qr_code https://qrc-ai.com/76xMa
code128 STOCK-4827
```

An image without a code gives an empty `detections` array, not an error. `scan` takes the bytes of a
PNG, JPEG, WebP or GIF file and returns when the scan is done, so call it from a worker, for example
in `withContext(Dispatchers.Default)`.

<!-- qrcode-ai-readme-actions:v2 -->

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20scan%20QR%20codes%20and%20barcodes%20from%20a%20Bitmap%20or%20a%20camera%20frame%20in%20an%20Android%20app%20written%20in%20Kotlin%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Android%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20in%20an%20Android%20app%2C%20in%20Kotlin%2C%20from%20an%20image%20or%20from%20camera%20pixels.%20One%20call%20returns%20the%20text%2C%20the%20format%20and%20the%20position%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20decoder%20is%20a%20native%20library%20inside%20the%20AAR.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fjitpack.io%2F%23qrcode-ai-com%2Fqrcode-barcode-scanner%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fmobile.mdx%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fandroid%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fandroid%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20scan%20QR%20codes%20and%20barcodes%20from%20a%20Bitmap%20or%20a%20camera%20frame%20in%20an%20Android%20app%20written%20in%20Kotlin%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Android%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20in%20an%20Android%20app%2C%20in%20Kotlin%2C%20from%20an%20image%20or%20from%20camera%20pixels.%20One%20call%20returns%20the%20text%2C%20the%20format%20and%20the%20position%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20decoder%20is%20a%20native%20library%20inside%20the%20AAR.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fjitpack.io%2F%23qrcode-ai-com%2Fqrcode-barcode-scanner%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fmobile.mdx%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fandroid%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fandroid%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20scan%20QR%20codes%20and%20barcodes%20from%20a%20Bitmap%20or%20a%20camera%20frame%20in%20an%20Android%20app%20written%20in%20Kotlin%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Android%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20in%20an%20Android%20app%2C%20in%20Kotlin%2C%20from%20an%20image%20or%20from%20camera%20pixels.%20One%20call%20returns%20the%20text%2C%20the%20format%20and%20the%20position%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20decoder%20is%20a%20native%20library%20inside%20the%20AAR.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fjitpack.io%2F%23qrcode-ai-com%2Fqrcode-barcode-scanner%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fmobile.mdx%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fandroid%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fandroid%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20scan%20QR%20codes%20and%20barcodes%20from%20a%20Bitmap%20or%20a%20camera%20frame%20in%20an%20Android%20app%20written%20in%20Kotlin%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Android%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20in%20an%20Android%20app%2C%20in%20Kotlin%2C%20from%20an%20image%20or%20from%20camera%20pixels.%20One%20call%20returns%20the%20text%2C%20the%20format%20and%20the%20position%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20decoder%20is%20a%20native%20library%20inside%20the%20AAR.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fjitpack.io%2F%23qrcode-ai-com%2Fqrcode-barcode-scanner%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fmobile.mdx%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fandroid%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fandroid%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I scan QR codes and barcodes from a Bitmap or a camera frame in an Android app written in Kotlin? This is about QR Code & Barcode Scanner for Android, open source and published by QR Code AI. Provided README context (verify against the sources): Read QR codes and barcodes in an Android app, in Kotlin, from an image or from camera pixels. One call returns the text, the format and the position of each code: QR Code, Data Matrix, PDF417, EAN-13, UPC-A, Code 128 and more. The decoder is a native library inside the AAR. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/api/mobile.mdx https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/sdk/android https://qrcode-ai.com/en-US/barcode-scanner/sdk/android https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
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

One call reads the QR codes and barcodes of a picture, whatever their formats. The same lines print for this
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

This picture has nothing to read. `scan` throws nothing, and `detections` is empty. The report says whether the search was finished:

```kotlin
val answer = when {
    codes.length() > 0 -> "at least one code"
    report.getJSONObject("trace").optBoolean("budget_exhausted") -> "the time limit stopped the search: try budgetMs = 0uL"
    else -> "no code in this picture"
}
```

## Install notes

JitPack coordinate: com.github.qrcode-ai-com:qrcode-barcode-scanner:0.15.0

- Write the version without a `v`. JitPack treats `v0.15.0` as another build of the same tag.
- A [clean Android project](../../tests/consumers/jitpack-android/) installs the AAR from jitpack.io
  with that one line and scans on an emulator, in a debug build and in an R8-minified build.
- Android 5.0 (API 21) is the minimum. The AAR holds the library for `arm64-v8a`, `armeabi-v7a`,
  `x86_64` and `x86`. The 64-bit libraries are aligned for devices with 16 KB memory pages.
- The AAR brings [JNA](https://github.com/java-native-access/jna), which loads the native library,
  and its own R8 rules.
- JitPack is the only place that serves this package. It is not on Maven Central.

## Scan camera frames and set options

`scanFrame` takes raw RGBA pixels, four bytes each, with the width and the height. Your app opens the
camera and asks for the permission. With [CameraX](https://developer.android.com/media/camera/camerax/analyze), ask for RGBA frames, and leave out the
padding that a row can end with:

```kotlin
import androidx.camera.core.ImageAnalysis
import androidx.camera.core.ImageProxy
import uniffi.qrcode_ai_scanner_uniffi.scanFrame

/** The RGBA pixels of a camera frame, without the padding of its rows. */
fun rgba(frame: ImageProxy): ByteArray {
    val plane = frame.planes[0]
    val row = frame.width * 4
    val pixels = ByteArray(row * frame.height)
    for (y in 0 until frame.height) {
        plane.buffer.position(y * plane.rowStride)
        plane.buffer.get(pixels, y * row, row)
    }
    return pixels
}

val analysis = ImageAnalysis.Builder()
    .setOutputImageFormat(ImageAnalysis.OUTPUT_IMAGE_FORMAT_RGBA_8888)
    .setBackpressureStrategy(ImageAnalysis.STRATEGY_KEEP_ONLY_LATEST)
    .build()

// executor: a background thread, for example Executors.newSingleThreadExecutor()
analysis.setAnalyzer(executor) { frame ->
    val json = frame.use { scanFrame(rgba(it), it.width.toUInt(), it.height.toUInt()) }
    // read json as above, then go back to the main thread to show it
}
```

| Argument | Meaning |
|---|---|
| `profile` | `"full"` also judges how well a QR code scans, `"fast"` judges less, `"frame"` only reads. |
| `formats` | The formats to look for, such as `listOf("qr_code", "ean13")`. Left out, every format is read. |
| `budgetMs` | The time limit in milliseconds. `0` removes it. |
| `retail` | `"mode1"`, `"mode2"` or `"mode3"` groups GS1 codes by product number, the way a checkout scanner sends them. |

A refused image or option throws a `ScanBindingException`. For a fault of the scan itself, the message
ends with a code such as `[QRS-001]`, explained in the [error list](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.15.0/docs/api/errors.mdx).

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

If you decode it with `kotlinx.serialization`, use `Json { ignoreUnknownKeys = true }`: new versions
add keys. When `content.charset` is `"unknown"`, use the bytes in `content.raw` (base64) instead of
the text. The [report format](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.15.0/spec/01-report.md) describes every field.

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
| Gradle: `Could not find com.github.qrcode-ai-com:qrcode-barcode-scanner` | JitPack is not in the list of repositories | Add `maven { url = uri("https://jitpack.io") }` in `settings.gradle.kts`, where the first example shows it |
| The manifest merger asks for a higher `minSdkVersion` | The app allows a version older than Android 5.0 | Use `minSdk = 21` or later |
| A message that ends with `[QRS-001]` | The bytes are not a PNG, JPEG, WebP or GIF: a HEIC photo or a PDF, for example | Decode the photo to a `Bitmap` and scan its pixels, as below |
| A message that ends with `[QRS-004]` | The pixels are not `width * height * 4` bytes: a YUV frame, or rows with padding | Use `rgba` above |
| The screen freezes during a scan | The scan runs on the main thread | Call it from a worker, for example in `withContext(Dispatchers.Default)` |

## Questions

**How do I scan a `Bitmap`?** Its `ARGB_8888` pixels are stored as red, green, blue and alpha bytes, which is what `scanFrame` takes:

```kotlin
val bitmap = photo.copy(Bitmap.Config.ARGB_8888, false)
val pixels = ByteBuffer.allocate(bitmap.byteCount)
bitmap.copyPixelsToBuffer(pixels)
val json = scanFrame(pixels.array(), bitmap.width.toUInt(), bitmap.height.toUInt(), profile = "full")
```

**Should I use ML Kit instead?** Google's [ML Kit](https://developers.google.com/ml-kit/vision/barcode-scanning/android) is made for the live camera and is a good choice for an app that only
exists on Android and iOS. Choose this package when your server, your website and your phones must run the same open-source decoder, or
when you need the quality score of a QR code or a format such as MaxiCode.

**How much does it add to my app?** The native library of version 0.15.0 is 2.2 MB compressed for `arm64-v8a` and 1.9 MB for `armeabi-v7a`. An Android App
Bundle sends a phone only the one it needs.

**Is there a camera screen in the package?** No. It reads images and pixels, so you keep your own CameraX or Compose screen.

**Can it create a QR code?** No, it only reads. Create one with the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator), then point
your app at it.

## Try your screen on real codes

A camera screen is judged in the hand. Print a shelf label with the
[Code 128 generator](https://qrcode-ai.com/en-US/barcode-generator/code-128) or another type with the
[barcode generator](https://qrcode-ai.com/en-US/barcode-generator), and show a link from the
[link QR code generator](https://qrcode-ai.com/en-US/qr-code-generator/link) on your computer. A Wi-Fi code from the
[QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) tests longer text.

QR Code AI's own [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) and
[barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) are on Google Play: install one to compare speed and
distance on the same label. The [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and
[barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) pages do the same in Chrome. The Android guides for
[QR codes](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/android) and for [barcodes](https://qrcode-ai.com/en-US/barcode-scanner/sdk/android) cover
camera capture and report handling.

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
[Swift](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift) and
[Deno](https://jsr.io/@qrcode-ai-com/qrcode-barcode-scanner).

<sub>Language and platform names and logos belong to their owners. They identify a runtime or a destination and imply no endorsement.</sub>

## Build locally

The Kotlin code and the native libraries are generated from the shared UniFFI crate, so they are not
in the repository. From its root, with [cargo-ndk](https://github.com/bbqsrc/cargo-ndk), the Android
NDK r27 and Gradle 8.9:

```sh
cargo ndk -t arm64-v8a -t x86_64 \
  -o bindings/kotlin/qrcodeaiscanner/src/main/jniLibs \
  build --release --manifest-path crates/qrcode-ai-scanner-uniffi/Cargo.toml --no-default-features --lib
cargo build --release --manifest-path crates/qrcode-ai-scanner-uniffi/Cargo.toml --no-default-features --lib
cargo run --manifest-path crates/qrcode-ai-scanner-uniffi/Cargo.toml --bin uniffi-bindgen -- \
  generate --library crates/qrcode-ai-scanner-uniffi/target/release/libqrcode_ai_scanner_uniffi.so \
  --language kotlin --out-dir bindings/kotlin/qrcodeaiscanner/src/main/kotlin

cd bindings/kotlin && gradle :qrcodeaiscanner:assembleRelease
# writes qrcodeaiscanner/build/outputs/aar/qrcodeaiscanner-release.aar
```

On macOS the host library is `libqrcode_ai_scanner_uniffi.dylib`.

## License

The AAR is `MIT AND Apache-2.0 AND ISC`. Our source is under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE); the
reader code derived from rxing and the GS1 Barcode Syntax Dictionary are under Apache-2.0, and the QR
code search derived from quirc is under ISC. The AAR carries `LICENSE-APACHE-2.0`, the GS1 `NOTICE`
and `THIRD-PARTY.md`, which holds the ISC text, at its root, and the
[licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) lists each part.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**. The license of each component is stated in its own license files.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
