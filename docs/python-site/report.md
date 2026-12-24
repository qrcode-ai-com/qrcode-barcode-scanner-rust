---
myst:
  html_meta:
    description: Every field of the scan report in Python. Detections, exact text and raw bytes, payload, position, score, hints, trace and versions, with real values.
---

# QR code and barcode scan report in Python

`scan()` and `scan_frame()` return a plain `dict` with five keys. This page reads the one of a parcel, whose label holds a QR code and a Code 128 barcode.

```{image} _static/parcel.webp
:alt: A yellow parcel on a yellow desk, its shipping label showing a blue QR code and a wide Code 128 barcode, beside an open box of lemons
:class: photo
:width: 1280
:height: 854
```

Install the scanner and download the picture:

```sh
python -m pip install qrcode-barcode-scanner
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg
```

```python
import qrcode_barcode_scanner as qr

with open("parcel.jpg", "rb") as image:
    report = qr.scan(image.read(), budget_ms=0)

print(sorted(report))
```

```text
['detections', 'hints', 'score', 'trace', 'versions']
```

| Key | What it holds |
| --- | --- |
| `detections` | one entry per distinct content, 16 at most. Empty when no code is found |
| `score` | how well the first code will scan, or `None` when it was not judged. See [Scannability score](scoring.md) |
| `hints` | what to change to raise the score |
| `trace` | the steps of the scan, their time, and whether the time budget stopped it |
| `versions` | the version of the scanner and of its report format |

## One detection

```{image} images/report-light.webp
:alt: A yellow parcel with its QR code numbered 1 and its barcode numbered 2, beside the report entry of each one: format, text, kind and geometry
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/report-dark.webp
:alt: A yellow parcel with its QR code numbered 1 and its barcode numbered 2, beside the report entry of each one: format, text, kind and geometry
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

```python
code = report["detections"][1]
print(code["symbology"])
print(code["content"])
print(code["payload"])
```

```text
code128
{'charset': 'utf8', 'raw': 'U1RPQ0stNDgyNw==', 'symbology_identifier': ']C0', 'text': 'STOCK-4827'}
{'kind': 'text'}
```

| Field | What it holds |
| --- | --- |
| `symbology` | the format of the code, such as `qr_code` or `ean13` |
| `content.text` | the text of the code |
| `content.raw` | the bytes behind the text, in base64. Use them when `charset` is `unknown` |
| `payload` | what the text means: its `kind`, and fields such as `url`, `ssid` or `gtin` |
| `occurrences` | where each printed copy is, in pixels of the original image; in a colour picture its `red_ratio`: the red light of its dark part over that of its light part, `0.0` for black on white; and for a QR code what the picture shows there (`surface`): light on dark or not, its two tones, and how much of its quiet zone is clear on each side |
| `meta` | for a QR code, its version, error correction level and mask |

To get the original bytes, decode `raw`:

```python
import base64

print(base64.b64decode(code["content"]["raw"]))
```

```text
b'STOCK-4827'
```

## What the text means

`payload["kind"]` tells you which fields to expect:

| Kind | Fields |
| --- | --- |
| `url` | `url` |
| `wifi` | `ssid`, `password`, `security`, `hidden` |
| `me_card` | `name`, `tel`, `email`, `url` |
| `v_card`, `v_event` | `raw`, the whole card or calendar entry |
| `email` | `to`, `subject`, `body` |
| `sms` | `number`, `body` |
| `tel` | `number` |
| `geo` | `lat`, `lon` |
| `crypto` | `scheme`, `address`, `amount` |
| `gs1`, `gs1_digital_link` | `gtin`, `elements`, `conformant`, `issues` |
| `text` | none: use `content["text"]` |

A field belongs to one kind. Asking a stock label for its product number fails, because that label is plain text:

```python
try:
    print(code["payload"]["gtin"])
except KeyError as error:
    print("no field", error)

print(code["payload"].get("gtin"))
```

```text
no field 'gtin'
None
```

Use `.get()`, or test the kind first. Treat a kind you do not know as text: a new version can add one.

To try a branch of your program, make a code of that kind. A [text message](https://qrcode-ai.com/en-US/qr-code-generator/sms) gives `sms`, a [phone number](https://qrcode-ai.com/en-US/qr-code-generator/phone) gives `tel`, a [prepared email](https://qrcode-ai.com/en-US/qr-code-generator/email) gives `email` and a [place on a map](https://qrcode-ai.com/en-US/qr-code-generator/location) gives `geo`. This holds when the code contains the data itself. A code that goes through a short link, so that its target can change after printing, gives `url`.

## Save the report

The report is made of plain dictionaries, lists, strings and numbers, so `json` writes it as it is:

```python
import json

saved = json.dumps(report)
print(json.loads(saved) == report)
print(json.dumps(code["occurrences"][0]["geometry"]))
```

```text
True
{"kind": "segment", "points": [{"x": 301.0, "y": 673.5}, {"x": 782.5, "y": 673.5}], "reader": "rxing"}
```

The points are in pixels of the image you scanned. A barcode has two, the ends of the line that was read; a QR code or a Data Matrix has its four corners.

## Did the scan finish?

```python
print(report["trace"]["budget_exhausted"])
print(report["versions"])
```

```text
False
{'pipeline': 6, 'scanner': '0.15.0', 'score_contract': 6}
```

When `budget_exhausted` is `True`, time ran out. An empty list then means "not finished", not "no code".

New versions add fields and never remove one. Ignore the keys and formats you do not know. The [report reference](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/api/report.mdx) and the [JSON Schema](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/spec/scan-report.schema.json) hold every detail.

## See the same code elsewhere

The report is for your program. To show a colleague what a code holds, open the picture in the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner), or read the print with the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app). A value typed in the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) must come back unchanged in `content["text"]`: it is a good first test for your code.

[QR Code AI](https://qrcode-ai.com/en-US) publishes this package. Its guides start from the install, [to read QR codes in Python](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/python) and [to read barcodes in Python](https://qrcode-ai.com/en-US/barcode-scanner/sdk/python).
