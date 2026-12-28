<p align="center">
  <b>Lietuvių</b>&nbsp;· <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>Kitos kalbos</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/lt-LT">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-lt-dark.webp?v=47fb10668ebd">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-lt-light.webp?v=b5eca542d83f" alt="Vienas Rust kalba parašytas variklis nuskaito QR kodą nuo koncerto plakato, EAN-13 brūkšninį kodą nuo gėrimo skardinės ir Aztec kodą nuo įlaipinimo kortelės; jis skirtas Rust, Node.js, naršyklei, Python, Go, PHP ir komandų eilutei" width="100%">
    </picture>
  </a>
</p>

# QR kodo skaitytuvas ir brūkšninių kodų skaitytuvas, atvirasis kodas

Šis atvirojo kodo QR kodo skaitytuvas nuskaito ir brūkšninius kodus, o veikia jūsų kompiuteryje arba jūsų pačių programoje. Duokite jam nuotrauką, ekrano nuotrauką ar kameros vaizdą ir gausite kiekvieno QR kodo ir kiekvieno brūkšninio kodo tekstą, formatą ir vietą. Jis naudojamas kaip komanda `qrscan` arba kaip biblioteka, skirta JavaScript, Python, Rust, .NET, Go, PHP, Swift, Kotlin ir Flutter. Kodai nuskaitomi jūsų įrenginyje, joks vaizdas niekur nesiunčiamas.

