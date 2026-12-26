<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-browser-dark.gif?v=839960ad32d4">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-browser-light.gif?v=a189da0eb57d" alt="QR Code &amp; Barcode Scanner for the browser: the JavaScript and TypeScript logo, the quick start in the page, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner · WebAssembly engine inlined in one JavaScript file

A build step that turns the published browser package `@qrcode-ai-com/qrcode-barcode-scanner-wasm` 0.15.0 into one JavaScript module that carries the WebAssembly engine as base64. Hosts that accept a single script and nothing beside it, such as a Canva app bundle, a Photoshop UXP panel or a classic worker, can then read QR codes and barcodes with the same open-source engine, locally, with no network request and no second file to serve.

This folder is shared build code for the integrations of this repository. It is not published as a package. It reads the engine from the consuming integration's own `node_modules`, checks it against that integration's pins, and writes the module or hands it to the bundler.

The same engine runs on the web as the [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and the [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) of QR Code AI. The [QR code scanner JavaScript guide](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/javascript) and the [barcode scanner JavaScript guide](https://qrcode-ai.com/en-US/barcode-scanner/sdk/javascript) describe the browser package this step starts from. If a page is unavailable, this README and the [browser package README](../../crates/qrcode-ai-scanner-wasm/README.md) remain the reference.

To make a test image with a known value, use the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator), keep the text you encoded, and compare it with the decoded text character for character.

If your users only need to scan with a phone, you may not have to build a page: the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) and the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) are free on iPhone and Android.

## Why one file

The browser package ships its engine as `qrcode-barcode-scanner_bg.wasm` beside its glue, and the glue's default initializer finds it with `new URL('qrcode-barcode-scanner_bg.wasm', import.meta.url)`. That works on a web page. It does not work where the host takes one script:

- **Canva** requires one `app.js` of at most 5 MB with no code splitting, and its content security policy has `worker-src 'none'`.
- **Photoshop UXP** has no local server to fetch a `.wasm` from; Adobe's own WebAssembly sample inlines the module in the bundle.
- **A classic script or an IIFE bundle** has no `import.meta`: esbuild turns it into an empty object, so the default initializer throws `Invalid URL`.
- **webpack 5** reads that line as an asset and emits the module as a second file next to the bundle.

The tests in this folder reproduce the last two with control builds of the package as published.

## What the generated module is

- The package's JavaScript glue, unchanged except for one line: the default input of `__wbg_init` becomes the inlined bytes. The file holds no `import.meta` and no file name of the module.
- The 2,558,935-byte module as 3,411,916 characters of base64, decoded with `Uint8Array.fromBase64` or `atob` when the host has one, and with a small table decoder otherwise.
- Two helpers: `initInline()` compiles asynchronously, which a browser allows on a main thread, and `initInlineSync()` compiles synchronously, for a worker or a host that allows it. The default export, `initSync`, `scan_image`, `scan_frame`, `capabilities` and `version` keep their meaning.
- `INLINE_MODULE`, the package, version, license, module SHA-256 and source revision it holds.
- A `/*! ... */` license banner first, which minifiers keep. It names the engine's license, `MIT AND Apache-2.0 AND ISC`, the Apache-2.0 material it covers (the GS1 Barcode Syntax Dictionary material and the rxing-derived code) and the corresponding source revision.

The same inputs give the same file: 3,438,260 bytes for engine 0.15.0.

## Use it from an integration

The consuming folder pins the package exactly and states the module's SHA-256:

```json
{
  "dependencies": { "@qrcode-ai-com/qrcode-barcode-scanner-wasm": "0.15.0" },
  "config": { "wasmSha256": "6f25b0df95f64f842737af38de55e2db6057e6bada4d9eea2695c200cb30d33d" }
}
```

After `npm ci` in that folder, either write the module to a file and import it:

```sh
node ../wasm-inline/inline.mjs --root . --out build/engine.inline.js --receipt build/inline-receipt.json
```

or let esbuild serve it in place of the package, so the source keeps importing the package by name:

