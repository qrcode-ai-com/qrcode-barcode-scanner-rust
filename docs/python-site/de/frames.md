---
english: 737bd767a68f
myst:
  html_meta:
    description: Ein Pillow-Bild, ein NumPy-Array oder ein Kamerabild in Python scannen. QR-Codes und Barcodes werden direkt aus RGBA-Pixeln gelesen, ohne temporäre Datei.
---

# Kamerabilder und Pillow-Bilder in Python scannen

Liegt ein Bild schon im Speicher, übergibst du zum Scannen in Python seine Pixel an `scan_frame()`. Die Funktion nimmt RGBA-Bytes, eine Breite und eine Höhe und gibt denselben Bericht zurück wie `scan()`. Das Beispiel öffnet das Beispielbild eines Pakets mit [Pillow](https://pypi.org/project/pillow/).

```{image} images/parcel.webp
:alt: Ein violettes Paket auf einem pflaumenfarbenen Tisch. Auf dem Etikett stehen ein dunkelvioletter QR-Code und ein breiter Code-128-Barcode, ringsum liegen Zwetschgen, Honig und eine Honigwabe
:class: photo
:width: 1280
:height: 854
```

Installiere die beiden Pakete und lade das Bild herunter:

```sh
python -m pip install qrcode-barcode-scanner pillow
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/de/parcel.jpg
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
qr_code https://qrcode-ai.com/de-DE
code128 STOCK-4827
```

```{image} images/frame-light.webp
:alt: Eine Bordkarte im Sucher einer Kamera, ihr Aztec-Code umrandet, neben dem Aufruf mit Pixeln, Breite und Höhe und dem gelesenen Text
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/frame-dark.webp
:alt: Eine Bordkarte im Sucher einer Kamera, ihr Aztec-Code umrandet, neben dem Aufruf mit Pixeln, Breite und Höhe und dem gelesenen Text
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

## Vier Bytes pro Pixel übergeben

Es müssen genau `width * height * 4` Bytes sein: Rot, Grün, Blau und Alpha. Ein Bild mit drei Bytes pro Pixel wird abgelehnt, und die Meldung nennt beide Längen:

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

Mit Pillow löst `convert("RGBA")` das Problem. Ein OpenCV-Bild ist ein NumPy-Array in der Reihenfolge BGR: Wandle es mit `cv2.cvtColor(frame, cv2.COLOR_BGR2RGBA)` um und übergib dann `frame.tobytes()`, mit `frame.shape[1]` als Breite und `frame.shape[0]` als Höhe.

## Einen Videostrom ohne Wiederholungen lesen

Eine Kamera zeigt dasselbe Etikett auf vielen Bildern. Merke dir Format und Bytes der Codes, die du schon gelesen hast, und reagiere nur einmal:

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
new: https://qrcode-ai.com/de-DE
new: STOCK-4827
None
```

Das dritte Bild gibt nichts aus. Die Note ist `None`, weil das Profil `frame`, der Standard von `scan_frame()`, einen Code liest, ohne ihn zu benoten. Leere `seen`, sobald der nächste Artikel kommt.

Zeit sparst du, wenn du die erwarteten Formate mit `formats=["qr_code"]` nennst oder nur den Teil des Bildes mit dem Etikett übergibst: `frame.crop((left, top, right, bottom))`.

## Ein Profil wählen

| Profil | Wofür | Zeitlimit |
| --- | --- | --- |
| `full` (Standard für `scan`) | ein Bild, mit vollständiger Note | 4000 ms |
| `fast` | eine hochgeladene Datei, wenn es schnell gehen muss | 800 ms |
| `frame` (Standard für `scan_frame`) | ein Kamerabild von vielen, ohne Note | 80 ms |

`budget_ms` ersetzt das Zeitlimit des Profils, und `budget_ms=0` hebt es auf, wie in den Beispielen auf dieser Seite. In einer Schleife mit Livebild bleibst du bei den 80 ms des Profils `frame`: Was auf einem Bild fehlt, wird vielleicht auf dem nächsten gelesen.

Das Paket öffnet keine Kamera, die Bilder liefert dein Programm. Wie sich ein Livescan verhält, siehst du vorab im [QR-Code-Scanner online](https://qrcode-ai.com/de-DE/qr-code-scanner) oder im [Barcode-Scanner online](https://qrcode-ai.com/de-DE/barcode-scanner): Beide öffnen die Kamera deines Computers.

Ein fertiger Kamerascanner hilft dir, deinen eigenen einzustellen. Auf dem Handy setzen die [App für QR-Codes](https://qrcode-ai.com/de-DE/qr-code-scanner/app) und die [App für Barcodes](https://qrcode-ai.com/de-DE/barcode-scanner/app) auf jeden sichtbaren Code eine Markierung, auf bis zu 16 gleichzeitig.

Zum Filmen eines Codes, dessen Text du kennst, kannst du [einen QR-Code erstellen](https://qrcode-ai.com/de-DE/qr-code-generator) oder [einen Barcode erstellen](https://qrcode-ai.com/de-DE/barcode-generator). [QR Code AI](https://qrcode-ai.com/de-DE) erklärt das Paket auch in zwei kurzen Anleitungen, [QR-Codes in Python](https://qrcode-ai.com/de-DE/qr-code-scanner/sdk/python) und [Barcodes in Python](https://qrcode-ai.com/de-DE/barcode-scanner/sdk/python).
