<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-node-red-dark.gif?v=493305f78a93">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-node-red-light.gif?v=ee6270d1de01" alt="QR Code &amp; Barcode Scanner for Node-RED: the Node-RED logo, the node and its settings, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner · Node-RED node

Read the QR codes and barcodes in an image from a Node-RED flow. The node takes image bytes or the path of an image file and sends on the text of each code, its format and the full scan report. It runs on the Node-RED machine, with no API key and no upload.

<!-- qrcode-ai-readme-media:v1 -->
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/integrations/node-red/images/flow-dark.png?v=df099ba73760">
    <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/integrations/node-red/images/flow-light.png?v=2e35790e691b" alt="Barcode scanner node in the Node-RED editor: a flow downloads the sample picture of a red drink can, the qr and barcode scan node reports 1 code, and the debug sidebar shows the EAN-13 barcode text 2400482700159 and its GTIN" width="100%">
  </picture>
</p>
<!-- /qrcode-ai-readme-media:v1 -->

## Install

In the Node-RED editor, open **Manage palette › Install**, search for `qrcode-barcode-scanner` and install it. Or run this in your Node-RED folder, usually `~/.node-red`, then restart Node-RED:

```sh
npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner
```

The node appears in the **parser** group of the palette as **qr and barcode scan**. It works with Node-RED 4 and 5, on Node.js 22.9 or later.

## Try it with a known result

This sample picture of a market table holds five codes: a QR code, two barcodes, a Data Matrix and an Aztec code.

<p align="center">
  <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg" alt="A leaf green market table seen from above with limes, basil, asparagus, a lettuce and a radish around five codes: a barcode on a lime sticker, a QR code on a pesto tag, a Data Matrix on a red basil card, and a second barcode and an Aztec code on a receipt" width="640">
</p>

Open the menu, choose **Import › Examples**, and select **scan-image** under this package. Deploy, then press the button of **get the picture**. The flow downloads the picture, reads it, and shows the text of each code in the debug sidebar:

```json
["https://qrcode-ai.com", "CRATE-07", "PAID 14.50", "2400612002405", "48120612"]
```

`msg.codes` gives the format of each one. This is the barcode of the lime sticker, an EAN-13:

```json
{
  "symbology": "ean13",
  "text": "2400612002405",
  "raw": "MjQwMDYxMjAwMjQwNQ==",
  "charset": "utf8",
  "payload": {
    "kind": "gs1",
    "elements": [{ "ai": "01", "value": "02400612002405" }],
    "gtin": "02400612002405",
    "restricted_circulation": "region",
    "conformant": true,
    "issues": []
  }
}
```

Press **use a file** instead, after you change its path, to read an image of your own.

