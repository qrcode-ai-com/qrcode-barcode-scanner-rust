<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-n8n-dark.gif?v=0fdd8ae3e9cf">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-n8n-light.gif?v=4d07603e0311" alt="QR Code &amp; Barcode Scanner for n8n: the n8n logo, the node and its settings, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner · n8n workflow template

This n8n workflow reads every label image in a folder, decodes its QR codes and barcodes on your own n8n server, and checks each image against the value you expect. Each image ends in one of four results: expected value found, wrong value, no code found, or unreadable image. The file is [qr-barcode-label-check.json](qr-barcode-label-check.json). Import it into your own n8n to use it.

The scan step is the [QR Code & Barcode Scanner community node](../README.md). In a browser, the [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and the [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) read the same codes one image at a time. The [QR code scanner guide for n8n](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/n8n) and the [barcode scanner guide for n8n](https://qrcode-ai.com/en-US/barcode-scanner/integrations/n8n) explain the node and this workflow. For code instead of a workflow, read the [QR code scanner SDK guide](https://qrcode-ai.com/en-US/qr-code-scanner/sdk) and the [barcode scanner SDK guide](https://qrcode-ai.com/en-US/barcode-scanner/sdk).

The workflow fits a print or packaging check: make the codes with the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator), for example a [QR code from a link](https://qrcode-ai.com/en-US/qr-code-generator/link) and a [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128), export the label images, and let the workflow confirm that every label carries the right value before it goes out. To check a printed label with a phone, use the free app for [QR codes](https://qrcode-ai.com/en-US/qr-code-scanner/app) and [barcodes](https://qrcode-ai.com/en-US/barcode-scanner/app).

## Requirements

You need a self-hosted n8n with the community node `@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` 0.1.8 installed, as its [README](../README.md#install) explains. n8n Cloud cannot install that node, so the template runs on self-hosted n8n only. The other nodes are n8n core nodes: Manual Trigger, Edit Fields (Set) 3.4, Read/Write Files from Disk 1.1 and Switch 3.2. The workflow was tested on n8n 2.48.7.

## Set up and run

1. In n8n, open **Workflows**, choose **Import from File**, and select `qr-barcode-label-check.json`. Without the community node, n8n shows the scan step as an unknown node: install the node first.
2. Open the **Settings** node. Set `expectedText` to the value your labels must carry. Set `imageFiles` to the files to check, as a path or a pattern such as `/home/node/.n8n-files/labels/*.png`.
3. n8n reads files only from the folders it allows. The default is `~/.n8n-files`, and the `N8N_RESTRICT_FILE_ACCESS_TO` setting changes it. Put the label images there.
4. Select **Execute workflow**.

The template holds no credential, no webhook and no pinned data. It only reads the files you name and writes nothing.

<!-- qrcode-ai-readme-actions:v2 -->

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20set%20up%20this%20n8n%20template%20to%20check%20a%20folder%20of%20label%20images%20against%20the%20values%20I%20expect%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20n8n%20workflow%20template%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20n8n%20workflow%20reads%20every%20label%20image%20in%20a%20folder%2C%20decodes%20its%20QR%20codes%20and%20barcodes%20on%20your%20own%20n8n%20server%2C%20and%20checks%20each%20image%20against%20the%20value%20you%20expect.%20Each%20image%20ends%20in%20one%20of%20four%20results%3A%20expected%20value%20found%2C%20wrong%20value%2C%20no%20code%20found%2C%20or%20unreadable%20image.%20The%20file%20is%20qr-barcode-label-check.json.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fn8n%2Ftemplate%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fn8n%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fn8n%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20set%20up%20this%20n8n%20template%20to%20check%20a%20folder%20of%20label%20images%20against%20the%20values%20I%20expect%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20n8n%20workflow%20template%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20n8n%20workflow%20reads%20every%20label%20image%20in%20a%20folder%2C%20decodes%20its%20QR%20codes%20and%20barcodes%20on%20your%20own%20n8n%20server%2C%20and%20checks%20each%20image%20against%20the%20value%20you%20expect.%20Each%20image%20ends%20in%20one%20of%20four%20results%3A%20expected%20value%20found%2C%20wrong%20value%2C%20no%20code%20found%2C%20or%20unreadable%20image.%20The%20file%20is%20qr-barcode-label-check.json.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fn8n%2Ftemplate%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fn8n%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fn8n%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20set%20up%20this%20n8n%20template%20to%20check%20a%20folder%20of%20label%20images%20against%20the%20values%20I%20expect%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20n8n%20workflow%20template%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20n8n%20workflow%20reads%20every%20label%20image%20in%20a%20folder%2C%20decodes%20its%20QR%20codes%20and%20barcodes%20on%20your%20own%20n8n%20server%2C%20and%20checks%20each%20image%20against%20the%20value%20you%20expect.%20Each%20image%20ends%20in%20one%20of%20four%20results%3A%20expected%20value%20found%2C%20wrong%20value%2C%20no%20code%20found%2C%20or%20unreadable%20image.%20The%20file%20is%20qr-barcode-label-check.json.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fn8n%2Ftemplate%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fn8n%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fn8n%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20set%20up%20this%20n8n%20template%20to%20check%20a%20folder%20of%20label%20images%20against%20the%20values%20I%20expect%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20n8n%20workflow%20template%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20n8n%20workflow%20reads%20every%20label%20image%20in%20a%20folder%2C%20decodes%20its%20QR%20codes%20and%20barcodes%20on%20your%20own%20n8n%20server%2C%20and%20checks%20each%20image%20against%20the%20value%20you%20expect.%20Each%20image%20ends%20in%20one%20of%20four%20results%3A%20expected%20value%20found%2C%20wrong%20value%2C%20no%20code%20found%2C%20or%20unreadable%20image.%20The%20file%20is%20qr-barcode-label-check.json.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fn8n%2Ftemplate%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fn8n%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fn8n%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I set up this n8n template to check a folder of label images against the values I expect? This is about QR Code & Barcode Scanner · n8n workflow template, open source and published by QR Code AI. Provided README context (verify against the sources): This n8n workflow reads every label image in a folder, decodes its QR codes and barcodes on your own n8n server, and checks each image against the value you expect. Each image ends in one of four results: expected value found, wrong value, no code found, or unreadable image. The file is qr-barcode-label-check.json. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/n8n/template/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/integrations/n8n https://qrcode-ai.com/en-US/barcode-scanner/integrations/n8n https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## What each branch returns

**Scan QR codes and barcodes** reads the binary field `data` of each file with the `Frame` profile, which decodes without scoring, and with no time budget, so a busy machine cannot cut a scan short and report a good label as a wrong value. The template names `Frame` because a label check needs no score; the node's own default is `Fast`. Choose `Full` there to also score how well each QR code scans. **Compare with the expected value** then sends each image to one branch, and every branch writes one item with a `status`:

- **Expected value found**: one of the decoded texts equals `expectedText`. The item holds the `file` name and the texts `found`.
- **Wrong value**: codes were read, but none equals `expectedText`. The item holds the `file` name, the texts `found` and the `expected` value, so you can see the wrong label.
- **No code found**: the image holds no code the engine can read. The item holds the `file` name. This is a normal result, not an error.
- **Unreadable image**: the file is corrupt, is not an image, or is over the node's limits. The scan step sends it to its error output, the item holds the `file` name, the `error` message and its `code` (such as `QRS-001`), and the run goes on with the next file.

Connect a spreadsheet, a chat message or a ticket after the branches you care about.

## How it was checked

The node's test suite, `npm test` in [integrations/n8n](../README.md#build-from-source), checks this file: every scan parameter is a real node parameter, every connection points to an existing node, the file holds no credential, pinned data, webhook id or local path, and n8n's own filter sends a scan to the branch its result calls for.

The [n8n template job](../../../.github/workflows/integration-n8n-template.yml) then runs the file in the n8n server itself, with [template-in-n8n.mjs](../test/template-in-n8n.mjs). It starts the official `n8nio/n8n` 2.48.7 image, pinned by digest, and installs the node packed from this checkout with the steps n8n's own installer takes under **Settings**, **Community nodes**; only the download differs, because the package comes from the packed file instead of npm. It imports the file unchanged with `n8n import:workflow` and runs it with `n8n execute` on a folder that holds a mixed image (a QR code and a Code 128), an image without a code and a file that is not an image:

- the mixed image takes **Expected value found** with `https://qrc-ai.com/76xMa` and `STOCK-4827`;
- the image without a code takes **No code found**;
- the corrupt file takes **Unreadable image** with the code `QRS-001`.

Copies of the file run the fast, frame and full profiles with the full report kept, one copy names no profile and must give the fast report, the node's default since 0.1.2, and one copy that expects `STOCK-0001` sends the mixed image to **Wrong value**. Each branch's items are compared with exact values. The job then captures the editor canvas, deletes the workflows through n8n's REST API, removes the node, and judges the three reports with the [acceptance contract](../../../distribution/acceptance/README.md). [LISTING.md](LISTING.md) holds what the template library submission needs.

## How it works

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/journey-packages-dark.gif?v=50f76ea0d290">
    <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/journey-packages-light.gif?v=4ec5c6f31076" alt="Scan inside your application, in Rust, Node.js, browser WASM or Python, in three steps: install and initialize, pass an image or a camera frame, read the result." width="100%">
  </picture>
</p>

The workflow follows the same three steps. The community node brings the engine, the file step passes each image, and the Switch node reads the result.

## What it returns

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#examples">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-dark.png?v=f17e7cda09dd">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-light.png?v=8f49f18f6114" alt="A QR code and Code 128 decoded from the same image, each outlined where the engine measured it" width="100%">
    </picture>
  </a>
</p>

The picture is a recorded scan of a parcel that holds a QR code and a Code 128 barcode. With `expectedText` set to `STOCK-4827`, that image takes the **Expected value found** branch, because both codes are read and one of them matches.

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

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#get-started">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/runtimes-dark.png?v=57c63428574b">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/runtimes-light.png?v=6dbd5a8cf5ba" alt="One engine in the language you write: Rust on crates.io, Node.js and the browser on npm, Python on PyPI, Go, PHP, and the qrscan command line" width="100%">
    </picture>
  </a>
</p>

The same engine runs in a [Node-RED node](../../node-red/README.md), an [Activepieces piece](../../activepieces/README.md), and the packages listed in the [scanner repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust).

## Licensing

The workflow file is MIT, like the [node source](../LICENSE). Version 0.1.8 of the community node installs the engine `@qrcode-ai-com/qrcode-barcode-scanner-wasm` 0.15.0 as a separate package under `MIT AND Apache-2.0 AND ISC`, with its `LICENSE`, `LICENSE-APACHE-2.0`, GS1 `NOTICE` and `THIRD-PARTY.md`.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**.

<!-- qrscan-source-license:v1 -->

## Source license

Project-authored scanner code and documentation in this checkout are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute this source in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version. A pinned engine, adapter or bundle may therefore have different terms from this working source. Read its packaged license and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) before reuse. The source change does not replace an archive or publish a new version.

<!-- /qrscan-source-license:v1 -->