[![Versija](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=Versija&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![MIT licencija](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=Licencija)](../../LICENSING.md)

[Greita pradžia](#greita-pradžia) · [Pavyzdžiai](#pavyzdžiai-su-vaizdais) · [Diegimas](#diegimas) · [Kamera](#nuskaitymas-kamera) · [Formatai](#palaikomi-formatai) · [Klaidos](#dažnos-klaidos) · [Klausimai](#dažni-klausimai)

## Kam jis praverčia

- **Siuntos ir sandėlis.** Viena etiketės nuotrauka duoda siuntos numerį ir prekės kodą. Nieko nereikia perrašinėti ranka.
- **Prekės lentynoje.** Prekės EAN-13 numeris arba GS1 Data Matrix ant dėžutės su GTIN, partija ir galiojimo data.
- **Bilietai ir įlaipinimo kortelės.** QR, Aztec ir PDF417 kodų tekstas. Ar bilietas galioja, paskui sprendžia jūsų sistema.
- **Plakatai, meniu ir pakuotės.** Prieš spausdindami patikrinate, ar QR kodas su logotipu ir spalvomis vis dar nuskaitomas.
- **Ekrano nuotraukos.** Gaunate nuorodą iš ekrane matomo QR kodo ir nereikia ieškoti telefono.

## Greita pradžia

<p align="center">
  <a href="../assets/scenes/lt/parcel.jpg"><img src="../assets/scenes/lt/parcel.jpg" alt="Violetinė siunta tarp slyvų ir medaus. Etiketėje yra tamsiai rudas QR kodas gintariniame fone, o po juo ilgas brūkšninis kodas" width="100%"></a>
</p>

Šios slyvų ir medaus siuntos etiketėje yra vienas QR kodas ir vienas brūkšninis kodas. macOS arba Linux sistemoje įdiekite `qrscan` naudodami Homebrew ([Windows ir kitos sistemos](#komandų-eilutė)), tada nuskaitykite vaizdą:

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/lt/parcel.jpg
qrscan parcel.jpg --plain
```

Vienas nuskaitymas grąžina abu kodus: QR kodo nuorodą ir brūkšninio kodo prekės kodą.

```text
qr_code	https://qrcode-ai.com/lt-LT
code128	STOCK-4827
```

Čia `--plain` kiekvienam kodui išveda po vieną eilutę su jo formatu ir tekstu. Be `--plain` komanda `qrscan parcel.jpg` išveda visą ataskaitą JSON formatu su kiekvieno kodo vieta vaizde, o `qrscan parcel.jpg --pretty` parodo lengvai skaitomą santrauką.

Norite išbandyti nieko nediegdami? Šis [demonstracinis puslapis](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/lt/) nuskaito jūsų vaizdus tiesiai naršyklėje tuo pačiu varikliu.

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/lt/vaizdo-irasai/rust-qr-bruksniniai-kodai-is-nuotraukos/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="Pažiūrėkite, kaip veikia skaitytuvas" width="640"></a>
</p>

**[Pažiūrėkite, kaip veikia skaitytuvas](https://qrcode-ai-com.github.io/lt/vaizdo-irasai/rust-qr-bruksniniai-kodai-is-nuotraukos/)**<br>
Šis vaizdo įrašas lėtai įeina į vieną nuskaitymą: kvadratėliai, kampai, raidės ir kas nutinka, kai ant kodo užlaša vyšnių sulčių. Su subtitrais.<!-- /qrcode-ai-readme-film:v1 -->

## Pavyzdžiai su vaizdais

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/lt/market.jpg"><img src="../assets/scenes/lt/market.jpg" alt="Turgaus stalas iš viršaus: braškės, krapai, šviežios bulvės, trys etiketės ir kvitas, iš viso penki išspausdinti kodai" width="100%"></a>
      <p><b>Keli kodai vienu metu</b><br>Trys etiketės ir kvitas, penki kodai, penki formatai:</p>
      <p>QR kodas: <code>https://qrcode-ai.com/lt-LT</code><br>EAN-13: <code>2400612002405</code><br>Data Matrix: <code>DEZE-07</code><br>Code 128: <code>48120612</code><br>Aztec: <code>EUR 14,00</code>, tai yra 14 eurų</p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="Išblukęs plakatas ant violetinės sienos: iš QR kodo liko tik šviesiai violetinė spalva kreminiame fone" width="100%"></a>
      <p><b>Išblukęs kodas</b><br>Šis plakatas ištisus mėnesius kabojo saulėje. Dažai išbluko, QR kodas dar nuskaitomas, bet jo įvertinimas nukrito iki 55 iš 100. <a href="../assets/samples/poster-clear.jpg">Kai buvo naujas</a>, plakatas gavo 92.</p>
      <p>QR kodas: <code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="Raudonųjų apelsinų gėrimo skardinė su nupiešta lape ir ryškiai išspausdintu brūkšniniu kodu ant šono" width="100%"></a>
      <p><b>Aiškus brūkšninis kodas</b><br>Gėrimo skardinė, visai kaip prie kasos. Skaitytuvas nuskaito visus trylika skaitmenų:</p>
      <p>EAN-13: <code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="Kavos puodelis ir kruasanas ant saulėto kavinės staliuko, vaizde nėra jokio kodo" width="100%"></a>
      <p><b>Kodo nėra</b><br>Kava, kruasanas ir nieko, ką būtų galima nuskaityti. Sąrašas <code>detections</code> tuščias, o <code>qrscan</code> baigia darbą su išėjimo kodu <code>1</code>. Tai atsakymas, o ne gedimas.</p>
    </td>
  </tr>
</table>

Kad patys nuskaitytumėte turgaus vaizdą, panaikinkite laiko ribą su `--budget-ms 0`:

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/lt/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

Aštuoni [pavyzdiniai vaizdai](../assets/scenes/README.md) ir tikslus kiekvieno kodo tekstas yra saugykloje (anglų kalba).

## Diegimas

Visi paketai naudoja tą patį variklį, o ataskaita visur sudaryta vienodai. Paskelbta versija yra 0.16.0. Paketų puslapiai ir plėtinių parduotuvės daugiausia yra anglų kalba.

### Komandų eilutė

macOS ir Linux sistemose komanda diegiama iš [Homebrew saugyklos](https://github.com/qrcode-ai-com/homebrew-tap): `brew install qrcode-ai-com/tap/qrscan`. Windows sistemoje naudokite [Scoop saugyklą](https://github.com/qrcode-ai-com/scoop-bucket):

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

Yra ir paketų, skirtų Debian, Ubuntu, Fedora, Arch Linux, Nix ir Termux. Kiekvienos sistemos komandą rasite [diegimo puslapyje](https://qrcode-ai-com.github.io/lt/qr-kodo-skaitytuvo-diegimas/).

### JavaScript

Vienas paketas skirtas [Node.js](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner), kitas [naršyklei](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm), jis pagrįstas WebAssembly:

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

Taip siuntos vaizdas nuskaitomas su Node.js:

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

Tinklalapyje `file` yra lankytojo pasirinktas failas. Jis nepalieka lankytojo naršyklės:

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

[PyPI paketą](https://pypi.org/project/qrcode-barcode-scanner/) įdiegia `pip`:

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

Pats variklis yra [biblioteka svetainėje crates.io](https://crates.io/crates/qrcode-barcode-scanner):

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

### Docker konteineris

[Viešasis atvaizdas](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) nuskaito nuotrauką iš dabartinio aplanko be tinklo, Linux sistemoje su AMD64 ir ARM64:

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### Mobiliosios programos ir kitos kalbos

| Platforma | Diegimas |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android, Kotlin kalba<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS ir macOS, Swift kalba<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C# ir .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

Go ir PHP paketai paleidžia komandą `qrscan`, todėl pirmiausia įdiekite ją. Android projektui Gradle faile pridėkite saugyklą `https://jitpack.io`. Kokiose sistemose išbandyti Flutter, Android ir iOS paketai, parašyta [paketo pasirinkimo vadove](../guides/choosing-a-surface.mdx) (anglų kalba).

Norite pradėti nuo savo programavimo kalbos? Lietuviški puslapiai apie [QR kodų SDK](https://qrcode-ai.com/lt-LT/qr-kodo-skaitytuvas/sdk) ir [brūkšninių kodų SDK](https://qrcode-ai.com/lt-LT/br%C5%ABk%C5%A1ninio-kodo-skaitytuvas/sdk) pristato visus paketus po vieną su pirmuoju kodo pavyzdžiu.

### Redaktoriai, naršyklė ir automatizavimas

| Kur | Ką galite daryti |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner), o panašiems redaktoriams [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) | Dešiniuoju pelės mygtuku spustelėti projekto vaizdą ir pamatyti kiekvieno kodo tekstą<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/en-US/firefox/addon/qr-code-barcode-scanner/) (anglų kalba)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | Nuskaityti QR kodą arba brūkšninį kodą iš tinklalapio, ekrano nuotraukos ar failo |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | Įterpti į užrašą kodų tekstą iš jūsų saugykloje esančio vaizdo |
| [WordPress](https://lt.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | Įdėti skaitytuvą į savo svetainės puslapį bloku arba trumpuoju kodu |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | Pridėti skaitytuvo modulį svetainės puslapiuose |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | Sustabdyti versijos išleidimą, kai saugyklos vaizde trūksta laukiamo kodo |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | Nuskaityti vaizdus darbo eigoje savo serveryje. Diegiama iš meniu community nodes:<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | Nuskaityti vaizdus, kurie keliauja srautu<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | Dešiniuoju pelės mygtuku spustelėti vaizdą šalia savo užrašinių<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [Programavimo agentai](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | DI agentas nuskaito projekto vaizde esančius kodus per MCP serverį<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

[Visas sąrašas](../../distribution/README.md) (anglų kalba) rodo kiekvieno paketo ir kiekvieno plėtinio būklę.

## Nuskaitymas kamera

Tinklalapyje WebAssembly paketas įjungia kamerą, telefone pasirenka galinę ir skaito kadrą po kadro:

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

Funkcijas `showCodes` ir `showMessage` parašote patys. Naršyklė įjungia kamerą tik HTTPS puslapyje arba adresu `localhost`, ir tik lankytojui sutikus. Nuskaityta nuoroda niekada neatsidaro pati. [Naršyklės vadove](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (anglų kalba) parodyta ir tai, kaip vaizde nubrėžti rėmelį aplink kiekvieną kodą.

## QR kodo kokybės patikra

Ekrane nuskaitomas QR kodas gali būti nebenuskaitomas, kai išspausdinamas mažas. Profilis `full` išbando kodą įvairiais atžvilgiais: dydis, neryškumas, kontrastas, perspektyva, pasukimas, apšvietimas, balta paraštė ir klaidų taisymo atsarga. Gaunate įvertinimą nuo 0 iki 100 ir kelis patarimus. Scenarijuje ši eilutė sėkmingai įvykdoma tik tada, kai plakatas gauna bent 70:

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| Profilis | Kada rinktis |
|---|---|
| `full` | Numatytasis: kruopščiausia paieška su kokybės įvertinimu |
| `fast` | Greitesnis atsakymas ryškiems vaizdams |
| `frame` | Kameros vaizdai, be įvertinimo |

Matavimai remiasi ISO 15415 standarto principais ir nepakeičia sertifikavimo. [Kaip skaičiuojamas įvertinimas](../SCORING.md), paaiškinta anglų kalba.

## Palaikomi formatai

| Grupė | Formatai |
|---|---|
| QR kodai | QR Code, Micro QR, stačiakampis Micro QR (rMQR) |
| Kiti 2D kodai | Data Matrix, Aztec, PDF417, MaxiCode |
| Prekyba | EAN-13, EAN-8, UPC-A, UPC-E |
| Kiti brūkšniniai kodai | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

Aztec kodas ne vaizdo centre arba labai pakrypęs Aztec ar PDF417 kodas kartais gali likti nerastas. Nežinote, kaip vadinasi prieš jus esantis kodas? Vadove parodytas [kiekvienas formatas ant tikro daikto](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) (anglų kalba).

## Dažnos klaidos

| Ką matote | Kodėl | Ką daryti |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | Failas yra PDF, HEIC nuotrauka arba tinklalapis, įrašytas kaip `.png` | Konvertuokite jį į PNG, JPEG, WebP arba GIF |
| `exceeds limit`<br>`QRS-002` arba `QRS-003` | Viena vaizdo kraštinė ilgesnė nei 10&nbsp;000 pikselių arba visame vaizde daugiau nei 64 milijonai pikselių | Sumažinkite vaizdą arba padidinkite ribą failams, kuriais pasitikite |
| `buffer length … does not match expected …`<br>`QRS-004` | Kameros vaizdas nėra RGBA formato | Siųskite tiksliai `width * height * 4` baitų RGBA tvarka |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | Formatų pavadinimai turi būti tokie kaip ataskaitoje | Rašykite `qr_code`. Klaidos pranešime išvardyti visi pavadinimai |
| Trūksta kodų, o `trace.budget_exhausted` reikšmė yra `true` | Paiešką sustabdė laiko riba | Skirkite daugiau laiko: `--budget-ms 0`, JavaScript kalboje `budgetMs: 0`, Python kalboje `budget_ms=0` |

## Dažni klausimai

**Aš kodą matau, kodėl skaitytuvas jo neranda?**<br>Dažniausiai kodas per mažas, neryškus, nukirptas arba išspausdintas be baltos paraštės. Fotografuokite dar kartą iš arčiau ir tiesiai iš priekio, tada išbandykite `--budget-ms 0`. Aštuonios priežastys su vaizdais: [kodėl QR kodas neveikia](https://qrcode-ai-com.github.io/lt/qr-kodas-neveikia/).

**Ar galima iš vienos nuotraukos nuskaityti kelis kodus?**<br>Taip. Vienas nuskaitymas ieško visų formatų ir grąžina kiekvieną kodą su jo vieta. Jei tikitės tik tam tikrų formatų, nurodykite juos: `--formats ean13,code128`.

**O jei QR kodas pažeistas arba uždengtas logotipu?**<br>Dažnai jis vis tiek nuskaitomas, nes klaidų taisymas užpildo tai, ko trūksta. Jei uždengta per didelė dalis, teksto neatkurs joks skaitytuvas.

**Ar mano vaizdai siunčiami į internetą?**<br>Ne. Skaitytuvas veikia jūsų programoje, neužmezga jokio ryšio ir nesiunčia vaizdų. Tinklo reikia tik diegiant.

**Kaip nuskaityti QR kodą iš PDF?**<br>Pirmiausia kiekvieną puslapį paverskite vaizdu, pavyzdžiui, su `pdftoppm -r 200 -png file.pdf page`, o tada nuskaitykite vaizdus.

**Ar jis nemokamas ir komerciniam produktui?**<br>Taip. Tereikia išsaugoti kartu su paketu pateikiamus licencijų tekstus.

## QR Code AI

Variklis sukurtas svetainei QR Code AI. Jei norite ką nors nuskaityti dabar, atidarykite [QR kodų skaitytuvą internete](https://qrcode-ai.com/lt-LT/qr-kodo-skaitytuvas) arba [brūkšninių kodų skaitytuvą internete](https://qrcode-ai.com/lt-LT/br%C5%ABk%C5%A1ninio-kodo-skaitytuvas). Abu veikia su kamera, failu ar įklijuotu vaizdu, be paskyros. iPhone ir Android telefonams yra [programėlė QR kodams nuskaityti](https://qrcode-ai.com/lt-LT/qr-kodo-skaitytuvas/app) ir [programėlė brūkšniniams kodams nuskaityti](https://qrcode-ai.com/lt-LT/br%C5%ABk%C5%A1ninio-kodo-skaitytuvas/app). Jos nemokamos, be reklamų ir veikia net be interneto.

Šis projektas kodus nuskaito, bet jų nekuria. Tam galite [sukurti QR kodą](https://qrcode-ai.com/lt-LT/sukurti-qr-kod%C4%85) su savo logotipu ir spalvomis arba naudoti [brūkšninių kodų generatorių](https://qrcode-ai.com/lt-LT/br%C5%ABk%C5%A1nini%C5%B3-kod%C5%B3-generatorius), kai reikia EAN-13, UPC-A, Code 128 ar Data Matrix. Vadovai lietuvių kalba rodo, kaip [QR kodų nuskaitymą](https://qrcode-ai.com/lt-LT/qr-kodo-skaitytuvas/integrations) ir [brūkšninių kodų nuskaitymą](https://qrcode-ai.com/lt-LT/br%C5%ABk%C5%A1ninio-kodo-skaitytuvas/integrations) pridėti prie jau naudojamų įrankių. Visa kita rasite svetainėje [qrcode-ai.com](https://qrcode-ai.com/lt-LT).

## Dokumentacija, pagalba ir licencija

Yra ir trumpas vadovas lietuvių kalba: [kaip nuskaityti QR ar brūkšninį kodą iš nuotraukos](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/lt).

Išsami dokumentacija yra anglų kalba: [vadovas su pratimais](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), [komanda `qrscan`](../api/cli.mdx), puslapiai apie [Node.js](../api/node.mdx), [naršyklę](../api/wasm.mdx), [Python](https://qrcode-barcode-scanner.readthedocs.io/en/latest/) ir [Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/), [ataskaita laukas po lauko](../api/report.mdx) ir [palyginimas su kitais skaitytuvais](../comparison.mdx).

Turite kodą, kurio nepavyksta nuskaityti? Sukurkite [pranešimą apie problemą](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) su nuotrauka ir nurodykite naudojamą versiją. Apie saugumo spragas praneškite pagal [saugumo taisykles](../../SECURITY.md) (anglų kalba).

Projekto kodui taikoma [MIT licencija](../../LICENSE), o paketams, kuriuose yra variklis, `MIT AND Apache-2.0 AND ISC`. Galite juos naudoti, keisti ir platinti, taip pat ir mokamame produkte, jei išsaugote licencijų tekstus. [Licencijų vadove](../../LICENSING.md) (anglų kalba) aptartas kiekvienas paketas.

<sub>Kalbų ir įrankių pavadinimai bei logotipai priklauso jų savininkams. Čia jie tik nurodo įrankį ir nereiškia partnerystės. Vaizduose matomi prekių ženklai, renginys ir kainos yra išgalvoti.</sub>
