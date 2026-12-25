---
myst:
  html_meta:
    description: Scan a Pillow image, a NumPy array or a camera frame for QR codes and barcodes in Python, from raw RGBA pixels and without a temporary file.
---

# Scan a Pillow image or camera frame in Python

When the image is already in memory, pass its pixels to `scan_frame()`. It takes RGBA bytes, a width and a height, and returns the same report as `scan()`. This example opens the sample picture of a parcel with [Pillow](https://pypi.org/project/pillow/).

```{image} _static/parcel.webp
:alt: A yellow parcel on a yellow desk, its shipping label showing a blue QR code and a wide Code 128 barcode, beside an open box of lemons
:class: photo
:width: 1280
:height: 854
```

Install both packages and download the picture:

```sh
python -m pip install qrcode-barcode-scanner pillow
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg
```

```python
import qrcode_barcode_scanner as qr
from PIL import Image

frame = Image.open("parcel.jpg").convert("RGBA")
report = qr.scan_frame(frame.tobytes(), frame.width, frame.height, profile="fast", budget_ms=0)

for code in report["detections"]:
    print(code["symbology"], code["content"]["text"])
```

```text
qr_code https://qrc-ai.com/76xMa
code128 STOCK-4827
```

```{image} images/frame-light.webp
:alt: A boarding pass seen through a camera view, its Aztec code outlined, beside the call that passes the pixels, the width and the height, and the text it returns
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/frame-dark.webp
:alt: A boarding pass seen through a camera view, its Aztec code outlined, beside the call that passes the pixels, the width and the height, and the text it returns
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

## Give four bytes for each pixel

The bytes must be exactly `width * height * 4` long: red, green, blue and alpha. An image with three bytes for each pixel is refused, and the message gives both lengths:

```python
rgb = frame.convert("RGB")
try:
    qr.scan_frame(rgb.tobytes(), rgb.width, rgb.height)
except ValueError as error:
    print(error)
```

```text
buffer length 4500000 does not match expected 6000000 [QRS-004]
```

With Pillow, `convert("RGBA")` is the remedy. An OpenCV frame is a NumPy array in BGR order: use `cv2.cvtColor(frame, cv2.COLOR_BGR2RGBA)`, then pass `frame.tobytes()`, with `frame.shape[1]` as the width and `frame.shape[0]` as the height.

## Read a stream without repeats

A camera shows the same label for many frames. Remember what you have read, by format and by bytes, and act once:

```python
empty = Image.new("RGBA", frame.size, "white")
seen = set()

for picture in (empty, frame, frame):
    report = qr.scan_frame(picture.tobytes(), picture.width, picture.height, budget_ms=0)
    for code in report["detections"]:
        key = (code["symbology"], code["content"]["raw"])
        if key not in seen:
            seen.add(key)
            print("new:", code["content"]["text"])

print(report["score"])
```

```text
new: https://qrc-ai.com/76xMa
new: STOCK-4827
None
```

The third frame prints nothing. The score is `None` because the `frame` profile, the default of `scan_frame()`, reads a code and does not judge it. Clear `seen` when the next object arrives.

To save time, name the formats you expect with `formats=["qr_code"]`, or pass only the part of the image where the label stands, with `frame.crop((left, top, right, bottom))`.

## Choose a profile

| Profile | Use it for | Time budget |
| --- | --- | --- |
| `full` (default of `scan`) | one image, with the complete score | 4000 ms |
| `fast` | an upload, when time matters | 800 ms |
| `frame` (default of `scan_frame`) | one camera frame among many, with no score | 80 ms |

`budget_ms` replaces the time of the profile, and `budget_ms=0` removes the limit, as in the examples of this page. In a live loop, keep the 80 ms of the `frame` profile: a code missed in one frame can be read in the next.

The package does not open a camera: your program supplies the frames. To see how a live scan behaves before you write one, run a camera demo in your browser from the [QR code scanner examples](https://qrcode-ai.com/en-US/qr-code-scanner/examples) or the [barcode scanner examples](https://qrcode-ai.com/en-US/barcode-scanner/examples).

A finished camera scanner is a useful reference while you tune yours. On a phone, the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) and the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) put a tag on each code of the view, up to 16 at once. In a browser, the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) open the camera of the computer.

To film a code whose text you know, make it with the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator). [QR Code AI](https://qrcode-ai.com/en-US) also explains the package in two short guides, [QR codes in Python](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/python) and [barcodes in Python](https://qrcode-ai.com/en-US/barcode-scanner/sdk/python).
