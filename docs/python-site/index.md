---
myst:
  html_meta:
    description: Read QR codes and barcodes from an image in Python. Install one wheel, call scan(), and get the text, format and position of each code. No system library.
    # Read by Google Search Console to prove who owns the site. Public by design.
    google-site-verification: PLy4GVxylS-7HdahQ8Pd1M2RR6CGSSBtNgb-30pD7vk
---

# Python QR Code Scanner and Barcode Reader

Read every QR code and barcode in an image with one Python call. You get the exact text, the format and the position of each code: QR Code, Data Matrix, PDF417, EAN-13, UPC-A, Code 128 and more. The decoder is inside the wheel. There is no system library to install, and no image leaves your machine.

```sh
python -m pip install qrcode-barcode-scanner
```

## Your first scan

Download a sample picture of a parcel, whose label holds a QR code and a Code 128 barcode:

```sh
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg
```

<img class="photo" src="_static/parcel.webp" width="1280" height="854" alt="A yellow parcel on a yellow desk, its shipping label showing a blue QR code and a wide Code 128 barcode, beside an open box of lemons" loading="lazy">

Then scan it:

```python
import qrcode_barcode_scanner as qr

with open("parcel.jpg", "rb") as image:
    report = qr.scan(image.read())

for code in report["detections"]:
    print(code["symbology"], code["content"]["text"])
```

It prints both values:

```text
qr_code https://qrc-ai.com/76xMa
code128 STOCK-4827
```

<img class="scan only-light-scan" src="_static/scan-light.webp" width="1920" height="840" alt="Five codes on a market table, a QR code, a Data Matrix, an Aztec code, an EAN-13 and a Code 128 barcode, each outlined where the scanner measured it, beside the Python call and the five texts it returns" loading="lazy">
<img class="scan only-dark-scan" src="_static/scan-dark.webp" width="1920" height="840" alt="Five codes on a market table, a QR code, a Data Matrix, an Aztec code, an EAN-13 and a Code 128 barcode, each outlined where the scanner measured it, beside the Python call and the five texts it returns" loading="lazy">

The same call reads every code of a picture: here, five formats on one market table. This picture is
one of eight [sample scenes](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/docs/assets/scenes) that you can download and scan.

To try it without installing anything, open the [notebook in Google Colab](https://colab.research.google.com/github/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/examples/notebooks/scan-images.ipynb): it reads these pictures, then yours.

An image without a code is not an error: `report["detections"]` is an empty list. If you can see a code in it, read [why a QR code or a barcode does not scan](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/fix-a-code/code-not-scanning).

## Watch it in 37 seconds

This film scans one picture in Python, then a whole folder in a notebook: ten pictures, eleven codes, one table. It has music and no voice, and its words are on the screen.

```{raw} html
<iframe class="film" src="https://www.youtube-nocookie.com/embed/-jW8lIWXmTo?hl=en" title="How to read QR codes and barcodes from an image in Python (one pip install)" width="1280" height="720" allow="autoplay; encrypted-media; fullscreen; picture-in-picture" allowfullscreen loading="lazy" referrerpolicy="strict-origin-when-cross-origin"></iframe>
```

The player is YouTube’s. You can also [watch the film on YouTube](https://www.youtube.com/watch?v=-jW8lIWXmTo).

## Where to go next

- [Install](install.md): Python versions, platforms and a pinned version
- [Read a QR code](read-qr-codes.md): links, Wi-Fi codes and positions
- [Read a barcode](read-barcodes.md): EAN, UPC and Code 128, with leading zeros kept
- [Scan a Pillow image or a camera frame](frames.md): pixels instead of a file
- [Report fields](report.md): what each key holds
- [Scannability score](scoring.md): how well a code will scan once printed
- [Limits and errors](limits.md): time, size and wrong input

## Try it without code

Not sure that a photo can be read at all? Open it in the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner): both decode in your browser. To scan by hand, use the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) on iPhone or Android.

