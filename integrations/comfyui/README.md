<p align="center">
  <a href="https://github.com/user-attachments/assets/06a12f66-03ca-4de7-8494-e600f62f4c99">
    <img src="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/80637cf220679427985faee6cf5bc978e1f8aeaa/docs/assets/brand/comfyui-workflow.gif?raw=true" width="100%" alt="Three ComfyUI scans: a blue event pass and a purple record sleeve that carry QR codes, and a coffee bag that carries the Code 128 label STOCK-4827">
  </a>
</p>

# QR Code & Barcode Scanner for ComfyUI

Scan QR codes and barcodes in ComfyUI. Connect any image to the node **Scan QR Codes and Barcodes** and run: the node shows the exact text of every code. Give it the link or the product number you expect, and it says whether each image still holds it. The scan runs inside ComfyUI, on your own machine: no upload, no account, no model to download.

![ComfyUI after a run: the scan node shows the address read from the QR code on an event pass, then says that the expected text was found](media/check-a-qr-code.png)

## Install

In ComfyUI Manager, search for **QR Code & Barcode Scanner** and install it. Or use the Comfy command line, then restart ComfyUI:

```sh
comfy node registry-install qrcode-barcode-scanner-nodes
```

This command reads the Comfy Registry directly. On a new ComfyUI, `comfy node install` answers `not found in [default, cache]` until the registry list is on your machine: run `comfy node update-cache` first, which takes a few minutes.

By hand, clone the node into `ComfyUI/custom_nodes` and install its one dependency with the Python that runs ComfyUI:

```sh
cd ComfyUI/custom_nodes
git clone https://github.com/qrcode-ai-com/qrcode-barcode-scanner-comfyui.git
python -m pip install -r qrcode-barcode-scanner-comfyui/requirements.txt
```