To test with your own value, make a [QR code from a link](https://qrcode-ai.com/en-US/qr-code-generator/link) or a [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128) and compare it with `msg.texts`. The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) also makes Wi-Fi and contact codes, and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) makes retail labels such as EAN-13.

<!-- qrcode-ai-readme-actions:v2 -->

This film reads the code on a box in a Node-RED flow, checks it against the list of the day and turns a lamp from red to green, in 37 seconds: [watch it on YouTube](https://www.youtube.com/watch?v=CBAUPMfIxvM), with captions in 40 languages.

[![Film: the tiles of a QR code on a cardboard box flip into the glowing letters CLAY BOX, beside the words Red, Red, Read](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/nodered.jpg?v=6508dd02df98)](https://www.youtube.com/watch?v=CBAUPMfIxvM)

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20read%20the%20QR%20codes%20and%20barcodes%20of%20a%20camera%20image%20in%20a%20Node-RED%20flow%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20Node-RED%20node%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%20from%20a%20Node-RED%20flow.%20The%20node%20takes%20image%20bytes%20or%20the%20path%20of%20an%20image%20file%20and%20sends%20on%20the%20text%20of%20each%20code%2C%20its%20format%20and%20the%20full%20scan%20report.%20It%20runs%20on%20the%20Node-RED%20machine%2C%20with%20no%20API%20key%20and%20no%20upload.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fnode-red%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fnode-red%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fnode-red%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20read%20the%20QR%20codes%20and%20barcodes%20of%20a%20camera%20image%20in%20a%20Node-RED%20flow%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20Node-RED%20node%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%20from%20a%20Node-RED%20flow.%20The%20node%20takes%20image%20bytes%20or%20the%20path%20of%20an%20image%20file%20and%20sends%20on%20the%20text%20of%20each%20code%2C%20its%20format%20and%20the%20full%20scan%20report.%20It%20runs%20on%20the%20Node-RED%20machine%2C%20with%20no%20API%20key%20and%20no%20upload.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fnode-red%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fnode-red%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fnode-red%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20read%20the%20QR%20codes%20and%20barcodes%20of%20a%20camera%20image%20in%20a%20Node-RED%20flow%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20Node-RED%20node%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%20from%20a%20Node-RED%20flow.%20The%20node%20takes%20image%20bytes%20or%20the%20path%20of%20an%20image%20file%20and%20sends%20on%20the%20text%20of%20each%20code%2C%20its%20format%20and%20the%20full%20scan%20report.%20It%20runs%20on%20the%20Node-RED%20machine%2C%20with%20no%20API%20key%20and%20no%20upload.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fnode-red%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fnode-red%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fnode-red%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20read%20the%20QR%20codes%20and%20barcodes%20of%20a%20camera%20image%20in%20a%20Node-RED%20flow%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20Node-RED%20node%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%20from%20a%20Node-RED%20flow.%20The%20node%20takes%20image%20bytes%20or%20the%20path%20of%20an%20image%20file%20and%20sends%20on%20the%20text%20of%20each%20code%2C%20its%20format%20and%20the%20full%20scan%20report.%20It%20runs%20on%20the%20Node-RED%20machine%2C%20with%20no%20API%20key%20and%20no%20upload.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fnode-red%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fnode-red%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fnode-red%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I read the QR codes and barcodes of a camera image in a Node-RED flow? This is about QR Code & Barcode Scanner · Node-RED node, open source and published by QR Code AI. Provided README context (verify against the sources): Read the QR codes and barcodes in an image from a Node-RED flow. The node takes image bytes or the path of an image file and sends on the text of each code, its format and the full scan report. It runs on the Node-RED machine, with no API key and no upload. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/node-red/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/integrations/node-red https://qrcode-ai.com/en-US/barcode-scanner/integrations/node-red https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Use it in your flow

Wire the node after any node that gives an image: **http request** with a binary buffer, **file in** with a single buffer, a camera node, an MQTT topic with image bytes, or an **inject** node with a file path.

| Setting | What to choose |
| --- | --- |
| **Image** | The message property that holds the image, `msg.payload` by default: a Buffer of PNG, JPEG, WebP or GIF bytes, or a file path. |
| **Profile** | `fast` by default: the codes and a short QR quality score. `full` gives the full score and takes longer. `frame` gives no score. |
| **Budget (ms)** | How long one image may take, from 0 to 60000 milliseconds. Empty means 60000, one minute. 0 removes the limit: use it only for images you trust. |

A message can change them for one image with `msg.profile` and `msg.budgetMs`.

The node keeps the rest of the message and sets three properties:

- `msg.texts`: the text of each code.
- `msg.codes`: one object per code, with `symbology` (such as `qr_code` or `code128`), `text`, the exact bytes in base64 as `raw`, `charset` and the parsed `payload`.
- `msg.payload`: the full report, with positions, scores and trace.

The status under the node says what happened: **2 codes**, **no code**, or an error such as `QRS-001` for a broken file. A **catch** node receives the errors. When the time budget ends a scan early, the status is yellow and `msg.scanWarning` says that a code may be missing: scan a smaller image, or give the scan more time. An image that holds the scanner more than 10 seconds past its budget is stopped with the error `QRSCAN_TIMEOUT`, and the next image is read as usual.

The node never opens a decoded link. Check a value before a later node acts on it.

## Languages

The form and the help of the node follow the language of the editor: English, Brazilian Portuguese, French, German, Japanese, Korean, Russian, Simplified and Traditional Chinese, and Spanish, the languages Node-RED itself speaks. The profile names, the message properties and the status under the node are the same in every language, so a flow works the same way whoever opens it.

## Questions

**The status says "no code" on a photo with a code. What can I do?** The code is often too small, blurred or cut by the edge. Move the camera closer and keep the whole code in the picture, with some empty space around it. When the status is yellow, give the scan more time.

**The error says that the message must hold a Buffer or a path. Why?** The step before gives text. In **http request**, set **Return** to **a binary buffer**. In **file in**, set **Output** to **a single Buffer object**.

**Can it read a live camera?** It reads one image per message. Take a still picture from the camera, then send it to the node.

**Can it read a PDF?** Not directly. Turn each page into a PNG or JPEG image first.

**Something else?** Open an [issue](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) with the version of Node-RED and, if you can share it, the image.

## Guides, and scanning without Node-RED

The step by step guides cover [QR codes in Node-RED](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/node-red) and [barcodes in Node-RED](https://qrcode-ai.com/en-US/barcode-scanner/integrations/node-red).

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

## Limits

An image can have at most 8 MiB, 4096 pixels per side and 16 million pixels in all. Images are read one after the other, in a separate thread, so the other flows keep running.

## What changed

- **0.1.10**: scanner engine 0.16.0. An EAN-13 or UPC-A barcode now reads in a picture cut at its bars. A QR code on a bottle or a bag, or half in the shade, reads more often. The `full` profile also reads a QR code with a covered corner, and more small or blurred ones. `versions.pipeline` in the report is now 7, and `engines` says `qr_grid` where it said `rqrr`: a flow that compares them has to accept the new values.
- **0.1.9**: the node is named **qr and barcode scan** in English and **QR- und Barcode-Scan** in German. The title of its edit panel read `Edit qr &amp; barcode scan node`, because the editor of Node-RED escapes an `&` twice. The flows you have keep working, and the engine is the same.
- **0.1.8**: scanner engine 0.15.0. A picture with several QR codes gives more of them, and fewer barcodes that are not there are reported. A PDF, a HEIC photo or a web page sent as a picture is named in the error. `versions.pipeline` in the report is now 6: a flow that compares it with 5 has to accept 6.
- **0.1.7**: scanner engine 0.14.2. It is a security update: a crafted picture could hold a scan or exhaust the memory ([the two advisories](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/security/advisories)).
- **0.1.6**: the form and the help of the node follow the language of the editor, in the ten languages of Node-RED. The settings, the message and the status keep their values. Engine 0.14.0, as in 0.1.5.
- **0.1.5**: engine 0.14.0. A scan has up to one minute by default instead of 0.8 seconds, so the first scan after a start also reads its barcode. The status and `msg.scanWarning` say when the time budget ended a scan early. The example flow downloads a photo with five codes. The node now also installs on Node-RED 4.
- **0.1.4**: engine 0.13.0. The report names the ISO/IEC 15424 identifier of each symbol and checks GS1 data against the GS1 Barcode Syntax Dictionary.
- **0.1.3**: engine 0.12.3, faster on styled QR codes.
- **0.1.2**: a new node starts on the `fast` profile. A node saved before keeps the profile in its flow.

## Build from source

```sh
git clone https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust.git
cd qrcode-barcode-scanner-rust/integrations/node-red
npm ci
npm test
```

The scan code in `nodes/scan-core.js` is generated from `integrations/automation-js-core`. Change it there, then run `node integrations/automation-js-core/sync.mjs`.

## Licensing

The node's own source is under the MIT License. It installs the engine `@qrcode-ai-com/qrcode-barcode-scanner-wasm` 0.16.0 as a separate package under `MIT AND Apache-2.0 AND ISC`, with its `LICENSE`, `LICENSE-APACHE-2.0`, GS1 `NOTICE` and `THIRD-PARTY.md`. Read them before you distribute a Node-RED installation that includes it.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