You can also make test images with a value you know. The [link QR code generator](https://qrcode-ai.com/en-US/qr-code-generator/link) turns a web address into a code, and the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) covers Wi-Fi, contacts and files. For stock numbers, use the [Code 128 generator](https://qrcode-ai.com/en-US/barcode-generator/code-128); for EAN and UPC, use the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator).

[QR Code AI](https://qrcode-ai.com/en-US) also has a short guide to the [Python QR code scanner SDK](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/python) and one to the [Python barcode scanner SDK](https://qrcode-ai.com/en-US/barcode-scanner/sdk/python).

<!-- qrcode-ai-readme-actions:v2 -->

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20read%20a%20QR%20code%20and%20a%20barcode%20from%20an%20image%20in%20Python%3F%20This%20is%20about%20the%20Python%20package%20of%20QR%20Code%20%26%20Barcode%20Scanner%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20One%20call%20reads%20every%20QR%20code%20and%20barcode%20of%20an%20image%20and%20returns%20a%20dict%20with%20the%20text%2C%20the%20format%20and%20the%20position%20of%20each%20code.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fqrcode-barcode-scanner.readthedocs.io%2F%20https%3A%2F%2Fpypi.org%2Fproject%2Fqrcode-barcode-scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Ftree%2Fmain%2Fcrates%2Fqrcode-ai-scanner-py%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fpython)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20read%20a%20QR%20code%20and%20a%20barcode%20from%20an%20image%20in%20Python%3F%20This%20is%20about%20the%20Python%20package%20of%20QR%20Code%20%26%20Barcode%20Scanner%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20One%20call%20reads%20every%20QR%20code%20and%20barcode%20of%20an%20image%20and%20returns%20a%20dict%20with%20the%20text%2C%20the%20format%20and%20the%20position%20of%20each%20code.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fqrcode-barcode-scanner.readthedocs.io%2F%20https%3A%2F%2Fpypi.org%2Fproject%2Fqrcode-barcode-scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Ftree%2Fmain%2Fcrates%2Fqrcode-ai-scanner-py%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fpython)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20read%20a%20QR%20code%20and%20a%20barcode%20from%20an%20image%20in%20Python%3F%20This%20is%20about%20the%20Python%20package%20of%20QR%20Code%20%26%20Barcode%20Scanner%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20One%20call%20reads%20every%20QR%20code%20and%20barcode%20of%20an%20image%20and%20returns%20a%20dict%20with%20the%20text%2C%20the%20format%20and%20the%20position%20of%20each%20code.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fqrcode-barcode-scanner.readthedocs.io%2F%20https%3A%2F%2Fpypi.org%2Fproject%2Fqrcode-barcode-scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Ftree%2Fmain%2Fcrates%2Fqrcode-ai-scanner-py%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fpython)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20read%20a%20QR%20code%20and%20a%20barcode%20from%20an%20image%20in%20Python%3F%20This%20is%20about%20the%20Python%20package%20of%20QR%20Code%20%26%20Barcode%20Scanner%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20One%20call%20reads%20every%20QR%20code%20and%20barcode%20of%20an%20image%20and%20returns%20a%20dict%20with%20the%20text%2C%20the%20format%20and%20the%20position%20of%20each%20code.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fqrcode-barcode-scanner.readthedocs.io%2F%20https%3A%2F%2Fpypi.org%2Fproject%2Fqrcode-barcode-scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Ftree%2Fmain%2Fcrates%2Fqrcode-ai-scanner-py%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fpython)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

> How do I read a QR code and a barcode from an image in Python? This is about the Python package of QR Code & Barcode Scanner, open source and published by QR Code AI. Provided README context (verify against the sources): One call reads every QR code and barcode of an image and returns a dict with the text, the format and the position of each code. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://qrcode-barcode-scanner.readthedocs.io/ https://pypi.org/project/qrcode-barcode-scanner/ https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/crates/qrcode-ai-scanner-py https://qrcode-ai.com/en-US/qr-code-scanner/sdk/python https://qrcode-ai.com/en-US/barcode-scanner/sdk/python

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

```{toctree}
:hidden:

Install <install>
Read a QR code <read-qr-codes>
Read a barcode <read-barcodes>
Pillow images and camera frames <frames>
Report fields <report>
Scannability score <scoring>
Limits and errors <limits>
```
