<p align="center">
  <b>Nederlands</b>&nbsp;· <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>Meer talen</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/nl-NL">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-nl-dark.webp?v=b4078e8f3fae">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-nl-light.webp?v=76f8c397198c" alt="Eén engine, geschreven in Rust, leest de QR-code op een concertposter, de EAN-13-barcode op een blikje en de Aztec-code op een instapkaart, voor Rust, Node.js, de browser, Python, Go, PHP en de opdrachtregel" width="100%">
    </picture>
  </a>
</p>

# QR-code scannen en barcode scannen, open source

Een QR-code scannen of een barcode scannen kan met deze opensourcescanner op je eigen computer of in je eigen programma. Geef hem een foto, een schermafbeelding of een camerabeeld en je krijgt van elke QR-code en elke barcode de tekst, het type en de plek in het beeld. Je gebruikt hem als het commando `qrscan` of als bibliotheek voor JavaScript, Python, Rust, .NET, Go, PHP, Swift, Kotlin en Flutter. Het lezen gebeurt op je eigen apparaat en er wordt geen enkele afbeelding verstuurd.

[![Versie](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=Versie&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![MIT-licentie](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=Licentie)](../../LICENSING.md)

[Snel beginnen](#snel-beginnen) · [Voorbeelden](#voorbeelden-met-afbeeldingen) · [Installeren](#installeren) · [Camera](#scannen-met-de-camera) · [Codetypes](#welke-codes-hij-leest) · [Fouten](#veelvoorkomende-fouten) · [Vragen](#veelgestelde-vragen)

## Waar je hem voor gebruikt

- **Pakketten en voorraad.** Eén foto van het etiket geeft je het zendingsnummer en de artikelcode. Overtypen hoeft niet meer.
- **Producten in het schap.** Het EAN-13-nummer van een artikel, of de GS1 Data Matrix op een doosje met GTIN, batchnummer en houdbaarheidsdatum.
- **Tickets en instapkaarten.** De tekst in een QR-code, een Aztec-code of een PDF417. Of het ticket geldig is, bepaalt daarna je eigen systeem.
- **Posters, menukaarten en verpakkingen.** Controleer vóór het drukken of een QR-code met logo en kleuren nog te scannen is.
- **Schermafbeeldingen.** Haal de link uit een QR-code op je scherm, zonder je telefoon te pakken.

## Snel beginnen

<p align="center">
  <a href="../assets/scenes/nl/parcel.jpg"><img src="../assets/scenes/nl/parcel.jpg" alt="Een paars pakket tussen pruimen en honing. Op het etiket staat een donkerblauwe QR-code op een lichtoranje vlak, met daaronder een lange barcode" width="100%"></a>
</p>

Op het etiket van dit pakket pruimen en honing staan één QR-code en één barcode. Installeer `qrscan` met Homebrew op macOS of Linux ([Windows en andere systemen](#opdrachtregel)) en lees de afbeelding:

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/nl/parcel.jpg
qrscan parcel.jpg --plain
```

Eén scan geeft beide codes: de link uit de QR-code en de artikelcode uit de barcode.

```text
qr_code	https://qrcode-ai.com/nl-NL
code128	STOCK-4827
```

Hier schrijft `--plain` één regel per code, met het formaat en de tekst. Zonder `--plain` schrijft `qrscan parcel.jpg` het hele rapport als JSON, met de plek van elke code in de afbeelding. Met `qrscan parcel.jpg --pretty` krijg je een overzicht dat prettig leest.

Liever eerst proberen zonder iets te installeren? Deze [demopagina](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/nl/) leest je afbeeldingen in de browser, met dezelfde engine.

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/nl/videos/rust-qr-codes-barcodes-uit-afbeelding/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="Bekijk de scanner in actie" width="640"></a>
</p>

**[Bekijk de scanner in actie](https://qrcode-ai-com.github.io/nl/videos/rust-qr-codes-barcodes-uit-afbeelding/)**<br>
Deze film gaat langzaam één scan binnen: de vierkantjes, de hoeken, de letters, en wat er gebeurt als er kersensap op de code valt. Met ondertiteling.<!-- /qrcode-ai-readme-film:v1 -->

## Voorbeelden met afbeeldingen

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/nl/market.jpg"><img src="../assets/scenes/nl/market.jpg" alt="Een marktkraam van bovenaf: kersen, witte asperges, dille, drie etiketten en een kassabon, met samen vijf gedrukte codes" width="100%"></a>
      <p><b>Meerdere codes tegelijk</b><br>Drie etiketten en een kassabon, vijf codes, vijf types:</p>
      <p>QR-code: <code>https://qrcode-ai.com/nl-NL</code><br>EAN-13: <code>2400612002405</code><br>Data Matrix: <code>KRAT-07</code><br>Code 128: <code>48120612</code><br>Aztec: <code>BETAALD 19,05</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="Een verbleekte poster op een paarse muur: van de QR-code is alleen nog lichtlila op crème over" width="100%"></a>
      <p><b>Een verbleekte code</b><br>Een poster na maanden in de zon. De inkt is verbleekt. De QR-code is nog te lezen, maar de score is gezakt naar 55 van de 100. Toen de poster <a href="../assets/samples/poster-clear.jpg">nog nieuw was</a>, kreeg hij 92.</p>
      <p>QR-code: <code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="Een blikje bloedsinaasappelfrisdrank met een getekende vos en een scherp gedrukte barcode op de zijkant" width="100%"></a>
      <p><b>Een scherpe barcode</b><br>Een blikje frisdrank, zoals aan de kassa. De scanner leest alle dertien cijfers:</p>
      <p>EAN-13: <code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="Een kop koffie en een croissant op een cafétafel in de zon, nergens een code te zien" width="100%"></a>
      <p><b>Geen code</b><br>Koffie, een croissant en niets om te lezen. De lijst <code>detections</code> is leeg en <code>qrscan</code> stopt met afsluitcode <code>1</code>. Dat is een antwoord, geen storing.</p>
    </td>
  </tr>
</table>

Wil je de afbeelding van de markt zelf lezen, haal dan de tijdslimiet weg met `--budget-ms 0`:

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/nl/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

De acht [voorbeeldafbeeldingen](../assets/scenes/README.md) en de exacte tekst van elke code staan in de repository (in het Engels).

## Installeren

Elk pakket gebruikt dezelfde engine en het rapport heeft overal dezelfde opbouw. De versie die je nu kunt downloaden is 0.16.0. De pagina’s van de pakketten en in de extensiewinkels zijn meestal in het Engels.

### Opdrachtregel

Op macOS en Linux installeer je het commando uit de [Homebrew-repository](https://github.com/qrcode-ai-com/homebrew-tap) met `brew install qrcode-ai-com/tap/qrscan`. Op Windows gebruik je de [Scoop-repository](https://github.com/qrcode-ai-com/scoop-bucket):

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

Er zijn ook pakketten voor Debian, Ubuntu, Fedora, Arch Linux, Nix en Termux. Op de [installatiepagina](https://qrcode-ai-com.github.io/nl/qr-code-scanner-installeren/) staat het commando voor elk systeem.

### JavaScript

Er is een pakket [voor Node.js](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) en een apart pakket [voor de browser](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm), dat met WebAssembly werkt:

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

Zo lees je de afbeelding van het pakket met Node.js:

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

Op een webpagina is `file` het bestand dat de bezoeker kiest. Het verlaat zijn browser niet:

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

Het [pakket op PyPI](https://pypi.org/project/qrcode-barcode-scanner/) installeer je met `pip`:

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

De engine zelf is een [bibliotheek op crates.io](https://crates.io/crates/qrcode-barcode-scanner):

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

### Docker-container

De [openbare image](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) leest zonder netwerk een foto uit de map waarin je staat, op Linux AMD64 en ARM64:

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### Mobiele apps en andere talen

| Voor | Installatie |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android, met Kotlin<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS en macOS, met Swift<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C# en .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

De pakketten voor Go en PHP starten het commando `qrscan`, dus installeer dat eerst. Voor Android voeg je in Gradle de repository `https://jitpack.io` toe. Op welke systemen de pakketten voor Flutter, Android en iOS zijn getest, staat in de [keuzehulp voor pakketten](../guides/choosing-a-surface.mdx) (in het Engels).

Begin je liever bij je eigen programmeertaal? De Nederlandse pagina’s over de [QR-code scanner SDK](https://qrcode-ai.com/nl-NL/qr-code-scanner/sdk) en de [barcode scanner SDK](https://qrcode-ai.com/nl-NL/barcode-scanner/sdk) bespreken elk pakket en geven een eerste codevoorbeeld.

### Editors, browser en automatisering

| Waar | Wat je ermee doet |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner), en [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) voor vergelijkbare editors | Rechtsklik op een afbeelding in je project en je ziet de tekst van elke code<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/nl/firefox/addon/qr-code-barcode-scanner/)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | Lees een QR-code of barcode op een webpagina, in een schermafbeelding of in een bestand |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | Zet de tekst van de codes in een afbeelding uit je kluis in je notitie |
| [WordPress](https://nl.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | Zet een scanner op een pagina van je site, met een blok of een shortcode |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | Zet een scannermodule op de pagina’s van je site |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | Houd een release tegen als een verwachte code ontbreekt in een afbeelding van de repository |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | Lees afbeeldingen in een workflow op je eigen server. Installeer hem via het menu community nodes:<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | Lees de afbeeldingen die door een flow gaan<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | Rechtsklik op een afbeelding die naast je notebooks staat<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [Programmeeragents](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | Laat een AI-agent via een MCP-server de codes in een afbeelding van je project lezen<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

In de [volledige lijst](../../distribution/README.md) (in het Engels) zie je hoe het met elk pakket en elke extensie staat.

## Scannen met de camera

Op een webpagina opent het WebAssembly-pakket de camera, kiest op een telefoon de camera achterop en leest het beeld frame voor frame:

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

`showCodes` en `showMessage` zijn functies die je zelf schrijft. De browser opent de camera alleen op een HTTPS-pagina of op `localhost`, en pas nadat de bezoeker toestemming geeft. Een gelezen link opent nooit vanzelf. De [handleiding voor de browser](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (in het Engels) laat ook zien hoe je een kader om elke code in beeld tekent.

## De kwaliteit van een QR-code controleren

Een QR-code kan op je scherm prima werken en klein gedrukt toch niet meer scannen. Het profiel `full` test formaat, onscherpte, contrast, perspectief, draaiing, licht, witrand en de reserve van de foutcorrectie. Je krijgt een score van 0 tot 100 met advies. In een script slaagt deze regel alleen als de poster minstens 70 haalt:

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| Profiel | Wanneer je het kiest |
|---|---|
| `full` | Standaard: zoekt het grondigst en geeft een kwaliteitsscore |
| `fast` | Sneller antwoord bij scherpe afbeeldingen |
| `frame` | Camerabeelden, zonder score |

De metingen volgen de lijn van ISO 15415 en vervangen geen certificering. [Hoe de score tot stand komt](../SCORING.md) lees je in het Engels.

## Welke codes hij leest

| Groep | Codetypes |
|---|---|
| QR-codes | QR Code, Micro QR, rechthoekige Micro QR (rMQR) |
| Andere 2D-codes | Data Matrix, Aztec, PDF417, MaxiCode |
| Winkel | EAN-13, EAN-8, UPC-A, UPC-E |
| Andere barcodes | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

Een Aztec-code die niet in het midden van de afbeelding staat, of een Aztec-code of PDF417 die erg scheef staat, kan worden gemist. Weet je niet hoe een code heet? De handleiding toont [elk type op een echt voorwerp](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) (in het Engels).

## Veelvoorkomende fouten

| Wat je ziet | Waarom | Wat je doet |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | Het bestand is een PDF, een HEIC-foto of een webpagina die als `.png` is opgeslagen | Zet het om naar PNG, JPEG, WebP of GIF |
| `exceeds limit`<br>`QRS-002` of `QRS-003` | Een zijde van de afbeelding is langer dan 10.000 pixels, of het geheel telt meer dan 64 miljoen pixels | Maak de afbeelding kleiner, of verhoog de limiet voor bestanden die je vertrouwt |
| `buffer length … does not match expected …`<br>`QRS-004` | Het camerabeeld is geen RGBA | Stuur precies `width * height * 4` bytes, in de volgorde RGBA |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | De namen van de types moeten gelijk zijn aan die in het rapport | Schrijf `qr_code`. De foutmelding noemt alle namen |
| Er ontbreken codes en `trace.budget_exhausted` staat op `true` | De tijdslimiet heeft het zoeken gestopt | Geef meer tijd: `--budget-ms 0`, in JavaScript `budgetMs: 0`, in Python `budget_ms=0` |

## Veelgestelde vragen

**Ik zie de code, waarom vindt de scanner hem niet?**<br>Meestal is de code te klein, onscherp, afgesneden of zonder witte rand gedrukt. Maak de foto opnieuw, dichterbij en recht van voren, en probeer het nog eens met `--budget-ms 0`. Acht oorzaken met afbeeldingen: [waarom een QR-code niet werkt](https://qrcode-ai-com.github.io/nl/qr-code-werkt-niet/).

**Kan hij meerdere codes uit één foto lezen?**<br>Ja. Eén scan zoekt naar alle types en geeft elke code met zijn plek. Verwacht je alleen bepaalde types, noem ze dan: `--formats ean13,code128`.

**En een QR-code die beschadigd is of achter een logo zit?**<br>Vaak wel, want de foutcorrectie vult het ontbrekende deel aan. Is er te veel bedekt, dan kan geen enkele lezer de tekst nog terughalen.

**Gaan mijn afbeeldingen naar het internet?**<br>Nee. De scanner draait in je eigen programma, maakt geen verbinding en verstuurt geen afbeeldingen. Alleen voor de installatie heb je een netwerk nodig.

**Hoe lees ik een QR-code in een PDF?**<br>Maak eerst van elke pagina een afbeelding, bijvoorbeeld met `pdftoppm -r 200 -png file.pdf page`, en lees daarna die afbeeldingen.

**Is hij gratis, ook in een commercieel product?**<br>Ja. Je hoeft alleen de licentieteksten uit het pakket te bewaren.

## QR Code AI

Deze engine is geschreven voor QR Code AI. Wil je nu meteen iets scannen, open dan de [QR-code scanner online](https://qrcode-ai.com/nl-NL/qr-code-scanner) of de [barcode scanner online](https://qrcode-ai.com/nl-NL/barcode-scanner). Beide werken met je camera, een bestand of een geplakte afbeelding, zonder account. Voor iPhone en Android zijn er de [QR-code scanner app](https://qrcode-ai.com/nl-NL/qr-code-scanner/app) en de [barcode scanner app](https://qrcode-ai.com/nl-NL/barcode-scanner/app): gratis, zonder reclame en ook zonder internet te gebruiken.

Dit project leest codes, het maakt ze niet. Daarvoor kun je een [QR-code maken](https://qrcode-ai.com/nl-NL/qr-code-maken) met je eigen logo en kleuren, of een [barcode maken](https://qrcode-ai.com/nl-NL/barcodegenerator) als EAN-13, UPC-A, Code 128 of Data Matrix. In de Nederlandse handleidingen lees je hoe je het [lezen van QR-codes](https://qrcode-ai.com/nl-NL/qr-code-scanner/integrations) en het [lezen van barcodes](https://qrcode-ai.com/nl-NL/barcode-scanner/integrations) toevoegt aan de programma’s die je al gebruikt. Al het andere vind je op [qrcode-ai.com](https://qrcode-ai.com/nl-NL).

## Documentatie, hulp en licentie

Er is ook een korte handleiding in het Nederlands: [een QR-code of barcode scannen vanaf een foto](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/nl).

De uitgebreide documentatie is in het Engels: de [handleiding met oefeningen](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), het [commando `qrscan`](../api/cli.mdx), de pagina’s over [Node.js](../api/node.mdx), de [browser](../api/wasm.mdx), [Python](https://qrcode-barcode-scanner.readthedocs.io/en/latest/) en [Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/), [alle velden van het rapport](../api/report.mdx) en de [vergelijking met andere lezers](../comparison.mdx).

Wil een code maar niet scannen? Open een [issue](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) met de foto en de versie die je gebruikt. Een beveiligingslek meld je volgens het [beveiligingsbeleid](../../SECURITY.md) (in het Engels).

De broncode van het project valt onder de [MIT-licentie](../../LICENSE), de pakketten met de engine onder `MIT AND Apache-2.0 AND ISC`. Je mag ze gebruiken, aanpassen en verder verspreiden, ook in betaalde producten, zolang je de licentieteksten bewaart. De [uitleg over de licenties](../../LICENSING.md) (in het Engels) behandelt elk pakket.

<sub>De namen en logo’s van talen en tools zijn van hun eigenaren. Ze staan hier alleen om de tool aan te duiden en betekenen geen samenwerking. De merken, het evenement en de prijzen op de afbeeldingen zijn verzonnen.</sub>