```js
import * as esbuild from 'esbuild';
import { esbuildPlugin } from '../wasm-inline/inline.mjs';

await esbuild.build({
  entryPoints: ['src/index.js'], bundle: true, format: 'iife', outfile: 'dist/app.js',
  plugins: [esbuildPlugin('.', (receipt) => console.log(receipt.wasm_sha256))],
});
```

```js
import { initInline, scan_image } from '@qrcode-ai-com/qrcode-barcode-scanner-wasm';

await initInline();
const report = scan_image(pngBytes, 'frame');
```

With webpack, alias the package name to the written file. A subpath such as `@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto` is refused by the esbuild plugin, because it would load files beside the script.

<!-- qrcode-ai-readme-actions:v2 -->

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=When%20do%20I%20need%20the%20scanner%20engine%20in%20one%20JavaScript%20file%2C%20and%20how%20do%20I%20build%20it%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20WebAssembly%20engine%20inlined%20in%20one%20JavaScript%20file%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20A%20build%20step%20that%20turns%20the%20published%20browser%20package%20%40qrcode-ai-com%2Fqrcode-barcode-scanner-wasm%200.15.0%20into%20one%20JavaScript%20module%20that%20carries%20the%20WebAssembly%20engine%20as%20base64.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fwasm-inline%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fjavascript%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fjavascript%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=When%20do%20I%20need%20the%20scanner%20engine%20in%20one%20JavaScript%20file%2C%20and%20how%20do%20I%20build%20it%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20WebAssembly%20engine%20inlined%20in%20one%20JavaScript%20file%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20A%20build%20step%20that%20turns%20the%20published%20browser%20package%20%40qrcode-ai-com%2Fqrcode-barcode-scanner-wasm%200.15.0%20into%20one%20JavaScript%20module%20that%20carries%20the%20WebAssembly%20engine%20as%20base64.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fwasm-inline%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fjavascript%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fjavascript%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=When%20do%20I%20need%20the%20scanner%20engine%20in%20one%20JavaScript%20file%2C%20and%20how%20do%20I%20build%20it%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20WebAssembly%20engine%20inlined%20in%20one%20JavaScript%20file%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20A%20build%20step%20that%20turns%20the%20published%20browser%20package%20%40qrcode-ai-com%2Fqrcode-barcode-scanner-wasm%200.15.0%20into%20one%20JavaScript%20module%20that%20carries%20the%20WebAssembly%20engine%20as%20base64.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fwasm-inline%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fjavascript%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fjavascript%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=When%20do%20I%20need%20the%20scanner%20engine%20in%20one%20JavaScript%20file%2C%20and%20how%20do%20I%20build%20it%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20WebAssembly%20engine%20inlined%20in%20one%20JavaScript%20file%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20A%20build%20step%20that%20turns%20the%20published%20browser%20package%20%40qrcode-ai-com%2Fqrcode-barcode-scanner-wasm%200.15.0%20into%20one%20JavaScript%20module%20that%20carries%20the%20WebAssembly%20engine%20as%20base64.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fwasm-inline%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fjavascript%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fjavascript%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
When do I need the scanner engine in one JavaScript file, and how do I build it? This is about QR Code & Barcode Scanner · WebAssembly engine inlined in one JavaScript file, open source and published by QR Code AI. Provided README context (verify against the sources): A build step that turns the published browser package @qrcode-ai-com/qrcode-barcode-scanner-wasm 0.15.0 into one JavaScript module that carries the WebAssembly engine as base64. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/wasm-inline/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/sdk/javascript https://qrcode-ai.com/en-US/barcode-scanner/sdk/javascript https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## What it checks

The build stops, with nothing written, when:

- the folder does not pin the package to one exact version, or gives no `config.wasmSha256`;
- the installed package is another version, or its lockfile entry is missing or differs;
- the module's SHA-256 differs from `build-info.json` of the package or from the pin;
- the glue does not hold its default input line exactly once, still holds `import.meta` after the change, or no longer exports `initSync` and its default initializer.

## Tests

```sh
npm ci --ignore-scripts
npm test
npm run inline   # build/qrcode-barcode-scanner.inline.js and build/inline-receipt.json
```

