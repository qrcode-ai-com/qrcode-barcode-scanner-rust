<p align="center">
  <b>Afrikaans</b>&nbsp;· <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>Meer tale</summary>
<p align="center">
  <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/af-ZA">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-af-dark.webp?v=80fc2feca4fa">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-af-light.webp?v=95433d55d41a" alt="Een enjin wat in Rust geskryf is, lees die QR-kode op 'n konsertplakkaat, die EAN-13-strepieskode op 'n koeldrankblikkie en die Aztec-kode op 'n instapkaart, vir Rust, Node.js, die blaaier, Python, Go, PHP en die opdragreël" width="100%">
    </picture>
  </a>
</p>

# QR-kode-skandeerder en strepieskodeleser, oopbron

Hierdie QR-kode-skandeerder is oopbron, lees ook strepieskodes en werk op jou eie rekenaar of binne jou eie program. Gee dit 'n foto, 'n skermskoot of 'n beeld van 'n kamera, en jy kry die teks, die formaat en die plek van elke QR-kode en elke strepieskode. Jy gebruik dit as die opdrag `qrscan` of as 'n biblioteek vir JavaScript, Python, Rust, .NET, Go, PHP, Swift, Kotlin en Flutter. Die kodes word op jou eie toestel gelees en geen beeld word êrens heen gestuur nie.

