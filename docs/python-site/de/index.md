---
english: f00e6dcafb11
myst:
  html_meta:
    description: QR-Code-Scanner und Barcode-Scanner für Python. Installiere ein Wheel, rufe scan() mit einem Bild auf und lies Text, Format und Position jedes Codes.
---

# QR-Code-Scanner und Barcode-Scanner für Python

Diesen QR-Code-Scanner rufst du aus deinem Python-Programm auf: Ein einziger Aufruf liest die QR-Codes und Barcodes in einem Bild. Du bekommst den genauen Text, das Format und die Position jedes Codes: QR-Code, Data Matrix, PDF417, EAN-13, UPC-A, Code 128 und weitere. Der Decoder steckt im Wheel. Du musst keine Systembibliothek installieren, und kein Bild verlässt deinen Rechner.

```sh
python -m pip install qrcode-barcode-scanner
```

## Dein erster Scan

Lade das Beispielbild eines Pakets herunter. Auf dem Etikett stehen ein QR-Code und ein Code-128-Barcode:

```sh
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/de/parcel.jpg
```

```{image} images/parcel.webp
:alt: Ein violettes Paket auf einem pflaumenfarbenen Tisch. Auf dem Etikett stehen ein dunkelvioletter QR-Code und ein breiter Code-128-Barcode, ringsum liegen Zwetschgen, Honig und eine Honigwabe
:class: photo
:width: 1280
:height: 854
:loading: lazy
```

Dann scannst du es:

```python
import qrcode_barcode_scanner as qr

with open("parcel.jpg", "rb") as image:
    report = qr.scan(image.read())

for code in report["detections"]:
    print(code["symbology"], code["content"]["text"])
```

Beide Texte werden ausgegeben:

```text
qr_code https://qrcode-ai.com/de-DE
code128 STOCK-4827
```

```{image} images/scan-light.webp
:alt: Fünf Codes auf einem mintgrünen Markttisch, ein QR-Code, ein Data Matrix, ein Aztec-Code, ein EAN-13 und ein Code 128, jeder dort markiert, wo der Scanner ihn gemessen hat, neben dem Python-Aufruf und den fünf gelesenen Texten
:class: scan only-light-scan
:width: 1920
:height: 840
:loading: lazy
```

```{image} images/scan-dark.webp
:alt: Fünf Codes auf einem mintgrünen Markttisch, ein QR-Code, ein Data Matrix, ein Aztec-Code, ein EAN-13 und ein Code 128, jeder dort markiert, wo der Scanner ihn gemessen hat, neben dem Python-Aufruf und den fünf gelesenen Texten
:class: scan only-dark-scan
:width: 1920
:height: 840
:loading: lazy
```

Derselbe Aufruf liest die Codes eines Bildes, hier fünf Formate zwischen Spargel, Kirschen und Dill. Es ist eines von fünf [Testbildern auf Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/docs/assets/scenes/de), die du herunterladen und scannen kannst.

