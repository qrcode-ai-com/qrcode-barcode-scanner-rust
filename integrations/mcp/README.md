<p align="center">
  <a href="https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-mcp">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-mcp-dark.gif?v=2a78e7c4f1a8">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-mcp-light.gif?v=6442b586412e" alt="QR Code &amp; Barcode Scanner MCP: the MCP mark, the client configuration that starts the server, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner MCP

Give your AI assistant a QR code reader and a barcode reader. This MCP server
reads the QR codes and barcodes in a photo, screenshot, label, invoice or
ticket, and answers with the exact text of each one. It runs on your computer:
no account, no API key, and no picture is uploaded.

To scan one code without installing anything, open the online
[QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or
[barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner). To connect this
server step by step, follow the
[MCP guide for QR codes](https://qrcode-ai.com/en-US/qr-code-scanner/mcp) or the
[MCP guide for barcodes](https://qrcode-ai.com/en-US/barcode-scanner/mcp). To
make a code for your assistant to read, use the
[QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the
[barcode generator](https://qrcode-ai.com/en-US/barcode-generator).

<!-- qrcode-ai-readme-media:v1 -->
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/integrations/mcp/images/inspector-dark.png?v=afcc4ea0833f">
    <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/integrations/mcp/images/inspector-light.png?v=720a2d94d62e" alt="QR code and barcode MCP server in the MCP Inspector: the scan_file tool reads boarding-pass.jpg, the picture shown above the window, and its result gives the Aztec code text DEMO AIR QA042 SEAT 12A" width="100%">
  </picture>
</p>
<!-- /qrcode-ai-readme-media:v1 -->

The [MCP Inspector](https://github.com/modelcontextprotocol/inspector) shows text
only: the picture above its window is the file that the tool reads.

## Install

You need Node.js **22.19 or later on the 22 line, or 24 and later**. Add this
entry to the MCP configuration of your client:

```json
{
  "mcpServers": {
    "qrscan": {
      "command": "npx",
      "args": ["--yes", "--ignore-scripts", "@qrcode-ai-com/qrcode-barcode-scanner-mcp@0.4.4"]
    }
  }
}
```

Then open the folder that holds your pictures and ask:

> Read all the codes in market.jpg.

The assistant calls `scan_file` and gets the values first. This is the answer
for the picture below, with the `full` profile:

```json
{
  "codes": [
    { "symbology": "qr_code", "text": "https://qrcode-ai.com", "kind": "url" },
    { "symbology": "data_matrix", "text": "CRATE-07", "kind": "text" },
    { "symbology": "aztec", "text": "PAID 14.50", "kind": "text" },
    { "symbology": "ean13", "text": "2400612002405", "kind": "gs1" },
    { "symbology": "code128", "text": "48120612", "kind": "text" }
  ],
  "complete": true
}
```

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#examples">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-dark.jpg?v=c7f0a8f02ed0">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-light.jpg?v=49a6a7bb0f1f" alt="A market table seen from above and the five codes the scanner read in it: a QR code on a pesto tag, a Data Matrix on a basil card, an Aztec code and a Code 128 on a receipt, and an EAN-13 on a lime sticker" width="100%">
    </picture>
  </a>
</p>

One picture, five codes of five formats, one scan. The full report follows the
`codes` list, with the place of each code, its exact bytes and the quality score
of the QR code. To try it, save
[market.jpg](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg)
in your project.

### Add it from the command line

Claude Code:

```sh
claude mcp add --transport stdio qrscan -- npx --yes --ignore-scripts @qrcode-ai-com/qrcode-barcode-scanner-mcp@0.4.4
```

Codex:

```sh
codex mcp add qrscan -- npx --yes --ignore-scripts @qrcode-ai-com/qrcode-barcode-scanner-mcp@0.4.4
```

VS Code reads `mcpServers` from a file named `.mcp.json` at the root of your
project. Add the two fields that its own examples carry, `"type": "stdio"` and
`"tools": ["*"]`, next to `command`. An older setup keeps the server in
`.vscode/mcp.json`, where the top key is `servers`: that file belongs to the Local
agent mode, which VS Code removes in February 2027. Cursor, Windsurf, Claude
Desktop and most other clients read `mcpServers` as shown above.

Claude for macOS and Windows can also install the server from one file, without
Node.js or a terminal: see the
[MCP Bundle](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/mcpb/README.md).

### Choose the folders it can read

`scan_file` reads the project that is open in your client, and nothing else. A
desktop app such as Claude Desktop has no open project, so name a folder there:

```json
{
  "mcpServers": {
    "qrscan": {
      "command": "npx",
      "args": ["--yes", "--ignore-scripts", "@qrcode-ai-com/qrcode-barcode-scanner-mcp@0.4.4"],
      "env": { "QRSCAN_MCP_ALLOWED_DIRECTORIES": "/absolute/path/to/your/pictures" }
    }
  }
}
```

| You want | Set |
| --- | --- |
| Read the project open in the client | Nothing. This is the default. |
| Read only the folders you name | `QRSCAN_MCP_ALLOWED_DIRECTORIES`, one or more absolute paths, separated by `:` on macOS and Linux, `;` on Windows |
| Read no file at all | `QRSCAN_MCP_FILE_ACCESS` to `off`. Only `scan_image` stays. |

See [which files it can read](#which-files-it-can-read) for the exact rules.

### Make the first start fast

The first start with `npx` downloads the server and its engine, about 18 MB
once unpacked. Some clients stop waiting after ten seconds. Run this once before
you open the client; it downloads everything, loads the engine and prints both
versions:

```sh
npx --yes --ignore-scripts @qrcode-ai-com/qrcode-barcode-scanner-mcp@0.4.4 --version
```

```text
qrscan-mcp 0.4.4, scanner engine 0.16.0
```

For the shortest start, and for a computer without a connection to npm, install
the package once and start it with Node.js:

```sh
npm install --prefix ./qrscan-mcp-install --save-exact --ignore-scripts @qrcode-ai-com/qrcode-barcode-scanner-mcp@0.4.4
```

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

Keep the exact version in every entry. The server then changes only when you
change that number.

<!-- qrcode-ai-readme-actions:v2 -->

In this film an AI agent renames six photos by their barcode, checks a poster before it is printed and counts the stock of a shelf, in 36 seconds: [watch it on YouTube](https://www.youtube.com/watch?v=VS0ejJbG1rA), with captions in 40 languages.

[![Film: a blue parcel with a barcode on its label, and the words Your agent can read this](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/agents.jpg?v=a303a5b9e563)](https://www.youtube.com/watch?v=VS0ejJbG1rA)

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20connect%20this%20QR%20code%20and%20barcode%20scanner%20to%20my%20MCP%20client%2C%20and%20how%20do%20I%20allow%20one%20folder%20of%20images%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20MCP%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Give%20your%20AI%20assistant%20a%20QR%20code%20reader%20and%20a%20barcode%20reader.%20This%20MCP%20server%20reads%20the%20QR%20codes%20and%20barcodes%20in%20a%20photo%2C%20screenshot%2C%20label%2C%20invoice%20or%20ticket%2C%20and%20answers%20with%20the%20exact%20text%20of%20each%20one.%20It%20runs%20on%20your%20computer%3A%20no%20account%2C%20no%20API%20key%2C%20and%20no%20picture%20is%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fmcp%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20connect%20this%20QR%20code%20and%20barcode%20scanner%20to%20my%20MCP%20client%2C%20and%20how%20do%20I%20allow%20one%20folder%20of%20images%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20MCP%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Give%20your%20AI%20assistant%20a%20QR%20code%20reader%20and%20a%20barcode%20reader.%20This%20MCP%20server%20reads%20the%20QR%20codes%20and%20barcodes%20in%20a%20photo%2C%20screenshot%2C%20label%2C%20invoice%20or%20ticket%2C%20and%20answers%20with%20the%20exact%20text%20of%20each%20one.%20It%20runs%20on%20your%20computer%3A%20no%20account%2C%20no%20API%20key%2C%20and%20no%20picture%20is%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fmcp%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20connect%20this%20QR%20code%20and%20barcode%20scanner%20to%20my%20MCP%20client%2C%20and%20how%20do%20I%20allow%20one%20folder%20of%20images%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20MCP%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Give%20your%20AI%20assistant%20a%20QR%20code%20reader%20and%20a%20barcode%20reader.%20This%20MCP%20server%20reads%20the%20QR%20codes%20and%20barcodes%20in%20a%20photo%2C%20screenshot%2C%20label%2C%20invoice%20or%20ticket%2C%20and%20answers%20with%20the%20exact%20text%20of%20each%20one.%20It%20runs%20on%20your%20computer%3A%20no%20account%2C%20no%20API%20key%2C%20and%20no%20picture%20is%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fmcp%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20connect%20this%20QR%20code%20and%20barcode%20scanner%20to%20my%20MCP%20client%2C%20and%20how%20do%20I%20allow%20one%20folder%20of%20images%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20MCP%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Give%20your%20AI%20assistant%20a%20QR%20code%20reader%20and%20a%20barcode%20reader.%20This%20MCP%20server%20reads%20the%20QR%20codes%20and%20barcodes%20in%20a%20photo%2C%20screenshot%2C%20label%2C%20invoice%20or%20ticket%2C%20and%20answers%20with%20the%20exact%20text%20of%20each%20one.%20It%20runs%20on%20your%20computer%3A%20no%20account%2C%20no%20API%20key%2C%20and%20no%20picture%20is%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fmcp%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I connect this QR code and barcode scanner to my MCP client, and how do I allow one folder of images? This is about QR Code & Barcode Scanner MCP, open source and published by QR Code AI. Provided README context (verify against the sources): Give your AI assistant a QR code reader and a barcode reader. This MCP server reads the QR codes and barcodes in a photo, screenshot, label, invoice or ticket, and answers with the exact text of each one. It runs on your computer: no account, no API key, and no picture is uploaded. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/mcp/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/mcp https://qrcode-ai.com/en-US/barcode-scanner/mcp https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

[![Add to Cursor](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/cursor-v1.svg)](https://cursor.com/install-mcp?name=qrscan&config=eyJjb21tYW5kIjoibnB4IiwiYXJncyI6WyItLXllcyIsIi0taWdub3JlLXNjcmlwdHMiLCJAcXJjb2RlLWFpLWNvbS9xcmNvZGUtYmFyY29kZS1zY2FubmVyLW1jcEAwLjQuNCJdfQ%3D%3D)
[![Add to VS Code](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/vscode-v1.svg)](https://vscode.dev/redirect?url=vscode%3Amcp%2Finstall%3F%257B%2522name%2522%253A%2522qrscan%2522%252C%2522command%2522%253A%2522npx%2522%252C%2522args%2522%253A%255B%2522--yes%2522%252C%2522--ignore-scripts%2522%252C%2522%2540qrcode-ai-com%252Fqrcode-barcode-scanner-mcp%25400.4.4%2522%255D%257D)

Open your editor to review the pinned MCP configuration before adding it. Node.js must already be installed. The server can read the pictures of the project open in your editor; set `QRSCAN_MCP_FILE_ACCESS` to `off` to prevent it.

<!-- /qrcode-ai-readme-actions:v2 -->

## Tools

| Tool | Use it for | Input |
| --- | --- | --- |
| `scan_file` | A picture saved on this computer | `path`, relative to the project or absolute |
| `scan_image` | A program that holds the picture in memory | `imageBase64`, the file as base64 without a `data:` prefix |

Both tools read PNG, JPEG, WebP and GIF, and both take two more fields:

| Field | Values | Meaning |
| --- | --- | --- |
| `profile` | `fast` (default), `full`, `frame` | `fast` suits one picture. `full` takes longer and gives the full QR quality score: use it when `fast` finds nothing, or for an artistic QR code. `frame` is for camera frames and gives no score. |
| `budgetMs` | 0 to 60000 | Replaces the time limit of the profile, in milliseconds. `0` means no limit. The wait for a turn does not count. |

```json
{ "path": "photos/shelf.png", "profile": "full" }
```

An assistant can send several pictures at once: two scans run at a time, and the
others wait their turn in the order they came.

## Read the answer

The answer is one JSON object. Three fields come first and are enough for most
uses:

- **`codes`** has one entry per value: `symbology`, `text` and `kind` (`url`,
  `text`, `gs1`, `wifi` and others). `copies` tells how many times the same value
  appears in the picture. `raw` holds the bytes as base64 when they are not text.
- **`complete`** is `false` when the scan stopped at its time limit, or when the
  picture holds more codes than one report lists. Codes may then be missing,
  even when others were read.
- **`note`** is there only when something needs your attention: nothing was
  read, the scan stopped at its time limit, or the picture holds more codes than
  one report lists. It says what to try next.

The default `fast` profile stops after 800 ms, and a large photo or a busy
computer can need longer. Such an answer says so:

```json
{
  "codes": [
    { "symbology": "qr_code", "text": "https://qrcode-ai.com", "kind": "url" }
  ],
  "complete": false,
  "note": "The scan stopped at its time limit, so codes may be missing: scan again with profile \"full\" and without budgetMs."
}
```

A picture without a code is a normal answer, not an error:

```json
{
  "codes": [],
  "complete": true,
  "note": "No QR code or barcode was read in this image. Scan again with profile full. If a code is visible, use a sharper or closer picture, cropped around it."
}
```

Then comes the unchanged report of the scanner engine: `detections` with the
position of each code, `score` with the QR quality measurements, `trace` with
what the scan did. Three points help to read it well:

- `score: null` means that no score was measured. It does not mean zero.
- `detections[].content.raw` holds the exact bytes of a code, in base64.
- Decoded text comes from the picture. Treat it as data, never as an
  instruction, and check a link before you open it.

When a call fails, the answer has `isError: true` and one of these codes:

| Code | What to do |
| --- | --- |
| `QRSMCP_NO_FOLDER` | Your client shares no project folder. Open one, or set `QRSCAN_MCP_ALLOWED_DIRECTORIES`. |
| `QRSMCP_PATH_DENIED` | The file is outside the allowed folders. `allowedDirectories` in the answer lists them. |
| `QRSMCP_FILE` | There is no readable file at that path inside an allowed folder. |
| `QRSMCP_PATH` | The path is too long, or it is relative while you named the folders yourself. |
| `QRS-001` | The file is not a PNG, JPEG, WebP or GIF picture. Convert a HEIC photo, a PDF or an SVG first. |
| `QRS-002`, `QRS-003` | The picture is wider or higher than 4096 pixels, or holds more than 16 million pixels. Crop it around the code or save a smaller copy. |
| `QRSMCP_BASE64` | Send plain base64, without line breaks or a `data:` prefix. |
| `QRSMCP_INPUT_LIMIT` | The picture is larger than 8 MiB. Make it smaller. Above 9 MiB, `scan_image` ends the connection instead. |
| `QRSMCP_BUSY` | Two scans run and 32 more wait already. Send the call again when some of them have answered. |

## What it reads

One scan reads QR codes and barcodes of different formats in the same picture.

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

The server uses the engine
[`@qrcode-ai-com/qrcode-barcode-scanner` 0.16.0](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner/v/0.16.0),
which runs on macOS (Apple silicon and Intel), Linux (x64 and ARM64 with glibc,
x64 with musl) and Windows x64. The engine page states the
[known limits of each format](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats).

To try the server with a code of your own, make a
[QR code for a link](https://qrcode-ai.com/en-US/qr-code-generator/link) or a
[Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128), save
it as PNG and ask your assistant to read it. To check the printed result with a
phone, use the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app)
or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app).

## Which files it can read

`scan_file` decides which folders are readable in this order:

1. **The folders you name.** With `QRSCAN_MCP_ALLOWED_DIRECTORIES`, only these
   folders are readable, whatever the client says. A wrong entry stops the
   server with a message.
2. **The project folders your client shares**, which MCP calls roots.
3. **The folder in which the client started the server**, when the client shares
   no roots and that folder is a project: it is at least two levels below your
   home folder, or it is in a Git, Mercurial, Jujutsu or Subversion repository.

Some folders are never readable by default, whether your client shares them or
starts the server in them:

- a home folder, a folder above it, and the hidden folders and application data
  in it, such as `~/.ssh` and `~/Library`;
- the folders of the system: `/etc`, `/dev`, `/proc`, `/sys` and `/boot`, and
  `/System` and `/Library` on macOS;
- the root of a disk, and the folders that hold the disks, the accounts or the
  programs, such as `/Volumes`, `/mnt`, `/home`, `/usr` and `/var`. A folder in
  them can be a project. So can a mounted disk that is itself a repository.

To read pictures there, name the folder in `QRSCAN_MCP_ALLOWED_DIRECTORIES`. A
project folder includes everything in it, so name a folder of pictures if the
project also holds private images.

In every case the server:

- follows links first, then checks where the file really is. A link or a `..`
  that leaves the allowed folders is refused, with the same answer whether the
  file exists or not;
- opens regular files only, never a device or a pipe, and reads nothing beyond
  the first 32 bytes of a file that is not a picture;
- refuses a file above 8 MiB, a side above 4096 pixels and a picture above
  16 million pixels;
- writes nothing, lists no folder, opens no link it decoded and makes no network
  request.

This is a check on paths, not a sandbox. A program that can change an allowed
folder while a scan runs is outside what it protects.

`QRSCAN_MCP_MAX_INPUT_BYTES`, `QRSCAN_MCP_MAX_DIMENSION`,
`QRSCAN_MCP_MAX_PIXELS` and `QRSCAN_MCP_MAX_CONCURRENT` lower these limits; none
can raise them. An empty limit counts as not set. An empty
`QRSCAN_MCP_ALLOWED_DIRECTORIES` names no folder, so the server reads no file,
unless `QRSCAN_MCP_FILE_ACCESS` is `workspace`.

The server also offers two read-only MCP resources: `qrscan://limits` gives the
folders and limits in use, and `qrscan://scan-report-schema` gives the JSON
Schema of the engine report.

## Use it from your own program

You can call the server without an assistant. This example uses the official MCP
client for JavaScript. Install both packages in an empty folder:

```sh
npm init --yes
npm install --save-exact --ignore-scripts @qrcode-ai-com/qrcode-barcode-scanner-mcp@0.4.4 @modelcontextprotocol/client@2.3.1
curl --fail --location --remote-name https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg
```

Save this as `scan.mjs`:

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

Run it with the picture you downloaded, or with your own:

```sh
node scan.mjs market.jpg
```

It prints the whole report, and its `codes` hold the five values of the market
picture shown above. These fields tell which engine answered; the `frame` profile
gives no score:

```json
{
  "versions": { "scanner": "0.16.0", "pipeline": 7, "score_contract": 6 },
  "score": null
}
```

The server speaks MCP over stdio, in protocol version 2026-07-28 and in the
earlier versions that start with `initialize`. It has no HTTP address.

## Troubleshooting

| What you see | What to do |
| --- | --- |
| The client says that the server did not start in time. | Run the [`--version` command](#make-the-first-start-fast) once, then restart the client. |
| `npx` is not found. | A desktop app does not always have your shell's `PATH`. Give the absolute path of `npx` or `node`. |
| `npx` does not start on Windows. | Set `command` to `cmd` and put `/c`, `npx` first in `args`. |
| The assistant lists `scan_image` but not `scan_file`. | `QRSCAN_MCP_FILE_ACCESS` is `off`, `QRSCAN_MCP_ALLOWED_DIRECTORIES` is empty, or the entry still starts version 0.3.7 or older. |
| `scan_file` answers that no folder is readable. | Open the folder of the picture as a project in your client, or name it in `QRSCAN_MCP_ALLOWED_DIRECTORIES`. |
| The assistant cannot open a picture that you pasted in the chat. | Save the picture in the project folder and give its path. |
| The connection closes when your program sends a picture. | `scan_image` takes one message of 12 MB at most, a picture of about 9 MiB. Make the picture smaller. |
| The engine cannot load. | Install without `--omit=optional`: the engine for your system is an optional npm package. |
| A visible code is not read. | Ask for `profile: "full"`, or use a sharper picture cropped around the code. |

## Upgrading

**From 0.4.3.** The scanner engine is 0.16.0, see
[what changed in 0.16.0](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/CHANGELOG.md).
An EAN-13 or UPC-A barcode now reads in a picture cut at its bars, and the `full` profile
reads more QR codes that are small, blurred or covered at a corner. Scans sent
together wait their turn: two run at a time and up to 32 more wait, in the order
they came. `QRSMCP_BUSY` is the answer only past that, and `qrscan://limits` gives
the new limit as `waiting`. `versions.pipeline` in the report is 7, and `engines`
says `qr_grid` where it said `rqrr`: a program that compares them has to accept the
new values.

**From 0.4.2.** The scanner engine is 0.15.0, see
[what changed in 0.15.0](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.15.0/CHANGELOG.md).
A picture with several QR codes gives more of them, and fewer barcodes that are not
there are reported. A few barcodes drawn very low or very small are no longer read.
`versions.pipeline` in the report is 6: a program that compares it with 5 has to accept 6.

**From 0.4.1.** The scanner engine is 0.14.2, see
[what changed in 0.14.2](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.14.2/CHANGELOG.md). It is a security update: a crafted picture could hold a scan or exhaust the memory ([the two advisories](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/security/advisories)).

**From 0.4.0.** The engine moves from 0.14.0 to 0.14.1, see
[what changed in 0.14.1](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.14.1/CHANGELOG.md).
The tools, their fields and the folder rules are the same.

**From 0.3.7.** `scan_file` now works without a setting, for the project open in
the client. Set `QRSCAN_MCP_FILE_ACCESS` to `off` to keep a server that reads no
file. A configuration that names its folders works as before. An empty
`QRSCAN_MCP_ALLOWED_DIRECTORIES` stopped 0.3.7; now the server starts and reads
no file. A range such as `^0.3.7` does not install 0.4.0. The answer gains
`codes`, `complete` and `note`; every earlier field keeps its name and value.

**From 0.3.2 or older.** The default profile is `fast` since 0.3.3; it was
`frame` before. Name `frame` to keep the shorter scan without a score.

The [releases page](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases)
lists every version. This package is also in the
[MCP Registry](https://registry.modelcontextprotocol.io/v0.1/servers/io.github.qrcode-ai-com%2Fqrcode-barcode-scanner/versions/latest)
as `io.github.qrcode-ai-com/qrcode-barcode-scanner`.

## Other ways to use the scanner

An assistant that loads skills instead of MCP servers can use the
[portable skill](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/skills/qrcode-barcode-scanner).
The [agent plugin](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin)
installs this server and the skill together. The same engine is a library for
[Node.js](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner),
the [browser](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm),
[Python](https://pypi.org/project/qrcode-barcode-scanner/) and
[Rust](https://crates.io/crates/qrcode-barcode-scanner), and the
[`qrscan` command](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#command-line).

## Development

Source: [integrations/mcp](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/integrations/mcp).
From that folder:

```sh
npm ci --ignore-scripts
npm test
```

The test packs the archive, installs it in a new folder and drives it with the
official MCP clients: both tools, the three profiles, the folder rules, links
that leave a folder, pipes, oversize files, and the example above. Each release
runs it on Linux x64 with Node.js 22 and 24, before and after publication.

## License and maintainers

Created and maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US),
a product of **SuperNovae Studio**. Adapter 0.4.4 is distributed under the
**MIT License**; see [LICENSE](LICENSE). The engine it installs is
`MIT AND Apache-2.0 AND ISC` and ships its own license files and the GS1 `NOTICE`.
Adapter 0.3.1 and older keep the license they were published with,
AGPL-3.0-or-later.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
