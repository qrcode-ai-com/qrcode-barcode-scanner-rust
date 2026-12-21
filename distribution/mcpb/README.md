<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-mcp-dark.gif?v=b585c4a58dad">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-mcp-light.gif?v=6bc9fb70ba28" alt="QR Code &amp; Barcode Scanner MCP: the MCP mark, the client configuration that starts the server, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner MCP Bundle

<!-- qrcode-ai-readme-actions:v2 -->

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20MCP%20Bundle%20%28distribution%2Fmcpb%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20folder%20builds%20the%20MCP%20Bundle%20of%20the%20QR%20Code%20%26%20Barcode%20Scanner%20MCP%20server%2C%20version%200.3.7%3A%20one%20.mcpb%20file%20that%20Claude%20for%20macOS%20and%20Windows%2C%20and%20other%20MCPB%20hosts%2C%20install%20in%20one%20step.%20The%20bundle%20holds%20the%20published%20npm%20package%20%40qrcode-ai-com%2Fqrcode-barcode-scanner-mcp%400.3.7%2C%20the%20scanner%20engine%200.13.0%20%28MIT%20AND%20Apache-2.0%29%20and%20its%20six%20native%20packages%2C%20so%20the%20server%20starts%20and%20scans%20with%20no%20network%20and%20no%20install%20command.%20Nothing%20is%20compiled%3A%20scripts%2Fbuild-mcpb-bundle.py%20takes%20each%20package%20from%20%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fmcpb%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20MCP%20Bundle%20%28distribution%2Fmcpb%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20folder%20builds%20the%20MCP%20Bundle%20of%20the%20QR%20Code%20%26%20Barcode%20Scanner%20MCP%20server%2C%20version%200.3.7%3A%20one%20.mcpb%20file%20that%20Claude%20for%20macOS%20and%20Windows%2C%20and%20other%20MCPB%20hosts%2C%20install%20in%20one%20step.%20The%20bundle%20holds%20the%20published%20npm%20package%20%40qrcode-ai-com%2Fqrcode-barcode-scanner-mcp%400.3.7%2C%20the%20scanner%20engine%200.13.0%20%28MIT%20AND%20Apache-2.0%29%20and%20its%20six%20native%20packages%2C%20so%20the%20server%20starts%20and%20scans%20with%20no%20network%20and%20no%20install%20command.%20Nothing%20is%20compiled%3A%20scripts%2Fbuild-mcpb-bundle.py%20takes%20each%20package%20from%20%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fmcpb%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20MCP%20Bundle%20%28distribution%2Fmcpb%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20folder%20builds%20the%20MCP%20Bundle%20of%20the%20QR%20Code%20%26%20Barcode%20Scanner%20MCP%20server%2C%20version%200.3.7%3A%20one%20.mcpb%20file%20that%20Claude%20for%20macOS%20and%20Windows%2C%20and%20other%20MCPB%20hosts%2C%20install%20in%20one%20step.%20The%20bundle%20holds%20the%20published%20npm%20package%20%40qrcode-ai-com%2Fqrcode-barcode-scanner-mcp%400.3.7%2C%20the%20scanner%20engine%200.13.0%20%28MIT%20AND%20Apache-2.0%29%20and%20its%20six%20native%20packages%2C%20so%20the%20server%20starts%20and%20scans%20with%20no%20network%20and%20no%20install%20command.%20Nothing%20is%20compiled%3A%20scripts%2Fbuild-mcpb-bundle.py%20takes%20each%20package%20from%20%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fmcpb%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20MCP%20Bundle%20%28distribution%2Fmcpb%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20folder%20builds%20the%20MCP%20Bundle%20of%20the%20QR%20Code%20%26%20Barcode%20Scanner%20MCP%20server%2C%20version%200.3.7%3A%20one%20.mcpb%20file%20that%20Claude%20for%20macOS%20and%20Windows%2C%20and%20other%20MCPB%20hosts%2C%20install%20in%20one%20step.%20The%20bundle%20holds%20the%20published%20npm%20package%20%40qrcode-ai-com%2Fqrcode-barcode-scanner-mcp%400.3.7%2C%20the%20scanner%20engine%200.13.0%20%28MIT%20AND%20Apache-2.0%29%20and%20its%20six%20native%20packages%2C%20so%20the%20server%20starts%20and%20scans%20with%20no%20network%20and%20no%20install%20command.%20Nothing%20is%20compiled%3A%20scripts%2Fbuild-mcpb-bundle.py%20takes%20each%20package%20from%20%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fmcpb%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

