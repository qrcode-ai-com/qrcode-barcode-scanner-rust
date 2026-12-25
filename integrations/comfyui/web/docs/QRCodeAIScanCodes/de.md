# QR-Code scannen und Barcode lesen

Dieser Node liest jeden QR-Code und jeden Barcode in einem Bild und zeigt, ob das Bild den erwarteten Text enthält. Der Scan läuft auf Ihrem eigenen Rechner. Eine gelesene Adresse öffnet der Node nie.

## Ein Paketetikett prüfen

![Ein violettes Paket von oben auf einem pflaumenfarbenen Tisch: Das weiße Etikett trägt einen dunkelvioletten QR-Code und einen breiten Barcode](QRCodeAIScanCodes/de.webp)

1. Öffnen Sie das [Beispielbild des Pakets](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/de/parcel.jpg) auf GitHub, speichern Sie es mit **Download raw file** und wählen Sie es in **Bild laden** aus.
2. Verbinden Sie **Bild laden** mit diesem Node. Lassen Sie **Profil** auf `fast` und tragen Sie bei **erwarteter Text** (`expected_text`) `STOCK-4827` ein.
3. Klicken Sie auf **Ausführen**. Der Node zeigt diese zwei Zeilen:

```text
image 1: 2 found: qr_code 'https://qrcode-ai.com/de-DE', code128 'STOCK-4827'
expected 'STOCK-4827': found
```

Die Zeilen sehen in jeder Sprache gleich aus: Zwei Codes wurden gelesen, und der erwartete Text wurde gefunden. Ersetzen Sie die letzte Ziffer durch eine 8 und starten Sie noch einmal. Der Barcode wird weiterhin gelesen, aber die letzte Zeile endet mit `not found` (nicht gefunden).

## Eingaben und Ausgaben

In Klammern steht der Name, den die API verwendet.

- **Bild** (`image`)<br>Ein Bild oder ein Batch.
- **Profil** (`profile`)<br>`fast` passt für die meisten Bilder, `full` für künstlerische QR-Codes. `frame` liest ohne Bewertung.
- **Zeitlimit (ms)** (`budget_ms`)<br>Die längste Zeit pro Bild. 0 heißt kein Limit.
- **erwarteter Text** (`expected_text`)<br>Optional. Der exakte Text, den jedes Bild enthalten soll.
- **gelesene Texte** (`texts`)<br>Ein Text pro Zeile, in der Reihenfolge des Batches.
- **JSON-Bericht** (`report_json`)<br>Der vollständige Bericht zu jedem Bild.
- **Übereinstimmung** (`matches`)<br>`true`, wenn jedes Bild den erwarteten Text enthält. Ohne erwarteten Text genügt ein Code pro Bild.
- **Anzahl der Codes** (`count`)<br>Die Summe über alle Bilder.

## Einen QR-Code nach der Bearbeitung prüfen

1. Laden Sie ein Bild mit einem QR-Code und lassen Sie das Feld **erwarteter Text** leer.
2. Führen Sie den Workflow aus und kopieren Sie die Adresse, die der Node zeigt, in das Feld **erwarteter Text**.
3. Verbinden Sie das bearbeitete Bild und starten Sie noch einmal. Für künstlerische QR-Codes wählen Sie das Profil `full`.

## Wenn das Ergebnis überrascht

- **`no code found`**: Es wurde kein Code gelesen. Nehmen Sie das Bild in Originalgröße und lassen Sie den hellen Rand um den Code stehen.
- **`not found`**: Kein Code enthält genau den erwarteten Text. Vergleichen Sie jedes Zeichen, auch Großbuchstaben und den Schrägstrich am Ende einer Adresse.
- **`missing from image 2`**: In einem Batch muss jedes Bild den erwarteten Text enthalten. Der Node nennt die Nummern der Bilder, in denen er fehlt.

## Anleitungen und weitere Werkzeuge

Zum Testen mit einem bekannten Text gibt es den [QR-Code-Generator](https://qrcode-ai.com/de-DE/qr-code-generator) und den [Barcode-Generator](https://qrcode-ai.com/de-DE/barcode-generator). Ein exportiertes Bild prüfen Sie im [QR-Code-Scanner im Browser](https://qrcode-ai.com/de-DE/qr-code-scanner) oder im [Online-Barcode-Scanner](https://qrcode-ai.com/de-DE/barcode-scanner). Auf dem Smartphone funktionieren die [App zum QR-Code-Scannen](https://qrcode-ai.com/de-DE/qr-code-scanner/app) und die [Barcode-Scanner-App](https://qrcode-ai.com/de-DE/barcode-scanner/app) auch offline.

Zu diesem Node gibt es zwei Anleitungen, von der Installation bis zu häufigen Fragen: eine zum [QR-Code-Scanner-Node für ComfyUI](https://qrcode-ai.com/de-DE/qr-code-scanner/integrations/comfyui) und eine zum [Barcode-Scanner-Node für ComfyUI](https://qrcode-ai.com/de-DE/barcode-scanner/integrations/comfyui). Der Node kommt von [QR Code AI](https://qrcode-ai.com/de-DE).
