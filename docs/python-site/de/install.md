---
english: c3ce3e78b747
myst:
  html_meta:
    description: QR-Code- und Barcode-Scanner für Python von PyPI installieren. Fertige Wheels für Linux, macOS und Windows, ab CPython 3.9 und ohne Systembibliothek.
---

# QR-Code- und Barcode-Scanner für Python installieren

Der QR-Code-Scanner braucht CPython 3.9 oder neuer. Installiere das Paket von [PyPI](https://pypi.org/project/qrcode-barcode-scanner/):

```sh
python -m pip install qrcode-barcode-scanner
```

Beim Installieren schreibst du den Namen mit Bindestrichen, beim Importieren mit Unterstrichen:

```python
import qrcode_barcode_scanner as qr

print(qr.__version__)
```

```text
0.14.2
```

Meldet Python `ModuleNotFoundError`, ist das Paket in einem anderen Interpreter gelandet. Installiere es wie oben mit dem `python`, das dein Programm startet, nicht mit einem einzelnen `pip`-Befehl. `python -c "import sys; print(sys.executable)"` zeigt den Pfad dieses Interpreters. In einer virtuellen Umgebung liegt er im Ordner der Umgebung.

## Die Version im Projekt festlegen

Lege die genaue Version fest und schließe das Bauen aus dem Quellcode aus. Ein fertiges Wheel braucht keinen Rust-Compiler:

```sh
python -m pip install --only-binary=:all: qrcode-barcode-scanner==0.14.2
```

## Systeme mit fertigem Wheel

| System | Prozessor |
| --- | --- |
| Linux mit glibc (Debian, Ubuntu, Fedora und die meisten anderen) | x86-64, ARM64 |
| Linux mit musl (Alpine) | x86-64 |
| macOS | Apple-Chip, Intel |
| Windows | x86-64 |

Passt kein Wheel, meldet pip diesen Fehler. Hier mit Python 3.8:

> ERROR: No matching distribution found for qrcode-barcode-scanner==0.14.2

In der Zeile darüber stehen die Versionen, die dein Python installieren kann. Vergleiche deine Python-Version und dein System mit den [Dateien dieser Version](https://pypi.org/project/qrcode-barcode-scanner/0.14.2/#files) und nimm dann ein neueres Python. Für Alpine auf ARM64 gibt es kein Wheel: Nimm ein Debian-Image oder baue das Paket mit einem Rust-Compiler aus dem Quellcode.

## Welche Formate werden gelesen?

Das Paket liest 20 Formate. Die installierte Version gibt dir die Liste:

```python
formats = qr.capabilities()["symbologies"]
print(len(formats))
print(", ".join(formats[:8]))
```

```text
20
qr_code, micro_qr_code, rectangular_micro_qr_code, data_matrix, aztec, pdf417, maxi_code, ean13
```

Dazu kommen EAN-8, UPC-A, UPC-E, Code 128, Code 39, Code 93, Codabar, ITF, Telepen und die Familie GS1 DataBar.

```{image} images/formats-light.webp
:alt: Die vier Familien von Codes, die der Scanner liest, jede auf einem Gegenstand: QR-Codes, 2D- und Stapelcodes, Barcodes im Handel und weitere Barcodes
:class: scan only-light-scan
:width: 1920
:height: 930
:loading: lazy
```

```{image} images/formats-dark.webp
:alt: Die vier Familien von Codes, die der Scanner liest, jede auf einem Gegenstand: QR-Codes, 2D- und Stapelcodes, Barcodes im Handel und weitere Barcodes
:class: scan only-dark-scan
:width: 1920
:height: 930
:loading: lazy
```

Du weißt nicht, welcher Code auf deinem Etikett steht? Scanne es: Im Feld `symbology` steht der Name des Formats. Zum Vergleichen oder Ausdrucken der Formate gibt es den [Barcode-Generator](https://qrcode-ai.com/de-DE/barcode-generator).

## Einen Code lesen, ohne etwas zu installieren

Wer kein Python hat, öffnet das Bild im [QR-Code-Scanner online](https://qrcode-ai.com/de-DE/qr-code-scanner) oder im [Barcode-Scanner online](https://qrcode-ai.com/de-DE/barcode-scanner). Mit dem Handy liest du das Etikett in der [QR-Code-App](https://qrcode-ai.com/de-DE/qr-code-scanner/app) oder der [Barcode-App](https://qrcode-ai.com/de-DE/barcode-scanner/app), für iPhone und Android. Um deine Installation mit einem eigenen Text zu testen, [erstelle einen QR-Code](https://qrcode-ai.com/de-DE/qr-code-generator) oder einen Barcode und scanne die Datei.

Alle diese Werkzeuge kommen von [QR Code AI](https://qrcode-ai.com/de-DE), genau wie dieses Paket. Die kurzen Anleitungen dort zeigen einen anderen ersten Scan, [für QR-Codes](https://qrcode-ai.com/de-DE/qr-code-scanner/sdk/python) und [für Barcodes](https://qrcode-ai.com/de-DE/barcode-scanner/sdk/python).

## Lizenz

Das Paket ist kostenlos, auch für kommerzielle Zwecke, unter `MIT AND Apache-2.0 AND ISC`. Der Code des Projekts steht unter der MIT-Lizenz. Das GS1 Barcode Syntax Dictionary und der Lesecode, der aus rxing stammt, behalten ihre Apache-2.0-Lizenz, die QR-Code-Suche, die aus quirc stammt, ihre ISC-Lizenz. Ihre Hinweise liegen im Wheel.

Weiter geht es mit [QR-Code scannen](read-qr-codes.md) oder [Barcode scannen](read-barcodes.md).
