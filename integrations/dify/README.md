<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-dify-dark.gif?v=7cc1247804e2">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-dify-light.gif?v=be5ee8c3bac4" alt="QR Code &amp; Barcode Scanner for Dify: the Dify logo, the scan tool and its parameters, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner for Dify

Read the QR codes and barcodes in an image from a Dify workflow or agent. The plugin adds one tool: give it the image a user uploads, and the next step gets the text of each code. It runs inside your Dify plugin runtime, with no model, no API key and no upload to another service.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-dark.jpg?v=c7f0a8f02ed0">
    <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-light.jpg?v=49a6a7bb0f1f" alt="A market table seen from above and the five codes the scanner read in it: a QR code on a pesto tag, a Data Matrix on a basil card, an Aztec code and a Code 128 on a receipt, and an EAN-13 on a lime sticker" width="100%">
  </picture>
</p>

## Install

In Dify, open **Plugins › Marketplace**, search for **QR Code & Barcode Scanner** and select **Install**. It is on the [Dify Marketplace](https://marketplace.dify.ai/plugin/qrcode-ai-com/qrcode-barcode-scanner).

Dify then installs the plugin's two dependencies from PyPI: dify_plugin 0.11.1 and the scanner engine, qrcode-barcode-scanner 0.16.0. The plugin asks for no credential.

## Try it with a known result

1. Create a workflow with an image file input, then add **Tools › QR Code & Barcode Scanner › Scan QR codes and barcodes**.
2. Pass the file as **Image** and run the workflow with [the picture above without its labels](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg). It holds five codes: a QR code, a Data Matrix, an Aztec code, an EAN-13 and a Code 128.

The tool answers:

```text
Found 5 codes. qr_code: https://qrcode-ai.com; data_matrix: CRATE-07; aztec: PAID 14.50; ean13: 2400612002405; code128: 48120612
```

To start from a finished workflow, use the [Read QR Codes and Barcodes from an Image](https://marketplace.dify.ai/template/qrcode-ai-com/4b5e580b-1590-40a2-b492-7f851421ec07) template.

To test with your own value, make a [QR code from a link](https://qrcode-ai.com/en-US/qr-code-generator/link) or a [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128) and compare the text the tool returns with the text you typed. The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) also makes Wi-Fi and contact codes, and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) makes retail labels such as EAN-13.

<!-- qrcode-ai-readme-actions:v2 -->

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [Japanese](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [Korean](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [Simplified Chinese](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[Ask ChatGPT](https://chatgpt.com/?q=How%20do%20I%20read%20the%20QR%20codes%20and%20barcodes%20of%20an%20uploaded%20image%20in%20a%20Dify%20workflow%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Dify%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%20from%20a%20Dify%20workflow%20or%20agent.%20The%20plugin%20adds%20one%20tool%3A%20give%20it%20the%20image%20a%20user%20uploads%2C%20and%20the%20next%20step%20gets%20the%20text%20of%20each%20code.%20It%20runs%20inside%20your%20Dify%20plugin%20runtime%2C%20with%20no%20model%2C%20no%20API%20key%20and%20no%20upload%20to%20another%20service.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fdify%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fdify%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fdify%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator) · [Ask Claude](https://claude.ai/new?q=How%20do%20I%20read%20the%20QR%20codes%20and%20barcodes%20of%20an%20uploaded%20image%20in%20a%20Dify%20workflow%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Dify%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%20from%20a%20Dify%20workflow%20or%20agent.%20The%20plugin%20adds%20one%20tool%3A%20give%20it%20the%20image%20a%20user%20uploads%2C%20and%20the%20next%20step%20gets%20the%20text%20of%20each%20code.%20It%20runs%20inside%20your%20Dify%20plugin%20runtime%2C%20with%20no%20model%2C%20no%20API%20key%20and%20no%20upload%20to%20another%20service.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fdify%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fdify%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fdify%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator) · [Ask Gemini](https://gemini.google.com/) · [Ask Grok](https://grok.com/?q=How%20do%20I%20read%20the%20QR%20codes%20and%20barcodes%20of%20an%20uploaded%20image%20in%20a%20Dify%20workflow%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Dify%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%20from%20a%20Dify%20workflow%20or%20agent.%20The%20plugin%20adds%20one%20tool%3A%20give%20it%20the%20image%20a%20user%20uploads%2C%20and%20the%20next%20step%20gets%20the%20text%20of%20each%20code.%20It%20runs%20inside%20your%20Dify%20plugin%20runtime%2C%20with%20no%20model%2C%20no%20API%20key%20and%20no%20upload%20to%20another%20service.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fdify%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fdify%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fdify%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator) · [Ask Perplexity](https://www.perplexity.ai/?q=How%20do%20I%20read%20the%20QR%20codes%20and%20barcodes%20of%20an%20uploaded%20image%20in%20a%20Dify%20workflow%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Dify%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%20from%20a%20Dify%20workflow%20or%20agent.%20The%20plugin%20adds%20one%20tool%3A%20give%20it%20the%20image%20a%20user%20uploads%2C%20and%20the%20next%20step%20gets%20the%20text%20of%20each%20code.%20It%20runs%20inside%20your%20Dify%20plugin%20runtime%2C%20with%20no%20model%2C%20no%20API%20key%20and%20no%20upload%20to%20another%20service.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fdify%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fdify%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fdify%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator) · [Ask Copilot](https://copilot.com/) · [Ask DeepSeek](https://chat.deepseek.com/) · [Ask Meta AI](https://www.meta.ai/) · [Ask Qwen](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I read the QR codes and barcodes of an uploaded image in a Dify workflow? This is about QR Code & Barcode Scanner for Dify, open source and published by QR Code AI. Provided README context (verify against the sources): Read the QR codes and barcodes in an image from a Dify workflow or agent. The plugin adds one tool: give it the image a user uploads, and the next step gets the text of each code. It runs inside your Dify plugin runtime, with no model, no API key and no upload to another service. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/dify/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/integrations/dify https://qrcode-ai.com/en-US/barcode-scanner/integrations/dify https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Use it in your app

| Input | What to choose |
| --- | --- |
| `image` | One PNG, JPEG, WebP or GIF file. In an agent, the model fills it from the user's upload. |
| `profile` | `fast` by default. `full` searches deepest and gives the full QR quality score: choose it for artistic QR codes. `frame` decodes without a score. |
| `budget_ms` | A time limit from 0 to 60000 milliseconds. 0, the default, means no limit. |

| Output | What it holds |
| --- | --- |
| `texts` | The decoded text of each code. |
| `count` | How many codes were found. An image without a code gives 0, which is a normal result. |
| `complete` | False when the time limit ended the scan early. A code may be missing, so raise the limit. |
| `text` and `json` | The one-line summary, and the engine's full report with each format and position. |

The tool never opens a decoded link: treat the text as data, not as instructions.

The [report reference](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/docs/api/report.mdx) and the [error codes](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/docs/api/errors.mdx) describe every field.

## When nothing is found, and when the tool fails

<p align="center">
  <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/objects/coffee-without-code.jpg?v=3f8d2d4cf293" alt="A flat white and a croissant on a sunny cafe table, with no code in the picture" width="100%">
</p>

This picture holds no code. The tool answers `No QR code or barcode found.`, `count` is 0, `complete` is true and the workflow goes on. Test `count` in an If/Else node to choose the next step.

| What you see | What to do |
| --- | --- |
| `count` is 0, and you see a code in the picture | Set `profile` to `full`, or send a closer and sharper photo. The guide explains [why a code does not scan](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/fix-a-code/code-not-scanning). |
| `complete` is false | The time limit ended the scan. Raise `budget_ms`, or set it to 0. |
| `[QRS-001]` | The file is not an image, or it is broken. Send a PNG, JPEG, WebP or GIF file. |
| `[QRS-002]` | The image has more than 4096 pixels on one side. Make it smaller. |
| `Invalid file URL`, then `Request URL is missing an 'http://' or 'https://' protocol` | Your self-hosted Dify gave no address for the picture. Set `INTERNAL_FILES_URL`, as the [questions](#questions) below explain. |

An error stops the tool node, so a workflow can send it to its failure branch.

## Questions

**Do I need a model or an API key?** No. In a workflow the tool runs alone. In an agent, the agent's own model decides when to call it.

**Can it read a PDF?** Not directly. Turn the page into an image first, then pass that image.

**Can it make a QR code?** No, it only reads. Make one with the generators linked above.

**Does it work on a self-hosted Dify?** Yes. Install it from the Marketplace, or [from a package you build](#install-without-the-marketplace). The plugin fetches each picture at an address that your Dify gives it. A Dify in Docker gives none until you set one, and the tool stops on `Invalid file URL`. Add the line `INTERNAL_FILES_URL=http://api:5001` to `docker/.env`, then run `docker compose up -d` in that folder: this is tested on Dify 1.21.1. [`INTERNAL_FILES_URL`](https://docs.dify.ai/en/self-host/deploy/configuration/environments#internal_files_url) is the address that Dify's own services use. [`FILES_URL`](https://docs.dify.ai/en/self-host/deploy/configuration/environments#files_url) alone works too, with the address of your Dify, but Dify also uses it for the addresses it gives to your browser.

## Guides, and scanning without Dify

The step by step guides cover [QR codes in Dify](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/dify) and [barcodes in Dify](https://qrcode-ai.com/en-US/barcode-scanner/integrations/dify).

To check one image by hand, open the [online QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or the [online barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner). To scan with a phone, use the free app for [QR codes](https://qrcode-ai.com/en-US/qr-code-scanner/app) and [barcodes](https://qrcode-ai.com/en-US/barcode-scanner/app).

## Codes it reads

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-dark.gif?v=5ff78a54fe52">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-light.gif?v=e1461b6e7066" alt="The code families the engine reads: QR codes, matrix and stacked codes such as Data Matrix, retail barcodes such as EAN-13, and other linear barcodes such as Code 128" width="100%">
    </picture>
  </a>
</p>

- QR: QR Code, Micro QR Code, rMQR Code
- Retail: EAN-13, EAN-8, UPC-A, UPC-E
- Stock and shipping: Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen
- Matrix and stacked: Data Matrix, Aztec, PDF417, MaxiCode

The [supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats) section states the known limits.

## Limits and privacy

A file can have at most 16 MiB, 4096 pixels per side and 16 million pixels in all. The plugin runs on Python 3.12, on amd64 and arm64, with 512 MiB of memory.

It reads the file from Dify's file service and sends it nowhere else. It stores nothing. [PRIVACY.md](PRIVACY.md) is its privacy policy.

## Install without the Marketplace

For a Dify that cannot reach the Marketplace, build the package with the command line of the [Dify plugin daemon](https://github.com/langgenius/dify-plugin-daemon/releases), from a clone of the [plugin's repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-dify):

```sh
git clone https://github.com/qrcode-ai-com/qrcode-barcode-scanner-dify.git
dify plugin package ./qrcode-barcode-scanner-dify
```

Install the `.difypkg` file under **Plugins › Install plugin › Local package file**. A self-hosted Dify accepts only signed packages by default: its administrator sets `FORCE_VERIFYING_SIGNATURE=false` in `docker/.env` and restarts Dify first.

## What changed

- **0.1.9**: scanner engine 0.16.0. An EAN-13 or UPC-A barcode now reads in a picture cut at its bars. A QR code on a bottle or a bag, or half in the shade, reads more often. The `full` profile also reads a QR code with a covered corner, and more small or blurred ones. `versions.pipeline` in the report is now 7, and `engines` says `qr_grid` where it said `rqrr`.
- **0.1.8**: scanner engine 0.15.0. A picture with several QR codes gives more of them, and fewer barcodes that are not there are reported. A PDF, a HEIC photo or a web page sent as a picture is named in the error of the tool. `versions.pipeline` in the report is now 6.
- **0.1.7**: scanner engine 0.14.2. It is a security update: a crafted picture could hold a scan or exhaust the memory ([the two advisories](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/security/advisories)).
- **0.1.6**: engine 0.14.1. The plugin speaks English, Chinese, Japanese and Portuguese. The tool, its inputs and its outputs are the same.
- **0.1.5**: engine 0.14.0. The tool, its inputs and its outputs are the same.
- **0.1.4**: engine 0.13.0. The report names the ISO/IEC 15424 identifier of each symbol and checks GS1 data against the GS1 Barcode Syntax Dictionary.
- **0.1.3**: engine 0.12.3, faster on styled QR codes.

## Develop

```sh
python -m venv .venv
.venv/bin/python -m pip install -r requirements.txt -r tests/requirements.txt
.venv/bin/python -m pytest
```

The tests load the plugin with the Dify SDK and call the tool with files served over HTTP. The plugin is developed in `integrations/dify` of the [scanner repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust), and its own repository is a copy of that folder.

## Licensing

The plugin's own source is under the MIT License, in [LICENSE](LICENSE). It installs the engine `qrcode-barcode-scanner` 0.16.0 from PyPI as a separate package under `MIT AND Apache-2.0 AND ISC`, whose wheel carries `LICENSE`, `LICENSE-APACHE-2.0` and the GS1 `NOTICE`.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**. The license of each component is stated in its own license files.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
