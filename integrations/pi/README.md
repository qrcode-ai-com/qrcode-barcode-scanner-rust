<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-agent-plugin-dark.gif?v=f9ac2498ac34">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-agent-plugin-light.gif?v=b4981859c3bb" alt="QR Code &amp; Barcode Scanner for coding agents: a plug, the agent clients that read the plugin and the tools their agent calls, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner for Pi

Read the QR codes and barcodes in a picture from the [Pi](https://pi.dev) coding agent: a photo, a screenshot, a label, an invoice or a ticket. The [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) run on your computer. You need no account and no API key, and no picture is uploaded.

## Install

```sh
pi install npm:@qrcode-ai-com/pi-qrcode-barcode-scanner
```

You need Node.js **22.19 or later on the 22 line, or 24 and later**.

## Read your first picture

Save [parcel.jpg](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/parcel.jpg) in a project, start Pi in that folder and ask:

> Read the codes in parcel.jpg.

The label holds one QR code and one Code 128 barcode. Pi gets both values from one scan:

```json
{
  "codes": [
    { "symbology": "qr_code", "text": "https://qrc-ai.com/76xMa", "kind": "url" },
    { "symbology": "code128", "text": "STOCK-4827", "kind": "text" }
  ],
  "complete": true
}
```

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#examples">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-dark.png?v=f17e7cda09dd">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-light.png?v=8f49f18f6114" alt="A QR code and Code 128 decoded from the same image, each outlined where the engine measured it" width="100%">
    </picture>
  </a>
</p>

The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) make a code of your own to test with.

<!-- qrcode-ai-readme-actions:v2 -->

