<p align="center">
  <b>Slovenčina</b>&nbsp;· <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>Ďalšie jazyky</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/sk-SK">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-sk-dark.webp?v=a6329bb6de64">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-sk-light.webp?v=ae21a96760ad" alt="Jedno jadro napísané v Ruste číta QR kód z koncertného plagátu, čiarový kód EAN-13 z plechovky limonády a kód Aztec z palubnej vstupenky, pre Rust, Node.js, prehliadač, Python, Go, PHP a príkazový riadok" width="100%">
    </picture>
  </a>
</p>

# Čítačka čiarových kódov a QR kódov s otvoreným zdrojovým kódom

Táto čítačka čiarových kódov a QR kódov má otvorený zdrojový kód a beží vo vašom počítači alebo vo vašom vlastnom programe. Dajte jej fotku, snímku obrazovky alebo obraz z kamery a dostanete text, formát a polohu každého QR kódu aj každého čiarového kódu. Používa sa cez príkaz `qrscan` alebo ako knižnica pre JavaScript, Python, Rust, .NET, Go, PHP, Swift, Kotlin a Flutter. Kódy sa čítajú vo vašom zariadení a žiadny obrázok sa nikam neposiela.

[![Verzia](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=Verzia&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![Licencia MIT](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=Licencia)](../../LICENSING.md)

[Rýchly štart](#rýchly-štart) · [Príklady](#príklady-na-obrázkoch) · [Inštalácia](#inštalácia) · [Kamera](#skenovanie-kamerou) · [Formáty](#podporované-formáty) · [Chyby](#časté-chyby) · [Otázky](#časté-otázky)

## Na čo sa hodí

- **Balíky a sklad.** Jediná fotka štítka vám dá číslo zásielky aj kód tovaru. Nič nemusíte prepisovať.
- **Tovar v regáli.** Číslo EAN-13 výrobku alebo GS1 Data Matrix na škatuľke s GTIN, šaržou a dátumom spotreby.
- **Vstupenky a palubné vstupenky.** Text z QR kódu, kódu Aztec alebo PDF417. Či vstupenka platí, potom rozhodne váš systém.
- **Plagáty, jedálne lístky a obaly.** Pred tlačou si overíte, že sa QR kód s logom a farbami stále dá prečítať.
- **Snímky obrazovky.** Získate odkaz z QR kódu na obrazovke bez toho, aby ste vyťahovali telefón.

## Rýchly štart

<p align="center">
  <a href="../assets/scenes/sk/parcel.jpg"><img src="../assets/scenes/sk/parcel.jpg" alt="Levanduľovomodrý balík medzi marhuľami a levanduľou. Na štítku je tmavozelený QR kód na svetlozelenom podklade a pod ním dlhý čiarový kód" width="100%"></a>
</p>

Na štítku tohto balíka s marhuľami je jeden QR kód a jeden čiarový kód. Nainštalujte `qrscan` cez Homebrew v systéme macOS alebo Linux ([Windows a ďalšie systémy](#príkazový-riadok)) a potom prečítajte obrázok:

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/sk/parcel.jpg
qrscan parcel.jpg --plain
```

Jedno skenovanie vráti oba kódy: odkaz z QR kódu a kód tovaru z čiarového kódu.

```text
qr_code	https://qrcode-ai.com/sk-SK
code128	STOCK-4827
```

`--plain` tu pre každý kód vypíše jeden riadok s jeho formátom a textom. Bez `--plain` vypíše `qrscan parcel.jpg` celú správu vo formáte JSON aj s polohou každého kódu na obrázku a `qrscan parcel.jpg --pretty` ukáže prehľadné zhrnutie.

Chcete to skúsiť bez inštalácie? Táto [ukážková stránka](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/sk/) číta vaše obrázky priamo v prehliadači tým istým jadrom.

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/sk/videa/rust-qr-kody-ciarove-kody-z-obrazka/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="Pozrite si, ako čítačka funguje" width="640"></a>
</p>

**[Pozrite si, ako čítačka funguje](https://qrcode-ai-com.github.io/sk/videa/rust-qr-kody-ciarove-kody-z-obrazka/)**<br>
Toto video ide pomaly dovnútra jedného skenu: štvorčeky, rohy, písmená a čo sa stane, keď na kód kvapne čerešňová šťava. S titulkami.<!-- /qrcode-ai-readme-film:v1 -->

## Príklady na obrázkoch

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/sk/market.jpg"><img src="../assets/scenes/sk/market.jpg" alt="Stôl na trhu pri pohľade zhora: slivky, paprika, kuriatka, tri štítky a účtenka, spolu päť vytlačených kódov" width="100%"></a>
      <p><b>Niekoľko kódov naraz</b><br>Tri štítky a účtenka, päť kódov, päť formátov:</p>
      <p>QR kód: <code>https://qrcode-ai.com/sk-SK</code><br>EAN-13: <code>2400612002405</code><br>Data Matrix: <code>DEBNA-07</code><br>Code 128: <code>48120612</code><br>Aztec: <code>EUR 15,00</code>, teda 15 eur</p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="Vyblednutý plagát na fialovej stene: z QR kódu zostala už len svetlofialová na krémovom podklade" width="100%"></a>
      <p><b>Vyblednutý kód</b><br>Tento plagát visel mesiace na slnku. Farba vybledla, QR kód sa ešte prečíta, ale jeho skóre kleslo na 55 zo 100. <a href="../assets/samples/poster-clear.jpg">Keď bol nový</a>, mal 92.</p>
      <p>QR kód: <code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="Plechovka limonády z červených pomarančov s nakreslenou líškou a ostro vytlačeným čiarovým kódom na boku" width="100%"></a>
      <p><b>Čistý čiarový kód</b><br>Plechovka limonády, presne ako pri pokladnici. Čítačka prečíta všetkých trinásť číslic:</p>
      <p>EAN-13: <code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="Šálka kávy a croissant na slnečnom stolíku v kaviarni, na obrázku nie je žiadny kód" width="100%"></a>
      <p><b>Žiadny kód</b><br>Káva, croissant a nič na skenovanie. Zoznam <code>detections</code> je prázdny a <code>qrscan</code> skončí s návratovým kódom <code>1</code>. To je odpoveď, nie porucha.</p>
    </td>
  </tr>
</table>

Chcete si obrázok z trhu prečítať sami? Zrušte časový limit voľbou `--budget-ms 0`:

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/sk/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

Osem [ukážkových obrázkov](../assets/scenes/README.md) a presný text každého kódu nájdete v repozitári (po anglicky).

## Inštalácia

Všetky balíčky používajú to isté jadro a správa má všade rovnakú podobu. Vydaná verzia je 0.16.0. Stránky balíčkov a obchody s rozšíreniami sú väčšinou v angličtine.

### Príkazový riadok

V systémoch macOS a Linux nainštalujete príkaz z [repozitára Homebrew](https://github.com/qrcode-ai-com/homebrew-tap) pomocou `brew install qrcode-ai-com/tap/qrscan`. Vo Windowse použite [repozitár Scoop](https://github.com/qrcode-ai-com/scoop-bucket):

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

Balíčky sú aj pre Debian, Ubuntu, Fedoru, Arch Linux, Nix a Termux. Príkaz pre každý systém je na [stránke inštalácie](https://qrcode-ai-com.github.io/sk/instalacia-citacky-ciarovych-kodov/).

### JavaScript

Jeden balíček je [pre Node.js](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner), druhý [pre prehliadač](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm), postavený na WebAssembly:

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

Takto prečítate obrázok balíka v Node.js:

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

Na webovej stránke je `file` súbor, ktorý si vyberie návštevník. Tento súbor nikdy neopustí jeho prehliadač:

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

[Balíček z PyPI](https://pypi.org/project/qrcode-barcode-scanner/) nainštaluje `pip`:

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

Samotné jadro je [knižnica na crates.io](https://crates.io/crates/qrcode-barcode-scanner):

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

### Kontajner Docker

[Verejný obraz](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) prečíta fotku z aktuálneho priečinka bez prístupu k sieti, v Linuxe AMD64 aj ARM64:

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### Mobilné aplikácie a ďalšie jazyky

| Platforma | Inštalácia |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android, v Kotline<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS a macOS, vo Swifte<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C# a .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

Balíčky pre Go a PHP spúšťajú príkaz `qrscan`, preto najprv nainštalujte ten. Pre Android pridajte do Gradle repozitár `https://jitpack.io`. Na ktorých systémoch sme balíčky pre Flutter, Android a iOS vyskúšali, opisuje [sprievodca výberom balíčka](../guides/choosing-a-surface.mdx) (po anglicky).

Radšej vyjdete zo svojho programovacieho jazyka? Slovenské stránky o [SDK pre QR kódy](https://qrcode-ai.com/sk-SK/%C4%8D%C3%ADta%C4%8Dka-qr-k%C3%B3dov/sdk) a [SDK pre čiarové kódy](https://qrcode-ai.com/sk-SK/%C4%8D%C3%ADta%C4%8Dka-%C4%8Diarov%C3%BDch-k%C3%B3dov/sdk) predstavujú jeden balíček po druhom, vždy s prvým príkladom kódu.

### Editory, prehliadač a automatizácia

| Kde | Čo tam môžete robiť |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner), pre podobné editory [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) | Kliknúť pravým tlačidlom na obrázok v projekte a zobraziť text každého kódu<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/sk/firefox/addon/qr-code-barcode-scanner/)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | Prečítať QR kód alebo čiarový kód z webovej stránky, snímky obrazovky alebo súboru |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | Vložiť do poznámky text kódov z obrázka vo vašom trezore |
| [WordPress](https://sk.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | Pridať čítačku na stránku webu pomocou bloku alebo shortcodu |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | Pridať modul čítačky na stránky webu |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | Zastaviť vydanie, keď na obrázku v repozitári chýba očakávaný kód |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | Čítať obrázky v pracovnom postupe na vlastnom serveri. Inštaluje sa z ponuky community nodes:<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | Čítať obrázky, ktoré prechádzajú tokom<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | Kliknúť pravým tlačidlom na obrázok vedľa svojich notebookov<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [Programovací agenti](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | Agent s umelou inteligenciou prečíta kódy z obrázka projektu cez server MCP<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

[Úplný zoznam](../../distribution/README.md) (po anglicky) ukazuje stav každého balíčka a každého rozšírenia.

## Skenovanie kamerou

Na webovej stránke balíček WebAssembly spustí kameru, v telefóne vyberie zadnú a číta snímku po snímke:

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

Funkcie `showCodes` a `showMessage` píšete vy. Prehliadač spustí kameru iba na stránke HTTPS alebo na `localhost`, a to až po súhlase návštevníka. Prečítaný odkaz sa nikdy neotvorí sám. [Príručka pre prehliadač](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (po anglicky) ukazuje aj to, ako každý kód v obraze orámovať.

## Kontrola kvality QR kódu

QR kód, ktorý sa prečíta na obrazovke, sa nemusí dať prečítať, keď ho vytlačíte malý. Profil `full` podrobí kód skúške: veľkosť, rozostrenie, kontrast, perspektíva, natočenie, svetlo, biely okraj a rezerva na opravu chýb. Dostanete skóre od 0 do 100 a niekoľko rád. V skripte tento riadok uspeje, len ak plagát získa aspoň 70:

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| Profil | Kedy ho zvoliť |
|---|---|
| `full` | Predvolený: najdôkladnejšie hľadanie so skóre kvality |
| `fast` | Rýchlejšia odpoveď pri ostrých obrázkoch |
| `frame` | Obraz z kamery, bez skóre |

Merania vychádzajú zo zásad normy ISO 15415 a nenahrádzajú certifikáciu. [Výpočet skóre](../SCORING.md) je vysvetlený po anglicky.

## Podporované formáty

| Skupina | Formáty |
|---|---|
| QR kódy | QR Code, Micro QR, obdĺžnikový Micro QR (rMQR) |
| Ďalšie 2D kódy | Data Matrix, Aztec, PDF417, MaxiCode |
| Obchod | EAN-13, EAN-8, UPC-A, UPC-E |
| Ďalšie čiarové kódy | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

Kód Aztec mimo stredu snímky, prípadne veľmi naklonený Aztec alebo PDF417, môže čítačke uniknúť. Neviete, ako sa volá kód, ktorý máte pred sebou? Príručka ukazuje [každý formát na skutočnom predmete](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) (po anglicky).

## Časté chyby

| Čo vidíte | Prečo | Čo s tým |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | Súbor je PDF, fotka HEIC alebo webová stránka uložená ako `.png` | Preveďte ho do PNG, JPEG, WebP alebo GIF |
| `exceeds limit`<br>`QRS-002` alebo `QRS-003` | Jedna strana obrázka má vyše 10&nbsp;000 pixelov alebo má celý obrázok vyše 64&nbsp;miliónov pixelov | Zmenšite obrázok alebo pri súboroch, ktorým dôverujete, zvýšte limit |
| `buffer length … does not match expected …`<br>`QRS-004` | Obraz z kamery nie je vo formáte RGBA | Pošlite presne `width * height * 4` bajtov v poradí RGBA |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | Názvy formátov musia byť rovnaké ako v správe | Napíšte `qr_code`. Chybové hlásenie vypíše všetky názvy |
| Niektoré kódy chýbajú a `trace.budget_exhausted` má hodnotu `true` | Hľadanie ukončil časový limit | Dajte mu viac času: `--budget-ms 0`, v JavaScripte `budgetMs: 0`, v Pythone `budget_ms=0` |

## Časté otázky

**Kód vidím, prečo ho čítačka nenájde?**<br>Väčšinou je príliš malý, rozmazaný, orezaný alebo vytlačený bez bieleho okraja. Odfoťte ho znova zblízka a priamo spredu a skúste to s `--budget-ms 0`. Osem príčin na obrázkoch: [prečo QR kód nefunguje](https://qrcode-ai-com.github.io/sk/qr-kod-nefunguje/).

**Prečíta viac kódov z jednej fotky?**<br>Áno. Jedno skenovanie hľadá všetky formáty a vráti každý kód s jeho polohou. Ak čakáte iba niektoré formáty, vymenujte ich: `--formats ean13,code128`.

**A čo poškodený QR kód alebo kód zakrytý logom?**<br>Často sa aj tak prečíta, pretože oprava chýb doplní, čo chýba. Keď je však zakrytá príliš veľká časť, text už neobnoví žiadna čítačka.

**Posielajú sa moje obrázky na internet?**<br>Nie. Čítačka beží vo vašom programe, neotvára žiadne spojenie a žiadne obrázky neposiela. Sieť potrebujete iba pri inštalácii.

**Ako prečítam QR kód v PDF?**<br>Najprv preveďte každú stranu na obrázok, napríklad príkazom `pdftoppm -r 200 -png file.pdf page`, a potom obrázky prečítajte.

**Je zadarmo aj pre komerčný produkt?**<br>Áno. Stačí zachovať texty licencií, ktoré sú súčasťou balíčka.

## QR Code AI

Jadro vzniklo pre QR Code AI. Chcete niečo naskenovať hneď? Otvorte [online čítačku QR kódov](https://qrcode-ai.com/sk-SK/%C4%8D%C3%ADta%C4%8Dka-qr-k%C3%B3dov) alebo [online čítačku čiarových kódov](https://qrcode-ai.com/sk-SK/%C4%8D%C3%ADta%C4%8Dka-%C4%8Diarov%C3%BDch-k%C3%B3dov). Obe fungujú s kamerou, súborom aj vloženým obrázkom a bez účtu. Pre iPhone a Android je tu [aplikácia na skenovanie QR kódov](https://qrcode-ai.com/sk-SK/%C4%8D%C3%ADta%C4%8Dka-qr-k%C3%B3dov/app) a [aplikácia na skenovanie čiarových kódov](https://qrcode-ai.com/sk-SK/%C4%8D%C3%ADta%C4%8Dka-%C4%8Diarov%C3%BDch-k%C3%B3dov/app). Sú zadarmo, bez reklám a fungujú aj bez internetu.

Tento projekt kódy číta, ale nevytvára. Na to je [generátor QR kódov](https://qrcode-ai.com/sk-SK/vytvorte-qr-k%C3%B3d), kde kódu dáte vlastné logo a farby, a [generátor čiarových kódov](https://qrcode-ai.com/sk-SK/gener%C3%A1tor-%C4%8Diarov%C3%BDch-k%C3%B3dov) pre EAN-13, UPC-A, Code 128 alebo Data Matrix. Slovenské návody ukazujú, ako pridať [čítanie QR kódov](https://qrcode-ai.com/sk-SK/%C4%8D%C3%ADta%C4%8Dka-qr-k%C3%B3dov/integrations) a [čítanie čiarových kódov](https://qrcode-ai.com/sk-SK/%C4%8D%C3%ADta%C4%8Dka-%C4%8Diarov%C3%BDch-k%C3%B3dov/integrations) do nástrojov, ktoré už používate. Všetko ostatné je na [qrcode-ai.com](https://qrcode-ai.com/sk-SK).

## Dokumentácia, pomoc a licencia

Nájdete tu aj krátky návod v slovenčine: [ako načítať QR kód alebo čiarový kód z fotky](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/sk).

Podrobná dokumentácia je v angličtine: [príručka s cvičeniami](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), [príkaz `qrscan`](../api/cli.mdx), stránky o [Node.js](../api/node.mdx), [prehliadači](../api/wasm.mdx), [Pythone](https://qrcode-barcode-scanner.readthedocs.io/en/latest/) a [Ruste](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/), [správa pole po poli](../api/report.mdx) a [porovnanie s inými čítačkami](../comparison.mdx).

Máte kód, ktorý sa nedá prečítať? Založte [hlásenie](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) s fotkou a verziou, ktorú používate. Bezpečnostné chyby hláste podľa [bezpečnostných zásad](../../SECURITY.md) (po anglicky).

Zdrojový kód projektu má [licenciu MIT](../../LICENSE), balíčky, ktoré obsahujú jadro, majú `MIT AND Apache-2.0 AND ISC`. Môžete ich používať, upravovať aj šíriť ďalej, a to aj v platenom produkte, ak zachováte texty licencií. [Sprievodca licenciami](../../LICENSING.md) (po anglicky) preberá každý balíček.

<sub>Názvy a logá jazykov a nástrojov patria ich vlastníkom. Tu iba označujú daný nástroj a neznamenajú partnerstvo. Značky, podujatie a ceny na obrázkoch sú vymyslené.</sub>