The portable Windows build has its own Python: use `python_embeded\python.exe` in the last command. The node needs ComfyUI 0.3.75 or later. Its dependency, [`qrcode-barcode-scanner`](https://pypi.org/project/qrcode-barcode-scanner/0.15.0/) 0.15.0, has ready builds for macOS, 64-bit Windows, and Linux on x86-64 and ARM64. On any other system pip builds it from source, which needs a Rust toolchain.

## Scan your first image

Two workflows come with the node. Open the template browser and choose **qrcode-barcode-scanner-nodes** in the list on the left, under **Extensions**.

![The template browser of ComfyUI with the two workflows of the node: check-a-qr-code and verify-a-product-label](media/templates.png)

1. Open **verify-a-product-label**.
2. Save the [coffee bag picture](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/80637cf220679427985faee6cf5bc978e1f8aeaa/docs/assets/brand/comfyui-sola.png) with **Download raw file**, then choose it in **Load Image**.
3. Select **Run**. The scan node must show these two lines, character for character:

```text
image 1: 1 found: code128 'STOCK-4827'
expected 'STOCK-4827': found
```

Change `expected_text` to `STOCK-4828` and run again. The barcode still reads, and the last line becomes `expected 'STOCK-4828': not found`.

The workflow **check-a-qr-code** does the same with the [event pass picture](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/80637cf220679427985faee6cf5bc978e1f8aeaa/docs/assets/brand/comfyui-forma.png), whose QR code holds a web address. The [QR code guide for ComfyUI](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/comfyui) and the [barcode guide for ComfyUI](https://qrcode-ai.com/en-US/barcode-scanner/integrations/comfyui) show both checks step by step.

### Two codes in one image

[This sample picture of a parcel](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg) holds a QR code and a Code 128 barcode on its label. With `STOCK-4827` as the expected text, the node shows:

```text
image 1: 2 found: qr_code 'https://qrc-ai.com/76xMa', code128 'STOCK-4827'
expected 'STOCK-4827': found
```

An image without a code is a normal answer, `image 1: no code found`, not an error. A file that is not an image stops at **Load Image**, before the scan.

<!-- qrcode-ai-readme-actions:v2 -->

This film tests twelve artistic QR codes in ComfyUI and keeps the ones that scan, in 36 seconds: [watch it on YouTube](https://www.youtube.com/watch?v=ENBCaY-R1iA), with captions in 40 languages.

[![Film: a picture of an octopus gets the answer no code found, and a beach with a palm tree scans with a score of 72](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/comfyui.jpg?v=578592a2a559)](https://www.youtube.com/watch?v=ENBCaY-R1iA)

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20check%20in%20ComfyUI%20that%20a%20generated%20image%20still%20holds%20a%20readable%20QR%20code%20or%20barcode%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20ComfyUI%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Scan%20QR%20codes%20and%20barcodes%20in%20ComfyUI.%20Connect%20any%20image%20to%20the%20node%20Scan%20QR%20Codes%20and%20Barcodes%20and%20run%3A%20the%20node%20shows%20the%20exact%20text%20of%20every%20code.%20Give%20it%20the%20link%20or%20the%20product%20number%20you%20expect%2C%20and%20it%20says%20whether%20each%20image%20still%20holds%20it.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fcomfyui%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fcomfyui%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fcomfyui%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20check%20in%20ComfyUI%20that%20a%20generated%20image%20still%20holds%20a%20readable%20QR%20code%20or%20barcode%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20ComfyUI%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Scan%20QR%20codes%20and%20barcodes%20in%20ComfyUI.%20Connect%20any%20image%20to%20the%20node%20Scan%20QR%20Codes%20and%20Barcodes%20and%20run%3A%20the%20node%20shows%20the%20exact%20text%20of%20every%20code.%20Give%20it%20the%20link%20or%20the%20product%20number%20you%20expect%2C%20and%20it%20says%20whether%20each%20image%20still%20holds%20it.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fcomfyui%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fcomfyui%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fcomfyui%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20check%20in%20ComfyUI%20that%20a%20generated%20image%20still%20holds%20a%20readable%20QR%20code%20or%20barcode%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20ComfyUI%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Scan%20QR%20codes%20and%20barcodes%20in%20ComfyUI.%20Connect%20any%20image%20to%20the%20node%20Scan%20QR%20Codes%20and%20Barcodes%20and%20run%3A%20the%20node%20shows%20the%20exact%20text%20of%20every%20code.%20Give%20it%20the%20link%20or%20the%20product%20number%20you%20expect%2C%20and%20it%20says%20whether%20each%20image%20still%20holds%20it.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fcomfyui%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fcomfyui%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fcomfyui%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20check%20in%20ComfyUI%20that%20a%20generated%20image%20still%20holds%20a%20readable%20QR%20code%20or%20barcode%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20ComfyUI%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Scan%20QR%20codes%20and%20barcodes%20in%20ComfyUI.%20Connect%20any%20image%20to%20the%20node%20Scan%20QR%20Codes%20and%20Barcodes%20and%20run%3A%20the%20node%20shows%20the%20exact%20text%20of%20every%20code.%20Give%20it%20the%20link%20or%20the%20product%20number%20you%20expect%2C%20and%20it%20says%20whether%20each%20image%20still%20holds%20it.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fcomfyui%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fcomfyui%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fcomfyui%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I check in ComfyUI that a generated image still holds a readable QR code or barcode? This is about QR Code & Barcode Scanner for ComfyUI, open source and published by QR Code AI. Provided README context (verify against the sources): Scan QR codes and barcodes in ComfyUI. Connect any image to the node Scan QR Codes and Barcodes and run: the node shows the exact text of every code. Give it the link or the product number you expect, and it says whether each image still holds it. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/comfyui/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/integrations/comfyui https://qrcode-ai.com/en-US/barcode-scanner/integrations/comfyui https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Check a QR code after a generation or an edit

Put the node after **VAE Decode**, or after any node that gives an `IMAGE`, and write the text the code must hold in `expected_text`. Use the `full` profile for artistic QR codes. When the text is not found, the code no longer scans as you meant: try a lighter edit, or keep the clear border around the code.

You need a code whose text you know. The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) covers Wi-Fi, contact cards and more, and the [link to QR code page](https://qrcode-ai.com/en-US/qr-code-generator/link) turns one address into a code. The [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) makes retail and stock labels, and its [Code 128 page](https://qrcode-ai.com/en-US/barcode-generator/code-128) takes letters and digits such as `STOCK-4827`.

## Inputs and outputs

Find the node by typing "qr code" or "barcode" in the node search, or in the category `image/analysis`.

| Input | What it does |
| --- | --- |
| `image` | Any `IMAGE`. Every image of the batch is scanned. |
| `profile` | `fast`, the default, suits most images. `full` searches longest and suits artistic QR codes. `frame` only decodes. |
| `budget_ms` | A time limit for each image, in milliseconds. `0`, the default, means no limit. |
| `expected_text` | Optional. The exact text every image must hold, capitals and leading zeros included. |

| Output | What it holds |
| --- | --- |
| `texts` | Every decoded text, one per line, in the order of the batch. |
| `report_json` | A JSON list with the full report of each image. |
| `matches` | True when every image holds the expected text. Without an expected text, true when every image holds a code. |
| `count` | The number of codes in the whole batch. |

The [report reference](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.15.0/docs/api/report.mdx) describes each field of a report: the format, the exact text and bytes, the place in the image and, with `fast` and `full`, a score from 0 to 100 that says how well the code scans.

To run the node from a program, send the [two-node prompt](api/scan-mixed-fixture.json) to the ComfyUI API.

## Languages

The node and its help follow the language you chose in ComfyUI: Arabic, Brazilian Portuguese, Simplified or Traditional Chinese, English, French, Hebrew, Italian, Japanese, Korean, Persian, Russian, Spanish or Turkish. German is in the package too, and will show once ComfyUI offers it.

Only the names on the screen change, as they do on the nodes that come with ComfyUI. A saved workflow and the API keep `expected_text`, `report_json` and the other names of the tables above, so a workflow made in Japanese runs in French without a change. Each help page gives both names. The profiles `fast`, `full` and `frame` and the lines of a result are the same in every language, because a script may compare them.

An older ComfyUI can keep the English names on the node: with the interface of 0.3.75, the help page and the empty result box are in your language, but most names are not. To correct a sentence, open an [issue](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues).

## What it reads

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-dark.gif?v=5ff78a54fe52">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-light.gif?v=e1461b6e7066" alt="The code families the engine reads: QR codes, matrix and stacked codes such as Data Matrix, retail barcodes such as EAN-13, and other linear barcodes such as Code 128" width="100%">
    </picture>
  </a>
</p>

It reads 20 formats. Codes of different formats in one image come back together.

- QR codes: QR Code, Micro QR, rectangular Micro QR (rMQR)
- Matrix and stacked codes: Data Matrix, Aztec, PDF417, MaxiCode
- Retail barcodes: EAN-13, EAN-8, UPC-A, UPC-E
- Other barcodes: Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen

The engine's [supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats) section states the known limits.

## Limits

- An image may measure up to 10,000 pixels on a side and 64 million pixels. A larger one stops the node with an [error code](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.15.0/docs/api/errors.mdx) that starts with `QRS-` and the number of the image in the batch.
- The scan runs on the processor, not on the graphics card.
- The node never opens the address a code holds, and it does not change the image it receives.

## Without ComfyUI

To check an exported picture, the [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and the [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) read a camera or an image in the browser, with no account. For a printed label, the free [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) and [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) work offline on iPhone and Android.

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#get-started">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/runtimes-dark.png?v=57c63428574b">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/runtimes-light.png?v=6dbd5a8cf5ba" alt="One engine in the language you write: Rust on crates.io, Node.js and the browser on npm, Python on PyPI, Go, PHP, and the qrscan command line" width="100%">
    </picture>
  </a>
</p>

The same engine is a package for Rust, Node.js, the browser and Python, and a command line called `qrscan`. Every install route is in the [scanner repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust).

## Test it from source

You need Python 3.10 or later and Git.

```sh
git clone https://github.com/qrcode-ai-com/qrcode-barcode-scanner-comfyui.git
cd qrcode-barcode-scanner-comfyui
python -m venv .venv
.venv/bin/python -m pip install -r requirements.txt -r tests/requirements.txt --extra-index-url https://download.pytorch.org/whl/cpu
.venv/bin/python -m pytest
```

The tests call the node with real tensors: the three profiles, batches, an image without a code, every tensor type ComfyUI uses and a refused size. `tests/server_acceptance.py` installs the packed node in a real ComfyUI server, opens both workflows in the interface, runs them and reads the result on the node. It passes on ComfyUI 0.3.75 and 0.49.0, and the pictures on this page are its own.

This node is developed in the [scanner repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/integrations/comfyui). Please open issues and changes there. The [changelog](CHANGELOG.md) lists what each version brings.

## Licensing

The node's own code is MIT; see [LICENSE](LICENSE). It installs the engine from PyPI and does not ship it. Engine 0.15.0 is licensed `MIT AND Apache-2.0 AND ISC`: MIT for its project-authored source, Apache-2.0 for the GS1 Barcode Syntax Dictionary it holds, the tables and checks generated or rewritten from it, and its reader parts derived from rxing, ISC for its QR code search derived from quirc. That search also derives from rqrr, under MIT: the notices of both are in the engine's [THIRD-PARTY.md](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.15.0/crates/qrcode-ai-scanner/THIRD-PARTY.md). Version 0.1.0 of the node installed engine 0.11.0, which keeps the license it shipped with, AGPL-3.0-or-later. Read the license packaged with the version you install and the [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md).

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
