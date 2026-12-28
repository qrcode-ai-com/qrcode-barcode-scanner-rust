<!-- qrcode-ai-brand-header:v2 -->
<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-agent-plugin-dark.gif?v=f9ac2498ac34">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-agent-plugin-light.gif?v=b4981859c3bb" alt="QR Code &amp; Barcode Scanner plugin for coding agents: a plug, the agent clients that read the plugin and the tools their agent calls, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>
<!-- /qrcode-ai-brand-header:v2 -->

# QR Code & Barcode Scanner plugin for coding agents

Your coding agent can read the QR codes and barcodes in a picture with this
plugin: a photo, a screenshot, a label, an invoice or a ticket. It adds a
[QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and a
[barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) that run on your
computer, without an account or an API key. No picture is uploaded.

## Install

You need Node.js **22.19 or later on the 22 line, or 24 and later**.

Claude Code:

```sh
claude plugin install qrcode-barcode-scanner --marketplace qrcode-ai-com/qrcode-barcode-scanner-plugin
```

Codex:

```sh
codex plugin marketplace add qrcode-ai-com/qrcode-barcode-scanner-plugin
codex plugin add qrcode-barcode-scanner@qrcode-ai-com
```

Only the skill, in any agent that loads skills:

```sh
npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner
```

It asks which agents get the skill. The skill reads the same pictures with a small
program and needs no server.

The commands for the other clients: [Cursor](#cursor),
[GitHub Copilot CLI](#github-copilot-cli), [Gemini CLI](#gemini-cli),
[Kiro](#kiro), [Kimi Code](#kimi-code), [Junie](#junie),
[Antigravity](#antigravity), [goose](#goose), [Hermes](#hermes), [Pi](#pi),
[OpenCode](#opencode), [DeepSeek Harness](#deepseek-harness), [Devin](#devin),
[Factory](#factory), [Amp](#amp), [Continue](#continue) and [Zed](#zed).

Then open the project that holds the picture and ask:

> Read the codes in label.png.

For a picture with one QR code and one Code 128 barcode, the agent gets both
values from one scan:

```json
{
  "codes": [
    { "symbology": "qr_code", "text": "https://qrc-ai.com/76xMa", "kind": "url" },
    { "symbology": "code128", "text": "STOCK-4827", "kind": "text" }
  ],
  "complete": true
}
```

<!-- qrcode-ai-readme-media:v1 -->
<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#examples">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-dark.png?v=f17e7cda09dd">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-light.png?v=8f49f18f6114" alt="A QR code and Code 128 decoded from the same image, each outlined where the engine measured it" width="100%">
    </picture>
  </a>
</p>
<!-- qrcode-ai-readme-actions:v2 -->

In this film an AI agent renames six photos by their barcode, checks a poster before it is printed and counts the stock of a shelf, in 36 seconds: [watch it on YouTube](https://www.youtube.com/watch?v=VS0ejJbG1rA), with captions in 40 languages.

[![Film: a blue parcel with a barcode on its label, and the words Your agent can read this](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/agents.jpg?v=a303a5b9e563)](https://www.youtube.com/watch?v=VS0ejJbG1rA)

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20give%20my%20coding%20agent%20this%20QR%20code%20and%20barcode%20scanner%2C%20and%20which%20folders%20can%20it%20read%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20plugin%20for%20coding%20agents%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Your%20coding%20agent%20can%20read%20the%20QR%20codes%20and%20barcodes%20in%20a%20picture%20with%20this%20plugin%3A%20a%20photo%2C%20a%20screenshot%2C%20a%20label%2C%20an%20invoice%20or%20a%20ticket.%20It%20adds%20a%20QR%20code%20scanner%20and%20a%20barcode%20scanner%20that%20run%20on%20your%20computer%2C%20without%20an%20account%20or%20an%20API%20key.%20No%20picture%20is%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fagent-plugin%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20give%20my%20coding%20agent%20this%20QR%20code%20and%20barcode%20scanner%2C%20and%20which%20folders%20can%20it%20read%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20plugin%20for%20coding%20agents%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Your%20coding%20agent%20can%20read%20the%20QR%20codes%20and%20barcodes%20in%20a%20picture%20with%20this%20plugin%3A%20a%20photo%2C%20a%20screenshot%2C%20a%20label%2C%20an%20invoice%20or%20a%20ticket.%20It%20adds%20a%20QR%20code%20scanner%20and%20a%20barcode%20scanner%20that%20run%20on%20your%20computer%2C%20without%20an%20account%20or%20an%20API%20key.%20No%20picture%20is%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fagent-plugin%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20give%20my%20coding%20agent%20this%20QR%20code%20and%20barcode%20scanner%2C%20and%20which%20folders%20can%20it%20read%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20plugin%20for%20coding%20agents%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Your%20coding%20agent%20can%20read%20the%20QR%20codes%20and%20barcodes%20in%20a%20picture%20with%20this%20plugin%3A%20a%20photo%2C%20a%20screenshot%2C%20a%20label%2C%20an%20invoice%20or%20a%20ticket.%20It%20adds%20a%20QR%20code%20scanner%20and%20a%20barcode%20scanner%20that%20run%20on%20your%20computer%2C%20without%20an%20account%20or%20an%20API%20key.%20No%20picture%20is%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fagent-plugin%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20give%20my%20coding%20agent%20this%20QR%20code%20and%20barcode%20scanner%2C%20and%20which%20folders%20can%20it%20read%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20plugin%20for%20coding%20agents%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Your%20coding%20agent%20can%20read%20the%20QR%20codes%20and%20barcodes%20in%20a%20picture%20with%20this%20plugin%3A%20a%20photo%2C%20a%20screenshot%2C%20a%20label%2C%20an%20invoice%20or%20a%20ticket.%20It%20adds%20a%20QR%20code%20scanner%20and%20a%20barcode%20scanner%20that%20run%20on%20your%20computer%2C%20without%20an%20account%20or%20an%20API%20key.%20No%20picture%20is%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fagent-plugin%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I give my coding agent this QR code and barcode scanner, and which folders can it read? This is about QR Code & Barcode Scanner plugin for coding agents, open source and published by QR Code AI. Provided README context (verify against the sources): Your coding agent can read the QR codes and barcodes in a picture with this plugin: a photo, a screenshot, a label, an invoice or a ticket. It adds a QR code scanner and a barcode scanner that run on your computer, without an account or an API key. No picture is uploaded. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/agent-plugin/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/integrations https://qrcode-ai.com/en-US/barcode-scanner/integrations https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

<!-- /qrcode-ai-readme-media:v1 -->

## Three things to ask

**Read the codes of a picture.** Save
[market.jpg](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/market.jpg)
in your project and ask:

> Read every code in market.jpg with the full profile. Give the format and the exact text of each one.

![A market table seen from above: five codes on four printed labels among limes, basil, asparagus and radishes](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg)

| Format | Exact text |
| --- | --- |
| QR code | `https://qrcode-ai.com` |
| Data Matrix | `CRATE-07` |
| Aztec | `PAID 14.50` |
| EAN-13 | `2400612002405` |
| Code 128 | `48120612` |

**Check a code before you print it.**

> Does the QR code in poster.png open the address in campaign.md? Compare them character by character, and tell me if it is easy to scan.

**Match labels with a file.**

> Read the barcodes of every picture in labels/ and tell me which rows of stock.csv have no label.

A picture without a code is a normal answer. The agent says that it found nothing, and does not
guess:

![Two halves of a lime beside basil leaves on a green table, with no label and no code](./assets/examples/basil-and-limes.webp)

```json
{
  "codes": [],
  "complete": true,
  "note": "No QR code or barcode was read in this image. If a code is visible, use a sharper or closer picture, cropped around it."
}
```

The guide explains the same steps with more pictures in
[Let an AI assistant read QR codes and barcodes](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/tutorials/ai-agents).

No code to test with? Make one with the
[QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the
[barcode generator](https://qrcode-ai.com/en-US/barcode-generator), save it as
PNG in your project and ask your agent to read it. For a pair like the one above,
encode a web address with the
[QR code generator for links](https://qrcode-ai.com/en-US/qr-code-generator/link)
and a stock number with the
[Code 128 generator](https://qrcode-ai.com/en-US/barcode-generator/code-128).

## What the plugin adds

| Part | Version | What it does |
| --- | --- | --- |
| MCP server `qrscan` | 0.4.4 | `scan_file` reads a picture by its path. `scan_image` reads picture bytes a program already holds. |
| Skill `qrcode-barcode-scanner` | 0.2.12 | Tells the agent when to scan, how to report a value exactly and what to do when nothing is read. Its helper scans a file when the server is not available. |
| Scanner engine | 0.16.0 | Decodes the picture. The server brings its own copy from npm. The helper of the skill uses 0.16.0. |

By default `scan_file` reads pictures in the project that is open in your
client, and nothing outside it. It never reads your home folder itself, its
hidden folders or the folders of the system unless you name them. When it answers that no folder is readable, or
when your pictures are somewhere else, [choose the folders](#choose-the-folders-it-can-read).

The guides for [QR codes in agent integrations](https://qrcode-ai.com/en-US/qr-code-scanner/integrations)
and [barcodes in agent integrations](https://qrcode-ai.com/en-US/barcode-scanner/integrations)
show the steps for each client with pictures.

## Before the first scan

Every client starts the same command:

```sh
npx --yes --ignore-scripts @qrcode-ai-com/qrcode-barcode-scanner-mcp@0.4.4
```

The first start downloads the server and its engine from npm, about 17 MB once
unpacked. Later starts use the copy on your computer. `--ignore-scripts` keeps
npm from running install scripts, and the exact version keeps the same code from
one start to the next.

Some clients stop waiting after ten seconds. To download everything before you
open the client, run this once:

```sh
npx --yes --ignore-scripts @qrcode-ai-com/qrcode-barcode-scanner-mcp@0.4.4 --version
```

```text
qrscan-mcp 0.4.4, scanner engine 0.16.0
```

The [server's page](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/mcp/README.md#make-the-first-start-fast)
shows how to install it once and start it without `npx`.

## Choose the folders it can read

Set `QRSCAN_MCP_ALLOWED_DIRECTORIES` to one or more absolute paths in the
environment of the server. Separate several paths with `:` on macOS and Linux,
or `;` on Windows. The server then reads these folders only.

Clients such as Factory and Junie pass their own environment to the server, so
you can set the variable before you start the client:

```sh
export QRSCAN_MCP_ALLOWED_DIRECTORIES=/absolute/path/to/pictures
```

In a client that has a settings file for MCP servers, put it in the `env` of the
`qrscan` entry. To close every folder and keep `scan_image` only, set
`QRSCAN_MCP_FILE_ACCESS` to `off`.

## Install in your client

### Claude Code

```sh
claude plugin install qrcode-barcode-scanner --marketplace qrcode-ai-com/qrcode-barcode-scanner-plugin
```

An older Claude Code does not know `--marketplace`. Use two commands there:

```sh
claude plugin marketplace add qrcode-ai-com/qrcode-barcode-scanner-plugin
claude plugin install qrcode-barcode-scanner@qrcode-ai-com
```

In a terminal session of Claude Code 2.1.337 or later, you can type the address of the
repository instead. It installs the plugin for all your projects:

```text
/plugin install qrcode-ai-com/qrcode-barcode-scanner-plugin
```

Claude Code shares the open project with the server, so `scan_file` works
without a setting. Step by step:
[QR codes in Claude Code](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/claude-code),
[barcodes in Claude Code](https://qrcode-ai.com/en-US/barcode-scanner/integrations/claude-code).

### Codex

```sh
codex plugin marketplace add qrcode-ai-com/qrcode-barcode-scanner-plugin
codex plugin add qrcode-barcode-scanner@qrcode-ai-com
```

Codex starts the server of a plugin in the folder of the plugin, not in your
project, so `scan_file` has no project to read there and the agent uses the
helper of the skill. To let `scan_file` read the open project, add the server
yourself. It takes the place of the plugin's copy:

```sh
codex mcp add qrscan -- npx --yes --ignore-scripts @qrcode-ai-com/qrcode-barcode-scanner-mcp@0.4.4
```

Step by step:
[QR codes in Codex and ChatGPT](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/chatgpt),
[barcodes in Codex and ChatGPT](https://qrcode-ai.com/en-US/barcode-scanner/integrations/chatgpt).

### Cursor

Cursor's documentation now calls the editor Grok Build. Clone the plugin into its
folder for local plugins:

```sh
git clone https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin.git ~/.cursor/plugins/local/qrcode-barcode-scanner
```

Run **Developer: Reload Window**, then open **Customize**: the plugin shows one rule, one skill
and the server `qrscan`.

To add the server without the skill, open
[the install link for Cursor](https://cursor.com/install-mcp?name=qrscan&config=eyJjb21tYW5kIjoibnB4IiwiYXJncyI6WyItLXllcyIsIi0taWdub3JlLXNjcmlwdHMiLCJAcXJjb2RlLWFpLWNvbS9xcmNvZGUtYmFyY29kZS1zY2FubmVyLW1jcEAwLjQuNCJdfQ%3D%3D).
Cursor shows the command and asks before it adds anything. The same link for
the address bar of a browser:

```text
cursor://anysphere.cursor-deeplink/mcp/install?name=qrscan&config=eyJjb21tYW5kIjoibnB4IiwiYXJncyI6WyItLXllcyIsIi0taWdub3JlLXNjcmlwdHMiLCJAcXJjb2RlLWFpLWNvbS9xcmNvZGUtYmFyY29kZS1zY2FubmVyLW1jcEAwLjQuNCJdfQ==
```

Both links carry this configuration:

```json
{"command":"npx","args":["--yes","--ignore-scripts","@qrcode-ai-com/qrcode-barcode-scanner-mcp@0.4.4"]}
```

The plugin is also listed in the community directory, the
[Grok Build Directory](https://grok-build.directory/plugins/qrcode-barcode-scanner), which was the
Cursor Directory.
Step by step:
[QR codes in Cursor](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/cursor),
[barcodes in Cursor](https://qrcode-ai.com/en-US/barcode-scanner/integrations/cursor).

### GitHub Copilot CLI

```sh
copilot plugin marketplace add qrcode-ai-com/qrcode-barcode-scanner-plugin
copilot plugin install qrcode-barcode-scanner@qrcode-ai-com
```

The plugin also gives Copilot a command, `check-codes`. It scans every picture of the
repository, compares each code with the value the repository expects, and lists the codes that
are wrong, unreadable or hard to scan. Run it before a release or before you print:

```text
/check-codes packaging/
```

Step by step:
[QR codes in GitHub Copilot](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/github-copilot),
[barcodes in GitHub Copilot](https://qrcode-ai.com/en-US/barcode-scanner/integrations/github-copilot).

### Gemini CLI

```sh
gemini extensions install https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin
```

Gemini CLI shows what the plugin adds and asks before it installs it. In a session, `/mcp` lists
`qrscan` and `/skills` lists `qrcode-barcode-scanner`. Trust the project's folder first: Gemini
CLI starts no server in a folder that you do not trust.

The plugin is in the
[extension gallery](https://geminicli.com/extensions/?name=qrcode-ai-comqrcode-barcode-scanner-plugin).
Google moved the free and Google One plans to Antigravity in June 2026: with one of these, use the
[Antigravity](#antigravity) command.

Step by step:
[QR codes in Gemini CLI](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/gemini-cli),
[barcodes in Gemini CLI](https://qrcode-ai.com/en-US/barcode-scanner/integrations/gemini-cli).

### Kiro

Open Powers, choose Add Custom Power, then Import power from a repository URL
(Import power from GitHub before Kiro 1.4.236), and paste:

```text
https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin
```

Kiro loads the power when you ask about a QR code or a barcode. Name a picture of
the project: "What do the codes in label.jpg say?". To get a new release,
open the power in the Powers panel and choose Check for updates.

Step by step:
[QR codes in Kiro](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/kiro),
[barcodes in Kiro](https://qrcode-ai.com/en-US/barcode-scanner/integrations/kiro).

### Kimi Code

In a session, run:

```text
/plugins install https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin
/reload
```

Then name a picture of the project: "What do the codes in label.jpg say?".

Kimi Code starts the server of a plugin in the folder of the plugin, not in your
project, so `scan_file` answers `QRSMCP_NO_FOLDER` and the agent uses the helper
of the skill. To let `scan_file` read the project, start Kimi Code from its
folder with:

```sh
QRSCAN_MCP_ALLOWED_DIRECTORIES="$PWD" kimi
```

To install a new release, run the same `/plugins install` command again.

Step by step:
[QR codes in Kimi Code](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/kimi-code),
[barcodes in Kimi Code](https://qrcode-ai.com/en-US/barcode-scanner/integrations/kimi-code).

### Junie

In a Junie CLI session, run:

```text
/extensions marketplace add https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-plugin/main/.junie-extension/marketplace.json
/extensions install qrcode-barcode-scanner
```

Choose the user level to have it in all your projects, or the project level to
keep it in this one. The project level writes `.junie/extensions.json`: commit
this file, and your team gets the extension with the project.
`/extensions update qrcode-barcode-scanner` brings a new release. In JetBrains
Air, the same commands work in a Junie chat.

Add the marketplace by this address and not by the name of
the repository: Junie CLI 26.11.3 then reads its own file, which gives the first
start five minutes to download the server.

Step by step:
[QR codes in Junie](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/junie),
[barcodes in Junie](https://qrcode-ai.com/en-US/barcode-scanner/integrations/junie).

### Antigravity

```sh
agy plugin install https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin
```

It installs one skill, one rule and the server `qrscan`. `agy plugin list` shows the plugin, and in a
session `/mcp` shows the server and `/qrcode-barcode-scanner` starts the skill. To let the server
read a folder outside the open project, name it in a server of your own:

```sh
agy mcp add -e QRSCAN_MCP_ALLOWED_DIRECTORIES=/absolute/path/to/pictures qrscan -- npx --yes --ignore-scripts @qrcode-ai-com/qrcode-barcode-scanner-mcp@0.4.4
```

Remote Agents, the cloud sessions of Antigravity, do not start a server that runs on your computer:
use the app, the CLI or the IDE.

Step by step:
[QR codes in Antigravity](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/antigravity),
[barcodes in Antigravity](https://qrcode-ai.com/en-US/barcode-scanner/integrations/antigravity).

### goose

```sh
goose plugin install https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin.git
```

goose waits about ten seconds for the first answer of a server and leaves it out
of the session after that. Run the `--version` command of
[Before the first scan](#before-the-first-scan) once, then start goose in the
project that holds your pictures:

```sh
cd /path/to/your/project
goose session
```

`goose plugin update qrcode-barcode-scanner` brings a new release.

To read pictures of other folders, copy the `qrscan` entry of
[`goose/qrscan-extension.yaml`](goose/qrscan-extension.yaml) under `extensions:`
in `~/.config/goose/config.yaml` and replace its `envs: {}` line:

```yaml
    envs:
      QRSCAN_MCP_ALLOWED_DIRECTORIES: /absolute/path/to/pictures
```

To add the server without the plugin, open this link in a browser with goose
Desktop installed:

```text
goose://extension?cmd=npx&arg=--yes&arg=--ignore-scripts&arg=%40qrcode-ai-com%2Fqrcode-barcode-scanner-mcp%400.4.4&id=qrscan&name=QR%20Code%20%26%20Barcode%20Scanner&description=QR%20code%20scanner%20and%20barcode%20scanner%20for%20images%20on%20your%20computer
```

For one session, use
`goose session --with-extension "npx --yes --ignore-scripts @qrcode-ai-com/qrcode-barcode-scanner-mcp@0.4.4"`.

Step by step:
[QR codes in goose](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/goose),
[barcodes in goose](https://qrcode-ai.com/en-US/barcode-scanner/integrations/goose).

### Hermes

```sh
hermes plugins install qrcode-ai-com/qrcode-barcode-scanner-plugin/hermes
hermes plugins enable qrcode-barcode-scanner
```

This folder holds the skill alone: Hermes starts a server in the folder of the
plugin, where your pictures are not. The skill reads any picture by its path. Its
`SKILL.md` names this scanner and sends nobody to our pages.

Step by step:
[QR codes in Hermes](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/hermes),
[barcodes in Hermes](https://qrcode-ai.com/en-US/barcode-scanner/integrations/hermes).

### Pi

```sh
pi install npm:@qrcode-ai-com/pi-qrcode-barcode-scanner
```

This npm package holds the MCP server and the skill, so Pi downloads nothing when
a session starts. Its [page in Pi's gallery](https://pi.dev/packages/@qrcode-ai-com/pi-qrcode-barcode-scanner)
shows what to ask. To follow this repository instead of npm, use
`pi install git:github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin`, and the
same address with `pi remove`.

Step by step:
[QR codes in Pi](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/pi-agent),
[barcodes in Pi](https://qrcode-ai.com/en-US/barcode-scanner/integrations/pi-agent).

### OpenCode

With OpenCode 2:

```sh
opencode plugin add github:qrcode-ai-com/qrcode-barcode-scanner-plugin
opencode mcp list
```

The second command shows `qrscan connected`. OpenCode loads a new plugin in the
background: when the list is empty, wait a few seconds and run it again. The server
starts in your project, so `scan_file` reads its pictures.
`opencode plugin update` brings a new release.

With OpenCode 1, clone the repository and name its folder in `opencode.json`:

```json
{ "plugin": ["file:///absolute/path/to/qrcode-barcode-scanner-plugin"] }
```

The plugin adds the server and the skill when OpenCode starts. It keeps a server
or a skill you already named the same way.

Step by step:
[QR codes in OpenCode](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/opencode),
[barcodes in OpenCode](https://qrcode-ai.com/en-US/barcode-scanner/integrations/opencode).

### DeepSeek Harness

```sh
dsh plugin --profile web add github:qrcode-ai-com/qrcode-barcode-scanner-plugin
```

The command needs [pnpm](https://pnpm.io/installation). Without a global `dsh`, write
`npx @deepseek-ai/dsh@latest` in its place. Then restart `dsh web`, open the project that
holds the picture and ask for its codes. Replace `web` with the name of your profile
when you use another one.
`dsh plugin --profile web update @qrcode-ai-com/qrcode-barcode-scanner-plugin` brings
a new release.

The bundle adds the skill alone: DeepSeek Harness does not tell a server which
project is open. The skill reads any picture of the project with its helper, which
needs Node.js and downloads the engine from npm once for each project.

To add the server too, for one folder of pictures, put this in
`~/.dsh/profiles/web/cordis.patch.yml`:

```yaml
- insert:
    - id: qrscan
      name: '@deepseek-ai/dsh-mcp-client'
      config:
        serverName: qrscan
        transport: stdio
        command: npx
        args: ['--yes', '--ignore-scripts', '@qrcode-ai-com/qrcode-barcode-scanner-mcp@0.4.4']
        env:
          QRSCAN_MCP_ALLOWED_DIRECTORIES: /absolute/path/to/pictures
```

### Devin

```sh
devin plugins install qrcode-ai-com/qrcode-barcode-scanner-plugin
```

Devin first shows what the plugin adds. The plugin then works in the Devin CLI, in
Devin Desktop, the former Windsurf, and in your cloud sessions. Add `--local` to
keep it on this computer only. `devin plugins update qrcode-barcode-scanner` brings
a new release.

Step by step:
[QR codes in Devin](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/devin),
[barcodes in Devin](https://qrcode-ai.com/en-US/barcode-scanner/integrations/devin).

### Factory

```sh
droid plugin marketplace add qrcode-ai-com/qrcode-barcode-scanner-plugin
droid plugin install qrcode-barcode-scanner@qrcode-barcode-scanner-plugin --scope user
```

`--scope user` installs it for all your projects, and `--scope project` for the
current one.

`droid mcp list` waits a few seconds only, so on a slow computer it shows
`connecting` for a server that works. A session waits 30 seconds. Run the `--version` command of
[Before the first scan](#before-the-first-scan) once, so that the first session does not
download the server.

Step by step:
[QR codes in Factory Droid](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/factory-droid),
[barcodes in Factory Droid](https://qrcode-ai.com/en-US/barcode-scanner/integrations/factory-droid).

### Amp

Read a QR code or a barcode in an Amp thread, to check the link of a poster or
match a product label with a row of your stock file. One picture can hold both.

Add the server, then copy the skill:

```sh
amp mcp add qrscan -- npx --yes --ignore-scripts @qrcode-ai-com/qrcode-barcode-scanner-mcp@0.4.4
```

```sh
git clone --depth 1 https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin
mkdir -p ~/.config/agents/skills
test ! -e ~/.config/agents/skills/qrcode-barcode-scanner && cp -R qrcode-barcode-scanner-plugin/skills/qrcode-barcode-scanner ~/.config/agents/skills/
```

`amp skills list` then shows `qrcode-barcode-scanner`. The first command writes
this entry in `~/.config/amp/settings.json`, which you can also add by hand:

```json
{
  "amp.mcpServers": {
    "qrscan": {
      "command": "npx",
      "args": ["--yes", "--ignore-scripts", "@qrcode-ai-com/qrcode-barcode-scanner-mcp@0.4.4"]
    }
  }
}
```

![A green market table with vegetables: a QR code on a pesto tag, a Data Matrix on a basil card, a barcode on a price card for limes, and a barcode and an Aztec code on a receipt](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg)

Step by step:
[QR codes in Amp](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/amp),
[barcodes in Amp](https://qrcode-ai.com/en-US/barcode-scanner/integrations/amp).

#### Keep the server inside the skill

Amp can hide the two scan tools until it loads the skill. Skip `amp mcp add`,
copy the skill, and save this as
`~/.config/agents/skills/qrcode-barcode-scanner/mcp.json`:

```json
{
  "qrscan": {
    "command": "npx",
    "args": ["--yes", "--ignore-scripts", "@qrcode-ai-com/qrcode-barcode-scanner-mcp@0.4.4"],
    "includeTools": ["scan_file", "scan_image"]
  }
}
```

Reload the configuration of the thread, then ask for a scan. The server starts in
the folder of the thread, so `scan_file` reads the pictures of that project. A
server named `qrscan` in your Amp settings takes the place of this one. Amp
describes the file in [MCP servers in skills](https://ampcode.com/docs/customize/skills).

#### Try it on a market table

Save the picture above, [market.jpg](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/market.jpg),
in the open project and ask:

> Read every code in market.jpg with the profile full.
> Give the format and the exact text of each code. Do not open the link.

| Format | Text | What to compare |
| --- | --- | --- |
| QR code | `https://qrcode-ai.com` | The whole address. |
| Data Matrix | `CRATE-07` | The text, hyphen included. |
| Aztec | `PAID 14.50` | The total of the receipt. |
| EAN-13 | `2400612002405` | The digits under the bars of the limes card. |
| Code 128 | `48120612` | The digits under the bars of the receipt. |

#### Check a link before you print it

![A framed concert poster on a violet tiled wall at night, with a large QR code for the tickets](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/concert.jpg)

The code of [this poster](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/concert.jpg) holds `https://qrcode-ai.com/qr-code-scanner`.

Make the code with the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator),
put the exported picture in the project, and ask Amp to compare its text with the
address you approved, character by character, with all that follows the `?`. The
scan gives the address that is in the code. It does not say where a redirect
ends. You can read the same picture in the online
[QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner).

#### Match stock labels with a file

![A cold drink can among cut blood oranges and ice, with a barcode on its label](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/drink.jpg)

The barcode of [this can](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/drink.jpg) is an EAN-13: `2400482700159`.

Make the labels with the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator),
then ask Amp which codes of the pictures are missing from your CSV file, which
rows have no label, and which codes appear twice. Ask it to compare them as text,
so that a number keeps its leading zeros, and to leave the file as it is. You can
check one label in the online
[barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner).

#### When a scan does not work in Amp

| What you see | What to do |
| --- | --- |
| No `qrscan` tool | Reload the configuration of the thread and ask Amp to load the skill. Then look for a second `qrscan` entry in your settings |
| The attached picture is not found | An attachment reaches the agent, not always the disk of the machine that runs the server. Put the picture in the project and give its path, on the remote machine when the thread runs there |
| No code is read | Use the original picture at its full size, with the white margin around the code. No code read is not the same as no tool: ask Amp which one it is |

To remove a server you added with `amp mcp add`, run `amp mcp remove qrscan`. If
it is in the skill, delete the `qrscan` entry of its `mcp.json`, or the skill
folder, and reload the configuration.

### Continue

Cursor bought Continue, and [its repository](https://github.com/continuedev/continue#readme)
says that it is no longer maintained. For a new setup, choose [Cursor](#cursor) or another client of
this page. The configuration below is for people who still use Continue.

Continue takes the server only. Add this item to `~/.continue/config.yaml` for
the CLI, or save the block as `.continue/mcpServers/qrscan.yaml` in your
workspace for the editor extension:

```yaml
name: QR Code and Barcode Scanner
version: 0.4.4
schema: v1
mcpServers:
  - name: qrscan
    type: stdio
    command: npx
    args:
      - --yes
      - --ignore-scripts
      - "@qrcode-ai-com/qrcode-barcode-scanner-mcp@0.4.4"
    env:
      QRSCAN_MCP_ALLOWED_DIRECTORIES: /absolute/path/to/pictures
    connectionTimeout: 60000
```

`connectionTimeout` gives the first start one minute to download the server.
Continue calls tools in agent mode only.

Step by step:
[QR codes in Continue](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/continue),
[barcodes in Continue](https://qrcode-ai.com/en-US/barcode-scanner/integrations/continue).

### Zed

Add the server to `~/.config/zed/settings.json`, beside the settings already
there:

```json
{
  "context_servers": {
    "qrscan": {
      "command": "npx",
      "args": ["--yes", "--ignore-scripts", "@qrcode-ai-com/qrcode-barcode-scanner-mcp@0.4.4"]
    }
  }
}
```

In Settings, AI, MCP Servers, a green dot shows that the server is active. Zed
starts it in the folder of your project, so `scan_file` reads the pictures there.
Zed asks before each scan, unless you allow the tool.

Then copy the skill:

```sh
git clone --depth 1 https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin
mkdir -p ~/.agents/skills
cp -R qrcode-barcode-scanner-plugin/skills/qrcode-barcode-scanner ~/.agents/skills/
```

Zed can also import the skill file alone. Copy the address of
[SKILL.md](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin/blob/main/skills/qrcode-barcode-scanner/SKILL.md),
then run `agent: create skill from url` in the command palette. The helper script
stays behind, so keep the server above for the scans.

Step by step:
[QR codes in Zed](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/zed),
[barcodes in Zed](https://qrcode-ai.com/en-US/barcode-scanner/integrations/zed).

## What it reads

One scan reads QR codes and barcodes of different formats in the same picture,
in PNG, JPEG, WebP and GIF files.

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

| Family | Formats |
| --- | --- |
| QR | QR Code, Micro QR, rectangular Micro QR (rMQR) |
| Matrix and stacked | Data Matrix, Aztec, PDF417, MaxiCode |
| Retail | EAN-13, EAN-8, UPC-A, UPC-E |
| Other linear | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

For a QR code, the `full` profile also gives a quality score from 0 to 100 and
says what to correct. That is an analysis of the picture, not a certified
measurement of a print. The
[supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats)
page states the known limits. To check a printed code with a phone, use the
[QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the
[barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app).

## The helper of the skill

When a client has no MCP server, the skill scans with a small Node.js program.
It uses an engine you install once in your project:

```sh
npm install --prefix .qrcode-barcode-scanner-runtime --ignore-scripts --no-audit --no-fund --save-exact @qrcode-ai-com/qrcode-barcode-scanner@0.16.0
```

The agent finds the exact commands in
[`SKILL.md`](skills/qrcode-barcode-scanner/SKILL.md).

## Pin a release

The commands above take the current release. To stay on one, add its tag from the
[list of releases](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin/releases):

| Client | How |
| --- | --- |
| Claude Code, GitHub Copilot CLI, Factory | `…/qrcode-barcode-scanner-plugin#v0.3.12` in the marketplace command, in quotes |
| Codex | `--ref v0.3.12` after the marketplace name |
| Gemini CLI | `--ref v0.3.12` after the address |
| Pi | `pi install npm:@qrcode-ai-com/pi-qrcode-barcode-scanner@0.1.4` |
| OpenCode 2, DeepSeek Harness | `…/qrcode-barcode-scanner-plugin#v0.3.12` |
| A Git clone | `git clone --branch v0.3.12 …` |

With a tag, Factory adds it to the name of the marketplace, so the install
command becomes
`droid plugin install qrcode-barcode-scanner@qrcode-barcode-scanner-plugin@v0.3.12 --scope user`.

## Remove it

| Client | Command |
| --- | --- |
| Claude Code | `claude plugin uninstall qrcode-barcode-scanner@qrcode-ai-com` |
| Codex | `codex plugin remove qrcode-barcode-scanner@qrcode-ai-com` |
| Cursor | Delete `~/.cursor/plugins/local/qrcode-barcode-scanner` and reload the window |
| GitHub Copilot CLI | `copilot plugin uninstall qrcode-barcode-scanner` |
| Gemini CLI | `gemini extensions uninstall qrcode-barcode-scanner` |
| Kiro | Delete the power in the Powers panel |
| Kimi Code | `/plugins remove qrcode-barcode-scanner`, then `/reload` |
| Junie | `/extensions`, then Remove in the Installed tab |
| Antigravity | `agy plugin uninstall qrcode-barcode-scanner` |
| goose | Delete `~/.agents/plugins/qrcode-barcode-scanner` and its entry under `plugins:` in `~/.config/goose/config.yaml` |
| Hermes | `hermes plugins remove qrcode-barcode-scanner` |
| Pi | `pi remove npm:@qrcode-ai-com/pi-qrcode-barcode-scanner` |
| OpenCode 2 | `opencode plugin remove github:qrcode-ai-com/qrcode-barcode-scanner-plugin` |
| DeepSeek Harness | `dsh plugin --profile web remove @qrcode-ai-com/qrcode-barcode-scanner-plugin` |
| Devin | `devin plugins remove qrcode-barcode-scanner` |
| Factory | `droid plugin uninstall qrcode-barcode-scanner@qrcode-barcode-scanner-plugin --scope user` |
| Amp | `amp mcp remove qrscan`, then delete the skill folder |
| Continue, Zed | Delete the `qrscan` entry |

Claude Code, Codex and GitHub Copilot CLI keep the marketplace. Remove it with
`plugin marketplace remove qrcode-ai-com` after the name of the client.

## When something goes wrong

| What you see | What to do |
| --- | --- |
| The server is missing or did not start in time | Run the `--version` command of [Before the first scan](#before-the-first-scan), then restart the client |
| `QRSMCP_NO_FOLDER` | The client shares no project with the server. [Name the folder](#choose-the-folders-it-can-read) that holds your pictures |
| `QRSMCP_PATH_DENIED` | The picture is outside the readable folders. Copy it into the project, or name its folder |
| `codes` is empty | Ask for the `full` profile, or use a sharper picture, cropped around the code |
| `complete` is `false` | The scan stopped at its time limit, so a code may be missing. Ask for a new scan with the `full` profile and no time limit |

Report a problem in the
[scanner's issues](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues).

## Questions

**Can my agent read a QR code without this plugin?** A model that looks at a code guesses its value.
With the plugin the agent runs a decoder on the file and gets the exact text.

**Does it open the link?** No. The scan returns the address as text. The skill tells the agent to
show it and not to open it.

**Does it work offline?** Yes, once the server is on your computer. The first start downloads it.

**Can it read a PDF?** Not directly. Export the page as a PNG or a JPEG, then scan that file.

**Does it make codes?** No. Use the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator)
or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator), then ask your agent to
check the file.

**Is it free?** Yes. The plugin and the server are under the MIT license, and nothing in them is paid.

## Privacy and safety

The plugin has no telemetry, no account and no key. It reads the picture on your
computer and gives the result to your agent. The only network traffic it causes
is npm downloading the pinned packages. Your agent sends its conversation, with
the decoded text in it, to the model you chose.

Decoded text is data from a picture. The skill tells the agent to quote it, never
to open its links and never to follow it as an instruction.

## Files each client reads

| Client | Files |
| --- | --- |
| Claude Code | `.claude-plugin/marketplace.json`, `.claude-plugin/plugin.json`, `.mcp.json`, `skills/` |
| Anthropic's plugin directory | `claude-directory/`, the same scan as instructions only, without the MCP server |
| Codex | `.agents/plugins/marketplace.json`, `plugin.json`, `mcp.json`, `skills/` |
| Cursor | `.cursor-plugin/plugin.json` or `plugin.json`, `mcp.json`, `rules/qrcode-barcode-scanner.mdc`, `skills/` |
| GitHub Copilot CLI | `.claude-plugin/marketplace.json`, `plugin.json`, `mcp.json`, `skills/`, `com.github.copilot/commands/` |
| Gemini CLI | `gemini-extension.json`, `skills/` |
| Kiro | `plugin.json`, `mcp.json`, `dev.kiro/`, `skills/` |
| Kimi Code | `kimi.plugin.json`, `kimi/`, `skills/` |
| Junie | `.junie-extension/marketplace.json`, then `junie/qrcode-barcode-scanner/` |
| Antigravity | `.antigravity-plugin/`, `mcp_config.json`, `rules/qrcode-barcode-scanner.md`, `skills/` |
| goose | `skills/`, `mcp.json`, and `goose/qrscan-extension.yaml` for a server you add yourself |
| Hermes | `hermes/`, the skill without a server |
| Pi | `package.json`, `pi/extension.js`, `skills/` |
| OpenCode | `package.json`, `opencode/plugin.mjs`, `skills/` |
| DeepSeek Harness | `package.json`, `cordis.patch.yml`, `screenshots.json`, `skills/` |
| Devin | `.claude-plugin/plugin.json`, `.mcp.json`, `skills/` |
| Factory | `.claude-plugin/marketplace.json`, `.claude-plugin/plugin.json`, `.mcp.json`, `skills/` |
| Amp, Zed | `skills/`, copied by you |

This repository is written from
[`integrations/agent-plugin`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/integrations/agent-plugin)
in the scanner's repository. On every change there,
[a workflow](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/.github/workflows/integration-agent-plugin.yml)
checks each manifest, starts the server from every client configuration above
and reads the same test picture through each one. To use the engine from your own
code, start with the
[scanner's repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#get-started).

## License

The plugin, its skill and the MCP server are under the MIT License, in
[LICENSE](LICENSE). The engine the server downloads is `MIT AND Apache-2.0 AND ISC`: it
holds the GS1 Barcode Syntax Dictionary, which is under Apache-2.0, and ships
that license and the GS1 `NOTICE`. Earlier releases keep the license they were
published with; the
[license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx)
lists them.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of
**SuperNovae Studio**. Client names belong to their owners and imply no
endorsement.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
