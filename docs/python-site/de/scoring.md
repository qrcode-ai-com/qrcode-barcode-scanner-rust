---
english: e3160594f6a0
myst:
  html_meta:
    description: Lesbarkeit eines QR-Codes prüfen mit Python. Eine Note von 0 bis 100 für Unschärfe, Kontrast, Perspektive, Drehung, Größe und Licht, mit Vorher und Nachher.
---

# QR-Code prüfen mit Python: Wie gut lässt er sich scannen?

Einen QR-Code kannst du vor dem Druck mit Python prüfen. Auf dem Bildschirm lässt er sich vielleicht scannen, auf dem Plakat dann nicht mehr. Eine Note von 0 bis 100 sagt dir, wie viel Reserve er hat. Der Scanner verschlechtert das Bild auf sechs Arten und misst, wie weit der Code lesbar bleibt.

Hier ist dasselbe Plakat zweimal: ein frischer Druck und ein Exemplar, das in der Sonne verblasst ist.

```sh
python -m pip install qrcode-barcode-scanner
curl -fsSL -o poster-clear.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/samples/poster-clear.jpg
curl -fsSL -o poster-faded.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/samples/poster-faded.jpg
```

```python
import qrcode_barcode_scanner as qr

for name in ("poster-clear.jpg", "poster-faded.jpg"):
    with open(name, "rb") as image:
        report = qr.scan(image.read(), budget_ms=0)
    text = report["detections"][0]["content"]["text"]
    print(name, text, report["score"]["value"], report["score"]["grade"])
```

```text
poster-clear.jpg https://qrcode-ai.com 92 excellent
poster-faded.jpg https://qrcode-ai.com 55 fair
```

```{image} images/score-light.webp
:alt: Dasselbe Plakat zweimal an einer violetten Wand. Der frische Druck bekommt 92, vier von sechs Balken sind voll. Der verblasste bekommt 55: Sein Balken für den Kontrast ist leer, und nur der für die Drehung ist voll
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/score-dark.webp
:alt: Dasselbe Plakat zweimal an einer violetten Wand. Der frische Druck bekommt 92, vier von sechs Balken sind voll. Der verblasste bekommt 55: Sein Balken für den Kontrast ist leer, und nur der für die Drehung ist voll
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

Heute lassen sich beide lesen. Das verblasste hat weniger Reserve, und `axes` zeigt, wo sie fehlt:

```python
for axis in report["score"]["axes"]:
    print(axis["axis"], axis["passed"], "of", axis["total"])
```

```text
resolution 3 of 5
blur 3 of 5
contrast 0 of 5
perspective 3 of 5
rotation 5 of 5
lighting 3 of 5
```

Der Reihe nach: Größe, Unschärfe, Kontrast, Perspektive, Drehung und Licht.

## Was die Zahlen sagen

| Note | Bewertung |
| --- | --- |
| 80 bis 100 | `excellent` (sehr gut) |
| 70 bis 79 | `good` (gut) |
| 60 bis 69 | `acceptable` (ausreichend) |
| 40 bis 59 | `fair` (mäßig) |
| 0 bis 39 | `poor` (schwach) |

- Benotet wird nur der erste gefundene Code. Ist ein QR-Code im Bild, dann ist es dieser.
- `budget_ms=0` gibt dem Scan so viel Zeit, wie er braucht. So bekommt dasselbe Bild immer dieselbe Note.
- `None` heißt, dass der Code nicht benotet wurde. Es ist keine Null. Entweder wurde kein Code gefunden, das Profil `frame` war aktiv, oder die Zeit hat nicht gereicht.
- Die Note ist eine Schätzung per Software. Sie ersetzt weder ein Prüfgerät noch ein Zertifikat nach ISO/IEC 15415.

## Einen schwachen Code verbessern

In `hints` steht, was helfen würde:

```python
print([hint["hint"] for hint in report["hints"]])
```

```text
['increase_contrast']
```

Dieser Hinweis verlangt dunklere Farbe oder helleres Papier. Auch ein größerer Druck bringt Reserve. Ein schwacher Code kann ohne Hinweis bleiben: Der Scanner hat dann im Bild keine Ursache gefunden, und oft ist der Code klein in einem großen Bild. Scanne nach einer Änderung das neue Bild und vergleiche beide Noten. Am meisten hilft die Note bei einem Code, der nicht nur aus schwarzen Quadraten besteht. Ein Logo verdeckt einen Teil des Codes, und ein Bild dahinter senkt den Kontrast: Benote deshalb jeden Entwurf vor dem Druck. Neu machen kannst du den Code mit dem [QR-Code-Generator](https://qrcode-ai.com/de-DE/qr-code-generator), einen Ausdruck testest du mit der [QR-Code-Scanner-App](https://qrcode-ai.com/de-DE/qr-code-scanner/app).

## Auf Papier bestätigen

Eine Note wird an einem Bild gemessen. Drucke vor einer großen Auflage ein Exemplar und lies es mit dem Handy aus der Entfernung, in der deine Leser stehen: mit der [QR-Code-App](https://qrcode-ai.com/de-DE/qr-code-scanner/app) den QR-Code, mit der [Barcode-App](https://qrcode-ai.com/de-DE/barcode-scanner/app) den Barcode auf demselben Etikett. Die exportierte Datei lesen der [QR-Code-Scanner online](https://qrcode-ai.com/de-DE/qr-code-scanner) und der [Barcode-Scanner online](https://qrcode-ai.com/de-DE/barcode-scanner) auch ohne Python.

Bleibt die Note niedrig, fang mit einem sauberen Code neu an: Der [QR-Code-Generator](https://qrcode-ai.com/de-DE/qr-code-generator) und der [Barcode-Generator](https://qrcode-ai.com/de-DE/barcode-generator) von [QR Code AI](https://qrcode-ai.com/de-DE) lassen den leeren Rand von selbst. Die Anleitungen zu [QR-Codes in Python](https://qrcode-ai.com/de-DE/qr-code-scanner/sdk/python) und [Barcodes in Python](https://qrcode-ai.com/de-DE/barcode-scanner/sdk/python) führen zurück zum ersten Scan.
