<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-jupyterlab-dark.gif?v=514a82b65f5b">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-jupyterlab-light.gif?v=a2dd21fbf90f" alt="QR Code &amp; Barcode Scanner for JupyterLab: the Jupyter logo, the launcher card and the file browser command, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner for JupyterLab

<!-- qrcode-ai-readme-actions:v2 -->

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20for%20JupyterLab%20%28integrations%2Fjupyterlab%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Scan%20QR%20codes%20and%20barcodes%20in%20the%20images%20next%20to%20your%20notebooks.%20Right-click%20a%20PNG%2C%20JPEG%2C%20WebP%20or%20GIF%20file%20in%20the%20JupyterLab%20file%20browser%2C%20choose%20Scan%20for%20QR%20codes%20and%20barcodes%2C%20and%20read%20the%20exact%20text%20of%20each%20code.%20The%20scan%20runs%20in%20your%20browser%20tab%3A%20no%20kernel%2C%20no%20account%2C%20and%20the%20image%20is%20not%20uploaded%20anywhere.%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fjupyterlab%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fjupyterlab%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fjupyterlab%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20for%20JupyterLab%20%28integrations%2Fjupyterlab%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Scan%20QR%20codes%20and%20barcodes%20in%20the%20images%20next%20to%20your%20notebooks.%20Right-click%20a%20PNG%2C%20JPEG%2C%20WebP%20or%20GIF%20file%20in%20the%20JupyterLab%20file%20browser%2C%20choose%20Scan%20for%20QR%20codes%20and%20barcodes%2C%20and%20read%20the%20exact%20text%20of%20each%20code.%20The%20scan%20runs%20in%20your%20browser%20tab%3A%20no%20kernel%2C%20no%20account%2C%20and%20the%20image%20is%20not%20uploaded%20anywhere.%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fjupyterlab%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fjupyterlab%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fjupyterlab%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20for%20JupyterLab%20%28integrations%2Fjupyterlab%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Scan%20QR%20codes%20and%20barcodes%20in%20the%20images%20next%20to%20your%20notebooks.%20Right-click%20a%20PNG%2C%20JPEG%2C%20WebP%20or%20GIF%20file%20in%20the%20JupyterLab%20file%20browser%2C%20choose%20Scan%20for%20QR%20codes%20and%20barcodes%2C%20and%20read%20the%20exact%20text%20of%20each%20code.%20The%20scan%20runs%20in%20your%20browser%20tab%3A%20no%20kernel%2C%20no%20account%2C%20and%20the%20image%20is%20not%20uploaded%20anywhere.%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fjupyterlab%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fjupyterlab%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fjupyterlab%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20for%20JupyterLab%20%28integrations%2Fjupyterlab%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Scan%20QR%20codes%20and%20barcodes%20in%20the%20images%20next%20to%20your%20notebooks.%20Right-click%20a%20PNG%2C%20JPEG%2C%20WebP%20or%20GIF%20file%20in%20the%20JupyterLab%20file%20browser%2C%20choose%20Scan%20for%20QR%20codes%20and%20barcodes%2C%20and%20read%20the%20exact%20text%20of%20each%20code.%20The%20scan%20runs%20in%20your%20browser%20tab%3A%20no%20kernel%2C%20no%20account%2C%20and%20the%20image%20is%20not%20uploaded%20anywhere.%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fjupyterlab%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fjupyterlab%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fjupyterlab%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

Choose an AI assistant to explain this destination using its public sources. Gemini opens gemini.google.com. Gemini, Copilot, DeepSeek, Meta AI and Qwen require pasting the prompt below; the other links include it in their URL. Sign-in or a manual paste may still be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
Help me understand QR Code & Barcode Scanner for JupyterLab (integrations/jupyterlab/README.md) for QR Code & Barcode Scanner, the open-source scanner. Source documentation; publication is not implied. Provided README context (verify against the sources): Scan QR codes and barcodes in the images next to your notebooks. Right-click a PNG, JPEG, WebP or GIF file in the JupyterLab file browser, choose Scan for QR codes and barcodes, and read the exact text of each code. The scan runs in your browser tab: no kernel, no account, and the image is not uploaded anywhere. Read the public documentation below. Explain what this destination does, its documented installation or access steps, a minimal example if supported, prerequisites, limitations and license. Distinguish published packages from working source and preparation. Cite your sources; if a page is unavailable or a fact cannot be checked, say so. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/jupyterlab/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/integrations/jupyterlab https://qrcode-ai.com/en-US/barcode-scanner/integrations/jupyterlab https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

