<p align="center">
  <b>Čeština</b>&nbsp;· <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>Další jazyky</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/cs-CZ">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-cs-dark.webp?v=d57ec6ac3402">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-cs-light.webp?v=4c23750e0c34" alt="Jediné jádro napsané v Rustu čte QR kód z koncertního plakátu, čárový kód EAN-13 z plechovky limonády a kód Aztec z palubní vstupenky, pro Rust, Node.js, prohlížeč, Python, Go, PHP a příkazový řádek" width="100%">
    </picture>
  </a>
</p>

# Čtečka QR kódů a čárových kódů s otevřeným zdrojovým kódem

Tato čtečka QR kódů a čárových kódů má otevřený zdrojový kód a běží na vašem počítači nebo ve vašem programu. Dejte jí fotku, snímek obrazovky nebo obraz z kamery a dostanete text, formát a polohu každého QR kódu i každého čárového kódu. Používá se příkazem `qrscan` nebo jako knihovna pro JavaScript, Python, Rust, .NET, Go, PHP, Swift, Kotlin a Flutter. Kódy se čtou na vašem zařízení a žádný obrázek se nikam neposílá.

[![Verze](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=Verze&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![Licence MIT](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=Licence)](../../LICENSING.md)

[Rychlý start](#rychlý-start) · [Příklady](#příklady-na-obrázcích) · [Instalace](#instalace) · [Kamera](#skenování-kamerou) · [Formáty](#podporované-formáty) · [Chyby](#časté-chyby) · [Otázky](#časté-otázky)

## K čemu se hodí

- **Balíky a sklad.** Jediná fotka štítku vám dá číslo zásilky i kód zboží. Nic nemusíte přepisovat.
- **Zboží v regálu.** Číslo EAN-13 výrobku nebo GS1 Data Matrix na krabičce s GTIN, šarží a datem spotřeby.
- **Vstupenky a palubní vstupenky.** Text z QR kódu, kódu Aztec nebo PDF417. Jestli vstupenka platí, už rozhodne váš systém.
- **Plakáty, jídelní lístky a obaly.** Před tiskem si ověříte, že se QR kód s logem a barvami pořád dá přečíst.
- **Snímky obrazovky.** Získáte odkaz z QR kódu na obrazovce, aniž byste vytahovali telefon.

## Rychlý start

<p align="center">
  <a href="../assets/scenes/cs/parcel.jpg"><img src="../assets/scenes/cs/parcel.jpg" alt="Levandulově modrý balík mezi meruňkami a levandulí. Na štítku je tmavě fialový QR kód na světle fialovém podkladu a pod ním dlouhý čárový kód" width="100%"></a>
</p>

Na štítku tohoto balíku s meruňkami je jeden QR kód a jeden čárový kód. Nainstalujte `qrscan` přes Homebrew na macOS nebo Linuxu ([Windows a další systémy](#příkazový-řádek)) a pak přečtěte obrázek:

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/cs/parcel.jpg
qrscan parcel.jpg --plain
```

Jedno skenování vrátí oba kódy: odkaz z QR kódu a kód zboží z čárového kódu.

```text
qr_code	https://qrcode-ai.com/cs-CZ
code128	STOCK-4827
```

`--plain` tu pro každý kód vypíše jeden řádek s jeho formátem a textem. Bez `--plain` vypíše `qrscan parcel.jpg` celou zprávu ve formátu JSON včetně polohy každého kódu na obrázku a `qrscan parcel.jpg --pretty` ukáže přehledné shrnutí.

Chcete to zkusit bez instalace? Tato [ukázková stránka](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/cs/) čte vaše obrázky přímo v prohlížeči stejným jádrem.

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/cs/videa/rust-qr-kody-carove-kody-z-obrazku/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="Podívejte se, jak čtečka funguje" width="640"></a>
</p>

**[Podívejte se, jak čtečka funguje](https://qrcode-ai-com.github.io/cs/videa/rust-qr-kody-carove-kody-z-obrazku/)**<br>
Tohle video jde pomalu dovnitř jednoho skenu: čtverečky, rohy, písmena a co se stane, když na kód kápne třešňová šťáva. S titulky.<!-- /qrcode-ai-readme-film:v1 -->

## Příklady na obrázcích

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/cs/market.jpg"><img src="../assets/scenes/cs/market.jpg" alt="Stůl na trhu při pohledu shora: švestky, papriky, lišky, tři štítky a účtenka, dohromady pět vytištěných kódů" width="100%"></a>
      <p><b>Několik kódů najednou</b><br>Tři štítky a účtenka, pět kódů, pět formátů:</p>
      <p>QR kód: <code>https://qrcode-ai.com/cs-CZ</code><br>EAN-13: <code>2400612002405</code><br>Data Matrix: <code>BEDNA-07</code><br>Code 128: <code>48120612</code><br>Aztec: <code>CZK 360</code>, tedy 360 korun</p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="Vybledlý plakát na fialové stěně: z QR kódu zbyla jen světle fialová na krémovém podkladu" width="100%"></a>
      <p><b>Vybledlý kód</b><br>Tento plakát visel měsíce na slunci. Barva vybledla, QR kód se ještě přečte, ale jeho skóre kleslo na 55 ze 100. <a href="../assets/samples/poster-clear.jpg">Když byl nový</a>, měl 92.</p>
      <p>QR kód: <code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="Plechovka limonády z červených pomerančů s nakreslenou liškou a ostře vytištěným čárovým kódem na boku" width="100%"></a>
      <p><b>Čistý čárový kód</b><br>Plechovka limonády, přesně jako u pokladny. Čtečka přečte všech třináct číslic:</p>
      <p>EAN-13: <code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="Šálek kávy a croissant na sluncem zalitém stolku v kavárně, na obrázku není žádný kód" width="100%"></a>
      <p><b>Žádný kód</b><br>Káva, croissant a nic ke čtení. Seznam <code>detections</code> je prázdný a <code>qrscan</code> skončí s návratovým kódem <code>1</code>. To je odpověď, ne porucha.</p>
    </td>
  </tr>
</table>

Chcete si obrázek z trhu přečíst sami? Zrušte časový limit volbou `--budget-ms 0`:

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/cs/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

Osm [ukázkových obrázků](../assets/scenes/README.md) a přesný text každého kódu najdete v repozitáři (anglicky).

## Instalace

Všechny balíčky používají stejné jádro a zpráva má všude stejnou podobu. Vydaná verze je 0.16.0. Stránky balíčků a obchody s rozšířeními jsou většinou v angličtině.

### Příkazový řádek

Na macOS a Linuxu nainstalujete příkaz z [repozitáře Homebrew](https://github.com/qrcode-ai-com/homebrew-tap) pomocí `brew install qrcode-ai-com/tap/qrscan`. Na Windows použijte [repozitář Scoop](https://github.com/qrcode-ai-com/scoop-bucket):

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

Balíčky jsou i pro Debian, Ubuntu, Fedoru, Arch Linux, Nix a Termux. Příkaz pro každý systém je na [stránce instalace](https://qrcode-ai-com.github.io/cs/instalace-ctecky-qr-kodu/).

### JavaScript

Jeden balíček je [pro Node.js](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner), druhý [pro prohlížeč](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm), postavený na WebAssembly:

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

Takto přečtete obrázek balíku v Node.js:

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

Na webové stránce je `file` soubor, který vybere návštěvník. Ten soubor nikdy neopustí jeho prohlížeč:

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

[Balíček z PyPI](https://pypi.org/project/qrcode-barcode-scanner/) nainstaluje `pip`:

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

Samotné jádro je [knihovna na crates.io](https://crates.io/crates/qrcode-barcode-scanner):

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

### Kontejner Docker

[Veřejný obraz](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) přečte fotku z aktuální složky bez přístupu k síti, na Linuxu AMD64 i ARM64:

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### Mobilní aplikace a další jazyky

| Platforma | Instalace |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android, v Kotlinu<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS a macOS, ve Swiftu<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C# a .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

Balíčky pro Go a PHP spouštějí příkaz `qrscan`, proto nejdřív nainstalujte ten. Pro Android přidejte do Gradle repozitář `https://jitpack.io`. Na kterých systémech jsme balíčky pro Flutter, Android a iOS vyzkoušeli, popisuje [průvodce výběrem balíčku](../guides/choosing-a-surface.mdx) (anglicky).

Raději začnete od svého programovacího jazyka? České stránky o [SDK pro QR kódy](https://qrcode-ai.com/cs-CZ/%C4%8Dte%C4%8Dka-qr-k%C3%B3d%C5%AF/sdk) a [SDK pro čárové kódy](https://qrcode-ai.com/cs-CZ/%C4%8Dte%C4%8Dka-%C4%8D%C3%A1rov%C3%BDch-k%C3%B3d%C5%AF/sdk) představují jeden balíček po druhém, vždy s prvním příkladem kódu.

### Editory, prohlížeč a automatizace

| Kde | Co tam můžete dělat |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner), pro podobné editory [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) | Kliknout pravým tlačítkem na obrázek v projektu a zobrazit text každého kódu<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/cs/firefox/addon/qr-code-barcode-scanner/)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | Přečíst QR kód nebo čárový kód z webové stránky, snímku obrazovky nebo souboru |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | Vložit do poznámky text kódů z obrázku ve vašem trezoru |
| [WordPress](https://cs.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | Přidat čtečku na stránku webu pomocí bloku nebo shortcodu |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | Přidat modul čtečky na stránky webu |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | Zastavit vydání, když na obrázku v repozitáři chybí očekávaný kód |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | Číst obrázky v pracovním postupu na vlastním serveru. Instaluje se z nabídky community nodes:<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | Číst obrázky, které procházejí tokem<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | Kliknout pravým tlačítkem na obrázek uložený vedle vašich notebooků Jupyter<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [Programovací agenti](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | Agent s umělou inteligencí přečte kódy z obrázku projektu přes server MCP<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

[Úplný seznam](../../distribution/README.md) (anglicky) ukazuje stav každého balíčku a každého rozšíření.

## Skenování kamerou

Na webové stránce balíček WebAssembly spustí kameru, na telefonu vybere zadní a čte snímek po snímku:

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

Funkce `showCodes` a `showMessage` píšete vy. Prohlížeč spustí kameru jen na stránce HTTPS nebo na `localhost`, a to až po souhlasu návštěvníka. Přečtený odkaz se nikdy neotevře sám. [Příručka pro prohlížeč](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (anglicky) ukazuje i to, jak každý kód v obraze orámovat.

## Kontrola kvality QR kódu

QR kód, který se přečte na obrazovce, nemusí jít přečíst, když ho vytisknete malý. Profil `full` kód důkladně prověří: velikost, rozostření, kontrast, perspektivu, natočení, světlo, bílý okraj i rezervu pro opravu chyb. Dostanete skóre od 0 do 100 a několik rad. Ve skriptu tento řádek uspěje, jen když plakát získá aspoň 70:

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| Profil | Kdy ho zvolit |
|---|---|
| `full` | Výchozí: nejdůkladnější hledání se skóre kvality |
| `fast` | Rychlejší odpověď u ostrých obrázků |
| `frame` | Obraz z kamery, bez skóre |

Měření vycházejí ze zásad normy ISO 15415 a nenahrazují certifikaci. [Výpočet skóre](../SCORING.md) je vysvětlen anglicky.

## Podporované formáty

| Skupina | Formáty |
|---|---|
| QR kódy | QR Code, Micro QR, obdélníkový Micro QR (rMQR) |
| Další 2D kódy | Data Matrix, Aztec, PDF417, MaxiCode |
| Obchod | EAN-13, EAN-8, UPC-A, UPC-E |
| Další čárové kódy | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

Kód Aztec mimo střed snímku, případně hodně nakloněný Aztec nebo PDF417, může čtečce uniknout. Nevíte, jak se jmenuje kód, který máte před sebou? Příručka ukazuje [každý formát na skutečném předmětu](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) (anglicky).

## Časté chyby

| Co vidíte | Proč | Co s tím |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | Soubor je PDF, fotka HEIC nebo webová stránka uložená jako `.png` | Převeďte ho do PNG, JPEG, WebP nebo GIF |
| `exceeds limit`<br>`QRS-002` nebo `QRS-003` | Jedna strana obrázku má přes 10&nbsp;000 pixelů nebo má celý obrázek přes 64&nbsp;milionů pixelů | Zmenšete obrázek nebo u souborů, kterým věříte, zvyšte limit |
| `buffer length … does not match expected …`<br>`QRS-004` | Obraz z kamery není ve formátu RGBA | Pošlete přesně `width * height * 4` bajtů v pořadí RGBA |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | Názvy formátů musí být stejné jako ve zprávě | Napište `qr_code`. Chybová zpráva vypíše všechny názvy |
| Některé kódy chybí a `trace.budget_exhausted` má hodnotu `true` | Hledání ukončil časový limit | Dejte mu víc času: `--budget-ms 0`, v JavaScriptu `budgetMs: 0`, v Pythonu `budget_ms=0` |

## Časté otázky

**Kód vidím, proč ho čtečka nenajde?**<br>Většinou je moc malý, rozmazaný, oříznutý nebo vytištěný bez bílého okraje. Vyfoťte ho znovu zblízka a přímo zepředu a zkuste to s `--budget-ms 0`. Osm příčin na obrázcích: [proč QR kód nefunguje](https://qrcode-ai-com.github.io/cs/qr-kod-nefunguje/).

**Přečte víc kódů z jedné fotky?**<br>Ano. Jedno skenování hledá všechny formáty a vrátí každý kód s jeho polohou. Pokud čekáte jen některé formáty, vyjmenujte je: `--formats ean13,code128`.

**A co poškozený QR kód nebo kód zakrytý logem?**<br>Často se přečte, protože oprava chyb doplní, co chybí. Když je ale zakrytá příliš velká část, text už nedokáže obnovit žádná čtečka.

**Posílají se moje obrázky na internet?**<br>Ne. Čtečka běží ve vašem programu, neotevírá žádné spojení a žádné obrázky neposílá. Síť potřebujete jen při instalaci.

**Jak přečtu QR kód v PDF?**<br>Nejdřív převeďte každou stránku na obrázek, třeba příkazem `pdftoppm -r 200 -png file.pdf page`, a potom obrázky přečtěte.

**Je zdarma i pro komerční produkt?**<br>Ano. Stačí zachovat texty licencí, které jsou součástí balíčku.

## QR Code AI

Jádro vzniklo pro QR Code AI. Chcete něco naskenovat hned? Otevřete [online čtečku QR kódů](https://qrcode-ai.com/cs-CZ/%C4%8Dte%C4%8Dka-qr-k%C3%B3d%C5%AF) nebo [online čtečku čárových kódů](https://qrcode-ai.com/cs-CZ/%C4%8Dte%C4%8Dka-%C4%8D%C3%A1rov%C3%BDch-k%C3%B3d%C5%AF). Obě fungují s kamerou, souborem i vloženým obrázkem a bez účtu. Pro iPhone a Android je tu [aplikace na skenování QR kódů](https://qrcode-ai.com/cs-CZ/%C4%8Dte%C4%8Dka-qr-k%C3%B3d%C5%AF/app) a [aplikace na skenování čárových kódů](https://qrcode-ai.com/cs-CZ/%C4%8Dte%C4%8Dka-%C4%8D%C3%A1rov%C3%BDch-k%C3%B3d%C5%AF/app). Jsou zdarma, bez reklam a fungují i bez internetu.

Tento projekt kódy čte, ale nevytváří. Na to je [generátor QR kódů](https://qrcode-ai.com/cs-CZ/gener%C3%A1tor-qr-k%C3%B3d%C5%AF), kde kódu dáte vlastní logo a barvy, a [generátor čárových kódů](https://qrcode-ai.com/cs-CZ/gener%C3%A1tor-%C4%8D%C3%A1rov%C3%BDch-k%C3%B3d%C5%AF) pro EAN-13, UPC-A, Code 128 nebo Data Matrix. České návody ukazují, jak přidat [čtení QR kódů](https://qrcode-ai.com/cs-CZ/%C4%8Dte%C4%8Dka-qr-k%C3%B3d%C5%AF/integrations) a [čtení čárových kódů](https://qrcode-ai.com/cs-CZ/%C4%8Dte%C4%8Dka-%C4%8D%C3%A1rov%C3%BDch-k%C3%B3d%C5%AF/integrations) do nástrojů, které už používáte. Všechno ostatní je na [qrcode-ai.com](https://qrcode-ai.com/cs-CZ).

## Dokumentace, pomoc a licence

K dispozici je i krátký návod v češtině: [jak načíst QR kód nebo čárový kód z fotky](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/cs).

Podrobná dokumentace je v angličtině: [příručka s cvičeními](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), [příkaz `qrscan`](../api/cli.mdx), stránky o [Node.js](../api/node.mdx), [prohlížeči](../api/wasm.mdx), [Pythonu](https://qrcode-barcode-scanner.readthedocs.io/en/latest/) a [Rustu](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/), [zpráva pole po poli](../api/report.mdx) a [srovnání s jinými čtečkami](../comparison.mdx).

Máte kód, který nejde přečíst? Založte [hlášení](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) s fotkou a verzí, kterou používáte. Bezpečnostní chyby hlaste podle [bezpečnostních zásad](../../SECURITY.md) (anglicky).

Zdrojový kód projektu má [licenci MIT](../../LICENSE), balíčky, které obsahují jádro, mají `MIT AND Apache-2.0 AND ISC`. Můžete je používat, upravovat i šířit dál, a to i v placeném produktu, pokud zachováte texty licencí. [Průvodce licencemi](../../LICENSING.md) (anglicky) probírá každý balíček.

<sub>Názvy a loga jazyků a nástrojů patří jejich vlastníkům. Tady jen označují daný nástroj a neznamenají partnerství. Značky, akce a ceny na obrázcích jsou vymyšlené.</sub>
