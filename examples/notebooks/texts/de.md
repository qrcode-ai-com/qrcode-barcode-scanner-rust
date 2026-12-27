<!-- words
text = Text
payload = Inhalt
place = Position
score = Note des ersten QR-Codes:
or = oder
size = Jedes Beispielbild ist 1500 Pixel breit und 1000 Pixel hoch.
example = zum Beispiel
no code = Kein Code gefunden.
set image = Trage den Namen eines Bildes in MY_IMAGE ein und führe diese Zelle noch einmal aus.
finished = Kein Code gefunden, und der Scan ist bis zum Ende gelaufen.
not an image = Kein Bild:
coffee = Ein Milchkaffee und ein Croissant auf einem Cafétisch in der Sonne, ohne einen Code im Bild
-->
<!-- cell: intro -->
{banner}

# QR-Code und Barcode mit Python auslesen

{colab}

{languages}

Dieses Notebook liest alle QR-Codes und alle Barcodes in einem Bild, mit dem Python-Paket
[`qrcode-barcode-scanner`]({pypi}) {version}. Die ersten beiden Codezellen installieren es und lesen
einen QR-Code und einen Code-128-Barcode vom Etikett eines Pakets. Der Decoder ist in Rust geschrieben
und steckt im Python-Paket, das deine Bilder nirgendwohin schickt. Auf Colab bleibt eine Datei, die du
hinzufügst, während der Sitzung auf dem Rechner dieses Dienstes.

Du willst keinen Code schreiben? Öffne dein Bild im [QR-Code-Scanner online]({qr_scanner}) oder im
[Barcode-Scanner online]({bc_scanner}). Für dein eigenes Projekt gibt es zwei Anleitungen:
[QR-Codes mit Python lesen]({qr_python}) und [Barcodes mit Python lesen]({bc_python}). Testbilder machst
du selbst: [Erstelle einen QR-Code]({qr_create}) für einen Link, ein WLAN oder einen Kontakt, oder nimm
den [Barcode-Generator]({bc_create}) für EAN und UPC.

Dieses Video liest ein Bild in Python und danach einen ganzen Ordner in einem Notebook: zehn Bilder, elf
Codes, in 37 Sekunden. [Das Video auf YouTube ansehen]({film}), mit deutschen Untertiteln.

{poster}
<!-- cell: install-title -->
## 1. Das Paket installieren

Ein einziges Wheel, mehr musst du nicht installieren. Der Hinweis auf den Neustart des Kernels ist beim
ersten Mal normal: Mach mit Schritt 2 weiter.
<!-- cell: sample-title -->
## 2. QR-Code und Barcode scannen

Die Zelle lädt das Bild eines Pakets herunter, prüft, ob es die richtige Datei ist, zeigt es an und
schreibt, was der Scanner auf dem Etikett liest.
<!-- cell: report-title -->
## 3. Den Bericht lesen

Ein Bericht ist ein `dict`. Jeder Fund nennt das Format, den genauen Text, die Art des Inhalts und die
Position im Bild, in Pixeln: vier Ecken bei einem QR-Code, zwei Endpunkte bei einem Code 128. Die Note
sagt, wie gut sich der QR-Code nach dem Druck scannen lässt.
<!-- cell: pick-title -->
## 4. Ein anderes Bild wählen und jeden Code sehen

Fünf Beispielbilder zeigen echte Codes. Die Zelle umrandet jeden gelesenen Code anhand der Punkte aus dem
Bericht. Trage in `PICTURE` einen anderen Namen ein und führe sie noch einmal aus. Auf dem Markttisch
liegen fünf Codes in fünf Formaten.

{pictures}
<!-- cell: own-title -->
## 5. Dein eigenes Bild scannen

Öffne links über das Ordnersymbol die Dateiliste und zieh eine PNG-, JPEG-, WebP- oder GIF-Datei
hinein. Auf Colab öffnet `from google.colab import files; files.upload()` in einer neuen Zelle eine
Dateiauswahl. Trage den Dateinamen unten ein und führe die Zelle aus. Ein gelesener Link wird als Text
angezeigt und nie geöffnet.

Unterwegs scannst du mit der [QR-Code-Scanner-App]({qr_app}) oder der [Barcode-Scanner-App]({bc_app}),
für iPhone und Android. Beide lesen Codes auch offline und kommen von [QR Code AI]({home}).
<!-- cell: scan-title -->
## 6. Ein Profil wählen

Nimm `full` für ein Foto oder eine Datei. `fast` lässt die langen Schritte beim Lesen von QR-Codes weg
und gibt nur eine Teilnote. `frame` liest nur, für Kamerabilder, und gibt keine Note. `budget_ms=0` hebt
die Zeitgrenze auf.
<!-- cell: outcomes-title -->
## 7. Ein Bild ohne Code und eine Datei, die kein Bild ist

Ein Bild ohne Code ergibt eine leere Liste. Das ist ein Ergebnis und kein Fehler. Siehst du im Bild
trotzdem einen Code, nennt die [Anleitung zum Auslesen von Fotos]({guide}) vier Dinge, die du prüfen
kannst. Bytes, die kein Bild sind, lösen `ValueError` mit dem Code `QRS-001` aus.
<!-- cell: formats -->
## Diese Codes werden erkannt

{formats}

Codes verschiedener Formate in einem Bild stehen zusammen in einem Bericht.
<!-- cell: more -->
## Wie es weitergeht

- [Die Python-Dokumentation auf Deutsch]({docs}): installieren, lesen, Fehler behandeln
- [Die Felder des Berichts]({docs}report/), eines nach dem anderen
- [Die Note für die Lesbarkeit]({docs}scoring/): wie sie berechnet wird
- [Dieselbe Engine in deinem Browser]({demo}), ohne Installation
- [Das Projekt auf GitHub, auf Deutsch vorgestellt]({readme})

Mit `%pip uninstall --yes qrcode-barcode-scanner` entfernst du das Paket aus dieser Sitzung.
