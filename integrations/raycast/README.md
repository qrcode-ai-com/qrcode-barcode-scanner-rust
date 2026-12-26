<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-raycast-dark.gif?v=eff0ed4500ae">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-raycast-light.gif?v=b4c565d0ffcc" alt="QR Code &amp; Barcode Scanner for Raycast: the Raycast logo, the Scan Image for Codes command and its actions, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner · Raycast extension

Scan the QR codes and barcodes in an image on your Mac, from Raycast. Select the image in Finder, or copy the image file, and run **Scan Image for Codes**. Each code is one item of a list, and Enter copies its exact text. The scan runs on your Mac with `qrscan`, the scanner's command line, and the image is not sent anywhere.

<p align="center">
  <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg" alt="A leaf green market table seen from above with limes, basil, asparagus, a lettuce and a radish around five codes: a barcode on a lime sticker, a QR code on a pesto tag, a Data Matrix on a red basil card, and a second barcode and an Aztec code on a receipt" width="640">
</p>

This picture is the test image used below. It holds five codes of five formats, and one scan lists them all.

## Install

Install `qrscan` with Homebrew:

```sh
brew install qrcode-ai-com/tap/qrscan
```

The extension is not in the Raycast Store yet. Until it is, run it from this folder with Node.js 22 or later and Raycast open:

```sh
git clone https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust.git
cd qrcode-barcode-scanner-rust/integrations/raycast
npm ci
npm run dev
```

`npm run dev` adds the extension to Raycast in development mode, and it stays there after you stop the command. The extension finds `qrscan` in `/opt/homebrew/bin`, `/usr/local/bin` and `~/.cargo/bin`. If yours is elsewhere, set **qrscan Path** in the extension's preferences.

## Scan your first image

1. Save [the picture above](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg).
2. Select it in Finder, open Raycast and run **Scan Image for Codes**.
3. The list shows these five texts, character for character:

```text
https://qrcode-ai.com    QR Code
CRATE-07                 Data Matrix
PAID 14.50               Aztec
2400612002405            EAN-13
48120612                 Code 128
```

