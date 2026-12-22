---
myst:
  html_meta:
    description: Every field of the scan report in Python. Detections, exact text and raw bytes, payload, position, score, hints, trace and versions, with real values.
---

# QR code and barcode scan report in Python

`scan()` and `scan_frame()` return a plain `dict` with five keys:

```sh
python -m pip install qrcode-barcode-scanner
curl -fsSL -o label.png \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/v0.14.1/fixtures/symbology/mixed-code128-qr.png
```

```python
import qrcode_barcode_scanner as qr

with open("label.png", "rb") as image:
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
| `occurrences` | where each printed copy is, in pixels of the original image |
| `meta` | for a QR code, its version, error correction level and mask |

To get the original bytes, decode `raw`:

```python
import base64

print(base64.b64decode(code["content"]["raw"]))
```

```text
b'STOCK-4827'
```

## Did the scan finish?

```python
print(report["trace"]["budget_exhausted"])
print(report["versions"])
```

```text
False
{'pipeline': 5, 'scanner': '0.14.1', 'score_contract': 6}
```

When `budget_exhausted` is `True`, time ran out. An empty list then means "not finished", not "no code".

New versions add fields and never remove one. Ignore the keys and formats you do not know. The [report reference](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/api/report.mdx) and the [JSON Schema](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/spec/scan-report.schema.json) hold every detail.
