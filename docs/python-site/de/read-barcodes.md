---
english: 743723921518
myst:
  html_meta:
    description: Barcode-Scanner in Python für EAN-13, UPC-A, Code 128, GS1-128 und ITF-14. Führende Nullen bleiben erhalten, dazu GTIN, Charge und Seriennummer.
---

# Barcode-Scanner in Python: Barcodes aus einem Bild lesen

Auch als Barcode-Scanner in Python nutzt du denselben Aufruf, `scan()`. Hier liest er eine Getränkedose mit einem EAN-13, dem Barcode auf Produkten im Handel.

```{image} ../images/photo-drink.webp
:alt: Eine Dose Blutorangenlimonade liegt zwischen Orangenscheiben und Eiswürfeln auf einem roten Tisch. An der Seite ist ein EAN-13-Barcode aufgedruckt
:class: photo
:width: 1200
:height: 800
```

Installiere den Scanner und lade das Bild herunter:

```sh
python -m pip install qrcode-barcode-scanner
curl -fsSL -o drink.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/drink.jpg
```

```python
import qrcode_barcode_scanner as qr

with open("drink.jpg", "rb") as image:
    report = qr.scan(image.read())

code = report["detections"][0]
print(code["symbology"], code["content"]["text"])
```

```text
ean13 2400482700159
```

## Die Produktnummer auslesen

In einem EAN- oder UPC-Barcode steckt eine GTIN, die Nummer, die ein Produkt kennzeichnet. Sie steht in `payload` und hat immer 14 Ziffern:

```python
print(code["payload"]["gtin"])
```

```text
02400482700159
```

Nummern, die wie diese mit 20 bis 29 beginnen, vergibt ein Geschäft für eigene Artikel. In `payload` steht dann `restricted_circulation`. Auch der Barcode auf einem Buch ist ein EAN-13: Seine 13 Ziffern beginnen mit 978 oder 979 und sind die ISBN. Zum Testen reicht dir also ein Buch, dessen ISBN du kennst.

## Führende Nullen behalten

```{image} images/barcode-light.webp
:alt: Eine Müslipackung mit einem UPC-A-Barcode, markiert dort, wo der Scanner ihn gelesen hat, neben den Python-Zeilen, die sein Format, seine 12 Ziffern und seine 14-stellige Produktnummer ausgeben
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/barcode-dark.webp
:alt: Eine Müslipackung mit einem UPC-A-Barcode, markiert dort, wo der Scanner ihn gelesen hat, neben den Python-Zeilen, die sein Format, seine 12 Ziffern und seine 14-stellige Produktnummer ausgeben
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

UPC-A, der Barcode auf Produkten in Nordamerika, hat 12 Ziffern. Die erste ist oft eine Null, wie auf dieser Geschenkkarte.

```{image} ../images/photo-gift-card.webp
:alt: Eine grün-cremefarbene Geschenkkarte für zehn Kaffee mit einem UPC-A-Barcode, neben einer Tasse Kaffee auf einem dunkelblauen Tisch
:class: photo
:width: 1200
:height: 800
:loading: lazy
```

```sh
curl -fsSL -o gift-card.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/samples/gift-card.jpg
```

```python
with open("gift-card.jpg", "rb") as image:
    code = qr.scan(image.read())["detections"][0]

print(code["symbology"], code["content"]["text"], code["payload"]["gtin"])
print(int(code["content"]["text"]))
```

```text
upc_a 012345678905 00012345678905
12345678905
```

Die zweite Zeile zeigt den Fehler: `int()` verliert die Null, und die Nummer passt nicht mehr zu deinem Katalog. Speichere die Ziffern als Text und vergleiche Produkte über `gtin`, das bei jedem Format 14 Ziffern hat. Für weitere Tests gibst du eine Produktnummer in den [Barcode-Generator](https://qrcode-ai.com/de-DE/barcode-generator) ein, als EAN-13 oder für Nordamerika als UPC-A.

## Ein Etikett mit Code 128 lesen

Code 128 steht oft auf Lager- und Versandetiketten und kann auch Buchstaben enthalten. Auf dem Etikett dieses Pakets steht einer neben einem QR-Code.

```{image} images/parcel.webp
:alt: Ein violettes Paket auf einem pflaumenfarbenen Tisch. Auf dem Etikett stehen ein dunkelvioletter QR-Code und ein breiter Code-128-Barcode, ringsum liegen Zwetschgen, Honig und eine Honigwabe
:class: photo
:width: 1280
:height: 854
:loading: lazy
```

```sh
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/de/parcel.jpg
```

```python
with open("parcel.jpg", "rb") as image:
    report = qr.scan(image.read(), formats=["code128", "ean13", "upc_a"])

for code in report["detections"]:
    print(code["symbology"], code["content"]["text"])
