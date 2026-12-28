<p align="center">
  <b>Suomi</b>&nbsp;· <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>Lisää kieliä</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/fi-FI">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-fi-dark.webp?v=f5498090fa5c">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-fi-light.webp?v=5deed69721be" alt="Yksi Rustilla kirjoitettu moottori lukee konserttijulisteen QR-koodin, limutölkin EAN-13-viivakoodin ja tarkastuskortin Aztec-koodin, ja sen saa Rustille, Node.js:lle, selaimelle, Pythonille, Golle, PHP:lle ja komentoriville" width="100%">
    </picture>
  </a>
</p>

# Viivakoodinlukija ja QR-koodinlukija avoimella lähdekoodilla

Tämä viivakoodinlukija on avointa lähdekoodia, lukee myös QR-koodit ja toimii omalla koneellasi tai oman ohjelmasi sisällä. Anna sille valokuva, kuvakaappaus tai kameran kuva, niin saat jokaisen QR-koodin ja viivakoodin tekstin, muodon ja sijainnin. Käytä sitä komennolla `qrscan` tai kirjastona. Kirjasto on saatavilla näille: JavaScript, Python, Rust, .NET, Go, PHP, Swift, Kotlin ja Flutter. Koodit luetaan omalla laitteellasi, eikä kuvia lähetetä minnekään.

