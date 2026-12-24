---
english: fe4135b542fc
myst:
  html_meta:
    description: QR-Code scannen mit Python, aus einem Bild und ohne Internet. Du bekommst den Text, den Namen und das Passwort eines WLANs und die vier Ecken des Codes in Pixeln.
---

# QR-Code scannen mit Python, aus einem Bild

Um mit Python einen QR-Code zu scannen, übergibst du die Bytes einer PNG-, JPEG-, WebP- oder GIF-Datei an `scan()`. Zum Ausprobieren dient hier die WLAN-Karte eines Cafés.

```{image} ../images/photo-wifi-card.webp
:alt: Eine orangefarbene Karte mit einem QR-Code für das WLAN eines Cafés, in der Sonne neben einer orangefarbenen Blume, einer Tasse Kaffee und einem Croissant
:class: photo
:width: 1200
:height: 800
```

Installiere den Scanner und lade das Foto herunter:

```sh
python -m pip install qrcode-barcode-scanner
curl -fsSL -o wifi-card.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/objects/wifi-card.jpg
```

```python
import qrcode_barcode_scanner as qr

with open("wifi-card.jpg", "rb") as image:
    report = qr.scan(image.read())

code = report["detections"][0]
print(code["content"]["text"])
```

```text
WIFI:T:WPA;S:Cafe Guest;P:flat-white-26;;
```

## Die einzelnen Felder statt nur den Text

In `payload` steht, was der Text bedeutet. Bei einem WLAN-Code sind das der Name des Netzwerks, das Passwort und die Art der Verschlüsselung:

```python
wifi = code["payload"]
print(wifi["kind"], "|", wifi["ssid"], "|", wifi["password"], "|", wifi["security"])
```

```text
wifi | Cafe Guest | flat-white-26 | WPA
```

