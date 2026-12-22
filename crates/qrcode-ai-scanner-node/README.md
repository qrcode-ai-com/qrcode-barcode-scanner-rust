<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-node-dark.gif?v=5ccb9970e48c">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-node-light.gif?v=3cddfebb8fa2" alt="QR Code &amp; Barcode Scanner for Node.js: the Node.js logo, the quick start in JavaScript, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner for Node.js

Read QR codes and barcodes from an image in Node.js. Pass a `Buffer` and get the text, the format and the position of each code: QR Code, Data Matrix, PDF417, EAN-13, UPC-A, Code 128 and more. The decoder is native Rust, runs off the event loop and sends no image anywhere.

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

## Scan an image

Download a test label that holds a QR code and a Code 128 barcode:

```sh
curl -fsSL -o label.png \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/v0.14.1/fixtures/symbology/mixed-code128-qr.png
```

Save this as `scan.mjs`:

```js
import { readFile } from 'node:fs/promises';
import { scan } from '@qrcode-ai-com/qrcode-barcode-scanner';

const report = await scan(await readFile('label.png'));

for (const { symbology, content } of report.detections) {
  console.log(symbology, content.text);
}
```

`node scan.mjs` prints both values:

```text
qr_code https://qrc-ai.com/76xMa
code128 STOCK-4827
```

An image without a code resolves with an empty `detections` array. A file that is not an image
rejects with a `QRS` error code. TypeScript types are included, and CommonJS `require` works too.

<!-- qrcode-ai-readme-actions:v2 -->

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20read%20QR%20codes%20and%20barcodes%20from%20an%20uploaded%20image%20in%20Node.js%20without%20blocking%20the%20event%20loop%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Node.js%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20Node.js.%20Pass%20a%20Buffer%20and%20get%20the%20text%2C%20the%20format%20and%20the%20position%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20decoder%20is%20native%20Rust%2C%20runs%20off%20the%20event%20loop%20and%20sends%20no%20image%20anywhere.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fnode.mdx%20https%3A%2F%2Fwww.npmjs.com%2Fpackage%2F%40qrcode-ai-com%2Fqrcode-barcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fnodejs%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fnodejs%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20read%20QR%20codes%20and%20barcodes%20from%20an%20uploaded%20image%20in%20Node.js%20without%20blocking%20the%20event%20loop%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Node.js%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20Node.js.%20Pass%20a%20Buffer%20and%20get%20the%20text%2C%20the%20format%20and%20the%20position%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20decoder%20is%20native%20Rust%2C%20runs%20off%20the%20event%20loop%20and%20sends%20no%20image%20anywhere.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fnode.mdx%20https%3A%2F%2Fwww.npmjs.com%2Fpackage%2F%40qrcode-ai-com%2Fqrcode-barcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fnodejs%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fnodejs%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20read%20QR%20codes%20and%20barcodes%20from%20an%20uploaded%20image%20in%20Node.js%20without%20blocking%20the%20event%20loop%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Node.js%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20Node.js.%20Pass%20a%20Buffer%20and%20get%20the%20text%2C%20the%20format%20and%20the%20position%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20decoder%20is%20native%20Rust%2C%20runs%20off%20the%20event%20loop%20and%20sends%20no%20image%20anywhere.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fnode.mdx%20https%3A%2F%2Fwww.npmjs.com%2Fpackage%2F%40qrcode-ai-com%2Fqrcode-barcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fnodejs%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fnodejs%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20read%20QR%20codes%20and%20barcodes%20from%20an%20uploaded%20image%20in%20Node.js%20without%20blocking%20the%20event%20loop%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Node.js%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20Node.js.%20Pass%20a%20Buffer%20and%20get%20the%20text%2C%20the%20format%20and%20the%20position%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20decoder%20is%20native%20Rust%2C%20runs%20off%20the%20event%20loop%20and%20sends%20no%20image%20anywhere.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fnode.mdx%20https%3A%2F%2Fwww.npmjs.com%2Fpackage%2F%40qrcode-ai-com%2Fqrcode-barcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fnodejs%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fnodejs%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I read QR codes and barcodes from an uploaded image in Node.js without blocking the event loop? This is about QR Code & Barcode Scanner for Node.js, open source and published by QR Code AI. Provided README context (verify against the sources): Read QR codes and barcodes from an image in Node.js. Pass a Buffer and get the text, the format and the position of each code: QR Code, Data Matrix, PDF417, EAN-13, UPC-A, Code 128 and more. The decoder is native Rust, runs off the event loop and sends no image anywhere. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/api/node.mdx https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/sdk/nodejs https://qrcode-ai.com/en-US/barcode-scanner/sdk/nodejs https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Scan an upload on a server

Lower the limits for files you do not control, and name the formats you expect:

```js
const report = await scan(upload, {
  profile: 'fast',
  formats: ['qr_code', 'ean13', 'code128'],
  maxDimension: 4096,
  maxPixels: 16_000_000,
  budgetMs: 1500,
});
```

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#get-started">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/journey-packages-dark.gif?v=50f76ea0d290">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/journey-packages-light.gif?v=4ec5c6f31076" alt="Scan inside your application, in Rust, Node.js, browser WASM or Python, in three steps: install and initialize, pass an image or a camera frame, read the result." width="100%">
    </picture>
  </a>
</p>

| Function | What it does |
|---|---|
| `scan(image, options)` | Scans on a worker thread and returns a promise. It takes a `Buffer` or a `Uint8Array`. |
| `scanSync(image, options)` | Scans on the calling thread. Keep it for scripts. |
| `capabilities()` | Lists the formats and readers built into the addon. |

It reads PNG, JPEG, WebP and GIF files. For a live camera in a web page, use the
[browser package](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm).

<details>
<summary>All scan options, cancellation and exact payloads</summary>

