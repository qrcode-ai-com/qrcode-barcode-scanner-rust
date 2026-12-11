<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-node-red-dark.gif?v=c31de22bd067">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-node-red-light.gif?v=45c3b47a4fce" alt="QR Code &amp; Barcode Scanner for Node-RED: the Node-RED logo, the node and its settings, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner · Node-RED node 0.1.4

<!-- qrcode-ai-readme-actions:v2 -->

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20Node-RED%20node%200.1.4%20%28integrations%2Fnode-red%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20Node-RED%20node%20reads%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%20and%20sends%20the%20scanner%20report%20on%2C%20with%20the%20decoded%20texts%20ready%20to%20use.%20It%20takes%20image%20bytes%20or%20the%20path%20of%20an%20image%20file%2C%20runs%20the%20open-source%20scanner%20engine%20on%20the%20Node-RED%20host%20in%20a%20worker%20thread%2C%20and%20makes%20no%20network%20call.%20It%20is%20published%20on%20npm%20as%20%40qrcode-ai-com%2Fnode-red-qrcode-barcode-scanner%20and%20listed%20in%20the%20Node-RED%20Flow%20Library%20under%20that%20name.%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fnode-red%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fnode-red%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fnode-red%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20Node-RED%20node%200.1.4%20%28integrations%2Fnode-red%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20Node-RED%20node%20reads%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%20and%20sends%20the%20scanner%20report%20on%2C%20with%20the%20decoded%20texts%20ready%20to%20use.%20It%20takes%20image%20bytes%20or%20the%20path%20of%20an%20image%20file%2C%20runs%20the%20open-source%20scanner%20engine%20on%20the%20Node-RED%20host%20in%20a%20worker%20thread%2C%20and%20makes%20no%20network%20call.%20It%20is%20published%20on%20npm%20as%20%40qrcode-ai-com%2Fnode-red-qrcode-barcode-scanner%20and%20listed%20in%20the%20Node-RED%20Flow%20Library%20under%20that%20name.%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fnode-red%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fnode-red%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fnode-red%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20Node-RED%20node%200.1.4%20%28integrations%2Fnode-red%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20Node-RED%20node%20reads%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%20and%20sends%20the%20scanner%20report%20on%2C%20with%20the%20decoded%20texts%20ready%20to%20use.%20It%20takes%20image%20bytes%20or%20the%20path%20of%20an%20image%20file%2C%20runs%20the%20open-source%20scanner%20engine%20on%20the%20Node-RED%20host%20in%20a%20worker%20thread%2C%20and%20makes%20no%20network%20call.%20It%20is%20published%20on%20npm%20as%20%40qrcode-ai-com%2Fnode-red-qrcode-barcode-scanner%20and%20listed%20in%20the%20Node-RED%20Flow%20Library%20under%20that%20name.%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fnode-red%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fnode-red%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fnode-red%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20Node-RED%20node%200.1.4%20%28integrations%2Fnode-red%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20Node-RED%20node%20reads%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%20and%20sends%20the%20scanner%20report%20on%2C%20with%20the%20decoded%20texts%20ready%20to%20use.%20It%20takes%20image%20bytes%20or%20the%20path%20of%20an%20image%20file%2C%20runs%20the%20open-source%20scanner%20engine%20on%20the%20Node-RED%20host%20in%20a%20worker%20thread%2C%20and%20makes%20no%20network%20call.%20It%20is%20published%20on%20npm%20as%20%40qrcode-ai-com%2Fnode-red-qrcode-barcode-scanner%20and%20listed%20in%20the%20Node-RED%20Flow%20Library%20under%20that%20name.%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fnode-red%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fnode-red%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fnode-red%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

Choose an AI assistant to explain this destination using its public sources. Gemini opens gemini.google.com. Gemini, Copilot, DeepSeek, Meta AI and Qwen require pasting the prompt below; the other links include it in their URL. Sign-in or a manual paste may still be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
Help me understand QR Code & Barcode Scanner · Node-RED node 0.1.4 (integrations/node-red/README.md) for QR Code & Barcode Scanner, the open-source scanner. Source documentation; publication is not implied. Provided README context (verify against the sources): This Node-RED node reads the QR codes and barcodes in an image and sends the scanner report on, with the decoded texts ready to use. It takes image bytes or the path of an image file, runs the open-source scanner engine on the Node-RED host in a worker thread, and makes no network call. It is published on npm as @qrcode-ai-com/node-red-qrcode-barcode-scanner and listed in the Node-RED Flow Library under that name. Read the public documentation below. Explain what this destination does, its documented installation or access steps, a minimal example if supported, prerequisites, limitations and license. Distinguish published packages from working source and preparation. Cite your sources; if a page is unavailable or a fact cannot be checked, say so. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/node-red/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/integrations/node-red https://qrcode-ai.com/en-US/barcode-scanner/integrations/node-red https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

This Node-RED node reads the QR codes and barcodes in an image and sends the scanner report on, with the decoded texts ready to use. It takes image bytes or the path of an image file, runs the open-source scanner engine on the Node-RED host in a worker thread, and makes no network call. It is published on npm as `@qrcode-ai-com/node-red-qrcode-barcode-scanner` and listed in the Node-RED Flow Library under that name.

