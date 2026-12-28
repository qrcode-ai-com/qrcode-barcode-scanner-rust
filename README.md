<p align="center">
  <b>English</b>&nbsp;· <a href="docs/readme/README.fr.md">Français</a>&nbsp;· <a href="docs/readme/README.de.md">Deutsch</a>&nbsp;· <a href="docs/readme/README.es.md">Español</a>&nbsp;· <a href="docs/readme/README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="docs/readme/README.it.md">Italiano</a>&nbsp;· <a href="docs/readme/README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="docs/readme/README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="docs/readme/README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="docs/readme/README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="docs/readme/README.ru.md">Русский</a>&nbsp;· <a href="docs/readme/README.ar.md">العربية</a>
</p>

<details align="center">
<summary>More languages</summary>
<p align="center">
  <a href="docs/readme/README.af.md">Afrikaans</a>&nbsp;· <a href="docs/readme/README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="docs/readme/README.ca.md">Català</a>&nbsp;· <a href="docs/readme/README.cs.md">Čeština</a>&nbsp;· <a href="docs/readme/README.da.md">Dansk</a>&nbsp;· <a href="docs/readme/README.is.md">Íslenska</a>&nbsp;· <a href="docs/readme/README.lt.md">Lietuvių</a>&nbsp;· <a href="docs/readme/README.hu.md">Magyar</a>&nbsp;· <a href="docs/readme/README.nl.md">Nederlands</a>&nbsp;· <a href="docs/readme/README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="docs/readme/README.pl.md">Polski</a>&nbsp;· <a href="docs/readme/README.ro.md">Română</a>&nbsp;· <a href="docs/readme/README.sk.md">Slovenčina</a>&nbsp;· <a href="docs/readme/README.sl.md">Slovenščina</a>&nbsp;· <a href="docs/readme/README.sr.md">Srpski</a>&nbsp;· <a href="docs/readme/README.fi.md">Suomi</a>&nbsp;· <a href="docs/readme/README.sv.md">Svenska</a>&nbsp;· <a href="docs/readme/README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="docs/readme/README.tr.md">Türkçe</a>&nbsp;· <a href="docs/readme/README.el.md">Ελληνικά</a>&nbsp;· <a href="docs/readme/README.bg.md">Български</a>&nbsp;· <a href="docs/readme/README.uk.md">Українська</a>&nbsp;· <a href="docs/readme/README.he.md">עברית</a>&nbsp;· <a href="docs/readme/README.hi.md">हिन्दी</a>&nbsp;· <a href="docs/readme/README.ta.md">தமிழ்</a>&nbsp;· <a href="docs/readme/README.th.md">ไทย</a>&nbsp;· <a href="docs/readme/README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/en-US">
    <picture>
      <source media="(prefers-color-scheme: dark)" type="image/webp" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/scanner-hero-dark.webp?v=b6391861e9e3">
      <source type="image/webp" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/scanner-hero-light.webp?v=fb84d7691c59">
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/scanner-hero-dark.gif?v=a6b9a289d503">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/scanner-hero-light.gif?v=de341a6800f4" alt="QR Code and Barcode Scanner: one Rust engine reads the QR code of a concert poster, the EAN-13 barcode of a drink can and the Aztec code of a boarding pass, for Rust, Node.js, the browser, Python, Go, PHP and the command line" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner

Read QR codes and barcodes from an image or a camera frame, in Rust, Node.js, the browser, Python, .NET, Go, PHP, Swift, Kotlin, Flutter or on the command line. One scan returns the text, the format and the position of each code: QR Code, Data Matrix, PDF417, EAN-13, UPC-A, Code 128 and more. The scanner is open source, runs on your device and sends no image anywhere.