- `profile`: `full`, `fast` or `frame`. The default is `full`.
- `budgetMs`: unset keeps the profile default, respectively 4000, 800 or 80 ms.
  `0` removes the scan budget. The clock starts once the image is decoded;
  a budget cut sets `trace.budget_exhausted === true`. An empty result after
  that cut is not a completed search, and a null score is not zero.
- `maxDimension` and `maxPixels`: cap input dimensions before decoding pixel
  work. Defaults are 10000 px per side and 64 million pixels. Invalid values
  reject with `[QRS-006]` before reading the image.
- `formats`: the symbologies to look for, by the names a report uses, such as
  `["qr_code", "ean13"]`. No reader of another symbology runs, and
  `report.trace.formats` says what was looked for. Unset or empty reads every
  symbology; an unknown name rejects with `[QRS-006]`.
- `retail`: the GS1 retail transmit mode, `off`, `mode1`, `mode2` or `mode3`.
  `mode1` adds `report.retail` with each item's GTIN, `mode2` with its
  richest GS1 data, `mode3` with every symbol under the item's label
  identification, one pack per GTIN with the detections it groups. Unset or `off` adds
  no `retail` key; an unknown mode rejects with `[QRS-006]`.
- `signal`: an `AbortSignal` already aborted at the call, or aborted while the
  task is queued, rejects with an `AbortError` DOMException. A running scan is
  not interrupted; it settles with its report or its own `[QRS-xxx]` fault.
  One signal can serve several scans. `scanSync()` takes the same scan options
  except `signal`.

The shipped TypeScript declarations describe the remaining scoring and
transparency options. Keep `content.raw` when exact payload bytes matter:
QR-family raw bytes are the original payload; other symbologies carry the
reader's reading. `content.charset === "unknown"` is the only lossy text
reading. Content identity uses symbology, raw bytes, FNC1 and compatible ECI
declarations, never display text alone.

</details>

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
format and the place where the engine measured it.

| Field | Meaning |
|---|---|
| `detections` | One entry for each distinct content. Two printed copies are one entry with two `occurrences`. |
| `score` | How well a QR code will scan, from 0 to 100. `null` means it was not measured, never zero. |
| `hints` | What would make the QR code easier to scan. |
| `trace.budget_exhausted` | `true` when the time budget stopped the search before its end. |

The score is a software measurement for QR codes; it does not replace a hardware barcode verifier.
The addon never opens a link that it decodes.

## What it reads

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-dark.gif?v=9228370937e1">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-light.gif?v=dab4d25f7960" alt="The code families the engine reads: QR codes, matrix and stacked codes such as Data Matrix, retail barcodes such as EAN-13, and other linear barcodes such as Code 128" width="100%">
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

## Platforms

Node.js 18 or later is required. npm installs the one prebuilt addon that fits the machine, so no
Rust compiler is needed:

| Operating system | Processor | Addon |
|---|---|---|
| macOS | Apple Silicon | `darwin-arm64` |
| macOS | Intel x64 | `darwin-x64` |
| Linux (glibc) | ARM64 | `linux-arm64-gnu` |
| Linux (glibc) | x64 | `linux-x64-gnu` |
| Linux (musl, such as Alpine) | x64 | `linux-x64-musl` |
| Windows | x64 | `win32-x64-msvc` |

The addon is an optional dependency. If it is missing, for example after
`npm install --omit=optional`, loading the package throws `Cannot find native binding` and its
`cause` names the package that npm should have installed. There is no ARM64 build for musl.

## Create codes to test with

A server that prints labels can check them with this package. Take a stock number, make its barcode
with the [Code 128 generator](https://qrcode-ai.com/en-US/barcode-generator/code-128) or pick EAN, UPC or Data Matrix in the
[barcode generator](https://qrcode-ai.com/en-US/barcode-generator), then scan the PNG and compare the strings. Do the same
for a campaign address with the [link QR code generator](https://qrcode-ai.com/en-US/qr-code-generator/link); the
[QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) also makes Wi-Fi, contact and file codes.

If an upload does not decode, look at it in the [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or in the
[barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner), which run in the browser and need no account. The
[QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) and the
[barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) do the same check on a printed copy with a phone.
The guides for [QR codes in Node.js](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/nodejs) and
[barcodes in Node.js](https://qrcode-ai.com/en-US/barcode-scanner/sdk/nodejs) explain worker threads and server limits.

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
installed `qrscan` command and hand you its report.

<sub>Language and platform names and logos belong to their owners. They identify a runtime or a destination and imply no endorsement.</sub>

## Documentation and license

[Node.js guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.14.1/docs/api/node.mdx) ·
[Report format](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.14.1/spec/01-report.md) ·
[TypeScript declarations](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.14.1/crates/qrcode-ai-scanner-node/index.d.ts) ·
[Changelog](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/CHANGELOG.md) ·
[Security](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.14.1/SECURITY.md) ·
[Report a bug](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues)

Releases up to 0.10.1 were published as `@supernovae-st/qrcode-ai-scanner`.

The package is `MIT AND Apache-2.0`. Our source is under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE);
the reader code derived from rxing and the GS1 Barcode Syntax Dictionary are under Apache-2.0. The
package carries both texts and the GS1 notice, and the
[licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) lists each part.

Maintained by **Thibaut Mélen & Nicolas Cella** for **QR Code AI**, a product of **SuperNovae Studio**. The license of each component is stated in its own license files.

<!-- qrscan-source-license:v1 -->

## Source license

Project-authored scanner code and documentation in this checkout are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute this source in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version. A pinned engine, adapter or bundle may therefore have different terms from this working source. Read its packaged license and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) before reuse. The source change does not replace an archive or publish a new version.

<!-- /qrscan-source-license:v1 -->
