# QR Code & Barcode Scanner for JavaScript and Deno

Read QR codes and barcodes from an image in JavaScript or TypeScript. One scan returns every code of the image, of any supported format, with its text, its exact bytes and its position. The engine is a WebAssembly module written in Rust. It runs in your process: no account, no API key, and the image is never uploaded.

![Five printed codes on a green market table: a barcode on a price card, a QR code on a pesto tag, a Data Matrix on a basil card, then a barcode and an Aztec code on a receipt](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg)

One scan of this picture returns its five codes:

| Code | Text |
|---|---|
| QR Code | `https://qrcode-ai.com` |
| Data Matrix | `CRATE-07` |
| Aztec | `PAID 14.50` |
| EAN-13 | `2400612002405` |
| Code 128 | `48120612` |

## Add the package

```sh
deno add jsr:@qrcode-ai-com/qrcode-barcode-scanner
```

It writes the name in `deno.json`, and the script below imports it by that name. For a web page built with npm, install [the same engine from npm](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm).

## Scan an image with Deno

Download the picture above:

```sh
curl -fL -o market.jpg https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg
```

Save this as `scan.js`:

```js
import { loadScanner } from '@qrcode-ai-com/qrcode-barcode-scanner/auto';

const scanner = await loadScanner();
const report = scanner.scan(await Deno.readFile(Deno.args[0]));
if (report.detections.length === 0) console.log('no code found');
for (const code of report.detections) console.log(code.symbology, code.content.text);
```

Run it:

```sh
deno run --allow-read --allow-net=jsr.io scan.js market.jpg
```

It prints the five codes:

```text
qr_code https://qrcode-ai.com
data_matrix CRATE-07
aztec PAID 14.50
ean13 2400612002405
code128 48120612
```

`--allow-net=jsr.io` lets the package load its own WebAssembly file from JSR. It makes no other request.

<!-- qrcode-ai-readme-actions:v2 -->

