---
myst:
  html_meta:
    description: Read QR codes and barcodes from an image in Python. Install one wheel, call scan(), and get the text, format and position of each code. No system library.
---

# Python QR Code Scanner and Barcode Reader

Read every QR code and barcode in an image with one Python call. You get the exact text, the format and the position of each code: QR Code, Data Matrix, PDF417, EAN-13, UPC-A, Code 128 and more. The decoder is inside the wheel. There is no system library to install, and no image leaves your machine.

```sh
python -m pip install qrcode-barcode-scanner
```

## Your first scan

Download a photo of a parcel, whose label holds a QR code and a Code 128 barcode:

```sh
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/c87bdfd1052edf98e3450c386477860137f895e0/docs/assets/scenes/parcel.jpg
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

An image without a code is not an error: `report["detections"]` is an empty list. If you can see a code in it, read [why a QR code or a barcode does not scan](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/fix-a-code/code-not-scanning).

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

QR Code AI also has a short guide to the [Python QR code scanner SDK](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/python) and one to the [Python barcode scanner SDK](https://qrcode-ai.com/en-US/barcode-scanner/sdk/python).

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