You can try the same engine in a browser first. The [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) reads a QR code image, and the [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) reads a barcode label. The [QR code scanner guide for Node-RED](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/node-red) and the [barcode scanner guide for Node-RED](https://qrcode-ai.com/en-US/barcode-scanner/integrations/node-red) explain this node for each kind of code. To call the engine from your own code instead, read the [QR code scanner SDK guide](https://qrcode-ai.com/en-US/qr-code-scanner/sdk) and the [barcode scanner SDK guide](https://qrcode-ai.com/en-US/barcode-scanner/sdk).

To make test images, use the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) for a QR code and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) for a barcode. Keep the text you encoded next to the image, then compare it with `msg.texts`, leading zeroes included.

## Before you install

The node needs Node-RED 5.0 or later, which needs Node.js 22.9 or later. The engine is WebAssembly, so the package needs no native build and no compiler, and it does not depend on the processor or the C library of the host.

## Install

The node has its page in the [Node-RED Flow Library](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner). The **Install** tab of **Manage palette** searches the palette catalogue, which follows the Flow Library on its own schedule. Once the catalogue lists the package, search there for `qrcode-barcode-scanner` and install it.

If the search does not find it, install it from a shell in your Node-RED user directory, usually `~/.node-red`, then restart Node-RED:

```sh
cd ~/.node-red
npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner
```

Either way, the node appears in the **parser** category of the palette as **qr & barcode scan**.

To remove it, use **Manage palette** again, or run `npm uninstall @qrcode-ai-com/node-red-qrcode-barcode-scanner` in the same directory and restart.

## Use

Wire the node after any node that puts an image in a message: **file in** with a single Buffer output, **http request** with a binary response, an MQTT input carrying image bytes, or an **inject** node with a file path.

