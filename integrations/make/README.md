<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-make-dark.gif?v=ab0e691d0628">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-make-light.gif?v=10b29a63903a" alt="QR Code &amp; Barcode Scanner for Make: the Make logo, the Scan an Image module with its connection and output bundle, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner · Make app 0.1.0

This Make custom app adds one module to your scenarios, Scan an Image, under the QR Code AI name. It sends an image file from an earlier module to a scan service that you run, and returns every QR code and barcode the open-source scanner engine reads in it: the number of codes, each code's format, its text and its exact bytes. The connection holds the base URL of your service. Version 0.1.0 is source in this folder, checked and tested on each change. It is not in Make's app directory, and no hosted scan service exists for it: a scenario can use it only in a Make organization where its owner has deployed it, with a scan service of their own. With Make's Enterprise plan you need neither: [run the scanner inside Make](#without-a-server-on-the-enterprise-plan).

You can try the same engine in a browser first. The [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) reads a QR code image, and the [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) reads a barcode label. The [QR code scanner guide for Make](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/make) and the [barcode scanner guide for Make](https://qrcode-ai.com/en-US/barcode-scanner/integrations/make) explain this module for each kind of code. To scan with a phone, use the free app for [QR codes](https://qrcode-ai.com/en-US/qr-code-scanner/app) and [barcodes](https://qrcode-ai.com/en-US/barcode-scanner/app).

To make test images, use the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator), for example for a [link](https://qrcode-ai.com/en-US/qr-code-generator/link), and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator), for example for a [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128). Keep the text you encoded next to the image, then compare it with the module's **Codes**, leading zeroes included.

## What you can build with it

Scan an Image fits after any module that gives a scenario a file:

- read the QR code on a scanned invoice that arrives as an email attachment, and add the decoded text to a spreadsheet row;
- read the barcode on a product photo uploaded through a form, and look the code up in your inventory;
- read the QR codes of the images that land in a cloud storage folder, and post each decoded link to a chat channel.

An image can hold several codes of different kinds; each one comes back once, in the **Codes** array, ready for an iterator.

## The scan service

The module does not read the image itself. It calls the scanner's HTTP service, which runs the same engine on a server: `POST /scan` reads the image in the request body and answers with the scanner's JSON report, and `GET /healthz` answers once the engine is loaded. The service has no authentication of its own, so put it on a network or behind a gateway you control before a Make scenario reaches it. Its image 0.1.8 is public: `docker pull ghcr.io/qrcode-ai-com/qrcode-barcode-scanner-http:0.1.8`, and [its README](../../distribution/http/README.md) shows how to run it. No hosted scan service exists for this app, so it calls the one you run.

## Without a server, on the Enterprise plan

Make's own [Make Code](https://apps.make.com/code) app runs JavaScript inside a scenario, and on the Enterprise plan it installs packages from npm. The scanner is one of them, so the picture is read inside Make and no service is needed.

1. After the module that gives the file, add **Make Code › Run code** and choose **JavaScript**.
2. Under **Input**, add a variable named `image` with the value `{{base64(1.data)}}`, where `1.data` is the **Data** of the file module.
3. Under **Additional Dependencies**, add `@qrcode-ai-com/qrcode-barcode-scanner`.
4. Paste this code:

```js
const { scan } = require('@qrcode-ai-com/qrcode-barcode-scanner');

const report = await scan(Buffer.from(input.image, 'base64'), { profile: 'full' });
return report.detections.map((code) => ({ format: code.symbology, text: code.content.text }));
```

For this [sample picture of a market table](../../docs/assets/scenes/market.jpg) the code returns:

```json
[
  { "format": "qr_code", "text": "https://qrcode-ai.com" },
  { "format": "data_matrix", "text": "CRATE-07" },
  { "format": "aztec", "text": "PAID 14.50" },
  { "format": "ean13", "text": "2400612002405" },
  { "format": "code128", "text": "48120612" }
]
```

A picture without a code returns an empty list, and a file that is not an image stops the module with an error. The code and its results were checked on 24 December 2026 with the scanner 0.14.2 and Node.js 20.20.2, the major version Make Code names, on a computer and not in a Make scenario. Make bills Make Code by the second.

## Use

Create a connection with the **Base URL** of your scan service, such as `https://scan.example.com`. Make checks it by calling `GET /healthz`, and shows the service and engine versions it answers with.

In a scenario, add the **QR Code AI** app, then the **Scan an Image** module:

| Field | What to enter |
| --- | --- |
| **File name** | The name of the file, mapped from the module that gives the file. |
| **Data** | The file's data, mapped from the same module. |
| **Profile** | `fast` (the default) decodes and gives a reduced QR score within 800 ms, `frame` decodes without scoring within the 80 ms of a camera frame, `full` gives the full QR score within 4000 ms, for a difficult image. |

**Make an API call** sends any other request to the same service, with a path relative to the base URL.

<!-- qrcode-ai-readme-actions:v2 -->

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20read%20the%20QR%20codes%20and%20barcodes%20of%20an%20image%20in%20a%20Make%20scenario%2C%20and%20which%20scan%20service%20does%20it%20need%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20Make%20app%200.1.0%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20Make%20custom%20app%20adds%20one%20module%20to%20your%20scenarios%2C%20Scan%20an%20Image%2C%20under%20the%20QR%20Code%20AI%20name.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fmake%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fmake%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fmake%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20read%20the%20QR%20codes%20and%20barcodes%20of%20an%20image%20in%20a%20Make%20scenario%2C%20and%20which%20scan%20service%20does%20it%20need%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20Make%20app%200.1.0%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20Make%20custom%20app%20adds%20one%20module%20to%20your%20scenarios%2C%20Scan%20an%20Image%2C%20under%20the%20QR%20Code%20AI%20name.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fmake%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fmake%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fmake%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20read%20the%20QR%20codes%20and%20barcodes%20of%20an%20image%20in%20a%20Make%20scenario%2C%20and%20which%20scan%20service%20does%20it%20need%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20Make%20app%200.1.0%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20Make%20custom%20app%20adds%20one%20module%20to%20your%20scenarios%2C%20Scan%20an%20Image%2C%20under%20the%20QR%20Code%20AI%20name.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fmake%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fmake%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fmake%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20read%20the%20QR%20codes%20and%20barcodes%20of%20an%20image%20in%20a%20Make%20scenario%2C%20and%20which%20scan%20service%20does%20it%20need%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20Make%20app%200.1.0%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20Make%20custom%20app%20adds%20one%20module%20to%20your%20scenarios%2C%20Scan%20an%20Image%2C%20under%20the%20QR%20Code%20AI%20name.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fmake%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fmake%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fmake%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I read the QR codes and barcodes of an image in a Make scenario, and which scan service does it need? This is about QR Code & Barcode Scanner · Make app 0.1.0, open source and published by QR Code AI. Provided README context (verify against the sources): This Make custom app adds one module to your scenarios, Scan an Image, under the QR Code AI name. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/make/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/integrations/make https://qrcode-ai.com/en-US/barcode-scanner/integrations/make https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Output

| Field | Content |
| --- | --- |
| **Number of codes** | How many codes the engine read, `0` when there are none. |
| **Codes** | One item per code: its symbology, such as `qr_code` or `code128`, its text, its bytes in base64, its charset, its parsed payload, its corners and its metadata. |
| **Score**, **Hints**, **Trace** | The rest of the scanner report: the image score, hints about what limited the read, and whether the time budget ran out. |
| **Versions** | The scanner, pipeline and score contract versions that produced the report. |

## Errors

Make shows each refusal as `[status] code: message`, with the service's own code:

| Status | Code | Make error | When |
| --- | --- | --- | --- |
| 400 | `QRSHTTP_NO_IMAGE`, `QRSHTTP_MODE`, `QRSHTTP_MULTIPART` | data error | The file is empty, the profile is unknown, or the upload is malformed. |
| 413 | `QRSHTTP_INPUT_LIMIT` | data error | The image is larger than the service accepts. |
| 415 | `QRSHTTP_MEDIA_TYPE` | data error | The request is not an image or a form upload. |
| 422 | `QRS-001` and the other engine codes | data error | The engine refused the image, such as a file that is not a decodable image. |
| 503 | `QRSHTTP_BUSY` | connection error | The service is reading as many images as it allows; Make can retry. |

A connection that cannot reach the service, or a base URL that does not answer `GET /healthz`, fails when you save it.

## Build and test

The folder holds the app in the local file format of Make's [Apps Editor for Visual Studio Code](https://github.com/integromat/vscode-apps-sdk): `makecomapp.json` names every file, and each component keeps its communication, parameters and interface in its own file. To check it:

```sh
npm ci --ignore-scripts
npm test
```

The tests validate `makecomapp.json` and every file it names against the Apps Editor's own JSON schemas, pinned by commit and SHA-256. They check that the app uses only the IML expressions they can evaluate, then evaluate them: the connection and both modules send their real requests to a stub of the scan service backed by the published WebAssembly engine, and the mixed fixture must give its QR code and its Code 128 in the three profiles, with the exact texts. Set `QRSCAN_MAKE_SERVICE_URL` to the base URL of a running scan service to send the same requests to it instead.

The [integration workflow](../../.github/workflows/integration-make.yml) runs these tests on each change, and against the scan service itself once the service is on the revision under test. Nothing is deployed to Make.

## The codes in one report

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#examples">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-dark.png?v=f17e7cda09dd">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-light.png?v=8f49f18f6114" alt="A QR code and Code 128 decoded from the same image, each outlined where the engine measured it" width="100%">
    </picture>
  </a>
</p>

The picture is a recorded scan of a parcel that holds a QR code and a Code 128 barcode. Both codes come back in the same bundle, each with its format, its exact text and the place where the engine measured it.

## What it reads

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-dark.gif?v=5ff78a54fe52">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-light.gif?v=e1461b6e7066" alt="The code families the engine reads: QR codes, matrix and stacked codes such as Data Matrix, retail barcodes such as EAN-13, and other linear barcodes such as Code 128" width="100%">
    </picture>
  </a>
</p>

- QR: QR Code, Micro QR, rectangular Micro QR (rMQR)
- Matrix and stacked: Data Matrix, Aztec, PDF417, MaxiCode
- Retail: EAN-13, EAN-8, UPC-A, UPC-E
- Other linear: Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen

The engine's [supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats) section states the known limits.

## The same engine in other runtimes

The same engine also runs inside an [n8n community node](../n8n/README.md), a [Node-RED node](../node-red/README.md) and an [Activepieces piece](../activepieces/README.md), which read the image in the workflow step and need no service. The Rust, Node.js, browser and Python packages hold the engine, and every route is listed in the [scanner repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust).

## Licensing

The app's own files are MIT, in [LICENSE](LICENSE). The app holds no engine code: the scan service runs the engine, under the license of the engine version it ships. The tests use the published `@qrcode-ai-com/qrcode-barcode-scanner-wasm` 0.15.0, under its license `MIT AND Apache-2.0 AND ISC`, and download Make's JSON schemas from the Apps Editor repository, under its own license; neither is part of the app. [LISTING.md](LISTING.md) holds the values and the steps for deploying the app to Make.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**.

<!-- qrscan-source-license:v1 -->

## Source license

Project-authored scanner code and documentation in this checkout are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute this source in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version. A pinned engine, adapter or bundle may therefore have different terms from this working source. Read its packaged license and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) before reuse. The source change does not replace an archive or publish a new version.

<!-- /qrscan-source-license:v1 -->
