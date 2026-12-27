<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-node-dark.gif?v=5a34775f0683">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-node-light.gif?v=485d52a0dbd3" alt="QR Code &amp; Barcode Scanner for Node.js: the Node.js logo, the quick start in JavaScript, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner for Node.js

Read QR codes and barcodes from an image in Node.js. Pass a `Buffer` and get the text, the format and the position of each code: QR Code, Data Matrix, PDF417, EAN-13, UPC-A, Code 128 and more. The decoder is native Rust, runs off the event loop and sends no image anywhere.

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

## Scan an image

Download a sample picture of a market table that shows five codes:

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg
```

Save this as `scan.mjs`:

```js
import { readFile } from 'node:fs/promises';
import { scan } from '@qrcode-ai-com/qrcode-barcode-scanner';

const report = await scan(await readFile('market.jpg'), { budgetMs: 0 });

for (const { symbology, content } of report.detections) {
  // %o quotes the text: a stranger wrote it, and it can hold terminal control sequences
  console.log('%s %o', symbology, content.text);
}
```

`node scan.mjs` prints the five values, each with its format:

```text
qr_code 'https://qrcode-ai.com'
data_matrix 'CRATE-07'
aztec 'PAID 14.50'
ean13 '2400612002405'
code128 '48120612'
```

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/README.md">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-dark.jpg?v=c7f0a8f02ed0">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-light.jpg?v=49a6a7bb0f1f" alt="A market table seen from above and the five codes the scanner read in it: a QR code on a pesto tag, a Data Matrix on a basil card, an Aztec code and a Code 128 on a receipt, and an EAN-13 on a lime sticker" width="100%">
    </picture>
  </a>
</p>

`budgetMs: 0` removes the time limit, so the same picture always gives the same codes. A picture without
a code prints nothing. Keep the text
as a string: a product number can start with a zero. TypeScript types are included, and CommonJS
`require` works too.

<!-- qrcode-ai-readme-actions:v2 -->

In this film a few lines of JavaScript read a photo on a server, a watched folder of seven photos and the posters of a test, in 38 seconds: [watch it on YouTube](https://www.youtube.com/watch?v=pcKuvj0HXIY), with captions in 40 languages.

[![Film: a ginger cat holds a round sushi belt with its paw, beside a large QR code and the word Node.js](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/node.jpg?v=30485c267d0c)](https://www.youtube.com/watch?v=pcKuvj0HXIY)

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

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

## When the picture holds no code

<p align="center">
  <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/objects/coffee-without-code.jpg?v=3f8d2d4cf293" alt="A flat white and a croissant on a sunny cafe table, with no code in the picture" width="440">
</p>

This picture has nothing to read. `scan` does not reject: `detections` is empty, and `trace` says
whether the search was finished.

```js
function message(report) {
  if (report.detections.length > 0) return report.detections[0].content.text;
  if (report.trace.budget_exhausted) return 'The time limit stopped the search. Try budgetMs: 0.';
  return 'No code in this picture.';
}
```

If you can see a code in the picture, the guide shows
[why a QR code or a barcode does not scan](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/fix-a-code/code-not-scanning),
cause by cause.

## Scan an upload on a server

Lower the limits for files you do not control. This is a whole [Express](https://www.npmjs.com/package/express) server. After
`npm install express`, save it as `server.mjs` and run `node server.mjs`:

```js
import express from 'express';
import { scan } from '@qrcode-ai-com/qrcode-barcode-scanner';

const app = express();

app.post('/scan', express.raw({ type: 'image/*', limit: '10mb' }), async (request, response) => {
  try {
    const report = await scan(request.body, {
      maxDimension: 4096,
      maxPixels: 16_000_000,
      budgetMs: 4000,
    });
    response.json(report.detections.map(({ symbology, content }) => [symbology, content.text]));
  } catch (error) {
    response.status(422).json({ error: error.message }); // not an image, or too large
  }
});

