<p align="center">
  <b>Magyar</b>&nbsp;· <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>További nyelvek</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/hu-HU">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-hu-dark.webp?v=ef94dc579538">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-hu-light.webp?v=2afecd7e3c3b" alt="Egyetlen, Rust nyelven írt motor olvassa be egy koncertplakát QR-kódját, egy üdítősdoboz EAN-13 vonalkódját és egy beszállókártya Aztec-kódját; használható Rustból, Node.js-ből, böngészőből, Pythonból, Go-ból, PHP-ből és parancssorból" width="100%">
    </picture>
  </a>
</p>

# QR-kód-olvasó és vonalkódolvasó, nyílt forráskóddal

Ez a nyílt forráskódú QR-kód-olvasó és vonalkódolvasó a saját számítógépén vagy a saját programjában fut. Adjon neki egy fényképet, egy képernyőképet vagy egy kameraképet, és megkapja a rajta lévő QR-kódok és vonalkódok szövegét, formátumát és helyét. Használhatja a `qrscan` paranccsal, vagy programkönyvtárként a következőkhöz: JavaScript, Python, Rust, .NET, Go, PHP, Swift, Kotlin és Flutter. A beolvasás a saját eszközén történik, a képeit nem küldi el sehová.

[![Verzió](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=Verzi%C3%B3&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![MIT-licenc](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=Licenc)](../../LICENSING.md)

[Gyors kezdés](#gyors-kezdés) · [Példák](#példák-képeken) · [Telepítés](#telepítés) · [Kamera](#beolvasás-kamerával) · [Formátumok](#támogatott-formátumok) · [Hibák](#gyakori-hibák) · [Kérdések](#gyakori-kérdések)

## Mire jó

- **Csomagok és raktárkészlet.** Egyetlen fénykép a címkéről, és megvan a csomagszám és a cikkszám. Semmit sem kell újra begépelni.
- **Áruk a polcon.** Egy termék EAN-13-száma vagy egy dobozon lévő GS1 Data Matrix a GTIN-számmal, a gyártási tételszámmal és a lejárati dátummal.
- **Jegyek és beszállókártyák.** A QR-, Aztec- és PDF417-kódok szövege. Azt, hogy a jegy érvényes-e, már az Ön rendszere dönti el.
- **Plakátok, étlapok és csomagolások.** Nyomtatás előtt ellenőrizheti, hogy a QR-kód a logóval és a színekkel együtt is olvasható-e.
- **Képernyőképek.** Kiolvashatja a képernyőn látható QR-kód hivatkozását anélkül, hogy elővenné a telefonját.

## Gyors kezdés

<p align="center">
  <a href="../assets/scenes/hu/parcel.jpg"><img src="../assets/scenes/hu/parcel.jpg" alt="Levendulakék csomag sárgabarackok és levendula között. A címkéjén sötétbarna QR-kód látható barackszínű alapon, alatta egy hosszú vonalkód" width="100%"></a>
</p>

Ezen a sárgabarackos csomagon egy QR-kód és egy vonalkód van. Telepítse a `qrscan` parancsot a Homebrew segítségével macOS vagy Linux rendszeren ([Windows és más rendszerek](#parancssor)), majd olvassa be a képet:

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/hu/parcel.jpg
qrscan parcel.jpg --plain
```

Egyetlen beolvasás mindkét kódot megadja: a QR-kódban lévő hivatkozást és a vonalkódban lévő cikkszámot.

```text
qr_code	https://qrcode-ai.com/hu-HU
code128	STOCK-4827
```

Itt a `--plain` kódonként egy sort ír ki, a kód formátumával és szövegével. Nélküle a `qrscan parcel.jpg` a teljes jelentést írja ki JSON formátumban, minden kód helyével együtt, a `qrscan parcel.jpg --pretty` pedig könnyen olvasható összefoglalót ad.

Telepítés nélkül is kipróbálhatja: ez a [bemutatóoldal](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/hu/) ugyanezzel a motorral, a böngészőben olvassa be a képeit.

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/hu/videok/rust-qr-kod-vonalkod-beolvasasa-keprol/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="Így működik az olvasó" width="640"></a>
</p>

**[Így működik az olvasó](https://qrcode-ai-com.github.io/hu/videok/rust-qr-kod-vonalkod-beolvasasa-keprol/)**<br>
Ez a videó lassan bemegy egyetlen beolvasás belsejébe: a négyzetek, a sarkok, a betűk, és hogy mi történik, amikor cseresznyelé csöppen a kódra. Felirattal.<!-- /qrcode-ai-readme-film:v1 -->

## Példák képeken

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/hu/market.jpg"><img src="../assets/scenes/hu/market.jpg" alt="Piaci asztal felülről: szilva, paprika, rókagomba, három címke és egy nyugta, összesen öt nyomtatott kóddal" width="100%"></a>
      <p><b>Több kód egyszerre</b><br>Három címke és egy nyugta, öt kód, öt formátum:</p>
      <p>QR-kód: <code>https://qrcode-ai.com/hu-HU</code><br>EAN-13: <code>2400612002405</code><br>Data Matrix: <code>LADA-07</code><br>Code 128: <code>48120612</code><br>Aztec: <code>HUF 5500</code>, azaz 5500 forint</p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="Kifakult plakát egy lila falon: a QR-kódból csak halványlila maradt a krémszínű alapon" width="100%"></a>
      <p><b>Megkopott kód</b><br>Ez a plakát hónapokig állt a napon. A festék kifakult, a QR-kód még olvasható, de a pontszáma 55-re esett a 100-ból. <a href="../assets/samples/poster-clear.jpg">Új korában</a> 92 pontot kapott.</p>
      <p>QR-kód: <code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="Vérnarancsos üdítő dobozban, rajta egy róka rajza, az oldalán élesen nyomtatott vonalkód" width="100%"></a>
      <p><b>Tiszta vonalkód</b><br>Egy üdítősdoboz, ahogy a pénztárnál is látni. Az olvasó mind a tizenhárom számjegyet beolvassa:</p>
      <p>EAN-13: <code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="Egy csésze kávé és egy croissant egy napsütötte kávéházi asztalon, kód sehol" width="100%"></a>
      <p><b>Nincs kód</b><br>Egy kávé, egy croissant, és semmi, amit be lehetne olvasni. A <code>detections</code> lista üres, a <code>qrscan</code> pedig az <code>1</code> kilépési kóddal áll le. Ez válasz, nem hiba.</p>
    </td>
  </tr>
</table>

Ha Ön is be szeretné olvasni a piaci képet, kapcsolja ki az időkorlátot a `--budget-ms 0` kapcsolóval:

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/hu/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

A nyolc [mintakép](../assets/scenes/README.md) és a kódjaik pontos szövege a tárolóban található (angolul).

## Telepítés

Minden csomag ugyanazt a motort használja, és a jelentés mindenhol ugyanúgy épül fel. A letölthető verzió a 0.16.0. A csomagok oldalai és a bővítményáruházak többnyire angol nyelvűek.

### Parancssor

macOS és Linux rendszeren a [Homebrew-tárolóból](https://github.com/qrcode-ai-com/homebrew-tap) telepítheti a parancsot: `brew install qrcode-ai-com/tap/qrscan`. Windows rendszeren használja a [Scoop-tárolót](https://github.com/qrcode-ai-com/scoop-bucket):

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

Debian, Ubuntu, Fedora, Arch Linux, Nix és Termux alá is van csomag. Mindegyik parancsát a [telepítési oldalon](https://qrcode-ai-com.github.io/hu/qr-kod-olvaso-telepitese/) találja.

### JavaScript

Külön csomag készült [Node.js-hez](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) és [böngészőhöz](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm), az utóbbi WebAssembly-alapú:

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

Így olvassa be a csomag képét Node.js alatt:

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

Egy weboldalon a `file` az a fájl, amelyet a látogató kiválaszt. Ez a fájl nem hagyja el a böngészőjét:

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

A [PyPI-csomagot](https://pypi.org/project/qrcode-barcode-scanner/) a `pip` telepíti:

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

Maga a motor egy [programkönyvtár a crates.io oldalon](https://crates.io/crates/qrcode-barcode-scanner):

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

### Docker-konténer

A [nyilvános lemezkép](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) hálózat nélkül olvas be egy fényképet az aktuális mappából, AMD64- és ARM64-alapú Linuxon:

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### Mobilalkalmazások és más nyelvek

| Platform | Telepítés |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android, Kotlin nyelven<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS és macOS, Swift nyelven<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C# és .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

A Go- és a PHP-csomag a `qrscan` parancsot hívja, ezért először azt telepítse. Androidhoz vegye fel a Gradle-be a `https://jitpack.io` tárolót. Azt, hogy a Flutter-, az Android- és az iOS-csomagot mely rendszereken próbáltuk ki, a [csomagválasztási útmutató](../guides/choosing-a-surface.mdx) írja le (angolul).

Ha inkább a programozási nyelvéből indulna ki, a [QR-kód-olvasó SDK](https://qrcode-ai.com/hu-HU/qr-k%C3%B3d-olvas%C3%B3/sdk) és a [vonalkódolvasó SDK](https://qrcode-ai.com/hu-HU/vonalk%C3%B3d-olvas%C3%B3/sdk) magyar oldala sorra bemutatja a csomagokat, mindegyiket egy első kódpéldával.

### Szerkesztők, böngésző és automatizálás

| Hol | Mit tehet ott |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner), hasonló szerkesztőkhöz pedig az [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) | Kattintson a jobb gombbal a projekt egyik képére, és megjelenik minden kód szövege<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/hu/firefox/addon/qr-code-barcode-scanner/)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | QR-kód vagy vonalkód beolvasása weboldalról, képernyőképről vagy fájlból |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | A széfben lévő képek kódjainak szövegét közvetlenül a jegyzetbe illesztheti |
| [WordPress](https://hu.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | Olvasó egy weboldalon, blokkal vagy rövidkóddal |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | Olvasómodul a webhely oldalain |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | Leállíthatja a kiadást, ha egy várt kód hiányzik a tároló valamelyik képéről |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | Képek beolvasása egy munkafolyamatban, a saját kiszolgálóján. A community nodes menüből telepíthető:<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | A folyamaton áthaladó képek beolvasása<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | Kattintson a jobb gombbal egy képre a jegyzetfüzetei mellett<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [Kódoló ügynökök](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | Egy MI-ügynök MCP-kiszolgálón keresztül olvassa be a projekt képein lévő kódokat<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

A [teljes lista](../../distribution/README.md) (angolul) minden csomag és bővítmény állapotát mutatja.

## Beolvasás kamerával

Weboldalon a WebAssembly-csomag megnyitja a kamerát, telefonon a hátlapit választja, majd képkockáról képkockára olvas:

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

A `showCodes` és a `showMessage` függvényt Ön írja meg. A böngésző csak HTTPS-oldalon vagy a `localhost` címen nyitja meg a kamerát, és csak a látogató engedélyével. A beolvasott hivatkozás soha nem nyílik meg magától. A [böngészős útmutató](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (angolul) azt is bemutatja, hogyan rajzolhat keretet a képen minden kód köré.

## A QR-kód minőségének ellenőrzése

Előfordul, hogy egy QR-kód a képernyőn olvasható, kis méretben kinyomtatva viszont már nem. A `full` profil több szempontból teszi próbára a kódot: méret, elmosódás, kontraszt, perspektíva, elforgatás, fény, fehér margó és a hibajavítás tartaléka. Az eredmény egy 0 és 100 közötti pontszám és néhány tanács. Szkriptben ez a sor csak akkor sikeres, ha a plakát legalább 70 pontot kap:

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| Profil | Mikor válassza |
|---|---|
| `full` | Alapértelmezés: a legalaposabb keresés, minőségi pontszámmal |
| `fast` | Gyorsabb válasz éles képeknél |
| `frame` | Kameraképekhez, pontszám nélkül |

Ezek a mérések az ISO 15415 szabvány elveit követik, de nem helyettesítik a tanúsítást. A [pontszám kiszámítását](../SCORING.md) angol nyelvű oldal magyarázza el.

## Támogatott formátumok

| Csoport | Formátumok |
|---|---|
| QR-kódok | QR Code, Micro QR, téglalap alakú Micro QR (rMQR) |
| Más 2D-kódok | Data Matrix, Aztec, PDF417, MaxiCode |
| Kereskedelem | EAN-13, EAN-8, UPC-A, UPC-E |
| Más vonalkódok | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

A nem középen lévő Aztec-kód, illetve az erősen megdöntött Aztec vagy PDF417 néha kimaradhat. Nem tudja, hogy hívják a kódot, amelyet lát? Az útmutató [minden formátumot egy valódi tárgyon](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) mutat be (angolul).

## Gyakori hibák

| Amit lát | Miért | Mit tegyen |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | A fájl PDF, HEIC-fénykép vagy `.png` néven mentett weboldal | Alakítsa át PNG, JPEG, WebP vagy GIF formátumba |
| `exceeds limit`<br>`QRS-002` vagy `QRS-003` | A kép egyik oldala hosszabb 10&nbsp;000 képpontnál, vagy a teljes kép több 64&nbsp;millió képpontnál | Kicsinyítse le a képet, vagy megbízható fájloknál emelje meg a korlátot |
| `buffer length … does not match expected …`<br>`QRS-004` | A kamera képe nem RGBA formátumú | Pontosan `width * height * 4` bájtot küldjön, RGBA sorrendben |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | A formátumok neve legyen ugyanaz, mint a jelentésben | Írja így: `qr_code`. A hibaüzenet minden nevet felsorol |
| Hiányoznak kódok, és a `trace.budget_exhausted` értéke `true` | Az időkorlát leállította a keresést | Adjon neki több időt: `--budget-ms 0`, JavaScriptben `budgetMs: 0`, Pythonban `budget_ms=0` |

## Gyakori kérdések

**Látom a kódot, miért nem találja meg?**<br>Többnyire azért, mert a kód túl kicsi, elmosódott, levágott, vagy fehér margó nélkül nyomtatták. Fényképezze le újra közelebbről, pontosan szemből, majd próbálja meg a `--budget-ms 0` kapcsolóval. Nyolc ok képekkel: [miért nem olvassa be a telefon a QR-kódot](https://qrcode-ai-com.github.io/hu/nem-olvassa-be-a-qr-kodot/).

**Több kódot is be tud olvasni egy fényképről?**<br>Igen. Egy beolvasás minden formátumot keres, és minden kódot a helyével együtt ad vissza. Ha csak bizonyos formátumokra számít, nevezze meg őket: `--formats ean13,code128`.

**Mi a helyzet a sérült vagy logóval takart QR-kóddal?**<br>Gyakran így is olvasható, mert a hibajavítás pótolja a hiányzó részt. Ha azonban túl nagy része takart, egyetlen olvasó sem tudja visszaállítani a szöveget.

**Kikerülnek a képeim az internetre?**<br>Nem. Az olvasó a saját programjában fut, nem nyit kapcsolatot, és egyetlen képet sem küld el. Hálózatra csak a telepítéshez van szükség.

**Hogyan olvasható be egy QR-kód PDF-ből?**<br>Először alakítsa képpé az oldalakat, például a `pdftoppm -r 200 -png file.pdf page` paranccsal, majd olvassa be a képeket.

**Ingyenes, kereskedelmi termékben is?**<br>Igen. Csak a csomaghoz mellékelt licencszövegeket kell megtartania.

## QR Code AI

Ez a motor a QR Code AI számára készült. Ha most azonnal beolvasna valamit, nyissa meg az [online QR-kód-olvasót](https://qrcode-ai.com/hu-HU/qr-k%C3%B3d-olvas%C3%B3) vagy az [online vonalkódolvasót](https://qrcode-ai.com/hu-HU/vonalk%C3%B3d-olvas%C3%B3). Mindkettő működik kamerával, fájllal és beillesztett képpel, fiók nélkül. iPhone-ra és Androidra a [QR-kód-olvasó alkalmazás](https://qrcode-ai.com/hu-HU/qr-k%C3%B3d-olvas%C3%B3/app) és a [vonalkódolvasó alkalmazás](https://qrcode-ai.com/hu-HU/vonalk%C3%B3d-olvas%C3%B3/app) ingyenes, reklámmentes, és internet nélkül is működik.

Ez a projekt beolvassa a kódokat, de nem készít újakat. Ehhez a [QR-kód-generátorban](https://qrcode-ai.com/hu-HU/qr-k%C3%B3d-gener%C3%A1tor) saját logóval és színekkel készíthet kódot, a [vonalkód-generátorban](https://qrcode-ai.com/hu-HU/vonalk%C3%B3d-gener%C3%A1tor) pedig EAN-13, UPC-A, Code 128 vagy Data Matrix kódot. Magyar nyelvű útmutatók mutatják be, hogyan építheti be a [QR-kódok beolvasását](https://qrcode-ai.com/hu-HU/qr-k%C3%B3d-olvas%C3%B3/integrations) és a [vonalkódok beolvasását](https://qrcode-ai.com/hu-HU/vonalk%C3%B3d-olvas%C3%B3/integrations) a már használt eszközeibe. Minden más a [qrcode-ai.com](https://qrcode-ai.com/hu-HU) oldalon található.

## Dokumentáció, segítség és licenc

Van egy rövid útmutató magyarul is: [QR-kód vagy vonalkód beolvasása fényképről](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/hu).

A részletes dokumentáció angol nyelvű: az [útmutató és gyakorlatai](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), a [`qrscan` parancs](../api/cli.mdx), a [Node.js](../api/node.mdx), a [böngésző](../api/wasm.mdx), a [Python](https://qrcode-barcode-scanner.readthedocs.io/en/latest/) és a [Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/) oldala, a [jelentés mezőnként](../api/report.mdx) és az [összehasonlítás más olvasókkal](../comparison.mdx).

Nem olvasható egy kód? Nyisson egy [hibajegyet](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) a fényképpel és a használt verzióval. A biztonsági réseket a [biztonsági szabályzat](../../SECURITY.md) (angolul) szerint jelentse.

A projekt kódja [MIT-licencű](../../LICENSE), a motort tartalmazó csomagoké `MIT AND Apache-2.0 AND ISC`. Használhatja, módosíthatja és továbbadhatja őket, fizetős termékben is, amíg a licencszövegek mellettük maradnak. A [licencútmutató](../../LICENSING.md) (angolul) minden csomagra kitér.

<sub>A nyelvek és eszközök neve és logója a tulajdonosaiké. Itt csak az adott eszközt jelölik, és nem jelentenek együttműködést. A képeken látható márkák, az esemény és az árak kitaláltak.</sub>
