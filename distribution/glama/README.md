![QR Code & Barcode Scanner MCP: the MCP mark, the client configuration that starts the server, and a QR code and a barcode being read](https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-mcp-dark.gif?v=2a78e7c4f1a8)

# QR Code & Barcode Scanner MCP server

[![qrcode-ai-com/qrcode-barcode-scanner-mcp MCP server](https://glama.ai/mcp/servers/qrcode-ai-com/qrcode-barcode-scanner-mcp/badges/score.svg)](https://glama.ai/mcp/servers/qrcode-ai-com/qrcode-barcode-scanner-mcp)

Give your AI assistant a QR code reader and a barcode reader. This MCP server
reads the codes in a picture on your computer: QR Code, Data Matrix, EAN, UPC,
Code 128 and more, several in one scan. It works offline, without an account or
an API key, and no picture is uploaded.

## Add it to your client

Put this in the configuration of Claude Desktop, Cursor, Cline or any client
that reads `mcpServers`:

```json
{
  "mcpServers": {
    "qrscan": {
      "command": "npx",
      "args": ["-y", "--ignore-scripts", "@qrcode-ai-com/qrcode-barcode-scanner-mcp@0.4.4"],
      "env": { "QRSCAN_MCP_ALLOWED_DIRECTORIES": "/Users/me/Pictures/labels" }
    }
  }
}
```

Replace the folder with the one that holds your pictures: the server reads files
there and nowhere else. Cursor tells the server which project is open, so there
you can leave the `env` line out. Claude Desktop and Cline do not, so keep it.
It needs Node.js 22.19 or later on the 22 line, or 24
and later. The first start downloads the server from npm, so it takes longer
than the next ones.

Then ask, with the path of a picture:

> Read the codes in /Users/me/Pictures/labels/market.jpg.

For this [sample picture of a market table](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/market.jpg),
the assistant gets five values from one scan:

```text
QR Code      https://qrcode-ai.com
Data Matrix  CRATE-07
Aztec        PAID 14.50
EAN-13       2400612002405
Code 128     48120612
```

![A green market table seen from above, with five codes outlined and numbered: a QR code on a pesto tag, a Data Matrix on a red basil card, an Aztec code and a Code 128 on a receipt, and an EAN-13 on a lime sticker. Their five values are listed beside the picture.](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-dark.jpg?v=c7f0a8f02ed0)

Other questions that fit:

- List the value and the format of every code on this delivery label.
- Give me the barcode number of each photo in this folder, as a table.
- Which address does the QR code of menu.png hold? Do not open it.

For Claude Code, Codex, VS Code, Zed and other clients, follow the
[MCP guide for QR codes](https://qrcode-ai.com/en-US/qr-code-scanner/mcp) or the
[MCP guide for barcodes](https://qrcode-ai.com/en-US/barcode-scanner/mcp). To
scan one code without installing anything, open the online
[QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or
[barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner).

## How it works

![Give your agent a scanner, as an MCP server on npm, an OpenClaw plugin or a portable skill, in three steps: connect the host and choose the tool, send the image to the server, review the report.](https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/journey-agents-dark.gif?v=a3fbd4eae243)

Connect the client, let the assistant send the picture to the server, then read the
values it reports.

## Tools

- **`scan_file`** reads a picture by its path, inside the folders you allow. Use
  it for photos, screenshots, labels, invoices and tickets saved as PNG, JPEG,
  WebP or GIF.
- **`scan_image`** reads the bytes of a picture as base64, for a program that
  holds the image in memory.

Both tools only read. The answer starts with `codes`: the format, the exact text
and the kind of each code. `complete` is `false` when codes may be missing, and
`note` then says what to do. The full report follows, with the bytes of each
code, its place in the picture and, for QR codes, a quality score.
`profile` chooses the depth: `fast` is the default, `full` searches longer, and
`frame` is for camera pictures. An empty list is a normal answer, and it is the
one you get for this picture: there is no code in it.

![A flat white and a croissant on a sunny cafe table, with no code in the picture](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/objects/coffee-without-code.jpg?v=3f8d2d4cf293)

## Try it on Glama

The container that Glama runs holds the picture above. Call `scan_file` in Glama's
inspector with this path, and you get the five values:

```json
{ "path": "/samples/market.jpg" }
```

A second picture shows a parcel. Its label has a QR code and the Code 128 barcode
`STOCK-4827`: `/samples/parcel.jpg`. Any other path is refused with
`QRSMCP_PATH_DENIED`: the server reads the folder it was given and nothing else.

<!-- qrcode-ai-readme-actions:v2 -->

In this film an AI agent renames six photos by their barcode, checks a poster before it is printed and counts the stock of a shelf, in 36 seconds: [watch it on YouTube](https://www.youtube.com/watch?v=VS0ejJbG1rA), with captions in 40 languages.

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[Ask ChatGPT](https://chatgpt.com/?q=What%20can%20an%20AI%20client%20do%20with%20this%20MCP%20server%2C%20and%20how%20does%20Glama%20start%20it%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20MCP%20server%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Give%20your%20AI%20assistant%20a%20QR%20code%20reader%20and%20a%20barcode%20reader.%20This%20MCP%20server%20reads%20the%20codes%20in%20a%20picture%20on%20your%20computer%3A%20QR%20Code%2C%20Data%20Matrix%2C%20EAN%2C%20UPC%2C%20Code%20128%20and%20more%2C%20several%20in%20one%20scan.%20It%20works%20offline%2C%20without%20an%20account%20or%20an%20API%20key%2C%20and%20no%20picture%20is%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fglama%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator) ·
[Ask Claude](https://claude.ai/new?q=What%20can%20an%20AI%20client%20do%20with%20this%20MCP%20server%2C%20and%20how%20does%20Glama%20start%20it%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20MCP%20server%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Give%20your%20AI%20assistant%20a%20QR%20code%20reader%20and%20a%20barcode%20reader.%20This%20MCP%20server%20reads%20the%20codes%20in%20a%20picture%20on%20your%20computer%3A%20QR%20Code%2C%20Data%20Matrix%2C%20EAN%2C%20UPC%2C%20Code%20128%20and%20more%2C%20several%20in%20one%20scan.%20It%20works%20offline%2C%20without%20an%20account%20or%20an%20API%20key%2C%20and%20no%20picture%20is%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fglama%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator) ·
[Ask Gemini](https://gemini.google.com/) ·
[Ask Grok](https://grok.com/?q=What%20can%20an%20AI%20client%20do%20with%20this%20MCP%20server%2C%20and%20how%20does%20Glama%20start%20it%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20MCP%20server%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Give%20your%20AI%20assistant%20a%20QR%20code%20reader%20and%20a%20barcode%20reader.%20This%20MCP%20server%20reads%20the%20codes%20in%20a%20picture%20on%20your%20computer%3A%20QR%20Code%2C%20Data%20Matrix%2C%20EAN%2C%20UPC%2C%20Code%20128%20and%20more%2C%20several%20in%20one%20scan.%20It%20works%20offline%2C%20without%20an%20account%20or%20an%20API%20key%2C%20and%20no%20picture%20is%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fglama%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator) ·
[Ask Perplexity](https://www.perplexity.ai/?q=What%20can%20an%20AI%20client%20do%20with%20this%20MCP%20server%2C%20and%20how%20does%20Glama%20start%20it%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20MCP%20server%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Give%20your%20AI%20assistant%20a%20QR%20code%20reader%20and%20a%20barcode%20reader.%20This%20MCP%20server%20reads%20the%20codes%20in%20a%20picture%20on%20your%20computer%3A%20QR%20Code%2C%20Data%20Matrix%2C%20EAN%2C%20UPC%2C%20Code%20128%20and%20more%2C%20several%20in%20one%20scan.%20It%20works%20offline%2C%20without%20an%20account%20or%20an%20API%20key%2C%20and%20no%20picture%20is%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fglama%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fmcp%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator) ·
[Ask Copilot](https://copilot.com/) ·
[Ask DeepSeek](https://chat.deepseek.com/) ·
[Ask Meta AI](https://www.meta.ai/) ·
[Ask Qwen](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

**Copy the plain-text prompt**

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
What can an AI client do with this MCP server, and how does Glama start it? This is about QR Code & Barcode Scanner MCP server, open source and published by QR Code AI. Provided README context (verify against the sources): Give your AI assistant a QR code reader and a barcode reader. This MCP server reads the codes in a picture on your computer: QR Code, Data Matrix, EAN, UPC, Code 128 and more, several in one scan. It works offline, without an account or an API key, and no picture is uploaded. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/glama/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/mcp https://qrcode-ai.com/en-US/barcode-scanner/mcp https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

<!-- /qrcode-ai-readme-actions:v2 -->

## What it reads

![The code families the engine reads: QR codes, matrix and stacked codes such as Data Matrix, retail barcodes such as EAN-13, and other linear barcodes such as Code 128](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-dark.gif?v=5ff78a54fe52)

- QR: QR Code, Micro QR, rectangular Micro QR (rMQR)
- Matrix and stacked: Data Matrix, Aztec, PDF417, MaxiCode
- Retail: EAN-13, EAN-8, UPC-A, UPC-E
- Other linear: Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen

The [supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats)
page states the known limits.

## Make a code to test with

Make a picture with the
[QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the
[barcode generator](https://qrcode-ai.com/en-US/barcode-generator). For a label
with both, encode a web address with the
[QR code generator for links](https://qrcode-ai.com/en-US/qr-code-generator/link)
and a stock number with the
[Code 128 generator](https://qrcode-ai.com/en-US/barcode-generator/code-128).
Compare a printed code on a phone with the
[QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the
[barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app).

## Privacy

The server makes no network request, sends no telemetry and never opens a link it
reads. Your assistant sends its conversation, with the decoded text in it, to its
model provider. Decoded text is data from a picture and can hold instructions:
treat it as data.

## Run it in a container

From a checkout of the
[listing repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-mcp):

```sh
docker build -t qrscan-mcp .
docker run -i --rm --network none --read-only --cap-drop ALL \
  --mount type=bind,src=/Users/me/Pictures/labels,dst=/samples,readonly qrscan-mcp
```

The image runs the published npm package as a user without rights, needs no
network and writes nothing. Without the `--mount` option it reads its own two
sample pictures.

## More

The [page of the server](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/mcp/README.md)
describes every setting, error and limit. The same engine is available for Rust,
Node.js, the browser, Python, Go and PHP in the
[scanner repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust):

![One engine in the language you write: Rust on crates.io, Node.js and the browser on npm, Python on PyPI, Go, PHP, and the qrscan command line](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/runtimes-dark.png?v=57c63428574b)

To report a problem,
[open an issue](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues).

## License

The MCP server is under the MIT License. The scanner engine is
`MIT AND Apache-2.0 AND ISC`: it holds the GS1 Barcode Syntax Dictionary, which is under
Apache-2.0, and a QR code search derived from quirc, under ISC. npm installs both with their license files.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of
**SuperNovae Studio**.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
