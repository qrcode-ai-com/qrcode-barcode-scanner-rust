<p align="center">
  <a href="https://clawhub.ai/qrcode-ai-com/plugins/qrcode-barcode-scanner">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-openclaw-dark.gif?v=1f0426b53a0d">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-openclaw-light.gif?v=1e1b8add7eb1" alt="QR Code &amp; Barcode Scanner for OpenClaw: the OpenClaw logo, the commands that install and enable the bundle, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner for OpenClaw

Your OpenClaw agent can read the QR codes and barcodes in a picture with this
plugin: a photo sent in a chat, a screenshot, a label or a ticket. It adds a
[QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and a
[barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) that run on your
computer, without an account or an API key. No picture is uploaded.

## Install

You need Node.js **22.19 or later on the 22 line, or 24 and later**. OpenClaw
itself may ask for a newer one.

```sh
openclaw plugins install clawhub:@qrcode-ai-com/qrcode-barcode-scanner
openclaw plugins inspect qrcode-barcode-scanner
```

OpenClaw shows what the plugin contains and asks for your consent. Without a
prompt, read the
[plugin page](https://clawhub.ai/qrcode-ai-com/plugins/qrcode-barcode-scanner)
and add `--accept-capabilities`.

The archive holds no program for your computer. Download the scanner once, in
the folder that `inspect` shows:

```sh
cd /absolute/path/to/installed/qrcode-barcode-scanner
node scripts/setup.mjs
openclaw plugins enable qrcode-barcode-scanner
```

The setup installs one exact version of the
[MCP server](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-mcp)
from npm, without running install scripts, then loads the scanner and checks its
version and license.

Then send [parcel.jpg](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/parcel.jpg)
to your agent and ask:

> Which codes are in this picture?

The label holds one QR code and one Code 128 barcode. The agent gets
`https://qrc-ai.com/76xMa` and `STOCK-4827` from one scan.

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

To make a picture to test with, use the
[QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the
[barcode generator](https://qrcode-ai.com/en-US/barcode-generator). For a pair
like the one above, encode a web address with the
[QR code generator for links](https://qrcode-ai.com/en-US/qr-code-generator/link)
and a stock number with the
[Code 128 generator](https://qrcode-ai.com/en-US/barcode-generator/code-128).
The [OpenClaw guide for QR codes](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/openclaw)
and the [OpenClaw guide for barcodes](https://qrcode-ai.com/en-US/barcode-scanner/integrations/openclaw)
show each step.

## Five codes in one picture

Send [market.jpg](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/market.jpg)
and ask:

> Read every code in this picture with the full profile. Give the format and the
> exact text of each one.

![A market table seen from above: five codes on four printed labels among limes, basil, asparagus and radishes](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg)

| Format | Exact text |
| --- | --- |
| QR code | `https://qrcode-ai.com` |
| Data Matrix | `CRATE-07` |
| Aztec | `PAID 14.50` |
| EAN-13 | `2400612002405` |
| Code 128 | `48120612` |

When a picture holds no code, the scan answers with an empty list. The agent says
so and does not guess a value.

The tutorial
[Let an AI assistant read QR codes and barcodes](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/tutorials/ai-agents)
shows more pictures and what to ask.

## What the plugin adds

| Part | Version | What it does |
| --- | --- | --- |
| Skill `qrcode-barcode-scanner` | 0.2.12 | Tells the agent when to scan and how to report a value exactly. Its helper scans a file. |
| MCP server `qrscan` | 0.4.4 | `scan_file` reads a picture in a folder you name. `scan_image` reads picture bytes a program already holds. |
| Scanner engine | 0.16.0 | Decodes the picture. The skill and the server use the same copy. |

The skill works as soon as the setup is done. OpenClaw starts the server in the
folder of the plugin, so `scan_file` has no project to read there. To use it, add
your own `qrscan` entry to the OpenClaw configuration, with the folder of your
pictures:

```json
{
  "mcp": {
    "servers": {
      "qrscan": {
        "command": "node",
        "args": ["/absolute/path/to/installed/qrcode-barcode-scanner/runtime/node_modules/@qrcode-ai-com/qrcode-barcode-scanner-mcp/src/cli.mjs"],
        "env": { "QRSCAN_MCP_ALLOWED_DIRECTORIES": "/absolute/path/to/pictures" }
      }
    }
  }
}
```

The [page of the server](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/mcp/README.md)
describes its settings, its answers and its errors.

## Scan a file yourself

In the folder of the plugin, after the setup:

```sh
node skills/qrcode-barcode-scanner/scripts/scan.mjs --engine-root ./runtime --profile fast -- /absolute/path/to/picture.png
```

The report goes to stdout as JSON. Each entry of `detections` is one code:
`symbology` is its format and `content.text` its text. The exit code is `0` when
a code was read, `1` when there is none and `2` when the scan could not run.

<!-- qrcode-ai-readme-actions:v2 -->

In this film an AI agent renames six photos by their barcode, checks a poster before it is printed and counts the stock of a shelf, in 36 seconds: [watch it on YouTube](https://www.youtube.com/watch?v=VS0ejJbG1rA), with captions in 40 languages.

[![Film: a blue parcel with a barcode on its label, and the words Your agent can read this](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/agents.jpg?v=a303a5b9e563)](https://www.youtube.com/watch?v=VS0ejJbG1rA)

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20install%20this%20scanner%20in%20OpenClaw%2C%20and%20what%20must%20I%20prepare%20before%20I%20enable%20it%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20OpenClaw%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Your%20OpenClaw%20agent%20can%20read%20the%20QR%20codes%20and%20barcodes%20in%20a%20picture%20with%20this%20plugin%3A%20a%20photo%20sent%20in%20a%20chat%2C%20a%20screenshot%2C%20a%20label%20or%20a%20ticket.%20It%20adds%20a%20QR%20code%20scanner%20and%20a%20barcode%20scanner%20that%20run%20on%20your%20computer%2C%20without%20an%20account%20or%20an%20API%20key.%20No%20picture%20is%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fopenclaw%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fopenclaw%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fopenclaw%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20install%20this%20scanner%20in%20OpenClaw%2C%20and%20what%20must%20I%20prepare%20before%20I%20enable%20it%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20OpenClaw%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Your%20OpenClaw%20agent%20can%20read%20the%20QR%20codes%20and%20barcodes%20in%20a%20picture%20with%20this%20plugin%3A%20a%20photo%20sent%20in%20a%20chat%2C%20a%20screenshot%2C%20a%20label%20or%20a%20ticket.%20It%20adds%20a%20QR%20code%20scanner%20and%20a%20barcode%20scanner%20that%20run%20on%20your%20computer%2C%20without%20an%20account%20or%20an%20API%20key.%20No%20picture%20is%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fopenclaw%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fopenclaw%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fopenclaw%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20install%20this%20scanner%20in%20OpenClaw%2C%20and%20what%20must%20I%20prepare%20before%20I%20enable%20it%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20OpenClaw%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Your%20OpenClaw%20agent%20can%20read%20the%20QR%20codes%20and%20barcodes%20in%20a%20picture%20with%20this%20plugin%3A%20a%20photo%20sent%20in%20a%20chat%2C%20a%20screenshot%2C%20a%20label%20or%20a%20ticket.%20It%20adds%20a%20QR%20code%20scanner%20and%20a%20barcode%20scanner%20that%20run%20on%20your%20computer%2C%20without%20an%20account%20or%20an%20API%20key.%20No%20picture%20is%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fopenclaw%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fopenclaw%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fopenclaw%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20install%20this%20scanner%20in%20OpenClaw%2C%20and%20what%20must%20I%20prepare%20before%20I%20enable%20it%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20OpenClaw%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Your%20OpenClaw%20agent%20can%20read%20the%20QR%20codes%20and%20barcodes%20in%20a%20picture%20with%20this%20plugin%3A%20a%20photo%20sent%20in%20a%20chat%2C%20a%20screenshot%2C%20a%20label%20or%20a%20ticket.%20It%20adds%20a%20QR%20code%20scanner%20and%20a%20barcode%20scanner%20that%20run%20on%20your%20computer%2C%20without%20an%20account%20or%20an%20API%20key.%20No%20picture%20is%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fopenclaw%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fopenclaw%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fopenclaw%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I install this scanner in OpenClaw, and what must I prepare before I enable it? This is about QR Code & Barcode Scanner for OpenClaw, open source and published by QR Code AI. Provided README context (verify against the sources): Your OpenClaw agent can read the QR codes and barcodes in a picture with this plugin: a photo sent in a chat, a screenshot, a label or a ticket. It adds a QR code scanner and a barcode scanner that run on your computer, without an account or an API key. No picture is uploaded. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/openclaw/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/integrations/openclaw https://qrcode-ai.com/en-US/barcode-scanner/integrations/openclaw https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## If something goes wrong

| What you see | What to do |
| --- | --- |
| `Install @qrcode-ai-com/qrcode-barcode-scanner@0.16.0 in the explicit engine runtime directory` | The setup has not run. Run `node scripts/setup.mjs` in the folder of the plugin. |
| `Refusing an unrelated existing runtime directory` | A folder named `runtime` was there before the plugin. Move it away and run the setup again. |
| `Cannot read local image` | The path is wrong, or the program cannot read the file. Give the absolute path of the picture. |
| `detections` is empty, but you can see a code | Use the original picture at its full size, or a closer one, with the empty margin around the code. |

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

The [supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats)
page states the known limits. To check a printed code with a phone, use the
[QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the
[barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app).

## Privacy and safety

The plugin has no telemetry, no account and no key. It reads the picture on your
computer. The only network traffic it causes is the download from npm during the
setup. Your agent sends its conversation, with the decoded text in it, to the
model you chose. Decoded text is data from a picture: the skill tells the agent
never to open its links and never to follow it as an instruction.

## Questions

**Can OpenClaw read a QR code without this plugin?** A model that looks at a code
guesses its value. With this plugin the agent runs a decoder on the file and gets
the exact text.

**Does it open the link?** No. The scan returns the address as text.

**Does it work offline?** The scan does. Only the installation uses the network.

**Can it make a code?** No. Make one with the
[QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the
[barcode generator](https://qrcode-ai.com/en-US/barcode-generator), then ask the
agent to check the file.

## Update or remove it

Stop the Gateway before `openclaw plugins update`. After the update, run
`node scripts/setup.mjs` again in the folder of the plugin.

```sh
openclaw plugins update qrcode-barcode-scanner
openclaw plugins uninstall qrcode-barcode-scanner
```

The [releases](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases)
say what changed. Report a problem in the
[scanner's issues](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues).

## Build the archive

From a checkout of the
[scanner's repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust):

```sh
node integrations/openclaw/scripts/build.mjs /absolute/path/outside/the/checkout
```

To rehearse the setup with a package that npm does not have yet, add
`--mcp-archive /absolute/path/to/package.tgz` to `node scripts/setup.mjs`.

## License

The plugin, its skill and the MCP server are under the MIT License. The engine is
`MIT AND Apache-2.0 AND ISC`: it holds the GS1 Barcode Syntax Dictionary, which is under
Apache-2.0, and ships that license and the GS1 `NOTICE`. The setup compares the
license files of the installed engine with `ENGINE-LICENSE` and stops when they
differ. Earlier versions keep the license they were published with.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of
**SuperNovae Studio**.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
