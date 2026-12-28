<p align="center">
  <b>Norsk&nbsp;bokmål</b>&nbsp;· <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>Flere språk</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/no-NO">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-nb-dark.webp?v=d00ac33823a4">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-nb-light.webp?v=251f96ed8512" alt="Én motor skrevet i Rust leser QR-koden på en konsertplakat, EAN-13-strekkoden på en brusboks og Aztec-koden på et boardingkort, for Rust, Node.js, nettleseren, Python, Go, PHP og kommandolinjen" width="100%">
    </picture>
  </a>
</p>

# Strekkodeleser og QR-kodeskanner med åpen kildekode

Denne strekkodeleseren har åpen kildekode, leser også QR-koder og kjører på din egen maskin eller inne i ditt eget program. Gi den et foto, et skjermbilde eller et bilde fra et kamera, og få teksten, formatet og plasseringen til hver QR-kode og hver strekkode. Du bruker den som kommandoen `qrscan` eller som bibliotek for JavaScript, Python, Rust, .NET, Go, PHP, Swift, Kotlin og Flutter. Kodene leses på din egen enhet, og ingen bilder blir sendt noe sted.

[![Versjon](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=Versjon&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![MIT-lisens](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=Lisens)](../../LICENSING.md)

[Kom i gang](#kom-i-gang) · [Eksempler](#eksempler-på-bilder) · [Installasjon](#installasjon) · [Kamera](#skanning-med-kamera) · [Formater](#formater-som-støttes) · [Feil](#vanlige-feil) · [Spørsmål](#vanlige-spørsmål)

## Dette kan du bruke den til

- **Pakker og lager.** Ett foto av etiketten gir deg både pakkenummeret og varenummeret. Du slipper å taste inn noe på nytt.
- **Varer i hylla.** EAN-13-nummeret til en vare eller en GS1 Data Matrix på en eske med GTIN, partinummer og utløpsdato.
- **Billetter og boardingkort.** Teksten i QR-, Aztec- og PDF417-koder. Om billetten er gyldig, avgjør ditt eget system etterpå.
- **Plakater, menyer og emballasje.** Sjekk før trykking at en QR-kode med logo og farger fortsatt kan leses.
- **Skjermbilder.** Hent lenken fra en QR-kode på skjermen uten å ta frem telefonen.

## Kom i gang

<p align="center">
  <a href="../assets/scenes/nb/parcel.jpg"><img src="../assets/scenes/nb/parcel.jpg" alt="En mosegrønn pakke mellom blåbær og tyttebær. På etiketten er det en mørkeblå QR-kode på lyseblå bakgrunn og en lang strekkode under" width="100%"></a>
</p>

Etiketten på denne pakken med bær har én QR-kode og én strekkode. Installer `qrscan` med Homebrew på macOS eller Linux ([Windows og andre systemer](#kommandolinjen)), og les så bildet:

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/nb/parcel.jpg
qrscan parcel.jpg --plain
```

Én skanning gir begge kodene: lenken fra QR-koden og varenummeret fra strekkoden.

```text
qr_code	https://qrcode-ai.com/no-NO
code128	STOCK-4827
```

Her skriver `--plain` én linje for hver kode, med format og tekst. Uten `--plain` skriver `qrscan parcel.jpg` hele rapporten som JSON, med plasseringen til hver kode i bildet, og `qrscan parcel.jpg --pretty` viser et lettlest sammendrag.

Vil du prøve uten å installere noe? Denne [demosiden](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/nb/) leser bildene dine rett i nettleseren med den samme motoren.

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/nb/videoer/rust-les-qr-koder-strekkoder-bilde/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="Se skanneren i bruk" width="640"></a>
</p>

**[Se skanneren i bruk](https://qrcode-ai-com.github.io/nb/videoer/rust-les-qr-koder-strekkoder-bilde/)**<br>
Filmen går sakte inn i én skanning: rutene, hjørnene, bokstavene og hva som skjer når det drypper kirsebærsaft på koden. Med undertekster.<!-- /qrcode-ai-readme-film:v1 -->

## Eksempler på bilder

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/nb/market.jpg"><img src="../assets/scenes/nb/market.jpg" alt="Et markedsbord sett ovenfra: jordbær, dill, nypoteter, tre etiketter og en kvittering, med fem trykte koder til sammen" width="100%"></a>
      <p><b>Flere koder på én gang</b><br>Tre etiketter og en kvittering, fem koder, fem formater:</p>
      <p>QR-kode: <code>https://qrcode-ai.com/no-NO</code><br>EAN-13: <code>2400612002405</code><br>Data Matrix: <code>KASSE-07</code><br>Code 128: <code>48120612</code><br>Aztec: <code>NOK 260</code>, altså 260 kroner</p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="En falmet plakat på en lilla vegg: av QR-koden er det bare lys lilla igjen på kremfarget bakgrunn" width="100%"></a>
      <p><b>En falmet kode</b><br>Plakaten har hengt i sola i flere måneder. Fargen har falmet, og QR-koden kan fortsatt leses, men poengsummen har falt til 55 av 100. <a href="../assets/samples/poster-clear.jpg">Som ny</a> fikk plakaten 92.</p>
      <p>QR-kode: <code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="En boks blodappelsinbrus med en tegnet rev og en skarpt trykt strekkode på siden" width="100%"></a>
      <p><b>En tydelig strekkode</b><br>En brusboks, akkurat som i kassa. Leseren får med seg alle tretten sifrene:</p>
      <p>EAN-13: <code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="En kopp kaffe og en croissant på et solfylt kafébord, uten noen kode i bildet" width="100%"></a>
      <p><b>Ingen kode</b><br>En kaffe, en croissant og ingenting å skanne. Listen <code>detections</code> er tom, og <code>qrscan</code> avslutter med avslutningskoden <code>1</code>. Det er et svar, ikke en feil.</p>
    </td>
  </tr>
</table>

Vil du lese markedsbildet selv, fjerner du tidsgrensen med `--budget-ms 0`:

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/nb/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

De åtte [eksempelbildene](../assets/scenes/README.md) og den nøyaktige teksten i hver kode ligger i kodelageret (på engelsk).

## Installasjon

Alle pakkene bruker den samme motoren, og rapporten er bygd opp likt overalt. Den publiserte versjonen er 0.16.0. Sidene til pakkene og butikkene for utvidelser er stort sett på engelsk.

### Kommandolinjen

På macOS og Linux installerer du kommandoen fra [Homebrew-lageret](https://github.com/qrcode-ai-com/homebrew-tap) med `brew install qrcode-ai-com/tap/qrscan`. På Windows bruker du [Scoop-lageret](https://github.com/qrcode-ai-com/scoop-bucket):

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

Det finnes også pakker for Debian, Ubuntu, Fedora, Arch Linux, Nix og Termux. Kommandoen for hvert system står på [installasjonssiden](https://qrcode-ai-com.github.io/nb/installer-strekkodeleser/).

### JavaScript

Det er én pakke [for Node.js](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) og én [for nettleseren](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm), som bygger på WebAssembly:

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

Slik leser du bildet av pakken med Node.js:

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

På en nettside er `file` filen den besøkende velger. Filen forlater aldri nettleseren til vedkommende:

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

[PyPI-pakken](https://pypi.org/project/qrcode-barcode-scanner/) installeres med `pip`:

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

Det [offentlige imaget](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) leser et foto fra gjeldende mappe uten nettverk, på Linux med AMD64 eller ARM64:

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### Mobilapper og andre språk

| Plattform | Installasjon |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android, i Kotlin<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS og macOS, i Swift<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C# og .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

Pakkene for Go og PHP kjører kommandoen `qrscan`, så installer den først. For Android legger du til lageret `https://jitpack.io` i Gradle. Hvilke systemer pakkene for Flutter, Android og iOS er prøvd på, står i [veiledningen for valg av pakke](../guides/choosing-a-surface.mdx) (på engelsk).

Vil du heller ta utgangspunkt i programmeringsspråket ditt? De norske sidene om [SDK for QR-koder](https://qrcode-ai.com/no-NO/qr-kodeskanner/sdk) og [SDK for strekkoder](https://qrcode-ai.com/no-NO/strekkodeleser/sdk) går gjennom pakkene én for én, med et første kodeeksempel.

### Editorer, nettleser og automatisering

| Hvor | Dette kan du gjøre |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner), og [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) for lignende editorer | Høyreklikke på et bilde i prosjektet og se teksten i hver kode<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/nb-NO/firefox/addon/qr-code-barcode-scanner/)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | Lese en QR-kode eller strekkode fra en nettside, et skjermbilde eller en fil |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | Sette inn teksten fra kodene i et bilde fra hvelvet ditt i et notat |
| [WordPress](https://nb.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | Legge en skanner på en side med en blokk eller en kortkode |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | Legge en skannermodul på sidene til nettstedet |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | Stoppe en utgivelse når en forventet kode mangler på et bilde i kodelageret |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | Lese bilder i en arbeidsflyt på din egen server. Installeres fra menyen community nodes:<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | Lese bildene som går gjennom en flyt<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | Høyreklikke på et bilde ved siden av notatbøkene dine<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [Kodeagenter](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | En KI-agent leser kodene i et bilde fra prosjektet via en MCP-server<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

[Hele listen](../../distribution/README.md) (på engelsk) viser statusen til hver pakke og hver utvidelse.

## Skanning med kamera

På en nettside starter WebAssembly-pakken kameraet, velger det bakre på en telefon og leser bilde for bilde:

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

Funksjonene `showCodes` og `showMessage` skriver du selv. Nettleseren åpner bare kameraet på en HTTPS-side eller på `localhost`, og først når den besøkende har sagt ja. En lenke som er lest, åpnes aldri av seg selv. [Nettleserveiledningen](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (på engelsk) viser også hvordan du tegner en ramme rundt hver kode i bildet.

## Sjekk kvaliteten på en QR-kode

En QR-kode som kan leses på skjermen, kan være umulig å lese når den trykkes i liten størrelse. Profilen `full` setter koden på prøve: størrelse, uskarphet, kontrast, perspektiv, rotasjon, lys, hvit marg og reserven i feilrettingen. Du får en poengsum fra 0 til 100 og noen råd. I et skript lykkes denne linjen bare hvis plakaten får minst 70:

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| Profil | Når du velger den |
|---|---|
| `full` | Standard: det grundigste søket, med poengsum for kvalitet |
| `fast` | Raskere svar for skarpe bilder |
| `frame` | Bilder fra et kamera, uten poengsum |

Målingene følger prinsippene i standarden ISO 15415 og erstatter ikke en sertifisering. [Beregningen av poengsummen](../SCORING.md) er forklart på engelsk.

## Formater som støttes

| Gruppe | Formater |
|---|---|
| QR-koder | QR Code, Micro QR, rektangulær Micro QR (rMQR) |
| Andre 2D-koder | Data Matrix, Aztec, PDF417, MaxiCode |
| Varehandel | EAN-13, EAN-8, UPC-A, UPC-E |
| Andre strekkoder | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

En Aztec-kode utenfor midten av bildet, eller en svært skrå Aztec- eller PDF417-kode, kan bli oversett. Vet du ikke hva koden foran deg heter? Veiledningen viser [hvert format på en ekte gjenstand](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) (på engelsk).

## Vanlige feil

| Dette ser du | Hvorfor | Dette gjør du |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | Filen er en PDF, et HEIC-foto eller en nettside lagret som `.png` | Konverter den til PNG, JPEG, WebP eller GIF |
| `exceeds limit`<br>`QRS-002` eller `QRS-003` | En av sidene i bildet er over 10&nbsp;000 piksler, eller hele bildet er over 64 millioner piksler | Gjør bildet mindre, eller hev grensen for filer du stoler på |
| `buffer length … does not match expected …`<br>`QRS-004` | Kamerabildet er ikke i RGBA | Send nøyaktig `width * height * 4` byte i rekkefølgen RGBA |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | Navnene på formatene må være som i rapporten | Skriv `qr_code`. Feilmeldingen lister opp alle navnene |
| Det mangler koder, og `trace.budget_exhausted` er `true` | Tidsgrensen stoppet søket | Gi den mer tid: `--budget-ms 0`, i JavaScript `budgetMs: 0`, i Python `budget_ms=0` |

## Vanlige spørsmål

**Jeg ser koden, så hvorfor blir den ikke funnet?**<br>Som regel er koden for liten, uskarp, kuttet eller trykt uten hvit marg. Ta fotoet på nytt, nærmere og rett forfra, og prøv med `--budget-ms 0`. Åtte årsaker med bilder: [derfor får du ikke skannet en QR-kode](https://qrcode-ai-com.github.io/nb/far-ikke-skannet-qr-kode/).

**Kan den lese flere koder i ett foto?**<br>Ja. Én skanning leter etter alle formatene og gir deg hver kode med plasseringen. Venter du bare bestemte formater, kan du oppgi dem: `--formats ean13,code128`.

**Hva med en QR-kode som er skadet eller dekket av en logo?**<br>Den kan ofte leses likevel, fordi feilrettingen fyller ut det som mangler. Er en for stor del dekket, kan ingen skanner få teksten tilbake.

**Blir bildene mine sendt ut på internett?**<br>Nei. Skanneren kjører inne i programmet ditt, åpner ingen forbindelser og sender ingen bilder. Du trenger bare nettverk til installasjonen.

**Hvordan leser jeg en QR-kode i en PDF?**<br>Gjør først hver side om til et bilde, for eksempel med `pdftoppm -r 200 -png file.pdf page`, og les så bildene.

**Er den gratis, også i et kommersielt produkt?**<br>Ja. Du må bare ta vare på lisenstekstene som følger med pakken.

## QR Code AI

Motoren ble skrevet for QR Code AI. Vil du skanne noe med en gang, åpner du [QR-kodeskanneren på nett](https://qrcode-ai.com/no-NO/qr-kodeskanner) eller [strekkodeleseren på nett](https://qrcode-ai.com/no-NO/strekkodeleser). Begge virker med kamera, en fil eller et innlimt bilde, uten konto. For iPhone og Android finnes det en [app som skanner QR-koder](https://qrcode-ai.com/no-NO/qr-kodeskanner/app) og en [app som skanner strekkoder](https://qrcode-ai.com/no-NO/strekkodeleser/app). De er gratis, uten reklame, og virker også uten internett.

Dette prosjektet leser koder, det lager dem ikke. Til det kan du [lage en QR-kode](https://qrcode-ai.com/no-NO/lag-qr-kode) med din egen logo og dine egne farger, eller bruke [strekkodegeneratoren](https://qrcode-ai.com/no-NO/strekkodegenerator) for EAN-13, UPC-A, Code 128 eller Data Matrix. Norske veiledninger viser hvordan du legger til [lesing av QR-koder](https://qrcode-ai.com/no-NO/qr-kodeskanner/integrations) og [lesing av strekkoder](https://qrcode-ai.com/no-NO/strekkodeleser/integrations) i verktøyene du allerede bruker. Alt annet finner du på [qrcode-ai.com](https://qrcode-ai.com/no-NO).

## Dokumentasjon, hjelp og lisens

Det finnes også en kort veiledning på norsk: [skann en QR-kode eller strekkode fra et bilde](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/nb).

Den detaljerte dokumentasjonen er på engelsk: [veiledningen med øvelser](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), [kommandoen `qrscan`](../api/cli.mdx), sidene om [Node.js](../api/node.mdx), [nettleseren](../api/wasm.mdx), [Python](https://qrcode-barcode-scanner.readthedocs.io/en/latest/) og [Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/), [rapporten felt for felt](../api/report.mdx) og [sammenligningen med andre skannere](../comparison.mdx).

Har du en kode som ikke lar seg lese? Opprett en [sak](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) med fotoet og versjonen du bruker. Sikkerhetshull rapporteres etter [sikkerhetsreglene](../../SECURITY.md) (på engelsk).

Koden i prosjektet har [MIT-lisens](../../LICENSE), og pakkene som inneholder motoren, har `MIT AND Apache-2.0 AND ISC`. Du kan bruke, endre og dele dem, også i et betalt produkt, så lenge du tar vare på lisenstekstene. [Lisensveiledningen](../../LICENSING.md) (på engelsk) går gjennom hver pakke.

<sub>Navnene og logoene til språk og verktøy tilhører eierne sine. Her viser de bare hvilket verktøy det gjelder, og de betyr ikke at det finnes et partnerskap. Merkene, arrangementet og prisene i bildene er oppdiktet.</sub>
