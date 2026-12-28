<p align="center">
  <b>Svenska</b>&nbsp;· <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>Fler språk</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/sv-SE">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-sv-dark.webp?v=241e16e9cf6b">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-sv-light.webp?v=b6aeb15305ee" alt="En enda motor, skriven i Rust, läser QR-koden på en konsertaffisch, EAN-13-streckkoden på en läskburk och Aztec-koden på ett boardingkort, för Rust, Node.js, webbläsaren, Python, Go, PHP och kommandoraden" width="100%">
    </picture>
  </a>
</p>

# Skanna QR-kod och streckkod med öppen källkod

Skanna QR-kod och streckkod på din egen dator eller i ditt eget program med den här skannern, som har öppen källkod. Ge den ett foto, en skärmbild eller bilden från en kamera, så får du text, format och läge för varje QR-kod och varje streckkod. Den finns som kommandot `qrscan` och som bibliotek för JavaScript, Python, Rust, .NET, Go, PHP, Swift, Kotlin och Flutter. Koderna läses på din egen enhet och ingen bild skickas någonstans.

[![Version](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=Version&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![MIT-licens](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=Licens)](../../LICENSING.md)

[Kom igång snabbt](#kom-igång-snabbt) · [Exempel](#exempel-på-bilder) · [Installation](#installation) · [Kamera](#skanna-med-kameran) · [Format](#format-som-stöds) · [Fel](#vanliga-fel) · [Frågor](#vanliga-frågor)

## Det här kan du använda den till

- **Paket och lager.** Ett foto av etiketten ger dig kollinumret och artikelkoden. Du slipper skriva av något.
- **Varor på hyllan.** Läs en produkts EAN-13-nummer, eller en GS1 Data Matrix på en förpackning med GTIN, batchnummer och utgångsdatum.
- **Biljetter och boardingkort.** Texten i en QR-kod, en Aztec-kod eller en PDF417. Om biljetten gäller avgör sedan ditt eget system.
- **Affischer, menyer och förpackningar.** Kontrollera före tryck att en QR-kod med logotyp och färger fortfarande går att läsa.
- **Skärmbilder.** Hämta länken ur en QR-kod på skärmen utan att ta fram mobilen.

## Kom igång snabbt

<p align="center">
  <a href="../assets/scenes/sv/parcel.jpg"><img src="../assets/scenes/sv/parcel.jpg" alt="Ett violett paket bland plommon och honung. På etiketten sitter en mörkt vinröd QR-kod på rosa botten och under den en lång streckkod" width="100%"></a>
</p>

Etiketten på det här paketet med plommon och honung har en QR-kod och en streckkod. Installera `qrscan` med Homebrew på macOS eller Linux ([Windows och andra system](#kommandoraden)) och läs sedan bilden:

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/sv/parcel.jpg
qrscan parcel.jpg --plain
```

En enda skanning ger båda koderna: länken i QR-koden och artikelkoden i streckkoden.

```text
qr_code	https://qrcode-ai.com/sv-SE
code128	STOCK-4827
```

Här skriver `--plain` en rad för varje kod, med kodens format och text. Utan `--plain` skriver `qrscan parcel.jpg` hela rapporten som JSON, med läget för varje kod i bilden. Med `qrscan parcel.jpg --pretty` får du en sammanfattning som är lätt att läsa.

Vill du prova utan att installera något? Den här [demosidan](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/sv/) läser dina bilder i webbläsaren med samma motor.

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/sv/videor/rust-las-qr-koder-streckkoder-bild/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="Se läsaren i arbete" width="640"></a>
</p>

**[Se läsaren i arbete](https://qrcode-ai-com.github.io/sv/videor/rust-las-qr-koder-streckkoder-bild/)**<br>
Filmen går långsamt in i en enda skanning: rutorna, hörnen, bokstäverna och vad som händer när det droppar körsbärssaft på koden. Med undertexter.<!-- /qrcode-ai-readme-film:v1 -->

## Exempel på bilder

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/sv/market.jpg"><img src="../assets/scenes/sv/market.jpg" alt="Ett marknadsstånd sett uppifrån: körsbär, vit sparris, dill, tre etiketter och ett kvitto, med sammanlagt fem tryckta koder" width="100%"></a>
      <p><b>Flera koder på en gång</b><br>Tre etiketter och ett kvitto, fem koder, fem format:</p>
      <p>QR-kod: <code>https://qrcode-ai.com/sv-SE</code><br>EAN-13: <code>2400612002405</code><br>Data Matrix: <code>BACK-07</code><br>Code 128: <code>48120612</code><br>Aztec: <code>BETALT 204,00</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="En blekt affisch på en lila vägg: av QR-koden återstår bara ljuslila på gräddvit botten" width="100%"></a>
      <p><b>En blekt kod</b><br>En affisch efter flera månader i solen. Färgen har bleknat. QR-koden går fortfarande att läsa, men poängen har sjunkit till 55 av 100. När affischen <a href="../assets/samples/poster-clear.jpg">var ny</a> fick den 92.</p>
      <p>QR-kod: <code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="En burk blodapelsinläsk med en tecknad räv och en skarpt tryckt streckkod på sidan" width="100%"></a>
      <p><b>En skarp streckkod</b><br>En läskburk, precis som i kassan. Skannern läser alla tretton siffrorna:</p>
      <p>EAN-13: <code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="En kopp kaffe och en croissant på ett kafébord i solen, utan någon kod i bilden" width="100%"></a>
      <p><b>Ingen kod</b><br>Kaffe, en croissant och ingenting att läsa. Listan <code>detections</code> är tom och <code>qrscan</code> avslutas med returkoden <code>1</code>. Det är ett svar, inte ett haveri.</p>
    </td>
  </tr>
</table>

Vill du läsa bilden från marknaden själv tar du bort tidsgränsen med `--budget-ms 0`:

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/sv/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

De åtta [exempelbilderna](../assets/scenes/README.md) och den exakta texten i varje kod finns i kodförrådet (på engelska).

## Installation

Alla paket använder samma motor, och rapporten ser likadan ut överallt. Versionen som finns att hämta är 0.16.0. Paketens sidor och tilläggsbutikerna är mestadels på engelska.

### Kommandoraden

På macOS och Linux installerar du kommandot från [Homebrew-förrådet](https://github.com/qrcode-ai-com/homebrew-tap) med `brew install qrcode-ai-com/tap/qrscan`. På Windows använder du [Scoop-förrådet](https://github.com/qrcode-ai-com/scoop-bucket):

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

Det finns även paket för Debian, Ubuntu, Fedora, Arch Linux, Nix och Termux. Kommandot för varje system står på [installationssidan](https://qrcode-ai-com.github.io/sv/installera-qr-kod-lasare/).

### JavaScript

Det finns ett paket [för Node.js](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) och ett annat [för webbläsaren](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm), som bygger på WebAssembly:

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

Så läser du bilden av paketet med Node.js:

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

På en webbsida är `file` den fil som besökaren väljer. Den lämnar aldrig besökarens webbläsare:

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

[Paketet på PyPI](https://pypi.org/project/qrcode-barcode-scanner/) installeras med `pip`:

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

Själva motorn är ett [bibliotek på crates.io](https://crates.io/crates/qrcode-barcode-scanner):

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

Den [publika avbildningen](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) läser ett foto i mappen du står i, utan nätverk, på Linux för AMD64 och ARM64:

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### Mobilappar och andra språk

| För | Installation |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android, med Kotlin<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS och macOS, med Swift<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C# och .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

Paketen för Go och PHP kör kommandot `qrscan`, så installera det först. För Android lägger du till förrådet `https://jitpack.io` i Gradle. Vilka system paketen för Flutter, Android och iOS har testats på står i [guiden för val av paket](../guides/choosing-a-surface.mdx) (på engelska).

Vill du hellre utgå från ditt programspråk? De svenska sidorna om [SDK:t för QR-koder](https://qrcode-ai.com/sv-SE/qr-kodl%C3%A4sare/sdk) och [SDK:t för streckkoder](https://qrcode-ai.com/sv-SE/streckkodsl%C3%A4sare/sdk) går igenom varje paket och visar ett första kodexempel.

### Redigerare, webbläsare och automatisering

| Var | Vad du kan göra |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner), och [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) för liknande redigerare | Högerklicka på en bild i projektet så visas texten i varje kod<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/sv-SE/firefox/addon/qr-code-barcode-scanner/)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | Läs en QR-kod eller streckkod på en webbsida, i en skärmbild eller i en fil |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | Infoga texten från koderna i en bild i ditt valv direkt i anteckningen |
| [WordPress](https://sv.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | Lägg en skanner på en sida på din webbplats, med ett block eller en kortkod |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | Lägg till en skannermodul på webbplatsens sidor |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | Stoppa en release om en förväntad kod saknas i en bild i kodförrådet |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | Läs bilder i ett arbetsflöde på din egen server. Installera från menyn community nodes:<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | Läs bilderna som passerar genom ett flöde<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | Högerklicka på en bild som ligger bredvid dina notebooks<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [Kodagenter](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | Låt en AI-agent läsa koderna i en av projektets bilder via en MCP-server<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

I [den fullständiga listan](../../distribution/README.md) (på engelska) ser du läget för varje paket och tillägg.

## Skanna med kameran

På en webbsida öppnar WebAssembly-paketet kameran, väljer mobilens bakre kamera och läser bilden ruta för ruta:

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

`showCodes` och `showMessage` är funktioner som du skriver själv. Webbläsaren öppnar bara kameran på en HTTPS-sida eller på `localhost`, och först när besökaren har sagt ja. En avläst länk öppnas aldrig av sig själv. [Guiden för webbläsaren](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (på engelska) visar också hur du ritar en ram runt varje kod i bilden.

## Kontrollera kvaliteten på en QR-kod

En QR-kod som fungerar på skärmen kan sluta fungera när den trycks i litet format. Profilen `full` prövar storlek, oskärpa, kontrast, perspektiv, rotation, ljus, vit marginal och hur mycket felkorrigering som finns kvar. Du får en poäng från 0 till 100 och råd om vad som kan bli bättre. I ett skript lyckas den här raden bara om affischen får minst 70:

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| Profil | När du väljer den |
|---|---|
| `full` | Standard: letar noggrannast och ger en kvalitetspoäng |
| `fast` | Snabbare svar när bilden är skarp |
| `frame` | Bilder från kameran, utan poäng |

Mätningarna följer tankarna i ISO 15415 och ersätter ingen certifiering. [Hur poängen räknas ut](../SCORING.md) förklaras på engelska.

## Format som stöds

| Grupp | Format |
|---|---|
| QR-koder | QR Code, Micro QR, rektangulär Micro QR (rMQR) |
| Andra 2D-koder | Data Matrix, Aztec, PDF417, MaxiCode |
| Handel | EAN-13, EAN-8, UPC-A, UPC-E |
| Andra streckkoder | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

En Aztec-kod som inte ligger mitt i bilden, eller en Aztec-kod eller PDF417 som lutar mycket, kan missas. Osäker på vad en kod heter? Guiden visar [varje format på ett riktigt föremål](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) (på engelska).

## Vanliga fel

| Det du ser | Varför | Gör så här |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | Filen är en PDF, ett HEIC-foto eller en webbsida som sparats som `.png` | Spara om den som PNG, JPEG, WebP eller GIF |
| `exceeds limit`<br>`QRS-002` eller `QRS-003` | En sida av bilden är längre än 10&nbsp;000 pixlar, eller så har hela bilden fler än 64&nbsp;miljoner pixlar | Förminska bilden, eller höj gränsen för filer du litar på |
| `buffer length … does not match expected …`<br>`QRS-004` | Bilden från kameran är inte i RGBA | Skicka exakt `width * height * 4` byte i ordningen RGBA |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | Formatnamnen måste vara desamma som i rapporten | Skriv `qr_code`. Felmeddelandet räknar upp alla namn |
| Koder saknas och `trace.budget_exhausted` är `true` | Tidsgränsen avbröt sökningen | Ge den mer tid: `--budget-ms 0`, i JavaScript `budgetMs: 0`, i Python `budget_ms=0` |

## Vanliga frågor

**Jag ser ju koden, varför hittas den inte?**<br>Oftast är koden för liten, suddig, beskuren eller tryckt utan vit marginal. Ta om fotot närmare och rakt framifrån, och prova igen med `--budget-ms 0`. Åtta orsaker med bilder: [därför går det inte att skanna en QR-kod](https://qrcode-ai-com.github.io/sv/kan-inte-skanna-qr-kod/).

**Kan den läsa flera koder i ett och samma foto?**<br>Ja. En skanning letar efter alla format och ger varje kod med dess läge. Väntar du dig bara vissa format anger du deras namn: `--formats ean13,code128`.

**En QR-kod som är skadad eller täckt av en logotyp då?**<br>Det går oftast bra, eftersom felkorrigeringen fyller i det som saknas. Är för mycket täckt kan ingen läsare få tillbaka texten.

**Skickas mina bilder ut på internet?**<br>Nej. Skannern körs i ditt eget program, öppnar ingen anslutning och skickar inga bilder. Nätverk behövs bara vid installationen.

**Hur läser jag en QR-kod i en PDF?**<br>Gör först om varje sida till en bild, till exempel med `pdftoppm -r 200 -png file.pdf page`, och läs sedan bilderna.

**Är den gratis, även i en kommersiell produkt?**<br>Ja. Du behöver bara behålla licenstexterna som följer med paketet.

## QR Code AI

Motorn är skriven för QR Code AI. Vill du skanna något direkt öppnar du vår [QR-kodläsare online](https://qrcode-ai.com/sv-SE/qr-kodl%C3%A4sare) eller [streckkodsläsare online](https://qrcode-ai.com/sv-SE/streckkodsl%C3%A4sare). Båda fungerar med kameran, en fil eller en inklistrad bild, utan konto. Till iPhone och Android finns [appen som läser QR-koder](https://qrcode-ai.com/sv-SE/qr-kodl%C3%A4sare/app) och [appen som läser streckkoder](https://qrcode-ai.com/sv-SE/streckkodsl%C3%A4sare/app). De är gratis, utan reklam, och fungerar även utan internet.

Det här projektet läser koder men skapar dem inte. För det kan du [skapa en QR-kod](https://qrcode-ai.com/sv-SE/skapa-qr-kod) med egen logotyp och egna färger, eller [skapa en streckkod](https://qrcode-ai.com/sv-SE/skapa-streckkod) som EAN-13, UPC-A, Code 128 eller Data Matrix. De svenska guiderna visar hur du lägger till [läsning av QR-koder](https://qrcode-ai.com/sv-SE/qr-kodl%C3%A4sare/integrations) och [läsning av streckkoder](https://qrcode-ai.com/sv-SE/streckkodsl%C3%A4sare/integrations) i programmen du redan använder. Allt annat finns på [qrcode-ai.com](https://qrcode-ai.com/sv-SE).

## Dokumentation, hjälp och licens

Det finns en kort guide på svenska: [skanna en QR-kod eller streckkod från ett foto](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/sv).

Den utförliga dokumentationen är på engelska: [guiden med övningar](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), [kommandot `qrscan`](../api/cli.mdx), sidorna om [Node.js](../api/node.mdx), [webbläsaren](../api/wasm.mdx), [Python](https://qrcode-barcode-scanner.readthedocs.io/en/latest/) och [Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/), [alla fält i rapporten](../api/report.mdx) och [jämförelsen med andra läsare](../comparison.mdx).

Har du en kod som inte går att läsa? Öppna ett [ärende](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) med fotot och den version du använder. Säkerhetshål rapporterar du enligt [säkerhetspolicyn](../../SECURITY.md) (på engelska).

Projektets källkod har [MIT-licens](../../LICENSE), och paketen som innehåller motorn har `MIT AND Apache-2.0 AND ISC`. Du får använda, ändra och sprida dem vidare, även i produkter som kostar pengar, så länge licenstexterna följer med. [Licensguiden](../../LICENSING.md) (på engelska) går igenom varje paket.

<sub>Namn och logotyper för språk och verktyg tillhör sina ägare. De används bara för att peka ut verktyget och betyder inte att det finns något samarbete. Varumärken, evenemang och priser på bilderna är påhittade.</sub>
