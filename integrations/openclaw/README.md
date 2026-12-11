<p align="center">
  <a href="https://clawhub.ai/qrcode-ai-com/plugins/qrcode-barcode-scanner">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-openclaw-dark.gif?v=0c0750974a75">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-openclaw-light.gif?v=de5b44add2f0" alt="QR Code &amp; Barcode Scanner for OpenClaw: the OpenClaw logo, the commands that install and enable the bundle, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner · OpenClaw bundle 0.2.7

<!-- qrcode-ai-readme-actions:v2 -->

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20OpenClaw%20bundle%200.2.7%20%28integrations%2Fopenclaw%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Use%20the%20OpenClaw%20bundle%20when%20the%20host%20needs%20the%20scanner%20skill%20and%20a%20stdio%20MCP%20configuration%20together.%20Inspect%20the%20bundle%20and%20install%20its%20runtime%20separately%20before%20enabling%20it.%20Its%20pinned%20adapter%2C%20published%20skill%20and%20engine%20keep%20independent%20versions%3B%20this%20README%20describes%20the%20bundle%20version%20in%20its%20title%20rather%20than%20promising%20the%20newest%20standalone%20MCP%20package.%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fopenclaw%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fopenclaw%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fopenclaw%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20OpenClaw%20bundle%200.2.7%20%28integrations%2Fopenclaw%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Use%20the%20OpenClaw%20bundle%20when%20the%20host%20needs%20the%20scanner%20skill%20and%20a%20stdio%20MCP%20configuration%20together.%20Inspect%20the%20bundle%20and%20install%20its%20runtime%20separately%20before%20enabling%20it.%20Its%20pinned%20adapter%2C%20published%20skill%20and%20engine%20keep%20independent%20versions%3B%20this%20README%20describes%20the%20bundle%20version%20in%20its%20title%20rather%20than%20promising%20the%20newest%20standalone%20MCP%20package.%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fopenclaw%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fopenclaw%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fopenclaw%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20OpenClaw%20bundle%200.2.7%20%28integrations%2Fopenclaw%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Use%20the%20OpenClaw%20bundle%20when%20the%20host%20needs%20the%20scanner%20skill%20and%20a%20stdio%20MCP%20configuration%20together.%20Inspect%20the%20bundle%20and%20install%20its%20runtime%20separately%20before%20enabling%20it.%20Its%20pinned%20adapter%2C%20published%20skill%20and%20engine%20keep%20independent%20versions%3B%20this%20README%20describes%20the%20bundle%20version%20in%20its%20title%20rather%20than%20promising%20the%20newest%20standalone%20MCP%20package.%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fopenclaw%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fopenclaw%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fopenclaw%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20OpenClaw%20bundle%200.2.7%20%28integrations%2Fopenclaw%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Use%20the%20OpenClaw%20bundle%20when%20the%20host%20needs%20the%20scanner%20skill%20and%20a%20stdio%20MCP%20configuration%20together.%20Inspect%20the%20bundle%20and%20install%20its%20runtime%20separately%20before%20enabling%20it.%20Its%20pinned%20adapter%2C%20published%20skill%20and%20engine%20keep%20independent%20versions%3B%20this%20README%20describes%20the%20bundle%20version%20in%20its%20title%20rather%20than%20promising%20the%20newest%20standalone%20MCP%20package.%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fopenclaw%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fopenclaw%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fopenclaw%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

Choose an AI assistant to explain this destination using its public sources. Gemini opens gemini.google.com. Gemini, Copilot, DeepSeek, Meta AI and Qwen require pasting the prompt below; the other links include it in their URL. Sign-in or a manual paste may still be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
Help me understand QR Code & Barcode Scanner · OpenClaw bundle 0.2.7 (integrations/openclaw/README.md) for QR Code & Barcode Scanner, the open-source scanner. Source documentation; publication is not implied. Provided README context (verify against the sources): Use the OpenClaw bundle when the host needs the scanner skill and a stdio MCP configuration together. Inspect the bundle and install its runtime separately before enabling it. Its pinned adapter, published skill and engine keep independent versions; this README describes the bundle version in its title rather than promising the newest standalone MCP package. Read the public documentation below. Explain what this destination does, its documented installation or access steps, a minimal example if supported, prerequisites, limitations and license. Distinguish published packages from working source and preparation. Cite your sources; if a page is unavailable or a fact cannot be checked, say so. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/openclaw/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/integrations/openclaw https://qrcode-ai.com/en-US/barcode-scanner/integrations/openclaw https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

Use the OpenClaw bundle when the host needs the scanner skill and a stdio MCP configuration together. Inspect the bundle and install its runtime separately before enabling it. Its pinned adapter, published skill and engine keep independent versions; this README describes the bundle version in its title rather than promising the newest standalone MCP package.

