<p align="center">
  <b>Íslenska</b>&nbsp;· <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>Fleiri tungumál</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/is-IS">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-is-dark.webp?v=55fbf1607be7">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-is-light.webp?v=445fb8f85fa5" alt="Ein vél, skrifuð í Rust, les QR-kóðann á tónleikaplakati, EAN-13-strikamerkið á gosdós og Aztec-kóðann á brottfararspjaldi, fyrir Rust, Node.js, vafrann, Python, Go, PHP og skipanalínuna" width="100%">
    </picture>
  </a>
</p>

# QR-kóðaskanni og strikamerkjaskanni með opnum kóða

Þessi QR-kóðaskanni er með opnum kóða, les líka strikamerki og keyrir á þinni eigin tölvu eða inni í þínu eigin forriti. Gefðu honum ljósmynd, skjámynd eða mynd úr myndavél og þú færð textann, sniðið og staðsetninguna fyrir hvern QR-kóða og hvert strikamerki. Þú notar hann sem skipunina `qrscan` eða sem forritasafn fyrir JavaScript, Python, Rust, .NET, Go, PHP, Swift, Kotlin og Flutter. Kóðarnir eru lesnir á þínu tæki og engin mynd er send neitt.

[![Útgáfa](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=%C3%9Atg%C3%A1fa&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![MIT-leyfi](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=Leyfi)](../../LICENSING.md)

[Fyrstu skrefin](#fyrstu-skrefin) · [Dæmi](#dæmi-á-myndum) · [Uppsetning](#uppsetning) · [Myndavél](#að-skanna-með-myndavél) · [Snið](#studd-snið) · [Villur](#algengar-villur) · [Spurningar](#algengar-spurningar)

## Til hvers er hann

- **Pakkar og lager.** Ein mynd af merkimiðanum gefur þér bæði pakkanúmerið og vörunúmerið. Þú þarft ekki að slá neitt inn aftur.
- **Vörur í hillunni.** EAN-13-númer vöru, eða GS1 Data Matrix á kassa með GTIN, lotunúmeri og fyrningardagsetningu.
- **Miðar og brottfararspjöld.** Textinn í QR-, Aztec- og PDF417-kóðum. Þitt eigið kerfi ákveður svo hvort miðinn er í gildi.
- **Plaköt, matseðlar og umbúðir.** Athugaðu fyrir prentun hvort enn sé hægt að lesa QR-kóða með merki og litum.
- **Skjámyndir.** Náðu í tengilinn úr QR-kóða á skjánum án þess að taka upp símann.

## Fyrstu skrefin

<p align="center">
  <a href="../assets/scenes/is/parcel.jpg"><img src="../assets/scenes/is/parcel.jpg" alt="Mosagrænn pakki með bláberjum og týtuberjum í kring. Á merkimiðanum er dökkgrænn QR-kóði á ljósgrænum grunni og langt strikamerki fyrir neðan" width="100%"></a>
</p>

Á merkimiðanum á þessum bláberjapakka eru einn QR-kóði og eitt strikamerki. Settu upp `qrscan` með Homebrew á macOS eða Linux ([Windows og önnur kerfi](#skipanalína)) og lestu svo myndina:

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/is/parcel.jpg
qrscan parcel.jpg --plain
```

Ein skönnun skilar báðum kóðunum: tenglinum úr QR-kóðanum og vörunúmerinu úr strikamerkinu.

```text
qr_code	https://qrcode-ai.com/is-IS
code128	STOCK-4827
```

Hér skrifar `--plain` eina línu fyrir hvern kóða, með sniði hans og texta. Án `--plain` skrifar `qrscan parcel.jpg` alla skýrsluna sem JSON, með staðsetningu hvers kóða á myndinni, og `qrscan parcel.jpg --pretty` sýnir samantekt sem er auðvelt að lesa.

Viltu prófa án þess að setja neitt upp? Þessi [sýnisíða](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/is/) les myndirnar þínar beint í vafranum með sömu vél.

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/is/myndbond/rust-lesa-qr-koda-strikamerki-mynd/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="Sjáðu skannann að störfum" width="640"></a>
</p>

**[Sjáðu skannann að störfum](https://qrcode-ai-com.github.io/is/myndbond/rust-lesa-qr-koda-strikamerki-mynd/)**<br>
Myndbandið fer hægt inn í eina skönnun: ferningarnir, hornin, stafirnir og hvað gerist þegar kirsuberjasafi lekur á kóðann. Með íslenskum texta.<!-- /qrcode-ai-readme-film:v1 -->

## Dæmi á myndum

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/is/market.jpg"><img src="../assets/scenes/is/market.jpg" alt="Markaðsborð séð að ofan: jarðarber, nýjar kartöflur, dill, þrír merkimiðar og kvittun með alls fimm prentuðum kóðum" width="100%"></a>
      <p><b>Margir kóðar í einu</b><br>Þrír merkimiðar og kvittun, fimm kóðar, fimm snið:</p>
      <p>QR-kóði: <code>https://qrcode-ai.com/is-IS</code><br>EAN-13: <code>2400612002405</code><br>Data Matrix: <code>KASSI-07</code><br>Code 128: <code>48120612</code><br>Aztec: <code>ISK 3800</code>, það er 3.800 krónur</p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="Upplitað plakat á fjólubláum vegg: af QR-kóðanum er aðeins eftir ljósfjólublár litur á kremlituðum grunni" width="100%"></a>
      <p><b>Upplitaður kóði</b><br>Þetta plakat hefur hangið í sólinni mánuðum saman. Liturinn hefur dofnað, enn er hægt að lesa QR-kóðann en einkunnin hefur fallið í 55 af 100. <a href="../assets/samples/poster-clear.jpg">Þegar það var nýtt</a> fékk plakatið 92.</p>
      <p>QR-kóði: <code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="Gosdós með blóðappelsínubragði, teiknuðum ref og skýrt prentuðu strikamerki á hliðinni" width="100%"></a>
      <p><b>Skýrt strikamerki</b><br>Gosdós, rétt eins og við búðarkassann. Skanninn les alla þrettán tölustafina:</p>
      <p>EAN-13: <code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="Kaffibolli og smjördeigshorn á sólríku kaffihúsaborði, enginn kóði á myndinni" width="100%"></a>
      <p><b>Enginn kóði</b><br>Kaffi, smjördeigshorn og ekkert til að skanna. Listinn <code>detections</code> er tómur og <code>qrscan</code> lýkur með lokakóðanum <code>1</code>. Það er svar, ekki bilun.</p>
    </td>
  </tr>
</table>

Til að lesa myndina af markaðsborðinu á eigin spýtur skaltu fjarlægja tímamörkin með `--budget-ms 0`:

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/is/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

[Prófunarmyndirnar](../assets/scenes/README.md) átta og nákvæmur texti hvers kóða eru í kóðasafninu (á ensku).

## Uppsetning

Allir pakkarnir nota sömu vélina og skýrslan er alls staðar eins byggð upp. Útgefna útgáfan er 0.16.0. Síður pakkanna og viðbótaverslanirnar eru að mestu á ensku.

### Skipanalína

Á macOS og Linux er skipunin sett upp úr [Homebrew-safninu](https://github.com/qrcode-ai-com/homebrew-tap) með `brew install qrcode-ai-com/tap/qrscan`. Á Windows notarðu [Scoop-safnið](https://github.com/qrcode-ai-com/scoop-bucket):

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

Einnig eru til pakkar fyrir Debian, Ubuntu, Fedora, Arch Linux, Nix og Termux. Skipunin fyrir hvert kerfi er á [uppsetningarsíðunni](https://qrcode-ai-com.github.io/is/setja-upp-strikamerkjalesara/).

### JavaScript

Einn pakki er [fyrir Node.js](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) og annar [fyrir vafrann](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm), sem byggir á WebAssembly:

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

Svona lestu myndina af pakkanum með Node.js:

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

Á vefsíðu er `file` skráin sem gesturinn velur. Skráin fer aldrei úr vafranum hans:

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

[PyPI-pakkinn](https://pypi.org/project/qrcode-barcode-scanner/) er settur upp með `pip`:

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

Vélin sjálf er [forritasafn á crates.io](https://crates.io/crates/qrcode-barcode-scanner):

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

### Docker-gámur

[Opinbera Docker-myndin](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) les ljósmynd úr núverandi möppu án nettengingar, á Linux með AMD64 eða ARM64:

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### Farsímaforrit og önnur forritunarmál

| Kerfi | Uppsetning |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android, í Kotlin<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS og macOS, í Swift<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C# og .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

Pakkarnir fyrir Go og PHP keyra skipunina `qrscan`, svo settu hana upp fyrst. Fyrir Android bætirðu safninu `https://jitpack.io` við í Gradle. Í [leiðbeiningum um val á pakka](../guides/choosing-a-surface.mdx) (á ensku) stendur á hvaða kerfum pakkarnir fyrir Flutter, Android og iOS hafa verið prófaðir.

Viltu frekar byrja á forritunarmálinu þínu? Íslensku síðurnar um [SDK fyrir QR-kóða](https://qrcode-ai.com/is-IS/qr-k%C3%B3%C3%B0askanni/sdk) og [SDK fyrir strikamerki](https://qrcode-ai.com/is-IS/strikamerkjaskanni/sdk) kynna pakkana einn af öðrum með fyrsta kóðadæmi.

### Ritlar, vafri og sjálfvirkni

| Hvar | Hvað þú getur gert |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner), og [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) fyrir svipaða ritla | Hægrismella á mynd í verkefninu og sjá textann í hverjum kóða<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/en-US/firefox/addon/qr-code-barcode-scanner/) (á ensku)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | Lesa QR-kóða eða strikamerki af vefsíðu, skjámynd eða úr skrá |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | Setja textann úr kóðum á mynd í hvelfingunni þinni inn í minnispunkt |
| [WordPress](https://is.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | Setja skanna á síðu á vefnum þínum með blokk eða stuttkóða |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | Bæta skannaeiningu við síður vefsins |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | Stöðva útgáfu þegar kóða sem á að vera á mynd í kóðasafninu vantar |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | Lesa myndir í verkflæði á þínum eigin netþjóni. Sett upp úr valmyndinni community nodes:<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | Lesa myndirnar sem fara í gegnum flæði<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | Hægrismella á mynd við hliðina á minnisbókunum þínum<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [Forritunarfulltrúar](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | Gervigreindarfulltrúi les kóðana á mynd í verkefninu í gegnum MCP-þjón<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

[Listinn í heild](../../distribution/README.md) (á ensku) sýnir stöðu hvers pakka og hverrar viðbótar.

## Að skanna með myndavél

Á vefsíðu opnar WebAssembly-pakkinn myndavélina, velur þá aftari á síma og les ramma fyrir ramma:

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

Föllin `showCodes` og `showMessage` skrifar þú. Vafrinn opnar myndavélina aðeins á HTTPS-síðu eða á `localhost`, og aðeins þegar gesturinn hefur samþykkt það. Tengill sem hefur verið lesinn opnast aldrei af sjálfu sér. [Leiðbeiningarnar fyrir vafra](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (á ensku) sýna líka hvernig þú teiknar ramma utan um hvern kóða á myndinni.

## Að kanna gæði QR-kóða

QR-kóði sem hægt er að lesa á skjánum getur orðið ólæsilegur þegar hann er prentaður lítill. Forstillingin `full` reynir á kóðann: stærð, móða, birtuskil, sjónarhorn, snúningur, lýsing, hvít spássía og svigrúm til villuleiðréttingar. Þú færð einkunn frá 0 til 100 og nokkur ráð. Í skriftu tekst þessi lína aðeins ef plakatið fær að minnsta kosti 70:

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| Forstilling | Hvenær þú velur hana |
|---|---|
| `full` | Sjálfgefið: ítarlegasta leitin, með gæðaeinkunn |
| `fast` | Fljótara svar fyrir skýrar myndir |
| `frame` | Myndir úr myndavél, án einkunnar |

Mælingarnar fylgja meginreglum staðalsins ISO 15415 og koma ekki í stað vottunar. [Hvernig einkunnin er reiknuð](../SCORING.md) er útskýrt á ensku.

## Studd snið

| Flokkur | Snið |
|---|---|
| QR-kóðar | QR Code, Micro QR, rétthyrndur Micro QR (rMQR) |
| Aðrir tvívíðir kóðar | Data Matrix, Aztec, PDF417, MaxiCode |
| Verslun | EAN-13, EAN-8, UPC-A, UPC-E |
| Önnur strikamerki | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

Aztec-kóði sem er ekki á miðri mynd, eða mjög hallandi Aztec- eða PDF417-kóði, getur stundum farið fram hjá skannanum. Veistu ekki hvað kóðinn fyrir framan þig heitir? Leiðbeiningarnar sýna [hvert snið á raunverulegum hlut](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) (á ensku).

## Algengar villur

| Það sem þú sérð | Hvers vegna | Hvað þú gerir |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | Skráin er PDF, HEIC-ljósmynd eða vefsíða sem var vistuð sem `.png` | Breyttu henni í PNG, JPEG, WebP eða GIF |
| `exceeds limit`<br>`QRS-002` eða `QRS-003` | Ein hlið myndarinnar er yfir 10.000 dílar, eða öll myndin er yfir 64 milljónir díla | Minnkaðu myndina eða hækkaðu mörkin fyrir skrár sem þú treystir |
| `buffer length … does not match expected …`<br>`QRS-004` | Myndin úr myndavélinni er ekki í RGBA | Sendu nákvæmlega `width * height * 4` bæti í röðinni RGBA |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | Heiti sniðanna verða að vera eins og í skýrslunni | Skrifaðu `qr_code`. Villuboðin telja upp öll heitin |
| Kóða vantar og `trace.budget_exhausted` er `true` | Tímamörkin stöðvuðu leitina | Gefðu honum meiri tíma: `--budget-ms 0`, í JavaScript `budgetMs: 0`, í Python `budget_ms=0` |

## Algengar spurningar

**Ég sé kóðann, af hverju finnst hann ekki?**<br>Oftast er kóðinn of lítill, óskýr, skorinn af eða prentaður án hvítrar spássíu. Taktu myndina aftur nær og beint að framan og prófaðu með `--budget-ms 0`. Átta ástæður með myndum: [af hverju QR-kóði virkar ekki](https://qrcode-ai-com.github.io/is/qr-kodi-virkar-ekki/).

**Getur hann lesið marga kóða á einni mynd?**<br>Já. Ein skönnun leitar að öllum sniðum og skilar hverjum kóða með staðsetningu hans. Ef þú átt aðeins von á ákveðnum sniðum skaltu nefna þau: `--formats ean13,code128`.

**En QR-kóði sem er skemmdur eða hulinn af merki?**<br>Oft er samt hægt að lesa hann, því villuleiðréttingin fyllir í eyðurnar. Ef of stór hluti er hulinn getur enginn skanni endurheimt textann.

**Eru myndirnar mínar sendar á netið?**<br>Nei. Skanninn keyrir inni í forritinu þínu, opnar engar tengingar og sendir engar myndir. Aðeins þarf nettengingu við uppsetninguna.

**Hvernig les ég QR-kóða í PDF-skjali?**<br>Breyttu fyrst hverri síðu í mynd, til dæmis með `pdftoppm -r 200 -png file.pdf page`, og lestu svo myndirnar.

**Er hann ókeypis, líka í söluvöru?**<br>Já. Þú þarft bara að halda leyfistextunum sem fylgja pakkanum.

## QR Code AI

Vélin var skrifuð fyrir QR Code AI. Ef þú vilt skanna eitthvað strax skaltu opna [QR-kóðaskannann á netinu](https://qrcode-ai.com/is-IS/qr-k%C3%B3%C3%B0askanni) eða [strikamerkjaskannann á netinu](https://qrcode-ai.com/is-IS/strikamerkjaskanni). Báðir virka með myndavél, skrá eða mynd sem þú límir inn, án aðgangs. Fyrir iPhone og Android eru til [forrit sem skannar QR-kóða](https://qrcode-ai.com/is-IS/qr-k%C3%B3%C3%B0askanni/app) og [forrit sem skannar strikamerki](https://qrcode-ai.com/is-IS/strikamerkjaskanni/app). Þau eru ókeypis, án auglýsinga, og virka líka án nettengingar.

Þetta verkefni les kóða en býr þá ekki til. Til þess geturðu [búið til QR-kóða](https://qrcode-ai.com/is-IS/qr-code-generator) með þínu eigin merki og litum eða notað [strikamerkjagerðina](https://qrcode-ai.com/is-IS/b%C3%BAa-til-strikamerki) fyrir EAN-13, UPC-A, Code 128 eða Data Matrix. Íslenskar leiðbeiningar sýna hvernig þú bætir [lestri QR-kóða](https://qrcode-ai.com/is-IS/qr-k%C3%B3%C3%B0askanni/integrations) og [lestri strikamerkja](https://qrcode-ai.com/is-IS/strikamerkjaskanni/integrations) við verkfærin sem þú notar nú þegar. Allt annað er á [qrcode-ai.com](https://qrcode-ai.com/is-IS).

## Skjöl, hjálp og leyfi

Einnig er til stuttur leiðarvísir á íslensku: [að skanna QR-kóða eða strikamerki af mynd](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/is).

Ítarlegu skjölin eru á ensku: [handbókin með æfingum](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), [skipunin `qrscan`](../api/cli.mdx), síðurnar um [Node.js](../api/node.mdx), [vafrann](../api/wasm.mdx), [Python](https://qrcode-barcode-scanner.readthedocs.io/en/latest/) og [Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/), [skýrslan reit fyrir reit](../api/report.mdx) og [samanburður við aðra skanna](../comparison.mdx).

Ertu með kóða sem ekki er hægt að lesa? Opnaðu [mál](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) með myndinni og útgáfunni sem þú notar. Öryggisgalla á að tilkynna samkvæmt [öryggisstefnunni](../../SECURITY.md) (á ensku).

Kóði verkefnisins er með [MIT-leyfi](../../LICENSE) og pakkarnir sem innihalda vélina eru með `MIT AND Apache-2.0 AND ISC`. Þú mátt nota þá, breyta þeim og dreifa þeim, líka í vöru sem kostar, svo lengi sem þú heldur leyfistextunum. [Leyfishandbókin](../../LICENSING.md) (á ensku) fer yfir hvern pakka.

<sub>Heiti og merki forritunarmála og verkfæra tilheyra eigendum þeirra. Hér sýna þau aðeins hvaða verkfæri um ræðir og þýða ekki að um samstarf sé að ræða. Vörumerkin, viðburðurinn og verðin á myndunum eru uppspuni.</sub>