Ohne Installation probierst du es im [deutschen Notebook auf Google Colab](https://colab.research.google.com/github/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/examples/notebooks/scan-images.de.ipynb) oder [auf Binder](https://mybinder.org/v2/gh/qrcode-ai-com/qrcode-barcode-scanner-rust/demos-v0.15.0?urlpath=doc/tree/examples/notebooks/scan-images.de.ipynb): Es liest diese Bilder und danach dein eigenes.

Ein Bild ohne Code ist kein Fehler: `report["detections"]` ist dann eine leere Liste. Siehst du im Bild trotzdem einen Code, lies [warum sich ein QR-Code oder Barcode nicht scannen lässt](https://qrcode-ai-com.github.io/de/qr-code-funktioniert-nicht/).

## Das Video, in 37 Sekunden

Dieses Video liest ein Bild in Python und danach einen ganzen Ordner in einem Notebook: zehn Bilder, elf Codes, eine Tabelle. Es hat Musik und keine Stimme. Der Text im Bild ist auf Englisch, mit deutschen Untertiteln.

```{raw} html
<iframe class="film" src="https://www.youtube-nocookie.com/embed/-jW8lIWXmTo?hl=de&amp;cc_lang_pref=de&amp;cc_load_policy=1" title="QR-Codes und Barcodes in Python aus einem Bild auslesen (ein einziges pip install)" width="1280" height="720" allow="autoplay; encrypted-media; fullscreen; picture-in-picture" allowfullscreen loading="lazy" referrerpolicy="strict-origin-when-cross-origin"></iframe>
```

Der Player stammt von YouTube. Du kannst [das Video auch auf YouTube ansehen](https://www.youtube.com/watch?v=-jW8lIWXmTo).

## Wie es weitergeht

- [Installieren](install.md): Python-Versionen, Systeme und eine feste Version
- [QR-Code scannen](read-qr-codes.md): Links, WLAN-Codes und Positionen
- [Barcode scannen](read-barcodes.md): EAN, UPC und Code 128, ohne führende Nullen zu verlieren
- [Pillow-Bilder und Kamerabilder scannen](frames.md): Pixel statt einer Datei
- [Die Felder des Berichts](report.md): was hinter jedem Schlüssel steht
- [Die Note für die Lesbarkeit](scoring.md): wie gut sich ein Code nach dem Druck lesen lässt
- [Grenzen und Fehler](limits.md): Zeit, Größe und abgelehnte Eingaben

## Ausprobieren, ohne Code zu schreiben

Du bist nicht sicher, ob ein Foto lesbar ist? Öffne es im [QR-Code-Scanner online](https://qrcode-ai.com/de-DE/qr-code-scanner) oder im [Barcode-Scanner online](https://qrcode-ai.com/de-DE/barcode-scanner). Beide lesen das Bild in deinem Browser. Unterwegs scannst du mit der [QR-Code-Scanner-App](https://qrcode-ai.com/de-DE/qr-code-scanner/app) oder der [Barcode-Scanner-App](https://qrcode-ai.com/de-DE/barcode-scanner/app), für iPhone und Android.

Testbilder, deren Inhalt du kennst, machst du dir selbst: [Erstelle einen QR-Code](https://qrcode-ai.com/de-DE/qr-code-generator) für eine Webadresse, ein WLAN, einen Kontakt oder eine Datei. Für eine Artikelnummer, eine EAN oder einen UPC nimmst du den [Barcode-Generator](https://qrcode-ai.com/de-DE/barcode-generator).

[QR Code AI](https://qrcode-ai.com/de-DE) hat außerdem eine kurze Anleitung zum [Python-SDK für QR-Codes](https://qrcode-ai.com/de-DE/qr-code-scanner/sdk/python) und eine zum [Python-SDK für Barcodes](https://qrcode-ai.com/de-DE/barcode-scanner/sdk/python). Für andere Sprachen und Werkzeuge gibt es Anleitungen, mit denen du in deiner Software [QR-Codes liest](https://qrcode-ai.com/de-DE/qr-code-scanner/integrations) und [Barcodes liest](https://qrcode-ai.com/de-DE/barcode-scanner/integrations).

<!-- qrcode-ai-readme-actions:v2 -->

### Eine KI fragen

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=Wie%20lese%20ich%20mit%20Python%20einen%20QR-Code%20und%20einen%20Barcode%20aus%20einem%20Bild%3F%20Es%20geht%20um%20das%20Python-Paket%20von%20QR%20Code%20%26%20Barcode%20Scanner%2C%20Open%20Source%20und%20ver%C3%B6ffentlicht%20von%20QR%20Code%20AI.%20Angaben%20aus%20der%20Dokumentation%2C%20bitte%20in%20den%20Quellen%20pr%C3%BCfen%3A%20Ein%20Aufruf%20liest%20die%20QR-Codes%20und%20Barcodes%20eines%20Bildes%20und%20gibt%20ein%20dict%20mit%20Text%2C%20Format%20und%20Position%20jedes%20Codes%20zur%C3%BCck.%20Lies%20zuerst%20die%20%C3%B6ffentlichen%20Seiten%20unten%20und%20nenne%20sie%20als%20Quelle.%20Wenn%20eine%20Seite%20nicht%20erreichbar%20ist%20oder%20sich%20etwas%20nicht%20pr%C3%BCfen%20l%C3%A4sst%2C%20sag%20das.%20Zeig%20mir%20das%20k%C3%BCrzeste%20funktionierende%20Beispiel%20und%20die%20Ausgabe%2C%20die%20ich%20sehen%20muss%2C%20danach%20die%20Grenzen%20und%20die%20Lizenz.%20Erfinde%20keine%20Installationsbefehle%2C%20keine%20Messwerte%20und%20keine%20Vergleiche.%20Antworte%20auf%20Deutsch.%20%C3%96ffentliche%20Quellen%3A%20https%3A%2F%2Fqrcode-barcode-scanner.readthedocs.io%2Fde%2Flatest%2F%20https%3A%2F%2Fpypi.org%2Fproject%2Fqrcode-barcode-scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Ftree%2Fmain%2Fcrates%2Fqrcode-ai-scanner-py%20https%3A%2F%2Fqrcode-ai.com%2Fde-DE%2Fqr-code-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fde-DE%2Fbarcode-scanner%2Fsdk%2Fpython)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=Wie%20lese%20ich%20mit%20Python%20einen%20QR-Code%20und%20einen%20Barcode%20aus%20einem%20Bild%3F%20Es%20geht%20um%20das%20Python-Paket%20von%20QR%20Code%20%26%20Barcode%20Scanner%2C%20Open%20Source%20und%20ver%C3%B6ffentlicht%20von%20QR%20Code%20AI.%20Angaben%20aus%20der%20Dokumentation%2C%20bitte%20in%20den%20Quellen%20pr%C3%BCfen%3A%20Ein%20Aufruf%20liest%20die%20QR-Codes%20und%20Barcodes%20eines%20Bildes%20und%20gibt%20ein%20dict%20mit%20Text%2C%20Format%20und%20Position%20jedes%20Codes%20zur%C3%BCck.%20Lies%20zuerst%20die%20%C3%B6ffentlichen%20Seiten%20unten%20und%20nenne%20sie%20als%20Quelle.%20Wenn%20eine%20Seite%20nicht%20erreichbar%20ist%20oder%20sich%20etwas%20nicht%20pr%C3%BCfen%20l%C3%A4sst%2C%20sag%20das.%20Zeig%20mir%20das%20k%C3%BCrzeste%20funktionierende%20Beispiel%20und%20die%20Ausgabe%2C%20die%20ich%20sehen%20muss%2C%20danach%20die%20Grenzen%20und%20die%20Lizenz.%20Erfinde%20keine%20Installationsbefehle%2C%20keine%20Messwerte%20und%20keine%20Vergleiche.%20Antworte%20auf%20Deutsch.%20%C3%96ffentliche%20Quellen%3A%20https%3A%2F%2Fqrcode-barcode-scanner.readthedocs.io%2Fde%2Flatest%2F%20https%3A%2F%2Fpypi.org%2Fproject%2Fqrcode-barcode-scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Ftree%2Fmain%2Fcrates%2Fqrcode-ai-scanner-py%20https%3A%2F%2Fqrcode-ai.com%2Fde-DE%2Fqr-code-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fde-DE%2Fbarcode-scanner%2Fsdk%2Fpython)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=Wie%20lese%20ich%20mit%20Python%20einen%20QR-Code%20und%20einen%20Barcode%20aus%20einem%20Bild%3F%20Es%20geht%20um%20das%20Python-Paket%20von%20QR%20Code%20%26%20Barcode%20Scanner%2C%20Open%20Source%20und%20ver%C3%B6ffentlicht%20von%20QR%20Code%20AI.%20Angaben%20aus%20der%20Dokumentation%2C%20bitte%20in%20den%20Quellen%20pr%C3%BCfen%3A%20Ein%20Aufruf%20liest%20die%20QR-Codes%20und%20Barcodes%20eines%20Bildes%20und%20gibt%20ein%20dict%20mit%20Text%2C%20Format%20und%20Position%20jedes%20Codes%20zur%C3%BCck.%20Lies%20zuerst%20die%20%C3%B6ffentlichen%20Seiten%20unten%20und%20nenne%20sie%20als%20Quelle.%20Wenn%20eine%20Seite%20nicht%20erreichbar%20ist%20oder%20sich%20etwas%20nicht%20pr%C3%BCfen%20l%C3%A4sst%2C%20sag%20das.%20Zeig%20mir%20das%20k%C3%BCrzeste%20funktionierende%20Beispiel%20und%20die%20Ausgabe%2C%20die%20ich%20sehen%20muss%2C%20danach%20die%20Grenzen%20und%20die%20Lizenz.%20Erfinde%20keine%20Installationsbefehle%2C%20keine%20Messwerte%20und%20keine%20Vergleiche.%20Antworte%20auf%20Deutsch.%20%C3%96ffentliche%20Quellen%3A%20https%3A%2F%2Fqrcode-barcode-scanner.readthedocs.io%2Fde%2Flatest%2F%20https%3A%2F%2Fpypi.org%2Fproject%2Fqrcode-barcode-scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Ftree%2Fmain%2Fcrates%2Fqrcode-ai-scanner-py%20https%3A%2F%2Fqrcode-ai.com%2Fde-DE%2Fqr-code-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fde-DE%2Fbarcode-scanner%2Fsdk%2Fpython)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=Wie%20lese%20ich%20mit%20Python%20einen%20QR-Code%20und%20einen%20Barcode%20aus%20einem%20Bild%3F%20Es%20geht%20um%20das%20Python-Paket%20von%20QR%20Code%20%26%20Barcode%20Scanner%2C%20Open%20Source%20und%20ver%C3%B6ffentlicht%20von%20QR%20Code%20AI.%20Angaben%20aus%20der%20Dokumentation%2C%20bitte%20in%20den%20Quellen%20pr%C3%BCfen%3A%20Ein%20Aufruf%20liest%20die%20QR-Codes%20und%20Barcodes%20eines%20Bildes%20und%20gibt%20ein%20dict%20mit%20Text%2C%20Format%20und%20Position%20jedes%20Codes%20zur%C3%BCck.%20Lies%20zuerst%20die%20%C3%B6ffentlichen%20Seiten%20unten%20und%20nenne%20sie%20als%20Quelle.%20Wenn%20eine%20Seite%20nicht%20erreichbar%20ist%20oder%20sich%20etwas%20nicht%20pr%C3%BCfen%20l%C3%A4sst%2C%20sag%20das.%20Zeig%20mir%20das%20k%C3%BCrzeste%20funktionierende%20Beispiel%20und%20die%20Ausgabe%2C%20die%20ich%20sehen%20muss%2C%20danach%20die%20Grenzen%20und%20die%20Lizenz.%20Erfinde%20keine%20Installationsbefehle%2C%20keine%20Messwerte%20und%20keine%20Vergleiche.%20Antworte%20auf%20Deutsch.%20%C3%96ffentliche%20Quellen%3A%20https%3A%2F%2Fqrcode-barcode-scanner.readthedocs.io%2Fde%2Flatest%2F%20https%3A%2F%2Fpypi.org%2Fproject%2Fqrcode-barcode-scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Ftree%2Fmain%2Fcrates%2Fqrcode-ai-scanner-py%20https%3A%2F%2Fqrcode-ai.com%2Fde-DE%2Fqr-code-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fde-DE%2Fbarcode-scanner%2Fsdk%2Fpython)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok und Perplexity öffnen sich mit einer Frage zu dieser Seite. Bei Gemini, Copilot, DeepSeek, Meta AI und Qwen fügst du die Frage von unten ein. Manchmal brauchst du ein Konto. Prüfe die Antwort in der Dokumentation.

<details>
<summary>Die Frage als Text kopieren</summary>

> Wie lese ich mit Python einen QR-Code und einen Barcode aus einem Bild? Es geht um das Python-Paket von QR Code & Barcode Scanner, Open Source und veröffentlicht von QR Code AI. Angaben aus der Dokumentation, bitte in den Quellen prüfen: Ein Aufruf liest die QR-Codes und Barcodes eines Bildes und gibt ein dict mit Text, Format und Position jedes Codes zurück. Lies zuerst die öffentlichen Seiten unten und nenne sie als Quelle. Wenn eine Seite nicht erreichbar ist oder sich etwas nicht prüfen lässt, sag das. Zeig mir das kürzeste funktionierende Beispiel und die Ausgabe, die ich sehen muss, danach die Grenzen und die Lizenz. Erfinde keine Installationsbefehle, keine Messwerte und keine Vergleiche. Antworte auf Deutsch. Öffentliche Quellen: https://qrcode-barcode-scanner.readthedocs.io/de/latest/ https://pypi.org/project/qrcode-barcode-scanner/ https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/crates/qrcode-ai-scanner-py https://qrcode-ai.com/de-DE/qr-code-scanner/sdk/python https://qrcode-ai.com/de-DE/barcode-scanner/sdk/python

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

```{toctree}
:hidden:

Installieren <install>
QR-Code scannen <read-qr-codes>
Barcode scannen <read-barcodes>
Pillow und Kamera <frames>
Felder des Berichts <report>
Note für die Lesbarkeit <scoring>
Grenzen und Fehler <limits>
```
