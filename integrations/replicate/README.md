<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-replicate-dark.gif?v=e3376f32b779">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-replicate-light.gif?v=e77986772bd7" alt="QR Code &amp; Barcode Scanner on Replicate: the Replicate logo, Cog commands and the report fields, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner on Replicate

A Replicate model that reads every QR code and barcode in an image and returns a JSON report: the format, text, raw bytes and position of each code. This folder is the model's source, a Cog project around the Python package `qrcode-barcode-scanner` 0.14.2.

**The model is not on Replicate yet.** You can run the same container on your own computer today, with Docker and [Cog](https://github.com/replicate/cog) 0.23.1:

```sh
git clone --depth 1 https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust
cd qrcode-barcode-scanner-rust/integrations/replicate
cog run -i image=@../../docs/assets/scenes/market.jpg -o report.json
```

The picture is a photograph of a market table with five codes. These two fields of the report's `detections` say what was read:

```json
[
  {"symbology": "qr_code", "content": {"text": "https://qrcode-ai.com"}},
  {"symbology": "data_matrix", "content": {"text": "CRATE-07"}},
  {"symbology": "aztec", "content": {"text": "PAID 14.50"}},
  {"symbology": "ean13", "content": {"text": "2400612002405"}},
  {"symbology": "code128", "content": {"text": "48120612"}}
]
```

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#examples">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-dark.jpg?v=c7f0a8f02ed0">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-light.jpg?v=49a6a7bb0f1f" alt="A market table photographed from above and the five codes the scanner read in it: a QR code on a pesto tag, a Data Matrix on a basil card, an Aztec code and a Code 128 on a receipt, and an EAN-13 on a lime sticker" width="100%">
    </picture>
  </a>
</p>

No code to write? Open your image in the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner), or scan by hand with the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app). In a Python project you need no container: follow the [QR code scanner Python guide](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/python) or the [barcode scanner Python guide](https://qrcode-ai.com/en-US/barcode-scanner/sdk/python).

<!-- qrcode-ai-readme-actions:v2 -->

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20send%20an%20image%20to%20this%20Replicate%20model%20and%20read%20the%20codes%20it%20finds%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20on%20Replicate%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20A%20Replicate%20model%20that%20reads%20every%20QR%20code%20and%20barcode%20in%20an%20image%20and%20returns%20a%20JSON%20report%3A%20the%20format%2C%20text%2C%20raw%20bytes%20and%20position%20of%20each%20code.%20This%20folder%20is%20the%20model%27s%20source%2C%20a%20Cog%20project%20around%20the%20Python%20package%20qrcode-barcode-scanner%200.14.2.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Freplicate%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20send%20an%20image%20to%20this%20Replicate%20model%20and%20read%20the%20codes%20it%20finds%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20on%20Replicate%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20A%20Replicate%20model%20that%20reads%20every%20QR%20code%20and%20barcode%20in%20an%20image%20and%20returns%20a%20JSON%20report%3A%20the%20format%2C%20text%2C%20raw%20bytes%20and%20position%20of%20each%20code.%20This%20folder%20is%20the%20model%27s%20source%2C%20a%20Cog%20project%20around%20the%20Python%20package%20qrcode-barcode-scanner%200.14.2.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Freplicate%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20send%20an%20image%20to%20this%20Replicate%20model%20and%20read%20the%20codes%20it%20finds%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20on%20Replicate%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20A%20Replicate%20model%20that%20reads%20every%20QR%20code%20and%20barcode%20in%20an%20image%20and%20returns%20a%20JSON%20report%3A%20the%20format%2C%20text%2C%20raw%20bytes%20and%20position%20of%20each%20code.%20This%20folder%20is%20the%20model%27s%20source%2C%20a%20Cog%20project%20around%20the%20Python%20package%20qrcode-barcode-scanner%200.14.2.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Freplicate%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20send%20an%20image%20to%20this%20Replicate%20model%20and%20read%20the%20codes%20it%20finds%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20on%20Replicate%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20A%20Replicate%20model%20that%20reads%20every%20QR%20code%20and%20barcode%20in%20an%20image%20and%20returns%20a%20JSON%20report%3A%20the%20format%2C%20text%2C%20raw%20bytes%20and%20position%20of%20each%20code.%20This%20folder%20is%20the%20model%27s%20source%2C%20a%20Cog%20project%20around%20the%20Python%20package%20qrcode-barcode-scanner%200.14.2.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Freplicate%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I send an image to this Replicate model and read the codes it finds? This is about QR Code & Barcode Scanner on Replicate, open source and published by QR Code AI. Provided README context (verify against the sources): A Replicate model that reads every QR code and barcode in an image and returns a JSON report: the format, text, raw bytes and position of each code. This folder is the model's source, a Cog project around the Python package qrcode-barcode-scanner 0.14.2. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/replicate/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/sdk/python https://qrcode-ai.com/en-US/barcode-scanner/sdk/python https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Inputs

| Input | Type | Default | Meaning |
|---|---|---|---|
| `image` | file | required | PNG, JPEG, WebP or GIF, at most 8 MiB, 4,096 pixels per side and 16 million pixels |
| `profile` | `fast`, `frame` or `full` | `fast` | `fast` suits photos and uploads. `full` searches longer, gives the full quality score and is the one for artistic QR codes. `frame` only reads the codes and gives no score. |
| `budget_ms` | integer, 0 to 60,000 | `0` | A time limit in milliseconds. `0` sets no limit. |

One image per run. An image without a code gives an empty `detections` list. A file the scanner cannot read fails the run with a `QRS-` code, for example `QRS-001` for a file that is not an image. When a time limit cuts a scan, `trace.budget_exhausted` is true and the report may miss codes.

The [report reference](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.14.2/docs/api/report.mdx) explains each field, and the [error reference](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.14.2/docs/api/errors.mdx) each code.

To test with a value you know, make a [QR code for a link](https://qrcode-ai.com/en-US/qr-code-generator/link) or a [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128) and compare `content.text` with the value you encoded. The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) also makes codes for Wi-Fi, contacts and files, and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) makes EAN and UPC.

## Where your images go

With `cog run`, the image stays on your computer. On Replicate, each image will be uploaded to Replicate's servers and scanned there. Replicate's [data retention page](https://replicate.com/docs/topics/predictions/data-retention) says how long it keeps a prediction. The model never opens the link a code contains.

## What it reads

| Family | Formats |
|---|---|
| QR | QR Code, Micro QR, rectangular Micro QR (rMQR) |
| Matrix and stacked | Data Matrix, Aztec, PDF417, MaxiCode |
| Retail | EAN-13, EAN-8, UPC-A, UPC-E |
| Other linear | Code 128, Code 39, Code 93, Codabar, ITF, Telepen, GS1 DataBar, GS1 DataBar Expanded, GS1 DataBar Limited |

The [supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats) section states the known limits.

## Develop

[`run.py`](run.py) is the model and [`cog.yaml`](cog.yaml) tells Cog how to build it. The tests call the model without Docker, from a checkout of the repository:

```sh
cd integrations/replicate
python3.13 -m venv .venv
.venv/bin/python -m pip install -r requirements.txt -r tests/requirements.txt
.venv/bin/python -m pytest tests
```

The workflow `integration-replicate` also builds the container, checks that the engine inside it is the PyPI package, scans the sample in the three profiles and removes the container. [LISTING.md](LISTING.md) holds the texts of the Replicate page and the steps to publish it.

## Licence

The source in this folder is [MIT](LICENSE). The container installs the engine package `qrcode-barcode-scanner` 0.14.2, which is `MIT AND Apache-2.0`: Apache-2.0 for the GS1 Barcode Syntax Dictionary it holds, the code made from it, and reader parts derived from rxing. Its search for QR Code grids derives from rqrr and quirc, under MIT and ISC notices. The container carries those licence texts and notices. [LICENSE-NOTES.md](LICENSE-NOTES.md) names each part.

Replicate and Cog are names of Replicate, Inc. They identify the destination and imply no endorsement.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**.

<!-- qrscan-source-license:v1 -->

## Source license

Project-authored scanner code and documentation in this checkout are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute this source in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version. A pinned engine, adapter or bundle may therefore have different terms from this working source. Read its packaged license and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) before reuse. The source change does not replace an archive or publish a new version.

<!-- /qrscan-source-license:v1 -->
