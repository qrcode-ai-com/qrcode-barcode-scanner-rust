<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-activepieces-dark.gif?v=c5e4b471450e">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-activepieces-light.gif?v=313769553ccc" alt="QR Code &amp; Barcode Scanner for Activepieces: the Activepieces logo, the Scan Image action and its settings, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner · Activepieces piece

Read the QR codes and barcodes in an image from an Activepieces flow. The piece adds one action, **Scan Image**: it takes a photo, a scan or a label from an earlier step and returns the text of each code, its format and its exact bytes. It runs on your own Activepieces worker, with no connection to set up and no upload.

<!-- qrcode-ai-readme-media:v1 -->
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/integrations/activepieces/images/flow-dark.png?v=74b47f2e3709">
    <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/integrations/activepieces/images/flow-light.png?v=59f63b2262f7" alt="QR code and barcode scanner piece in an Activepieces flow: the Scan Image step reads the sample picture of a green market stall, shown in a note beside the flow, and its output lists five decoded texts, https://qrcode-ai.com, CRATE-07, PAID 14.50, 2400612002405 and 48120612" width="100%">
  </picture>
</p>
<!-- /qrcode-ai-readme-media:v1 -->

## Install

A platform admin adds the piece once:

1. Open **Platform Admin › Catalogue › Pieces** and select **Install Piece**.
2. Choose the npm registry and enter this package name, with the latest version shown on its npm page:

```text
@qrcode-ai-com/piece-qrcode-barcode-scanner
```

It needs Activepieces 0.82.0 or later, on an edition that allows custom pieces.

Activepieces waits until every package of a piece is three days old. If the install stops with `blocked by minimum-release-age`, try again after three days.

## Try it with a known result

1. Create a flow with any trigger, then add **QR Code & Barcode Scanner › Scan Image**.
2. Paste the address of the picture above as **Image**:

   ```text
   https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg
   ```

3. Turn off **Include the full report** and test the step.

The picture shows a market table with a QR code, a Data Matrix, an Aztec code, an EAN-13 and a Code 128. The action returns all five. Here is its answer, with the last three entries of `codes` left out:

```json
{
  "texts": ["https://qrcode-ai.com", "CRATE-07", "PAID 14.50", "2400612002405", "48120612"],
  "codes": [
    {
      "symbology": "qr_code",
      "text": "https://qrcode-ai.com",
      "raw": "aHR0cHM6Ly9xcmNvZGUtYWkuY29t",
      "charset": "utf8",
      "payload": { "kind": "url", "url": "https://qrcode-ai.com" }
    },
    {
      "symbology": "data_matrix",
      "text": "CRATE-07",
      "raw": "Q1JBVEUtMDc=",
      "charset": "utf8",
      "payload": { "kind": "text" }
    }
  ],
  "count": 5,
  "complete": true,
  "profile": "fast",
  "engine": "0.16.0",
  "file": { "name": "market.jpg", "extension": "jpg" }
}
```

In a later step, `texts` is the list of values, for example for **Loop on Items**, and `codes` gives each value with its format.

