<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-python-dark.gif?v=c6e25508f223">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-python-light.gif?v=73f8531be9eb" alt="QR Code &amp; Barcode Scanner for Python: the Python logo, the quick start in Python, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner for Python

Read QR codes and barcodes from an image in Python. One call returns the text, the format and the position of each code: QR Code, Data Matrix, PDF417, EAN-13, UPC-A, Code 128 and more. The wheel holds the whole decoder, written in Rust. There is no system library to install, and no image leaves your machine.

```sh
pip install qrcode-barcode-scanner
```

If `pip` is not found, or answers `externally-managed-environment`, make a virtual environment first. This is usual on
a Mac and on recent Linux systems:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install qrcode-barcode-scanner
```

## Scan an image

Download this sample picture of a parcel, whose label holds a QR code and a Code 128 barcode:

```sh
curl -fsSL -o label.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg
```

Save this as `scan.py`:

```python
from pathlib import Path

import qrcode_barcode_scanner as qr

report = qr.scan(Path("label.jpg").read_bytes())

for code in report["detections"]:
    # repr: a stranger wrote this text, and it can hold terminal control sequences
    print(code["symbology"], repr(code["content"]["text"]))
```

`python scan.py` prints both values:

```text
qr_code 'https://qrc-ai.com/76xMa'
code128 'STOCK-4827'
```

An image without a code gives an empty `detections` list, so this script prints nothing. Keep the text
as a string: a product number can start with a zero.

<!-- qrcode-ai-readme-actions:v2 -->

This film scans one photo in Python, then a folder of ten photos with eleven codes, in a notebook and in 37 seconds: [watch it on YouTube](https://www.youtube.com/watch?v=-jW8lIWXmTo), with captions in 40 languages.

[![Film: three lit orange arrows, a concert poster with a QR code, and the words Scan codes in Python](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/python.jpg?v=99951e7ad783)](https://www.youtube.com/watch?v=-jW8lIWXmTo)

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20Python%2C%20and%20what%20does%20each%20result%20contain%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Python%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20Python.%20One%20call%20returns%20the%20text%2C%20the%20format%20and%20the%20position%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20wheel%20holds%20the%20whole%20decoder%2C%20written%20in%20Rust.%20There%20is%20no%20system%20library%20to%20install%2C%20and%20no%20image%20leaves%20your%20machine.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fpypi.org%2Fproject%2Fqrcode-barcode-scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fpython.mdx%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20Python%2C%20and%20what%20does%20each%20result%20contain%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Python%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20Python.%20One%20call%20returns%20the%20text%2C%20the%20format%20and%20the%20position%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20wheel%20holds%20the%20whole%20decoder%2C%20written%20in%20Rust.%20There%20is%20no%20system%20library%20to%20install%2C%20and%20no%20image%20leaves%20your%20machine.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fpypi.org%2Fproject%2Fqrcode-barcode-scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fpython.mdx%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20Python%2C%20and%20what%20does%20each%20result%20contain%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Python%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20Python.%20One%20call%20returns%20the%20text%2C%20the%20format%20and%20the%20position%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20wheel%20holds%20the%20whole%20decoder%2C%20written%20in%20Rust.%20There%20is%20no%20system%20library%20to%20install%2C%20and%20no%20image%20leaves%20your%20machine.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fpypi.org%2Fproject%2Fqrcode-barcode-scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fpython.mdx%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20Python%2C%20and%20what%20does%20each%20result%20contain%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Python%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20an%20image%20in%20Python.%20One%20call%20returns%20the%20text%2C%20the%20format%20and%20the%20position%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20wheel%20holds%20the%20whole%20decoder%2C%20written%20in%20Rust.%20There%20is%20no%20system%20library%20to%20install%2C%20and%20no%20image%20leaves%20your%20machine.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fpypi.org%2Fproject%2Fqrcode-barcode-scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fpython.mdx%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I read QR codes and barcodes from an image in Python, and what does each result contain? This is about QR Code & Barcode Scanner for Python, open source and published by QR Code AI. Provided README context (verify against the sources): Read QR codes and barcodes from an image in Python. One call returns the text, the format and the position of each code: QR Code, Data Matrix, PDF417, EAN-13, UPC-A, Code 128 and more. The wheel holds the whole decoder, written in Rust. There is no system library to install, and no image leaves your machine. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://pypi.org/project/qrcode-barcode-scanner/ https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/api/python.mdx https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/sdk/python https://qrcode-ai.com/en-US/barcode-scanner/sdk/python https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Read five codes in one picture

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/README.md">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-dark.jpg?v=c7f0a8f02ed0">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-light.jpg?v=49a6a7bb0f1f" alt="A market table seen from above and the five codes the scanner read in it: a QR code on a pesto tag, a Data Matrix on a basil card, an Aztec code and a Code 128 on a receipt, and an EAN-13 on a lime sticker" width="100%">
    </picture>
  </a>
</p>

One call reads the QR codes and barcodes of a picture, whatever their formats. Download the picture under the name
the script reads, and run it again:

```sh
curl -fsSL -o label.jpg https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg
python scan.py
```

```text
qr_code 'https://qrcode-ai.com'
data_matrix 'CRATE-07'
aztec 'PAID 14.50'
ean13 '2400612002405'
code128 '48120612'
```

## When the picture holds no code

<p align="center">
  <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/objects/coffee-without-code.jpg?v=3f8d2d4cf293" alt="A flat white and a croissant on a sunny cafe table, with no code in the picture" width="440">
</p>

This picture has nothing to read. `scan` raises no exception: the list is empty, and `trace` says whether the search was
finished.

```python
def read(image: bytes) -> str:
    report = qr.scan(image)
    if report["detections"]:
        return report["detections"][0]["content"]["text"]
    if report["trace"]["budget_exhausted"]:
        return "the time limit stopped the search: try budget_ms=0"
    return "no code in this picture"
