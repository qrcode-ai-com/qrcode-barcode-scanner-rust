<p align="center">
  <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <b>Deutsch</b>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>Weitere Sprachen</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/de-DE">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-de-dark.webp?v=16c6a45df0f7">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-de-light.webp?v=2374dd2f0c90" alt="Eine einzige Engine in Rust liest den QR-Code eines Konzertplakats, den EAN-13-Barcode einer Getränkedose und den Aztec-Code einer Bordkarte, für Rust, Node.js, den Browser, Python, Go, PHP und die Kommandozeile" width="100%">
    </picture>
  </a>
</p>

# QR-Code scannen und Barcode lesen: Open-Source-Scanner

Mit diesem Open-Source-Scanner kannst du einen QR-Code scannen, auf deinem Computer oder in deinem eigenen Programm. Gib ihm ein Foto, einen Screenshot oder ein Kamerabild: Du bekommst den Text, das Format und die Position jedes QR-Codes und jedes Barcodes. Es gibt ihn als Befehl `qrscan` und als Bibliothek für JavaScript, Python, Rust, .NET, Go, PHP, Swift, Kotlin und Flutter. Gelesen wird auf deinem Gerät, kein Bild wird hochgeladen.

[![Version](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=Version&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![MIT-Lizenz](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=Lizenz)](../../LICENSING.md)

[Schnellstart](#schnellstart) · [Beispielbilder](#beispiele-auf-bildern) · [Installation](#installation) · [Kamera](#mit-der-kamera-scannen) · [Formate](#unterstützte-formate) · [Fehler](#häufige-fehler) · [Fragen](#häufige-fragen)

## Wofür du ihn brauchst

- **Pakete und Lager.** Das Foto eines Etiketts liefert Paketnummer und Artikelnummer, ohne dass du etwas abtippst.
- **Waren im Regal.** Die EAN eines Produkts oder der GS1-Data-Matrix-Code einer Packung mit GTIN, Charge und Verfallsdatum.
- **Fahrkarten, Tickets und Bordkarten.** Der Text aus QR-Code, Aztec und PDF417. Ob das Ticket gültig ist, entscheidet dann deine Software.
- **Plakate, Speisekarten und Verpackungen.** Vor dem Druck prüfst du, ob der QR-Code mit Logo und Farben noch lesbar ist.
- **Screenshots.** Du holst den Link aus einem QR-Code auf dem Bildschirm, ohne das Handy zu zücken.

## Schnellstart

<p align="center">
  <a href="../assets/scenes/de/parcel.jpg"><img src="../assets/scenes/de/parcel.jpg" alt="Ein violettes Paket zwischen Zwetschgen und Honig. Auf dem Etikett steht ein dunkelvioletter QR-Code auf honiggelbem Grund, darunter ein langer Barcode" width="100%"></a>
</p>

Auf dem Etikett dieses Zwetschgenpakets stehen ein QR-Code und ein Barcode. Installiere `qrscan` mit Homebrew unter macOS oder Linux ([Windows und andere Systeme](#kommandozeile)) und lies das Bild:

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/de/parcel.jpg
qrscan parcel.jpg --plain
```

Ein Scan liefert beide Codes, den Link aus dem QR-Code und die Artikelnummer aus dem Barcode:

```text
qr_code	https://qrcode-ai.com/de-DE
code128	STOCK-4827
```

`--plain` schreibt hier eine Zeile für jeden Code, mit Format und Text. Ohne `--plain` schreibt `qrscan parcel.jpg` den ganzen Bericht als JSON, mit der Position jedes Codes im Bild. `qrscan parcel.jpg --pretty` zeigt eine lesbare Zusammenfassung.

Ausprobieren geht auch ohne Installation: Diese [Demoseite](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/de/) liest deine Bilder im Browser, mit derselben Engine.

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/de/videos/rust-qr-codes-barcodes-aus-bild-lesen/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="Der Scanner in Aktion" width="640"></a>
</p>

**[Der Scanner in Aktion](https://qrcode-ai-com.github.io/de/videos/rust-qr-codes-barcodes-aus-bild-lesen/)**<br>
Dieser Film geht langsam in einen einzigen Scan hinein: die Quadrate, die Ecken, die Buchstaben und was passiert, wenn Kirschsaft auf den Code tropft. Mit Untertiteln.<!-- /qrcode-ai-readme-film:v1 -->

## Beispiele auf Bildern

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/de/market.jpg"><img src="../assets/scenes/de/market.jpg" alt="Ein mintgrüner Markttisch von oben: Kirschen, weißer Spargel, Dill, drei Schilder und ein Kassenbon mit insgesamt fünf Codes" width="100%"></a>
      <p><b>Mehrere Codes auf einmal</b><br>Drei Schilder und ein Kassenbon, fünf Codes in fünf Formaten:</p>
      <p>QR-Code: <code>https://qrcode-ai.com/de-DE</code><br>EAN-13: <code>2400612002405</code><br>Data Matrix: <code>KISTE-07</code><br>Code 128: <code>48120612</code><br>Aztec: <code>BEZAHLT 14,50</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="Ein ausgeblichenes Plakat an einer violetten Wand: Der QR-Code ist nur noch blasslila auf Creme" width="100%"></a>
      <p><b>Ein verblasster Code</b><br>Ein Plakat nach Monaten in der Sonne. Die Farbe ist ausgeblichen, der QR-Code lässt sich noch lesen, seine Note ist aber auf 55 von 100 gefallen. <a href="../assets/samples/poster-clear.jpg">Frisch gedruckt</a> bekam das Plakat 92.</p>
      <p>QR-Code: <code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="Eine Dose Blutorangenlimonade mit einem gezeichneten Fuchs und einem scharf gedruckten Barcode an der Seite" width="100%"></a>
      <p><b>Ein sauberer Barcode</b><br>Eine Dose Blutorangenlimonade, wie an der Kasse. Der Scanner liest alle dreizehn Ziffern:</p>
      <p>EAN-13: <code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="Eine Tasse Kaffee und ein Croissant auf einem Cafétisch in der Sonne, ohne jeden Code" width="100%"></a>
      <p><b>Kein Code</b><br>Kaffee, Croissant und nichts zu lesen. Die Liste <code>detections</code> bleibt leer, und <code>qrscan</code> endet mit dem Exit-Code <code>1</code>. Das ist ein Ergebnis, kein Absturz.</p>
    </td>
  </tr>
</table>

Um das Marktbild selbst zu lesen, hebst du mit `--budget-ms 0` das Zeitlimit auf:

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/de/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

Alle acht [Beispielbilder](../assets/scenes/README.md) liegen mit dem genauen Text ihrer Codes im Repository (auf Englisch).

## Installation

In jedem Paket steckt dieselbe Engine, und der Bericht ist überall gleich aufgebaut. Die veröffentlichte Version ist 0.16.0.

### Kommandozeile

Unter macOS und Linux installiert das [Homebrew-Repository](https://github.com/qrcode-ai-com/homebrew-tap) den Befehl mit `brew install qrcode-ai-com/tap/qrscan`. Unter Windows nimmst du das [Scoop-Repository](https://github.com/qrcode-ai-com/scoop-bucket):

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

Auch für Debian, Ubuntu, Fedora, Arch Linux, Nix und Termux gibt es Pakete. Den passenden Befehl findest du auf der [Installationsseite](https://qrcode-ai-com.github.io/de/barcode-scanner-installieren/).

### JavaScript

Es gibt ein Paket [für Node.js](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) und eines [für den Browser](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm), das mit WebAssembly läuft:

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

So liest du das Bild des Pakets mit Node.js:

```js
// scan.mjs
import { readFile } from "node:fs/promises";
import { scan } from "@qrcode-ai-com/qrcode-barcode-scanner";

const report = await scan(await readFile("parcel.jpg"), { profile: "fast" });
for (const detection of report.detections) {
  console.log(detection.symbology, detection.content.text);
}
```

```sh
node scan.mjs
```

Auf einer Webseite ist `file` die Datei, die der Besucher auswählt. Sie bleibt in seinem Browser:

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

Das [Paket auf PyPI](https://pypi.org/project/qrcode-barcode-scanner/) installierst du mit `pip`:

```sh
pip install qrcode-barcode-scanner
```

```python
# scan.py
from pathlib import Path
import qrcode_barcode_scanner as qr

report = qr.scan(Path("parcel.jpg").read_bytes(), "fast")
for detection in report["detections"]:
    print(detection["symbology"], detection["content"]["text"])
```

```sh
python scan.py
```

### Rust

Die Engine selbst ist eine [Bibliothek auf crates.io](https://crates.io/crates/qrcode-barcode-scanner):

```sh
cargo init --name first-scan
cargo add qrcode-barcode-scanner
```

```rust
// src/main.rs
use qrcode_barcode_scanner::{ImageInput, Scanner};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let image = std::fs::read("parcel.jpg")?;
    let report = Scanner::default().scan(ImageInput::encoded(&image))?;

    for code in &report.detections {
        println!("{} {}", code.symbology.name(), code.content.text.escape_debug());
    }
    Ok(())
}
```

```sh
cargo run --release
```

### Docker-Container

Das [öffentliche Image](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) liest ein Foto aus dem aktuellen Ordner, ohne Netzwerk, unter Linux auf AMD64 und ARM64:

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### Mobile Apps und weitere Sprachen

| Für | Installation |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android mit Kotlin<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS und macOS mit Swift<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C# und .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

Die Pakete für Go und PHP rufen den Befehl `qrscan` auf, den du zuerst installierst. Für Android trägst du in Gradle das Repository `https://jitpack.io` ein. Auf welchen Systemen die Pakete für Flutter, Android und iOS getestet sind, steht in der [Paketübersicht](../guides/choosing-a-surface.mdx) (auf Englisch).

Du willst von deiner Programmiersprache ausgehen? Die deutschen Seiten zum [QR-Code-Scanner-SDK](https://qrcode-ai.com/de-DE/qr-code-scanner/sdk) und zum [Barcode-Scanner-SDK](https://qrcode-ai.com/de-DE/barcode-scanner/sdk) stellen jedes Paket vor und zeigen ein erstes Codebeispiel.

### Editoren, Browser und Automatisierung

| Wo | Was du dort machst |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner), für verwandte Editoren auch [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) | Rechtsklick auf ein Bild im Projekt: Der Text jedes Codes wird angezeigt<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/de/firefox/addon/qr-code-barcode-scanner/)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | QR-Codes und Barcodes auf einer Webseite, in einem Screenshot oder in einer Datei lesen |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | Den Text der Codes aus einem Bild deines Vaults in eine Notiz einfügen |
| [WordPress](https://de.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | Eine Seite deiner Website mit einem Scanner ausstatten, per Block oder Shortcode |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | Ein Scanner-Modul auf den Seiten deiner Website einbauen |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | Einen Build stoppen, wenn ein erwarteter Code in einem Bild des Repositorys fehlt |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | Bilder in einem Workflow auf deinem eigenen Server lesen. Installation über die Community-Nodes:<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | Bilder lesen, die durch einen Flow laufen<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | Rechtsklick auf ein Bild neben deinen Notebooks<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [Coding-Agenten](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | Einen Agenten die Codes in einem Projektbild lesen lassen, über einen MCP-Server<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

Die [vollständige Liste](../../distribution/README.md) (auf Englisch) zeigt den Stand jedes Pakets und jeder Erweiterung.

## Mit der Kamera scannen

Auf einer Webseite öffnet das WebAssembly-Paket die Kamera, nimmt am Handy die Rückkamera und liest Bild für Bild:

```js
import { loadScanner } from '@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto';
import { createCameraScanner } from '@qrcode-ai-com/qrcode-barcode-scanner-wasm/camera';

const scanner = await loadScanner();
const camera = createCameraScanner({
  video: document.querySelector('video'),
  scanFrame: (rgba, width, height) => scanner.scan_frame(rgba, width, height),
  onResult: (report) => showCodes(report.detections),
  onError: (error) => showMessage(error.code),
});

startButton.addEventListener('click', () => camera.start());
stopButton.addEventListener('click', () => camera.stop());
```

`showCodes` und `showMessage` sind deine eigenen Funktionen. Der Browser öffnet die Kamera nur auf einer HTTPS-Seite oder auf `localhost`, und nur wenn der Besucher zustimmt. Ein gelesener Link wird nie von selbst geöffnet. Die [Anleitung für den Browser](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (auf Englisch) zeigt auch, wie du jeden Code im Bild umrandest.

## Die Qualität eines QR-Codes prüfen

Ein QR-Code kann am Bildschirm lesbar sein und klein gedruckt nicht mehr. Das Profil `full` prüft Größe, Unschärfe, Kontrast, Perspektive, Drehung, Licht, Rand und die Reserve der Fehlerkorrektur. Du bekommst eine Note von 0 bis 100 und Hinweise. In einem Skript gelingt diese Zeile nur, wenn das Plakat mindestens 70 erreicht:

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| Profil | Wann du es nimmst |
|---|---|
| `full` | Standard: sucht am gründlichsten und bewertet die Qualität |
| `fast` | Schnellere Antwort bei scharfen Bildern |
| `frame` | Kamerabilder, ohne Bewertung |

Die Prüfung orientiert sich an ISO 15415 und ersetzt keine Zertifizierung. Wie die [Note berechnet wird](../SCORING.md), steht auf Englisch in der Dokumentation.

## Unterstützte Formate

| Gruppe | Formate |
|---|---|
| QR-Codes | QR-Code, Micro-QR-Code, rechteckiger Micro-QR-Code (rMQR) |
| Weitere 2D-Codes | Data Matrix, Aztec, PDF417, MaxiCode |
| Handel | EAN-13, EAN-8, UPC-A, UPC-E |
| Weitere Strichcodes | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

Ein Aztec-Code außerhalb der Bildmitte oder ein stark gedrehter Aztec- oder PDF417-Code kann unerkannt bleiben. Du weißt nicht, wie dein Code heißt? Die Anleitung zeigt [jedes Format auf einem echten Gegenstand](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) (auf Englisch).

## Häufige Fehler

| Was du siehst | Warum | Was hilft |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | Die Datei ist ein PDF, ein HEIC-Foto oder eine als `.png` gespeicherte Webseite | Wandle sie in PNG, JPEG, WebP oder GIF um |
| `exceeds limit`<br>`QRS-002` oder `QRS-003` | Das Bild hat mehr als 10.000 Pixel pro Seite oder mehr als 64 Millionen Pixel insgesamt | Verkleinere es, oder erhöhe die Grenze für vertrauenswürdige Dateien |
| `buffer length … does not match expected …`<br>`QRS-004` | Das Kamerabild ist nicht in RGBA | Übergib genau `width * height * 4` Bytes in der Reihenfolge RGBA |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | Die Formate heißen wie im Bericht | Schreib `qr_code`. Die Meldung nennt alle Namen |
| Codes fehlen, und `trace.budget_exhausted` ist `true` | Das Zeitlimit hat die Suche beendet | Gib mehr Zeit: `--budget-ms 0`, in JavaScript `budgetMs: 0`, in Python `budget_ms=0` |

## Häufige Fragen

**Warum wird kein Code gefunden, obwohl ich einen sehe?**<br>Meistens ist er zu klein, unscharf, abgeschnitten oder ohne weißen Rand gedruckt. Mach das Foto noch einmal, näher und gerade von vorn, und starte mit `--budget-ms 0`. Acht Ursachen mit Bildern: [warum ein QR-Code nicht funktioniert](https://qrcode-ai-com.github.io/de/qr-code-funktioniert-nicht/).

**Kann ich mehrere Codes auf einem Foto lesen?**<br>Ja. Ein Scan sucht alle Formate und liefert jeden Code mit seiner Position. Brauchst du nur bestimmte Formate, nenne sie: `--formats ean13,code128`.

**Geht das auch mit einem beschädigten QR-Code oder einem mit Logo?**<br>Oft ja: Die Fehlerkorrektur ergänzt, was fehlt. Ist zu viel verdeckt, kann kein Scanner den Text zurückholen.

**Werden meine Bilder ins Internet geschickt?**<br>Nein. Der Scanner läuft in deinem Programm, öffnet keine Verbindung und verschickt kein Bild. Nur die Installation braucht das Netz.

**Wie lese ich einen QR-Code aus einem PDF?**<br>Wandle zuerst jede Seite in ein Bild um, zum Beispiel mit `pdftoppm -r 200 -png file.pdf page`, und lies dann die Bilder.

**Ist das kostenlos, auch in einem kommerziellen Produkt?**<br>Ja. Lass die Lizenztexte, die dem Paket beiliegen, dabei.

## QR Code AI

Die Engine wurde für QR Code AI geschrieben. Willst du sofort etwas lesen, öffne den [QR-Code-Scanner im Browser](https://qrcode-ai.com/de-DE/qr-code-scanner) oder den [Online-Barcode-Scanner](https://qrcode-ai.com/de-DE/barcode-scanner): Beide nehmen die Kamera, eine Datei oder ein eingefügtes Bild, ohne Konto. Für iPhone und Android gibt es die [App zum QR-Code-Scannen](https://qrcode-ai.com/de-DE/qr-code-scanner/app) und die [Barcode-Scanner-App](https://qrcode-ai.com/de-DE/barcode-scanner/app), kostenlos, ohne Werbung und auch offline.

Dieses Projekt liest Codes, es erstellt keine. Dafür gibt es den [QR-Code-Generator](https://qrcode-ai.com/de-DE/qr-code-generator) mit eigenem Logo und eigenen Farben und den [Barcode-Generator](https://qrcode-ai.com/de-DE/barcode-generator) für EAN-13, UPC-A, Code 128 oder Data Matrix. Wie du das Lesen in deine Werkzeuge einbaust, erklären die deutschen Anleitungen für [QR-Codes](https://qrcode-ai.com/de-DE/qr-code-scanner/integrations) und für [Barcodes](https://qrcode-ai.com/de-DE/barcode-scanner/integrations). Alles andere findest du auf [qrcode-ai.com](https://qrcode-ai.com/de-DE).

## Dokumentation, Hilfe und Lizenz

Eine kurze Anleitung gibt es auf Deutsch: [QR-Codes und Barcodes aus einem Foto auslesen](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/de). Auf Deutsch gibt es auch die [Python-Dokumentation](https://qrcode-barcode-scanner.readthedocs.io/de/latest/) und das [Notebook für Google Colab](https://colab.research.google.com/github/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/examples/notebooks/scan-images.de.ipynb), das Schritt für Schritt einen QR-Code und einen Barcode liest.

Die ausführliche Dokumentation ist auf Englisch: [Anleitung und Tutorials](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), der [Befehl `qrscan`](../api/cli.mdx), [Node.js](../api/node.mdx), [Browser](../api/wasm.mdx), [Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/), der [Bericht Feld für Feld](../api/report.mdx) und der [Vergleich mit anderen Scannern](../comparison.mdx).

Ein Code lässt sich nicht lesen? Eröffne ein [Issue](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) mit dem Foto und deiner Version. Sicherheitslücken meldest du nach der [Sicherheitsrichtlinie](../../SECURITY.md) (auf Englisch).

Der Quellcode steht unter der [MIT-Lizenz](../../LICENSE), die Pakete mit der Engine unter `MIT AND Apache-2.0 AND ISC`. Du darfst alles nutzen, ändern und weitergeben, auch in einem bezahlten Produkt, solange die Lizenztexte erhalten bleiben. Der [Lizenzleitfaden](../../LICENSING.md) (auf Englisch) beschreibt jedes Paket.

<sub>Namen und Logos der Sprachen und Werkzeuge gehören ihren Inhabern. Sie bezeichnen ein Werkzeug und bedeuten keine Partnerschaft. Marken, Konzert und Preise auf den Bildern sind erfunden.</sub>
