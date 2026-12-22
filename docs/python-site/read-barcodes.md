---
myst:
  html_meta:
    description: Read EAN-13, UPC-A and Code 128 barcodes from an image in Python, offline. Keep leading zeros, get the GTIN of a product and check a price code.
---

# Read a barcode from an image in Python

The same `scan()` call reads linear barcodes. This sample is an EAN-13, the barcode on a retail product:

```sh
python -m pip install qrcode-barcode-scanner
curl -fsSL -o product.png \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/v0.14.1/fixtures/symbology/ean13.png
```

```python
import qrcode_barcode_scanner as qr

with open("product.png", "rb") as image:
    report = qr.scan(image.read())

code = report["detections"][0]
print(code["symbology"], code["content"]["text"])
```

```text
ean13 9506000134352
```

## Get the product number

An EAN or UPC barcode carries a GTIN, the number that identifies a product. It is in `payload`, always with 14 digits:

```python
print(code["payload"]["gtin"])
```

```text
09506000134352
```

Keep these values as strings. A product number can start with a zero, and `int()` would drop it.

## Read a Code 128 label

Code 128 is common on stock and shipping labels. It can hold letters:

```sh
curl -fsSL -o stock.png \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/v0.14.1/fixtures/symbology/code128-stock-4827.png
```

```python
with open("stock.png", "rb") as image:
    report = qr.scan(image.read(), formats=["code128", "ean13", "upc_a"])

for code in report["detections"]:
    print(code["symbology"], code["content"]["text"])
```

```text
code128 STOCK-4827
```

`formats` limits the scan to the formats your labels use. Without it, every format is read.

## When a barcode is not found

- Leave white space at both ends of the bars. A cropped barcode often fails.
- Fill the photo with the barcode. Thin bars need pixels: move closer instead of using digital zoom.
- Scan the original photo, not a small preview of it.

Open the same file in the online [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) to compare. To print a label with a known value, use the [Code 128 generator](https://qrcode-ai.com/en-US/barcode-generator/code-128), or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) for EAN and UPC.