- The generated module, imported by Node, reads the mixed fixture `fixtures/symbology/mixed-code128-qr.png` in fast, frame and full with no budget: QR `https://qrc-ai.com/76xMa` and Code 128 `STOCK-4827`, each once and nothing else, through `initInline`, `initInlineSync` and the default initializer, and again with `atob` and `Uint8Array.fromBase64` removed.
- esbuild with the plugin gives one minified IIFE file under 5 MB that keeps the license banner. Run as a classic script in a context with no document and no fetch, it reads the fixture in the three profiles.
- webpack 5 with the written file gives one `app.js` and no other asset, which reads the fixture the same way.
- The control builds: esbuild on the package as published gives a script whose initializer throws `Invalid URL`, and webpack 5 emits a `.wasm` asset.
- A changed pin, a version range, another installed version, a missing lockfile entry and a glue of another shape are refused.

The workflow `.github/workflows/integration-wasm-inline.yml` runs these tests on Node 22 and 24 and keeps the inlined module and its receipt as a workflow artifact.

## How it works

<!-- qrcode-ai-readme-media:v1 -->
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/how-browser-dark.gif?v=32206e525b2c">
    <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/how-browser-light.gif?v=248e5382e6cc" alt="How the browser package works, in three steps: install and initialize, pass an image or a camera frame to the engine in the page, and read the report" width="100%">
  </picture>
</p>
<!-- /qrcode-ai-readme-media:v1 -->

The picture shows the three steps of the browser package, and the generated module keeps them. Only the first step changes: the host calls `initInline()` or `initInlineSync()`, which compile the module carried in the file, instead of fetching a `.wasm` beside the script. It then hands the image bytes to `scan_image` with a profile and reads the JSON report.

## What it returns

<!-- qrcode-ai-readme-media:v1 -->
<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#examples">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-dark.png?v=f17e7cda09dd">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-light.png?v=8f49f18f6114" alt="A QR code and Code 128 decoded from the same image, each outlined where the engine measured it" width="100%">
    </picture>
  </a>
</p>
<!-- /qrcode-ai-readme-media:v1 -->

The picture is a recorded scan of a parcel that holds a QR code and a Code 128 barcode. The tests of this folder read a plain image with the same two codes through the generated module: the QR code gives `https://qrc-ai.com/76xMa` and the barcode gives `STOCK-4827`, in one report, which also holds where the engine measured each code.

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

The WebAssembly module of engine 0.15.0 reads these 20 formats, and codes of different formats in one image come back in one report. Inlining changes the way the module is loaded, not what it reads.

- QR: QR Code, Micro QR Code, rectangular Micro QR Code (rMQR)
- Matrix and stacked: Data Matrix, Aztec, PDF417, MaxiCode
- Retail: EAN-13, EAN-8, UPC-A, UPC-E
- Other linear: Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen

The engine's [supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats) section states the known limits.

## The same engine in other runtimes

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

This step starts from the browser package. The Rust, Node.js, browser and Python packages hold the same engine. The Go and PHP packages hold no decoder: each one starts `qrscan` and hands you its report. Every route is listed in the [scanner repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust).

## License

The code of this folder is project-authored source under the MIT License of this repository. The module it generates holds the engine of the npm package 0.15.0, licensed `MIT AND Apache-2.0 AND ISC`: MIT for its project-authored source, Apache-2.0 for the GS1 Barcode Syntax Dictionary it holds, the tables and checks generated or rewritten from it, and the code derived from rxing. Its search for QR Code grids derives from rqrr and quirc, whose MIT and ISC notices are in `THIRD-PARTY.md`. The banner of the generated file states that boundary, and a host that ships the file must also ship the package's `LICENSE`, `LICENSE-APACHE-2.0`, GS1 `NOTICE` and `THIRD-PARTY.md`, as each integration above does. Engines 0.12.0 to 0.12.3, which this step inlined before, are MIT, with Apache-2.0 notices for the code derived from rxing. Engine 0.11.0 keeps its published license, AGPL-3.0-or-later.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**.

<!-- qrscan-source-license:v1 -->

## Source license

Project-authored scanner code and documentation in this checkout are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute this source in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version. A pinned engine, adapter or bundle may therefore have different terms from this working source. Read its packaged license and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) before reuse. The source change does not replace an archive or publish a new version.

<!-- /qrscan-source-license:v1 -->
