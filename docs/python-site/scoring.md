---
myst:
  html_meta:
    description: Check how well a QR code will scan, in Python. A score from 0 to 100 for blur, contrast, tilt, rotation, size and light, with a real before and after.
---

# Check how well a QR code scans in Python

A QR code can be read on your screen and still fail on a poster. The score, from 0 to 100, says how much margin a code has. The scanner makes the image worse in six ways and counts how long the code can still be read.

Here is one QR code twice: a clean one, and a copy with faded ink.

```sh
python -m pip install qrcode-barcode-scanner
curl -fsSL -o clean.png \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/v0.14.1/fixtures/clean/gen_v5_q.png
curl -fsSL -o faded.png \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/v0.14.1/fixtures/degraded/gen_v5_q_lowcontrast.png
```

```python
import qrcode_barcode_scanner as qr

for name in ("clean.png", "faded.png"):
    with open(name, "rb") as image:
        report = qr.scan(image.read(), budget_ms=0)
    text = report["detections"][0]["content"]["text"]
    print(name, text, report["score"]["value"], report["score"]["grade"])
```

```text
clean.png https://qrcode-ai.com/c/v5q 100 excellent
faded.png https://qrcode-ai.com/c/v5q 68 acceptable
```

```{image} images/score-light.webp
:alt: Two copies of one QR code. The clean one scores 100, with six full bars. The faded one scores 68 and loses margin in perspective, rotation and lighting
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/score-dark.webp
:alt: Two copies of one QR code. The clean one scores 100, with six full bars. The faded one scores 68 and loses margin in perspective, rotation and lighting
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

Both can be read today. The faded one has less margin, and `axes` shows where it is lost:

```python
for axis in report["score"]["axes"]:
    print(axis["axis"], axis["passed"], "of", axis["total"])
```

```text
resolution 5 of 5
blur 5 of 5
contrast 5 of 5
perspective 1 of 5
rotation 0 of 5
lighting 3 of 5
```

## What the numbers mean

| Score | Grade |
| --- | --- |
| 80 to 100 | `excellent` |
| 70 to 79 | `good` |
| 60 to 69 | `acceptable` |
| 40 to 59 | `fair` |
| 0 to 39 | `poor` |

- The score judges the first detection only. When an image holds a QR code, that is the QR code.
- `budget_ms=0` gives the scan all the time it needs, so the same image gives the same score.
- `None` means the code was not judged. It is not a zero. No code was found, the `frame` profile was used, or time ran out.
- The score is a software estimate. It does not replace a hardware verifier or a certificate for ISO/IEC 15415.

## Improve a weak code

`hints` lists what would help:

```python
print([hint["hint"] for hint in report["hints"]])
```

```text
['raise_error_correction']
```

Here the hint asks for a higher error correction level. Darker ink and a larger print also add margin. After a change, scan the new image again and compare the two scores. The score matters most for a code that is not plain black squares. A logo hides part of the code, and a picture behind it lowers the contrast: score each version of a [custom QR code with a logo](https://qrcode-ai.com/en-US/custom-qr-code), or of an [artistic QR code](https://qrcode-ai.com/en-US/qr-code-art), before you print it. You can redraw a plain code in the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) and test a printed copy with the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app).

## Confirm on paper

A score is measured on a picture. Before a large print run, print one copy and read it with a phone, from the distance your readers will stand at: the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) for a QR code, the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) for the barcode of the same label. The online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) read the exported file without Python.

If the score stays low, start from a clean code: the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) of [QR Code AI](https://qrcode-ai.com/en-US) keep the empty margin for you. The guides for [QR codes in Python](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/python) and [barcodes in Python](https://qrcode-ai.com/en-US/barcode-scanner/sdk/python) return to the first scan.