To test with your own value, make a [QR code from a link](https://qrcode-ai.com/en-US/qr-code-generator/link) or a [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128) and compare the text the action returns with the text you typed. The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) also makes Wi-Fi and contact codes, and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) makes retail labels such as EAN-13.

<!-- qrcode-ai-readme-actions:v2 -->

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20read%20the%20QR%20codes%20and%20barcodes%20of%20an%20uploaded%20image%20in%20an%20Activepieces%20flow%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20Activepieces%20piece%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%20from%20an%20Activepieces%20flow.%20The%20piece%20adds%20one%20action%2C%20Scan%20Image%3A%20it%20takes%20a%20photo%2C%20a%20scan%20or%20a%20label%20from%20an%20earlier%20step%20and%20returns%20the%20text%20of%20each%20code%2C%20its%20format%20and%20its%20exact%20bytes.%20It%20runs%20on%20your%20own%20Activepieces%20worker%2C%20with%20no%20connection%20to%20set%20up%20and%20no%20upload.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Factivepieces%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Factivepieces%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Factivepieces%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20read%20the%20QR%20codes%20and%20barcodes%20of%20an%20uploaded%20image%20in%20an%20Activepieces%20flow%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20Activepieces%20piece%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%20from%20an%20Activepieces%20flow.%20The%20piece%20adds%20one%20action%2C%20Scan%20Image%3A%20it%20takes%20a%20photo%2C%20a%20scan%20or%20a%20label%20from%20an%20earlier%20step%20and%20returns%20the%20text%20of%20each%20code%2C%20its%20format%20and%20its%20exact%20bytes.%20It%20runs%20on%20your%20own%20Activepieces%20worker%2C%20with%20no%20connection%20to%20set%20up%20and%20no%20upload.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Factivepieces%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Factivepieces%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Factivepieces%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20read%20the%20QR%20codes%20and%20barcodes%20of%20an%20uploaded%20image%20in%20an%20Activepieces%20flow%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20Activepieces%20piece%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%20from%20an%20Activepieces%20flow.%20The%20piece%20adds%20one%20action%2C%20Scan%20Image%3A%20it%20takes%20a%20photo%2C%20a%20scan%20or%20a%20label%20from%20an%20earlier%20step%20and%20returns%20the%20text%20of%20each%20code%2C%20its%20format%20and%20its%20exact%20bytes.%20It%20runs%20on%20your%20own%20Activepieces%20worker%2C%20with%20no%20connection%20to%20set%20up%20and%20no%20upload.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Factivepieces%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Factivepieces%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Factivepieces%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20read%20the%20QR%20codes%20and%20barcodes%20of%20an%20uploaded%20image%20in%20an%20Activepieces%20flow%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20Activepieces%20piece%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%20from%20an%20Activepieces%20flow.%20The%20piece%20adds%20one%20action%2C%20Scan%20Image%3A%20it%20takes%20a%20photo%2C%20a%20scan%20or%20a%20label%20from%20an%20earlier%20step%20and%20returns%20the%20text%20of%20each%20code%2C%20its%20format%20and%20its%20exact%20bytes.%20It%20runs%20on%20your%20own%20Activepieces%20worker%2C%20with%20no%20connection%20to%20set%20up%20and%20no%20upload.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Factivepieces%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Factivepieces%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Factivepieces%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I read the QR codes and barcodes of an uploaded image in an Activepieces flow? This is about QR Code & Barcode Scanner · Activepieces piece, open source and published by QR Code AI. Provided README context (verify against the sources): Read the QR codes and barcodes in an image from an Activepieces flow. The piece adds one action, Scan Image: it takes a photo, a scan or a label from an earlier step and returns the text of each code, its format and its exact bytes. It runs on your own Activepieces worker, with no connection to set up and no upload. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/activepieces/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/integrations/activepieces https://qrcode-ai.com/en-US/barcode-scanner/integrations/activepieces https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Use it in your flow

| Setting | What to choose |
| --- | --- |
| **Image** | A PNG, JPEG, WebP or GIF file from an earlier step, such as a form upload or an email attachment, or the web address of an image. |
| **Profile** | `Fast` by default: the codes and a short QR quality score. `Full` gives the full score and takes longer. `Frame` gives no score. |
| **Budget (ms)** | How long the scan may take, from 0 to 60000 milliseconds. Empty means 60000, one minute. 0 removes the limit: use it only for images you trust. |
| **Include the full report** | Adds the engine's full report: positions, scores and trace. |

- An image without a code is a normal result: `count` is 0 and `texts` is empty.
- `complete` is true when the scan ran to its end. It is false when the time budget ended the scan early: a code may be missing, and `warning` says so.
- An image that holds the scanner more than 10 seconds past its budget fails the step with `[QRSCAN_TIMEOUT]`, and the next image is read as usual.
- A broken file fails the step with a code such as `[QRS-001]`. Turn on **Continue on Failure** to let the flow go on.
- The action never opens a decoded link. Check a value before a later step acts on it.

## Languages

The action and its settings follow the language of Activepieces: Arabic, Chinese (Simplified and Traditional), Dutch, French, German, Japanese, Portuguese and Spanish, besides English. Activepieces does not translate the name of a piece, the names of its output fields or its errors, so these stay in English. The output is the same in every language: `profile` is always `fast`, `frame` or `full`.

## Guides, and scanning without Activepieces

The step by step guides cover [QR codes in Activepieces](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/activepieces) and [barcodes in Activepieces](https://qrcode-ai.com/en-US/barcode-scanner/integrations/activepieces).

To check one image by hand, open the [online QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or the [online barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner). To scan with a phone, use the free app for [QR codes](https://qrcode-ai.com/en-US/qr-code-scanner/app) and [barcodes](https://qrcode-ai.com/en-US/barcode-scanner/app).

## Questions

**Does the picture leave my server?** No. The worker reads the file itself and sends nothing to QR Code AI. When you give a web address, the worker downloads that picture first.

**Can one step read several codes?** Yes. One scan returns every code it finds, of any format in the list below, in one answer.

**Why is `count` 0?** The picture holds no code, or the code is too small, blurred or cut. Send the original file instead of a thumbnail, and check that `complete` is true.

**Can it also make a QR code?** No, this piece only reads. The separate QR Code piece of Activepieces makes an image from a text or a link.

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

An image can have at most 8 MiB, 4096 pixels per side and 16 million pixels in all.

## Remove it

Delete the flows that use the piece first. On a plan that manages pieces, the **Pieces** page removes it. On the community edition, a platform admin reads the `id` of the piece with `GET /api/v1/pieces/{name}`, then calls `DELETE /api/v1/pieces/{id}`.

## What changed

- **0.1.10**: scanner engine 0.16.0. An EAN-13 or UPC-A barcode now reads in a picture cut at its bars. A QR code on a bottle or a bag, or half in the shade, reads more often. The `full` profile also reads a QR code with a covered corner, and more small or blurred ones. `versions.pipeline` in the report is now 7, and `engines` says `qr_grid` where it said `rqrr`: a flow that compares them has to accept the new values.
- **0.1.9**: what the piece does and its engine are as in 0.1.8. The packages for n8n, Node-RED and Activepieces share one version number, and this one corrects the Node-RED node.
- **0.1.8**: scanner engine 0.15.0. A picture with several QR codes gives more of them, and fewer barcodes that are not there are reported. A PDF, a HEIC photo or a web page sent as a picture is named in the error. `versions.pipeline` in the report is now 6: a flow that compares it with 5 has to accept 6.
- **0.1.7**: scanner engine 0.14.2. It is a security update: a crafted picture could hold a scan or exhaust the memory ([the two advisories](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/security/advisories)).
- **0.1.6**: the action and its settings are in the languages of Activepieces. The values, the output and the engine 0.14.0 do not change.
- **0.1.5**: engine 0.14.0. A scan has up to one minute by default instead of 0.8 seconds, so the first scan after a start also reads its barcode. The new `complete` output says whether the scan had the time to finish. The piece names its real lowest release, Activepieces 0.82.0.
- **0.1.4**: engine 0.13.0. The report names the ISO/IEC 15424 identifier of each symbol and checks GS1 data against the GS1 Barcode Syntax Dictionary.
- **0.1.3**: engine 0.12.3, faster on styled QR codes.
- **0.1.2**: a new step starts on the `Fast` profile. Before, it was `Frame`.

## Build from source

```sh
git clone https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust.git
cd qrcode-barcode-scanner-rust/integrations/activepieces/test
npm ci
npm test
```

This bundles the piece with the framework from npm. The published archive uses Activepieces' own bundler, from a checkout of `activepieces/activepieces` at the revision named in `stage.mjs`:

```sh
node build.mjs --activepieces /path/to/activepieces
npm run test:built
```

The picture at the top shows the published piece in Activepieces 0.95.0, started from a checkout with `npm run dev`. The flow has a **Schedule** trigger, **Scan Image** with the address of [market.jpg](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/market.jpg) in the `Full` profile, and a **Code** step that reads `{{step_1['output']['texts']}}`; a note holds the same picture as a Markdown image. After a test of each step and **Publish**, choose **Edit flow**, select **Scan Image** and open **Show Data**, in a window of 1360 by 880 pixels at twice the resolution.

The scan code in `src/lib/scan-core.ts` is generated from `integrations/automation-js-core`. Change it there, then run `node integrations/automation-js-core/sync.mjs`.

## Licensing

The piece's own source is under the MIT License. Its bundle holds the Activepieces framework, zod, nanoid and ipaddr.js (MIT) and deepmerge-ts (BSD-3-Clause), with their notices in `THIRD-PARTY-NOTICES.txt`. It installs the engine `@qrcode-ai-com/qrcode-barcode-scanner-wasm` 0.16.0 as a separate package under `MIT AND Apache-2.0 AND ISC`, with its `LICENSE`, `LICENSE-APACHE-2.0`, GS1 `NOTICE` and `THIRD-PARTY.md`. Read them before you distribute an Activepieces installation that includes it.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
