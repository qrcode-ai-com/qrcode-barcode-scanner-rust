<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-n8n-dark.gif?v=fcfeba6b9f90">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-n8n-light.gif?v=d17439ebf571" alt="QR Code &amp; Barcode Scanner for n8n: the n8n logo, the node and its settings, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner · n8n community node

<!-- qrcode-ai-readme-actions:v2 -->

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20n8n%20community%20node%20%28integrations%2Fn8n%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20the%20images%20of%20an%20n8n%20workflow.%20The%20node%20takes%20a%20photo%2C%20a%20scan%20or%20a%20label%20from%20any%20earlier%20step%20and%20returns%20the%20text%20of%20each%20code%2C%20its%20format%20and%20its%20exact%20bytes.%20It%20runs%20on%20your%20own%20n8n%20server%2C%20with%20no%20API%20key%20and%20no%20upload.%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fn8n%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fn8n%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fn8n%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20n8n%20community%20node%20%28integrations%2Fn8n%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20the%20images%20of%20an%20n8n%20workflow.%20The%20node%20takes%20a%20photo%2C%20a%20scan%20or%20a%20label%20from%20any%20earlier%20step%20and%20returns%20the%20text%20of%20each%20code%2C%20its%20format%20and%20its%20exact%20bytes.%20It%20runs%20on%20your%20own%20n8n%20server%2C%20with%20no%20API%20key%20and%20no%20upload.%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fn8n%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fn8n%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fn8n%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20n8n%20community%20node%20%28integrations%2Fn8n%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20the%20images%20of%20an%20n8n%20workflow.%20The%20node%20takes%20a%20photo%2C%20a%20scan%20or%20a%20label%20from%20any%20earlier%20step%20and%20returns%20the%20text%20of%20each%20code%2C%20its%20format%20and%20its%20exact%20bytes.%20It%20runs%20on%20your%20own%20n8n%20server%2C%20with%20no%20API%20key%20and%20no%20upload.%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fn8n%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fn8n%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fn8n%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20n8n%20community%20node%20%28integrations%2Fn8n%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20the%20images%20of%20an%20n8n%20workflow.%20The%20node%20takes%20a%20photo%2C%20a%20scan%20or%20a%20label%20from%20any%20earlier%20step%20and%20returns%20the%20text%20of%20each%20code%2C%20its%20format%20and%20its%20exact%20bytes.%20It%20runs%20on%20your%20own%20n8n%20server%2C%20with%20no%20API%20key%20and%20no%20upload.%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fn8n%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fn8n%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fn8n%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

Choose an AI assistant to explain this destination using its public sources. Gemini opens gemini.google.com. Gemini, Copilot, DeepSeek, Meta AI and Qwen require pasting the prompt below; the other links include it in their URL. Sign-in or a manual paste may still be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
Help me understand QR Code & Barcode Scanner · n8n community node (integrations/n8n/README.md) for QR Code & Barcode Scanner, the open-source scanner. Source documentation; publication is not implied. Provided README context (verify against the sources): Read the QR codes and barcodes in the images of an n8n workflow. The node takes a photo, a scan or a label from any earlier step and returns the text of each code, its format and its exact bytes. It runs on your own n8n server, with no API key and no upload. Read the public documentation below. Explain what this destination does, its documented installation or access steps, a minimal example if supported, prerequisites, limitations and license. Distinguish published packages from working source and preparation. Cite your sources; if a page is unavailable or a fact cannot be checked, say so. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/n8n/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/integrations/n8n https://qrcode-ai.com/en-US/barcode-scanner/integrations/n8n https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

Read the QR codes and barcodes in the images of an n8n workflow. The node takes a photo, a scan or a label from any earlier step and returns the text of each code, its format and its exact bytes. It runs on your own n8n server, with no API key and no upload.

## Install

In n8n, open **Settings › Community nodes**, select **Install**, and enter:

```text
@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner
```

Accept the notice about community nodes and install. The node then appears in the nodes panel as **QR Code & Barcode Scanner**.

It needs a self-hosted n8n on Node.js 22 or later. n8n Cloud installs verified nodes only, and this one is not verified, because it installs the scanner engine as a separate package.

On a server without that settings page, install it in the n8n nodes folder and restart n8n:

```sh
mkdir -p ~/.n8n/nodes
cd ~/.n8n/nodes
npm install @qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner
```

## Try it with a known result

Copy this workflow, paste it on an empty n8n canvas and select **Execute workflow**. It downloads one test image that holds a QR code and a Code 128 barcode, then reads it.

```json
{
  "nodes": [
    {
      "id": "8f1c5f0e-1a55-4b6b-9d37-0f6f3f0a1c01",
      "name": "Start",
      "type": "n8n-nodes-base.manualTrigger",
      "typeVersion": 1,
      "position": [0, 0],
      "parameters": {}
    },
    {
      "id": "8f1c5f0e-1a55-4b6b-9d37-0f6f3f0a1c02",
      "name": "Get the test image",
      "type": "n8n-nodes-base.httpRequest",
      "typeVersion": 4.2,
      "position": [220, 0],
      "parameters": {
        "url": "https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/v0.14.0/fixtures/symbology/mixed-code128-qr.png",
        "options": { "response": { "response": { "responseFormat": "file" } } }
      }
    },
    {
      "id": "8f1c5f0e-1a55-4b6b-9d37-0f6f3f0a1c03",
      "name": "Read the codes",
      "type": "@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner.qrcodeBarcodeScanner",
      "typeVersion": 1,
      "position": [440, 0],
      "parameters": { "options": { "includeReport": false } }
    }
  ],
  "connections": {
    "Start": { "main": [[{ "node": "Get the test image", "type": "main", "index": 0 }]] },
    "Get the test image": { "main": [[{ "node": "Read the codes", "type": "main", "index": 0 }]] }
  }
}
```

