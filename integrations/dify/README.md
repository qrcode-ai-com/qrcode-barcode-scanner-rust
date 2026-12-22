<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-dify-dark.gif?v=3ce6c439ffd0">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-dify-light.gif?v=4e067a92af1d" alt="QR Code &amp; Barcode Scanner for Dify: the Dify logo, the scan tool and its parameters, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner for Dify

<!-- qrcode-ai-readme-actions:v2 -->

### Ask AI

[Ask ChatGPT](https://chatgpt.com/?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Dify%20%28integrations%2Fdify%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%20from%20a%20Dify%20workflow%20or%20agent.%20The%20plugin%20adds%20one%20tool%3A%20give%20it%20the%20image%20a%20user%20uploads%2C%20and%20the%20next%20step%20gets%20the%20text%20of%20each%20code.%20It%20runs%20inside%20your%20Dify%20plugin%20runtime%2C%20with%20no%20model%2C%20no%20API%20key%20and%20no%20upload%20to%20another%20service.%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fdify%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fdify%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fdify%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator) · [Ask Claude](https://claude.ai/new?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Dify%20%28integrations%2Fdify%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%20from%20a%20Dify%20workflow%20or%20agent.%20The%20plugin%20adds%20one%20tool%3A%20give%20it%20the%20image%20a%20user%20uploads%2C%20and%20the%20next%20step%20gets%20the%20text%20of%20each%20code.%20It%20runs%20inside%20your%20Dify%20plugin%20runtime%2C%20with%20no%20model%2C%20no%20API%20key%20and%20no%20upload%20to%20another%20service.%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fdify%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fdify%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fdify%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator) · [Ask Gemini](https://gemini.google.com/) · [Ask Grok](https://grok.com/?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Dify%20%28integrations%2Fdify%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%20from%20a%20Dify%20workflow%20or%20agent.%20The%20plugin%20adds%20one%20tool%3A%20give%20it%20the%20image%20a%20user%20uploads%2C%20and%20the%20next%20step%20gets%20the%20text%20of%20each%20code.%20It%20runs%20inside%20your%20Dify%20plugin%20runtime%2C%20with%20no%20model%2C%20no%20API%20key%20and%20no%20upload%20to%20another%20service.%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fdify%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fdify%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fdify%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator) · [Ask Perplexity](https://www.perplexity.ai/?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Dify%20%28integrations%2Fdify%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%20from%20a%20Dify%20workflow%20or%20agent.%20The%20plugin%20adds%20one%20tool%3A%20give%20it%20the%20image%20a%20user%20uploads%2C%20and%20the%20next%20step%20gets%20the%20text%20of%20each%20code.%20It%20runs%20inside%20your%20Dify%20plugin%20runtime%2C%20with%20no%20model%2C%20no%20API%20key%20and%20no%20upload%20to%20another%20service.%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fdify%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fdify%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fdify%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator) · [Ask Copilot](https://copilot.com/) · [Ask DeepSeek](https://chat.deepseek.com/) · [Ask Meta AI](https://www.meta.ai/) · [Ask Qwen](https://qwen.ai/)

Choose an AI assistant to explain this destination using its public sources. Gemini opens gemini.google.com. Gemini, Copilot, DeepSeek, Meta AI and Qwen require pasting the prompt below; the other links include it in their URL. Sign-in or a manual paste may still be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
Help me understand QR Code & Barcode Scanner for Dify (integrations/dify/README.md) for QR Code & Barcode Scanner, the open-source scanner. Source documentation; publication is not implied. Provided README context (verify against the sources): Read the QR codes and barcodes in an image from a Dify workflow or agent. The plugin adds one tool: give it the image a user uploads, and the next step gets the text of each code. It runs inside your Dify plugin runtime, with no model, no API key and no upload to another service. Read the public documentation below. Explain what this destination does, its documented installation or access steps, a minimal example if supported, prerequisites, limitations and license. Distinguish published packages from working source and preparation. Cite your sources; if a page is unavailable or a fact cannot be checked, say so. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/dify/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/integrations/dify https://qrcode-ai.com/en-US/barcode-scanner/integrations/dify https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

Read the QR codes and barcodes in an image from a Dify workflow or agent. The plugin adds one tool: give it the image a user uploads, and the next step gets the text of each code. It runs inside your Dify plugin runtime, with no model, no API key and no upload to another service.

## Install

In Dify, open **Plugins › Marketplace**, search for **QR Code & Barcode Scanner** and select **Install**. It is on the [Dify Marketplace](https://marketplace.dify.ai/plugin/qrcode-ai-com/qrcode-barcode-scanner).

Dify then installs the plugin's two dependencies from PyPI: [`dify_plugin`](https://pypi.org/project/dify_plugin/0.11.1/) 0.11.1 and the scanner engine, [`qrcode-barcode-scanner`](https://pypi.org/project/qrcode-barcode-scanner/0.14.0/) 0.14.0. The plugin asks for no credential.

## Try it with a known result

1. Create a workflow with an image file input, then add **Tools › QR Code & Barcode Scanner › Scan QR codes and barcodes**.
2. Pass the file as **Image** and run the workflow with [this test image](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/v0.14.0/fixtures/symbology/mixed-code128-qr.png), which holds a QR code and a Code 128 barcode.

The tool answers:

```text
Found 2 codes. qr_code: https://qrc-ai.com/76xMa; code128: STOCK-4827
```

To start from a finished workflow, use the [Uploaded Image QR and Barcode Reader](https://marketplace.dify.ai/template/qrcode-ai-com/4b5e580b-1590-40a2-b492-7f851421ec07) template.

To test with your own value, make a [QR code from a link](https://qrcode-ai.com/en-US/qr-code-generator/link) or a [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128) and compare the text the tool returns with the text you typed. The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) also makes Wi-Fi and contact codes, and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) makes retail labels such as EAN-13.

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

A broken file makes the tool fail with a code such as `[QRS-001]`, so a workflow can send it to its failure branch. The tool never opens a decoded link: treat the text as data, not as instructions.

The [report reference](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.14.0/docs/api/report.mdx) and the [error codes](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.14.0/docs/api/errors.mdx) describe every field.

## Guides, and scanning without Dify

The step by step guides cover [QR codes in Dify](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/dify) and [barcodes in Dify](https://qrcode-ai.com/en-US/barcode-scanner/integrations/dify).

To check one image by hand, open the [online QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or the [online barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner). To scan with a phone, use the free app for [QR codes](https://qrcode-ai.com/en-US/qr-code-scanner/app) and [barcodes](https://qrcode-ai.com/en-US/barcode-scanner/app).

## Codes it reads

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-dark.gif?v=92fa0e8084df">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-light.gif?v=bdfe5fc5f9b3" alt="The code families the engine reads: QR codes, matrix and stacked codes such as Data Matrix, retail barcodes such as EAN-13, and other linear barcodes such as Code 128" width="100%">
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

The plugin's own source is under the MIT License, in [LICENSE](LICENSE). It installs the engine `qrcode-barcode-scanner` 0.14.0 from PyPI as a separate package under `MIT AND Apache-2.0`, whose wheel carries `LICENSE`, `LICENSE-APACHE-2.0` and the GS1 `NOTICE`.

Maintained by **Thibaut Mélen & Nicolas Cella** for **QR Code AI**, a product of **SuperNovae Studio**. The license of each component is stated in its own license files.

<!-- qrscan-source-license:v1 -->

## Source license

Project-authored scanner code and documentation in this checkout are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute this source in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version. A pinned engine, adapter or bundle may therefore have different terms from this working source. Read its packaged license and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) before reuse. The source change does not replace an archive or publish a new version.

<!-- /qrscan-source-license:v1 -->
