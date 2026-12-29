<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-n8n-dark.gif?v=0fdd8ae3e9cf">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-n8n-light.gif?v=4d07603e0311" alt="QR Code &amp; Barcode Scanner for n8n: the n8n logo, the node and its settings, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner · n8n community node

Read the QR codes and barcodes in the images of an n8n workflow. The node takes a photo, a scan or a label from any earlier step and returns the text of each code, its format and its exact bytes. It runs on your own n8n server, with no API key and no upload.

<!-- qrcode-ai-readme-media:v1 -->
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/n8n/workflow-dark.png?v=a896b7af7073">
    <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/n8n/workflow-light.png?v=4b1299df074f" alt="QR code scanner node in an n8n workflow: the community node reads the sample picture of an orange menu card, its output panel shows the QR code text https://qrcode-ai.com/qr-code-generator, and the If node sends the card to print" width="100%">
  </picture>
</p>
<!-- /qrcode-ai-readme-media:v1 -->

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

This sample picture of a market table holds five codes: a QR code, two barcodes, a Data Matrix and an Aztec code.

<p align="center">
  <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg" alt="A leaf green market table seen from above with limes, basil, asparagus, a lettuce and a radish around five codes: a barcode on a lime sticker, a QR code on a pesto tag, a Data Matrix on a red basil card, and a second barcode and an Aztec code on a receipt" width="640">
</p>

