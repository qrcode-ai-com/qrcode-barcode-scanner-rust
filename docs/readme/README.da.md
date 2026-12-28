<p align="center">
  <b>Dansk</b>&nbsp;· <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>Flere sprog</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/da-DK">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-da-dark.webp?v=9f424acd62b8">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-da-light.webp?v=a1236e875d87" alt="Én motor skrevet i Rust læser QR-koden på en koncertplakat, EAN-13-stregkoden på en sodavandsdåse og Aztec-koden på et boardingkort, til Rust, Node.js, browseren, Python, Go, PHP og kommandolinjen" width="100%">
    </picture>
  </a>
</p>

# Scan QR-kode og stregkode med open source

Scan QR-kode og stregkode på din egen computer eller i dit eget program med denne scanner, der er open source. Giv den et foto, et skærmbillede eller et billede fra et kamera, og få teksten, formatet og placeringen for hver QR-kode og hver stregkode. Den findes som kommandoen `qrscan` og som bibliotek til JavaScript, Python, Rust, .NET, Go, PHP, Swift, Kotlin og Flutter. Koderne læses på din egen enhed, og ingen billeder bliver sendt nogen steder hen.

[![Version](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=Version&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![MIT-licens](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=Licens)](../../LICENSING.md)

[Kom hurtigt i gang](#kom-hurtigt-i-gang) · [Eksempler](#eksempler-på-billeder) · [Installation](#installation) · [Kamera](#scan-med-kameraet) · [Formater](#understøttede-formater) · [Fejl](#almindelige-fejl) · [Spørgsmål](#ofte-stillede-spørgsmål)

## Det kan du bruge den til

- **Pakker og lager.** Ét foto af etiketten giver dig både pakkenummeret og varenummeret. Du skal ikke taste noget ind igen.
- **Varer på hylden.** Varens EAN-13-nummer eller en GS1 Data Matrix på en æske med GTIN, batchnummer og udløbsdato.
- **Billetter og boardingkort.** Teksten i QR-, Aztec- og PDF417-koder. Om billetten er gyldig, afgør dit eget system bagefter.
- **Plakater, menukort og emballage.** Tjek før trykningen, at en QR-kode med logo og farver stadig kan læses.
- **Skærmbilleder.** Få linket ud af en QR-kode på skærmen uden at finde telefonen frem.

## Kom hurtigt i gang

<p align="center">
  <a href="../assets/scenes/da/parcel.jpg"><img src="../assets/scenes/da/parcel.jpg" alt="En mosgrøn pakke mellem blåbær og tyttebær. På etiketten sidder en mørkerød QR-kode på lyserød bund og en lang stregkode nedenunder" width="100%"></a>
</p>

Etiketten på denne pakke med bær har én QR-kode og én stregkode. Installer `qrscan` med Homebrew på macOS eller Linux ([Windows og andre systemer](#kommandolinjen)), og læs så billedet:

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/da/parcel.jpg
qrscan parcel.jpg --plain
```

Én scanning giver begge koder: linket fra QR-koden og varenummeret fra stregkoden.

```text
qr_code	https://qrcode-ai.com/da-DK
code128	STOCK-4827
```

Her skriver `--plain` én linje for hver kode med format og tekst. Uden `--plain` skriver `qrscan parcel.jpg` hele rapporten som JSON med hver kodes placering på billedet, og `qrscan parcel.jpg --pretty` viser et letlæseligt overblik.

Vil du prøve uden at installere noget? Denne [demoside](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/da/) læser dine billeder direkte i browseren med den samme motor.

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/da/videoer/rust-laes-qr-koder-stregkoder-billede/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="Se scanneren i brug" width="640"></a>
</p>

**[Se scanneren i brug](https://qrcode-ai-com.github.io/da/videoer/rust-laes-qr-koder-stregkoder-billede/)**<br>
Filmen går langsomt ind i én scanning: firkanterne, hjørnerne, bogstaverne, og hvad der sker, når der drypper kirsebærsaft på koden. Med undertekster.<!-- /qrcode-ai-readme-film:v1 -->

## Eksempler på billeder

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/da/market.jpg"><img src="../assets/scenes/da/market.jpg" alt="Et markedsbord set ovenfra: jordbær, dild, nye kartofler, tre etiketter og en bon med fem trykte koder i alt" width="100%"></a>
      <p><b>Flere koder på én gang</b><br>Tre etiketter og en bon, fem koder, fem formater:</p>
      <p>QR-kode: <code>https://qrcode-ai.com/da-DK</code><br>EAN-13: <code>2400612002405</code><br>Data Matrix: <code>KASSE-07</code><br>Code 128: <code>48120612</code><br>Aztec: <code>DKK 150</code>, altså 150 kroner</p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="En falmet plakat på en lilla væg: der er kun lys lilla tilbage af QR-koden på den cremefarvede bund" width="100%"></a>
      <p><b>En falmet kode</b><br>Plakaten har hængt i solen i flere måneder. Farven er falmet, og QR-koden kan stadig læses, men scoren er faldet til 55 ud af 100. <a href="../assets/samples/poster-clear.jpg">Som ny</a> fik plakaten 92.</p>
      <p>QR-kode: <code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="En dåse blodappelsinsodavand med en tegnet ræv og en skarpt trykt stregkode på siden" width="100%"></a>
      <p><b>En tydelig stregkode</b><br>En sodavandsdåse, præcis som ved kassen. Scanneren læser alle tretten cifre:</p>
      <p>EAN-13: <code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="En kop kaffe og en croissant på et solbeskinnet cafébord, uden nogen kode i billedet" width="100%"></a>
      <p><b>Ingen kode</b><br>En kop kaffe, en croissant og intet at scanne. Listen <code>detections</code> er tom, og <code>qrscan</code> slutter med afslutningskoden <code>1</code>. Det er et svar, ikke en fejl.</p>
    </td>
  </tr>
</table>

Vil du selv læse billedet fra markedet, så fjern tidsgrænsen med `--budget-ms 0`:

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/da/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

De otte [eksempelbilleder](../assets/scenes/README.md) og den nøjagtige tekst i hver kode ligger i kodearkivet (på engelsk).

## Installation

Alle pakker bruger den samme motor, og rapporten er bygget ens op overalt. Den udgivne version er 0.16.0. Pakkernes sider og butikkerne med udvidelser er for det meste på engelsk.

### Kommandolinjen

På macOS og Linux installerer du kommandoen fra [Homebrew-arkivet](https://github.com/qrcode-ai-com/homebrew-tap) med `brew install qrcode-ai-com/tap/qrscan`. På Windows bruger du [Scoop-arkivet](https://github.com/qrcode-ai-com/scoop-bucket):

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

Der er også pakker til Debian, Ubuntu, Fedora, Arch Linux, Nix og Termux. Kommandoen til hvert system står på [installationssiden](https://qrcode-ai-com.github.io/da/installer-qr-kode-scanner/).

### JavaScript

Der er én pakke [til Node.js](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) og én [til browseren](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm), som bygger på WebAssembly:

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

Sådan læser du billedet af pakken med Node.js:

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

På en webside er `file` den fil, den besøgende vælger. Filen forlader aldrig vedkommendes browser:

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

[Pakken på PyPI](https://pypi.org/project/qrcode-barcode-scanner/) installeres med `pip`:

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

Selve motoren er et [bibliotek på crates.io](https://crates.io/crates/qrcode-barcode-scanner):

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

Det [offentlige image](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) læser et foto fra den aktuelle mappe uden netværk på Linux med AMD64 eller ARM64:

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### Mobilapps og andre sprog

| Platform | Installation |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android i Kotlin<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS og macOS i Swift<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C# og .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

Pakkerne til Go og PHP kører kommandoen `qrscan`, så installer den først. Til Android tilføjer du arkivet `https://jitpack.io` i Gradle. Hvilke systemer pakkerne til Flutter, Android og iOS er afprøvet på, står i [guiden til valg af pakke](../guides/choosing-a-surface.mdx) (på engelsk).

Vil du hellere gå ud fra dit programmeringssprog? De danske sider om [SDK til QR-koder](https://qrcode-ai.com/da-DK/qr-kode-scanner/sdk) og [SDK til stregkoder](https://qrcode-ai.com/da-DK/stregkodescanner/sdk) gennemgår pakkerne én for én med et første kodeeksempel.

### Editorer, browser og automatisering

| Hvor | Det kan du |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner), og [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) til lignende editorer | Højreklikke på et billede i projektet og se teksten i hver kode<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/en-US/firefox/addon/qr-code-barcode-scanner/) (på engelsk)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | Læse en QR-kode eller stregkode fra en webside, et skærmbillede eller en fil |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | Indsætte teksten fra koderne i et billede fra din boks i en note |
| [WordPress](https://da.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | Sætte en scanner ind på en side med en blok eller en shortcode |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | Tilføje et scannermodul på webstedets sider |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | Stoppe en udgivelse, når en forventet kode mangler på et billede i kodearkivet |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | Læse billeder i et workflow på din egen server. Installeres fra menuen community nodes:<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | Læse de billeder, der passerer gennem et flow<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | Højreklikke på et billede ved siden af dine notebooks<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [Kodeagenter](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | En AI-agent læser koderne på et billede i projektet via en MCP-server<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

[Den fulde liste](../../distribution/README.md) (på engelsk) viser status for hver pakke og hver udvidelse.

## Scan med kameraet

På en webside starter WebAssembly-pakken kameraet, vælger det bageste på en telefon og læser billede for billede:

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

Funktionerne `showCodes` og `showMessage` skriver du selv. Browseren åbner kun kameraet på en HTTPS-side eller på `localhost`, og først når den besøgende har sagt ja. Et link, der er læst, åbner aldrig af sig selv. [Browserguiden](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (på engelsk) viser også, hvordan du tegner en ramme om hver kode i billedet.

## Tjek kvaliteten af en QR-kode

En QR-kode, der kan læses på skærmen, kan være umulig at læse, når den trykkes i lille format. Profilen `full` sætter koden på prøve: størrelse, uskarphed, kontrast, perspektiv, rotation, lys, hvid margen og reserven til fejlretning. Du får en score fra 0 til 100 og et par gode råd. I et script lykkes denne linje kun, hvis plakaten får mindst 70:

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| Profil | Hvornår du vælger den |
|---|---|
| `full` | Standard: den grundigste søgning, med kvalitetsscore |
| `fast` | Hurtigere svar til skarpe billeder |
| `frame` | Billeder fra et kamera, uden score |

Målingerne følger principperne i standarden ISO 15415 og erstatter ikke en certificering. [Beregningen af scoren](../SCORING.md) er forklaret på engelsk.

## Understøttede formater

| Gruppe | Formater |
|---|---|
| QR-koder | QR Code, Micro QR, rektangulær Micro QR (rMQR) |
| Andre 2D-koder | Data Matrix, Aztec, PDF417, MaxiCode |
| Detailhandel | EAN-13, EAN-8, UPC-A, UPC-E |
| Andre stregkoder | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

En Aztec-kode uden for midten af billedet, eller en meget skrå Aztec- eller PDF417-kode, kan blive overset. Ved du ikke, hvad koden foran dig hedder? Guiden viser [hvert format på en rigtig genstand](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) (på engelsk).

## Almindelige fejl

| Det ser du | Hvorfor | Det gør du |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | Filen er en PDF, et HEIC-foto eller en webside gemt som `.png` | Konverter den til PNG, JPEG, WebP eller GIF |
| `exceeds limit`<br>`QRS-002` eller `QRS-003` | En af billedets sider er over 10.000 pixel, eller hele billedet er over 64 millioner pixel | Gør billedet mindre, eller hæv grænsen for filer, du stoler på |
| `buffer length … does not match expected …`<br>`QRS-004` | Kamerabilledet er ikke i RGBA | Send præcis `width * height * 4` byte i rækkefølgen RGBA |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | Formaternes navne skal være som i rapporten | Skriv `qr_code`. Fejlmeddelelsen viser alle navnene |
| Der mangler koder, og `trace.budget_exhausted` er `true` | Tidsgrænsen standsede søgningen | Giv den mere tid: `--budget-ms 0`, i JavaScript `budgetMs: 0`, i Python `budget_ms=0` |

## Ofte stillede spørgsmål

**Jeg kan se koden, så hvorfor bliver den ikke fundet?**<br>Som regel er koden for lille, uskarp, skåret af eller trykt uden hvid margen. Tag fotoet igen tættere på og lige forfra, og prøv med `--budget-ms 0`. Otte årsager med billeder: [derfor virker en QR-kode ikke](https://qrcode-ai-com.github.io/da/qr-kode-virker-ikke/).

**Kan den læse flere koder på ét foto?**<br>Ja. Én scanning leder efter alle formater og giver hver kode med dens placering. Forventer du kun bestemte formater, så nævn dem: `--formats ean13,code128`.

**Hvad med en QR-kode, der er beskadiget eller dækket af et logo?**<br>Den kan ofte læses alligevel, fordi fejlretningen udfylder det, der mangler. Er en for stor del dækket, kan ingen scanner finde teksten igen.

**Bliver mine billeder sendt ud på internettet?**<br>Nej. Scanneren kører inde i dit program, åbner ingen forbindelser og sender ingen billeder. Du skal kun bruge netværk til installationen.

**Hvordan læser jeg en QR-kode i en PDF?**<br>Lav først hver side om til et billede, for eksempel med `pdftoppm -r 200 -png file.pdf page`, og læs så billederne.

**Er den gratis, også i et kommercielt produkt?**<br>Ja. Du skal bare beholde de licenstekster, der følger med pakken.

## QR Code AI

Motoren blev skrevet til QR Code AI. Vil du scanne noget med det samme, så åbn [QR-kodescanneren online](https://qrcode-ai.com/da-DK/qr-kode-scanner) eller [stregkodescanneren online](https://qrcode-ai.com/da-DK/stregkodescanner). Begge virker med kamera, en fil eller et indsat billede, og uden konto. Til iPhone og Android er der en [app, der scanner QR-koder](https://qrcode-ai.com/da-DK/qr-kode-scanner/app), og en [app, der scanner stregkoder](https://qrcode-ai.com/da-DK/stregkodescanner/app). De er gratis, uden reklamer, og virker også uden internet.

Dette projekt læser koder, det laver dem ikke. Til det kan du [lave en QR-kode](https://qrcode-ai.com/da-DK/lav-qr-kode) med dit eget logo og dine egne farver eller bruge [stregkodegeneratoren](https://qrcode-ai.com/da-DK/stregkodegenerator) til EAN-13, UPC-A, Code 128 eller Data Matrix. Danske vejledninger viser, hvordan du føjer [læsning af QR-koder](https://qrcode-ai.com/da-DK/qr-kode-scanner/integrations) og [læsning af stregkoder](https://qrcode-ai.com/da-DK/stregkodescanner/integrations) til de værktøjer, du allerede bruger. Alt det andet finder du på [qrcode-ai.com](https://qrcode-ai.com/da-DK).

## Dokumentation, hjælp og licens

Der er også en kort guide på dansk: [scan en QR-kode eller stregkode fra et billede](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/da).

Den detaljerede dokumentation er på engelsk: [guiden med øvelser](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), [kommandoen `qrscan`](../api/cli.mdx), siderne om [Node.js](../api/node.mdx), [browseren](../api/wasm.mdx), [Python](https://qrcode-barcode-scanner.readthedocs.io/en/latest/) og [Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/), [rapporten felt for felt](../api/report.mdx) og [sammenligningen med andre scannere](../comparison.mdx).

Har du en kode, der ikke kan læses? Opret en [sag](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) med fotoet og den version, du bruger. Sikkerhedshuller rapporteres efter [sikkerhedspolitikken](../../SECURITY.md) (på engelsk).

Projektets kode er under [MIT-licensen](../../LICENSE), og de pakker, der indeholder motoren, er under `MIT AND Apache-2.0 AND ISC`. Du må bruge, ændre og videregive dem, også i et betalt produkt, så længe du beholder licensteksterne. [Licensguiden](../../LICENSING.md) (på engelsk) gennemgår hver pakke.

<sub>Navne og logoer på sprog og værktøjer tilhører deres ejere. Her viser de kun, hvilket værktøj det drejer sig om, og de betyder ikke, at der er et partnerskab. Mærkerne, arrangementet og priserne på billederne er opdigtede.</sub>