```

## Scan a Pillow image or a camera frame

`scan` takes the bytes of a PNG, JPEG, WebP or GIF file. `scan_frame` takes raw RGBA pixels, so an
image already open in Pillow (`pip install pillow`) needs no second encoding:

```python
import qrcode_barcode_scanner as qr
from PIL import Image

image = Image.open("label.jpg").convert("RGBA")
report = qr.scan_frame(image.tobytes(), image.width, image.height, profile="full")
```

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#get-started">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/how-python-dark.gif?v=f7e56ad9535b">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/how-python-light.gif?v=1d6793cb6fc4" alt="How the Python package works, in three steps: install the package, pass an image or a camera frame to the engine inside your process, and read the report" width="100%">
    </picture>
  </a>
</p>

| Function | Input | Default profile |
|---|---|---|
| `scan(image, profile="full", ...)` | Bytes of a PNG, JPEG, WebP or GIF file | `full`, 4000 ms |
| `scan_frame(rgba, width, height, profile="frame", ...)` | RGBA pixels | `frame`, 80 ms, without a score |
| `capabilities()` | Nothing; lists the formats and readers built into the wheel | |

<details>
<summary>All options, limits, budgets and exact payloads</summary>

Both scan functions accept `max_dimension`, `max_pixels` and `budget_ms`.
The default caps are 10000 px per side and 64 million pixels; lower them when
processing untrusted uploads. Caps are checked before pixel work.

Both also accept `formats`, a list of the symbologies to look for by the names
a report uses, such as `["qr_code", "ean13"]`. No reader of another symbology
runs, and `report["trace"]["formats"]` says what was looked for. Unset or
empty reads every symbology; an unknown name raises `ValueError` ending
`[QRS-006]`.

`retail` selects the GS1 retail transmit mode: `"mode1"` adds
`report["retail"]` with each item's GTIN, `"mode2"` with its richest GS1 data,
`"mode3"` with every symbol under the item's label identification, one pack
per GTIN with the detections it groups. Unset or `"off"` adds no
`retail` key; an unknown mode raises `ValueError` ending `[QRS-006]`.

An unset budget uses the profile default: `full` 4000 ms, `fast` 800 ms,
`frame` 80 ms. `budget_ms=0` removes the scan budget for reproducible scans.
The clock starts after image decoding; the input caps bound the decoding step.
A budget that prevents planned work sets
`report["trace"]["budget_exhausted"]` to `True`. A `None` score then means
"not judged", and an empty detections list does not establish a completed search.

Invalid input or invalid scan options raise `ValueError`; engine faults carry their `QRS-xxx` code.

`content["raw"]` is base64: original payload bytes for the QR family, the
reader's reading for other symbologies. `content["charset"]` describes how
`content["text"]` reads them. `unknown` is the only lossy charset; use `raw`
in that case. Optional `eci` and `fnc1` fields preserve ECI declarations and
FNC1 position. Compare content identity using symbology, raw bytes, FNC1 and
compatible ECI declarations, never display text alone.

</details>

## What it returns

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#examples">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-dark.png?v=f17e7cda09dd">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-light.png?v=8f49f18f6114" alt="A QR code and Code 128 decoded from the same image, each outlined where the engine measured it" width="100%">
    </picture>
  </a>
</p>

This is a recorded scan of a parcel that holds the same two codes. The report is a plain `dict`,
ready for `json.dumps`:

| Key | Meaning |
|---|---|
| `detections` | One entry for each distinct content. Two printed copies are one entry with two `occurrences`. |
| `score` | How well a QR code will scan, from 0 to 100. `None` means it was not measured, never zero. |
| `hints` | What would make the QR code easier to scan. |
| `trace` | What the scan did, with `budget_exhausted` when the time budget cut it short. |

A linear barcode can have two end points instead of four corners. The score is a software
measurement for QR codes; it does not replace a hardware barcode verifier. The package never opens
a link that it decodes.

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
| Other linear | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

Codes of different formats in one image come back in one report. The
[supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats) section of the repository states the known limits.

## Common errors

| What you see | Why | What to do |
|---|---|---|
| `TypeError: 'str' object is not an instance of 'bytes'` | `scan` received a path | Pass the content: `qr.scan(Path("label.jpg").read_bytes())` |
| `ValueError: unsupported or corrupt image … [QRS-001]` | The bytes are a PDF, a HEIC photo, or a web page saved as `.png` | Open the file with a PDF library, or with Pillow, and use `scan_frame`. For a HEIC photo, [Pillow needs one more package](#questions) |
| `ValueError: buffer length … does not match expected … [QRS-004]` | The pixels are RGB or BGR, not RGBA | Convert first: `image.convert("RGBA")` in Pillow, `cv2.COLOR_BGR2RGBA` in OpenCV |
| ``ValueError: … unknown symbology `qrcode` … [QRS-006]`` | `formats` takes the names a report uses | Write `qr_code`. The message lists every name |
| `ValueError: image … exceeds limit … [QRS-002]` | A side is longer than 10,000 pixels | Make the image smaller, or raise `max_dimension` for files you trust |
| `error: externally-managed-environment` | The Python of your system keeps its packages for itself | Make a virtual environment, with the three lines under the first command of this page. On Debian and Ubuntu, `sudo apt install python3-venv` adds what it needs |
| pip builds from source and asks for Rust | There is no wheel for your platform | See the list of wheels just below |

## Questions

**How do I scan a barcode with OpenCV in Python?** On a server, install it with `pip install opencv-python-headless`: the other package
needs the libraries of a screen. Convert the frame from BGR to RGBA and pass its pixels. The same lines read a
webcam, with `cv2.VideoCapture(0)` in place of `cv2.imread`:

```python
import cv2
import qrcode_barcode_scanner as qr