[![CI](https://img.shields.io/github/actions/workflow/status/qrcode-ai-com/qrcode-barcode-scanner-rust/ci.yml?branch=main&style=flat-square&label=CI)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=source%20license)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md)

## Quick start

Read the QR codes and barcodes of a picture on the command line, with Homebrew on macOS or Linux
([Windows, Debian, Arch, Fedora and others](#command-line)):

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -O \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

The picture shows a market table with five codes in five formats. `--plain` prints one line for each
code: its format, a tab and its text. `--budget-ms 0` removes the time limit, so a slow computer
finds all five too:

```text
qr_code	https://qrcode-ai.com
data_matrix	CRATE-07
aztec	PAID 14.50
ean13	2400612002405
code128	48120612
```

Without `--plain`, `qrscan market.jpg` prints the whole report as JSON, with the position of each code.

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/README.md">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-replay-dark.webp?v=fe80a9d9b878">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-replay-light.webp?v=3b35f30646fd" alt="A market table with limes, basil and a receipt: the scanner outlines a QR code, a Data Matrix, an Aztec code, an EAN-13 and a Code 128 barcode in one picture and returns the five values. Then a gig poster, where it reads the link in a QR code" width="100%">
    </picture>
  </a>
</p>

<sub>Each outline follows the position 0.16.0 returned for that picture. The animation replays two results, the market table and a gig poster: it is not a live camera and it does not show how long a scan takes. Take the pictures from the [sample scenes](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/README.md).</sub>

In a program, install the package of your language:

| Language | Install |
|---|---|
| Node.js | `npm install @qrcode-ai-com/qrcode-barcode-scanner` |
| Browser | `npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm` |
| Python | `pip install qrcode-barcode-scanner` |
| Rust | `cargo add qrcode-barcode-scanner` |
| .NET | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Flutter | `flutter pub add qr_barcode_scanner` |

[Examples in each language](#get-started) · [Try it in your browser](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/) · [Camera scanning](#camera-scanning) · [Supported formats](#supported-formats) · [Common errors](#common-errors) · [Questions](#questions) · [Compare scanners](docs/comparison.mdx) · [Guide and tutorials](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner)

**0.16.0 is released** for Rust, CLI, Node.js, browser WASM and Python.
[Release and CLI downloads](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/v0.16.0)
· [Changelog](CHANGELOG.md)
· [Install the agent skill and scan a sample label](skills/qrcode-barcode-scanner/README.md#install).

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/videos/rust-read-qr-codes-barcodes-image/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="Watch the scanner at work" width="640"></a>
</p>

**[Watch the scanner at work](https://qrcode-ai-com.github.io/videos/rust-read-qr-codes-barcodes-image/)**<br>
This film goes inside one scan, slowly: the squares, the corners, the letters, and what happens when cherry juice falls on the code. With subtitles.<!-- /qrcode-ai-readme-film:v1 -->

<!-- qrcode-ai-readme-actions:v2 -->

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=Which%20package%20of%20this%20QR%20code%20and%20barcode%20scanner%20fits%20my%20project%2C%20and%20what%20does%20a%20first%20scan%20look%20like%20with%20it%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20an%20image%20or%20a%20camera%20frame%2C%20in%20Rust%2C%20Node.js%2C%20the%20browser%2C%20Python%2C%20.NET%2C%20Go%2C%20PHP%2C%20Swift%2C%20Kotlin%2C%20Flutter%20or%20on%20the%20command%20line.%20One%20scan%20returns%20the%20text%2C%20the%20format%20and%20the%20position%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=Which%20package%20of%20this%20QR%20code%20and%20barcode%20scanner%20fits%20my%20project%2C%20and%20what%20does%20a%20first%20scan%20look%20like%20with%20it%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20an%20image%20or%20a%20camera%20frame%2C%20in%20Rust%2C%20Node.js%2C%20the%20browser%2C%20Python%2C%20.NET%2C%20Go%2C%20PHP%2C%20Swift%2C%20Kotlin%2C%20Flutter%20or%20on%20the%20command%20line.%20One%20scan%20returns%20the%20text%2C%20the%20format%20and%20the%20position%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=Which%20package%20of%20this%20QR%20code%20and%20barcode%20scanner%20fits%20my%20project%2C%20and%20what%20does%20a%20first%20scan%20look%20like%20with%20it%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20an%20image%20or%20a%20camera%20frame%2C%20in%20Rust%2C%20Node.js%2C%20the%20browser%2C%20Python%2C%20.NET%2C%20Go%2C%20PHP%2C%20Swift%2C%20Kotlin%2C%20Flutter%20or%20on%20the%20command%20line.%20One%20scan%20returns%20the%20text%2C%20the%20format%20and%20the%20position%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=Which%20package%20of%20this%20QR%20code%20and%20barcode%20scanner%20fits%20my%20project%2C%20and%20what%20does%20a%20first%20scan%20look%20like%20with%20it%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20an%20image%20or%20a%20camera%20frame%2C%20in%20Rust%2C%20Node.js%2C%20the%20browser%2C%20Python%2C%20.NET%2C%20Go%2C%20PHP%2C%20Swift%2C%20Kotlin%2C%20Flutter%20or%20on%20the%20command%20line.%20One%20scan%20returns%20the%20text%2C%20the%20format%20and%20the%20position%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
Which package of this QR code and barcode scanner fits my project, and what does a first scan look like with it? This is about QR Code & Barcode Scanner, open source and published by QR Code AI. Provided README context (verify against the sources): Read QR codes and barcodes from an image or a camera frame, in Rust, Node.js, the browser, Python, .NET, Go, PHP, Swift, Kotlin, Flutter or on the command line. One scan returns the text, the format and the position of each code: QR Code, Data Matrix, PDF417, EAN-13, UPC-A, Code 128 and more. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/sdk https://qrcode-ai.com/en-US/barcode-scanner/sdk https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

[![Add to Cursor](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/cursor-v1.svg)](https://cursor.com/install-mcp?name=qrscan&config=eyJjb21tYW5kIjoibnB4IiwiYXJncyI6WyItLXllcyIsIi0taWdub3JlLXNjcmlwdHMiLCJAcXJjb2RlLWFpLWNvbS9xcmNvZGUtYmFyY29kZS1zY2FubmVyLW1jcEAwLjQuNCJdfQ%3D%3D)
[![Add to VS Code](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/vscode-v1.svg)](https://vscode.dev/redirect?url=vscode%3Amcp%2Finstall%3F%257B%2522name%2522%253A%2522qrscan%2522%252C%2522command%2522%253A%2522npx%2522%252C%2522args%2522%253A%255B%2522--yes%2522%252C%2522--ignore-scripts%2522%252C%2522%2540qrcode-ai-com%252Fqrcode-barcode-scanner-mcp%25400.4.4%2522%255D%257D)

Open your editor to review the pinned MCP configuration before adding it. Node.js must already be installed. The server can read the pictures of the project open in your editor; set `QRSCAN_MCP_FILE_ACCESS` to `off` to prevent it.

<!-- /qrcode-ai-readme-actions:v2 -->

## Examples

Try it online, with nothing to install:

- **In your browser.** The [Vite example](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/examples/web-vite) scans on your device with the WebAssembly package 0.16.0. Open it on [GitHub Pages](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/) or in a [Hugging Face Space](https://huggingface.co/spaces/qrcode-ai-com/qrcode-barcode-scanner). The [Pen](https://codepen.io/editor/QR-CODE-AI/pen/01a2554d-d926-758a-bc4e-0a376ed5cd69) does the same in three files, with no build step.
- **In Python.** The [notebook](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/examples/notebooks) installs the package 0.16.0 from PyPI and scans in a Jupyter session, on Binder or on Google Colab. The [Streamlit app](https://qrcode-barcode-scanner.streamlit.app) shows the same package on nine sample pictures.

To put a scanner in your own page, start from the [browser image example](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/crates/qrcode-ai-scanner-wasm/examples/README.md#scan-an-image-headlesshtml). These buttons open a fixed tag, `demos-v0.16.0`, whose examples install 0.16.0:

[![Open in StackBlitz](https://developer.stackblitz.com/img/open_in_stackblitz.svg)](https://stackblitz.com/fork/github/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/demos-v0.16.0/examples/web-vite?file=src/main.js&view=preview&title=QR%20code%20and%20barcode%20scanner) [![Launch on Binder](https://mybinder.org/badge_logo.svg)](https://mybinder.org/v2/gh/qrcode-ai-com/qrcode-barcode-scanner-rust/demos-v0.16.0?urlpath=doc/tree/examples/notebooks/scan-images.ipynb) [![Open In Colab](https://colab.research.google.com/assets/colab-badge.svg)](https://colab.research.google.com/github/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/demos-v0.16.0/examples/notebooks/scan-images.ipynb)

### QR codes and barcodes on everyday objects

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/readme/README.md">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-gallery-dark.webp?v=1a9f5228ee10">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-gallery-light.webp?v=5c8aba9f7706" alt="Twelve codes on everyday objects, each with the format and the value the scanner returned: QR Code on a poster and on a museum placard, Micro QR on a circuit board, rMQR on a sample tube, Data Matrix and GS1 Data Matrix on packs, Aztec on a boarding pass, PDF417 on a train ticket, EAN-13 on a can, UPC-A on a cereal box, Code 128 on a parcel and Code 39 on a tool case" width="100%">
    </picture>
  </a>
</p>

Ten formats on twelve objects: QR Code, Micro QR, rMQR, Data Matrix, Aztec, PDF417, EAN-13, UPC-A,
Code 128 and Code 39. Each value in the picture is the one the scanner returned.
Browse the [original images and their reports](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/readme/README.md).

### Each code outlined where the engine measured it

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/readme/README.md">
    <picture>
      <source media="(prefers-color-scheme: dark)" type="image/webp" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-dark.webp?v=23834c5da7d0">
      <source type="image/webp" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-light.webp?v=1024fb000f0d">
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-dark.png?v=f17e7cda09dd">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-light.png?v=8f49f18f6114" alt="A QR code and a Code 128 barcode read from the same picture of a parcel, each outlined where the engine measured it, with its value and its points in pixels" width="100%">
    </picture>
  </a>
</p>

This picture returns the QR code `https://qrc-ai.com/76xMa` and the Code 128 `STOCK-4827`. A QR code
comes with its four corners. This barcode comes with the two ends of the line that was read.
When a code is printed twice, the report keeps a position for each copy.

### Link, Wi-Fi, contact, event and GS1 codes, with their fields

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/readme/README.md">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-payloads-dark.webp?v=f570a74999d4">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-payloads-light.webp?v=0cad41050388" alt="A gig poster, a cafe Wi-Fi card, a business card, a cinema ticket and a pack of pastilles, each beside what the scanner decoded: the link, network and password, name, phone, email and website, the calendar text of the event, GTIN, expiry date and batch" width="100%">
    </picture>
  </a>
</p>

A QR code can hold a URL, Wi-Fi settings, contact details or an event, and a GS1 Data Matrix a
product number with its batch and its expiry date.
The scanner returns the decoded fields, and an event as its calendar text. Your app decides what
happens next.

[Reports of these pictures](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/readme/scene-results.json) · [GS1 guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/docs/concepts/gs1.mdx)

### A picture with no code

<p align="center">
  <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/objects/coffee-without-code.jpg?v=3f8d2d4cf293" alt="A flat white and a croissant on a sunny cafe table, with no code in the picture" width="440">
</p>

An empty result is an answer, not an error. The report holds an empty `detections` list, and `qrscan`
exits with `1`. Here [`jq`](https://jqlang.org), a separate program, keeps two facts of that report:

```sh
curl -fsSL -o coffee.jpg https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/objects/coffee-without-code.jpg
qrscan coffee.jpg --budget-ms 0 | jq -c '{found: (.detections | length), cut: .trace.budget_exhausted}'
```

```text
{"found":0,"cut":false}
```

`"cut":false` says that the search went to its end. With `"cut":true`, the time limit came first: scan
again with more time before you tell a user that there is no code.

## Get started

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#get-started">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/runtimes-dark.png?v=57c63428574b">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/runtimes-light.png?v=6dbd5a8cf5ba" alt="One engine in the language you write: Rust on crates.io, Node.js and the browser on npm, Python on PyPI, Go, PHP, and the qrscan command line" width="100%">
    </picture>
  </a>
</p>

Choose the package your application uses:

| Runtime | Package | Version |
|---|---|---|
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-rust-dark.png?v=31b5deebc32e"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-rust-light.png?v=c5207721973f" alt="" width="24" height="24" align="absmiddle"></picture> Rust | [`qrcode-barcode-scanner`](https://crates.io/crates/qrcode-barcode-scanner/0.16.0) | 0.16.0 |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-terminal-dark.png?v=1e987f0ab278"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-terminal-light.png?v=2262d66bee6b" alt="" width="24" height="24" align="absmiddle"></picture> CLI | [`qrcode-barcode-scanner-cli`](https://crates.io/crates/qrcode-barcode-scanner-cli/0.16.0) | 0.16.0 |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-nodejs-dark.png?v=cf2159524fc6"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-nodejs-light.png?v=6dd098480218" alt="" width="24" height="24" align="absmiddle"></picture> Node.js | [`@qrcode-ai-com/qrcode-barcode-scanner`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner/v/0.16.0) | 0.16.0 |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-browser-dark.png?v=bbe2f3560a6d"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-browser-light.png?v=591e304cf9e9" alt="" width="24" height="24" align="absmiddle"></picture> Browser WASM | [`@qrcode-ai-com/qrcode-barcode-scanner-wasm`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm/v/0.16.0) | 0.16.0 |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-python-dark.png?v=7469c3e0b4fb"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-python-light.png?v=308121255ab7" alt="" width="24" height="24" align="absmiddle"></picture> Python | [`qrcode-barcode-scanner`](https://pypi.org/project/qrcode-barcode-scanner/0.16.0/) | 0.16.0 |

Go and PHP applications use a small package that drives the installed `qrscan` command and returns its
report unchanged: <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-go-dark.png?v=b6dbac901176"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-go-light.png?v=1983a9eb7344" alt="" width="24" height="24" align="absmiddle"></picture> [QR Code & Barcode Scanner for Go](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-go)
and <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-php-dark.png?v=3800932934c8"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-php-light.png?v=7bdd6884b3a4" alt="" width="24" height="24" align="absmiddle"></picture> [QR Code & Barcode Scanner for PHP](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-php),
on Packagist as [`qrcode-ai-com/qrcode-barcode-scanner`](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner).

<details>
<summary><strong>Native npm packages, browser CDNs and package indexes · 0.16.0</strong></summary>

npm selects the native package automatically when you install the Node.js package.

- macOS · [`darwin-arm64`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-darwin-arm64/v/0.16.0) · [`darwin-x64`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-darwin-x64/v/0.16.0)
- Linux · [`linux-arm64-gnu`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-linux-arm64-gnu/v/0.16.0) · [`linux-x64-gnu`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-linux-x64-gnu/v/0.16.0) · [`linux-x64-musl`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-linux-x64-musl/v/0.16.0)
- Windows · [`win32-x64-msvc`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-win32-x64-msvc/v/0.16.0)

Browser WASM from npm · [jsDelivr](https://cdn.jsdelivr.net/npm/@qrcode-ai-com/qrcode-barcode-scanner-wasm@0.16.0/auto.js) · [UNPKG](https://unpkg.com/@qrcode-ai-com/qrcode-barcode-scanner-wasm@0.16.0/auto.js) · [esm.sh](https://esm.sh/@qrcode-ai-com/qrcode-barcode-scanner-wasm@0.16.0/auto). Keep the version in a CDN address, so that the script and the `.wasm` file come from one release.

Rust API and package metadata · [docs.rs](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/) · [deps.dev](https://deps.dev/npm/%40qrcode-ai-com%2Fqrcode-barcode-scanner/0.16.0) · [Libraries.io](https://libraries.io/npm/@qrcode-ai-com%2Fqrcode-barcode-scanner) · [Lib.rs](https://lib.rs/crates/qrcode-barcode-scanner).

</details>

These packages hold the same engine for apps and for .NET and Ruby services:

| Runtime | Package | Install |
|---|---|---|
| .NET | [`QRCodeAI.QRCodeBarcodeScanner`](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) on NuGet | [C# guide](bindings/dotnet/README.md) |
| Ruby | [`qrcode-barcode-scanner`](https://rubygems.org/gems/qrcode-barcode-scanner) on RubyGems | [Ruby guide](bindings/ruby/README.md) |
| Flutter | [`qr_barcode_scanner`](https://pub.dev/packages/qr_barcode_scanner) on pub.dev | [Flutter guide](bindings/flutter/README.md) |
| iOS and macOS | [`qrcode-barcode-scanner-swift`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift) with SwiftPM | [Swift guide](bindings/swift/package/README.md) |
| Android | [`qrcode-barcode-scanner`](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) on JitPack | [Kotlin guide](bindings/kotlin/README.md) |

The same engine reaches each of these destinations. The [distribution guide](distribution/README.md) lists what
each one installs.

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/README.md">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/destinations-dark.png?v=4e98aec48850">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/destinations-light.png?v=48bc26cd130f" alt="Where the scanner is published and listed: crates.io, npm, PyPI, Go, Homebrew, Scoop, GitHub Releases, Debian, Arch Linux, Fedora, AppImage, a container image, MCP, OpenClaw, jsDelivr, UNPKG, esm.sh, docs.rs, deps.dev, Libraries.io, Lib.rs, the GitHub Marketplace, the Visual Studio Marketplace, the Obsidian community plugins, the Comfy Registry and Glama" width="100%">
    </picture>
  </a>
</p>

These directories list it, so you can add it from inside the tool you work in:

| Listed in | Entry | What it does there |
|---|---|---|
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-github-dark.png?v=1beef6411e01"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-github-light.png?v=84629428944a" alt="" width="24" height="24" align="absmiddle"></picture> GitHub Marketplace | [`qr-code-barcode-scanner`](https://github.com/marketplace/actions/qr-code-barcode-scanner) | A workflow step reads the codes in your repository's images, and can fail the build when a payload you expect is missing. [Guide](integrations/github-action/README.md) |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-vscode-dark.png?v=46ba2f064426"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-vscode-light.png?v=05ea2460ec2d" alt="" width="24" height="24" align="absmiddle"></picture> Visual Studio Marketplace and Open VSX | [`qrcode-ai-com.qrcode-barcode-scanner`](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner), also on [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) for VSCodium, Cursor and other editors | Right-click an image file of your workspace and choose Scan QR codes and barcodes: each decoded text appears in an output channel. [Guide](integrations/vscode/README.md) |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-obsidian-dark.png?v=43f72b4f65c1"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-obsidian-light.png?v=1e44702b653c" alt="" width="24" height="24" align="absmiddle"></picture> Obsidian community plugins | [`qrcode-barcode-scanner`](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | Reads the codes in an image of your vault and writes their text into a note. [Guide](integrations/obsidian/README.md) |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-comfyui-dark.png?v=96af9ee25553"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-comfyui-light.png?v=56a787fd873c" alt="" width="24" height="24" align="absmiddle"></picture> Comfy Registry | [`qrcode-barcode-scanner-nodes`](https://registry.comfy.org/nodes/qrcode-barcode-scanner-nodes) | A node reads the codes in an image batch, to check that a generated code still decodes to the text you meant. [Guide](integrations/comfyui/README.md) |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-glama-dark.png?v=cd36fc162618"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-glama-light.png?v=edbf6212f964" alt="" width="24" height="24" align="absmiddle"></picture> Glama MCP directory | [`qrcode-barcode-scanner-mcp`](https://glama.ai/mcp/servers/qrcode-ai-com/qrcode-barcode-scanner-mcp) | Lists the MCP server, whose `scan_image` tool reads the codes in image bytes, offline. [Guide](distribution/glama/README.md) |

The Dify tool plugin has been on the [Dify Marketplace](https://marketplace.dify.ai/plugin/qrcode-ai-com/qrcode-barcode-scanner) since 22 November 2026: in
Dify, open **Plugins**, then **Marketplace**, and install **QR Code & Barcode Scanner**. Its
[guide](integrations/dify/README.md) gives its tool, its options and its limits.

The Node-RED node is listed in the [Node-RED Flow Library](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner),
and its [guide](integrations/node-red/README.md) gives the two ways to install it.

The scanner is also public as an [Apify actor](https://apify.com/qrcode-ai-com/qrcode-barcode-scanner), a
[napari plugin](https://napari-hub.org/plugins/napari-qrcode-barcode-scanner), a
[JupyterLab extension](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/), a
[Firefox add-on](https://addons.mozilla.org/en-US/firefox/addon/qr-code-barcode-scanner/), a
[Microsoft Edge add-on](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg), a
[WordPress plugin](https://wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) and a
[Joomla extension](https://extensions.joomla.org/extension/qr-code-barcode-scanner/). The
[n8n node](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) and the
[Activepieces piece](https://www.npmjs.com/package/@qrcode-ai-com/piece-qrcode-barcode-scanner) install from npm.

The extensions for Raycast, Replicate, Chrome, Safari, Zapier, Make, Canva, Adobe Express and Photoshop are in
[`integrations/`](integrations/) and are not in their stores yet. The [distribution guide](distribution/README.md)
gives the state of each package and recipe.

<sub>Language, platform and host names and logos belong to their owners. They identify a runtime, a destination or a host and imply no endorsement.</sub>

### Rust

The engine is a Rust crate. Add it to your project, or make a new one with `cargo init`, and scan an image in process:

<p align="center">
  <a href="https://crates.io/crates/qrcode-barcode-scanner">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-rust-dark.gif?v=a8e6affc1437">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-rust-light.gif?v=abefda481dbc" alt="QR Code &amp; Barcode Scanner for Rust: the Rust logo, the quick start in src/main.rs, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

```sh
cargo init --name first-scan
cargo add qrcode-barcode-scanner@=0.16.0
```

```rust
// src/main.rs
use qrcode_barcode_scanner::{ImageInput, Scanner};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let image = std::fs::read("market.jpg")?;
    let report = Scanner::default().scan(ImageInput::encoded(&image))?;

    for code in &report.detections {
        println!("{} {}", code.symbology.name(), code.content.text.escape_debug());
    }
    Ok(())
}
```

```sh
cargo run --release
```

The program reads the picture of the [quick start](#quick-start). Use encoded images or raw `ImageInput::rgba8(&frame, width, height)`.
An empty `detections` list is a valid scan result. [Rust API](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/)

### Command line

<p align="center">
  <a href="https://crates.io/crates/qrcode-barcode-scanner-cli">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-cli-dark.gif?v=42c69ec66215">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-cli-light.gif?v=b05b1c90c0a4" alt="The qrscan command line: a terminal that scans an image, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

Install the prebuilt `qrscan` binary on macOS or GNU/Linux with the
[QR Code AI Homebrew tap](https://github.com/qrcode-ai-com/homebrew-tap).

```sh
brew install qrcode-ai-com/tap/qrscan
```

On Windows x64, install `qrscan` from the
[QR Code AI Scoop bucket](https://github.com/qrcode-ai-com/scoop-bucket).

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

On Ubuntu 24.04 or 26.04, install it from its [archive on Launchpad](https://launchpad.net/~qrcode-ai-com/+archive/ubuntu/qrcode-barcode-scanner):

```sh
sudo add-apt-repository ppa:qrcode-ai-com/qrcode-barcode-scanner
sudo apt install qrcode-barcode-scanner
```

On any Linux system with snapd, install it from the [Snap Store](https://snapcraft.io/qrcode-barcode-scanner):

```sh
sudo snap install qrcode-barcode-scanner
sudo snap alias qrcode-barcode-scanner.qrscan qrscan
```

The second command gives the program its short name. The [snap guide](distribution/snap/README.md) shows a first
scan and says which folders the snap can read.

For Debian 12, or without adding an archive, download the [Debian package 0.16.0-1](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/linux-packages-v0.16.0)
for amd64 or arm64. Check its SHA-256 and install the local file with
`sudo apt install ./qrcode-barcode-scanner_0.16.0-1_amd64.deb` (use the arm64
file on ARM64).

On Arch Linux, x86_64 or aarch64, install
[`qrcode-barcode-scanner-bin` 0.16.0-1 from AUR](https://aur.archlinux.org/packages/qrcode-barcode-scanner-bin).
The [Arch install guide](distribution/aur/README.md) shows the commands and
explains the conflict with packages that already provide `qrscan`.

With Nix on Linux or an Apple silicon Mac, the
[QR Code AI flake](https://github.com/qrcode-ai-com/nix-packages) runs `qrscan` without installing it:

```sh
nix run github:qrcode-ai-com/nix-packages -- photo.jpg
```

On Android, Termux installs it from its user repository with `pkg install tur-repo`, then
`pkg install qrcode-barcode-scanner`. The [Termux guide](distribution/termux/README.md) shows a first
scan. The [install page](https://qrcode-ai-com.github.io/install/) lists every command, image and
library in one place.

On Fedora, install it from the [COPR project](https://copr.fedorainfracloud.org/coprs/thibautmelen/qrcode-barcode-scanner/):

```sh
sudo dnf copr enable thibautmelen/qrcode-barcode-scanner
sudo dnf install qrcode-barcode-scanner
```

The [Fedora guide](distribution/rpm/README.md) shows a first scan and gives the RPM files of the release.

On openSUSE Tumbleweed, install it from its [Build Service project](https://build.opensuse.org/package/show/home:qrcode-ai-com/qrcode-barcode-scanner):

```sh
sudo zypper addrepo https://download.opensuse.org/repositories/home:/qrcode-ai-com/openSUSE_Tumbleweed/home:qrcode-ai-com.repo
sudo zypper install qrcode-barcode-scanner
```

On an ARM computer, write `openSUSE_Factory_ARM` instead of `openSUSE_Tumbleweed` in the address. The [openSUSE guide](distribution/obs/README.md) shows a first scan and says what to use on Leap.

With [Wasmer](https://wasmer.io/qrcode-ai-com/qrcode-barcode-scanner), run `qrscan` as a WebAssembly module on an
image of the current folder. The [Wasmer guide](distribution/wasmer/README.md) gives its limits.

```sh
wasmer run --volume "$PWD:/data" qrcode-ai-com/qrcode-barcode-scanner@0.16.0 -- /data/image.png
```

You can also build with Cargo or download a
[checksum-verified 0.16.0 release archive](distribution/cli/README.md#download-and-verify).

```sh
cargo install qrcode-barcode-scanner-cli@0.16.0 --locked
```

Try this [sample picture of a parcel with a QR code and a Code 128 barcode](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg).
The JSON report includes the QR URL and Code 128 `STOCK-4827`.

```sh
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg
qrscan parcel.jpg --profile fast
```

To test your own label, encode a stock number with the
[Code 128 generator](https://qrcode-ai.com/en-US/barcode-generator/code-128) and scan the PNG with `qrscan`. Use the [CLI reference](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/api/cli.mdx)
for QR quality checks, scan profiles and JSON output.

<details>
<summary><strong>Node.js example</strong></summary>

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner@0.16.0
```

```js
// scan.mjs
import { readFile } from "node:fs/promises";
import { scan } from "@qrcode-ai-com/qrcode-barcode-scanner";

const report = await scan(await readFile("parcel.jpg"), { profile: "fast" });
for (const detection of report.detections) {
  console.log(detection.symbology, detection.content.text);
}
```

```sh
node scan.mjs
```

The package selects its native addon from six platform packages. Keep optional
dependencies enabled. [Node API](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/api/node.mdx)

</details>

<details>
<summary><strong>Browser example</strong></summary>

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm@0.16.0
```

With an image `File`:

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());

for (const detection of report.detections) {
  console.log(detection.symbology, detection.content.text);
}
```

Without a build step, import the module from a CDN in a `<script type="module">`: the
[browser package](crates/qrcode-ai-scanner-wasm/README.md#use-it-from-a-cdn-without-a-build-step)
shows a complete page. `scanner.scanFrame(imageData)` reads raw pixels. The supplied
[image example](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/crates/qrcode-ai-scanner-wasm/examples/headless.js)
runs decoding in a worker and handles load and scan errors.

</details>

<details>
<summary><strong>Python example</strong></summary>

```sh
python -m pip install qrcode-barcode-scanner==0.16.0
```

```python
# scan.py
from pathlib import Path
import qrcode_barcode_scanner as qr

report = qr.scan(Path("parcel.jpg").read_bytes(), "fast")
for detection in report["detections"]:
    print(detection["symbology"], detection["content"]["text"])
```

```sh
python scan.py
```

[Python documentation](https://qrcode-barcode-scanner.readthedocs.io/)

</details>

### Container

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-container-dark.gif?v=990dcedb74b6">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-container-light.gif?v=983c3afa8c45" alt="QR Code &amp; Barcode Scanner CLI in a container: the Docker logo, the commands that pull and run the image, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

The [public GHCR image](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner)
runs `qrscan` on Linux AMD64 and ARM64 without installing it on the host. Choose the version and
the architecture, mount the folder that holds your image read-only, then read the JSON report on
the host. The [QR code scanner Docker guide](https://qrcode-ai.com/en-US/qr-code-scanner/docker)
and the [barcode scanner Docker guide](https://qrcode-ai.com/en-US/barcode-scanner/docker) follow
this route, and the
[Docker page](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/docker/README.md)
gives a first scan with its result, whole folders, exit codes and the common errors.

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/journey-containers-dark.gif?v=0c2e5a9944e9">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/journey-containers-light.gif?v=b435767bb0c1" alt="Run the scanner in a container from GitHub Container Registry, on Linux AMD64 or ARM64, in three steps: choose the version and architecture, mount the image file, read the result on the host." width="100%">
    </picture>
  </a>
</p>

### Upgrading from the previous package names

The new packages use the `qrcode-barcode-scanner` family. Existing releases
retain their historical names.

| Runtime | Previous name | From 0.11.0 |
|---|---|---|
| Rust | `qrcode-ai-scanner` | `qrcode-barcode-scanner`; import `qrcode_barcode_scanner` |
| CLI | `qrcode-ai-scanner-cli` | `qrcode-barcode-scanner-cli`; command `qrscan` |
| Node.js | `@supernovae-st/qrcode-ai-scanner` | `@qrcode-ai-com/qrcode-barcode-scanner` |
| Browser | `@supernovae-st/qrcode-ai-scanner-wasm` | `@qrcode-ai-com/qrcode-barcode-scanner-wasm` |
| Python | `qrcode-ai-scanner` | `qrcode-barcode-scanner`; import `qrcode_barcode_scanner` |

The browser package includes **one portable WASM and its camera components**.
Native runtimes have their own builds. There are no alias or wrapper packages;
the two CLI crate names install the same command, so run
`cargo uninstall qrcode-ai-scanner-cli` before installing the new one.
Update imports and lockfiles, then check that a report's `versions.scanner`
is `"0.16.0"`. [Migration guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/migrate-to-qrcode-barcode-scanner.mdx)

## Camera scanning

The browser package includes camera control, occurrence tracking and an
overlay with shared selection between the scene and the result rail.

Start or stop the camera, switch devices and pass frames to the same WASM used
for image scanning. Repeated QR payloads can remain separate targets.
Optional blur, dimming and highlights change the presentation only.

[Camera example](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/crates/qrcode-ai-scanner-wasm/examples/camera.js) · [Browser package](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/crates/qrcode-ai-scanner-wasm/README.md) · [Image and SSR examples](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/crates/qrcode-ai-scanner-wasm/examples/README.md)

<details>
<summary><strong>Browser modules and measured geometry</strong></summary>

| Export | Use |
|---|---|
| `/auto` | Load the shared portable WASM |
| `/camera` | Camera lifecycle, tracker and projections |
| `/camera-overlay` | Selection, readout, rail and visual styles |
| `/destination` | Optional URL checks through a supplied transport |
| `/destination-node` | Optional Node transport adapter |

The overlay follows measured locations: perspective corners for suitable QR
and matrix-code reads, reading segments for linear barcodes, and partial or
absent locations where the decoder provides less information. It does not
recognize the surrounding product or invent a barcode rectangle.

The examples use a worker. Serve the built package on localhost or HTTPS;
camera access requires the user's permission. Native Node provides encoded
image scanning, not the browser camera API.

A decoded link is never opened automatically. The destination module checks
URLs only through a transport supplied by your app; observed redirects are
not a safety verdict. The replay is not a camera-UI recording or a physical
device qualification. [Media details](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/readme/README.md)

</details>

## QR quality, beyond a successful decode

A code can read once and still become difficult to scan when printed smaller
or placed on another background. Full-profile diagnostics test controlled
changes and return practical hints for the design.

- Resolution, blur, contrast, perspective, rotation and lighting tests.
- Finder-pattern, quiet-zone and measured correction-margin checks.
- Erasure recovery for suitable damaged or artistic QR codes.
- Background-placement tests for transparent designs.

Use **Full** for quality work, **Fast** for a shorter decoding-oriented scan
and **Frame** for repeated decoding without scoring. `score: null` means no
complete quality judgment was produced. Scan budgets set limits on work.

These are software diagnostics informed by ISO 15415, not hardware certification.
[Scoring](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/docs/SCORING.md) · [Report contract](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/spec/01-report.md) · [Architecture](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/docs/ARCHITECTURE.md)

## Supported formats

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats">
    <picture>
      <source media="(prefers-color-scheme: dark)" type="image/webp" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-dark.webp?v=4db58017f56c">
      <source type="image/webp" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-light.webp?v=a563b2888ec2">
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-dark.gif?v=5ff78a54fe52">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-light.gif?v=e1461b6e7066" alt="The barcode formats the scanner reads, in four families: QR codes on a museum placard, matrix and stacked codes such as Aztec on a boarding pass, retail barcodes such as EAN-13 on a can, and other linear barcodes such as Code 39 on a tool case" width="100%">
    </picture>
  </a>
</p>

| Family | Formats |
|---|---|
| QR | QR Code, Micro QR, rectangular Micro QR (rMQR) |
| Matrix and stacked | Data Matrix, Aztec, PDF417, MaxiCode |
| Retail | EAN-13, EAN-8, UPC-A, UPC-E |
| Other linear | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

GS1 element strings and Digital Link payloads include parsing and validation
details. Recall and geometry vary by format. Known limits include off-centre
Aztec and some rotated Aztec/PDF417 scenes. [0.14 changelog](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/CHANGELOG.md)

Not sure which code you have in front of you? The guide shows [each format on a real object](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats),
what it can hold and what the scanner returns for it.

## Common errors

Every language uses the same error codes, in the message or beside it.

| What you see | Why | What to do |
|---|---|---|
| `unsupported or corrupt image` · `QRS-001` | The file is a PDF, a HEIC photo, or a web page saved as `.png`. The scanner opens PNG, JPEG, WebP and GIF | Convert the file, or decode it yourself and pass its RGBA pixels. A Mac converts a HEIC photo with `sips -s format jpeg photo.heic --out photo.jpg` |
| `exceeds limit` · `QRS-002` or `QRS-003` | The image is larger than 10,000 pixels a side or 64 million pixels in all | Make it smaller, or raise the limits for files you trust |
| `buffer length … does not match expected …` · `QRS-004` | A camera frame in RGB or BGR, or with padding at the end of each row | Send exactly `width * height * 4` bytes, in RGBA order |
| ``unknown symbology `qrcode` `` · `QRS-006` | The format names are the ones a report uses | Write `qr_code`. The message lists every name |
| Fewer codes than you see, and `trace.budget_exhausted` is `true` | The time limit ended the search first | Give more time: `--budget-ms 0`, `budgetMs: 0` in JavaScript, `budget_ms=0` in Python |
| Nothing found in a photo where you see a code | The code is too small, blurred, cut, or printed without its white margin | Take the photo closer. The guide has a page for [a code that does not scan](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/fix-a-code/code-not-scanning) |

Still stuck? [Open an issue](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues/new/choose) with the picture and the version you use.

## Questions

**Does it work offline, and where do my images go?** The scanner runs in your program, on your device. It opens no
connection and sends no image. Only the installation needs the network.

**Can it read several codes in one image?** Yes. One scan looks for every supported format and returns every code it
finds, with its position. You can also name the formats you expect, and the scan then looks for nothing else.

**Can it read a QR code with a logo, or a damaged one?** Often. The `full` profile takes more time on hard QR codes and uses
their error correction to recover a covered part. When too much is hidden, no reader can rebuild the text.

**How do I scan with a camera?** In a web page, the browser package drives the camera ([Camera scanning](#camera-scanning)). In a
native program, take the frames with the camera library of your platform and pass their RGBA pixels.

**Can it read a QR code in a PDF?** Turn each page into an image first, for example with `pdftoppm -r 200 -png file.pdf page`,
then scan the images.

**Can it create a QR code or a barcode?** No, it only reads. Make one with the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator)
or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator), then scan the picture to check it.

**Is it free for a commercial product?** Yes. The source is under the MIT License and the packages that hold the engine
under `MIT AND Apache-2.0 AND ISC`. Keep the license texts that come with the package.

## Compare scanner options

The [scanner comparison](docs/comparison.mdx) puts this engine beside ZXing-C++, html5-qrcode,
Nimiq qr-scanner, jsQR and quirc: formats, interfaces and licenses, each with its source and its
date. It makes no claim about speed. Choose this scanner when you want one report in several
languages, the position of each printed copy, or a judgment of how well a QR design scans. The
[licensing guide](LICENSING.md) explains the terms of the source and of each package.

## Documentation

New to barcodes, or in a hurry? The [guide](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner) teaches the scanner with sample
pictures: [ten tutorials by language and tool](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/tutorials), [each format](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats),
[jobs such as tickets, shelves and parcels](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/use-cases) and [codes that print well](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/fix-a-code).

[Choose a runtime](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/choosing-a-surface.mdx) · [Rust API](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/) · [Node API](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/api/node.mdx) · [Python documentation](https://qrcode-barcode-scanner.readthedocs.io/) · [Python guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/api/python.mdx) · [Nuxt integration](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/nuxt-verify.mdx)

[Report types](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/bindings/report-types.d.ts) · [JSON Schema](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/spec/scan-report.schema.json) · [Specification](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/v0.16.0/spec/) · [Contributing](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/CONTRIBUTING.md) · [Release runbook](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/RELEASING.md)

<details>
<summary><strong>Build the released source</strong></summary>

The packages above come from [v0.16.0](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/v0.16.0),
separately from the code currently on `main`. Check out the release tag for
matching source:

```sh
git clone --branch v0.16.0 --depth 1 https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust.git
cd qrcode-barcode-scanner-rust
cargo build --release --locked -p qrcode-barcode-scanner-cli
```

</details>

<details>
<summary><strong>Containers, MCP, skills and other bindings</strong></summary>

The following agent integrations are published: the MCP server 0.4.4, the ClawHub skill 0.2.12 and the OpenClaw bundle 0.2.12, all on the scanner engine **0.16.0**. The Pi package 0.1.4 installs the same server and skill. The engine is `MIT AND Apache-2.0 AND ISC`.

| Integration | Published version | Install or configure |
| --- | --- | --- |
| [MCP stdio adapter](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-mcp/v/0.4.4) | 0.4.4 | [npm installation and client configuration](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/integrations/mcp) |
| [ClawHub skill](https://clawhub.ai/qrcode-ai-com/skills/qrcode-barcode-scanner) | 0.2.12 | `clawhub install qrcode-barcode-scanner --version 0.2.12` |
| [OpenClaw plugin bundle](https://clawhub.ai/qrcode-ai-com/plugins/qrcode-barcode-scanner) | 0.2.12 | `openclaw plugins install clawhub:@qrcode-ai-com/qrcode-barcode-scanner@0.2.12` |
| [Pi package](https://www.npmjs.com/package/@qrcode-ai-com/pi-qrcode-barcode-scanner) | 0.1.4 | `pi install npm:@qrcode-ai-com/pi-qrcode-barcode-scanner` |

- The [Official MCP Registry entry](https://registry.modelcontextprotocol.io/?q=qrcode-barcode-scanner) points clients to the same npm package.
- The MCP server 0.4.4 has signed npm provenance and passed fresh installs on Linux x64 with Node 22 and 24 in its [release run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/52205000530). Its `scan_file` reads the project open in the client without a setting, and each answer says when codes may be missing.
- The [0.4.4 release](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/agents-v0.4.4) carries the server and the skill 0.2.12 as files with their checksums.
- The [MCP Bundle 0.4.4](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/mcpb-v0.4.4) holds the server and its engine as one `.mcpb` file for Claude on macOS and Windows.
- The [agent plugin](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) starts the server with the skill in Claude Code, Codex, Cursor and the other coding agents its README lists.
- The [distribution guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/README.md) gives the install commands, the tested clients and the earlier versions.
- The [public GHCR image](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) ships `qrscan` 0.16.0, under `MIT AND Apache-2.0 AND ISC`, for Linux AMD64 and ARM64, on a base with no shell and no known vulnerability on the day it was built. Pull `ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0` and follow the [offline container example](distribution/docker/v0.16.0/README.md#run-the-public-image). Anonymous pulls and exact scan checks passed on [both native architectures](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/52216460824). The 0.15.0 and 0.14 images stay available, and the 0.13.0 image with an older C library; the 0.12.3, 0.12.2, 0.12.1 and 0.12.0 images stay available under the MIT License, and the 0.11.0 image under the AGPL.
- For a version-pinned install of the portable skill 0.2.12, use the [GitHub route for Codex](distribution/README.md#install-the-portable-skill-from-git-in-a-codex-project). [OpenCode setup](distribution/README.md#connect-the-published-mcp-adapter-to-opencode) uses the published npm adapter 0.4.4.
- The [Docker Hub image](https://hub.docker.com/r/thibautmelen/qrcode-ai-scanner) is a historical mirror for 0.10.0. Its pinned digest is in the [historical installation guide](distribution/README.md#docker-run-the-local-cli).
- The Flutter package [`qr_barcode_scanner`](https://pub.dev/packages/qr_barcode_scanner) is on pub.dev, under the verified publisher `qrcode-ai.com`. An app build uses a signed native library, so it needs no Rust. The [Flutter guide](docs/api/flutter.mdx) says which systems were tested.
- The Swift package `QRCodeBarcodeScanner` 0.16.0 for iOS and macOS installs with SwiftPM from [its repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift): `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")`. Its `Package.swift` pins the prebuilt xcframework of the release [`swift-v0.16.0`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/swift-v0.16.0) by its checksum. A macOS SwiftPM consumer scanned with it; a scan on an iOS simulator or device is not yet qualified. It is listed on the [Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift). See the [Swift guide](docs/api/mobile.mdx).
- The [Android package](bindings/kotlin/README.md) installs from JitPack with one Gradle line: `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")`.

</details>

## QR Code AI

QR Code AI is the product this engine was built for. Its online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner)
and [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) read a camera, a file or a pasted image in your browser, a quick
way to check a picture before you install anything. The free
[QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) and [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) do it
on iPhone and Android, without a connection.

To make the codes that you will scan, use the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator), its short form for
a web address, the [link QR code generator](https://qrcode-ai.com/en-US/qr-code-generator/link), or the
[barcode generator](https://qrcode-ai.com/en-US/barcode-generator) for EAN, UPC, Data Matrix and Code 128. The developer guides
for [QR code scanning](https://qrcode-ai.com/en-US/qr-code-scanner/sdk) and for [barcode scanning](https://qrcode-ai.com/en-US/barcode-scanner/sdk) cover
each language in turn. For a tool you already use, start from the
[QR code scanner integrations](https://qrcode-ai.com/en-US/qr-code-scanner/integrations) or the
[barcode scanner integrations](https://qrcode-ai.com/en-US/barcode-scanner/integrations).

Developed by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of [SuperNovae Studio](https://github.com/supernovae-st).

MIT for project-authored source, `MIT AND Apache-2.0 AND ISC` for the packages built from it that hold the engine; published archives retain their packaged license. [Licensing](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md)
· [Code of Conduct](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/CODE_OF_CONDUCT.md) · [Security policy](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/SECURITY.md)
· Commercial enquiries: `studio.supernovae@gmail.com`.

© SuperNovae Studio.

<details>
<summary><strong>Historical corpus observations · 13 October 2026</strong></summary>

Regenerated by `cargo run -p xtask -- corpus-report --write` · never
hand-typed. Exact results use only entries with known truth; negative samples
and frontier observations have separate counts. A held frontier is an
unlabelled blind spot, not a correct decode.

Measured on 13 October 2026 with the verified native diagnostic from
`2da72aee98c4cdbee93d789d96196262c37b99c3` (release, no LTO, 8 codegen units,
1 build job; release package overflow checks retained). These corpus observations do
not qualify shipped-package performance; trace timings are exploratory.

<!-- corpus-report:begin -->
| category | images | exact / truth | negative held / negatives | unlabelled decoded / blind / total | frontier held / gained | scan errors | avg ms (ladder-only trace.total_ms, exploratory, not a gate) |
|---|---|---|---|---|---|---|---|
| artistic | 2 | 2 / 2 | 0 / 0 | 0 / 0 / 0 | 0 / 0 | 0 | 637 |
| clean | 13 | 13 / 13 | 0 / 0 | 0 / 0 / 0 | 0 / 0 | 0 | 4 |
| degraded | 7 | 7 / 7 | 0 / 0 | 0 / 0 / 0 | 0 / 0 | 0 | 24 |
| frontier | 7 | 0 / 0 | 0 / 0 | 0 / 7 / 7 | 7 / 0 | 0 | 921 |
| symbology | 12 | 12 / 12 | 0 / 0 | 0 / 0 / 0 | 0 / 0 | 0 | 1 |
<!-- corpus-report:end -->

### External corpus observations

[`corpus-external.tsv`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/corpus-external.tsv) pins file hashes and measured
decode states. A state pin is not content truth for an unlabelled image. The
corpora themselves are not vendored: they contain third-party test images and
private production exports. The 13 October diagnostic used the same original
pixels and retained qualified truth amendments; strict complete-output results
and exploratory any-text matches are separate measures.

| corpus | observed result | scope |
|---|---|---|
| ZXing blackbox qrcode-1…6 | **169/179 strict exact**, 9 missed, 1 ambiguous | The nested qrcode-2/16 scene has incomplete truth; it is not an exact success. No blocking wrong/extra output or scan error under the qualified truth/dispositions. |
| ZXing exploratory tripwire | **170/179 any-text matches** | Per-suite 20 · 35 · 42 · 39 · 19 · 15. Historical ZXing 0° pass thresholds total 157; these are context, not a contemporary comparator ranking. |
| Production templates (15 single-symbol styles) | **15/15 decoded observations** | No qualified content truth; part of the unlabelled gallery set. |
| Full artistic gallery | **57/161 decoded**, 104 blind | Measured on 8 December; the 13 October diagnostic decoded 56. Detection observations, not exact-content successes. Six gallery images are also retained as vendored frontier fixtures. |

The complete strict run judged 381 images: 179 ZXing, 161 unlabelled gallery
and 41 vendored. All 522 external file hashes and 41 vendored inputs verified.
Vendored truth comprises 34 labelled images, 0 verified negatives and 7
unlabelled frontiers. One caught rqrr geometry panic on qrcode-6/7 is retained
in the report trace; it is not a scan error or hidden as a zero-cost sample.
Separate earlier center-logo experiments demonstrated errors-and-erasures rescue
through 30% radius on v5-H; that synthetic observation is not this corpus result
or a new comparative correctness/performance qualification.

One historical ZXing wrong label was a **truth conflict** on `qrcode-2/13.png`:
the upstream `.txt` reads "photograph", while independently executed external
ZXing-C++ and C quirc readers confirmed "photography" on original-derived
pixels. The [pinned text amendment](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/spec/corpus-truth-amendments.md#zxing-qrcode-2-13)
preserves the original image and truth hashes, uses the confirmed text in all
corpus instruments and records the historical `known_wrong` disposition as
`superseded` only when those exact inputs validate. Wrong and extra outputs
still block. This is text confirmation, not proof of ECI/FNC1 declarations or
native QR byte length; a zero correction margin alone proves neither text.

For suites 1 through 6, the historical ZXing 0° pass
thresholds 17 · 32 · 38 · 36 · 19 · 15 (`QRCodeBlackBox1…6TestCase`, 157 in all)
provide context for the observations above. Strict complete-output verdicts and
exploratory any-text matches remain separate measures.

#### Reproducing the headline numbers

Place the corpora at the repo root (layout below), then run the gate:

```
corpus-external/
├── zxing-blackbox/qrcode-{1..6}/   # zxing core/src/test/resources/blackbox · images + .txt ground truth
└── qrcode-ai/                      # qrcode-ai.com production gallery exports (private)
```

```sh
cargo run --release -p xtask -- corpus-report --external
```

A downloaded `xtask` can use `QRSCAN_REPO_ROOT=/absolute/source/checkout`
to read that checkout's manifests and vendored fixtures. The directory must
exist and both `corpus.toml` and `corpus-external.tsv` must be readable,
nonempty and valid; an invalid override exits 2. Without the variable, the
root embedded at build time remains the default. The strict oracle records
the selected checkout's Git SHA and tree state; the runner must separately
verify that the downloaded artifact belongs to that source revision.
`QRSCAN_EXTERNAL_CORPUS` (or `oracle --corpus-root`) independently selects
the external images. For example, after verifying the artifact:

```sh
QRSCAN_REPO_ROOT=/absolute/source/checkout /absolute/artifacts/xtask corpus-report
QRSCAN_REPO_ROOT=/absolute/source/checkout /absolute/artifacts/xtask oracle \
  --corpus-root /absolute/corpus-external --json /absolute/receipts/oracle.json
```

Verifies presence + sha256 of every manifested file, rescans every image
(budget-free full ladder, so no machine's speed decides a result · the
determinism contract holds per platform; scoring off), prints the
per-suite table, and exits non-zero on any divergence: a regression AND
a fresh decode of a pinned-blind image both fail, so pins are flipped
deliberately by regenerating with
`cargo run --release -p xtask -- gen-external-manifest` (~20 s) and
committing the diff. When `corpus-external/` is absent (CI checkouts) the
gate skips gracefully but loudly, printing exactly how many pins went
unverified. `scripts/batch-scan.py` and `scripts/zxing-blackbox.py` stay
as exploratory reporters.

</details>

<!-- qrscan-source-license:v1 -->

## Source license

Project-authored scanner code and documentation in this checkout are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute this source in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version. A pinned engine, adapter or bundle may therefore have different terms from this working source. Read its packaged license and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) before reuse. The source change does not replace an archive or publish a new version.

<!-- /qrscan-source-license:v1 -->