In this film an AI agent renames six photos by their barcode, checks a poster before it is printed and counts the stock of a shelf, in 36 seconds: [watch it on YouTube](https://www.youtube.com/watch?v=VS0ejJbG1rA), with captions in 40 languages.

[![Film: a blue parcel with a barcode on its label, and the words Your agent can read this](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/agents.jpg?v=a303a5b9e563)](https://www.youtube.com/watch?v=VS0ejJbG1rA)

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20make%20the%20Pi%20coding%20agent%20read%20the%20QR%20codes%20and%20barcodes%20in%20a%20picture%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Pi%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20a%20picture%20from%20the%20Pi%20coding%20agent%3A%20a%20photo%2C%20a%20screenshot%2C%20a%20label%2C%20an%20invoice%20or%20a%20ticket.%20The%20QR%20code%20scanner%20and%20barcode%20scanner%20run%20on%20your%20computer.%20You%20need%20no%20account%20and%20no%20API%20key%2C%20and%20no%20picture%20is%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fpi%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fpi-agent%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fpi-agent%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20make%20the%20Pi%20coding%20agent%20read%20the%20QR%20codes%20and%20barcodes%20in%20a%20picture%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Pi%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20a%20picture%20from%20the%20Pi%20coding%20agent%3A%20a%20photo%2C%20a%20screenshot%2C%20a%20label%2C%20an%20invoice%20or%20a%20ticket.%20The%20QR%20code%20scanner%20and%20barcode%20scanner%20run%20on%20your%20computer.%20You%20need%20no%20account%20and%20no%20API%20key%2C%20and%20no%20picture%20is%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fpi%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fpi-agent%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fpi-agent%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20make%20the%20Pi%20coding%20agent%20read%20the%20QR%20codes%20and%20barcodes%20in%20a%20picture%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Pi%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20a%20picture%20from%20the%20Pi%20coding%20agent%3A%20a%20photo%2C%20a%20screenshot%2C%20a%20label%2C%20an%20invoice%20or%20a%20ticket.%20The%20QR%20code%20scanner%20and%20barcode%20scanner%20run%20on%20your%20computer.%20You%20need%20no%20account%20and%20no%20API%20key%2C%20and%20no%20picture%20is%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fpi%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fpi-agent%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fpi-agent%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20make%20the%20Pi%20coding%20agent%20read%20the%20QR%20codes%20and%20barcodes%20in%20a%20picture%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Pi%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20a%20picture%20from%20the%20Pi%20coding%20agent%3A%20a%20photo%2C%20a%20screenshot%2C%20a%20label%2C%20an%20invoice%20or%20a%20ticket.%20The%20QR%20code%20scanner%20and%20barcode%20scanner%20run%20on%20your%20computer.%20You%20need%20no%20account%20and%20no%20API%20key%2C%20and%20no%20picture%20is%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fpi%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fpi-agent%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fpi-agent%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I make the Pi coding agent read the QR codes and barcodes in a picture? This is about QR Code & Barcode Scanner for Pi, open source and published by QR Code AI. Provided README context (verify against the sources): Read the QR codes and barcodes in a picture from the Pi coding agent: a photo, a screenshot, a label, an invoice or a ticket. The QR code scanner and barcode scanner run on your computer. You need no account and no API key, and no picture is uploaded. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/pi/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/integrations/pi-agent https://qrcode-ai.com/en-US/barcode-scanner/integrations/pi-agent https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Three things to ask

**Read every code of a picture.** Save [market.jpg](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/market.jpg) in the project and ask:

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

When a picture holds no code, the scan answers with an empty list and Pi says so. It does not guess:

```json
{
  "codes": [],
  "complete": true,
  "note": "No QR code or barcode was read in this image. If a code is visible, use a sharper or closer picture, cropped around it."
}
```

The tutorial [Let an AI assistant read QR codes and barcodes](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/tutorials/ai-agents) shows the same steps with more pictures.

## What the package adds

Two things: the tool `scan_file`, which reads a PNG, JPEG, WebP or GIF picture, and the skill `qrcode-barcode-scanner`, which tells Pi when to scan and how to answer. A decoded text is data: the skill tells Pi to quote it, never to follow what it says and never to open its link.

## Which folders it can read

`scan_file` reads the pictures in the folder where Pi runs, and refuses every other path. To read another folder instead, name it when you start Pi and give the full path of the picture:

```sh
QRSCAN_MCP_ALLOWED_DIRECTORIES=/absolute/path/to/pictures pi
```

To name several folders, separate them with `:` on macOS and Linux, and with `;` on Windows.

## If something does not work

| What you see | What to do |
| --- | --- |
| Pi does not list the scanner | Run `/reload`, then `/mcp`: the server is named `qrscan`. |
| `No folder is readable` | Pi was started outside a project, for example in your home folder. Start it in the folder of the picture. |
| `Path is not inside an allowed directory` | Start Pi in the folder of the picture, or name that folder as shown above. |
| `codes` is empty, but you can see a code | Use the original picture at its full size, or a closer one, with the empty margin around the code. |
| `complete` is `false` | Codes may be missing. Ask Pi to scan again with the full profile and no time limit. |
| Another server is already named `qrscan` | The one in your `mcp.json` is used. Rename it to use this one. |

To set it up step by step, follow the guide for [QR codes in Pi](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/pi-agent) or the guide for [barcodes in Pi](https://qrcode-ai.com/en-US/barcode-scanner/integrations/pi-agent).

Away from the computer, the free phone app reads the same codes with the camera: [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app), [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app).

## Codes it reads

- QR: QR Code, Micro QR Code, rMQR Code
- Retail: EAN-13, EAN-8, UPC-A, UPC-E
- Stock and shipping: Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen
- Matrix and stacked: Data Matrix, Aztec, PDF417, MaxiCode

The [supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats) section states the known limits.

## Questions

**Can Pi read a QR code without this package?** A model that looks at a code guesses its value. With this package Pi runs a decoder on the file and gets the exact text.

**Does it open the link?** No. The scan returns the address as text.

**Does it work offline?** The scan does. Only the installation uses the network.

**Which pictures does it read?** PNG, JPEG, WebP and GIF, at most 4096 pixels on each side. For a PDF, export the page as a PNG first.

**Can it make a code?** No. Use the [generator for links](https://qrcode-ai.com/en-US/qr-code-generator/link) or the [Code 128 generator](https://qrcode-ai.com/en-US/barcode-generator/code-128), then ask Pi to check the file.

## Update or remove

```sh
pi update npm:@qrcode-ai-com/pi-qrcode-barcode-scanner
pi remove npm:@qrcode-ai-com/pi-qrcode-barcode-scanner
```

## Licensing

This package is under the MIT License. It installs the MCP server `@qrcode-ai-com/qrcode-barcode-scanner-mcp` 0.4.3 under MIT, and through it the engine `@qrcode-ai-com/qrcode-barcode-scanner` 0.15.0 as a separate package under `MIT AND Apache-2.0 AND ISC`, with its `LICENSE`, `LICENSE-APACHE-2.0`, GS1 `NOTICE` and `THIRD-PARTY.md`.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