frame = cv2.imread("market.jpg")
rgba = cv2.cvtColor(frame, cv2.COLOR_BGR2RGBA)
height, width = rgba.shape[:2]
report = qr.scan_frame(rgba.tobytes(), width, height, profile="full")
```

For live video, leave `profile` out: a frame then takes 80 ms at most and gets no score.

**How do I read a HEIC photo, as an iPhone takes them?** Pillow opens it after `pip install pillow pillow-heif`:

```python
from PIL import Image
from pillow_heif import register_heif_opener

import qrcode_barcode_scanner as qr

register_heif_opener()
image = Image.open("photo.heic").convert("RGBA")
report = qr.scan_frame(image.tobytes(), image.width, image.height, profile="full")
```

**How do I read a QR code from a PDF in Python?** Turn each page into an image. With
[`pypdfium2`](https://pypi.org/project/pypdfium2/) and Pillow, from `pip install pypdfium2 pillow`:

```python
import pypdfium2
import qrcode_barcode_scanner as qr

for page in pypdfium2.PdfDocument("invoice.pdf"):
    image = page.render(scale=3).to_pil().convert("RGBA")
    report = qr.scan_frame(image.tobytes(), image.width, image.height, profile="full")
    print([code["content"]["text"] for code in report["detections"]])
```

**pyzbar says that it cannot find zbar. Is it needed here?** No. [`pyzbar`](https://pypi.org/project/pyzbar/) calls the ZBar library,
which you install yourself on macOS and Linux. The wheel of this package holds its decoder, so `pip install` is enough.

**When is another package a better choice?** [`zxing-cpp`](https://pypi.org/project/zxing-cpp/) also writes barcodes and takes NumPy arrays
as they are. This package reads only, and adds the parsed content of a code, such as Wi-Fi or GS1 fields, and a score for QR codes.

**Can I use it in Django, Flask or FastAPI?** Yes. Pass the bytes of the uploaded file to `scan`, lower `max_dimension`, and keep a time
limit with `budget_ms`.

**Can it create a QR code?** No, it only reads. Create one with the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) and
check the picture with `qr.scan`.

## Python versions and platforms

Python 3.9 or later is required. Wheels are published for macOS (Apple Silicon and Intel), Linux
with glibc (ARM64 and x64), Linux with musl such as Alpine (x64) and Windows (x64). On another
platform pip builds the package from source, which needs Rust; add `--only-binary=:all:` to make pip
stop instead. The [PyPI file list](https://pypi.org/project/qrcode-barcode-scanner/#files) shows the
wheels of each release.

## Test data and a second opinion

A notebook is a good place to check a batch of labels. Encode the identifiers you expect with the
[Code 128 generator](https://qrcode-ai.com/en-US/barcode-generator/code-128) or, for EAN, UPC and Data Matrix, with the
[barcode generator](https://qrcode-ai.com/en-US/barcode-generator). For QR codes, the
[link QR code generator](https://qrcode-ai.com/en-US/qr-code-generator/link) takes a web address and the
[QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) covers Wi-Fi, contacts and files. Then compare the decoded list
with your own.

When one picture of a batch gives nothing, open it in the online
[QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) to see whether the
picture or the settings are the cause. For codes on paper or on a screen, there is a
[QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) and a [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app)
for iPhone and Android. The Python guides for [QR codes](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/python) and for
[barcodes](https://qrcode-ai.com/en-US/barcode-scanner/sdk/python) explain the input limits and the exact bytes of a code.

## The same engine in other languages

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

The Rust, Node.js, browser and Python packages hold the engine. The Go and PHP packages start the
installed `qrscan` command and hand you its report. Packages also exist for
[.NET](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner),
[Ruby](https://rubygems.org/gems/qrcode-barcode-scanner),
[Flutter](https://pub.dev/packages/qr_barcode_scanner),
[Swift](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift),
[Android](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) and
[Deno](https://jsr.io/@qrcode-ai-com/qrcode-barcode-scanner).

<sub>Language and platform names and logos belong to their owners. They identify a runtime or a destination and imply no endorsement.</sub>

## Documentation and license

[Documentation](https://qrcode-barcode-scanner.readthedocs.io/en/latest/) ·
[Python guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.15.0/docs/api/python.mdx) ·
[Report format](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.15.0/spec/01-report.md) ·
[Notebook example](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/examples/notebooks) ·
[Changelog](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/CHANGELOG.md) ·
[Security](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.15.0/SECURITY.md) ·
[Report a bug](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues)

Releases up to 0.9.0 were published as `qrcode-ai-scanner`. To change over, uninstall that package,
install this one and import `qrcode_barcode_scanner`; the functions and the report keep their names.
The [migration guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.15.0/docs/guides/migrate-to-qrcode-barcode-scanner.mdx) has the
details.

The package is `MIT AND Apache-2.0 AND ISC`. Our source is under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE);
the reader code derived from rxing and the GS1 Barcode Syntax Dictionary are under Apache-2.0, and
the QR code search derived from quirc is under ISC. The wheel carries the three texts and the GS1
notice, and the [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md)
lists each part.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**. The license of each component is stated in its own license files.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