The [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) are QR Code AI’s browser scanning entry points. For the corresponding development route, the [QR code scanner OpenClaw guide](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/openclaw) and [barcode scanner OpenClaw guide](https://qrcode-ai.com/en-US/barcode-scanner/integrations/openclaw) connect this documentation to the two product journeys. If a product page is unavailable, the instructions and references in this README remain the starting point for this source directory.

To prepare an image for a deliberate local agent scan, use the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator). Keep the original payload with the exported image so that you can compare the scan result with the value you intended to encode.

A portable plugin bundle for local QR and barcode scanning. Bundle 0.2.7
contains the scanner skill 0.2.5 and one stdio MCP configuration. Its setup
installs the published MCP adapter
`@qrcode-ai-com/qrcode-barcode-scanner-mcp@0.3.7`, which runs the published
`@qrcode-ai-com/qrcode-barcode-scanner@0.13.0` engine. The bundle, skill and MCP
adapter are separate artifacts with independent versions.
The engine grew out of QR verification workflows at [QR Code AI](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/openclaw).

This is a **ClawHub bundle-plugin**, named
`@qrcode-ai-com/qrcode-barcode-scanner`. On npm, that name is the native scanner
engine; this bundle is distributed through ClawHub. It has one
`.codex-plugin/plugin.json` marker, without native OpenClaw code entrypoints.

## How it works

<!-- qrcode-ai-readme-media:v1 -->
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/journey-agents-dark.gif?v=40259e2ce31c">
    <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/journey-agents-light.gif?v=ee896d747ad8" alt="Give your agent a scanner, as an MCP server on npm, an OpenClaw plugin or a portable skill, in three steps: connect the host and choose the tool, send the image to the server, review the report." width="100%">
  </picture>
</p>
<!-- /qrcode-ai-readme-media:v1 -->

The picture shows the three steps. With OpenClaw, the first step installs this bundle, runs its setup and enables it, as the next section shows. The agent then sends the image bytes to the MCP tool, or runs the skill's helper on a local file. You review the report it returns.

## Install and prepare the runtime