app.listen(3000);
```

In a second terminal, send it the picture:

```sh
curl --data-binary @market.jpg -H 'Content-Type: image/jpeg' http://localhost:3000/scan
```

The scan runs on a worker thread, so the server keeps answering meanwhile. When you know what to
expect, add `formats: ['qr_code', 'ean13']`: the other readers then do not run.

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#get-started">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/journey-packages-dark.gif?v=78cb89f592c3">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/journey-packages-light.gif?v=841f9f6b825c" alt="Scan inside your application, in Rust, Node.js, browser WASM or Python, in three steps: install and initialize, pass an image or a camera frame, read the result." width="100%">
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

One entry of `detections`, from the market picture and shortened:

```json
{
  "symbology": "ean13",
  "content": { "text": "2400612002405", "raw": "MjQwMDYxMjAwMjQwNQ==" },
  "payload": { "kind": "gs1", "gtin": "02400612002405" },
  "occurrences": [
    { "geometry": { "kind": "segment", "points": [{ "x": 326.5, "y": 221.5 }, { "x": 571, "y": 221.5 }] } }
  ]
}
```

`content.text` is what the code says, `content.raw` its exact bytes in base64, and `geometry` the place
where the engine measured it, in pixels of the picture. `payload` holds the parsed content: the product
number here, or the fields of a Wi-Fi code, a contact or a link.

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

## Platforms

Node.js 18 or later is required. npm installs the one prebuilt addon that fits the machine, so no
Rust compiler is needed. [Bun](https://bun.sh) loads it too:

| Operating system | Processor | Addon |
|---|---|---|
| macOS | Apple Silicon | `darwin-arm64` |
| macOS | Intel x64 | `darwin-x64` |
| Linux (glibc) | ARM64 | `linux-arm64-gnu` |
| Linux (glibc) | x64 | `linux-x64-gnu` |
| Linux (musl, such as Alpine) | x64 | `linux-x64-musl` |
| Windows | x64 | `win32-x64-msvc` |

The addon is an optional dependency, so do not install with `--omit=optional`. There is no ARM64
build for musl: on Alpine on ARM64, use the `/node` entry of the
[browser package](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm), which holds
the same decoder in WebAssembly.

## Common errors

A fault of the scanner ends its message with a code such as `[QRS-001]`. Read it from
`error.message`: `error.code` holds the general word `GenericFailure`.

| What you see | Why | What to do |
|---|---|---|
| `Failed to create reference from Buffer` | `scan` received a path | Pass the content: `scan(await readFile('photo.jpg'))` |
| `Failed to get Buffer pointer and length` | `scan` received an `ArrayBuffer` | Wrap it: `scan(new Uint8Array(await request.arrayBuffer()))` |
| `unsupported or corrupt image … [QRS-001]` | The file is a PDF, an AVIF or HEIC photo, or a web page saved as `.png` | [Convert it to PNG first](#questions) |
| ``unknown symbology `qrcode` … [QRS-006]`` | `formats` takes the names a report uses | Write `qr_code`. The message lists every name |
| `image … exceeds limit … [QRS-002]` | A side is longer than 10,000 pixels, or than your `maxDimension` | Make the image smaller, or raise the limit for files you trust |
| `Cannot find native binding` | The addon of your platform is not installed | Install again without `--omit=optional`. `error.cause` names the missing package |
| `non-ecmascript placeable asset` in a Next.js build | Next.js tried to bundle the addon | Add the package to [`serverExternalPackages`](#questions) |

## Questions

**How do I scan a QR code in a Next.js route?** Tell Next.js to leave the native package alone:

```js
// next.config.mjs
export default { serverExternalPackages: ['@qrcode-ai-com/qrcode-barcode-scanner'] };
```

In a project that has a `next.config.ts`, add the same `serverExternalPackages` line to the object of that file.

```js
// app/api/scan/route.js
import { scan } from '@qrcode-ai-com/qrcode-barcode-scanner';