Copy this workflow, paste it on an empty n8n canvas and select **Execute workflow**. It downloads the picture and reads the five codes.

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
      "name": "Get the picture",
      "type": "n8n-nodes-base.httpRequest",
      "typeVersion": 4.2,
      "position": [220, 0],
      "parameters": {
        "url": "https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg",
        "options": { "response": { "response": { "responseFormat": "file" } } }
      }
    },
    {
      "id": "8f1c5f0e-1a55-4b6b-9d37-0f6f3f0a1c03",
      "name": "Read the codes",
      "type": "@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner.qrcodeBarcodeScanner",
      "typeVersion": 1,
      "position": [440, 0],
      "parameters": { "operation": "scan", "options": { "includeReport": false } }
    }
  ],
  "connections": {
    "Start": { "main": [[{ "node": "Get the picture", "type": "main", "index": 0 }]] },
    "Get the picture": { "main": [[{ "node": "Read the codes", "type": "main", "index": 0 }]] }
  }
}
```

The last node returns the text of each code, its format and its bytes:

```json
{
  "texts": ["https://qrcode-ai.com", "CRATE-07", "PAID 14.50", "2400612002405", "48120612"],
  "codes": [
    { "symbology": "qr_code", "text": "https://qrcode-ai.com", "raw": "aHR0cHM6Ly9xcmNvZGUtYWkuY29t", "charset": "utf8", "payload": { "kind": "url", "url": "https://qrcode-ai.com" } },
    { "symbology": "data_matrix", "text": "CRATE-07", "raw": "Q1JBVEUtMDc=", "charset": "utf8", "payload": { "kind": "text" } },
    { "symbology": "aztec", "text": "PAID 14.50", "raw": "UEFJRCAxNC41MA==", "charset": "utf8", "payload": { "kind": "text" } },
    {
      "symbology": "ean13", "text": "2400612002405", "raw": "MjQwMDYxMjAwMjQwNQ==", "charset": "utf8",
      "payload": { "kind": "gs1", "elements": [{ "ai": "01", "value": "02400612002405" }], "gtin": "02400612002405", "restricted_circulation": "region", "conformant": true, "issues": [] }
    },
    { "symbology": "code128", "text": "48120612", "raw": "NDgxMjA2MTI=", "charset": "utf8", "payload": { "kind": "text" } }
  ],
  "count": 5,
  "complete": true,
  "profile": "fast",
  "engine": "0.16.0",
  "image": { "fileName": "market.jpg", "mimeType": "image/jpeg", "field": "data" }
}
```

To test with your own value, make a [QR code from a link](https://qrcode-ai.com/en-US/qr-code-generator/link) or a [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128) and compare the text the node returns with the text you typed. The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) also makes Wi-Fi and contact codes, and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) makes retail labels such as EAN-13.

<!-- qrcode-ai-readme-actions:v2 -->

This film turns the codes of a box, a medicine, a train ticket and sixteen labels into data in n8n, in 37 seconds: [watch it on YouTube](https://www.youtube.com/watch?v=IadBN76VTu4), with captions in 40 languages.

[![Film: a medicine box in an n8n workflow, and a table with its product number, its lot and its expiry date](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/n8n.jpg?v=0565ac49d0f9)](https://www.youtube.com/watch?v=IadBN76VTu4)

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20read%20QR%20codes%20and%20barcodes%20from%20image%20files%20in%20an%20n8n%20workflow%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20n8n%20community%20node%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20the%20images%20of%20an%20n8n%20workflow.%20The%20node%20takes%20a%20photo%2C%20a%20scan%20or%20a%20label%20from%20any%20earlier%20step%20and%20returns%20the%20text%20of%20each%20code%2C%20its%20format%20and%20its%20exact%20bytes.%20It%20runs%20on%20your%20own%20n8n%20server%2C%20with%20no%20API%20key%20and%20no%20upload.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fn8n%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fn8n%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fn8n%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20read%20QR%20codes%20and%20barcodes%20from%20image%20files%20in%20an%20n8n%20workflow%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20n8n%20community%20node%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20the%20images%20of%20an%20n8n%20workflow.%20The%20node%20takes%20a%20photo%2C%20a%20scan%20or%20a%20label%20from%20any%20earlier%20step%20and%20returns%20the%20text%20of%20each%20code%2C%20its%20format%20and%20its%20exact%20bytes.%20It%20runs%20on%20your%20own%20n8n%20server%2C%20with%20no%20API%20key%20and%20no%20upload.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fn8n%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fn8n%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fn8n%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20read%20QR%20codes%20and%20barcodes%20from%20image%20files%20in%20an%20n8n%20workflow%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20n8n%20community%20node%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20the%20images%20of%20an%20n8n%20workflow.%20The%20node%20takes%20a%20photo%2C%20a%20scan%20or%20a%20label%20from%20any%20earlier%20step%20and%20returns%20the%20text%20of%20each%20code%2C%20its%20format%20and%20its%20exact%20bytes.%20It%20runs%20on%20your%20own%20n8n%20server%2C%20with%20no%20API%20key%20and%20no%20upload.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fn8n%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fn8n%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fn8n%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20read%20QR%20codes%20and%20barcodes%20from%20image%20files%20in%20an%20n8n%20workflow%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20n8n%20community%20node%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20the%20images%20of%20an%20n8n%20workflow.%20The%20node%20takes%20a%20photo%2C%20a%20scan%20or%20a%20label%20from%20any%20earlier%20step%20and%20returns%20the%20text%20of%20each%20code%2C%20its%20format%20and%20its%20exact%20bytes.%20It%20runs%20on%20your%20own%20n8n%20server%2C%20with%20no%20API%20key%20and%20no%20upload.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fn8n%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fn8n%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fn8n%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I read QR codes and barcodes from image files in an n8n workflow? This is about QR Code & Barcode Scanner · n8n community node, open source and published by QR Code AI. Provided README context (verify against the sources): Read the QR codes and barcodes in the images of an n8n workflow. The node takes a photo, a scan or a label from any earlier step and returns the text of each code, its format and its exact bytes. It runs on your own n8n server, with no API key and no upload. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/n8n/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/integrations/n8n https://qrcode-ai.com/en-US/barcode-scanner/integrations/n8n https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Use it in your workflow

Put the node after any step that gives an image: a form upload, an email attachment, **HTTP Request** with a file response, or **Read/Write Files from Disk**.

| Setting | What to choose |
| --- | --- |
| **Operation** | `Scan Image`, the only one. |
| **Input Binary Field** | The field that holds the image, `data` by default. PNG, JPEG, WebP and GIF are read. |
| **Profile** | `Fast` by default: the codes and a short QR quality score. `Full` gives the full score and takes longer. `Frame` gives no score. |
| **Output** | `One Item per Image`, or `One Item per Code` to send each code to the next step on its own. |
| **Options › Budget (Ms)** | How long one image may take, from 0 to 60000 milliseconds. Without this option it is 60000, one minute. 0 removes the limit: use it only for images you trust. |
| **Options › Include Report** | Keeps or drops the engine's full report: positions, scores and trace. |

An AI Agent can use the node as a tool. The agent gives its tools no image, so set **Input Binary Field** to an expression that takes the image from an earlier node, such as `{{ $('HTTP Request').item.binary.data }}`.

- An image without a code is a normal result: `count` is 0 and `texts` is empty.
- `complete` is true when the scan ran to its end. It is false when the time budget ended the scan early: a code may be missing, and `warning` says so. With `One Item per Code`, an image cut before any code was read is an error, never an empty result.
- An image that holds the scanner more than 10 seconds past its budget is stopped with the error `QRSCAN_TIMEOUT`, and the next image is read as usual.
- A broken file stops the node with an error such as `Scanner error QRS-001`. With **On Error** set to continue, that item goes to the error output and the next images are still read.
- The node never opens a decoded link. Check a value before a later step acts on it.

The [label check workflow](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/integrations/n8n/template) compares a folder of label images with the reference you expect.

To check a parcel before it is closed, import [Check packed orders](https://n8n.io/workflows/26220-check-packed-orders-from-qr-and-barcodes-with-a-self-hosted-scanner-and-email/) from the n8n template library. The packer photographs the labels with a phone, and the workflow says what is missing or wrong. It uses n8n's own nodes and calls the scanner in its Docker image, so it needs no community node.

## Guides, and scanning without n8n

The step by step guides cover [QR codes in n8n](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/n8n) and [barcodes in n8n](https://qrcode-ai.com/en-US/barcode-scanner/integrations/n8n).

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

## Questions

**Does it work on n8n Cloud?** No. n8n Cloud installs verified nodes only. Use a self-hosted n8n.

**Can it read a PDF?** Not directly. Turn each page into a PNG or JPEG image first, then give the images to the node.

**Why is `count` 0 on a photo with a code?** The code is often too small, blurred or cut by the edge. Take the photo closer and keep the whole code in the picture, with some empty space around it. Read `complete` too: when it is false, give the scan more time.

**Can it create a code?** No, it reads them. The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) create one in the browser.

**Something else?** Open an [issue](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) with the version of n8n and, if you can share it, the image.

## Limits

An image can have at most 8 MiB, 4096 pixels per side and 16 million pixels in all. Images are read one after the other, in a separate thread, so the editor and the other workflows stay responsive.

## What changed

- **0.1.10**: scanner engine 0.16.0. An EAN-13 or UPC-A barcode now reads in a picture cut at its bars. A QR code on a bottle or a bag, or half in the shade, reads more often. The `full` profile also reads a QR code with a covered corner, and more small or blurred ones. `versions.pipeline` in the report is now 7, and `engines` says `qr_grid` where it said `rqrr`: a workflow that compares them has to accept the new values.
- **0.1.9**: what the node does and its engine are as in 0.1.8. The packages for n8n, Node-RED and Activepieces share one version number, and this one corrects the Node-RED node.
- **0.1.8**: scanner engine 0.15.0. A picture with several QR codes gives more of them, and fewer barcodes that are not there are reported. A PDF, a HEIC photo or a web page sent as a picture is named in the error. `versions.pipeline` in the report is now 6: a workflow that compares it with 5 has to accept 6.
- **0.1.7**: scanner engine 0.14.2. It is a security update: a crafted picture could hold a scan or exhaust the memory ([the two advisories](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/security/advisories)).
- **0.1.6**: the same node and the same engine as 0.1.5. The packages for n8n, Node-RED and Activepieces share one version number; nothing changes in this one.
- **0.1.5**: engine 0.14.0. A scan has up to one minute by default instead of 0.8 seconds, so the first scan after a start also reads its barcode. The new `complete` field says whether the scan had the time to finish. An AI Agent can use the node as a tool, with an expression that gives the image. The nodes panel shows the action **Read QR codes and barcodes in an image**, and also finds the node when you search for a format such as EAN, UPC or Data Matrix.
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

The node's own source is under the MIT License. It installs the engine `@qrcode-ai-com/qrcode-barcode-scanner-wasm` 0.16.0 as a separate package under `MIT AND Apache-2.0 AND ISC`, with its `LICENSE`, `LICENSE-APACHE-2.0`, GS1 `NOTICE` and `THIRD-PARTY.md`. Read them before you distribute an n8n installation that includes it.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