Choose an AI assistant to explain this destination using its public sources. Gemini opens gemini.google.com. Gemini, Copilot, DeepSeek, Meta AI and Qwen require pasting the prompt below; the other links include it in their URL. Sign-in or a manual paste may still be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
Help me understand QR Code & Barcode Scanner MCP Bundle (distribution/mcpb/README.md) for QR Code & Barcode Scanner, the open-source scanner. Source documentation; publication is not implied. Provided README context (verify against the sources): This folder builds the MCP Bundle of the QR Code & Barcode Scanner MCP server, version 0.3.7: one .mcpb file that Claude for macOS and Windows, and other MCPB hosts, install in one step. The bundle holds the published npm package @qrcode-ai-com/qrcode-barcode-scanner-mcp@0.3.7, the scanner engine 0.13.0 (MIT AND Apache-2.0) and its six native packages, so the server starts and scans with no network and no install command. Nothing is compiled: scripts/build-mcpb-bundle.py takes each package from  Read the public documentation below. Explain what this destination does, its documented installation or access steps, a minimal example if supported, prerequisites, limitations and license. Distinguish published packages from working source and preparation. Cite your sources; if a page is unavailable or a fact cannot be checked, say so. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/mcpb/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/mcp https://qrcode-ai.com/en-US/barcode-scanner/mcp https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

Install the QR code and barcode reader for your AI assistant with one file. The
MCP Bundle (`.mcpb`) holds the MCP server and the scanner for macOS, Windows and
Linux: there is nothing to download afterwards, no account and no API key. No
picture is uploaded.

To scan one code without installing anything, open the online
[QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or
[barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner).

## Install it

1. Download
   [`qrcode-barcode-scanner-0.3.7.mcpb`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/mcpb-v0.3.7/qrcode-barcode-scanner-0.3.7.mcpb).
2. Open the file. Claude for macOS and Windows shows what it contains: choose
   Install. If it does not open, drag the file onto the Extensions page of
   Claude's settings.
3. Under **Folders the scanner may read**, choose the folder that holds your
   pictures, and turn the extension on.
4. Ask, with the path of a picture:

> Read the codes in /Users/me/Pictures/labels/label.png.

For a picture with one QR code and one Code 128 barcode, the assistant gets
`https://qrc-ai.com/76xMa` and `STOCK-4827` from one scan.

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#examples">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-dark.png?v=385593c1c18d">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-light.png?v=7f958679adcc" alt="A QR code and Code 128 decoded from the same image, each outlined where the engine measured it" width="100%">
    </picture>
  </a>
</p>

Claude for macOS and Windows brings its own Node.js. Another MCPB host needs
Node.js 22.19 or later on the 22 line, or 24 and later.

To make a picture to test with, use the
[QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the
[barcode generator](https://qrcode-ai.com/en-US/barcode-generator). For a pair
like the one above, encode a web address with the
[QR code generator for links](https://qrcode-ai.com/en-US/qr-code-generator/link)
and a stock number with the
[Code 128 generator](https://qrcode-ai.com/en-US/barcode-generator/code-128).

### Check the file before you open it

Download the `SHA256SUMS` file of the
[same release](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/mcpb-v0.3.7)
into the same folder, then run there:

```sh
shasum -a 256 -c qrcode-barcode-scanner-mcpb-0.3.7-SHA256SUMS
gh attestation verify qrcode-barcode-scanner-0.3.7.mcpb --repo qrcode-ai-com/qrcode-barcode-scanner-rust
```

The second command needs the [GitHub CLI](https://cli.github.com/). It proves
that GitHub built the file from this repository.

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

## What it reads

One scan reads QR codes and barcodes of different formats in the same picture,
in PNG, JPEG, WebP and GIF files.

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-dark.gif?v=92fa0e8084df">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-light.gif?v=bdfe5fc5f9b3" alt="The code families the engine reads: QR codes, matrix and stacked codes such as Data Matrix, retail barcodes such as EAN-13, and other linear barcodes such as Code 128" width="100%">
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
python3 scripts/build-mcpb-bundle.py verify /tmp/qrscan-mcpb/qrcode-barcode-scanner-0.3.7.mcpb
(cd distribution/mcpb/check && npm ci --ignore-scripts)
node distribution/mcpb/check/consumer.mjs /tmp/qrscan-mcpb/qrcode-barcode-scanner-0.3.7.mcpb \
  fixtures/symbology/mixed-code128-qr.png
```

The builder compiles nothing. It takes each package from npm, compares it with
the integrity in `package-lock.json`, and writes the same bytes for the same
commit on any computer. On every change,
[a workflow](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/.github/workflows/mcpb.yml)
installs the bundle on macOS, Windows and Linux with the official MCPB tool,
reads the test picture above and checks that a file outside the chosen folders is
refused. [RELEASING.md](../../RELEASING.md#mcp-bundle) has the release steps.

## License

The MCP server and the files of this folder are under the MIT License. The engine
is `MIT AND Apache-2.0`: it holds the GS1 Barcode Syntax Dictionary, which is
under Apache-2.0. The MCP SDK is under Apache-2.0 and zod under MIT, so the
manifest declares `Apache-2.0 AND MIT`. Earlier bundles keep the license they
were published with; bundle 0.3.1 is under AGPL-3.0-or-later.

Maintained by **Thibaut Mélen & Nicolas Cella** for **QR Code AI**, a product of
**SuperNovae Studio**.

<!-- qrscan-source-license:v1 -->

## Source license

Project-authored scanner code and documentation in this checkout are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute this source in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version. A pinned engine, adapter or bundle may therefore have different terms from this working source. Read its packaged license and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) before reuse. The source change does not replace an archive or publish a new version.

<!-- /qrscan-source-license:v1 -->