[![Versio](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=Versio&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![MIT-lisenssi](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=Lisenssi)](../../LICENSING.md)

[Pika-aloitus](#pika-aloitus) · [Esimerkkejä](#esimerkkejä-kuvista) · [Asennus](#asennus) · [Kamera](#lukeminen-kameralla) · [Muodot](#tuetut-muodot) · [Virheet](#tavallisia-virheitä) · [Kysymyksiä](#usein-kysyttyä)

## Mihin siitä on apua

- **Paketit ja varasto.** Yksi kuva osoitelapusta antaa paketin numeron ja tuotekoodin. Mitään ei tarvitse näppäillä uudelleen.
- **Tuotteet hyllyssä.** Tuotteen EAN-13-numero tai pakkauksen GS1 Data Matrix, jossa on GTIN, eränumero ja viimeinen käyttöpäivä.
- **Liput ja tarkastuskortit.** QR-, Aztec- ja PDF417-koodien teksti. Lipun voimassaolon ratkaisee sen jälkeen oma järjestelmäsi.
- **Julisteet, ruokalistat ja pakkaukset.** Tarkista ennen painamista, että QR-koodi on yhä luettavissa logon ja värien kanssa.
- **Kuvakaappaukset.** Saat linkin ruudulla näkyvästä QR-koodista ottamatta puhelinta esiin.

## Pika-aloitus

<p align="center">
  <a href="../assets/scenes/fi/parcel.jpg"><img src="../assets/scenes/fi/parcel.jpg" alt="Sammalenvihreä paketti mustikoiden ja puolukoiden keskellä. Osoitelapussa on tummansininen QR-koodi vaaleanvioletilla pohjalla ja sen alla pitkä viivakoodi" width="100%"></a>
</p>

Tämän marjapaketin osoitelapussa on yksi QR-koodi ja yksi viivakoodi. Asenna `qrscan` Homebrew'lla macOS- tai Linux-koneelle ([Windows ja muut järjestelmät](#komentorivi)) ja lue sitten kuva:

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/fi/parcel.jpg
qrscan parcel.jpg --plain
```

Yksi lukukerta antaa molemmat koodit: QR-koodin linkin ja viivakoodin tuotekoodin.

```text
qr_code	https://qrcode-ai.com/fi-FI
code128	STOCK-4827
```

Tässä `--plain` tulostaa kustakin koodista yhden rivin, jolla on koodin muoto ja teksti. Ilman sitä `qrscan parcel.jpg` tulostaa koko raportin JSON-muodossa ja kertoo, missä kohdassa kuvaa kukin koodi on, ja `qrscan parcel.jpg --pretty` näyttää helppolukuisen yhteenvedon.

Haluatko kokeilla asentamatta mitään? Tämä [esittelysivu](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/fi/) lukee kuvasi suoraan selaimessa samalla moottorilla.

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/fi/videot/rust-lue-qr-koodit-viivakoodit-kuvasta/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="Katso, miten lukija toimii" width="640"></a>
</p>

**[Katso, miten lukija toimii](https://qrcode-ai-com.github.io/fi/videot/rust-lue-qr-koodit-viivakoodit-kuvasta/)**<br>
Tämä video menee hitaasti yhden skannauksen sisään: ruudut, kulmat, kirjaimet ja se, mitä tapahtuu, kun koodin päälle tippuu kirsikkamehua. Tekstitys suomeksi.<!-- /qrcode-ai-readme-film:v1 -->

## Esimerkkejä kuvista

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/fi/market.jpg"><img src="../assets/scenes/fi/market.jpg" alt="Toripöytä ylhäältä nähtynä: mansikoita, tilliä, uusia perunoita, kolme lappua ja kuitti, joihin on painettu yhteensä viisi koodia" width="100%"></a>
      <p><b>Monta koodia kerralla</b><br>Kolme lappua ja kuitti, viisi koodia, viisi muotoa:</p>
      <p>QR-koodi: <code>https://qrcode-ai.com/fi-FI</code><br>EAN-13: <code>2400612002405</code><br>Data Matrix: <code>LAATIKKO-07</code><br>Code 128: <code>48120612</code><br>Aztec: <code>EUR 24,00</code> eli 24 euroa</p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="Haalistunut juliste violetilla seinällä: QR-koodista on jäljellä enää vaaleanvioletti kuvio kermanvärisellä pohjalla" width="100%"></a>
      <p><b>Haalistunut koodi</b><br>Juliste on ollut kuukausia auringossa, ja väri on haalistunut. QR-koodi on yhä luettavissa, mutta sen pisteet ovat pudonneet 55:een sadasta. <a href="../assets/samples/poster-clear.jpg">Uutena</a> juliste sai 92 pistettä.</p>
      <p>QR-koodi: <code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="Veriappelsiinilimutölkki, jossa on piirretty kettu ja kyljessä terävästi painettu viivakoodi" width="100%"></a>
      <p><b>Selkeä viivakoodi</b><br>Limutölkki, aivan kuin kaupan kassalla. Lukija saa selville kaikki kolmetoista numeroa:</p>
      <p>EAN-13: <code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="Kupillinen kahvia ja croissant kahvilan aurinkoisella pöydällä, kuvassa ei ole yhtään koodia" width="100%"></a>
      <p><b>Ei koodia</b><br>Kahvi, croissant eikä mitään luettavaa. Luettelo <code>detections</code> on tyhjä, ja <code>qrscan</code> päättyy paluuarvoon <code>1</code>. Se on vastaus, ei vika.</p>
    </td>
  </tr>
</table>

Jos haluat lukea torikuvan itse, poista aikaraja valinnalla `--budget-ms 0`:

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/fi/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

Kaikki kahdeksan [testikuvaa](../assets/scenes/README.md) ja jokaisen koodin tarkka teksti ovat koodivarastossa (englanniksi).

## Asennus

Kaikissa paketeissa on sama moottori, ja raportti on kaikkialla samanlainen. Julkaistu versio on 0.16.0. Pakettien sivut ja laajennuskaupat ovat enimmäkseen englanniksi.

### Komentorivi

macOS- ja Linux-koneelle komento asennetaan [Homebrew-varastosta](https://github.com/qrcode-ai-com/homebrew-tap): `brew install qrcode-ai-com/tap/qrscan`. Windowsissa käytä [Scoop-varastoa](https://github.com/qrcode-ai-com/scoop-bucket):

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

Paketteja on myös Debianille, Ubuntulle, Fedoralle, Arch Linuxille, Nixille ja Termuxille. Kunkin järjestelmän komento on [asennussivulla](https://qrcode-ai-com.github.io/fi/asenna-viivakoodinlukija/).

### JavaScript

Yksi paketti on tehty [Node.js:lle](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) ja toinen [selaimelle](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm). Selainpaketti perustuu WebAssemblyyn:

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

Näin luet paketin kuvan Node.js:llä:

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

Verkkosivulla `file` on kävijän valitsema tiedosto. Tiedosto ei lähde hänen selaimestaan:

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

[PyPI-paketin](https://pypi.org/project/qrcode-barcode-scanner/) asentaa `pip`:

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

Itse moottori on [kirjasto crates.io-palvelussa](https://crates.io/crates/qrcode-barcode-scanner):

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

### Docker-kontti

[Julkinen konttikuva](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) lukee nykyisen kansion kuvan ilman verkkoa Linuxissa, AMD64- ja ARM64-koneilla:

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### Mobiilisovellukset ja muut kielet

| Alusta | Asennus |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android, Kotlin<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS ja macOS, Swift<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C# ja .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

Go- ja PHP-paketit käynnistävät komennon `qrscan`, joten asenna se ensin. Androidia varten lisää Gradleen varasto `https://jitpack.io`. [Paketin valintaopas](../guides/choosing-a-surface.mdx) (englanniksi) kertoo, missä järjestelmissä Flutter-, Android- ja iOS-paketteja on kokeiltu.

Lähdetkö mieluummin liikkeelle omasta ohjelmointikielestäsi? Suomenkieliset sivut [SDK QR-koodeille](https://qrcode-ai.com/fi-FI/qr-koodinlukija/sdk) ja [SDK viivakoodeille](https://qrcode-ai.com/fi-FI/viivakoodinlukija/sdk) esittelevät paketit yksi kerrallaan ja antavat jokaisesta ensimmäisen koodiesimerkin.

### Editorit, selain ja automaatio

| Missä | Mitä voit tehdä |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner), samankaltaisille editoreille [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) | Napsauta projektin kuvaa hiiren oikealla painikkeella, niin näet jokaisen koodin tekstin<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/fi/firefox/addon/qr-code-barcode-scanner/)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | Lue QR-koodi tai viivakoodi verkkosivulta, kuvakaappauksesta tai tiedostosta |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | Lisää muistiinpanoon holvisi kuvassa olevien koodien teksti |
| [WordPress](https://fi.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | Lisää sivustosi sivulle lukija lohkolla tai lyhytkoodilla |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | Lisää sivuston sivuille lukijamoduuli |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | Pysäytä julkaisu, jos koodivaraston kuvasta puuttuu odotettu koodi |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | Lue kuvia työnkulussa omalla palvelimellasi. Asennus valikosta community nodes:<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | Lue kuvat, jotka kulkevat vuon läpi<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | Napsauta muistikirjojesi vieressä olevaa kuvaa hiiren oikealla painikkeella<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [Koodausagentit](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | Tekoälyagentti lukee projektin kuvan koodit MCP-palvelimen kautta<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

[Täydellinen luettelo](../../distribution/README.md) (englanniksi) kertoo jokaisen paketin ja laajennuksen tilanteen.

## Lukeminen kameralla

Verkkosivulla WebAssembly-paketti avaa kameran, valitsee puhelimessa takakameran ja lukee kuvaa ruutu kerrallaan:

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

Funktiot `showCodes` ja `showMessage` kirjoitat itse. Selain avaa kameran vain HTTPS-sivulla tai osoitteessa `localhost`, ja vasta kun kävijä on antanut luvan. Luettu linkki ei koskaan avaudu itsestään. [Selainopas](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (englanniksi) näyttää myös, miten jokaisen koodin ympärille piirretään kehys.

## QR-koodin laadun tarkistus

Ruudulla luettava QR-koodi voi jäädä lukematta, kun se painetaan pienenä. Profiili `full` panee koodin koetukselle: koko, epätarkkuus, kontrasti, perspektiivi, kierto, valaistus, valkoinen reunus ja virheenkorjauksen vara. Saat pisteet nollasta sataan ja muutaman neuvon. Skriptissä tämä rivi onnistuu vain, jos juliste saa vähintään 70 pistettä:

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| Profiili | Milloin valitset sen |
|---|---|
| `full` | Oletus: perusteellisin haku ja laatupisteet |
| `fast` | Nopeampi vastaus teräville kuville |
| `frame` | Kameran kuvat, ei pisteitä |

Mittaukset noudattavat ISO 15415 -standardin periaatteita eivätkä korvaa sertifiointia. [Pisteiden laskeminen](../SCORING.md) selitetään englanniksi.

## Tuetut muodot

| Ryhmä | Muodot |
|---|---|
| QR-koodit | QR Code, Micro QR, suorakulmainen Micro QR (rMQR) |
| Muut 2D-koodit | Data Matrix, Aztec, PDF417, MaxiCode |
| Kauppa | EAN-13, EAN-8, UPC-A, UPC-E |
| Muut viivakoodit | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

Kuvan keskikohdasta sivussa oleva Aztec-koodi tai hyvin vino Aztec- tai PDF417-koodi voi jäädä löytymättä. Etkö tiedä, minkä niminen koodi edessäsi on? Opas näyttää [jokaisen muodon oikeassa esineessä](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) (englanniksi).

## Tavallisia virheitä

| Mitä näet | Miksi | Mitä teet |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | Tiedosto on PDF, HEIC-valokuva tai verkkosivu, joka on tallennettu nimellä `.png` | Muunna se muotoon PNG, JPEG, WebP tai GIF |
| `exceeds limit`<br>`QRS-002` tai `QRS-003` | Kuvan yksi sivu on yli 10&nbsp;000 pikseliä tai koko kuvassa on yli 64 miljoonaa pikseliä | Pienennä kuvaa tai nosta rajaa, jos luotat tiedostoon |
| `buffer length … does not match expected …`<br>`QRS-004` | Kameran kuva ei ole RGBA-muodossa | Lähetä täsmälleen `width * height * 4` tavua RGBA-järjestyksessä |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | Muotojen nimien pitää olla samat kuin raportissa | Kirjoita `qr_code`. Virheilmoitus luettelee kaikki nimet |
| Koodeja puuttuu, ja kentän `trace.budget_exhausted` arvo on `true` | Aikaraja keskeytti haun | Anna lisää aikaa: `--budget-ms 0`, JavaScriptissä `budgetMs: 0`, Pythonissa `budget_ms=0` |

## Usein kysyttyä

**Näen koodin, miksi lukija ei löydä sitä?**<br>Useimmiten koodi on liian pieni, epätarkka, rajautunut osittain pois tai painettu ilman valkoista reunusta. Ota kuva uudelleen lähempää ja suoraan edestä ja kokeile valintaa `--budget-ms 0`. Kahdeksan syytä kuvineen: [miksi QR-koodi ei toimi](https://qrcode-ai-com.github.io/fi/qr-koodi-ei-toimi/).

**Voiko yhdestä kuvasta lukea monta koodia?**<br>Kyllä. Yksi lukukerta etsii kaikkia muotoja ja palauttaa jokaisen koodin sijainteineen. Jos odotat vain tiettyjä muotoja, nimeä ne: `--formats ean13,code128`.

**Entä vaurioitunut tai logon peittämä QR-koodi?**<br>Usein se on silti luettavissa, koska virheenkorjaus täydentää puuttuvan osan. Jos liian suuri osa on peitossa, mikään lukija ei saa tekstiä takaisin.

**Lähetetäänkö kuvani internetiin?**<br>Ei. Lukija toimii ohjelmasi sisällä, ei avaa yhteyksiä eikä lähetä kuvia. Verkkoa tarvitaan vain asennukseen.

**Miten luen PDF-tiedostossa olevan QR-koodin?**<br>Muunna ensin jokainen sivu kuvaksi, esimerkiksi komennolla `pdftoppm -r 200 -png file.pdf page`, ja lue sitten kuvat.

**Onko se ilmainen myös kaupallisessa tuotteessa?**<br>Kyllä. Sinun pitää vain säilyttää paketin mukana tulevat lisenssitekstit.

## QR Code AI

Moottori tehtiin QR Code AI -palvelua varten. Haluatko lukea jotain heti? Avaa [QR-koodinlukija verkossa](https://qrcode-ai.com/fi-FI/qr-koodinlukija) tai [viivakoodinlukija verkossa](https://qrcode-ai.com/fi-FI/viivakoodinlukija). Molemmat toimivat kameralla, tiedostolla tai liitetyllä kuvalla ilman tiliä. iPhonelle ja Androidille on [sovellus QR-koodien lukemiseen](https://qrcode-ai.com/fi-FI/qr-koodinlukija/app) ja [sovellus viivakoodien lukemiseen](https://qrcode-ai.com/fi-FI/viivakoodinlukija/app). Ne ovat ilmaisia ja mainoksettomia ja toimivat myös ilman nettiä.

Tämä projekti lukee koodeja, se ei tee niitä. Niitä varten voit [luoda QR-koodin](https://qrcode-ai.com/fi-FI/qr-koodi-generaattori) omalla logollasi ja omilla väreilläsi tai käyttää [viivakoodigeneraattoria](https://qrcode-ai.com/fi-FI/viivakoodigeneraattori), kun tarvitset EAN-13-, UPC-A-, Code 128- tai Data Matrix -koodin. Suomenkieliset ohjeet näyttävät, miten lisäät [QR-koodien lukemisen](https://qrcode-ai.com/fi-FI/qr-koodinlukija/integrations) ja [viivakoodien lukemisen](https://qrcode-ai.com/fi-FI/viivakoodinlukija/integrations) työkaluihin, joita jo käytät. Kaikki muu löytyy osoitteesta [qrcode-ai.com](https://qrcode-ai.com/fi-FI).

## Dokumentaatio, apu ja lisenssi

Tarjolla on myös lyhyt opas suomeksi: [QR-koodin tai viivakoodin lukeminen kuvasta](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/fi).

Tarkempi dokumentaatio on englanniksi: [opas harjoituksineen](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), [komento `qrscan`](../api/cli.mdx), sivut aiheista [Node.js](../api/node.mdx), [selain](../api/wasm.mdx), [Python](https://qrcode-barcode-scanner.readthedocs.io/en/latest/) ja [Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/), [raportti kenttä kentältä](../api/report.mdx) ja [vertailu muihin lukijoihin](../comparison.mdx).

Onko sinulla koodi, jota ei saa luettua? Avaa [tiketti](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) ja liitä mukaan kuva ja käyttämäsi versio. Tietoturva-aukosta ilmoitetaan [tietoturvakäytännön](../../SECURITY.md) mukaan (englanniksi).

Projektin lähdekoodi on [MIT-lisenssin](../../LICENSE) alainen, ja moottorin sisältävät paketit ovat lisenssin `MIT AND Apache-2.0 AND ISC` alaisia. Saat käyttää, muokata ja levittää niitä, myös maksullisessa tuotteessa, kunhan säilytät lisenssitekstit. [Lisenssiopas](../../LICENSING.md) (englanniksi) käy läpi jokaisen paketin.

<sub>Kielten ja työkalujen nimet ja logot kuuluvat omistajilleen. Tässä ne vain kertovat, mistä työkalusta on kyse, eivätkä tarkoita kumppanuutta. Kuvien merkit, tapahtuma ja hinnat ovat keksittyjä.</sub>
