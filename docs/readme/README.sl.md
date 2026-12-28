<p align="center">
  <b>Slovenščina</b>&nbsp;· <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>Drugi jeziki</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/sl-SI">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-sl-dark.webp?v=e36d2c032b8a">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-sl-light.webp?v=59832fc6bf33" alt="En pogon, napisan v Rustu, prebere kodo QR s koncertnega plakata, črtno kodo EAN-13 s pločevinke pijače in kodo Aztec z vstopnega kupona, za Rust, Node.js, brskalnik, Python, Go, PHP in ukazno vrstico" width="100%">
    </picture>
  </a>
</p>

# Skeniranje QR kode in črtne kode: odprtokodni bralnik

Ta odprtokodni bralnik je namenjen skeniranju QR kode in črtne kode na vašem računalniku ali v vašem lastnem programu. Dajte mu fotografijo, posnetek zaslona ali sliko iz kamere in dobite besedilo, obliko zapisa in položaj vsake kode QR in vsake črtne kode. Uporabljate ga z ukazom `qrscan` ali kot knjižnico za JavaScript, Python, Rust, .NET, Go, PHP, Swift, Kotlin in Flutter. Kode se berejo na vaši napravi in nobena slika se nikamor ne pošlje.

[![Različica](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=Razli%C4%8Dica&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![Licenca MIT](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=Licenca)](../../LICENSING.md)

[Hitri začetek](#hitri-začetek) · [Primeri](#primeri-na-slikah) · [Namestitev](#namestitev) · [Kamera](#skeniranje-s-kamero) · [Oblike zapisa](#podprte-oblike-zapisa) · [Napake](#pogoste-napake) · [Vprašanja](#pogosta-vprašanja)

## Za kaj je uporaben

- **Paketi in zaloga.** Ena fotografija nalepke vam da številko paketa in šifro artikla. Ničesar ni treba prepisovati.
- **Izdelki na polici.** Številka EAN-13 izdelka ali GS1 Data Matrix na škatli z GTIN, serijo in rokom uporabe.
- **Vstopnice in vstopni kuponi.** Besedilo kod QR, Aztec in PDF417. Ali vstopnica velja, nato odloči vaš sistem.
- **Plakati, jedilniki in embalaža.** Pred tiskom preverite, ali se koda QR z logotipom in barvami še vedno prebere.
- **Posnetki zaslona.** Povezavo iz kode QR na zaslonu dobite, ne da bi segli po telefonu.

## Hitri začetek

<p align="center">
  <a href="../assets/scenes/sl/parcel.jpg"><img src="../assets/scenes/sl/parcel.jpg" alt="Sivkasto moder paket med marelicami in sivko. Na nalepki je temno rdeča koda QR na rožnati podlagi, pod njo pa dolga črtna koda" width="100%"></a>
</p>

Na nalepki tega paketa z marelicami sta ena koda QR in ena črtna koda. Namestite `qrscan` z orodjem Homebrew v sistemu macOS ali Linux ([Windows in drugi sistemi](#ukazna-vrstica)), nato preberite sliko:

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/sl/parcel.jpg
qrscan parcel.jpg --plain
```

Eno skeniranje vrne obe kodi: povezavo iz kode QR in šifro artikla iz črtne kode.

```text
qr_code	https://qrcode-ai.com/sl-SI
code128	STOCK-4827
```

Tu `--plain` za vsako kodo izpiše eno vrstico z njeno obliko zapisa in besedilom. Brez `--plain` ukaz `qrscan parcel.jpg` izpiše celotno poročilo v zapisu JSON s položajem vsake kode na sliki, `qrscan parcel.jpg --pretty` pa pokaže povzetek, ki ga je lahko brati.

Bi radi poskusili brez nameščanja? Ta [predstavitvena stran](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/sl/) bere vaše slike kar v brskalniku z istim pogonom.

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/sl/videoposnetki/rust-branje-qr-kod-crtnih-kod-slika/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="Oglejte si bralnik pri delu" width="640"></a>
</p>

**[Oglejte si bralnik pri delu](https://qrcode-ai-com.github.io/sl/videoposnetki/rust-branje-qr-kod-crtnih-kod-slika/)**<br>
Ta video gre počasi v notranjost enega skeniranja: kvadratki, vogali, črke in kaj se zgodi, ko na kodo kapne češnjev sok. S podnapisi.<!-- /qrcode-ai-readme-film:v1 -->

## Primeri na slikah

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/sl/market.jpg"><img src="../assets/scenes/sl/market.jpg" alt="Tržna miza od zgoraj: slive, paprika, lisičke, tri nalepke in račun s skupaj petimi natisnjenimi kodami" width="100%"></a>
      <p><b>Več kod hkrati</b><br>Tri nalepke in račun, pet kod, pet oblik zapisa:</p>
      <p>Koda QR: <code>https://qrcode-ai.com/sl-SI</code><br>EAN-13: <code>2400612002405</code><br>Data Matrix: <code>ZABOJ-07</code><br>Code 128: <code>48120612</code><br>Aztec: <code>EUR 16,00</code>, torej 16 evrov</p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="Zbledel plakat na vijolični steni: od kode QR je ostala le še svetlo vijolična na kremni podlagi" width="100%"></a>
      <p><b>Zbledela koda</b><br>Ta plakat je bil več mesecev na soncu. Barva je zbledela, koda QR se še prebere, njena ocena pa je padla na 55 od 100. <a href="../assets/samples/poster-clear.jpg">Ko je bil nov</a>, je dobil 92.</p>
      <p>Koda QR: <code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="Pločevinka pijače iz rdečih pomaranč z narisano lisico in ostro natisnjeno črtno kodo na boku" width="100%"></a>
      <p><b>Jasna črtna koda</b><br>Pločevinka pijače, tako kot pri blagajni. Bralnik prebere vseh trinajst števk:</p>
      <p>EAN-13: <code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="Skodelica kave in rogljiček na sončni mizi v kavarni, na sliki ni nobene kode" width="100%"></a>
      <p><b>Nobene kode</b><br>Kava, rogljiček in nič za skeniranje. Seznam <code>detections</code> je prazen, <code>qrscan</code> pa se konča z izhodno kodo <code>1</code>. To je odgovor, ne okvara.</p>
    </td>
  </tr>
</table>

Če želite sliko s tržnice prebrati sami, odstranite časovno omejitev z `--budget-ms 0`:

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/sl/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

Osem [vzorčnih slik](../assets/scenes/README.md) in natančno besedilo vsake kode je v repozitoriju (v angleščini).

## Namestitev

Vsi paketi uporabljajo isti pogon in poročilo je povsod enako zgrajeno. Izdana različica je 0.16.0. Strani paketov in trgovine z razširitvami so večinoma v angleščini.

### Ukazna vrstica

V sistemih macOS in Linux ukaz namestite iz [repozitorija Homebrew](https://github.com/qrcode-ai-com/homebrew-tap) z `brew install qrcode-ai-com/tap/qrscan`. V sistemu Windows uporabite [repozitorij Scoop](https://github.com/qrcode-ai-com/scoop-bucket):

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

Paketi so tudi za Debian, Ubuntu, Fedoro, Arch Linux, Nix in Termux. Ukaz za vsak sistem je na [strani za namestitev](https://qrcode-ai-com.github.io/sl/namestitev-citalca-crtnih-kod/).

### JavaScript

En paket je [za Node.js](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner), drugi pa [za brskalnik](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm) in temelji na WebAssembly:

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

Tako preberete sliko paketa v Node.js:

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

Na spletni strani je `file` datoteka, ki jo izbere obiskovalec. Datoteka ne zapusti njegovega brskalnika:

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

[Paket s PyPI](https://pypi.org/project/qrcode-barcode-scanner/) namesti `pip`:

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

Pogon sam je [knjižnica na crates.io](https://crates.io/crates/qrcode-barcode-scanner):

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

### Vsebnik Docker

[Javna slika](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) prebere fotografijo iz trenutne mape brez omrežja, v Linuxu na AMD64 in ARM64:

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### Mobilne aplikacije in drugi jeziki

| Platforma | Namestitev |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android, v Kotlinu<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS in macOS, v Swiftu<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C# in .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

Paketa za Go in PHP zaženeta ukaz `qrscan`, zato najprej namestite njega. Za Android v Gradle dodajte repozitorij `https://jitpack.io`. V katerih sistemih so bili paketi za Flutter, Android in iOS preizkušeni, piše v [vodniku za izbiro paketa](../guides/choosing-a-surface.mdx) (v angleščini).

Bi raje začeli pri svojem programskem jeziku? Slovenski strani o [SDK-ju za kode QR](https://qrcode-ai.com/sl-SI/bralnik-qr-kod/sdk) in [SDK-ju za črtne kode](https://qrcode-ai.com/sl-SI/bralnik-%C4%8Drtnih-kod/sdk) predstavita pakete enega za drugim, vsakega s prvim primerom kode.

### Urejevalniki, brskalnik in avtomatizacija

| Kje | Kaj lahko naredite |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner), za podobne urejevalnike pa [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) | Z desno tipko kliknete sliko v projektu in vidite besedilo vsake kode<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/sl/firefox/addon/qr-code-barcode-scanner/)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | Preberete kodo QR ali črtno kodo s spletne strani, posnetka zaslona ali datoteke |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | V zapisek vstavite besedilo kod s slike v svojem sefu |
| [WordPress](https://sl.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | Na stran svojega spletišča postavite bralnik z blokom ali kratko kodo |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | Na strani spletišča dodate modul z bralnikom |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | Ustavite izdajo, ko na sliki v repozitoriju manjka pričakovana koda |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | Berete slike v delovnem toku na lastnem strežniku. Namesti se v meniju community nodes:<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | Berete slike, ki potujejo skozi tok<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | Z desno tipko kliknete sliko poleg svojih zvezkov<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [Programerski agenti](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | Agent z umetno inteligenco prebere kode na sliki projekta prek strežnika MCP<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

[Celoten seznam](../../distribution/README.md) (v angleščini) kaže stanje vsakega paketa in vsake razširitve.

## Skeniranje s kamero

Na spletni strani paket WebAssembly vklopi kamero, na telefonu izbere zadnjo in bere sličico za sličico:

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

Funkciji `showCodes` in `showMessage` napišete sami. Brskalnik vklopi kamero samo na strani HTTPS ali na naslovu `localhost`, in to šele po privolitvi obiskovalca. Prebrana povezava se nikoli ne odpre sama. [Vodnik za brskalnik](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (v angleščini) pokaže tudi, kako okoli vsake kode na sliki narišete okvir.

## Preverjanje kakovosti kode QR

Koda QR, ki se prebere na zaslonu, se morda ne bo več prebrala, ko bo natisnjena majhna. Profil `full` postavi kodo na preizkušnjo: velikost, zamegljenost, kontrast, perspektiva, zasuk, svetloba, beli rob in rezerva za popravljanje napak. Dobite oceno od 0 do 100 in nekaj nasvetov. V skriptu ta vrstica uspe le, če plakat dobi vsaj 70:

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| Profil | Kdaj ga izberete |
|---|---|
| `full` | Privzeto: najtemeljitejše iskanje z oceno kakovosti |
| `fast` | Hitrejši odgovor za ostre slike |
| `frame` | Slike iz kamere, brez ocene |

Meritve sledijo načelom standarda ISO 15415 in ne nadomeščajo certificiranja. [Izračun ocene](../SCORING.md) je razložen v angleščini.

## Podprte oblike zapisa

| Skupina | Oblike zapisa |
|---|---|
| Kode QR | QR Code, Micro QR, pravokotna Micro QR (rMQR) |
| Druge 2D-kode | Data Matrix, Aztec, PDF417, MaxiCode |
| Trgovina | EAN-13, EAN-8, UPC-A, UPC-E |
| Druge črtne kode | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

Koda Aztec, ki ni na sredini slike, ter močno nagnjena koda Aztec ali PDF417 lahko kdaj ostaneta neopaženi. Ne veste, kako se imenuje koda pred vami? Vodnik pokaže [vsako obliko na resničnem predmetu](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) (v angleščini).

## Pogoste napake

| Kaj vidite | Zakaj | Kaj storite |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | Datoteka je PDF, fotografija HEIC ali spletna stran, shranjena kot `.png` | Pretvorite jo v PNG, JPEG, WebP ali GIF |
| `exceeds limit`<br>`QRS-002` ali `QRS-003` | Ena stranica slike presega 10.000 slikovnih pik ali pa vsa slika presega 64 milijonov slikovnih pik | Pomanjšajte sliko ali zvišajte omejitev za datoteke, ki jim zaupate |
| `buffer length … does not match expected …`<br>`QRS-004` | Slika iz kamere ni v zapisu RGBA | Pošljite natanko `width * height * 4` bajtov v vrstnem redu RGBA |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | Imena oblik zapisa morajo biti enaka kot v poročilu | Napišite `qr_code`. Sporočilo o napaki našteje vsa imena |
| Nekatere kode manjkajo in `trace.budget_exhausted` ima vrednost `true` | Časovna omejitev je ustavila iskanje | Dajte mu več časa: `--budget-ms 0`, v JavaScriptu `budgetMs: 0`, v Pythonu `budget_ms=0` |

## Pogosta vprašanja

**Kodo vidim, zakaj je bralnik ne najde?**<br>Največkrat je premajhna, zamegljena, odrezana ali natisnjena brez belega roba. Fotografirajte znova od bliže in naravnost od spredaj, nato poskusite z `--budget-ms 0`. Osem vzrokov s slikami: [zakaj QR koda ne deluje](https://qrcode-ai-com.github.io/sl/qr-koda-ne-deluje/).

**Ali lahko z ene fotografije prebere več kod?**<br>Da. Eno skeniranje išče vse oblike zapisa in vrne vsako kodo z njenim položajem. Če pričakujete le določene oblike, jih navedite: `--formats ean13,code128`.

**Kaj pa poškodovana koda QR ali koda, ki jo prekriva logotip?**<br>Pogosto se vseeno prebere, ker popravljanje napak zapolni, kar manjka. Če je prekrit prevelik del, besedila ne obnovi noben bralnik.

**Ali se moje slike pošiljajo na internet?**<br>Ne. Bralnik teče v vašem programu, se ne povezuje z omrežjem in ne pošilja slik. Omrežje potrebujete samo za namestitev.

**Kako preberem kodo QR v datoteki PDF?**<br>Najprej vsako stran pretvorite v sliko, na primer z `pdftoppm -r 200 -png file.pdf page`, nato preberite slike.

**Je brezplačen tudi za komercialni izdelek?**<br>Da. Ohraniti morate le besedila licenc, ki so priložena paketu.

## QR Code AI

Pogon je nastal za QR Code AI. Bi radi kaj skenirali takoj? Odprite [spletni bralnik kod QR](https://qrcode-ai.com/sl-SI/bralnik-qr-kod) ali [spletni bralnik črtnih kod](https://qrcode-ai.com/sl-SI/bralnik-%C4%8Drtnih-kod). Oba delujeta s kamero, datoteko ali prilepljeno sliko in brez računa. Za iPhone in Android sta na voljo [aplikacija za skeniranje kod QR](https://qrcode-ai.com/sl-SI/bralnik-qr-kod/app) in [aplikacija za skeniranje črtnih kod](https://qrcode-ai.com/sl-SI/bralnik-%C4%8Drtnih-kod/app). Brezplačni sta, brez oglasov, in delujeta tudi brez interneta.

Ta projekt kode bere, ne ustvarja pa jih. Za to lahko [ustvarite kodo QR](https://qrcode-ai.com/sl-SI/ustvarite-qr-kodo) s svojim logotipom in barvami ali uporabite [generator črtnih kod](https://qrcode-ai.com/sl-SI/generator-%C4%8Drtnih-kod) za EAN-13, UPC-A, Code 128 ali Data Matrix. Slovenski vodniki pokažejo, kako orodjem, ki jih že uporabljate, dodate [branje kod QR](https://qrcode-ai.com/sl-SI/bralnik-qr-kod/integrations) in [branje črtnih kod](https://qrcode-ai.com/sl-SI/bralnik-%C4%8Drtnih-kod/integrations). Vse drugo je na [qrcode-ai.com](https://qrcode-ai.com/sl-SI).

## Dokumentacija, pomoč in licenca

Na voljo je tudi kratek vodnik v slovenščini: [skeniranje QR kode ali črtne kode s fotografije](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/sl).

Podrobna dokumentacija je v angleščini: [vodnik z vajami](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), [ukaz `qrscan`](../api/cli.mdx), strani o [Node.js](../api/node.mdx), [brskalniku](../api/wasm.mdx), [Pythonu](https://qrcode-barcode-scanner.readthedocs.io/en/latest/) in [Rustu](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/), [poročilo polje za poljem](../api/report.mdx) in [primerjava z drugimi bralniki](../comparison.mdx).

Imate kodo, ki se ne prebere? Odprite [prijavo](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) s fotografijo in različico, ki jo uporabljate. Varnostne ranljivosti prijavite po [varnostnih pravilih](../../SECURITY.md) (v angleščini).

Izvorna koda projekta je pod [licenco MIT](../../LICENSE), paketi, ki vsebujejo pogon, pa pod `MIT AND Apache-2.0 AND ISC`. Lahko jih uporabljate, spreminjate in razširjate, tudi v plačljivem izdelku, če ohranite besedila licenc. [Vodnik po licencah](../../LICENSING.md) (v angleščini) obravnava vsak paket.

<sub>Imena in logotipi jezikov ter orodij pripadajo njihovim lastnikom. Tu le označujejo orodje in ne pomenijo partnerstva. Znamke, dogodek in cene na slikah so izmišljeni.</sub>
