<p align="center">
  <a href="https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-browser-dark.gif?v=839960ad32d4">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-browser-light.gif?v=a189da0eb57d" alt="QR Code &amp; Barcode Scanner for the browser: the JavaScript and TypeScript logo, the quick start in the page, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# CodePen demo: scan QR codes and barcodes in the browser

Read the QR codes and barcodes in an image, in a Pen you can open, change and fork: **[open the scanner on CodePen](https://codepen.io/editor/QR-CODE-AI/pen/01a2554d-d926-758a-bc4e-0a376ed5cd69)**. It scans its first picture at once. Press another picture, choose your own, paste one or drop it on the page. Each code comes back outlined on the picture, with a card for its format, its exact text and a Copy button.

There is no build step. Three files load the published WebAssembly package from jsDelivr, at an exact version. The image stays on your device, and a web address found in a code opens only when you press its Open button.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="screenshot-dark.png">
    <img src="screenshot.png" alt="The Pen after a scan of its first picture, a yellow parcel: the QR code and the Code 128 barcode are outlined, a card for each gives https://qrc-ai.com/76xMa with Open and Copy and STOCK-4827 with Copy, and a row of other pictures waits under the parcel" width="960">
  </picture>
</p>

To scan with a camera, open the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner). On a phone, take the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app).

