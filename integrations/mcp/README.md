<p align="center">
  <a href="https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-mcp">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-mcp-dark.gif?v=b585c4a58dad">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-mcp-light.gif?v=6bc9fb70ba28" alt="QR Code &amp; Barcode Scanner MCP: the MCP mark, the client configuration that starts the server, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner MCP

<!-- qrcode-ai-readme-actions:v2 -->

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20MCP%20%28integrations%2Fmcp%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20QR%20Code%20%26%20Barcode%20Scanner%20MCP%20gives%20MCP%20clients%20a%20local%20tool%20for%20reading%20QR%20codes%2C%20product%20barcodes%20and%20supported%20matrix%20codes%20from%20images.%20It%20connects%20inventory%20workflows%2C%20label%20checks%20and%20QR%20design%20reviews%20to%20the%20same%20open-source%20scanner%20engine%20used%20by%20the%20project%27s%20native%20packages.%20The%20adapter%20returns%20the%20engine%27s%20structured%20JSON%20report%2C%20including%20exact%20encoded%20payload%20bytes%2C%20detected%20formats%20and%20QR%20scannability%20diagnostics%20when%20requested.%20No%20model%20API%20key%20or%20hosted%20scanner%20service%20is%20require%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fmcp%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20MCP%20%28integrations%2Fmcp%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20QR%20Code%20%26%20Barcode%20Scanner%20MCP%20gives%20MCP%20clients%20a%20local%20tool%20for%20reading%20QR%20codes%2C%20product%20barcodes%20and%20supported%20matrix%20codes%20from%20images.%20It%20connects%20inventory%20workflows%2C%20label%20checks%20and%20QR%20design%20reviews%20to%20the%20same%20open-source%20scanner%20engine%20used%20by%20the%20project%27s%20native%20packages.%20The%20adapter%20returns%20the%20engine%27s%20structured%20JSON%20report%2C%20including%20exact%20encoded%20payload%20bytes%2C%20detected%20formats%20and%20QR%20scannability%20diagnostics%20when%20requested.%20No%20model%20API%20key%20or%20hosted%20scanner%20service%20is%20require%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fmcp%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20MCP%20%28integrations%2Fmcp%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20QR%20Code%20%26%20Barcode%20Scanner%20MCP%20gives%20MCP%20clients%20a%20local%20tool%20for%20reading%20QR%20codes%2C%20product%20barcodes%20and%20supported%20matrix%20codes%20from%20images.%20It%20connects%20inventory%20workflows%2C%20label%20checks%20and%20QR%20design%20reviews%20to%20the%20same%20open-source%20scanner%20engine%20used%20by%20the%20project%27s%20native%20packages.%20The%20adapter%20returns%20the%20engine%27s%20structured%20JSON%20report%2C%20including%20exact%20encoded%20payload%20bytes%2C%20detected%20formats%20and%20QR%20scannability%20diagnostics%20when%20requested.%20No%20model%20API%20key%20or%20hosted%20scanner%20service%20is%20require%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fmcp%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20MCP%20%28integrations%2Fmcp%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20QR%20Code%20%26%20Barcode%20Scanner%20MCP%20gives%20MCP%20clients%20a%20local%20tool%20for%20reading%20QR%20codes%2C%20product%20barcodes%20and%20supported%20matrix%20codes%20from%20images.%20It%20connects%20inventory%20workflows%2C%20label%20checks%20and%20QR%20design%20reviews%20to%20the%20same%20open-source%20scanner%20engine%20used%20by%20the%20project%27s%20native%20packages.%20The%20adapter%20returns%20the%20engine%27s%20structured%20JSON%20report%2C%20including%20exact%20encoded%20payload%20bytes%2C%20detected%20formats%20and%20QR%20scannability%20diagnostics%20when%20requested.%20No%20model%20API%20key%20or%20hosted%20scanner%20service%20is%20require%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fmcp%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

Choose an AI assistant to explain this destination using its public sources. Gemini opens gemini.google.com. Gemini, Copilot, DeepSeek, Meta AI and Qwen require pasting the prompt below; the other links include it in their URL. Sign-in or a manual paste may still be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
Help me understand QR Code & Barcode Scanner MCP (integrations/mcp/README.md) for QR Code & Barcode Scanner, the open-source scanner. Source documentation; publication is not implied. Provided README context (verify against the sources): QR Code & Barcode Scanner MCP gives MCP clients a local tool for reading QR codes, product barcodes and supported matrix codes from images. It connects inventory workflows, label checks and QR design reviews to the same open-source scanner engine used by the project's native packages. The adapter returns the engine's structured JSON report, including exact encoded payload bytes, detected formats and QR scannability diagnostics when requested. No model API key or hosted scanner service is require Read the public documentation below. Explain what this destination does, its documented installation or access steps, a minimal example if supported, prerequisites, limitations and license. Distinguish published packages from working source and preparation. Cite your sources; if a page is unavailable or a fact cannot be checked, say so. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/mcp/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/mcp https://qrcode-ai.com/en-US/barcode-scanner/mcp https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