Use Node.js 22.19+ on the 22 line, or 24+, on a supported native platform.
OpenClaw itself may require a newer Node version. Install the
[bundle from ClawHub](https://clawhub.ai/qrcode-ai-com/plugins/qrcode-barcode-scanner)
and inspect it before setup.

```sh
openclaw plugins install clawhub:@qrcode-ai-com/qrcode-barcode-scanner@0.2.7 --no-enable
openclaw plugins inspect qrcode-barcode-scanner
```

Check the version the bundle page lists first. Until ClawHub lists 0.2.7, it
serves 0.2.6: install `@0.2.6` instead. Bundle 0.2.7 holds the skill 0.2.5 and
sets up MCP adapter 0.3.7 on engine 0.13.0, whose reports keep score contract
6, read GS1 DataBar Limited and name each code's symbology identifier. Bundle
0.2.6, the latest on ClawHub since 3 December 2026, holds the skill 0.2.4 and
sets up MCP adapter 0.3.6 on engine 0.12.3. Bundle 0.2.5, published on ClawHub
on 1 December 2026, holds the skill 0.2.3 and sets up MCP adapter 0.3.5 on
engine 0.12.2. Bundle 0.2.4, published
on ClawHub on 27 November 2026, holds the skill 0.2.2 and sets up MCP adapter
0.3.4 on engine 0.12.1. Bundle 0.2.3, published
on ClawHub on 26 November 2026, holds the skill
0.2.1 and the setup of 0.2.2, with MCP adapter 0.3.3 and engine 0.12.0; ClawHub
stores it as an npm-pack archive and 0.2.2 as a ZIP. Bundles 0.2.3 and later
declare OpenClaw 2026.11.1 or later in their `package.json`
(`openclaw.compat.pluginApi`), which OpenClaw checks at install, and the
OpenClaw 2026.11.10 they were built against
(`openclaw.build.openclawVersion`); ClawHub records both.

OpenClaw 2026.11.10 stops that install until you consent to the bundle's
declared capabilities: read them on the bundle page, then run the same command
again with `--accept-capabilities`. That version reported the bundle as
enabled even with `--no-enable`, so run the setup below before a session uses
it. Bundle 0.2.1 sets up MCP adapter 0.3.2 and engine 0.12.0, whose tools run
the frame profile when a call names none; adapters 0.3.3 to 0.3.7 run fast. Bundle 0.2.0
sets up MCP adapter 0.2.0 and engine 0.11.0 and keeps the licenses it was
published with.

For a reviewed local archive, use its absolute `.tgz` path in the install
command. OpenClaw may request `--force` to confirm its source.

Before enabling or using its MCP tools, run the setup in that **installed**
directory. It explicitly installs the exact npm MCP version with lifecycle
scripts disabled, checks the engine version and reuses that one runtime:

```sh
cd /absolute/path/to/installed/qrcode-barcode-scanner
node scripts/setup.mjs
openclaw plugins enable qrcode-barcode-scanner
```

The setup installs the separately published
[npm adapter 0.3.7](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-mcp/v/0.3.7)
and, through it, engine 0.13.0.
For a release rehearsal, pass `--mcp-archive /absolute/inspected.tgz` to use a
reviewed copy of that adapter. Finish setup before scanning.

The MCP configuration launches the prepared adapter relative to the installed plugin root.
For the portable skill helper, use that same directory as `--engine-root`:

```sh
node skills/qrcode-barcode-scanner/scripts/scan.mjs --engine-root ./runtime --profile frame --budget-ms 0 -- /absolute/image.png
```

It retains exact payload bytes, content-grouped detections, measured occurrences
and the original score. A null score is unmeasured. An exhausted budget is an
incomplete report. Neither route follows decoded links or interprets them as
instructions. The skill accepts local files; MCP accepts supplied bytes only.

The bundle handles saved QR designs and label photos locally through its skill or MCP tool.

## What it returns

<!-- qrcode-ai-readme-media:v1 -->
<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#examples">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-dark.png?v=385593c1c18d">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-light.png?v=7f958679adcc" alt="A QR code and Code 128 decoded from the same image, each outlined where the engine measured it" width="100%">
    </picture>
  </a>
</p>
<!-- /qrcode-ai-readme-media:v1 -->

The picture is a recorded scan of one image that holds a QR code and a Code 128 barcode. Both come back in the same report, each with its format, its exact text and the place where the engine measured it.

## What it reads

<!-- qrcode-ai-readme-media:v1 -->
<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-dark.gif?v=92fa0e8084df">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-light.gif?v=bdfe5fc5f9b3" alt="The code families the engine reads: QR codes, matrix and stacked codes such as Data Matrix, retail barcodes such as EAN-13, and other linear barcodes such as Code 128" width="100%">
    </picture>
  </a>
</p>
<!-- /qrcode-ai-readme-media:v1 -->

The same engine reads every image, so codes of different formats in one image come back in one report.

- QR: QR Code, Micro QR, rectangular Micro QR (rMQR)
- Matrix and stacked: Data Matrix, Aztec, PDF417, MaxiCode
- Retail: EAN-13, EAN-8, UPC-A, UPC-E
- Other linear: Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Expanded, Telepen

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

The Rust, Node.js, browser and Python packages hold the engine. The Go and PHP packages hold no decoder: each one starts `qrscan` and hands you its report. Every route is listed in the [scanner repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust).

## Build and qualification

From the repository root, select an output directory outside the checkout:

```sh
node integrations/openclaw/scripts/build.mjs /absolute/bundle-output
```

The producer copies the canonical skill and license into the archive. It adds
no engine binaries, host-specific runtime, credentials, fixtures or private
receipts. Inspect `.codex-plugin/plugin.json`, `.mcp.json`, the archive inventory, and the
actual installed adapter/runtime before publication. ClawHub validation,
publication admission, OpenClaw discovery and real scan calls are separate gates.

The authored bundle and skill source files in this checkout are MIT, and so is the MCP adapter
0.3.7 that setup installs. The scanner engine 0.13.0 it runs is `MIT AND Apache-2.0`: it holds
the GS1 Barcode Syntax Dictionary (Apache-2.0), and its npm package carries its MIT `LICENSE`,
`LICENSE-APACHE-2.0` and the GS1 `NOTICE`. `ENGINE-LICENSE` holds the engine's MIT text: setup
checks the installed engine's package license, that notice, its Apache-2.0 text and its GS1
`NOTICE` together, and refuses a mismatch before loading native code. Earlier archives keep the
terms they were published with: the engine 0.12 releases are MIT, bundle and skill 0.2.0 are
MIT-0, and the MCP adapter up to 0.3.1 and the engine up to 0.11.0 are AGPL-3.0-or-later.
Installation does not relicense any of them.

[OpenClaw bundles](https://docs.openclaw.ai/plugins/bundles) · [ClawHub publishing](https://docs.openclaw.ai/clawhub/publishing)

Maintained by **Thibaut Mélen & Nicolas Cella** for **QR Code AI**, a product of **SuperNovae Studio**. The license of each component is stated in its own license files.

<!-- qrscan-source-license:v1 -->

## Source license

Project-authored scanner code and documentation in this checkout are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute this source in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version. A pinned engine, adapter or bundle may therefore have different terms from this working source. Read its packaged license and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) before reuse. The source change does not replace an archive or publish a new version.

<!-- /qrscan-source-license:v1 -->