The [QR code guide for Raycast](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/raycast) and the [barcode guide for Raycast](https://qrcode-ai.com/en-US/barcode-scanner/integrations/raycast) show the same steps for each kind of code.

To check your own artwork or labels, make a code whose text you know. The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) covers Wi-Fi, contact cards and more, and the [link to QR code page](https://qrcode-ai.com/en-US/qr-code-generator/link) turns one address into a code. The [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) makes retail and stock labels, and its [Code 128 page](https://qrcode-ai.com/en-US/barcode-generator/code-128) takes letters and digits such as `STOCK-4827`. Save the picture, scan it from Finder and compare the text, leading zeros included.

<!-- qrcode-ai-readme-actions:v2 -->

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20scan%20the%20QR%20codes%20and%20barcodes%20of%20an%20image%20from%20Raycast%20on%20a%20Mac%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20Raycast%20extension%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Scan%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%20on%20your%20Mac%2C%20from%20Raycast.%20Select%20the%20image%20in%20Finder%2C%20or%20copy%20the%20image%20file%2C%20and%20run%20Scan%20Image%20for%20Codes.%20Each%20code%20is%20one%20item%20of%20a%20list%2C%20and%20Enter%20copies%20its%20exact%20text.%20The%20scan%20runs%20on%20your%20Mac%20with%20qrscan%2C%20the%20scanner%27s%20command%20line%2C%20and%20the%20image%20is%20not%20sent%20anywhere.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fraycast%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fraycast%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fraycast%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20scan%20the%20QR%20codes%20and%20barcodes%20of%20an%20image%20from%20Raycast%20on%20a%20Mac%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20Raycast%20extension%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Scan%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%20on%20your%20Mac%2C%20from%20Raycast.%20Select%20the%20image%20in%20Finder%2C%20or%20copy%20the%20image%20file%2C%20and%20run%20Scan%20Image%20for%20Codes.%20Each%20code%20is%20one%20item%20of%20a%20list%2C%20and%20Enter%20copies%20its%20exact%20text.%20The%20scan%20runs%20on%20your%20Mac%20with%20qrscan%2C%20the%20scanner%27s%20command%20line%2C%20and%20the%20image%20is%20not%20sent%20anywhere.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fraycast%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fraycast%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fraycast%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20scan%20the%20QR%20codes%20and%20barcodes%20of%20an%20image%20from%20Raycast%20on%20a%20Mac%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20Raycast%20extension%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Scan%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%20on%20your%20Mac%2C%20from%20Raycast.%20Select%20the%20image%20in%20Finder%2C%20or%20copy%20the%20image%20file%2C%20and%20run%20Scan%20Image%20for%20Codes.%20Each%20code%20is%20one%20item%20of%20a%20list%2C%20and%20Enter%20copies%20its%20exact%20text.%20The%20scan%20runs%20on%20your%20Mac%20with%20qrscan%2C%20the%20scanner%27s%20command%20line%2C%20and%20the%20image%20is%20not%20sent%20anywhere.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fraycast%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fraycast%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fraycast%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20scan%20the%20QR%20codes%20and%20barcodes%20of%20an%20image%20from%20Raycast%20on%20a%20Mac%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20Raycast%20extension%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Scan%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%20on%20your%20Mac%2C%20from%20Raycast.%20Select%20the%20image%20in%20Finder%2C%20or%20copy%20the%20image%20file%2C%20and%20run%20Scan%20Image%20for%20Codes.%20Each%20code%20is%20one%20item%20of%20a%20list%2C%20and%20Enter%20copies%20its%20exact%20text.%20The%20scan%20runs%20on%20your%20Mac%20with%20qrscan%2C%20the%20scanner%27s%20command%20line%2C%20and%20the%20image%20is%20not%20sent%20anywhere.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fraycast%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fraycast%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fraycast%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I scan the QR codes and barcodes of an image from Raycast on a Mac? This is about QR Code & Barcode Scanner · Raycast extension, open source and published by QR Code AI. Provided README context (verify against the sources): Scan the QR codes and barcodes in an image on your Mac, from Raycast. Select the image in Finder, or copy the image file, and run Scan Image for Codes. Each code is one item of a list, and Enter copies its exact text. The scan runs on your Mac with qrscan, the scanner's command line, and the image is not sent anywhere. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/raycast/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/integrations/raycast https://qrcode-ai.com/en-US/barcode-scanner/integrations/raycast https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Actions

The command takes the first PNG, JPEG, WebP or GIF image selected in Finder. When Finder is not in front, it takes the image file on the clipboard instead.

- **Copy Text**, the default: the exact text of the code.
- **Paste Text**: the same text, into the app in front.
- **Copy All Texts**: every text of the image, one per line.
- **Copy Scan Report**: the JSON report of `qrscan`, with the formats, the exact bytes, the positions and the quality score.

With the Full and Fast profiles, the first item also carries a score from 0 to 100 that says how well that code scans.

Text on several lines shows on one line in the list, with `↵` where a line ends; the copied text keeps its line breaks. Decoded text comes from an image anyone can make, so the extension only shows, copies and pastes it. It never opens a link it reads.

An image with no code gives **No QR code or barcode found**. A file that is not an image gives the reason `qrscan` reports. When `qrscan` is missing, the extension says where it looked and offers to copy the install command.

## Preferences

- **Scan Profile**: Full, the default, searches longest and reads the most damaged codes. Fast stops sooner. Frame only decodes and gives no score.
- **Time Limit**: each profile has its own limit, 4 seconds for Full, 0.8 for Fast and 0.08 for Frame. When a scan runs out of time, the list says so, because the result is then not final. **No Limit** lets every scan run to its end.
- **qrscan Path**: the `qrscan` program, chosen in a file dialog, when it is not in one of the usual places.

## What it reads

<!-- qrcode-ai-readme-media:v1 -->
<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-dark.gif?v=5ff78a54fe52">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-light.gif?v=e1461b6e7066" alt="The code families the engine reads: QR codes, matrix and stacked codes such as Data Matrix, retail barcodes such as EAN-13, and other linear barcodes such as Code 128" width="100%">
    </picture>
  </a>
</p>
<!-- /qrcode-ai-readme-media:v1 -->

It reads 20 formats. Codes of different formats in one image come back together.

- QR codes: QR Code, Micro QR, rectangular Micro QR (rMQR)
- Matrix and stacked codes: Data Matrix, Aztec, PDF417, MaxiCode
- Retail barcodes: EAN-13, EAN-8, UPC-A, UPC-E
- Other barcodes: Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen

`qrscan` reads PNG, JPEG, WebP and GIF files. It does not read HEIC, TIFF or BMP. The engine's [supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats) section states the known limits.

## How it works

<!-- qrcode-ai-readme-media:v1 -->
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/journey-packages-dark.gif?v=50f76ea0d290">
    <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/journey-packages-light.gif?v=4ec5c6f31076" alt="Scan inside your application, in Rust, Node.js, browser WASM or Python, in three steps: install and initialize, pass an image or a camera frame, read the result." width="100%">
  </picture>
</p>
<!-- /qrcode-ai-readme-media:v1 -->

The picture shows the three steps of a scan with this engine. In Raycast, you install `qrscan` once, you select an image, and the list is the result.

## Without Raycast

For a picture on another computer, the [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and the [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) read a camera or an image in the browser, with no account. For a printed label, the free [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) and [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) work offline on iPhone and Android.

<!-- qrcode-ai-readme-media:v1 -->
<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#get-started">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/runtimes-dark.png?v=57c63428574b">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/runtimes-light.png?v=6dbd5a8cf5ba" alt="One engine in the language you write: Rust on crates.io, Node.js and the browser on npm, Python on PyPI, Go, PHP, and the qrscan command line" width="100%">
    </picture>
  </a>
</p>
<!-- /qrcode-ai-readme-media:v1 -->

To scan a folder of images from a terminal, use `qrscan` directly. Every install route is in the [scanner repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust).

## Test a change

In this folder:

```sh
npm ci
npx ray build --environment dist --output dist
npx tsc --noEmit
npx eslint src
npx prettier --check src package.json
QRSCAN="$(command -v qrscan)" npm test
```

`ray build` also writes the types of the preferences, which `tsc` reads. `npm test` runs the command against stand-ins for Raycast's two packages. It checks how the extension finds `qrscan`, every way a scan can end, and the list shown for each. With `QRSCAN` set, it also scans the test image in the three profiles, an image with no code and a broken file, and the report must name the version that `qrscan --version` prints.

[STORE.md](STORE.md) is the page the Raycast Store will show, and [LISTING.md](LISTING.md) holds the listing and the steps of its submission.

## Licensing

The extension is MIT, in [LICENSE](LICENSE). It carries no engine code: it runs the `qrscan` you install as a separate program. `qrscan` 0.15.0, the version Homebrew installs, is licensed `MIT AND Apache-2.0 AND ISC`: MIT for the project's own source, Apache-2.0 for the GS1 Barcode Syntax Dictionary it holds, the tables and checks generated or rewritten from it, and its reader parts derived from rxing, ISC for its QR code search derived from quirc. That search also derives from rqrr, under MIT: the notices of both are in the engine's [THIRD-PARTY.md](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.15.0/crates/qrcode-ai-scanner/THIRD-PARTY.md). The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains each part. The icon is the QR Code AI logo.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**.

<!-- qrscan-source-license:v1 -->

## Source license

Project-authored scanner code and documentation in this checkout are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute this source in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version. A pinned engine, adapter or bundle may therefore have different terms from this working source. Read its packaged license and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) before reuse. The source change does not replace an archive or publish a new version.

<!-- /qrscan-source-license:v1 -->
