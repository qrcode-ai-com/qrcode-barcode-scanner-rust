---
english: 3044cfa6febf
myst:
  html_meta:
    description: Grenzen und Fehler des QR-Code- und Barcode-Scanners für Python. Zeitlimit, Bildgröße, abgelehnte Eingaben, unbekannte Dateien und was sich nicht lesen lässt.
---

# Grenzen und Fehler des QR-Code-Scanners für Python

## Kein Code ist kein Fehler

Bei einem leeren Bild gibt dieser QR-Code-Scanner für Python eine leere Liste zurück und löst keine Exception aus. Das Beispiel zeichnet ein leeres Bild mit [Pillow](https://pypi.org/project/pillow/):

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

## Ungültige Eingaben lösen ValueError aus

Die Meldung endet mit einem festen Code, den du abfragen kannst:

```python
try:
    qr.scan(b"not an image")
except ValueError as error:
    print(str(error)[-9:])
```

```text
[QRS-001]
```

| Code | Wann |
| --- | --- |
| `QRS-001` | die Bytes sind kein lesbares Bild |
| `QRS-002` | das Bild ist breiter oder höher als `max_dimension` |
| `QRS-003` | das Bild hat mehr Pixel als `max_pixels` |
| `QRS-006` | eine Option hat einen Wert, den der Scanner nicht kennt |

## Obergrenzen für fremde Dateien setzen

Ohne Angabe darf ein Bild bis zu 10.000 Pixel breit und hoch sein und insgesamt 64 Millionen Pixel haben. Senke beide Werte, wenn dir Fremde Dateien schicken. Die Größe wird geprüft, bevor die Pixel gelesen werden.

```{image} images/parcel.webp
:alt: Ein violettes Paket auf einem pflaumenfarbenen Tisch. Auf dem Etikett stehen ein dunkelvioletter QR-Code und ein breiter Code-128-Barcode, ringsum liegen Zwetschgen, Honig und eine Honigwabe
:class: photo
:width: 1280
:height: 854
:loading: lazy
```

Die lange Seite dieses Bildes hat 1.500 Pixel, mehr als die Grenze im nächsten Beispiel:

```sh
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/de/parcel.jpg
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

## Das Zeitlimit

Ein Scan mit `full` endet nach 4000 ms, mit `fast` nach 800 ms und mit `frame` nach 80 ms. Mit `budget_ms` wählst du eine andere Dauer, mit `0` gar keine. Die Zeit läuft, sobald die Datei dekodiert ist. Ist sie um, steht `report["trace"]["budget_exhausted"]` auf `True`, und der Bericht enthält alles, was bis dahin gefunden wurde.

## Weißen Rand um einen Barcode lassen

```{image} images/margin-light.webp
:alt: Der EAN-13-Barcode einer Dose, zweimal. Ohne den ersten und den letzten Strich wird nichts gefunden. Mit weißem Rand auf allen Seiten liefert der Scanner 2400482700159
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/margin-dark.webp
:alt: Der EAN-13-Barcode einer Dose, zweimal. Ohne den ersten und den letzten Strich wird nichts gefunden. Mit weißem Rand auf allen Seiten liefert der Scanner 2400482700159
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

Ein EAN-13- oder UPC-A-Barcode wird auch in einem Bild gelesen, das direkt an seinen Strichen abgeschnitten ist: Den fehlenden weißen Rand ergänzt der Scanner selbst. Einen Rand braucht es weiterhin, wenn

- ein EAN-8 oder ein UPC-E auf beiden Seiten abgeschnitten ist;
- das Bild auch einen Code einer anderen Art enthält, zum Beispiel einen QR-Code;
- der Schnitt in die Striche geht.

Lass links und rechts etwa 4-mal so viel Platz, wie der feinste Strich breit ist, bei UPC-E 7-mal. Sind deine Bilder zu knapp zugeschnitten, füge den Rand selbst hinzu. Hier wird das Beispielbild einer Dose direkt an den Strichen abgeschnitten, dann ohne den ersten und den letzten Strich, dann noch einmal so, aber mit Rand:

```sh
curl -fsSL -o drink.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/drink.jpg
```

```python
from PIL import ImageOps

with Image.open("drink.jpg") as image:
    can = image.convert("RGB")

whole = can.crop((816, 480, 1204, 612))  # am ersten und am letzten Strich abgeschnitten
short = can.crop((820, 480, 1200, 612))  # ohne den ersten und den letzten Strich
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

Auf kleinen Packungen geht der Rand schnell verloren, und genau dort stehen die beiden kurzen Formate EAN-8 und UPC-E. Zum Testen exportierst du einen aus dem [Barcode-Generator](https://qrcode-ai.com/de-DE/barcode-generator) und scannst dann den fertigen Entwurf, nicht nur die Datei mit dem Barcode.

## Was du erwarten kannst

- Ein Bericht enthält höchstens 16 verschiedene Codes und von jedem höchstens 16 Exemplare.
- Ein abgeschnittener, verdeckter oder sehr unscharfer Code wird vielleicht nicht gelesen, auch wenn ein Handy es nach mehreren Bildern schafft.
- Der Text stammt von einem Fremden. Öffne damit ungeprüft keinen Link, führe keinen Befehl aus und baue keine Abfrage.
- In einem EAN- oder UPC-Barcode stehen weder Datum noch Preis noch Produktname. Er enthält eine Nummer, die du nachschlägst.

Ein Fehler oder ein Code, der lesbar sein müsste? [Öffne ein Issue](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) und häng das Bild an, wenn du es zeigen darfst. Bei einem Sicherheitsproblem folge den [Sicherheitsrichtlinien](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/SECURITY.md) (auf Englisch).

## Wenn dein Programm nichts findet

Gib dasselbe Bild einem anderen Leser, bevor du deinen Code änderst. Der [QR-Code-Scanner online](https://qrcode-ai.com/de-DE/qr-code-scanner) und der [Barcode-Scanner online](https://qrcode-ai.com/de-DE/barcode-scanner) nehmen die Datei, wie sie ist. Die [QR-Code-Scanner-App](https://qrcode-ai.com/de-DE/qr-code-scanner/app) und die [Barcode-Scanner-App](https://qrcode-ai.com/de-DE/barcode-scanner/app) lesen direkt vom Etikett, auch ohne Internet. Liest ihn keiner, liegt es am Bild oder am Druck: Erstelle den Code neu, mit dem [QR-Code-Generator](https://qrcode-ai.com/de-DE/qr-code-generator) oder dem [Barcode-Generator](https://qrcode-ai.com/de-DE/barcode-generator).

[QR Code AI](https://qrcode-ai.com/de-DE) hat neben dieser Dokumentation zwei Python-Anleitungen, [für QR-Codes](https://qrcode-ai.com/de-DE/qr-code-scanner/sdk/python) und [für Barcodes](https://qrcode-ai.com/de-DE/barcode-scanner/sdk/python).