- **Image** is the message property that holds the image, `msg.payload` by default. It can hold a Buffer of PNG, JPEG, WebP or GIF bytes, or the path of an image file. A relative path starts from the Node-RED working directory, like the core file nodes.
- **Profile** is `fast` by default: it decodes every code and gives a reduced QR score, within an 800 ms budget. `frame` decodes without scoring, within the 80 ms budget of a camera frame, and `full` gives the full QR score, within 4000 ms. Up to 0.1.1 the default was `frame` ([why it changed](#from-011)).
- **Budget (ms)** replaces the profile's time budget, from 0 to 60000. Leave it empty for the profile default. 0 removes the budget. It is not a hard timeout.

A message can override the settings with `msg.profile` and `msg.budgetMs`. The node keeps every other property of the message.

To import a ready flow, open the menu, choose **Import**, then **Examples**, and select **scan-image** under this package. It scans an image path, sends the decoded texts or the empty result to two debug nodes, and catches scan errors with a **catch** node.

## What it returns

The node sets three properties and sends the message on:

- `msg.payload` is the complete scanner report, unchanged: detections, scores, hints, trace and versions.
- `msg.texts` lists the decoded texts, one per code, in report order. For the image in the picture below, it is `["https://qrc-ai.com/76xMa", "STOCK-4827"]`.
- `msg.codes` holds one object per code, with `symbology` (such as `qr_code` or `code128`), `text`, the exact bytes in base64 as `raw`, `charset` and the parsed `payload`.

An image without a code is a normal result: `msg.texts` is an empty array and the status reads **no code**. A corrupt file, an unknown format, a missing file or an input over the limits raises an error that a **catch** node receives, and the status shows its code, such as `QRS-001` or `QRSCAN_INPUT_LIMIT`. The `frame` profile leaves `msg.payload.score` null, because it does not score.

## Limits

Each image can have at most 8 MiB, 4096 pixels per side and 16 million pixels in all. The node never opens a decoded link: treat every decoded text as untrusted data before a later node acts on it. Scans run one after the other in one worker thread per Node-RED process, so the other flows keep running during a long scan.

## Upgrading

### From 0.1.3

Version 0.1.4 installs the published engine 0.13.0 instead of 0.12.3. Each detection of the report can carry a new key, `content.symbology_identifier`, the ISO/IEC 15424 identifier of the symbol as read, such as `]Q1` for a QR code or `]C0` for a Code 128. GS1 element strings and GS1 Digital Link URIs are checked against the GS1 Barcode Syntax Dictionary, so the `issues` and `conformant` of a GS1 payload can change, and a GS1 payload can gain keys such as `requisites` and `digital_link`. The engine package is licensed `MIT AND Apache-2.0` and ships the GS1 `NOTICE` beside its `LICENSE` and `LICENSE-APACHE-2.0` (see [Licensing](#licensing)). The inputs, the outputs, the default profile and the limits do not change; `msg.payload.versions.scanner` reads `0.13.0`.

### From 0.1.2

Version 0.1.3 installs the published engine 0.12.3 instead of 0.12.0. A UPC-E, EAN-8, EAN-13 or UPC-A that the engine used to read out of the modules of a styled QR code is no longer reported, so it no longer hides that QR code; in exchange, a retail barcode whose bars are only a few modules tall is no longer read. Scans of QR codes drawn with styled modules take less time. The report's `versions.score_contract` is 6: the correction margin of a QR code is now measured in the image, so some QR scores move. The inputs, the outputs, the default profile and the limits do not change; `msg.payload.versions.scanner` reads `0.12.3`.

### From 0.1.1

Version 0.1.2 changes the default of **Profile** from `frame` to `fast`: a node added after the update starts on `fast`. Node-RED saves the profile of every node in its flow, so a node added before keeps the profile it was saved with, `frame` included, and a message that sets `msg.profile` is unchanged. A node whose flow names no profile, such as a flow file written by hand, now runs `fast`. `fast` can reach the enhance stage that `frame` skips, returns a reduced QR score where the engine measured one instead of `msg.payload.score` null, and uses the fast profile's 800 ms default budget instead of 80 ms. The `frame` budget is sized for one camera frame among many: on a busy machine, the deadline can stop the scan of an image before its full-resolution stage, and a barcode only that stage reads is then missing from a report marked `trace.budget_exhausted: true`. To move an existing node to the new default, open it and choose `fast`. The example flow now uses `fast`. The engine 0.12.0, the inputs, the outputs and the limits do not change.

## Build and test from source

The node is [nodes/scan.js](nodes/scan.js) with its editor file [nodes/scan.html](nodes/scan.html). Its scan core, `nodes/scan-core.js`, is generated from [the shared core](../automation-js-core/src/scan-core.ts) of the three JavaScript automation hosts; edit the source there and run `node integrations/automation-js-core/sync.mjs`.

```sh
cd integrations/node-red
npm ci
npm test
npm pack
```

The tests load the node into a Node-RED 5 runtime with `node-red-node-test-helper`. They scan the mixed fixture as a Buffer and as a file path in the three profiles and with the default one, an empty image, a corrupt file, a missing file and wrong inputs, and run the packaged example flow with the core switch and catch nodes. They do not open the editor: install the package once in a real Node-RED before a release.

## How it works

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/journey-packages-dark.gif?v=50f76ea0d290">
    <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/journey-packages-light.gif?v=4ec5c6f31076" alt="Scan inside your application, in Rust, Node.js, browser WASM or Python, in three steps: install and initialize, pass an image or a camera frame, read the result." width="100%">
  </picture>
</p>

The node follows the same three steps. It installs the engine with the package, passes each image to it, and puts the report on the message.

## The codes in one report

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#examples">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-dark.png?v=385593c1c18d">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-light.png?v=7f958679adcc" alt="A QR code and Code 128 decoded from the same image, each outlined where the engine measured it" width="100%">
    </picture>
  </a>
</p>

The picture is a recorded scan of one image that holds a QR code and a Code 128 barcode. Both codes come back in the same report, each with its format, its exact text and the place where the engine measured it.

## What it reads

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-dark.gif?v=92fa0e8084df">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-light.gif?v=bdfe5fc5f9b3" alt="The code families the engine reads: QR codes, matrix and stacked codes such as Data Matrix, retail barcodes such as EAN-13, and other linear barcodes such as Code 128" width="100%">
    </picture>
  </a>
</p>

- QR: QR Code, Micro QR, rectangular Micro QR (rMQR)
- Matrix and stacked: Data Matrix, Aztec, PDF417, MaxiCode
- Retail: EAN-13, EAN-8, UPC-A, UPC-E
- Other linear: Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Expanded, Telepen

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

The same engine also runs as an [n8n community node](../n8n/README.md) and an [Activepieces piece](../activepieces/README.md). The Rust, Node.js, browser and Python packages hold the engine, and every route is listed in the [scanner repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust).

## Licensing

The node's own source is MIT, in [LICENSE](LICENSE). The package installs the published engine, `@qrcode-ai-com/qrcode-barcode-scanner-wasm` 0.13.0, as a separate npm dependency. That engine is licensed `MIT AND Apache-2.0`: MIT for its project-authored source, Apache-2.0 for the GS1 Barcode Syntax Dictionary it holds, the tables and checks generated or rewritten from it, and its reader parts derived from rxing. The engine package ships `LICENSE`, `LICENSE-APACHE-2.0`, the GS1 `NOTICE` and `THIRD-PARTY.md`. The node copies no engine code into its own package. Version 0.1.3 installs engine 0.12.3, and versions 0.1.1 and 0.1.2 install engine 0.12.0; these engines are MIT, two of their reader parts keeping their Apache-2.0 notice. Version 0.1.0 of the node installs engine 0.11.0, which keeps its AGPL-3.0-or-later license. Read the engine's packaged license before you distribute a Node-RED installation that includes it.

Maintained by **Thibaut Mélen & Nicolas Cella** for **QR Code AI**, a product of **SuperNovae Studio**.

<!-- qrscan-source-license:v1 -->

## Source license

Project-authored scanner code and documentation in this checkout are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute this source in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version. A pinned engine, adapter or bundle may therefore have different terms from this working source. Read its packaged license and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) before reuse. The source change does not replace an archive or publish a new version.

<!-- /qrscan-source-license:v1 -->