Scan QR codes and barcodes in the images next to your notebooks. Right-click a PNG, JPEG, WebP or GIF file in the JupyterLab file browser, choose **Scan for QR codes and barcodes**, and read the exact text of each code. The scan runs in your browser tab: no kernel, no account, and the image is not uploaded anywhere.

<p align="center">
  <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/integrations/jupyterlab/media/scanner-panel.png" alt="JupyterLab after a scan from the file browser: the panel lists a QR code with the text https://qrc-ai.com/76xMa and a Code 128 barcode with the text STOCK-4827" width="100%">
</p>

## Install

Install it with pip in the environment that runs JupyterLab 4, then reload the JupyterLab page:

```sh
python -m pip install jupyterlab-qrcode-barcode-scanner
```

In JupyterLab 4.7 or later you can also use the Extension Manager: type the full name `jupyterlab-qrcode-barcode-scanner` in its search box. A shorter word such as "barcode" finds nothing there. In JupyterLab 4.0 to 4.6 that search no longer works for any extension ([jupyterlab/jupyterlab#19932](https://github.com/jupyterlab/jupyterlab/issues/19932)), so use pip.

There is nothing to build and no Node.js to install. `jupyter labextension list` shows the extension as `@qrcode-ai-com/jupyterlab-qrcode-barcode-scanner`.

## Scan your first image

1. Save [this test image](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/fixtures/symbology/mixed-code128-qr.png) in the folder that JupyterLab shows. It holds one QR code and one Code 128 barcode.
2. Right-click it in the file browser and choose **Scan for QR codes and barcodes**.
3. The panel opens and lists both codes, character for character:

```text
QR Code · url      https://qrc-ai.com/76xMa
Code 128 · text    STOCK-4827
```

The [QR code guide for JupyterLab](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/jupyterlab) and the [barcode guide for JupyterLab](https://qrcode-ai.com/en-US/barcode-scanner/integrations/jupyterlab) show the same steps for each kind of code.

To check your own artwork or labels, make a code whose text you know. The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) covers Wi-Fi, contact cards and more, and the [link to QR code page](https://qrcode-ai.com/en-US/qr-code-generator/link) turns one address into a code. The [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) makes retail and stock labels, and its [Code 128 page](https://qrcode-ai.com/en-US/barcode-generator/code-128) takes letters and digits such as `STOCK-4827`. Save the picture next to your notebook, scan it, and compare the text, leading zeros included.

## More ways to open it

- **Launcher**: the **QR Code & Barcode Scanner** card, under **Other**.
- **Command palette**: **QR Code & Barcode Scanner**.
- **Address**: `/lab?qrcode-barcode-scanner` opens JupyterLab with the panel.

In the panel you can also choose an image from your computer. Changing the profile scans the same image again:

- `fast`, the default, suits most images and gives a reduced quality score.
- `full` searches longest and gives the full score. Artistic QR codes need it.
- `frame` only decodes and gives no score.

The panel never opens a decoded link. Under the list, it shows the full report as JSON, then the exact engine that ran: its package, its version and the SHA-256 of its WebAssembly module.

## The report

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#examples">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-dark.png?v=385593c1c18d">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-light.png?v=7f958679adcc" alt="A QR code and Code 128 decoded from the same image, each outlined where the engine measured it" width="100%">
    </picture>
  </a>
</p>

For each code, the report keeps its format, its exact text and bytes, and the place where it was measured. The scan quality score goes from 0 to 100 and says how much shrinking, blur, tilt, low contrast and poor light the first code still survives. The [report reference](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.14.0/docs/api/report.mdx) describes every field.

An image without a code gives an empty list, and the panel says that the scan finished. A file the engine cannot read gives an [error code](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.14.0/docs/api/errors.mdx) that starts with `QRS-` instead.

## What it reads

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-dark.gif?v=92fa0e8084df">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-light.gif?v=bdfe5fc5f9b3" alt="The code families the engine reads: QR codes, matrix and stacked codes such as Data Matrix, retail barcodes such as EAN-13, and other linear barcodes such as Code 128" width="100%">
    </picture>
  </a>
</p>

It reads 20 formats. Codes of different formats in one image come back in one scan.

- QR codes: QR Code, Micro QR, rectangular Micro QR (rMQR)
- Matrix and stacked codes: Data Matrix, Aztec, PDF417, MaxiCode
- Retail barcodes: EAN-13, EAN-8, UPC-A, UPC-E
- Other barcodes: Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen

The engine's [supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats) section states the known limits.

## Privacy and limits

- An image from your computer never leaves the browser tab. A file of the file browser is read through your own Jupyter server, which already serves it to the tab. The extension sends no telemetry and makes no other request.
- It needs JupyterLab 4 and is tested on JupyterLab 4.7.0. Jupyter Notebook 7 loads JupyterLab 4 extensions too, but this one has not been tried there.
- An image may measure up to 10,000 pixels on a side and 64 million pixels.
- A `full` scan of a large image can keep the tab busy for a few seconds.
- A content security policy that forbids WebAssembly stops the engine from loading. The panel then shows a loading error.

## Without JupyterLab

For a picture outside your notebooks, the [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and the [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) read a camera or an image in the browser, with no account. For a printed label, the free [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) and [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) work offline on iPhone and Android.

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#get-started">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/runtimes-dark.png?v=57c63428574b">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/runtimes-light.png?v=6dbd5a8cf5ba" alt="One engine in the language you write: Rust on crates.io, Node.js and the browser on npm, Python on PyPI, Go, PHP, and the qrscan command line" width="100%">
    </picture>
  </a>
</p>

To scan many images from a notebook cell, use the Python package of the same engine: `pip install qrcode-barcode-scanner`. Every install route is in the [scanner repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust).

## Build it from source

You need Node.js 22, Python 3.9 or later and Git.

```sh
git clone https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust.git
cd qrcode-barcode-scanner-rust/integrations/jupyterlab
npm ci
npm test
python -m pip install jupyter-builder==1.3.0 build
npm run build:prod
python -m build
python -m pip install dist/jupyterlab_qrcode_barcode_scanner-0.1.3-py3-none-any.whl
```

`npm test` scans the test image with the bundled engine in the three profiles and checks the exact lines the panel shows. `npm run build:prod` refuses an engine whose WebAssembly module does not match its published SHA-256. The project's checks then install the wheel in a new JupyterLab, scan through the panel and from the file browser in Chrome, and uninstall it.

## Licensing

The extension's own code is MIT; see [LICENSE](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/jupyterlab/LICENSE). The engine it bundles is the npm package [`@qrcode-ai-com/qrcode-barcode-scanner-wasm`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm/v/0.14.0) 0.14.0, licensed `MIT AND Apache-2.0`: MIT for its project-authored source, Apache-2.0 for the GS1 Barcode Syntax Dictionary it holds, the tables and checks generated or rewritten from it, and its reader parts derived from rxing. Its source is the [`v0.14.0` tag](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/v0.14.0) of the scanner repository. The wheel holds both, so the package declares `MIT AND Apache-2.0`. [LICENSE-NOTES.md](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/jupyterlab/LICENSE-NOTES.md) says which file is which. Versions 0.1.0 and 0.1.1 bundled MIT engines and keep the license they shipped with.

Maintained by **Thibaut Mélen & Nicolas Cella** for **QR Code AI**, a product of **SuperNovae Studio**.

<!-- qrscan-source-license:v1 -->

## Source license

Project-authored scanner code and documentation in this checkout are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute this source in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version. A pinned engine, adapter or bundle may therefore have different terms from this working source. Read its packaged license and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) before reuse. The source change does not replace an archive or publish a new version.

<!-- /qrscan-source-license:v1 -->