[![Weergawe](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=Weergawe&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![MIT-lisensie](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=Lisensie)](../../LICENSING.md)

[Vinnige begin](#vinnige-begin) · [Voorbeelde](#voorbeelde-op-prente) · [Installering](#installering) · [Kamera](#skandeer-met-die-kamera) · [Formate](#formate-wat-gelees-word) · [Foute](#algemene-foute) · [Vrae](#vrae-wat-dikwels-gevra-word)

## Waarvoor dit goed is

- **Pakkies en voorraad.** Een foto van die etiket gee jou die pakkienommer en die artikelkode. Jy hoef niks oor te tik nie.
- **Produkte op die rak.** Die EAN-13-nommer van 'n produk, of 'n GS1 Data Matrix op 'n boks, met GTIN, lotnommer en vervaldatum.
- **Kaartjies en instapkaarte.** Die teks in QR-, Aztec- en PDF417-kodes. Of die kaartjie geldig is, besluit jou eie stelsel daarna.
- **Plakkate, spyskaarte en verpakking.** Kyk voor die drukwerk of 'n QR-kode met 'n logo en kleure nog gelees kan word.
- **Skermskote.** Kry die skakel uit 'n QR-kode op die skerm sonder om jou foon uit te haal.

## Vinnige begin

<p align="center">
  <a href="../assets/scenes/af/parcel.jpg"><img src="../assets/scenes/af/parcel.jpg" alt="'n Donkerblou pakkie tussen nartjies en amandels. Op die etiket is daar 'n donkerrooi QR-kode op 'n ligte perskekleurige agtergrond, met 'n lang strepieskode daaronder" width="100%"></a>
</p>

Die etiket op hierdie pakkie nartjies het een QR-kode en een strepieskode. Installeer `qrscan` met Homebrew op macOS of Linux ([Windows en ander stelsels](#opdragreël)), en lees dan die prent:

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/af/parcel.jpg
qrscan parcel.jpg --plain
```

Een skandering gee albei kodes: die skakel uit die QR-kode en die artikelkode uit die strepieskode.

```text
qr_code	https://qrcode-ai.com/af-ZA
code128	STOCK-4827
```

Hier skryf `--plain` een reël vir elke kode, met die formaat en teks. Daarsonder skryf `qrscan parcel.jpg` die hele verslag as JSON, met die plek van elke kode op die prent, en `qrscan parcel.jpg --pretty` wys 'n opsomming wat maklik lees.

Wil jy dit probeer sonder om iets te installeer? Hierdie [demobladsy](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/af/) lees jou beelde reg in die blaaier, met dieselfde enjin.

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/af/videos/rust-lees-qr-kodes-strepieskodes/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="Kyk hoe die skandeerder werk" width="640"></a>
</p>

**[Kyk hoe die skandeerder werk](https://qrcode-ai-com.github.io/af/videos/rust-lees-qr-kodes-strepieskodes/)**<br>
Hierdie film gaan stadig binne-in een skandering in: die blokkies, die hoeke, die letters, en wat gebeur wanneer kersiesap op die kode val. Met onderskrifte.<!-- /qrcode-ai-readme-film:v1 -->

## Voorbeelde op prente

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/af/market.jpg"><img src="../assets/scenes/af/market.jpg" alt="'n Marktafel van bo gesien: nartjies, avokado's, beet, drie etikette en 'n kasstrokie, met altesaam vyf gedrukte kodes" width="100%"></a>
      <p><b>Verskeie kodes gelyk</b><br>Drie etikette en 'n kasstrokie, vyf kodes, vyf formate:</p>
      <p>QR-kode: <code>https://qrcode-ai.com/af-ZA</code><br>EAN-13: <code>2400612002405</code><br>Data Matrix: <code>KRAT-07</code><br>Code 128: <code>48120612</code><br>Aztec: <code>ZAR 160</code>, met ander woorde R160</p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="'n Verbleikte plakkaat teen 'n pers muur: net ligpers op 'n roomkleurige agtergrond het van die QR-kode oorgebly" width="100%"></a>
      <p><b>'n Verbleikte kode</b><br>Hierdie plakkaat het maande lank in die son gehang. Die ink het verbleik, die QR-kode kan nog gelees word, maar die punt het tot 55 uit 100 gedaal. <a href="../assets/samples/poster-clear.jpg">Toe dit nuut was</a>, het die plakkaat 92 gekry.</p>
      <p>QR-kode: <code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="'n Blikkie bloedlemoenkoeldrank met 'n getekende jakkals en 'n skerp gedrukte strepieskode aan die kant" width="100%"></a>
      <p><b>'n Duidelike strepieskode</b><br>'n Koeldrankblikkie, net soos by die betaalpunt. Die skandeerder lees al dertien syfers:</p>
      <p>EAN-13: <code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="'n Koppie koffie en 'n croissant op 'n sonnige kafeetafel, sonder enige kode in die beeld" width="100%"></a>
      <p><b>Geen kode nie</b><br>'n Koffie, 'n croissant en niks om te skandeer nie. Die lys <code>detections</code> is leeg en <code>qrscan</code> eindig met die afsluitkode <code>1</code>. Dit is 'n antwoord, nie 'n fout nie.</p>
    </td>
  </tr>
</table>

Om die markprent self te lees, verwyder die tydgrens met `--budget-ms 0`:

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/af/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

Die agt [voorbeeldprente](../assets/scenes/README.md) en die presiese teks van elke kode is in die bewaarplek (in Engels).

## Installering

Al die pakkette gebruik dieselfde enjin en die verslag lyk oral dieselfde. Die gepubliseerde weergawe is 0.16.0. Die pakketbladsye en die uitbreidingswinkels is meestal in Engels.

### Opdragreël

Op macOS en Linux installeer jy die opdrag uit die [Homebrew-bewaarplek](https://github.com/qrcode-ai-com/homebrew-tap) met `brew install qrcode-ai-com/tap/qrscan`. Op Windows gebruik jy die [Scoop-bewaarplek](https://github.com/qrcode-ai-com/scoop-bucket):

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

Daar is ook pakkette vir Debian, Ubuntu, Fedora, Arch Linux, Nix en Termux. Die opdrag vir elke stelsel staan op die [installeringsbladsy](https://qrcode-ai-com.github.io/af/installeer-strepieskodeleser/).

### JavaScript

Daar is een pakket [vir Node.js](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) en nog een [vir die blaaier](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm), wat op WebAssembly gebou is:

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

So lees jy die prent van die pakkie met Node.js:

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

Op 'n webblad is `file` die lêer wat die besoeker kies. Die lêer verlaat nooit sy blaaier nie:

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

Die [PyPI-pakket](https://pypi.org/project/qrcode-barcode-scanner/) word met `pip` geïnstalleer:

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

Die enjin self is 'n [biblioteek op crates.io](https://crates.io/crates/qrcode-barcode-scanner):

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

### Docker-houer

Die [openbare Docker-beeld](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) lees 'n foto uit die huidige lêergids sonder 'n netwerk, op Linux met AMD64 of ARM64:

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### Mobiele toepassings en ander tale

| Platform | Installering |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android, in Kotlin<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS en macOS, in Swift<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C# en .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

Die Go- en PHP-pakkette roep die opdrag `qrscan` aan; installeer dit dus eerste. Vir Android voeg jy die bewaarplek `https://jitpack.io` in Gradle by. Op watter stelsels die pakkette vir Flutter, Android en iOS probeer is, staan in die [gids om 'n pakket te kies](../guides/choosing-a-surface.mdx) (in Engels).

Begin jy liewer by jou programmeertaal? Die Afrikaanse bladsye oor die [SDK vir QR-kodes](https://qrcode-ai.com/af-ZA/qr-kode-skandeerder/sdk) en die [SDK vir strepieskodes](https://qrcode-ai.com/af-ZA/strepieskode-skandeerder/sdk) stel die pakkette een vir een voor, met 'n eerste kodevoorbeeld.

### Redigeerders, blaaier en outomatisering

| Waar | Wat jy kan doen |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner), en [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) vir soortgelyke redigeerders | Regskliek op 'n beeld in die projek en sien die teks van elke kode<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/en-US/firefox/addon/qr-code-barcode-scanner/) (in Engels)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | Lees 'n QR-kode of strepieskode van 'n webblad, 'n skermskoot of 'n lêer |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | Voeg die teks van die kodes in 'n beeld uit jou kluis in 'n nota in |
| [WordPress](https://af.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | Sit 'n skandeerder op 'n bladsy van jou webwerf met 'n blok of 'n kortkode |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | Voeg 'n skandeerdermodule by die bladsye van die webwerf |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | Keer dat 'n weergawe uitgereik word wanneer 'n verwagte kode in 'n beeld in die bewaarplek ontbreek |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | Lees beelde in 'n werkvloei op jou eie bediener. Word uit die kieslys community nodes geïnstalleer:<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | Lees die beelde wat deur 'n vloei gaan<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | Regskliek op 'n beeld langs jou notaboeke<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [Kodeeragente](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | 'n KI-agent lees die kodes in 'n beeld van die projek deur 'n MCP-bediener<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

Die [volledige lys](../../distribution/README.md) (in Engels) wys die status van elke pakket en elke uitbreiding.

## Skandeer met die kamera

Op 'n webblad maak die WebAssembly-pakket die kamera oop, kies op 'n foon die agterste een en lees raam vir raam:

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

Die funksies `showCodes` en `showMessage` skryf jy self. Die blaaier maak die kamera net op 'n HTTPS-bladsy of op `localhost` oop, en eers nadat die besoeker ingestem het. 'n Skakel wat gelees is, gaan nooit vanself oop nie. Die [blaaiergids](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (in Engels) wys ook hoe om 'n raam om elke kode in die beeld te teken.

## Kyk na die gehalte van 'n QR-kode

'n QR-kode wat op die skerm gelees kan word, kan onleesbaar word wanneer dit klein gedruk word. Die profiel `full` stel die kode op die proef: grootte, vaagheid, kontras, perspektief, draaiing, lig, wit rand en reserwe vir foutkorreksie. Jy kry 'n punt van 0 tot 100 en 'n paar wenke. In 'n skrip slaag hierdie reël net as die plakkaat ten minste 70 kry:

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| Profiel | Wanneer jy dit kies |
|---|---|
| `full` | Verstek: die deeglikste soektog, met 'n gehaltepunt |
| `fast` | Vinniger antwoord vir skerp beelde |
| `frame` | Beelde van 'n kamera, sonder 'n punt |

Die metings volg die beginsels van die standaard ISO 15415 en vervang nie 'n sertifisering nie. Die [berekening van die punt](../SCORING.md) word in Engels verduidelik.

## Formate wat gelees word

| Groep | Formate |
|---|---|
| QR-kodes | QR Code, Micro QR, reghoekige Micro QR (rMQR) |
| Ander 2D-kodes | Data Matrix, Aztec, PDF417, MaxiCode |
| Kleinhandel | EAN-13, EAN-8, UPC-A, UPC-E |
| Ander strepieskodes | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

'n Aztec-kode wat nie in die middel van die beeld is nie, of 'n Aztec- of PDF417-kode wat baie skuins is, word soms misgekyk. Weet jy nie wat die kode voor jou genoem word nie? Die gids wys [elke formaat op 'n regte voorwerp](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) (in Engels).

## Algemene foute

| Wat jy sien | Hoekom | Wat jy doen |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | Die lêer is 'n PDF, 'n HEIC-foto of 'n webblad wat as `.png` gestoor is | Skakel dit om na PNG, JPEG, WebP of GIF |
| `exceeds limit`<br>`QRS-002` of `QRS-003` | Een kant van die beeld is meer as 10&nbsp;000 piksels, of die hele beeld is meer as 64 miljoen piksels | Maak die beeld kleiner, of verhoog die grens vir lêers wat jy vertrou |
| `buffer length … does not match expected …`<br>`QRS-004` | Die kamerabeeld is nie in RGBA nie | Stuur presies `width * height * 4` grepe in die volgorde RGBA |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | Die name van die formate moet dieselfde wees as in die verslag | Skryf `qr_code`. Die foutboodskap lys al die name |
| Daar ontbreek kodes en `trace.budget_exhausted` is `true` | Die tydgrens het die soektog gestop | Gee dit meer tyd: `--budget-ms 0`, in JavaScript `budgetMs: 0`, in Python `budget_ms=0` |

## Vrae wat dikwels gevra word

**Ek sien die kode, hoekom word dit nie gevind nie?**<br>Gewoonlik is die kode te klein, vaag, afgesny of sonder 'n wit rand gedruk. Neem die foto weer van nader en reg van voor, en probeer met `--budget-ms 0`. Agt oorsake met prente: [hoekom 'n QR-kode nie werk nie](https://qrcode-ai-com.github.io/af/qr-kode-werk-nie/).

**Kan dit verskeie kodes op een foto lees?**<br>Ja. Een skandering soek na al die formate en gee elke kode met sy plek terug. As jy net sekere formate verwag, noem hulle: `--formats ean13,code128`.

**En 'n QR-kode wat beskadig is of deur 'n logo bedek word?**<br>Dit kan dikwels steeds gelees word, want die foutkorreksie vul aan wat ontbreek. As 'n te groot deel bedek is, kan geen skandeerder die teks terugkry nie.

**Word my beelde na die internet gestuur?**<br>Nee. Die skandeerder werk binne jou program, maak geen verbinding oop nie en stuur geen beelde nie. Jy het net 'n netwerk nodig om dit te installeer.

**Hoe lees ek 'n QR-kode in 'n PDF?**<br>Skakel eers elke bladsy om na 'n beeld, byvoorbeeld met `pdftoppm -r 200 -png file.pdf page`, en lees dan die beelde.

**Is dit gratis, ook in 'n kommersiële produk?**<br>Ja. Jy moet net die lisensietekste behou wat saam met die pakket kom.

## QR Code AI

Die enjin is vir QR Code AI geskryf. Wil jy nou dadelik iets skandeer? Maak die [aanlyn QR-kode-skandeerder](https://qrcode-ai.com/af-ZA/qr-kode-skandeerder) of die [aanlyn strepieskode-skandeerder](https://qrcode-ai.com/af-ZA/strepieskode-skandeerder) oop. Albei werk met 'n kamera, 'n lêer of 'n geplakte beeld, sonder 'n rekening. Vir iPhone en Android is daar 'n [toepassing wat QR-kodes skandeer](https://qrcode-ai.com/af-ZA/qr-kode-skandeerder/app) en 'n [toepassing wat strepieskodes skandeer](https://qrcode-ai.com/af-ZA/strepieskode-skandeerder/app). Hulle is gratis, sonder advertensies, en werk ook sonder internet.

Hierdie projek lees kodes, dit maak hulle nie. Daarvoor kan jy [self 'n QR-kode maak](https://qrcode-ai.com/af-ZA/qr-code-generator) met jou eie logo en kleure, of die [strepieskode-generator](https://qrcode-ai.com/af-ZA/strepieskodegenerator) gebruik vir EAN-13, UPC-A, Code 128 of Data Matrix. Afrikaanse gidse wys hoe om [die lees van QR-kodes](https://qrcode-ai.com/af-ZA/qr-kode-skandeerder/integrations) en [die lees van strepieskodes](https://qrcode-ai.com/af-ZA/strepieskode-skandeerder/integrations) te voeg by die gereedskap wat jy reeds gebruik. Al die res is op [qrcode-ai.com](https://qrcode-ai.com/af-ZA).

## Dokumentasie, hulp en lisensie

Daar is ook ’n kort gids in Afrikaans: [skandeer ’n QR-kode of strepieskode uit ’n foto](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/af).

Die uitvoerige dokumentasie is in Engels: die [gids met oefeninge](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), die [opdrag `qrscan`](../api/cli.mdx), die bladsye oor [Node.js](../api/node.mdx), die [blaaier](../api/wasm.mdx), [Python](https://qrcode-barcode-scanner.readthedocs.io/en/latest/) en [Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/), die [verslag veld vir veld](../api/report.mdx) en die [vergelyking met ander skandeerders](../comparison.mdx).

Het jy 'n kode wat nie gelees kan word nie? Maak 'n [kwessie](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) oop met die foto en die weergawe wat jy gebruik. 'n Sekuriteitsgaping rapporteer jy volgens die [sekuriteitsbeleid](../../SECURITY.md) (in Engels).

Die projek se kode val onder die [MIT-lisensie](../../LICENSE), en die pakkette wat die enjin bevat onder `MIT AND Apache-2.0 AND ISC`. Jy mag hulle gebruik, verander en versprei, ook in 'n produk waarvoor mense betaal, solank jy die lisensietekste behou. Die [lisensiegids](../../LICENSING.md) (in Engels) behandel elke pakket.

<sub>Die name en logo's van tale en gereedskap behoort aan hul eienaars. Hier dui hulle net aan watter gereedskap bedoel word en beteken nie dat daar 'n vennootskap is nie. Die handelsmerke, die geleentheid en die pryse op die prente is versin.</sub>