```

```text
code128 STOCK-4827
```

`formats` beschränkt den Scan auf die genannten Formate, deshalb fehlt hier der QR-Code des Etiketts. Ohne die Angabe werden alle Formate gelesen.

Die Namen sind dieselben wie im Bericht. Jede andere Schreibweise wird abgelehnt, und die Meldung nennt die möglichen Namen:

```python
try:
    qr.scan(b"", formats=["ean-13"])
except ValueError as error:
    print(str(error).split(";")[0])
```

```text
invalid option `formats`: unknown symbology `ean-13`
```

Richtig ist `ean13`. Die ganze Liste gibt dir `qr.capabilities()["symbologies"]`.

## Charge und Seriennummer eines Kartons lesen

Ein GS1-128 ist ein Code 128 mit mehreren Feldern. Jedes Feld beginnt mit einer Zahl, die sagt, was folgt: `01` für das Produkt, `10` für die Charge, `21` für die Seriennummer. Der Scanner trennt sie für dich.

```{image} ../images/photo-carton.webp
:alt: Ein orangefarbener Karton mit Clementinen auf einem orangefarbenen Tuch. Auf dem Etikett steht ein langer GS1-128-Barcode mit Produkt, Charge und Seriennummer
:class: photo
:width: 1200
:height: 800
:loading: lazy
```

```sh
curl -fsSL -o carton.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/samples/carton.jpg
```

```python
with open("carton.jpg", "rb") as image:
    code = qr.scan(image.read())["detections"][0]

for field in code["payload"]["elements"]:
    print(field["ai"], field["value"])
print(code["payload"]["conformant"])
```

```text
01 09506000134352
10 4827
21 0042
True
```

`conformant` ist `True`, wenn jedes Feld den GS1-Regeln folgt. Bei `False` steht in `issues`, welche Regel verletzt ist.

Auf Medikamenten und kleinen Teilen stehen dieselben Felder oft in einem quadratischen Code, einem Data Matrix. Die Zeilen oben lesen ihn genauso. Ein Karton, der nur seine Produktnummer braucht, trägt einen ITF-14, im Bericht heißt er `itf`. Alle drei Formate erstellt dir der [Barcode-Generator](https://qrcode-ai.com/de-DE/barcode-generator) zum Testen.

## Wenn kein Barcode gefunden wird

- Behalte alle Striche im Bild, mit weißem Rand links und rechts. Ein Barcode, dem ein Strich fehlt, wird oft nicht gelesen.
- Fülle das Foto mit dem Barcode. Feine Striche brauchen Pixel: Geh näher heran, statt zu zoomen.
- Scanne das Originalfoto, nicht die verkleinerte Vorschau.

Oft liegt es an der Größe. Der Barcode der Dose am Anfang dieser Seite ist 376 Pixel breit. Auf ein Drittel verkleinert, wird er nicht mehr gefunden:

```sh
python -m pip install pillow
```

```python
import io

from PIL import Image

with Image.open("drink.jpg") as image:
    small = image.convert("RGB").resize((500, 333))

file = io.BytesIO()
small.save(file, "PNG")
print(qr.scan(file.getvalue(), budget_ms=0)["detections"])

file = io.BytesIO()
small.resize((1500, 1000)).save(file, "PNG")
print(qr.scan(file.getvalue(), budget_ms=0)["detections"][0]["content"]["text"])
```

```text
[]
2400482700159
```

Der feinste Strich der kleinen Kopie ist nur etwa einen Pixel breit. Hier hat es gereicht, sie auf die alte Größe zu bringen, weil die Kopie scharf ist. Auf einem unscharfen Foto sind die Striche verloren: Nimm es noch einmal aus der Nähe auf.

Du findest die Ursache nicht? Öffne die Datei im [Barcode-Scanner online](https://qrcode-ai.com/de-DE/barcode-scanner), oder drucke einen Code 128 mit bekanntem Inhalt aus und scanne ihn stattdessen.

Im Lager geht es mit dem Handy schneller als mit einer Datei: Die [Barcode-App](https://qrcode-ai.com/de-DE/barcode-scanner/app) prüft die Prüfziffer einer EAN oder eines UPC, und die [QR-Code-App](https://qrcode-ai.com/de-DE/qr-code-scanner/app) liest die quadratischen Codes auf demselben Etikett, auch ohne Internet. Einen quadratischen Code zum Testen machst du mit dem [QR-Code-Generator](https://qrcode-ai.com/de-DE/qr-code-generator), gegenlesen kannst du ihn im [QR-Code-Scanner online](https://qrcode-ai.com/de-DE/qr-code-scanner).

[QR Code AI](https://qrcode-ai.com/de-DE) veröffentlicht dieses Paket und hat auch eine [Python-Anleitung zu Barcodes](https://qrcode-ai.com/de-DE/barcode-scanner/sdk/python) und eine [Python-Anleitung zu QR-Codes](https://qrcode-ai.com/de-DE/qr-code-scanner/sdk/python).
