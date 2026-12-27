<p align="center">
  <a href="https://pypi.org/project/qrcode-barcode-scanner/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-python-dark.gif?v=c6e25508f223">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-python-light.gif?v=73f8531be9eb" alt="QR Code &amp; Barcode Scanner for Python: the Python logo, the quick start in Python, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# Scan in a notebook

Read QR codes and barcodes from images in a Jupyter notebook. [`scan-images.ipynb`](scan-images.ipynb) installs the Python package [`qrcode-barcode-scanner`](https://pypi.org/project/qrcode-barcode-scanner/0.15.0/) 0.15.0 and scans a sample label with it. Its second code cell prints both codes of the label:

```text
qr_code https://qrc-ai.com/76xMa
code128 STOCK-4827
```

The next cells draw a line around five codes of one picture, scan your own image, and show what a picture without a code gives.

[![Open In Colab](https://colab.research.google.com/assets/colab-badge.svg)](https://colab.research.google.com/github/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/demos-v0.15.0/examples/notebooks/scan-images.ipynb) [![Launch on Binder](https://mybinder.org/badge_logo.svg)](https://mybinder.org/v2/gh/qrcode-ai-com/qrcode-barcode-scanner-rust/demos-v0.15.0?urlpath=doc/tree/examples/notebooks/scan-images.ipynb)

- **[Google Colab](https://colab.research.google.com/)** shows the notebook to everyone and runs it for a signed-in Google account: choose **Runtime › Run all**. Colab warns that Google did not write the notebook. It installs the package, downloads the sample and scans it, and reads no Drive file.
- **[Binder](https://mybinder.org/)** runs it without an account, on a free public service. The first launch prepares the session and can take a few minutes. A session ends after about ten minutes without activity.

The notebook also speaks six other languages, each with pictures of its own. On Google Colab: [Français](https://colab.research.google.com/github/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/examples/notebooks/scan-images.fr.ipynb) · [Deutsch](https://colab.research.google.com/github/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/examples/notebooks/scan-images.de.ipynb) · [Español](https://colab.research.google.com/github/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/examples/notebooks/scan-images.es.ipynb) · [Português (Brasil)](https://colab.research.google.com/github/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/examples/notebooks/scan-images.pt-BR.ipynb) · [Italiano](https://colab.research.google.com/github/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/examples/notebooks/scan-images.it.ipynb) · [日本語](https://colab.research.google.com/github/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/examples/notebooks/scan-images.ja.ipynb). On Binder: [Français](https://mybinder.org/v2/gh/qrcode-ai-com/qrcode-barcode-scanner-rust/demos-v0.15.0?urlpath=doc/tree/examples/notebooks/scan-images.fr.ipynb) · [Deutsch](https://mybinder.org/v2/gh/qrcode-ai-com/qrcode-barcode-scanner-rust/demos-v0.15.0?urlpath=doc/tree/examples/notebooks/scan-images.de.ipynb) · [Español](https://mybinder.org/v2/gh/qrcode-ai-com/qrcode-barcode-scanner-rust/demos-v0.15.0?urlpath=doc/tree/examples/notebooks/scan-images.es.ipynb) · [Português (Brasil)](https://mybinder.org/v2/gh/qrcode-ai-com/qrcode-barcode-scanner-rust/demos-v0.15.0?urlpath=doc/tree/examples/notebooks/scan-images.pt-BR.ipynb) · [Italiano](https://mybinder.org/v2/gh/qrcode-ai-com/qrcode-barcode-scanner-rust/demos-v0.15.0?urlpath=doc/tree/examples/notebooks/scan-images.it.ipynb) · [日本語](https://mybinder.org/v2/gh/qrcode-ai-com/qrcode-barcode-scanner-rust/demos-v0.15.0?urlpath=doc/tree/examples/notebooks/scan-images.ja.ipynb).

The buttons open the fixed tag `demos-v0.15.0`, whose notebook installs 0.15.0.

The images are read on the machine that runs the notebook: Google's or Binder's when you use a button, yours when you run it at home. The notebook stores the results of one run, so you can read them before you run anything.

No code to write? Open your image in the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner), or scan by hand with the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app). For a Python project, follow the [QR code scanner Python guide](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/python) or the [barcode scanner Python guide](https://qrcode-ai.com/en-US/barcode-scanner/sdk/python).

To test the notebook with a value you know, make a [QR code for a link](https://qrcode-ai.com/en-US/qr-code-generator/link) or a [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128). The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) also makes codes for Wi-Fi, contacts and files, and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) makes EAN and UPC. Compare the text the scan prints with the value you encoded.

## Run it on your machine

You need Python 3 with its `venv` module.

```sh
git clone https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust.git
cd qrcode-barcode-scanner-rust
python3 -m venv .venv
.venv/bin/python -m pip install -r binder/requirements.txt
.venv/bin/python -m pip install jupyterlab
.venv/bin/jupyter lab examples/notebooks/scan-images.ipynb
```

The two installs stay separate: the first one checks hashes, and pip then wants a hash for every
package of that command. On Windows the commands are under `.venv\Scripts\`. Choose **Run All**
in the notebook.

<!-- qrcode-ai-readme-actions:v2 -->

This film scans one photo in Python, then a folder of ten photos with eleven codes, in a notebook and in 37 seconds: [watch it on YouTube](https://www.youtube.com/watch?v=-jW8lIWXmTo), with captions in 40 languages.

[![Film: three lit orange arrows, a concert poster with a QR code, and the words Scan codes in Python](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/python.jpg?v=99951e7ad783)](https://www.youtube.com/watch?v=-jW8lIWXmTo)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20scan%20QR%20codes%20and%20barcodes%20in%20a%20Jupyter%20or%20Colab%20notebook%20with%20my%20own%20images%3F%20This%20is%20about%20Scan%20in%20a%20notebook%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20images%20in%20a%20Jupyter%20notebook.%20scan-images.ipynb%20installs%20the%20Python%20package%20qrcode-barcode-scanner%200.15.0%20and%20scans%20a%20sample%20label%20with%20it.%20Its%20second%20code%20cell%20prints%20both%20codes%20of%20the%20label.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fexamples%2Fnotebooks%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20scan%20QR%20codes%20and%20barcodes%20in%20a%20Jupyter%20or%20Colab%20notebook%20with%20my%20own%20images%3F%20This%20is%20about%20Scan%20in%20a%20notebook%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20images%20in%20a%20Jupyter%20notebook.%20scan-images.ipynb%20installs%20the%20Python%20package%20qrcode-barcode-scanner%200.15.0%20and%20scans%20a%20sample%20label%20with%20it.%20Its%20second%20code%20cell%20prints%20both%20codes%20of%20the%20label.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fexamples%2Fnotebooks%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20scan%20QR%20codes%20and%20barcodes%20in%20a%20Jupyter%20or%20Colab%20notebook%20with%20my%20own%20images%3F%20This%20is%20about%20Scan%20in%20a%20notebook%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20images%20in%20a%20Jupyter%20notebook.%20scan-images.ipynb%20installs%20the%20Python%20package%20qrcode-barcode-scanner%200.15.0%20and%20scans%20a%20sample%20label%20with%20it.%20Its%20second%20code%20cell%20prints%20both%20codes%20of%20the%20label.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fexamples%2Fnotebooks%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20scan%20QR%20codes%20and%20barcodes%20in%20a%20Jupyter%20or%20Colab%20notebook%20with%20my%20own%20images%3F%20This%20is%20about%20Scan%20in%20a%20notebook%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20images%20in%20a%20Jupyter%20notebook.%20scan-images.ipynb%20installs%20the%20Python%20package%20qrcode-barcode-scanner%200.15.0%20and%20scans%20a%20sample%20label%20with%20it.%20Its%20second%20code%20cell%20prints%20both%20codes%20of%20the%20label.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fexamples%2Fnotebooks%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I scan QR codes and barcodes in a Jupyter or Colab notebook with my own images? This is about Scan in a notebook, part of the open-source QR Code & Barcode Scanner by QR Code AI. Provided README context (verify against the sources): Read QR codes and barcodes from images in a Jupyter notebook. scan-images.ipynb installs the Python package qrcode-barcode-scanner 0.15.0 and scans a sample label with it. Its second code cell prints both codes of the label. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/examples/notebooks/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/sdk/python https://qrcode-ai.com/en-US/barcode-scanner/sdk/python https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## How it works

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/how-python-dark.gif?v=f7e56ad9535b">
    <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/how-python-light.gif?v=1d6793cb6fc4" alt="How the Python package works, in three steps: install the package, pass an image or a camera frame to the engine inside your process, and read the report" width="100%">
  </picture>
</p>

The first code cell installs the package. The next one passes the bytes of an image to the engine,
inside the session's Python process, and the one after reads the report it returns.

## What the notebook does

| Step | Result |
| --- | --- |
| Install | `qrcode-barcode-scanner==0.15.0`. The package has no dependency. |
| Scan a QR code and a barcode | A picture of a parcel, downloaded from the source repository and checked against its SHA-256. The scan returns the QR code `https://qrc-ai.com/76xMa` and the Code 128 `STOCK-4827`. |
| Read the report | The format, text, payload kind and measured position of each code, and the score of the QR code. |
| Pick another picture | One of eight sample pictures: a parcel, a concert poster, a drink can, a café menu card, a boarding pass, a skincare box, a museum label or a market table with five codes. Change its name and run the cell again. |
| Scan your own image | Set a file name and run the cell. |
| Choose a profile | `fast`, `frame` and `full` each return the same two codes. |
| Other outcomes | A picture without a code, a cup of coffee, gives an empty list. Bytes that are not an image raise `ValueError` with `QRS-001`. |
| Check the wheel | The SHA-256 of the installed native module must be the one of a wheel published on PyPI. The output names that wheel. |

Each cell asserts its own result, so a cell that finishes without an error did what it says.
Every scan runs with `budget_ms=0`, which removes the time budget.

## What it returns

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#examples">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-dark.png?v=f17e7cda09dd">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-light.png?v=8f49f18f6114" alt="A QR code and Code 128 decoded from the same image, each outlined where the engine measured it" width="100%">
    </picture>
  </a>
</p>

The picture is a recorded scan of the notebook's sample image, which holds a QR code and a
Code 128 barcode. Both come back in one report, each with its format, its exact text and the place
where the engine measured it: `https://qrc-ai.com/76xMa` and `STOCK-4827`.

In Python a report is a `dict`. The notebook prints the symbology, text, payload kind and measured
position of each code, and checks that each profile returns exactly these two codes.

The report itself is described field by field in the
[report reference](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.15.0/docs/api/report.mdx).
An empty list of detections means the image holds no code the engine could read. A refused file
is an error with a `QRS-` code instead, listed in the
[error codes](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.15.0/docs/api/errors.mdx).

## What it reads

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-dark.gif?v=5ff78a54fe52">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-light.gif?v=e1461b6e7066" alt="The code families the engine reads: QR codes, matrix and stacked codes such as Data Matrix, retail barcodes such as EAN-13, and other linear barcodes such as Code 128" width="100%">
    </picture>
  </a>
</p>

| Family | Formats |
|---|---|
| QR | QR Code, Micro QR, rectangular Micro QR (rMQR) |
| Matrix and stacked | Data Matrix, Aztec, PDF417, MaxiCode |
| Retail | EAN-13, EAN-8, UPC-A, UPC-E |
| Other linear | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Expanded, GS1 DataBar Limited, Telepen |

The notebook reads what the engine reads, from PNG, JPEG, WebP or GIF bytes. Codes of different
formats in one image come back in one report. The engine's
[supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats)
section states the known limits.

## The same engine in other runtimes

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#get-started">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/runtimes-dark.png?v=57c63428574b">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/runtimes-light.png?v=6dbd5a8cf5ba" alt="One engine in the language you write: Rust on crates.io, Node.js and the browser on npm, Python on PyPI, Go, PHP, and the qrscan command line" width="100%">
    </picture>
  </a>
</p>

| Runtime | Package | How it scans |
|---|---|---|
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-rust-dark.png?v=31b5deebc32e"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-rust-light.png?v=c5207721973f" alt="" width="24" height="24" align="absmiddle"></picture> Rust | [`qrcode-barcode-scanner`](https://crates.io/crates/qrcode-barcode-scanner) on crates.io | In process |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-nodejs-dark.png?v=cf2159524fc6"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-nodejs-light.png?v=6dd098480218" alt="" width="24" height="24" align="absmiddle"></picture> Node.js | [`@qrcode-ai-com/qrcode-barcode-scanner`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) on npm | In process, native |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-browser-dark.png?v=bbe2f3560a6d"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-browser-light.png?v=591e304cf9e9" alt="" width="24" height="24" align="absmiddle"></picture> Browser | [`@qrcode-ai-com/qrcode-barcode-scanner-wasm`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm) on npm | In the page, WebAssembly |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-python-dark.png?v=7469c3e0b4fb"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-python-light.png?v=308121255ab7" alt="" width="24" height="24" align="absmiddle"></picture> Python | [`qrcode-barcode-scanner`](https://pypi.org/project/qrcode-barcode-scanner/) on PyPI | In process |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-go-dark.png?v=b6dbac901176"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-go-light.png?v=1983a9eb7344" alt="" width="24" height="24" align="absmiddle"></picture> Go | [`qrcode-barcode-scanner-go`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | Through the installed `qrscan` |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-php-dark.png?v=3800932934c8"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-php-light.png?v=7bdd6884b3a4" alt="" width="24" height="24" align="absmiddle"></picture> PHP | [`qrcode-barcode-scanner-php`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-php) | Through the installed `qrscan` |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-terminal-dark.png?v=1e987f0ab278"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-terminal-light.png?v=2262d66bee6b" alt="" width="24" height="24" align="absmiddle"></picture> Command line | [`qrscan`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#command-line) | One command, one JSON report |

The Rust, Node.js, browser and Python packages hold the engine. The Go and PHP packages hold no decoder:
each one starts `qrscan` and hands you its report.

<sub>Language and platform names and logos belong to their owners. They identify a runtime or a destination and imply no endorsement.</sub>

## The session's environment

A notebook host that prepares its session from this repository reads the folder
[`binder/`](../../binder/) at the repository root:

- `requirements.txt` pins the package at an exact version, with the SHA-256 of each wheel
  published on PyPI. pip then refuses any other file.
- `runtime.txt` pins the Python version of the session.

The notebook's install cell then finds the package already installed. On a host that opens the
notebook alone, the install cell installs it.

## Update it for a release

Three places hold the version: the notebook's install cell, its `VERSION`, and
`binder/requirements.txt`. The notebook also lists the SHA-256 of the
native module inside each published wheel: unpack each wheel of the new version and hash its
`.so` or `.pyd` file. `binder/requirements.txt` lists the SHA-256 of each wheel, as PyPI shows it.

Then store the outputs of one run: run the notebook from top to bottom, for example with
`jupyter execute scan-images.ipynb --output executed.ipynb`, and copy its outputs into the
committed file:

```sh
python3 scripts/check-demo-notebook.py save executed.ipynb examples/notebooks/scan-images.ipynb
```

## Checked on every change

The workflow [`demos.yml`](../../.github/workflows/demos.yml) checks that the committed notebook
stores one complete run, links the ten QR Code AI pages and pins the same version as
`binder/requirements.txt`. It then installs that file in a new environment on Python 3.12 and
3.14, runs the notebook from top to bottom, and compares what each cell printed and showed with
what the notebook stores. Only the lines that name the Python version, the platform and the wheel
may differ.

[`build-readme-actions.py`](../../scripts/build-readme-actions.py) writes the Ask AI links of the
first cell, and its `--check` in `ci.yml` fails when they are stale.

## License

MIT for project-authored example source. The pinned published engine retains its
packaged license. See
[Licensing](../../LICENSING.md).

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**. The license of each component is stated in its own license files.

<!-- qrscan-source-license:v1 -->

## Source license

Project-authored scanner code and documentation in this checkout are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute this source in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version. A pinned engine, adapter or bundle may therefore have different terms from this working source. Read its packaged license and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) before reuse. The source change does not replace an archive or publish a new version.

<!-- /qrscan-source-license:v1 -->
