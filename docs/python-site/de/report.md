---
english: 43c05ff3f9a0
myst:
  html_meta:
    description: Alle Felder des Scan-Berichts in Python. Gefundene Codes, genauer Text und Bytes, Bedeutung, Position, Note, Hinweise, Ablauf und Versionen, mit echten Werten.
---

# Der Scan-Bericht in Python: QR-Code und Barcode auslesen

Wenn du in Python einen QR-Code oder Barcode scannst, bekommst du ein einfaches `dict` mit fünf Schlüsseln, bei `scan()` genauso wie bei `scan_frame()`. Diese Seite erklärt den Bericht eines Pakets, auf dessen Etikett ein QR-Code und ein Code-128-Barcode stehen.

```{image} images/parcel.webp
:alt: Ein violettes Paket auf einem pflaumenfarbenen Tisch. Auf dem Etikett stehen ein dunkelvioletter QR-Code und ein breiter Code-128-Barcode, ringsum liegen Zwetschgen, Honig und eine Honigwabe
:class: photo
:width: 1280
:height: 854
```

Installiere den Scanner und lade das Bild herunter:

```sh
python -m pip install qrcode-barcode-scanner
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/de/parcel.jpg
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

| Schlüssel | Was darin steht |
| --- | --- |
| `detections` | ein Eintrag für jeden unterschiedlichen Inhalt, höchstens 16. Leer, wenn kein Code gefunden wurde |
| `score` | die Note des ersten Codes oder `None`, wenn er nicht benotet wurde. Siehe [die Note für die Lesbarkeit](scoring.md) |
| `hints` | was du ändern kannst, um die Note zu verbessern |
| `trace` | die Schritte des Scans, ihre Dauer und ob das Zeitlimit ihn beendet hat |
| `versions` | die Version des Scanners und die des Berichtsformats |

## Ein gefundener Code

```{image} images/report-light.webp
:alt: Ein violettes Paket, sein QR-Code mit 1 und sein Barcode mit 2 nummeriert, daneben die Einträge im Bericht: Format, Text, Typ und Geometrie
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/report-dark.webp
:alt: Ein violettes Paket, sein QR-Code mit 1 und sein Barcode mit 2 nummeriert, daneben die Einträge im Bericht: Format, Text, Typ und Geometrie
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

| Feld | Was darin steht |
| --- | --- |
| `symbology` | das Format des Codes, etwa `qr_code` oder `ean13` |
| `content.text` | der Text des Codes |
| `content.raw` | die Bytes hinter dem Text, als Base64. Nimm sie, wenn `charset` den Wert `unknown` hat |
| `payload` | was der Text bedeutet: sein Typ, `kind`, und Felder wie `url`, `ssid` oder `gtin` |
| `occurrences` | wo jeder gedruckte Code steht, in Pixeln des Originalbildes, und in einem Farbbild sein `red_ratio`: das rote Licht des dunklen Teils im Verhältnis zu dem des hellen Teils, `0.0` für Schwarz auf Weiß; und bei einem QR-Code, was das Bild an dieser Stelle zeigt (`surface`): hell auf dunkel oder nicht, seine zwei Töne und wie viel seiner Ruhezone auf jeder Seite frei ist |
| `meta` | bei einem QR-Code Version, Fehlerkorrektur und Maske |

Die ursprünglichen Bytes bekommst du, indem du `raw` dekodierst:

```python
import base64

print(base64.b64decode(code["content"]["raw"]))
```

```text
b'STOCK-4827'
```

## Was der Text bedeutet

`payload["kind"]` sagt dir, welche Felder du erwarten kannst:

| Typ | Felder |
| --- | --- |
| `url` | `url` |
| `wifi` | `ssid`, `password`, `security`, `hidden` |
| `me_card` | `name`, `tel`, `email`, `url` |
| `v_card`, `v_event` | `raw`, die ganze Karte oder der ganze Termin |
| `email` | `to`, `subject`, `body` |
| `sms` | `number`, `body` |
| `tel` | `number` |
| `geo` | `lat`, `lon` |
| `crypto` | `scheme`, `address`, `amount` |
| `gs1`, `gs1_digital_link` | `gtin`, `elements`, `conformant`, `issues` |
| `text` | keine: Nimm `content["text"]` |

Ein Feld gehört zu einem Typ. Ein Lageretikett nach seiner Produktnummer zu fragen, geht schief, denn dieses Etikett enthält nur einfachen Text:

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

Nimm `.get()` oder sieh zuerst nach dem Typ. Einen Typ, den du nicht kennst, behandelst du wie Text: Eine neue Version kann weitere mitbringen.

Um einen Zweig deines Programms zu testen, [erstelle einen QR-Code](https://qrcode-ai.com/de-DE/qr-code-generator) dieses Typs. Eine vorbereitete SMS ergibt `sms`, eine Telefonnummer `tel`, eine fertige E-Mail `email` und ein Ort auf der Karte `geo`. Das gilt, wenn die Daten selbst im Code stehen. Ein Code, der über einen Kurzlink führt, damit sich sein Ziel nach dem Druck noch ändern lässt, ergibt `url`.

## Den Bericht speichern

Der Bericht besteht nur aus Dictionaries, Listen, Texten und Zahlen. `json` schreibt ihn so, wie er ist:

```python
import json

saved = json.dumps(report)
print(json.loads(saved) == report)
print(json.dumps(code["occurrences"][0]["geometry"]))
```

```text
True
{"kind": "segment", "points": [{"x": 311.0, "y": 644.5}, {"x": 799.5, "y": 644.5}], "reader": "rxing"}
```

Die Punkte sind Pixel des gescannten Bildes. Ein Barcode hat zwei, die Enden der gelesenen Linie. Ein QR-Code oder Data Matrix hat vier, seine Ecken.

## Ist der Scan fertig geworden?

```python
print(report["trace"]["budget_exhausted"])
print(report["versions"])
```

```text
False
{'pipeline': 7, 'scanner': '0.16.0', 'score_contract': 6}
```

Ist `budget_exhausted` gleich `True`, hat die Zeit nicht gereicht. Eine leere Liste heißt dann „nicht fertig“ und nicht „kein Code“.

Neue Versionen fügen Felder hinzu und entfernen nie welche. Übergehe Schlüssel und Formate, die du nicht kennst. Alle Einzelheiten stehen in der [Referenz des Berichts](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/api/report.mdx) und im [JSON-Schema](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/spec/scan-report.schema.json) (beide auf Englisch).

## Denselben Code anders ansehen

Der Bericht ist für dein Programm gemacht. Um jemandem zu zeigen, was in einem Code steht, öffne das Bild im [QR-Code-Scanner online](https://qrcode-ai.com/de-DE/qr-code-scanner) oder im [Barcode-Scanner online](https://qrcode-ai.com/de-DE/barcode-scanner), oder lies das Etikett mit der [QR-Code-App](https://qrcode-ai.com/de-DE/qr-code-scanner/app) oder der [Barcode-App](https://qrcode-ai.com/de-DE/barcode-scanner/app). Ein Text, den du in den [QR-Code-Generator](https://qrcode-ai.com/de-DE/qr-code-generator) oder den [Barcode-Generator](https://qrcode-ai.com/de-DE/barcode-generator) eingibst, muss unverändert in `content["text"]` ankommen. Das ist ein guter erster Test für dein Programm.

[QR Code AI](https://qrcode-ai.com/de-DE) veröffentlicht dieses Paket. Die Anleitungen dort beginnen mit der Installation, [zum Scannen von QR-Codes in Python](https://qrcode-ai.com/de-DE/qr-code-scanner/sdk/python) und [zum Scannen von Barcodes in Python](https://qrcode-ai.com/de-DE/barcode-scanner/sdk/python).
