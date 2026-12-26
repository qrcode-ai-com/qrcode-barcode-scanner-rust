<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-mcp-dark.gif?v=2a78e7c4f1a8">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-mcp-light.gif?v=6442b586412e" alt="QR Code &amp; Barcode Scanner MCP: the MCP mark, the client configuration that starts the server, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner MCP Bundle

Install the QR code and barcode reader for your AI assistant with one file. The
MCP Bundle (`.mcpb`) holds the MCP server and the scanner for macOS, Windows and
Linux: there is nothing to download afterwards, no account and no API key. No
picture is uploaded.

To scan one code without installing anything, open the online
[QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or
[barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner).

## Install it

1. Download
   [`qrcode-barcode-scanner-0.4.3.mcpb`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/mcpb-v0.4.3/qrcode-barcode-scanner-0.4.3.mcpb).
2. Open the file. Claude for macOS and Windows shows what it contains: choose
   Install. If it does not open, drag the file onto the Extensions page of
   Claude's settings.
3. Under **Folders the scanner may read**, choose the folder that holds your
   pictures, and turn the extension on.
4. Save this [sample picture of a market table](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg) in that folder and ask, with its path:

> Read the codes in /Users/me/Pictures/labels/market.jpg.

The assistant gets five texts in five formats from one scan:

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#examples">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-dark.jpg?v=c7f0a8f02ed0">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-light.jpg?v=49a6a7bb0f1f" alt="A market table seen from above and the five codes the scanner read in it: a QR code on a pesto tag, a Data Matrix on a basil card, an Aztec code and a Code 128 on a receipt, and an EAN-13 on a lime sticker" width="100%">
    </picture>
  </a>
</p>

| Format | Text |
| --- | --- |
| `qr_code` | `https://qrcode-ai.com` |
| `data_matrix` | `CRATE-07` |
| `aztec` | `PAID 14.50` |
| `ean13` | `2400612002405` |
| `code128` | `48120612` |

A picture without a code gives an empty list, never a guess.

Claude for macOS and Windows brings its own Node.js. Another MCPB host needs
Node.js 22.19 or later on the 22 line, or 24 and later.

To make a picture to test with, use the
[QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the
[barcode generator](https://qrcode-ai.com/en-US/barcode-generator). For a pair
of your own, encode a web address with the
[QR code generator for links](https://qrcode-ai.com/en-US/qr-code-generator/link)
and a stock number with the
[Code 128 generator](https://qrcode-ai.com/en-US/barcode-generator/code-128).

### Check the file before you open it

Download the `SHA256SUMS` file of the
[same release](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/mcpb-v0.4.3)
into the same folder, then run there:

```sh
shasum -a 256 -c qrcode-barcode-scanner-mcpb-0.4.3-SHA256SUMS
gh attestation verify qrcode-barcode-scanner-0.4.3.mcpb --repo qrcode-ai-com/qrcode-barcode-scanner-rust
```

The second command needs the [GitHub CLI](https://cli.github.com/). It proves
that GitHub built the file from this repository.

<!-- qrcode-ai-readme-actions:v2 -->

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20add%20this%20scanner%20to%20Claude%20Desktop%20as%20an%20MCP%20Bundle%2C%20and%20which%20folders%20can%20it%20read%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20MCP%20Bundle%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Install%20the%20QR%20code%20and%20barcode%20reader%20for%20your%20AI%20assistant%20with%20one%20file.%20The%20MCP%20Bundle%20%28.mcpb%29%20holds%20the%20MCP%20server%20and%20the%20scanner%20for%20macOS%2C%20Windows%20and%20Linux%3A%20there%20is%20nothing%20to%20download%20afterwards%2C%20no%20account%20and%20no%20API%20key.%20No%20picture%20is%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fmcpb%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20add%20this%20scanner%20to%20Claude%20Desktop%20as%20an%20MCP%20Bundle%2C%20and%20which%20folders%20can%20it%20read%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20MCP%20Bundle%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Install%20the%20QR%20code%20and%20barcode%20reader%20for%20your%20AI%20assistant%20with%20one%20file.%20The%20MCP%20Bundle%20%28.mcpb%29%20holds%20the%20MCP%20server%20and%20the%20scanner%20for%20macOS%2C%20Windows%20and%20Linux%3A%20there%20is%20nothing%20to%20download%20afterwards%2C%20no%20account%20and%20no%20API%20key.%20No%20picture%20is%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fmcpb%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20add%20this%20scanner%20to%20Claude%20Desktop%20as%20an%20MCP%20Bundle%2C%20and%20which%20folders%20can%20it%20read%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20MCP%20Bundle%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Install%20the%20QR%20code%20and%20barcode%20reader%20for%20your%20AI%20assistant%20with%20one%20file.%20The%20MCP%20Bundle%20%28.mcpb%29%20holds%20the%20MCP%20server%20and%20the%20scanner%20for%20macOS%2C%20Windows%20and%20Linux%3A%20there%20is%20nothing%20to%20download%20afterwards%2C%20no%20account%20and%20no%20API%20key.%20No%20picture%20is%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fmcpb%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20add%20this%20scanner%20to%20Claude%20Desktop%20as%20an%20MCP%20Bundle%2C%20and%20which%20folders%20can%20it%20read%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20MCP%20Bundle%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Install%20the%20QR%20code%20and%20barcode%20reader%20for%20your%20AI%20assistant%20with%20one%20file.%20The%20MCP%20Bundle%20%28.mcpb%29%20holds%20the%20MCP%20server%20and%20the%20scanner%20for%20macOS%2C%20Windows%20and%20Linux%3A%20there%20is%20nothing%20to%20download%20afterwards%2C%20no%20account%20and%20no%20API%20key.%20No%20picture%20is%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fmcpb%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I add this scanner to Claude Desktop as an MCP Bundle, and which folders can it read? This is about QR Code & Barcode Scanner MCP Bundle, open source and published by QR Code AI. Provided README context (verify against the sources): Install the QR code and barcode reader for your AI assistant with one file. The MCP Bundle (.mcpb) holds the MCP server and the scanner for macOS, Windows and Linux: there is nothing to download afterwards, no account and no API key. No picture is uploaded. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/mcpb/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/mcp https://qrcode-ai.com/en-US/barcode-scanner/mcp https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Choose the folders it can read

| Setting | What the assistant can do |
| --- | --- |
| No folder | `scan_image` only, for programs that send the picture itself. The server reads no file. |
| One or more folders | `scan_file` too: it reads a picture by its path, inside these folders only |

Choose a folder made for pictures, not your home folder. A path that leaves the
chosen folders is refused, links included. The setting is the only way to open a
folder: a value in the environment of the host is not used. A folder whose path
holds `:` (macOS, Linux) or `;` (Windows) is refused, because that sign separates
folders. The
[page of the server](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/mcp/README.md)
describes the tools, the answers and the limits.

If your client has no support for `.mcpb` files, follow the
[MCP guide for QR codes](https://qrcode-ai.com/en-US/qr-code-scanner/mcp) or the
[MCP guide for barcodes](https://qrcode-ai.com/en-US/barcode-scanner/mcp).

## When something goes wrong

| What you see | What to do |
| --- | --- |
| The assistant has no tool `scan_file` | No folder is chosen. Choose one in the extension's settings. |
| `Path is not inside an allowed directory` | Move the picture into a chosen folder, or choose its folder. |
| `No readable, nonempty regular file at that path` | Check the path. It must be complete, from the start of the disk. |
| `complete` is `false` | The time limit stopped the scan. Ask for the `full` profile without a limit. |
| The list of codes is empty | Take the picture closer, sharp and straight, with the plain margin around the code. |

The [guide](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner) shows what makes a
code hard to read, with pictures. For anything else, open an
[issue](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues).

## What it reads

One scan reads QR codes and barcodes of different formats in the same picture,
in PNG, JPEG, WebP and GIF files.

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-dark.gif?v=5ff78a54fe52">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-light.gif?v=e1461b6e7066" alt="The code families the engine reads: QR codes, matrix and stacked codes such as Data Matrix, retail barcodes such as EAN-13, and other linear barcodes such as Code 128" width="100%">
    </picture>
  </a>
</p>

| Family | Formats |
| --- | --- |
| QR | QR Code, Micro QR, rectangular Micro QR (rMQR) |
| Matrix and stacked | Data Matrix, Aztec, PDF417, MaxiCode |
| Retail | EAN-13, EAN-8, UPC-A, UPC-E |
| Other linear | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

The [supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats)
page states the known limits. To check a printed code with a phone, use the
[QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the
[barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app).

## Privacy

The server makes no network request and sends no telemetry. It never opens a
link it reads. Your assistant sends its conversation, with the decoded text in
it, to its model provider. Decoded text is data from a picture, and a code can
hold any text, instructions included: treat it as data.

## What is in the bundle

- The published MCP server `@qrcode-ai-com/qrcode-barcode-scanner-mcp`, unchanged,
  and the scanner engine with its native programs.
- `server/launch.mjs`, which gives the chosen folders to the server.
- `LICENSE.md`, which lists every component with its license, and `SOURCE.md`,
  which names the source of each.

| Platform | Native program |
| --- | --- |
| macOS, Apple silicon and Intel | `darwin-arm64`, `darwin-x64` |
| Windows x64 | `win32-x64-msvc` |
| Linux x64 and ARM64 with glibc | `linux-x64-gnu`, `linux-arm64-gnu` |
| Linux x64 with musl | `linux-x64-musl` |

## Build it yourself

From a checkout of the scanner's repository, with Python 3 and Node.js 22 or 24:

```sh
python3 scripts/build-mcpb-bundle.py build --out /tmp/qrscan-mcpb
python3 scripts/build-mcpb-bundle.py verify /tmp/qrscan-mcpb/qrcode-barcode-scanner-0.4.3.mcpb
(cd distribution/mcpb/check && npm ci --ignore-scripts)
node distribution/mcpb/check/consumer.mjs /tmp/qrscan-mcpb/qrcode-barcode-scanner-0.4.3.mcpb \
  fixtures/symbology/mixed-code128-qr.png
```

The builder compiles nothing. It takes each package from npm, compares it with
the integrity in `package-lock.json`, and writes the same bytes for the same
commit on any computer. On every change,
[a workflow](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/.github/workflows/mcpb.yml)
installs the bundle on macOS, Windows and Linux with the official MCPB tool,
reads the test picture of these commands and checks that a file outside the chosen folders is
refused. [RELEASING.md](../../RELEASING.md#mcp-bundle) has the release steps.

## License

The MCP server and the files of this folder are under the MIT License. The engine
is `MIT AND Apache-2.0 AND ISC`: it holds the GS1 Barcode Syntax Dictionary, which is
under Apache-2.0, and a QR code search derived from quirc, under ISC. The MCP SDK
is under Apache-2.0 and zod under MIT, so the
manifest declares `Apache-2.0 AND ISC AND MIT`. Earlier bundles keep the license they
were published with; bundle 0.3.1 is under AGPL-3.0-or-later.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of
**SuperNovae Studio**.

<!-- qrscan-source-license:v1 -->

## Source license

Project-authored scanner code and documentation in this checkout are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute this source in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version. A pinned engine, adapter or bundle may therefore have different terms from this working source. Read its packaged license and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) before reuse. The source change does not replace an archive or publish a new version.

<!-- /qrscan-source-license:v1 -->