This film runs the same engine in a web page: its camera reads the QR codes of plants, the price of a tea, a pass and a small part, in 36 seconds: [watch it on YouTube](https://www.youtube.com/watch?v=pNo1yQArn6o), with captions in 40 languages.

[![Film: the orange eye of an owl, a camera view on the QR code of a plant label, and the words Your web page can see](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/web.jpg?v=b11c11a2ff28)](https://www.youtube.com/watch?v=pNo1yQArn6o)

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20Deno%20or%20in%20a%20web%20page%20with%20the%20JSR%20package%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20JavaScript%20and%20Deno%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20JavaScript%20or%20TypeScript.%20One%20scan%20returns%20every%20code%20of%20the%20image%2C%20of%20any%20supported%20format%2C%20with%20its%20text%2C%20its%20exact%20bytes%20and%20its%20position.%20The%20engine%20is%20a%20WebAssembly%20module%20written%20in%20Rust.%20It%20runs%20in%20your%20process%3A%20no%20account%2C%20no%20API%20key%2C%20and%20the%20image%20is%20never%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fjsr.io%2F%40qrcode-ai-com%2Fqrcode-barcode-scanner%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fjsr%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20Deno%20or%20in%20a%20web%20page%20with%20the%20JSR%20package%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20JavaScript%20and%20Deno%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20JavaScript%20or%20TypeScript.%20One%20scan%20returns%20every%20code%20of%20the%20image%2C%20of%20any%20supported%20format%2C%20with%20its%20text%2C%20its%20exact%20bytes%20and%20its%20position.%20The%20engine%20is%20a%20WebAssembly%20module%20written%20in%20Rust.%20It%20runs%20in%20your%20process%3A%20no%20account%2C%20no%20API%20key%2C%20and%20the%20image%20is%20never%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fjsr.io%2F%40qrcode-ai-com%2Fqrcode-barcode-scanner%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fjsr%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20Deno%20or%20in%20a%20web%20page%20with%20the%20JSR%20package%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20JavaScript%20and%20Deno%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20JavaScript%20or%20TypeScript.%20One%20scan%20returns%20every%20code%20of%20the%20image%2C%20of%20any%20supported%20format%2C%20with%20its%20text%2C%20its%20exact%20bytes%20and%20its%20position.%20The%20engine%20is%20a%20WebAssembly%20module%20written%20in%20Rust.%20It%20runs%20in%20your%20process%3A%20no%20account%2C%20no%20API%20key%2C%20and%20the%20image%20is%20never%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fjsr.io%2F%40qrcode-ai-com%2Fqrcode-barcode-scanner%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fjsr%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20Deno%20or%20in%20a%20web%20page%20with%20the%20JSR%20package%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20JavaScript%20and%20Deno%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20JavaScript%20or%20TypeScript.%20One%20scan%20returns%20every%20code%20of%20the%20image%2C%20of%20any%20supported%20format%2C%20with%20its%20text%2C%20its%20exact%20bytes%20and%20its%20position.%20The%20engine%20is%20a%20WebAssembly%20module%20written%20in%20Rust.%20It%20runs%20in%20your%20process%3A%20no%20account%2C%20no%20API%20key%2C%20and%20the%20image%20is%20never%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fjsr.io%2F%40qrcode-ai-com%2Fqrcode-barcode-scanner%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fjsr%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I read QR codes and barcodes from an image in Deno or in a web page with the JSR package? This is about QR Code & Barcode Scanner for JavaScript and Deno, open source and published by QR Code AI. Provided README context (verify against the sources): Read QR codes and barcodes from an image in JavaScript or TypeScript. One scan returns every code of the image, of any supported format, with its text, its exact bytes and its position. The engine is a WebAssembly module written in Rust. It runs in your process: no account, no API key, and the image is never uploaded. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://jsr.io/@qrcode-ai-com/qrcode-barcode-scanner https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/jsr/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/sdk https://qrcode-ai.com/en-US/barcode-scanner/sdk https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## No code, or not an image

An image without a code is not an error: `report.detections` is an empty array, and the script above prints `no code found`.

![A cup of coffee and a croissant on a table, with no code in the picture](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/objects/coffee-without-code.jpg)

A file that is not a PNG, JPEG, WebP or GIF image makes `scan` throw an `Error` with a code in its message:

```text
unsupported or corrupt image: The image format could not be determined [QRS-001]
```

## Questions

**Can a script use it without `deno add`?** Yes, by its full name: `import { loadScanner } from 'jsr:@qrcode-ai-com/qrcode-barcode-scanner@0/auto'`.
`@0` is the newest version that Deno accepts. Deno waits 24 hours before it takes a new release, so on the day of a release
this line and `deno add` give the one before it.

**Why does it miss a code in a photo?** The code is often too small, blurred or cut. Send the original file rather than a preview, and keep the white margin around the code.

**Can it scan with a camera?** Yes, in a web page: `/camera` opens the camera and scans one frame at a time. It needs HTTPS and the visitor's consent.

**Does it work in Node.js?** Use the [native npm package](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner), which is made and tested for it. This package is tested in Deno.

## Read fewer formats, or faster

`scan` takes named options. This call looks only for QR codes and EAN-13 barcodes and stops after two seconds:

```js
const report = scanner.scan(bytes, { formats: ['qr_code', 'ean13'], budgetMs: 2000 });
```

`isFinal(report)`, exported by the same module, is `false` when the time limit cut the scan, so a code may be missing. The `fast` and `frame` profiles do less work than the default `full` profile, which also scores how well a QR code scans.

## Formats

- QR: QR Code, Micro QR, rectangular Micro QR (rMQR)
- Matrix and stacked: Data Matrix, Aztec, PDF417, MaxiCode
- Retail: EAN-13, EAN-8, UPC-A, UPC-E
- Other linear: Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen

## Modules

| Import | What it does |
|---|---|
| `/auto` | loads the WebAssembly file once and returns the scanner |
| `/scan` | the named options, for a module you load yourself |
| `/camera`, `/camera-overlay` | a live camera scanner for a web page |
| `/destination` | checks the web address in a scanned code; it requests nothing by itself |
| the root | the WebAssembly functions `scan_image` and `scan_frame` |

The WebAssembly file is the same, byte for byte, as in the npm package `@qrcode-ai-com/qrcode-barcode-scanner-wasm`.

## Guides

The [QR code scanner JavaScript guide](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/javascript) and the [barcode scanner JavaScript guide](https://qrcode-ai.com/en-US/barcode-scanner/sdk/javascript) explain every option and every field of the report. To compare a result, open the same image in the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner), or make a test code with the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator). On a phone, the free [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) and [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) read the same printed codes without a line of code. The [changelog](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/CHANGELOG.md) lists each version. Questions and bugs go to [GitHub](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues).

## License

`MIT AND Apache-2.0 AND ISC`: MIT for the project's own code, Apache-2.0 for the GS1 tables and the rxing reader code it retains, ISC for its QR code search, derived from quirc. JSR can name one license only, so its page shows Apache-2.0. The package holds the MIT and Apache-2.0 texts, the GS1 `NOTICE` and the third-party notices with the ISC text: keep them with any copy.

Open source from [QR Code AI](https://qrcode-ai.com/en-US).
