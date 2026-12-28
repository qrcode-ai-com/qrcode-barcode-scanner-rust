---
myst:
  html_meta:
    description: Read EAN-13, UPC-A, Code 128, GS1-128 and ITF-14 barcodes from an image in Python. Keep leading zeros and get the GTIN, the batch and the serial.
---

# Read a barcode from an image in Python

The same `scan()` call reads linear barcodes. This sample is a can of soda with an EAN-13, the barcode on a retail product.

```{image} images/photo-drink.webp
:alt: A can of blood orange soda lying on a red table among orange slices and ice, with an EAN-13 barcode printed across its side
:class: photo
:width: 1200
:height: 800
```

Install the scanner and download the picture:

```sh
python -m pip install qrcode-barcode-scanner
curl -fsSL -o drink.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/drink.jpg
```

```python
import qrcode_barcode_scanner as qr

with open("drink.jpg", "rb") as image:
    report = qr.scan(image.read())

code = report["detections"][0]
print(code["symbology"], code["content"]["text"])
```

```text
ean13 2400482700159
```

## Get the product number

An EAN or UPC barcode carries a GTIN, the number that identifies a product. It is in `payload`, always with 14 digits:

```python
print(code["payload"]["gtin"])
```

```text
02400482700159
```

A number that starts with 20 to 29, like this one, is given by a shop to its own articles: `restricted_circulation` is then in `payload`. The barcode of a book is an EAN-13 too: its 13 digits start with 978 or 979 and are the ISBN. To test your program with a title you know, make its barcode with the [ISBN barcode generator](https://qrcode-ai.com/en-US/barcode-generator/isbn).

## Keep the leading zeros

```{image} images/barcode-light.webp
:alt: A cereal box with a UPC-A barcode, underlined where the scanner read it, beside the Python lines that print its format, its 12 digits and its 14-digit product number
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/barcode-dark.webp
:alt: A cereal box with a UPC-A barcode, underlined where the scanner read it, beside the Python lines that print its format, its 12 digits and its 14-digit product number
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

A UPC-A, the product barcode of North America, has 12 digits. The first one is often a zero, as on this gift card.

```{image} images/photo-gift-card.webp
:alt: A green and cream gift card for ten coffees, with a UPC-A barcode, beside a cup of coffee on a dark blue table
:class: photo
:width: 1200
:height: 800
:loading: lazy
```

```sh
curl -fsSL -o gift-card.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/samples/gift-card.jpg
```

```python
with open("gift-card.jpg", "rb") as image:
    code = qr.scan(image.read())["detections"][0]

print(code["symbology"], code["content"]["text"], code["payload"]["gtin"])
print(int(code["content"]["text"]))
```

```text
upc_a 012345678905 00012345678905
12345678905
```

The second line shows the mistake: `int()` drops the zero, and the number no longer matches your catalogue. Store the digits as text, and compare products by `gtin`, which has 14 digits for every format. For more samples, type a product number into the [UPC-A generator](https://qrcode-ai.com/en-US/barcode-generator/upc-a) or, for the rest of the world, the [EAN-13 generator](https://qrcode-ai.com/en-US/barcode-generator/ean-13).

## Read a Code 128 label

Code 128 is common on stock and shipping labels, and it can hold letters. The label of this parcel has one, beside a QR code.

```{image} _static/parcel.webp
:alt: A yellow parcel on a yellow desk, its shipping label showing a blue QR code and a wide Code 128 barcode, beside an open box of lemons
:class: photo
:width: 1280
:height: 854
:loading: lazy
```

```sh
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg
```

```python
with open("parcel.jpg", "rb") as image:
    report = qr.scan(image.read(), formats=["code128", "ean13", "upc_a"])

for code in report["detections"]:
    print(code["symbology"], code["content"]["text"])
```

```text
code128 STOCK-4827
```

`formats` limits the scan to the formats you ask for, so the QR code of the label is left out. Without it, every format is read.

The names are the ones a report uses. Another spelling is refused, and the message lists the names you can use:

```python
try:
    qr.scan(b"", formats=["ean-13"])
except ValueError as error:
    print(str(error).split(";")[0])
```

```text
invalid option `formats`: unknown symbology `ean-13`
```

Write `ean13`. `qr.capabilities()["symbologies"]` gives the whole list.

## Get the batch and the serial number of a carton

A GS1-128 barcode is a Code 128 that holds several fields. Each field starts with a number that says what follows: `01` is the product, `10` the batch, `21` the serial number. The scanner separates them for you.

```{image} images/photo-carton.webp
:alt: An orange carton of clementines on an orange cloth, its label showing a long GS1-128 barcode with the product, batch and serial numbers
:class: photo
:width: 1200
:height: 800
:loading: lazy
```

```sh
curl -fsSL -o carton.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/samples/carton.jpg
```

```python
with open("carton.jpg", "rb") as image:
    code = qr.scan(image.read())["detections"][0]

for field in code["payload"]["elements"]:
    print(field["ai"], field["value"])
print(code["payload"]["conformant"])
```

```text
01 09506000134352
10 4827
21 0042
True
```

`conformant` is `True` when each field follows the GS1 rules. When it is `False`, `issues` says which rule is broken.

You can prepare a label like this one with the [GS1-128 generator](https://qrcode-ai.com/en-US/barcode-generator/gs1-128). A medicine or a small part often carries the same fields in a square code instead: the lines above read it too, as you can check with a code from the [Data Matrix generator](https://qrcode-ai.com/en-US/barcode-generator/data-matrix). A carton that needs only its product number uses an [ITF-14 barcode](https://qrcode-ai.com/en-US/barcode-generator/itf-14), which has the name `itf` in a report.

## When a barcode is not found

- Keep every bar in the picture, with white space at both ends. A barcode that lacks one of its bars often fails.
- Fill the photo with the barcode. Thin bars need pixels: move closer instead of using digital zoom.
- Scan the original photo, not a small preview of it.

Size is a common cause. The barcode of the can at the top of this page is 376 pixels wide. Reduced to a third, it is not found:

```sh
python -m pip install pillow
```

```python
import io

from PIL import Image

with Image.open("drink.jpg") as image:
    small = image.convert("RGB").resize((500, 333))

file = io.BytesIO()
small.save(file, "PNG")
print(qr.scan(file.getvalue(), budget_ms=0)["detections"])

file = io.BytesIO()
small.resize((1500, 1000)).save(file, "PNG")
print(qr.scan(file.getvalue(), budget_ms=0)["detections"][0]["content"]["text"])
```

```text
[]
2400482700159
```

The thinnest bar of the small copy is about one pixel wide. Enlarging it to its first size was enough here, because the copy is sharp. A blurred photo has lost its bars: take it again from closer.

Not sure where the fault is? Open the file in the online [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner), or print a [Code 128](https://qrcode-ai.com/en-US/barcode-generator/code-128) with a value you know and scan that instead.

In a stockroom, a phone settles the question faster than a file: the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) checks the check digit of an EAN or a UPC, and the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) reads the square codes of the same label, offline. For a format that is not on this page, the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) and the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) give you a sample to test with, and the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) reads it back.

[QR Code AI](https://qrcode-ai.com/en-US), which publishes this package, also has a [barcode guide for Python](https://qrcode-ai.com/en-US/barcode-scanner/sdk/python) and a [QR code guide for Python](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/python).