export async function POST(request) {
  const image = new Uint8Array(await request.arrayBuffer());
  const report = await scan(image, { maxDimension: 4096, maxPixels: 16_000_000, budgetMs: 4000 });
  return Response.json(report.detections.map(({ symbology, content }) => [symbology, content.text]));
}
```

**How do I read a QR code from a PDF in Node.js?** Turn each page into an image, here with
[`pdf-to-img`](https://www.npmjs.com/package/pdf-to-img), after `npm install pdf-to-img`:

```js
import { pdf } from 'pdf-to-img';
import { scan } from '@qrcode-ai-com/qrcode-barcode-scanner';

for await (const page of await pdf('invoice.pdf', { scale: 3 })) {
  const { detections } = await scan(page);
  for (const { content } of detections) console.log('%o', content.text);
}
```

**And an AVIF or a TIFF file?** [`sharp`](https://www.npmjs.com/package/sharp) converts it in memory:
`await scan(await sharp('photo.avif').png().toBuffer())`.

**And a HEIC photo, as an iPhone takes them?** `sharp` from npm does not decode it. [`heic-convert`](https://www.npmjs.com/package/heic-convert)
does, after `npm install heic-convert`:

```js
import { readFile } from 'node:fs/promises';
import convert from 'heic-convert';
import { scan } from '@qrcode-ai-com/qrcode-barcode-scanner';

const jpeg = await convert({ buffer: await readFile('photo.heic'), format: 'JPEG', quality: 1 });
const report = await scan(Buffer.from(jpeg));
```

**How do I scan a folder of pictures?** Start the scans together. Node.js runs four at a time, and
the environment variable `UV_THREADPOOL_SIZE` changes that number:

```js
import { readdir, readFile } from 'node:fs/promises';
import { scan } from '@qrcode-ai-com/qrcode-barcode-scanner';

const names = (await readdir('photos')).filter((name) => /\.(png|jpe?g|webp|gif)$/i.test(name));
const reports = await Promise.all(
  names.map(async (name) => scan(await readFile(`photos/${name}`))),
);
```

**When is another package a better choice?** [`jsqr`](https://www.npmjs.com/package/jsqr) is plain JavaScript without
an addon; it reads QR codes only, and takes pixels rather than a file.
[`zxing-wasm`](https://www.npmjs.com/package/zxing-wasm) also writes barcodes.

**Can it create a QR code?** No, it only reads. Create one with the
[QR code generator](https://qrcode-ai.com/en-US/qr-code-generator), then check the picture with `scan`.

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
installed `qrscan` command and hand you its report. Packages also exist for
[.NET](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner),
[Ruby](https://rubygems.org/gems/qrcode-barcode-scanner),
[Flutter](https://pub.dev/packages/qr_barcode_scanner),
[Swift](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift),
[Android](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) and
[Deno](https://jsr.io/@qrcode-ai-com/qrcode-barcode-scanner).

<sub>Language and platform names and logos belong to their owners. They identify a runtime or a destination and imply no endorsement.</sub>

## Documentation and license

[Node.js guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/docs/api/node.mdx) ·
[Report format](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/spec/01-report.md) ·
[TypeScript declarations](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/crates/qrcode-ai-scanner-node/index.d.ts) ·
[Changelog](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/CHANGELOG.md) ·
[Security](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/SECURITY.md) ·
[Report a bug](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues)

Releases up to 0.10.1 were published as `@supernovae-st/qrcode-ai-scanner`.

The package is `MIT AND Apache-2.0 AND ISC`. Our source is under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE);
the reader code derived from rxing and the GS1 Barcode Syntax Dictionary are under Apache-2.0, and
the QR code search derived from quirc is under ISC. The package carries the three texts and the GS1
notice, and the
[licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) lists each part.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**. The license of each component is stated in its own license files.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
