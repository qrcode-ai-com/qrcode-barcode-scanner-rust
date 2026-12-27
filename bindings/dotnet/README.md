[![QR Code & Barcode Scanner for .NET: the .NET logo, the quick start in C#, and a QR code and a barcode being read](https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-dotnet-light.gif?v=4185cf50f8ec)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust)

# QR Code & Barcode Scanner for .NET

Read QR codes and barcodes from an image in C#. Give the scanner the bytes of a file and get the text and the format of each code: QR Code, Data Matrix, PDF417, EAN-13, UPC-A, Code 128 and more. The decoder is a native library inside the package. It runs in your process, with no command to install and no network call.

Add it to your project. For a new one, run `dotnet new console` in an empty folder first:

```sh
dotnet add package QRCodeAI.QRCodeBarcodeScanner
```

## Scan an image

Download this sample picture of a parcel, whose label holds a QR code and a Code 128 barcode:

```sh
curl -fsSL -o label.jpg https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg
```

Put this in `Program.cs`:

```csharp
using System.Text.Json;
using QRCodeAI.QRCodeBarcodeScanner;

var report = Scanner.Scan(File.ReadAllBytes("label.jpg"));

foreach (var detection in report.Detections)
{
    // Serialize: a stranger wrote this text, and it can hold terminal control sequences.
    Console.WriteLine($"{detection.Symbology} {JsonSerializer.Serialize(detection.Text)}");
}
```

`dotnet run` prints both values:

```text
qr_code "https://qrc-ai.com/76xMa"
code128 "STOCK-4827"
```

An image without a code is not an error: `report.Found` is `false`, nothing is thrown, and this program prints nothing.
`JsonSerializer` writes accents as escapes such as `\u00e9`; `detection.Text` holds the text as it is.

<!-- qrcode-ai-readme-actions:v2 -->

In this film short C# programs read nine codes in one photo of a shelf, add up scanned invoices and check tickets at a door, in 37 seconds: [watch it on YouTube](https://www.youtube.com/watch?v=lNQG8PjaLhM), with captions in 40 languages.

[![Film: four green bars form the sign # around the QR code of a label, beside the words See sharp](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/dotnet.jpg?v=79bc15e5b511)](https://www.youtube.com/watch?v=lNQG8PjaLhM)

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20C%23%2C%20and%20which%20platforms%20does%20the%20NuGet%20package%20support%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20.NET%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20C%23.%20Give%20the%20scanner%20the%20bytes%20of%20a%20file%20and%20get%20the%20text%20and%20the%20format%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20decoder%20is%20a%20native%20library%20inside%20the%20package.%20It%20runs%20in%20your%20process%2C%20with%20no%20command%20to%20install%20and%20no%20network%20call.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fwww.nuget.org%2Fpackages%2FQRCodeAI.QRCodeBarcodeScanner%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fbindings%2Fdotnet%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fdotnet%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fdotnet%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20C%23%2C%20and%20which%20platforms%20does%20the%20NuGet%20package%20support%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20.NET%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20C%23.%20Give%20the%20scanner%20the%20bytes%20of%20a%20file%20and%20get%20the%20text%20and%20the%20format%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20decoder%20is%20a%20native%20library%20inside%20the%20package.%20It%20runs%20in%20your%20process%2C%20with%20no%20command%20to%20install%20and%20no%20network%20call.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fwww.nuget.org%2Fpackages%2FQRCodeAI.QRCodeBarcodeScanner%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fbindings%2Fdotnet%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fdotnet%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fdotnet%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20C%23%2C%20and%20which%20platforms%20does%20the%20NuGet%20package%20support%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20.NET%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20C%23.%20Give%20the%20scanner%20the%20bytes%20of%20a%20file%20and%20get%20the%20text%20and%20the%20format%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20decoder%20is%20a%20native%20library%20inside%20the%20package.%20It%20runs%20in%20your%20process%2C%20with%20no%20command%20to%20install%20and%20no%20network%20call.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fwww.nuget.org%2Fpackages%2FQRCodeAI.QRCodeBarcodeScanner%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fbindings%2Fdotnet%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fdotnet%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fdotnet%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20C%23%2C%20and%20which%20platforms%20does%20the%20NuGet%20package%20support%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20.NET%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20C%23.%20Give%20the%20scanner%20the%20bytes%20of%20a%20file%20and%20get%20the%20text%20and%20the%20format%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20decoder%20is%20a%20native%20library%20inside%20the%20package.%20It%20runs%20in%20your%20process%2C%20with%20no%20command%20to%20install%20and%20no%20network%20call.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fwww.nuget.org%2Fpackages%2FQRCodeAI.QRCodeBarcodeScanner%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fbindings%2Fdotnet%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fdotnet%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fdotnet%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

**Copy the plain-text prompt**

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I read QR codes and barcodes from an image in C#, and which platforms does the NuGet package support? This is about QR Code & Barcode Scanner for .NET, open source and published by QR Code AI. Provided README context (verify against the sources): Read QR codes and barcodes from an image in C#. Give the scanner the bytes of a file and get the text and the format of each code: QR Code, Data Matrix, PDF417, EAN-13, UPC-A, Code 128 and more. The decoder is a native library inside the package. It runs in your process, with no command to install and no network call. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/bindings/dotnet/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/sdk/dotnet https://qrcode-ai.com/en-US/barcode-scanner/sdk/dotnet https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

<!-- /qrcode-ai-readme-actions:v2 -->

## Read five codes in one picture

[![A market table seen from above and the five codes the scanner read in it: a QR code on a pesto tag, a Data Matrix on a basil card, an Aztec code and a Code 128 on a receipt, and an EAN-13 on a lime sticker](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-light.jpg?v=49a6a7bb0f1f)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/README.md)

One call reads the QR codes and barcodes of a picture, whatever their formats. Download the picture under the name
the program reads, and run it again:

```sh
curl -fsSL -o label.jpg https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg
dotnet run
```

```text
qr_code "https://qrcode-ai.com"
data_matrix "CRATE-07"
aztec "PAID 14.50"
ean13 "2400612002405"
code128 "48120612"
```

## When the picture holds no code

![A flat white and a croissant on a sunny cafe table, with no code in the picture](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/objects/coffee-without-code.jpg?v=3f8d2d4cf293)

This picture has nothing to read, and nothing is thrown. `Complete` tells a finished search from one that the time limit cut:

```csharp
var answer = report switch
{
    { Found: true } => "at least one code",
    { Complete: true } => "no code in this image",
    _ => "the time limit stopped the search: scan again with BudgetMs = 0",
};
```

## Frameworks and systems

The package targets .NET 8 and is tested on .NET 8 and .NET 10.

| System | Processor | Needs |
| --- | --- | --- |
| Windows | x64 | Nothing more |
| Linux | x64, arm64 | glibc 2.28 or later. Alpine and other musl systems are not covered. |
| macOS | Intel | macOS 10.15 or later |
| macOS | Apple silicon | macOS 11 or later |

## Scan uploads, pixels and one format only

`Scanner.Scan` takes the bytes of a PNG, JPEG, WebP or GIF file. `Scanner.ScanFrame` takes raw
pixels, four bytes per pixel in red, green, blue, alpha order, with the width and the height. Both
run on the calling thread and are safe to call from several threads.

Options are one record. Every value left out keeps the default of the engine:

```csharp
var report = Scanner.Scan(image, new ScanOptions
{
    Profile = ScanProfile.Fast,
    Formats = ["qr_code", "ean13"],
    BudgetMs = 0,
});
```

| Option | Meaning |
| --- | --- |
| `Profile` | `Full` reads the codes and judges how well a QR code scans; it is the default of `Scan`. `Fast` judges less. `Frame` only reads; it is the default of `ScanFrame`. |
| `Formats` | The formats to look for, by the names a report uses, such as `qr_code` and `ean13`. Left out, every format is read. |
| `BudgetMs` | The time limit in milliseconds. `0` removes it, so the result does not depend on how busy the machine is. |
| `MaxDimension`, `MaxPixels` | The largest image accepted. A larger one is refused before it is decoded: set both for files that people upload. |
| `Retail` | `mode1`, `mode2` or `mode3` groups GS1 codes by product number, the way a checkout scanner sends them. |
| `ScoreSkipAxes`, `ScoreSkipChecks`, `ScorePreset` | Which QR quality tests are left out. A preset and skipped axes cannot be given together. |
| `AlphaBackground`, `AlphaPalette` | What a transparent image is laid over, and the backgrounds a transparent code must scan over. |

The [option reference](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/spec/02-profiles.md) gives the values each one takes.

## Read the report

[![A QR code and Code 128 decoded from the same image, each outlined where the engine measured it](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-light.png?v=8f49f18f6114)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#examples)

This is a recorded scan of a parcel that holds the same two codes: each one comes back with its
format and the place where the engine measured it.

| Member | Meaning |
| --- | --- |
| `Found` | At least one code was read. |
| `Detections` | One entry for each distinct content: `Symbology`, `Text` and `Raw`, the exact bytes. |
| `Score` | How well a QR code will scan, from 0 to 100. `null` means it was not measured, never zero. |
| `Complete` | `false` when the time limit cut the scan. A code can then be missing: scan again with a larger `BudgetMs`, or with `0`. |
| `Json` | The whole report as the engine wrote it, with positions, quality hints and the trace. |
| `EngineVersion` | The engine that wrote the report. |

The [report format](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/spec/01-report.md) describes every field of `Json`. The score is
a software measurement for QR codes; it does not replace a hardware barcode verifier. A code can hold
any text, so check a link before your application follows it.

## When something fails

Every refusal is a `ScanException`, whose message says what is wrong.

| `Case` | When | `Code` |
| --- | --- | --- |
| `ScanFailed` | The engine refused the image or a limit: bytes that are not an image, an image above a limit, a frame whose size does not match its pixels, a limit of zero. | The engine's code, such as `QRS-001` for bytes that are not an image. |
| `UnknownAlphaBackground`, `UnknownPaletteColor`, `UnknownScorePreset`, `UnknownStressAxis`, `UnknownScoreCheck`, `PaletteTooLarge`, `ScorePresetConflict` | An option holds a value the engine does not know, or two options that cannot go together. | `null` |
| `EngineFault` | A fault inside the engine itself, not a refusal of your input. | `null` |

The [error list](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/docs/api/errors.mdx) explains each code.

## Questions

**How do I scan a bitmap from SkiaSharp in C#?** After `dotnet add package SkiaSharp`, copy it to RGBA and pass its pixels, without saving a file. On Linux, add
`SkiaSharp.NativeAssets.Linux.NoDependencies` too:

```csharp
using QRCodeAI.QRCodeBarcodeScanner;
using SkiaSharp;

using var photo = SKBitmap.Decode("label.jpg");
using var pixels = photo.Copy(SKColorType.Rgba8888);
var report = Scanner.ScanFrame(pixels.Bytes, (uint)pixels.Width, (uint)pixels.Height,
    new ScanOptions { Profile = ScanProfile.Full });
```

**How do I scan an uploaded file in ASP.NET Core?** Copy the `IFormFile` to a `MemoryStream` and scan `stream.ToArray()`. Set `MaxDimension`
and `BudgetMs`, because a stranger chose the picture.

**Can it read a PDF?** Not directly. Turn each page into an image with the PDF library of your application, then scan the image.

**Should I use ZXing.Net instead?** [`ZXing.Net`](https://www.nuget.org/packages/ZXing.Net) is managed code for old and new .NET versions, and it
writes codes too. Choose it for .NET Framework or for a system that is not in the table above. This package needs .NET 8, brings its
own native engine, and adds a score that says how well a QR code will scan.

**Does it work in .NET MAUI, Blazor or .NET Framework?** It is built for .NET 8 or later on Windows, Linux and macOS. For a page in the
browser, use the [browser package](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm). For a phone, there are
packages for [Flutter](https://pub.dev/packages/qr_barcode_scanner), [Android](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/bindings/kotlin) and
[Swift](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift).

**Can it create a QR code?** No, it only reads. Create one with the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator), then scan
the file to check it.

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

## Test your service with codes you made

For a unit test, generate codes whose value you know: a stock number with the
[Code 128 generator](https://qrcode-ai.com/en-US/barcode-generator/code-128), a product with the
[barcode generator](https://qrcode-ai.com/en-US/barcode-generator), a web address with the
[link QR code generator](https://qrcode-ai.com/en-US/qr-code-generator/link), or a Wi-Fi network and a contact with the
[QR code generator](https://qrcode-ai.com/en-US/qr-code-generator). Save the image with the test and assert the text.

When a user sends you a photo that does not scan, open it in the online
[QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner), or point the
[QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) at
the printed code, to know whether the picture or the code is at fault. The .NET guides for
[QR codes](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/dotnet) and for [barcodes](https://qrcode-ai.com/en-US/barcode-scanner/sdk/dotnet) cover the
options and the error handling.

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
[Ruby](https://rubygems.org/gems/qrcode-barcode-scanner) and [Deno](https://jsr.io/@qrcode-ai-com/qrcode-barcode-scanner).

Language and platform names and logos belong to their owners. They identify a runtime or a destination
and imply no endorsement.

## Documentation and license

[Changelog](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/CHANGELOG.md) · [Security](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/SECURITY.md) ·
[Report a bug](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues)

The package is `MIT AND Apache-2.0 AND ISC`. Our source is under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE);
the reader code derived from rxing and the GS1 Barcode Syntax Dictionary are under Apache-2.0, and
the QR code search derived from quirc is under ISC. The package carries `LICENSE`,
`LICENSE-APACHE-2.0`, the GS1 `NOTICE` and `THIRD-PARTY.md`, which holds the ISC text, at its root, and the
[licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) lists each part.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**. The license of each component is stated in its own license files.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