The last node returns `https://qrc-ai.com/76xMa` for the QR code and `STOCK-4827` for the Code 128 barcode:

```json
{
  "texts": ["https://qrc-ai.com/76xMa", "STOCK-4827"],
  "codes": [
    {
      "symbology": "qr_code",
      "text": "https://qrc-ai.com/76xMa",
      "raw": "aHR0cHM6Ly9xcmMtYWkuY29tLzc2eE1h",
      "charset": "utf8",
      "payload": { "kind": "url", "url": "https://qrc-ai.com/76xMa" }
    },
    {
      "symbology": "code128",
      "text": "STOCK-4827",
      "raw": "U1RPQ0stNDgyNw==",
      "charset": "utf8",
      "payload": { "kind": "text" }
    }
  ],
  "count": 2,
  "complete": true,
  "profile": "fast",
  "engine": "0.14.0",
  "image": { "fileName": "mixed-code128-qr.png", "mimeType": "image/png", "field": "data" }
}
```

To test with your own value, make a [QR code from a link](https://qrcode-ai.com/en-US/qr-code-generator/link) or a [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128) and compare the text the node returns with the text you typed. The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) also makes Wi-Fi and contact codes, and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) makes retail labels such as EAN-13.

## Use it in your workflow

Put the node after any step that gives an image: a form upload, an email attachment, **HTTP Request** with a file response, or **Read/Write Files from Disk**.

| Setting | What to choose |
| --- | --- |
| **Input Binary Field** | The field that holds the image, `data` by default. PNG, JPEG, WebP and GIF are read. |
| **Profile** | `Fast` by default: every code and a short QR quality score. `Full` gives the full score and takes longer. `Frame` gives no score. |
| **Output** | `One Item per Image`, or `One Item per Code` to send each code to the next step on its own. |
| **Options › Budget (Ms)** | How long one image may take, from 0 to 60000 milliseconds. Without this option it is 60000, one minute. 0 removes the limit: use it only for images you trust. |
| **Options › Include Report** | Keeps or drops the engine's full report: positions, scores and trace. |

An AI Agent in n8n can also use the node as a tool.

- An image without a code is a normal result: `count` is 0 and `texts` is empty.
- `complete` is true when the scan ran to its end. It is false when the time budget ended the scan early: a code may be missing, and `warning` says so. With `One Item per Code`, an image cut before any code was read is an error, never an empty result.
- An image that holds the scanner more than 10 seconds past its budget is stopped with the error `QRSCAN_TIMEOUT`, and the next image is read as usual.
- A broken file stops the node with an error such as `Scanner error QRS-001`. With **On Error** set to continue, that item goes to the error output and the next images are still read.
- The node never opens a decoded link. Check a value before a later step acts on it.

The [label check workflow](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/integrations/n8n/template) compares a folder of label images with the reference you expect.

## Guides, and scanning without n8n

The step by step guides cover [QR codes in n8n](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/n8n) and [barcodes in n8n](https://qrcode-ai.com/en-US/barcode-scanner/integrations/n8n).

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

## Limits

An image can have at most 8 MiB, 4096 pixels per side and 16 million pixels in all. Images are read one after the other, in a separate thread, so the editor and the other workflows stay responsive.

## What changed

- **0.1.5**: engine 0.14.0. A scan has up to one minute by default instead of 0.8 seconds, so the first scan after a start also reads its barcode. The new `complete` field says whether the scan had the time to finish. An AI Agent can use the node as a tool.
- **0.1.4**: engine 0.13.0. The report names the ISO/IEC 15424 identifier of each symbol and checks GS1 data against the GS1 Barcode Syntax Dictionary.
- **0.1.3**: engine 0.12.3, faster on styled QR codes.
- **0.1.2**: the default profile is `Fast`. Before, it was `Frame`.

## Build from source

```sh
git clone https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust.git
cd qrcode-barcode-scanner-rust/integrations/n8n
npm ci
npm run build
npm run lint
npm test
```

The scan code in `scanCore.ts` is generated from `integrations/automation-js-core`. Change it there, then run `node integrations/automation-js-core/sync.mjs`.

## Licensing

The node's own source is under the MIT License. It installs the engine `@qrcode-ai-com/qrcode-barcode-scanner-wasm` 0.14.0 as a separate package under `MIT AND Apache-2.0`, with its `LICENSE`, `LICENSE-APACHE-2.0`, GS1 `NOTICE` and `THIRD-PARTY.md`. Read them before you distribute an n8n installation that includes it.

Maintained by **Thibaut Mélen & Nicolas Cella** for **QR Code AI**, a product of **SuperNovae Studio**.

<!-- qrscan-source-license:v1 -->

## Source license

Project-authored scanner code and documentation in this checkout are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute this source in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version. A pinned engine, adapter or bundle may therefore have different terms from this working source. Read its packaged license and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) before reuse. The source change does not replace an archive or publish a new version.

<!-- /qrscan-source-license:v1 -->