[![Add to Cursor](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/cursor-v1.svg)](https://cursor.com/install-mcp?name=qrscan&config=eyJjb21tYW5kIjoibnB4IiwiYXJncyI6WyItLXllcyIsIi0taWdub3JlLXNjcmlwdHMiLCJAcXJjb2RlLWFpLWNvbS9xcmNvZGUtYmFyY29kZS1zY2FubmVyLW1jcEAwLjMuNyJdfQ%3D%3D)
[![Add to VS Code](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/vscode-v1.svg)](https://vscode.dev/redirect?url=vscode%3Amcp%2Finstall%3F%257B%2522name%2522%253A%2522qrscan%2522%252C%2522command%2522%253A%2522npx%2522%252C%2522args%2522%253A%255B%2522--yes%2522%252C%2522--ignore-scripts%2522%252C%2522%2540qrcode-ai-com%252Fqrcode-barcode-scanner-mcp%25400.3.7%2522%255D%257D)

Open your editor to review the pinned MCP configuration before adding it. Node.js must already be installed; local file access remains disabled by default.

<!-- /qrcode-ai-readme-actions:v2 -->

QR Code & Barcode Scanner MCP gives MCP clients a local tool for reading QR
codes, product barcodes and supported matrix codes from images. It connects
inventory workflows, label checks and QR design reviews to the same open-source
scanner engine used by the project's native packages. The adapter returns the
engine's structured JSON report, including exact encoded payload bytes, detected
formats and QR scannability diagnostics when requested. No model API key or
hosted scanner service is required to run the adapter; your MCP host supplies
its own assistant and user interface.

The project's browser entry points are the [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner)
and [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner). For this
integration, the product documentation routes are the
[QR code scanner MCP guide](https://qrcode-ai.com/en-US/qr-code-scanner/mcp)
and [barcode scanner MCP guide](https://qrcode-ai.com/en-US/barcode-scanner/mcp).
Related creation entry points are the
[QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) and
[barcode generator](https://qrcode-ai.com/en-US/barcode-generator). If a product
or guide page is unavailable, the installation, runnable example and tool
reference below remain self-contained.

Use `scan_image` when your client already holds image bytes, and
[`scan_file`](#scan-a-file-by-path-scan_file) for regular image files inside
directories explicitly allowed by the operator. File access is off by default.
Both tools of adapter 0.3.7 use the published
[`@qrcode-ai-com/qrcode-barcode-scanner` 0.13.0 engine](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner/v/0.13.0).
The adapter is under the MIT License, and that engine under `MIT AND Apache-2.0`.
The adapter, engine
and client bundles have independent versions; a change to this README does not
publish a new package.

[How it works](#how-it-works) · [Install](#install) · [Connect a client](#connect-a-client) · [First scan](#first-scan-from-nodejs) · [Tools and reports](#tool-contract) · [Formats](#what-it-reads) · [Profiles](#choose-a-profile) · [Resources](#read-the-schema-and-limits) · [Limits](#input-and-authority-limits) · [Troubleshooting](#troubleshooting) · [Upgrading](#upgrading) · [License](#license-and-maintainers)

| Component | Version | License | Purpose |
| --- | --- | --- | --- |
| MCP adapter | 0.3.7 | MIT | Local stdio transport, tool validation and read-only resources |
| Scanner engine | 0.13.0 | MIT AND Apache-2.0 | Native QR, barcode and matrix-code decoding and QR diagnostics |
| Report | Pipeline 5 · score contract 6 | MIT | The unchanged engine report and packaged JSON schema |

## How it works

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#get-started">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/journey-agents-dark.gif?v=40259e2ce31c">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/journey-agents-light.gif?v=ee896d747ad8" alt="Give your agent a scanner, as an MCP server on npm, an OpenClaw plugin or a portable skill, in three steps: connect the host and choose the tool, send the image to the server, review the report." width="100%">
    </picture>
  </a>
</p>

The picture shows the three steps of the agent route. With this adapter, your
MCP host starts the server and discovers its tools, sends image bytes to
`scan_image` or an allowed path to `scan_file`, and you review the JSON report
the engine returns. The installation, a first scan and the tool contract follow.

## Install

Use Node.js **22.19+ on the 22 line, or 24+**. The engine has six native
targets: macOS ARM64/x64, Linux GNU ARM64/x64, Linux musl x64 and Windows x64
MSVC. The adapter's own packed consumer test initially qualifies the host on
which it runs; the engine's wider qualification does not substitute for an
adapter test on each claimed target. ARMv7 and musl ARM64 are unsupported.

The release workflow installs each version in a clean project, before and
after its upload, and runs modern and legacy official SDK clients against it
on Linux x64 with Node.js 22 and 24.
See the [0.3.7 release](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/agents-v0.3.7)
for provenance and verification. Product-client integrations have separate
installed-consumer checks.

Install the exact adapter version from the public npm registry:

```sh
npm install --prefix ./qrscan-mcp-install --save-exact --ignore-scripts @qrcode-ai-com/qrcode-barcode-scanner-mcp@0.3.7
```

Version 0.3.7 moves the adapter to engine 0.13.0, which reads GS1 DataBar
Limited, states the symbology identifier of each code and checks GS1 data
against the GS1 Barcode Syntax Dictionary ([what changes](#from-036)). Its
tools, arguments, resources, limits, default profile and score contract 6 are
those of 0.3.6. If you are reading this file in the repository source rather
than in the installed package, check the
[exact npm version](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-mcp/v/0.3.7)
before using its installation command. A checked-in manifest, `server.json` or
successful build does not establish that a version has been published.

The package installs its declared dependencies explicitly. Starting the server
does not run a package manager or download missing dependencies. For a reviewed
offline archive, replace the package spec above with its absolute `.tgz` path;
installing that archive alone is not proof of registry availability.

## Connect a client

The server entry is
`qrscan-mcp-install/node_modules/@qrcode-ai-com/qrcode-barcode-scanner-mcp/src/cli.mjs`.
Use its absolute path and your absolute Node executable in a client config:

```json
{
  "mcpServers": {
    "qrscan": {
      "command": "/absolute/path/to/node",
      "args": ["/absolute/path/to/qrscan-mcp-install/node_modules/@qrcode-ai-com/qrcode-barcode-scanner-mcp/src/cli.mjs"]
    }
  }
}
```

The `mcpServers` shape is a common client convention. Use your client's current
configuration location and check that it discovers `scan_image`,
`qrscan://scan-report-schema` and `qrscan://limits`. The installed executable
also appears as `qrscan-mcp`; the explicit Node and script paths above make the
selected runtime and installed copy unambiguous.

### Start it with npx

Start the published adapter with `npx`, an exact version and no install script:

```json
{
  "mcpServers": {
    "qrscan": {
      "command": "npx",
      "args": ["--yes", "--ignore-scripts", "@qrcode-ai-com/qrcode-barcode-scanner-mcp@0.3.7"]
    }
  }
}
```

- **An exact version, never a range or `latest`.** The client runs the version
  that was qualified, and a newer one reaches it only when this entry changes.
- The first start downloads the adapter and its dependencies from npm into
  npm's cache, then runs it. Later starts reuse that copy. As with any npm
  install without a lock file, what the adapter's three pinned dependencies
  depend on is resolved when that copy is made.
- `--ignore-scripts` keeps npm from running any install script on the way.
- To run a reviewed copy that never contacts npm at start, use the installed
  form above, with absolute paths.
- To remove it, delete the entry from the client. The files npx kept are
  under `_npx` in npm's cache (`npm config get cache`).

The repository's `Destination acceptance` workflow starts the published 0.3.7
through these npx options in an empty home, on Linux with Node.js 22 and 24 and
on macOS with Node.js 24. It reads the QR code and the Code 128 through
`scan_image` in the three profiles; its three receipts for 0.3.7, with engine
0.13.0 and score contract 6, passed on 11 December 2026 in
[run 48725227336](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/48725227336),
as those for 0.3.6 did on 3 December in
[run 47021722738](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/47021722738),
those for 0.3.5 on 1 December in
[run 46632829776](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/46632829776)
and those for 0.3.4 on 27 November in
[run 46020527990](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/46020527990).
Windows is not checked: a client there may need to start `npx` through `cmd`.

The [0.3.7 release workflow](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/48690844470)
qualified its packed archive, published it through GitHub Trusted Publishing
on its tag `agents-v0.3.7` on 11 December 2026, then installed and tested the
public npm version on Linux x64 with Node.js 22 and 24. The
[0.3.6 release workflow](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/47007253191),
the
[0.3.5 release workflow](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/46627040313),
the
[0.3.4 release workflow](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/46008889466),
the
[0.3.3 release workflow](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/45601914357),
the
[0.3.2 release workflow](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/45401118512)
and the
[0.3.1 release workflow](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/43208185486)
did the same for 0.3.6, 0.3.5, 0.3.4, 0.3.3, 0.3.2 and 0.3.1. Bundles keep their own
versions until their installed-client checks pass.

This is a stdio server, with stdout reserved for JSON-RPC and diagnostics on
stderr. The SDK's `serveStdio` entry supports the **2026-07-28** protocol and
legacy initialization. No HTTP service or hosted MCP endpoint is included.
The [Official MCP Registry](https://registry.modelcontextprotocol.io/v0.1/servers/io.github.qrcode-ai-com%2Fqrcode-barcode-scanner/versions/0.3.7)
lists version 0.3.7 under `io.github.qrcode-ai-com/qrcode-barcode-scanner`
as its latest version since 11 December 2026, beside 0.3.6, 0.3.5, 0.3.4, 0.3.3, 0.3.2 and 0.3.1; a
later version joins that listing only after its own npm publication. The entry points
to the same npm package and stdio transport described here. For a
specific product client, verify tool discovery and a fixture call after
installation.

## First scan from Node.js

An MCP host can call the tools directly; you do not need an LLM to test the
adapter. This example uses the pinned official TypeScript SDK from JavaScript
and the exact package installed above. From the directory in which you ran the
installation command, enter the new consumer project and add the client:

```sh
cd qrscan-mcp-install
npm install --save-exact --ignore-scripts @modelcontextprotocol/client@2.3.1
```

Download the versioned mixed QR/Code 128 test image, or use an image of your
own. This command is for a POSIX shell; in PowerShell, use `curl.exe` in place
of `curl`:

```sh
curl --fail --location --output mixed-code128-qr.png https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/agents-v0.3.2/fixtures/symbology/mixed-code128-qr.png
```

Save the following as `scan.mjs` in `qrscan-mcp-install`. It reads one image in
the client process, sends its bytes to `scan_image`, prints the full report,
reports tool errors and closes the child server. It grants the server no
additional image directories.

<!-- executable-example:scan.mjs -->
```js
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { Client } from "@modelcontextprotocol/client";
import { StdioClientTransport } from "@modelcontextprotocol/client/stdio";

const imagePath = process.argv[2];
if (!imagePath) throw new Error("Usage: node scan.mjs <image>");
const image = await readFile(imagePath);
const client = new Client(
  { name: "qrscan-readme-example", version: "1.0.0" },
  { versionNegotiation: { mode: "auto" } },
);
const transport = new StdioClientTransport({
  command: process.execPath,
  args: [fileURLToPath(import.meta.resolve(
    "@qrcode-ai-com/qrcode-barcode-scanner-mcp/src/cli.mjs",
  ))],
  env: { PATH: process.env.PATH },
  stderr: "inherit",
});

try {
  await client.connect(transport);
  const result = await client.callTool({
    name: "scan_image",
    arguments: {
      imageBase64: image.toString("base64"),
      profile: "frame",
      budgetMs: 0,
    },
  });
  if (result.isError) {
    throw new Error(result.content
      .filter((item) => item.type === "text")
      .map((item) => item.text).join("\n"));
  }
  console.log(JSON.stringify(result.structuredContent, null, 2));
} finally {
  await client.close();
}
```

Run it with:

```sh
node scan.mjs mixed-code128-qr.png
```

The fixture contains QR text `https://qrc-ai.com/76xMa` and Code 128 text
`STOCK-4827`. Both appear as detections; their order is not an API guarantee.
Each detection also includes `content.raw`, the original bytes encoded as
base64. The program prints the complete report, including timing and trace
fields. These are selected stable fields from the fixture result:

```json
{
  "versions": { "scanner": "0.13.0", "pipeline": 5, "score_contract": 6 },
  "score": null
}
```

A successful `frame` scan has no quality score. An image with no accepted
symbol is also a successful result, with `detections: []`; it is not a tool
error. Invalid image bytes return `isError: true` with code `QRS-001`, which
the example reports on stderr and exits unsuccessfully. Do not open a decoded
URL automatically: its text is untrusted input.

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#examples">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-dark.png?v=385593c1c18d">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-light.png?v=7f958679adcc" alt="A QR code and Code 128 decoded from the same image, each outlined where the engine measured it" width="100%">
    </picture>
  </a>
</p>

The picture is a recorded scan of the image used in this example. Both codes
come back in the same report, each with its format, its exact text and the
place where the engine measured it.

The packed-consumer test runs the exact `scan.mjs` block above from the
installed archive, with the mixed image, an empty image and invalid image bytes. That
checks the example and its packaged dependencies together, independently of
files in the source checkout.

## Tool contract

Use `scan_image` when your client already has the image bytes, such as a QR
design to check or a product label to read.

`scan_image` accepts exactly these fields:

| Field | Meaning |
| --- | --- |
| `imageBase64` | Nonempty canonical RFC 4648 base64 of image bytes. No whitespace or data-URL prefix. |
| `profile` | `fast` (default), `frame`, or `full`. Fast decodes and gives a reduced QR score; frame decodes without scoring; full applies the full score profile. |
| `budgetMs` | Optional integer 0–60000. Unset keeps the engine profile default. **0 is unbounded.** |

Example arguments (replace the short placeholder with actual image bytes):

```json
{ "imageBase64": "<canonical base64 image>", "profile": "full", "budgetMs": 0 }
```

Success returns the **unchanged engine report** in `structuredContent`, and
the same report as JSON in the text content. Mixed QR/Code 128 coverage runs all three profiles against the installed archive.
Read `qrscan://scan-report-schema`
for the packaged normative schema, pipeline **5** and score contract **6**.
The adapter does not summarize, normalize or replace values:

- `content.raw` retains exact payload bytes in base64, including binary data.
- `detections: []` is a valid successful result.
- `score: null` means no published judgment; never interpret it as zero.
- Opaque images retain the engine's omitted `alpha` field.
- `trace.budget_exhausted: true` marks an incomplete report. Empty detections
  then do not prove that the image contains no QR code.
- `trace.saturation` records capacity limits; a true flag means completeness
  is unproven. Detections group content identities, and `occurrences` holds
  measured locations. Neither count proves the total symbols in an image.

Invalid images, input limits, dependency errors and a busy server return
`isError: true`. Engine errors retain their `QRS-xxx` code. Invalid base64 uses
`QRSMCP_BASE64`, oversize bytes `QRSMCP_INPUT_LIMIT`, and a saturated concurrency
limit `QRSMCP_BUSY`. Unknown fields and unsupported options are rejected.

### Scan a file by path: `scan_file`

An agent rarely holds image bytes: it holds a path, and a real image is too
long to write out as a base64 argument. `scan_file` reads the file itself.
It ships since **adapter 0.3.1**; the 0.2.1 package has `scan_image` only.

The tool is **off by default**. It exists only when the operator who starts
the server names the directories it may read:

```json
{
  "mcpServers": {
    "qrscan": {
      "command": "/absolute/path/to/node",
      "args": ["/absolute/path/to/qrscan-mcp-install/node_modules/@qrcode-ai-com/qrcode-barcode-scanner-mcp/src/cli.mjs"],
      "env": { "QRSCAN_MCP_ALLOWED_DIRECTORIES": "/absolute/path/to/images" }
    }
  }
}
```

Several directories are separated like `PATH`: `:` on macOS and Linux, `;` on
Windows. With the variable unset, a client sees the same bytes-only server as
before, and `scan_file` is not listed.

| Field | Meaning |
| --- | --- |
| `path` | Absolute path of one image file inside an allowed directory, at most 4096 characters. |
| `profile` | Same as `scan_image`. |
| `budgetMs` | Same as `scan_image`. |

```json
{ "path": "/absolute/path/to/images/label.png", "profile": "full", "budgetMs": 0 }
```

The result is the same unchanged engine report as `scan_image` gives for the
same bytes. Both tools share the byte, pixel and concurrency limits. A refusal
returns `isError: true` with one of these codes:

| Code | When |
| --- | --- |
| `QRSMCP_PATH` | The path is relative, holds a NUL character or is too long. |
| `QRSMCP_PATH_DENIED` | The path does not lead inside an allowed directory. The answer is the same whether the file exists or not. |
| `QRSMCP_FILE` | Inside an allowed directory, but missing, empty, a directory, a pipe or another non-regular file, or changed while it was read. |
| `QRSMCP_INPUT_LIMIT` | The file is larger than the byte limit. |

## What it reads

The adapter holds no decoder: both tools hand the image to the engine, so they
read what engine 0.13.0 reads. Codes of different formats in the same image
come back in one report.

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

The engine's
[supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats)
section states the known limits.

## Choose a profile

| Profile | Use | Reading the result |
| --- | --- | --- |
| `fast` | The adapter default since 0.3.3. Decode with the engine's reduced QR assessment, under an 800 ms default budget. | Read the returned score and trace; a score may remain unmeasured. |
| `frame` | Decode without the QR scoring pass, under the 80 ms default budget of a camera frame. | `score` is `null`. |
| `full` | Request the full QR assessment profile, under a 4000 ms default budget. | QR diagnostics depend on what the engine actually measured. |

Up to 0.3.2 the default was `frame`. Its budget is sized for one camera frame
among many: when the first, downscaled stage alone takes longer, as on a busy
machine, the deadline stops the scan before the full-resolution stage, and a
barcode only that stage reads is missing from a report marked
`trace.budget_exhausted: true`. Name `frame` explicitly for frame-rate scanning
where the next frame retries.

`budgetMs` is optional. Omitting it keeps the engine profile default; `0`
requests an unbounded scan. A positive value is a cooperative profile budget,
not a wall-clock timeout. If `trace.budget_exhausted` is true, the report is
incomplete. Neither an empty detection list nor an absent score then proves
that the image contains no readable code. Any true flag inside
`trace.saturation` likewise indicates incomplete coverage. Preserve its
`reads`, `detections` and `occurrences` values separately when presenting results.

QR diagnostics describe this engine's image analysis. Other barcode formats
do not acquire QR-only error-correction or quality fields, and the report is
not a certified physical print-quality measurement. There is no cross-scanner
accuracy or speed ranking established by this README; package qualification
uses the named fixtures and runtime checks below.

## Read the schema and limits

The server exposes two read-only MCP resources. Use `listResources()` to
discover them and `readResource({ uri })` in the official JavaScript client:

| URI | Content |
| --- | --- |
| `qrscan://scan-report-schema` | The JSON Schema bundled with the pinned engine report. |
| `qrscan://limits` | Active byte/pixel/concurrency limits and the operator's allowed directories, if any. |

Read the limits before forwarding large images. Resource availability is not
a grant to browse the filesystem; `scan_file` still has to be explicitly
enabled. A resource read is separate from a scan and does not establish that
an image was accepted.

## Input and authority limits

By default the adapter accepts **bytes only**: no filesystem path, URL fetch,
image download, network endpoint, clipboard access or automatic QR-link
following. It never writes images/reports to disk. The packaged schema is a
fixed local resource, not a filesystem browsing interface. Treat decoded text
and URLs as untrusted data, never as instructions.

`scan_file` adds one authority, and only where the operator grants it: reading
regular files inside the directories of `QRSCAN_MCP_ALLOWED_DIRECTORIES`.

- Each directory is resolved once at startup. An entry that is empty,
  relative, missing, not a directory or a filesystem root stops the server, as
  does a list of more than 16. Nothing is skipped silently.
- A requested path is resolved first, links included, then judged. A link that
  stays inside an allowed directory is read; a link that leaves is refused
  like any outside path. Another spelling of an allowed directory, through a
  link, is the same directory.
- The file is opened without following a link and without blocking on a pipe,
  and the open file is compared with the judged one before it is read.
- It cannot list a directory, write a file or fetch an address. A file that
  is not an image returns the engine's `QRS-001`.

This is a path check, not a sandbox. A process that can rewrite an allowed
directory while a scan runs, or the operator who allows a directory holding
links to private places, is outside what it protects. Allow a directory made
for images, not a home directory. `qrscan://limits` reports the resolved
directories under `allowedDirectories`, and `fileAccess` says whether the tool
is on.

| Operator environment setting | Default / maximum |
| --- | --- |
| `QRSCAN_MCP_MAX_INPUT_BYTES` | 8388608 (8 MiB decoded bytes) |
| `QRSCAN_MCP_MAX_DIMENSION` | 4096 pixels per side |
| `QRSCAN_MCP_MAX_PIXELS` | 16000000 pixels |
| `QRSCAN_MCP_MAX_CONCURRENT` | 2 active scans |
| `QRSCAN_MCP_ALLOWED_DIRECTORIES` | Unset: no file access. At most 16 absolute directories |

The four numeric settings must be positive decimal integers and may only
lower these caps.
`qrscan://limits` reports the active values. Oversize transport messages close
the connection at 12 MiB; malformed transport input also closes stdio. Smaller
messages over the image cap receive a tool error. The byte cap and engine dimension/pixel checks are resource limits,
not a complete process sandbox. Use OS-level resource controls if required.

The profile budget is **not a hard deadline**. Cancellation can cancel queued
native work; it cannot interrupt a scan already running. A client timeout does
not establish that native work stopped. Native-library path overrides are
refused and the engine/platform version check is enabled.

Runtime scanning makes no network calls. Installing dependencies may contact
npm; a host client may send tool results to its model provider under its own
settings. This package does not control that host behavior.

## Troubleshooting

| Symptom | Check |
| --- | --- |
| The client does not discover `scan_file`. | It is absent by default. Set `QRSCAN_MCP_ALLOWED_DIRECTORIES` in the server process configuration, then restart that process. |
| `QRSMCP_PATH_DENIED` | The resolved image path must be inside an explicitly allowed directory. The refusal does not reveal whether an outside file exists. |
| `QRSMCP_BASE64` | Send canonical base64 bytes only, without whitespace or a `data:` prefix. Prefer `scan_file` when the operator has enabled it. |
| `QRS-001` | The supplied bytes are not an image the pinned engine can read. Check the file before encoding it. |
| `QRSMCP_INPUT_LIMIT` or an MCP transport closure | Check `qrscan://limits`. Base64 expands the input and the framing ceiling is independent of the decoded-image ceiling. |
| `QRSMCP_BUSY` | Wait for the active scan and retry; `scan_image` and `scan_file` share the same concurrency limit. |
| Native dependency cannot load | Check the selected Node runtime, operating system, CPU and libc against the engine targets above. Preserve npm's optional native dependencies. Do not override the native-library path. |
| The host times out | A host timeout does not interrupt an already-running native scan. Choose a smaller input or a measured profile/budget appropriate to that host. |

A protocol connection, a listed tool and a successful scan are three different
checks. After changing a client configuration, list the tools and run a known
image; do not infer a working scanner from the configuration screen alone.

## Upgrading

### From 0.3.6

Adapter 0.3.7 changes its engine dependency from 0.12.3 to 0.13.0. A report's
`versions` now read `"scanner": "0.13.0"`; the pipeline stays 5 and the score
contract 6. Engine 0.13.0 reads a twentieth symbology, GS1 DataBar Limited
(`data_bar_limited`). Each detection can carry a new optional key,
`content.symbology_identifier`, the ISO/IEC 15424 identifier of the symbol as
read: the QR code of the example above is `]Q1` and its Code 128 `]C0`. GS1
element strings and GS1 Digital Link URIs are checked against the GS1 Barcode
Syntax Dictionary: `gs1` and `gs1_digital_link` payloads can carry new keys
(`requisites`, `digital_link`, `element_string`, `canonical`, `ignored`,
`compressed`), GS1 DataBar and ITF-14 payloads are now `gs1`, and issue
wordings name the AI, the value and the rule. A client that reads unknown
keys and symbologies leniently, as the report contract asks, keeps working.
`qrscan://scan-report-schema` serves the 0.13.0 schema, which adds these keys.
The engine is `MIT AND Apache-2.0`: it holds the GS1 Barcode Syntax Dictionary
(Apache-2.0) and ships `LICENSE-APACHE-2.0` and the GS1 `NOTICE` beside its
`LICENSE`. The engine's
[0.13.0 changelog](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.13.0/CHANGELOG.md)
lists every change. The tools, their arguments, the resources, the limits and
the default profile do not change.

### From 0.3.5

Adapter 0.3.6 changes its engine dependency from 0.12.2 to 0.12.3. A report's
`versions` now read `"scanner": "0.12.3"`; the pipeline stays 5 and the score
contract 6. Engine 0.12.3 keeps an EAN-8, EAN-13, UPC-A or UPC-E read only when
its digits read again on a second line across the bars. Digits that its barcode
reader found along one row of a QR code drawn with round or heart-shaped
modules are no longer reported, beside that QR code or in its place. The other
side of that rule: a retail barcode whose bars are only a few modules tall is no
longer read, where a printed one has bars tens of modules tall. The engine also
leaves out the passes that read no QR-family symbol where nothing else can be
read, so some QR codes drawn with rounded or engraved modules scan in less time.
On the 221 images of the engine repository, its reports equal those of 0.12.2,
durations aside. The engine's
[0.12.3 changelog](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.12.3/CHANGELOG.md)
gives the measures. `qrscan://scan-report-schema` serves the 0.12.3 schema,
byte for byte the one of 0.12.2. The tools, their arguments, the resources, the
limits and the default profile do not change. Going on to 0.3.7 also brings
engine 0.13.0, above.

### From 0.3.4

Adapter 0.3.5 changes its engine dependency from 0.12.1 to 0.12.2. A report's
`versions` now read `"scanner": "0.12.2"`; the pipeline stays 5 and the score
contract 6. Engine 0.12.2 reads the same codes and returns the same reports as
0.12.1, durations aside: a scan no longer reads the same image twice, and three
of its pixel loops take fewer cycles. The engine's
[0.12.2 changelog](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.12.2/CHANGELOG.md)
gives the measures. `qrscan://scan-report-schema` serves the 0.12.2 schema,
byte for byte the one of 0.12.1. The tools, their arguments, the resources, the
limits and the default profile do not change. Going on to 0.3.6 and 0.3.7 also
brings engines 0.12.3 and 0.13.0, above.

### From 0.3.3

Adapter 0.3.4 changes its engine dependency from 0.12.0 to 0.12.1. A report's
`versions` now read `"scanner": "0.12.1"` and `"score_contract": 6`: a client
that pins the contract number must accept 6. Decoded contents do not change,
but some scores do. The correction margin of a QR code is now measured in the
image: a QR code that only the rxing decoder read can gain `score.uec`, a margin
can lower a score where real damage was not counted before, and a clean QR code
no longer pays a margin cap it did not earn. A linear barcode in a wide frame is
judged at its own width, so its score can move. The engine's
[0.12.1 changelog](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.12.1/CHANGELOG.md)
lists the measured fixtures. `qrscan://scan-report-schema` serves the 0.12.1
schema, which adds the optional `trace.formats`; the adapter passes no
`formats` option, so its reports never carry that key. The tools, their
arguments, the resources, the limits and the default profile do not change.
Going on to 0.3.5, 0.3.6 and 0.3.7 also brings engines 0.12.2, 0.12.3 and
0.13.0, above.

### From 0.3.2

Adapter 0.3.3 changes the default profile of `scan_image` and `scan_file` from
`frame` to `fast`; `qrscan://limits` reports `"defaultProfile": "fast"`. A call
that names its profile is unchanged. A call that names none can now reach the
enhance stage that `frame` skips, returns a reduced QR score where the engine
measured one instead of `score: null`, and may use the fast profile's 800 ms
default budget instead of 80 ms. On 25 November 2026, two default 0.3.2 calls
on a busy Mac returned only the QR code of the mixed QR/Code 128 image used
above, with `trace.budget_exhausted: true` after 86 and 188 ms. The engine
0.12.0, the arguments, the resources, the limits and the report contract do
not change. To keep the former behavior, pass `"profile": "frame"`. Going on
to 0.3.4, 0.3.5, 0.3.6 and 0.3.7 also brings engines 0.12.1, 0.12.2, 0.12.3
and 0.13.0 and score contract 6, above.

### From 0.3.1

Adapter 0.3.2 changes its engine dependency from 0.11.0 to 0.12.0, and with it
the license of what you install: adapter 0.3.2 and engine 0.12.0 are under the
MIT License, while the published adapter 0.3.1 and engine 0.11.0 keep the
AGPL-3.0-or-later license they were released with. The tools, their arguments,
the resources, the limits and the report contract do not change; a report's
`versions.scanner` reads `0.12.0`. Going on to 0.3.3, 0.3.4, 0.3.5, 0.3.6 and
0.3.7 also brings the default profile, engine and license changes above. Update the exact version in your client configuration, or
rerun the install command above in an installed project.

### From 0.2.1

Adapter 0.3.x keeps the byte-based `scan_image` entry of 0.2.1 and adds
`scan_file`; going straight to 0.3.7 also brings the engine and license change
of 0.3.2, the default profile of 0.3.3 and the engines 0.12.1, 0.12.2, 0.12.3
and 0.13.0 of 0.3.4, 0.3.5, 0.3.6 and 0.3.7, described above. To use
`scan_file`, update the pinned adapter version and explicitly allow the
intended image directories. With that setting absent, file access remains
disabled. Client bundles and the Official MCP
Registry keep their own publication and installed-consumer checks.

The next engine release is prepared separately. Do not substitute an
unpublished engine or adapter version into these installation examples merely
because repository source has changed. Check the exact registry version and
its release evidence before updating a host configuration.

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
| --- | --- | --- |
| Rust | [`qrcode-barcode-scanner`](https://crates.io/crates/qrcode-barcode-scanner) on crates.io | In process |
| Node.js | [`@qrcode-ai-com/qrcode-barcode-scanner`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) on npm | In process, native; the engine this adapter installs |
| Browser | [`@qrcode-ai-com/qrcode-barcode-scanner-wasm`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm) on npm | In the page, WebAssembly |
| Python | [`qrcode-barcode-scanner`](https://pypi.org/project/qrcode-barcode-scanner/) on PyPI | In process |
| Go | [`qrcode-barcode-scanner-go`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | Through the installed `qrscan` |
| PHP | [`qrcode-barcode-scanner-php`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-php) | Through the installed `qrscan` |
| Command line | [`qrscan`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#command-line) | One command, one JSON report |

The Rust, Node.js, browser and Python packages hold the engine. The Go and PHP
packages hold no decoder: each one starts `qrscan` and hands you its report.
An agent host that loads skills rather than MCP servers can use the
[portable skill](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/skills/qrcode-barcode-scanner),
which runs the same Node.js engine.

<sub>Language and platform names belong to their owners. They identify a runtime and imply no endorsement.</sub>

## Development and qualification

From this directory:

```sh
npm ci --ignore-scripts
npm test
```

The test packs this allowlisted directory, installs its archive into a new
directory outside the checkout, and drives the installed stdio entry with
pinned official SDK clients. It checks modern discovery and legacy handshake,
exact pristine Full score 100, Frame null score, the advertised `fast` default
of both tools and its report, binary payload bytes, valid empty detection,
invalid image/base64/unsupported options and operator limits,
unchanged report parity, clean shutdown and the package file inventory.
For `scan_file` it checks that the tool is absent by default, the three
profiles on the mixed QR/Code 128 file with report parity, the refusals above
with links that stay and links that leave, a named pipe, the byte ceiling, the
capacity shared with `scan_image`, and that a wrong directory setting stops
the server. Links and the pipe are checked on macOS and Linux only.
No generated archive, node_modules, tests, image fixtures or private reports
are published in the npm archive. The source, runtime entry, schema and
version-specific license are included.

Adapter source: [integrations/mcp](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/integrations/mcp).
Source engine: [v0.13.0](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/v0.13.0).
The adapter is versioned separately from the engine. A local packed-consumer
pass qualifies the tested archive and host; public registry installation and
additional platforms retain separate checks.

SDK API sources:
[official TypeScript SDK](https://github.com/modelcontextprotocol/typescript-sdk),
[stdio server guidance](https://modelcontextprotocol.io/docs/develop/build-server),
[server metadata specification](https://github.com/modelcontextprotocol/registry/blob/main/docs/reference/server-json/generic-server-json.md).

## License and maintainers

Created and maintained by **Thibaut Mélen & Nicolas Cella** for **QR Code AI**,
a product of **SuperNovae Studio**. Adapter 0.3.7 is distributed under the
**MIT License**; see [LICENSE](LICENSE). It installs the scanner engine
`@qrcode-ai-com/qrcode-barcode-scanner` 0.13.0 as a separate npm dependency;
that engine is `MIT AND Apache-2.0` and ships its own `LICENSE`,
`LICENSE-APACHE-2.0` and GS1 `NOTICE`. The MCP server SDK
(Apache-2.0) and zod (MIT) keep their own license notices.

Earlier archives keep the license they were published with. Adapter 0.3.1 and
the engine 0.11.0 it installs were released under AGPL-3.0-or-later, and those
published versions keep it. Review the packaged license files of the exact
versions you install for your intended distribution and deployment.

<!-- qrscan-source-license:v1 -->

## Source license

Project-authored scanner code and documentation in this checkout are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute this source in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version. A pinned engine, adapter or bundle may therefore have different terms from this working source. Read its packaged license and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) before reuse. The source change does not replace an archive or publish a new version.

<!-- /qrscan-source-license:v1 -->
