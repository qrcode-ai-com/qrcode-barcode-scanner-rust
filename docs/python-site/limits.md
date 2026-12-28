---
myst:
  html_meta:
    description: Limits and errors of the Python QR code and barcode scanner. Time budgets, image size, wrong input, untrusted uploads and what the scanner cannot read.
---

# Limits and errors of the Python scanner

## No code is not an error

A blank image returns an empty list and no exception. This example draws one with [Pillow](https://pypi.org/project/pillow/):

```sh
python -m pip install qrcode-barcode-scanner pillow
```

```python
import io

import qrcode_barcode_scanner as qr
from PIL import Image

blank = io.BytesIO()
Image.new("RGB", (200, 200), "white").save(blank, "PNG")
print(qr.scan(blank.getvalue(), budget_ms=0)["detections"])
```

```text
[]
```

## Wrong input raises ValueError

The message ends with a stable code, so you can test for it:

```python
try:
    qr.scan(b"not an image")
except ValueError as error:
    print(str(error)[-9:])
```

```text
[QRS-001]
```

| Code | When |
| --- | --- |
| `QRS-001` | the bytes are not an image that can be read |
| `QRS-002` | the image is wider or taller than `max_dimension` |
| `QRS-003` | the image has more pixels than `max_pixels` |
| `QRS-006` | an option has a value the scanner does not know |

## Set limits for uploads

By default an image may have 10,000 pixels on a side and 64 million pixels in all. Lower both when strangers send you files. The size is checked before the pixels are read.

```{image} _static/parcel.webp
:alt: A yellow parcel on a yellow desk, its shipping label showing a blue QR code and a wide Code 128 barcode, beside an open box of lemons
:class: photo
:width: 1280
:height: 854
:loading: lazy
```

This picture has 1,500 pixels on its long side, more than the limit set below:

```sh
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg
```

```python
with open("parcel.jpg", "rb") as image:
    data = image.read()

try:
    qr.scan(data, max_dimension=1000)
except ValueError as error:
    print(error)
```

```text
image 1500x1000 exceeds limit 1000 [QRS-002]
```

## Time budgets

A `full` scan stops after 4000 ms, `fast` after 800 ms and `frame` after 80 ms. Pass `budget_ms` to choose another time, or `0` for no limit. The time starts after the file is decoded. When it runs out, `report["trace"]["budget_exhausted"]` is `True` and the report holds what was found so far.

## Leave a white margin around a barcode

```{image} images/margin-light.webp
:alt: The EAN-13 barcode of a drink can, twice. Without its first and last bars, nothing is found. With a white margin on every side, the scanner returns 2400482700159
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/margin-dark.webp
:alt: The EAN-13 barcode of a drink can, twice. Without its first and last bars, nothing is found. With a white margin on every side, the scanner returns 2400482700159
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

An EAN-13 or a UPC-A barcode reads in a picture cut at its bars: the scanner adds the white margin that is missing. A margin is still needed when:

- an EAN-8 or a UPC-E is cut at both ends;
- the picture also holds a code of another kind, such as a QR code;
- the cut goes into the bars.

Leave about 4 bars of the thinnest kind on each side, and 7 for UPC-E. When your images are cut too close, add the margin yourself. Here the sample picture of a can is cut at its bars, then without the first and the last one, then that way again but with a margin:

```sh
curl -fsSL -o drink.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/drink.jpg
```

```python
from PIL import ImageOps

with Image.open("drink.jpg") as image:
    can = image.convert("RGB")

whole = can.crop((816, 480, 1204, 612))  # cut at the first and last bars
short = can.crop((820, 480, 1200, 612))  # without the first and last bars
framed = ImageOps.expand(short, border=short.width // 10, fill="white")
for picture in (whole, short, framed):
    file = io.BytesIO()
    picture.save(file, "PNG")
    print([code["content"]["text"] for code in qr.scan(file.getvalue(), budget_ms=0)["detections"]])
```

```text
['2400482700159']
[]
['2400482700159']
```

The margin is easy to lose on a small pack, where the two short formats are used. To test one of them, export an [EAN-8 barcode](https://qrcode-ai.com/en-US/barcode-generator/ean-8) or a [UPC-E barcode](https://qrcode-ai.com/en-US/barcode-generator/upc-e), then scan the finished artwork and not only the barcode file.

## What to expect

- One report holds 16 different codes at most, and 16 copies of each.
- A code that is cut, covered or very blurred may not be read, even when a phone reads it after several frames.
- The text is data from a stranger. Do not open a link, run a command or build a query from it without a check.
- Dates, prices and product names are not in an EAN or UPC barcode. It holds a number that you look up.

A bug or a code that should be read? [Open an issue](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) with the image, if you can share it. For a security problem, follow the [security policy](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/SECURITY.md).

## When your program says no

Give the same picture to another reader before you change your code. The online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) take the file as it is, and the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) and the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) read the print itself, without a connection. If none of them reads it, the picture or the print is at fault: make the code again with the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator).

[QR Code AI](https://qrcode-ai.com/en-US) keeps two Python guides beside this one, [for QR codes](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/python) and [for barcodes](https://qrcode-ai.com/en-US/barcode-scanner/sdk/python).