To test the Pen with a value you know, make a [QR code for a link](https://qrcode-ai.com/en-US/qr-code-generator/link) or a [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128), drop its image and compare. The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) also makes codes for Wi-Fi, contacts and files, and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) makes EAN and UPC.

To put the scanner in your own page, follow the [QR code scanner JavaScript guide](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/javascript) or the [barcode scanner JavaScript guide](https://qrcode-ai.com/en-US/barcode-scanner/sdk/javascript).

## Run it on your machine

You need Python 3 for the static server, and a browser with WebAssembly and module workers.

```sh
git clone https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust.git
cd qrcode-barcode-scanner-rust/examples/codepen
python3 -m http.server 8000 --bind 127.0.0.1
```

Open <http://127.0.0.1:8000/>. The page needs the network: jsDelivr serves the engine, and this project's GitHub Pages site serves the pictures.

<!-- qrcode-ai-readme-actions:v2 -->

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20scan%20a%20QR%20code%20or%20a%20barcode%20in%20a%20web%20page%20without%20a%20build%20step%3F%20This%20is%20about%20CodePen%20demo%3A%20scan%20QR%20codes%20and%20barcodes%20in%20the%20browser%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%2C%20in%20a%20Pen%20you%20can%20open%2C%20change%20and%20fork%3A%20open%20the%20scanner%20on%20CodePen.%20It%20scans%20its%20first%20picture%20at%20once.%20Press%20another%20picture%2C%20choose%20your%20own%2C%20paste%20one%20or%20drop%20it%20on%20the%20page.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fexamples%2Fcodepen%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fjavascript%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fjavascript%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20scan%20a%20QR%20code%20or%20a%20barcode%20in%20a%20web%20page%20without%20a%20build%20step%3F%20This%20is%20about%20CodePen%20demo%3A%20scan%20QR%20codes%20and%20barcodes%20in%20the%20browser%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%2C%20in%20a%20Pen%20you%20can%20open%2C%20change%20and%20fork%3A%20open%20the%20scanner%20on%20CodePen.%20It%20scans%20its%20first%20picture%20at%20once.%20Press%20another%20picture%2C%20choose%20your%20own%2C%20paste%20one%20or%20drop%20it%20on%20the%20page.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fexamples%2Fcodepen%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fjavascript%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fjavascript%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20scan%20a%20QR%20code%20or%20a%20barcode%20in%20a%20web%20page%20without%20a%20build%20step%3F%20This%20is%20about%20CodePen%20demo%3A%20scan%20QR%20codes%20and%20barcodes%20in%20the%20browser%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%2C%20in%20a%20Pen%20you%20can%20open%2C%20change%20and%20fork%3A%20open%20the%20scanner%20on%20CodePen.%20It%20scans%20its%20first%20picture%20at%20once.%20Press%20another%20picture%2C%20choose%20your%20own%2C%20paste%20one%20or%20drop%20it%20on%20the%20page.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fexamples%2Fcodepen%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fjavascript%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fjavascript%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20scan%20a%20QR%20code%20or%20a%20barcode%20in%20a%20web%20page%20without%20a%20build%20step%3F%20This%20is%20about%20CodePen%20demo%3A%20scan%20QR%20codes%20and%20barcodes%20in%20the%20browser%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%2C%20in%20a%20Pen%20you%20can%20open%2C%20change%20and%20fork%3A%20open%20the%20scanner%20on%20CodePen.%20It%20scans%20its%20first%20picture%20at%20once.%20Press%20another%20picture%2C%20choose%20your%20own%2C%20paste%20one%20or%20drop%20it%20on%20the%20page.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fexamples%2Fcodepen%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fjavascript%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fjavascript%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I scan a QR code or a barcode in a web page without a build step? This is about CodePen demo: scan QR codes and barcodes in the browser, part of the open-source QR Code & Barcode Scanner by QR Code AI. Provided README context (verify against the sources): Read the QR codes and barcodes in an image, in a Pen you can open, change and fork: open the scanner on CodePen. It scans its first picture at once. Press another picture, choose your own, paste one or drop it on the page. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/examples/codepen/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/sdk/javascript https://qrcode-ai.com/en-US/barcode-scanner/sdk/javascript https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## How it works

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/how-browser-dark.gif?v=24589f93cb5a">
    <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/how-browser-light.gif?v=bcc285fa4f62" alt="How the browser package works, in three steps: install and initialize, pass an image or a camera frame to the engine in the page, and read the report" width="100%">
  </picture>
</p>

The Pen follows the three steps of the browser package. It loads the published WebAssembly module
from jsDelivr and checks it, passes the bytes of an image to the engine in a worker, and reads the
report it gets back.

## What the page does

1. It reads the package's `package.json` from jsDelivr and shows the package name and version.
2. It downloads the WebAssembly module and computes its SHA-256 in the browser. A module whose
   digest is not the pinned one is refused before it runs: nothing is scanned.
3. It starts a module worker that imports the package's `auto.js` loader and receives the
   checked bytes. When the browser cannot start that worker, the same loader runs on the page.
4. It scans the first picture, then the one you press, choose, paste or drop on the page, and
   outlines each code where the report says it is. A card gives the format, the exact text and
   **Copy**. A text that is one whole `http` or `https` address also gets **Open**, which names the
   site and opens it in a new tab.
5. The pictures come from a dated folder of this project's GitHub Pages site. The page checks the
   SHA-256 of a picture before it scans it. When your browser asks to save data, the first picture
   waits for you to press it.
6. **Search** scans the same image again: Quick, Normal and Thorough are the `frame`, `fast` and
   `full` profiles of the package. **Full report (JSON)** shows the complete report.
7. **Compare the three searches** scans the picture with each of them when you open it. Each row
   shows the codes read, the time and whether the scan ran to its end.

Every scan runs to its end, without a time budget (`budget_ms` 0). The parcel picture holds two codes:
the QR code `https://qrc-ai.com/76xMa` and the Code 128 `STOCK-4827`. A file that is not an image
gives an input error, `QRS-001`.

## What it returns

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#examples">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-dark.png?v=f17e7cda09dd">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-light.png?v=8f49f18f6114" alt="A QR code and Code 128 decoded from the same image, each outlined where the engine measured it" width="100%">
    </picture>
  </a>
</p>

The picture is a recorded scan of an image that holds a QR code and a Code 128 barcode. Both come back in one report, each with its format, its exact text and the place where the
engine measured it: `https://qrc-ai.com/76xMa` and `STOCK-4827`.

The Pen draws the same outlines and gives each code a card. The number on the card is the one beside
the outline, and pointing at one lights the other. For a barcode the report gives the line it was
read along; the Pen measures the bars around that line to draw their frame. **Full report
(JSON)** shows the whole report the engine returned.

The report itself is described field by field in the
[report reference](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/docs/api/report.mdx).
An empty list of detections means the image holds no code the engine could read. A refused file
is an error with a `QRS-` code instead, listed in the
[error codes](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/docs/api/errors.mdx).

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

The Pen reads what the engine reads, from a PNG, JPEG, WebP or GIF image. Codes of different
formats in one image come back in one report. The engine's
[supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats)
section states the known limits.

## The same engine in other runtimes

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

The Rust, Node.js, browser and Python packages hold the engine. The Go and PHP packages hold no decoder:
each one starts `qrscan` and hands you its report.

<sub>Language and platform names and logos belong to their owners. They identify a runtime or a destination and imply no endorsement.</sub>

## Files

| File | Role |
| --- | --- |
| `index.html` | The page, a complete HTML document. CodePen's HTML panel takes it as it is. |
| `style.css` | The style sheet, light and dark. |
| `script.js` | The page script, assembled from `src/engine.js` and the script it shares with the [Vite example](../web-vite/README.md). A classic script with no `import`, so it runs whether the Pen loads it as a script or as a module. |
| `src/engine.js` | What only the Pen does: load the pinned engine, check it and start it. [`build-demos.py`](../build-demos.py) puts it at the head of `script.js` and copies `style.css` and the shared part of `index.html`. |
| `DESCRIPTION.md` | The text CodePen shows with the Pen. |
| `prefill.html` | Two forms that create the Pen from the three files above and its description, through CodePen's prefill API. Generated by `build-prefill.py`. |
| `update-pen.py` | Compares the public Pen with these files, or updates it, through CodePen's API. [`LISTING.md`](LISTING.md) says how. |
| `build-prefill.py` | Writes `prefill.html` from the three files and `DESCRIPTION.md`, or checks it with `--check`. Python standard library only. |
| `LISTING.md` | How the public Pen is updated and checked. |
| `test/pen.mjs`, `test/prefill.mjs` | The browser checks the workflow runs. |
| `screenshot.png`, `screenshot-dark.png` | The page after its first scan, as `test/pen.mjs` captured it. Not part of the Pen. |

The page loads these addresses, a large picture only when it is scanned, and nothing else:

| Address | Pinned by |
| --- | --- |
| `https://cdn.jsdelivr.net/npm/@qrcode-ai-com/qrcode-barcode-scanner-wasm@0.16.0/auto.js` | the exact version |
| `https://cdn.jsdelivr.net/npm/@qrcode-ai-com/qrcode-barcode-scanner-wasm@0.16.0/qrcode-barcode-scanner.js`, imported by `auto.js` | the exact version |
| `https://cdn.jsdelivr.net/npm/@qrcode-ai-com/qrcode-barcode-scanner-wasm@0.16.0/qrcode-barcode-scanner_bg.wasm` | the version and SHA-256 `f210687f005d8240f82f1064db82ab375effd4f8b6d0a587ea07c0dae42b0df7` |
| `https://cdn.jsdelivr.net/npm/@qrcode-ai-com/qrcode-barcode-scanner-wasm@0.16.0/package.json` | the exact version |
| `https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/scenes/DATE/`, the pictures of the gallery on the site of the [Vite example](../web-vite/README.md), in the dated folder written in `src/engine.js` | the SHA-256 of each picture that is scanned |

The two JavaScript files are pinned by their version only: a browser cannot check the digest of
a module it imports. The WebAssembly module, which holds the engine, is checked byte for byte;
its digest is the `wasm.sha256` that the package's `build-info.json` records.

A dated folder of pictures stays on the site and its files never change, because a saved Pen keeps
asking for them. When a picture cannot be loaded, the page says why and still scans the visitor's
own images.

The public Pen keeps the version it was saved with. A fork keeps the version it was made from.

## Checked on every change

The workflow [`demo-codepen.yml`](../../.github/workflows/demo-codepen.yml) serves this folder on
the runner and opens it in Chrome. The
[destination acceptance contract](../../distribution/acceptance/README.md) scans an image
through the page with the three profiles and judges the reports. `test/pen.mjs` then checks:

- the first scan, the cards, Copy, Open and the outlines, then every picture of the row against the
  codes its [list](../../docs/assets/scenes/scenes.json) gives;
- the three searches and their comparison;
- a dropped file, a pasted image, an image without a code, a file that is not an image, a phone photo
  that its EXIF tag turns and a picture address that answers with something else, or not at all;
- the page with motion reduced, where nothing moves;
- a file chosen while the scanner still loads, a browser that refuses the worker and a module whose
  bytes are not the pinned ones;
- decoded texts that hold markup, a script or a disguised address;
- the first screen of seven windows, from 1920 pixels wide to 320, and the wide and low preview of an
  editor.

The pictures come from the checkout, so a change is checked before the site serves it.
[`pages.yml`](../../.github/workflows/pages.yml) then reads each one at its public address.

It keeps a screenshot. `test/prefill.mjs` submits both prefill forms: every request to codepen.io
is answered on the runner, never sent, and the three files it carries must equal the files of this
folder byte for byte.

### Try it with the pictures of your checkout

The site serves new pictures only after their merge to `main`. Until then the Pen says that the
picture did not load. `--scenes` gives it the pictures of a folder in place of the site's. From the
repository root:

```sh
python3 -m http.server 4174 --bind 127.0.0.1 --directory examples/codepen &
image=$(python3 scripts/destination-acceptance.py stage /tmp/codepen-input)
cd tests/wasm-browser && npm ci
node ../../examples/codepen/test/pen.mjs http://127.0.0.1:4174/ "$image" \
  ../../examples/codepen/style.css /tmp/codepen-captures --channel chrome \
  --scenes ../../docs/assets/scenes
kill %1
```

The check leaves `screenshot.png` and `screenshot-dark.png` in `/tmp/codepen-captures`. Without
`--scenes`, it checks the pictures at their public address. To use the page by hand with the
pictures of your checkout, run the [Vite example](../web-vite/README.md): it is the same page and
holds a copy of them.

## Privacy

The page sends nothing about your image anywhere. By itself it asks only for the addresses
above. The address in a code is asked for only when you press **Open**, without a referrer.
They are on jsDelivr and GitHub Pages, which see those requests as they see any visitor's; CodePen
hosts the page itself. The Pen's description, on CodePen's page around the Pen, shows pictures served by
`raw.githubusercontent.com`; the Pen itself does not load them.

## License

MIT for this folder: the three files, the prefill form and the checks. A public Pen is MIT-licensed
on CodePen as well. The engine the page loads, the published package 0.16.0, keeps its packaged
license, MIT AND Apache-2.0 AND ISC: Apache-2.0 covers the GS1 Barcode Syntax Dictionary, whose GS1
NOTICE the package carries, and the reader code derived from rxing. Its search
for QR Code grids derives from rqrr and quirc, whose MIT and ISC notices are in its
`THIRD-PARTY.md`. Its source is
the tag [`v0.16.0`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/v0.16.0)
of this repository. See [Licensing](../../LICENSING.md).

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**. The license of each component is stated in its own license files.

<!-- qrscan-source-license:v1 -->

## Source license

Project-authored scanner code and documentation in this checkout are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute this source in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version. A pinned engine, adapter or bundle may therefore have different terms from this working source. Read its packaged license and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) before reuse. The source change does not replace an archive or publish a new version.

<!-- /qrscan-source-license:v1 -->
