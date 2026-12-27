<p align="center">
  <a href="https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-node-dark.gif?v=5a34775f0683">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-node-light.gif?v=485d52a0dbd3" alt="QR Code &amp; Barcode Scanner for Node.js: the Node.js logo, the quick start in JavaScript, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner: prebuilt addon for Node.js

This package holds one prebuilt file: the native part of the QR code and barcode scanner for Node.js, for one operating system and processor. npm installs it for you. Install the main package and import that one:

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

## Scan an image

```js
import { readFile } from 'node:fs/promises';
import { scan } from '@qrcode-ai-com/qrcode-barcode-scanner';

const report = await scan(await readFile('market.jpg'), { budgetMs: 0 });

for (const { symbology, content } of report.detections) {
  // %o quotes the text: a stranger wrote it, and it can hold terminal control sequences
  console.log('%s %o', symbology, content.text);
}
```

With [this sample picture of a market table](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg),
it prints five codes in five formats:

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

<!-- qrcode-ai-readme-actions:v2 -->

In this film a few lines of JavaScript read a photo on a server, a watched folder of seven photos and the posters of a test, in 38 seconds: [watch it on YouTube](https://www.youtube.com/watch?v=pcKuvj0HXIY), with captions in 40 languages.

[![Film: a ginger cat holds a round sushi belt with its paw, beside a large QR code and the word Node.js](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/node.jpg?v=30485c267d0c)](https://www.youtube.com/watch?v=pcKuvj0HXIY)

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=Which%20npm%20package%20do%20I%20install%20to%20scan%20QR%20codes%20and%20barcodes%20in%20Node.js%2C%20and%20what%20is%20this%20platform%20package%20for%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%3A%20prebuilt%20addon%20for%20Node.js%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20package%20holds%20one%20prebuilt%20file%3A%20the%20native%20part%20of%20the%20QR%20code%20and%20barcode%20scanner%20for%20Node.js%2C%20for%20one%20operating%20system%20and%20processor.%20npm%20installs%20it%20for%20you.%20Install%20the%20main%20package%20and%20import%20that%20one.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fnode.mdx%20https%3A%2F%2Fwww.npmjs.com%2Fpackage%2F%40qrcode-ai-com%2Fqrcode-barcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fnodejs%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fnodejs%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=Which%20npm%20package%20do%20I%20install%20to%20scan%20QR%20codes%20and%20barcodes%20in%20Node.js%2C%20and%20what%20is%20this%20platform%20package%20for%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%3A%20prebuilt%20addon%20for%20Node.js%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20package%20holds%20one%20prebuilt%20file%3A%20the%20native%20part%20of%20the%20QR%20code%20and%20barcode%20scanner%20for%20Node.js%2C%20for%20one%20operating%20system%20and%20processor.%20npm%20installs%20it%20for%20you.%20Install%20the%20main%20package%20and%20import%20that%20one.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fnode.mdx%20https%3A%2F%2Fwww.npmjs.com%2Fpackage%2F%40qrcode-ai-com%2Fqrcode-barcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fnodejs%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fnodejs%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=Which%20npm%20package%20do%20I%20install%20to%20scan%20QR%20codes%20and%20barcodes%20in%20Node.js%2C%20and%20what%20is%20this%20platform%20package%20for%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%3A%20prebuilt%20addon%20for%20Node.js%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20package%20holds%20one%20prebuilt%20file%3A%20the%20native%20part%20of%20the%20QR%20code%20and%20barcode%20scanner%20for%20Node.js%2C%20for%20one%20operating%20system%20and%20processor.%20npm%20installs%20it%20for%20you.%20Install%20the%20main%20package%20and%20import%20that%20one.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fnode.mdx%20https%3A%2F%2Fwww.npmjs.com%2Fpackage%2F%40qrcode-ai-com%2Fqrcode-barcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fnodejs%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fnodejs%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=Which%20npm%20package%20do%20I%20install%20to%20scan%20QR%20codes%20and%20barcodes%20in%20Node.js%2C%20and%20what%20is%20this%20platform%20package%20for%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%3A%20prebuilt%20addon%20for%20Node.js%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20package%20holds%20one%20prebuilt%20file%3A%20the%20native%20part%20of%20the%20QR%20code%20and%20barcode%20scanner%20for%20Node.js%2C%20for%20one%20operating%20system%20and%20processor.%20npm%20installs%20it%20for%20you.%20Install%20the%20main%20package%20and%20import%20that%20one.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fnode.mdx%20https%3A%2F%2Fwww.npmjs.com%2Fpackage%2F%40qrcode-ai-com%2Fqrcode-barcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fnodejs%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fnodejs%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
Which npm package do I install to scan QR codes and barcodes in Node.js, and what is this platform package for? This is about QR Code & Barcode Scanner: prebuilt addon for Node.js, open source and published by QR Code AI. Provided README context (verify against the sources): This package holds one prebuilt file: the native part of the QR code and barcode scanner for Node.js, for one operating system and processor. npm installs it for you. Install the main package and import that one. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/api/node.mdx https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/sdk/nodejs https://qrcode-ai.com/en-US/barcode-scanner/sdk/nodejs https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Which addon goes where

| Operating system | Processor | Package suffix |
|---|---|---|
| macOS | Apple Silicon | `darwin-arm64` |
| macOS | Intel x64 | `darwin-x64` |
| Linux (glibc) | ARM64 | `linux-arm64-gnu` |
| Linux (glibc) | x64 | `linux-x64-gnu` |
| Linux (musl, such as Alpine) | x64 | `linux-x64-musl` |
| Windows | x64 | `win32-x64-msvc` |

Keep npm's optional dependencies on: with `--omit=optional` this file is not installed, and the main
package then fails to load with `Cannot find native binding`. The same message appears when a
`node_modules` folder is copied from another system, for example from a Mac into a Linux container:
run `npm ci` there instead. Installing the addon of another platform by hand does not add support
for it.

For a system that is not in this table, such as Alpine on ARM64, the `/node` entry of the
[browser package](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm) holds the same decoder in
WebAssembly.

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

The codes of one image come back in one report, each with its text, its format and its position.

## Where to go next

The [main package](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) documents
every option. The guides [read QR codes in Node.js](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/nodejs) and
[read barcodes in Node.js](https://qrcode-ai.com/en-US/barcode-scanner/sdk/nodejs) start from an empty project.

To get an image with a value you know, encode a web address with the
[link QR code generator](https://qrcode-ai.com/en-US/qr-code-generator/link) or a part number with the
[Code 128 generator](https://qrcode-ai.com/en-US/barcode-generator/code-128). The
[QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) hold the
other types.

To compare with another reader, open the file in the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or
[barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner), or point a phone at the screen with the
[QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app).

## License

The addon is `MIT AND Apache-2.0 AND ISC`: our source is under the MIT License, the reader code
derived from rxing and the GS1 Barcode Syntax Dictionary are under Apache-2.0, and the QR code search
derived from quirc is under ISC. The
[licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) lists each part, and the
[source](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust) is public.

Questions and bugs go to [GitHub](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues).

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**. The license of each component is stated in its own license files.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
