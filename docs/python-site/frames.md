---
myst:
  html_meta:
    description: Scan a Pillow image, a NumPy array or a camera frame for QR codes and barcodes in Python, from raw RGBA pixels and without a temporary file.
---

# Scan a Pillow image or camera frame in Python

When the image is already in memory, pass its pixels to `scan_frame()`. It takes RGBA bytes, a width and a height, and returns the same report as `scan()`. This example opens the image with [Pillow](https://pypi.org/project/pillow/):

```sh
python -m pip install qrcode-barcode-scanner pillow
curl -fsSL -o label.png \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/v0.14.1/fixtures/symbology/mixed-code128-qr.png
```

```python
import qrcode_barcode_scanner as qr
from PIL import Image

frame = Image.open("label.png").convert("RGBA")
report = qr.scan_frame(frame.tobytes(), frame.width, frame.height, profile="fast", budget_ms=0)

for code in report["detections"]:
    print(code["symbology"], code["content"]["text"])
```

```text
qr_code https://qrc-ai.com/76xMa
code128 STOCK-4827
```

The bytes must be exactly `width * height * 4` long. An OpenCV frame is BGR: convert it to RGBA first, with `cv2.cvtColor(frame, cv2.COLOR_BGR2RGBA)`, then pass `frame.tobytes()`.

## Choose a profile

| Profile | Use it for | Time budget |
| --- | --- | --- |
| `full` (default of `scan`) | one image, with the complete score | 4000 ms |
| `fast` | an upload, when time matters | 800 ms |
| `frame` (default of `scan_frame`) | one camera frame among many, with no score | 80 ms |

`budget_ms` replaces the time of the profile, and `budget_ms=0` removes the limit. The package does not open a camera: your program supplies the frames.