Für dein eigenes Netzwerk kannst du einen solchen [WLAN-QR-Code erstellen](https://qrcode-ai.com/de-DE/qr-code-generator). Eine Kontaktkarte funktioniert genauso.

```{image} ../images/photo-contact-card.webp
:alt: Ein Namensschild in einer durchsichtigen Hülle an einer grünen Wand, mit dem Namen Nina Fiore und einem dunkelgrünen QR-Code
:class: photo
:width: 1200
:height: 800
:loading: lazy
```

```sh
curl -fsSL -o contact-card.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/samples/contact-card.jpg
```

```python
with open("contact-card.jpg", "rb") as image:
    contact = qr.scan(image.read())["detections"][0]["payload"]

print(contact["kind"], "|", contact["name"], "|", contact["tel"], "|", contact["email"])
```

```text
me_card | Fiore,Nina | +33639980077 | None
```

Ein Feld, das im Code fehlt, ist `None`, hier zum Beispiel `email`. Handys speichern auch ein längeres Kontaktformat, die vCard. Ihr Typ ist `v_card`, und in `payload["raw"]` steht die ganze Karte.

Die übrigen Typen sind `url`, `email`, `sms`, `tel`, `geo`, `me_card`, `v_card`, `v_event`, `crypto`, `gs1` und `gs1_digital_link`. Einfacher Text hat den Typ `text`. Einen Typ, den du nicht kennst, behandelst du wie Text.

## Wo der Code im Bild steht

```{image} images/corners-light.webp
:alt: Ein Konzertplakat, dessen QR-Code umrandet ist. Die vier Ecken sind ab der oberen linken Ecke im Uhrzeigersinn nummeriert, daneben stehen ihre Koordinaten in Pixeln
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/corners-dark.webp
:alt: Ein Konzertplakat, dessen QR-Code umrandet ist. Die vier Ecken sind ab der oberen linken Ecke im Uhrzeigersinn nummeriert, daneben stehen ihre Koordinaten in Pixeln
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

Jeder gedruckte Code ist ein Eintrag in `occurrences`, mit Punkten in Pixeln des Originalbildes. Das nächste Foto zeigt ein Namensschild und eine Schachtel mit demselben QR-Code. Auf der Schachtel steht außerdem ein Code-128-Barcode.

```{image} ../images/photo-badge-and-box.webp
:alt: Ein violettes Namensschild und eine orangefarbene Willkommensbox auf einem fliederfarbenen Tisch. Beide tragen denselben QR-Code, die Box hat zusätzlich einen Code-128-Barcode
:class: photo
:width: 1200
:height: 800
:loading: lazy
```

```sh
curl -fsSL -o badge-and-box.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/samples/badge-and-box.jpg
```

```python
with open("badge-and-box.jpg", "rb") as image:
    report = qr.scan(image.read())

for code in report["detections"]:
    copies = code["occurrences"]
    print(code["symbology"], code["content"]["text"], len(copies), copies[0]["geometry"]["kind"])
```

```text
qr_code https://qrcode-ai.com/qr-code-scanner 2 quad
code128 482700 1 segment
```

Ein QR-Code liefert ein `quad`, seine vier Ecken im Uhrzeigersinn. Ein Barcode liefert ein `segment`, zwei Punkte auf der gelesenen Linie.

## Nur QR-Codes lesen

Nenne die Formate, die du erwartest. Die anderen Leser laufen dann nicht:

```python
with open("badge-and-box.jpg", "rb") as image:
    report = qr.scan(image.read(), formats=["qr_code"])

print([code["symbology"] for code in report["detections"]])
```

```text
['qr_code']
```

:::{warning}
In einem QR-Code kann jeder beliebige Text stehen, auch der Link zu einer gefährlichen Seite. Der Scanner öffnet nie einen Link. Zeige die Adresse einem Menschen oder prüfe sie, bevor dein Programm sie öffnet.
:::

## Wenn kein QR-Code gefunden wird

Ein Bild ohne Code ergibt eine leere Liste, keine Exception. Prüfe das, bevor du den ersten Eintrag nimmst:

```python
def first_text(data):
    codes = qr.scan(data, formats=["qr_code"])["detections"]
    return codes[0]["content"]["text"] if codes else None

with open("wifi-card.jpg", "rb") as image:
    print(first_text(image.read()))
```

```text
WIFI:T:WPA;S:Cafe Guest;P:flat-white-26;;
```

Ist auf dem Bild wirklich ein Code, prüfe drei Dinge. Der leere Rand um den Code muss mit im Bild sein. Der Code muss in der Größe, die du übergibst, scharf sein. Und der Scan muss fertig geworden sein: Steht `report["trace"]["budget_exhausted"]` auf `True`, scanne noch einmal mit `budget_ms=0`. Die Anleitung zeigt jede Ursache auf Fotos, unter [warum sich ein QR-Code oder Barcode nicht scannen lässt](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/fix-a-code/code-not-scanning) (auf Englisch).

## Einen Testcode erstellen

Erstelle mit dem [QR-Code-Generator](https://qrcode-ai.com/de-DE/qr-code-generator) einen Code für eine Adresse, die du kennst, für eine Telefonnummer, eine Datei oder einen Termin. Vergleiche dann den eingegebenen Text mit dem gelesenen. Im [QR-Code-Scanner online](https://qrcode-ai.com/de-DE/qr-code-scanner) liest du dieselbe Datei ein zweites Mal.

Einen gedruckten Code liest du mit dem Handy: Die [App zum QR-Code-Scannen](https://qrcode-ai.com/de-DE/qr-code-scanner/app) zeigt die ganze Adresse, bevor sie etwas öffnet, und die [App zum Barcode-Scannen](https://qrcode-ai.com/de-DE/barcode-scanner/app) liest die Produktnummer daneben. Für diese Nummer gibt es auch den [Barcode-Scanner online](https://qrcode-ai.com/de-DE/barcode-scanner), und zum Testen kannst du [einen Barcode erstellen](https://qrcode-ai.com/de-DE/barcode-generator).

Diese Werkzeuge kommen von [QR Code AI](https://qrcode-ai.com/de-DE). Die [Python-Anleitung für QR-Codes](https://qrcode-ai.com/de-DE/qr-code-scanner/sdk/python) und die [Python-Anleitung für Barcodes](https://qrcode-ai.com/de-DE/barcode-scanner/sdk/python) erklären den ersten Scan noch einmal anders.
