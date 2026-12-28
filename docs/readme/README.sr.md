<p align="center">
  <b>Srpski</b>&nbsp;· <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>Drugi jezici</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/sr-RS">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-sr-dark.webp?v=e63f41923451">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-sr-light.webp?v=215f6e97714a" alt="Jedan mehanizam napisan u jeziku Rust čita QR kod sa koncertnog plakata, bar-kod EAN-13 sa limenke soka i kod Aztec sa karte za ukrcavanje, za Rust, Node.js, pregledač, Python, Go, PHP i komandnu liniju" width="100%">
    </picture>
  </a>
</p>

# Bar kod čitač i QR skener otvorenog koda

Ovaj bar kod čitač i QR skener otvorenog koda radi na vašem računaru ili u vašem sopstvenom programu. Dajte mu fotografiju, snimak ekrana ili sliku sa kamere i dobijate tekst, format i položaj svakog QR koda i svakog bar-koda. Koristi se kao komanda `qrscan` ili kao biblioteka za JavaScript, Python, Rust, .NET, Go, PHP, Swift, Kotlin i Flutter. Kodovi se čitaju na vašem uređaju i nijedna slika se nigde ne šalje.

[![Verzija](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=Verzija&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![Licenca MIT](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=Licenca)](../../LICENSING.md)

[Brzi početak](#brzi-početak) · [Primeri](#primeri-na-slikama) · [Instalacija](#instalacija) · [Kamera](#skeniranje-kamerom) · [Formati](#podržani-formati) · [Greške](#česte-greške) · [Pitanja](#česta-pitanja)

## Čemu služi

- **Paketi i zalihe.** Jedna fotografija nalepnice daje vam broj paketa i šifru artikla. Ništa ne morate da prekucavate.
- **Roba na polici.** Broj EAN-13 proizvoda ili GS1 Data Matrix na kutiji, sa GTIN brojem, serijom i rokom trajanja.
- **Ulaznice i karte za ukrcavanje.** Tekst iz QR, Aztec i PDF417 kodova. Da li karta važi, posle odlučuje vaš sistem.
- **Plakati, jelovnici i ambalaža.** Pre štampe proverite da li se QR kod sa logotipom i bojama i dalje čita.
- **Snimci ekrana.** Dobijate vezu iz QR koda na ekranu, a telefon ostaje u džepu.

## Brzi početak

<p align="center">
  <a href="../assets/scenes/sr/parcel.jpg"><img src="../assets/scenes/sr/parcel.jpg" alt="Žuti paket među orasima i medom. Na nalepnici je tamnoplavi QR kod na svetloplavoj podlozi, a ispod njega dugačak bar-kod" width="100%"></a>
</p>

Na nalepnici ovog paketa sa medom i orasima nalaze se jedan QR kod i jedan bar-kod. Instalirajte `qrscan` pomoću alata Homebrew na sistemu macOS ili Linux ([Windows i drugi sistemi](#komandna-linija)), pa pročitajte sliku:

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/sr/parcel.jpg
qrscan parcel.jpg --plain
```

Jedno skeniranje daje oba koda: vezu iz QR koda i šifru artikla iz bar-koda.

```text
qr_code	https://qrcode-ai.com/sr-RS
code128	STOCK-4827
```

Ovde `--plain` za svaki kod ispisuje po jedan red, sa njegovim formatom i tekstom. Bez `--plain` komanda `qrscan parcel.jpg` ispisuje ceo izveštaj u formatu JSON, sa položajem svakog koda na slici, a `qrscan parcel.jpg --pretty` prikazuje pregledan sažetak.

Želite da probate bez instalacije? Ova [demo stranica](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/sr/) čita vaše slike direktno u pregledaču, istim mehanizmom.

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/sr/video/rust-citanje-qr-kodova-bar-kodova-slika/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="Pogledajte kako skener radi" width="640"></a>
</p>

**[Pogledajte kako skener radi](https://qrcode-ai-com.github.io/sr/video/rust-citanje-qr-kodova-bar-kodova-slika/)**<br>
Ovaj video polako ulazi u jedno skeniranje: kvadratići, uglovi, slova i šta se desi kada na kod kapne sok od višnje. Uz srpski titl.<!-- /qrcode-ai-readme-film:v1 -->

## Primeri na slikama

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/sr/market.jpg"><img src="../assets/scenes/sr/market.jpg" alt="Pijačna tezga odozgo: grožđe, paprike, beli sir, tri nalepnice i račun, sa ukupno pet odštampanih kodova" width="100%"></a>
      <p><b>Više kodova odjednom</b><br>Tri nalepnice i račun, pet kodova, pet formata:</p>
      <p>QR kod: <code>https://qrcode-ai.com/sr-RS</code><br>EAN-13: <code>2400612002405</code><br>Data Matrix: <code>GAJBA-07</code><br>Code 128: <code>48120612</code><br>Aztec: <code>RSD 970</code>, to jest 970 dinara</p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="Izbledeo plakat na ljubičastom zidu: od QR koda je ostala samo svetloljubičasta boja na krem podlozi" width="100%"></a>
      <p><b>Izbledeo kod</b><br>Ovaj plakat je mesecima stajao na suncu. Boja je izbledela, QR kod se još čita, ali mu je ocena pala na 55 od 100. <a href="../assets/samples/poster-clear.jpg">Dok je bio nov</a>, plakat je dobijao 92.</p>
      <p>QR kod: <code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="Limenka soka od crvene pomorandže sa nacrtanom lisicom i oštro odštampanim bar-kodom sa strane" width="100%"></a>
      <p><b>Jasan bar-kod</b><br>Limenka soka, baš kao na kasi. Čitač očitava svih trinaest cifara:</p>
      <p>EAN-13: <code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="Šoljica kafe i kroasan na osunčanom stolu u kafiću, bez ijednog koda na slici" width="100%"></a>
      <p><b>Nema koda</b><br>Kafa, kroasan i ništa za skeniranje. Lista <code>detections</code> je prazna, a <code>qrscan</code> završava sa izlaznim kodom <code>1</code>. To je odgovor, a ne kvar.</p>
    </td>
  </tr>
</table>

Da biste sami pročitali sliku sa pijace, uklonite vremensko ograničenje pomoću `--budget-ms 0`:

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/sr/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

Osam [oglednih slika](../assets/scenes/README.md) i tačan tekst svakog koda nalaze se u repozitorijumu (na engleskom).

## Instalacija

Svi paketi koriste isti mehanizam, a izveštaj svuda izgleda isto. Objavljena verzija je 0.16.0. Stranice paketa i prodavnice dodataka uglavnom su na engleskom.

### Komandna linija

Na sistemima macOS i Linux komandu instalirate iz [Homebrew repozitorijuma](https://github.com/qrcode-ai-com/homebrew-tap) pomoću `brew install qrcode-ai-com/tap/qrscan`. Na Windowsu koristite [Scoop repozitorijum](https://github.com/qrcode-ai-com/scoop-bucket):

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

Postoje i paketi za Debian, Ubuntu, Fedoru, Arch Linux, Nix i Termux. Komanda za svaki sistem nalazi se na [stranici za instalaciju](https://qrcode-ai-com.github.io/sr/instalacija-bar-kod-citaca/).

### JavaScript

Jedan paket je [za Node.js](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner), a drugi [za pregledač](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm) i zasniva se na WebAssembly tehnologiji:

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

Ovako se slika paketa čita u okruženju Node.js:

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

Na veb-stranici je `file` datoteka koju bira posetilac. Ta datoteka ne napušta njegov pregledač:

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

[Paket sa sajta PyPI](https://pypi.org/project/qrcode-barcode-scanner/) instalira `pip`:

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

Sam mehanizam je [biblioteka na sajtu crates.io](https://crates.io/crates/qrcode-barcode-scanner):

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

### Docker kontejner

[Javna slika](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) čita fotografiju iz trenutnog direktorijuma bez pristupa mreži, na Linuxu AMD64 i ARM64:

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### Mobilne aplikacije i drugi jezici

| Platforma | Instalacija |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android, jezik Kotlin<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS i macOS, jezik Swift<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C# i .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

Paketi za Go i PHP pokreću komandu `qrscan`, zato prvo instalirajte nju. Za Android dodajte u Gradle repozitorijum `https://jitpack.io`. Na kojim sistemima su isprobani paketi za Flutter, Android i iOS, piše u [vodiču za izbor paketa](../guides/choosing-a-surface.mdx) (na engleskom).

Radije biste krenuli od svog programskog jezika? Stranice na srpskom o [SDK-u za QR kodove](https://qrcode-ai.com/sr-RS/skener-qr-koda/sdk) i [SDK-u za bar-kodove](https://qrcode-ai.com/sr-RS/barkod-skener/sdk) predstavljaju pakete jedan po jedan, sa prvim primerom koda.

### Uređivači koda, pregledač i automatizacija

| Gde | Šta možete da uradite |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner), a za slične uređivače [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) | Kliknete desnim tasterom na sliku u projektu i vidite tekst svakog koda<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/sr/firefox/addon/qr-code-barcode-scanner/)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | Pročitate QR kod ili bar-kod sa veb-stranice, sa snimka ekrana ili iz datoteke |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | Ubacite u belešku tekst kodova sa slike iz svog trezora |
| [WordPress](https://sr.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | Postavite skener na stranicu svog sajta pomoću bloka ili kratkog koda |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | Dodate modul sa skenerom na stranice sajta |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | Zaustavite objavljivanje verzije kada na slici u repozitorijumu nedostaje očekivani kod |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | Čitate slike u radnom toku (workflow) na sopstvenom serveru. Instalira se iz menija community nodes:<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | Čitate slike koje prolaze kroz tok<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | Kliknete desnim tasterom na sliku pored svojih beležnica<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [Agenti za programiranje](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | Agent veštačke inteligencije čita kodove sa slike u projektu preko MCP servera<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

[Cela lista](../../distribution/README.md) (na engleskom) pokazuje stanje svakog paketa i svakog dodatka.

## Skeniranje kamerom

Na veb-stranici paket WebAssembly uključuje kameru, na telefonu bira zadnju i čita kadar po kadar:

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

Funkcije `showCodes` i `showMessage` pišete sami. Pregledač uključuje kameru samo na HTTPS stranici ili na adresi `localhost`, i to tek kada posetilac pristane. Pročitana veza se nikada ne otvara sama. [Vodič za pregledač](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (na engleskom) pokazuje i kako da nacrtate okvir oko svakog koda na slici.

## Provera kvaliteta QR koda

QR kod koji se čita na ekranu možda se više neće čitati kada se odštampa mali. Profil `full` stavlja kod na probu: veličina, zamućenje, kontrast, perspektiva, rotacija, osvetljenje, bela margina i rezerva za ispravljanje grešaka. Dobijate ocenu od 0 do 100 i nekoliko saveta. U skripti ovaj red uspeva samo ako plakat dobije najmanje 70:

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| Profil | Kada ga birate |
|---|---|
| `full` | Podrazumevano: najtemeljnija pretraga, sa ocenom kvaliteta |
| `fast` | Brži odgovor za jasne slike |
| `frame` | Slike sa kamere, bez ocene |

Merenja slede načela standarda ISO 15415 i ne zamenjuju sertifikaciju. [Način računanja ocene](../SCORING.md) objašnjen je na engleskom.

## Podržani formati

| Grupa | Formati |
|---|---|
| QR kodovi | QR Code, Micro QR, pravougaoni Micro QR (rMQR) |
| Drugi 2D kodovi | Data Matrix, Aztec, PDF417, MaxiCode |
| Trgovina | EAN-13, EAN-8, UPC-A, UPC-E |
| Drugi bar-kodovi | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

Kod Aztec koji nije u sredini slike, kao i veoma nagnut Aztec ili PDF417, ponekad može da promakne. Ne znate kako se zove kod ispred vas? Vodič pokazuje [svaki format na pravom predmetu](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) (na engleskom).

## Česte greške

| Šta vidite | Zašto | Šta da uradite |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | Datoteka je PDF, HEIC fotografija ili veb-stranica sačuvana kao `.png` | Pretvorite je u PNG, JPEG, WebP ili GIF |
| `exceeds limit`<br>`QRS-002` ili `QRS-003` | Jedna strana slike ima više od 10.000 piksela ili cela slika ima više od 64 miliona piksela | Smanjite sliku ili podignite ograničenje za datoteke kojima verujete |
| `buffer length … does not match expected …`<br>`QRS-004` | Slika sa kamere nije u formatu RGBA | Pošaljite tačno `width * height * 4` bajtova, redosledom RGBA |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | Nazivi formata moraju da budu kao u izveštaju | Napišite `qr_code`. Poruka o grešci navodi sve nazive |
| Nedostaju kodovi, a `trace.budget_exhausted` ima vrednost `true` | Vremensko ograničenje je prekinulo pretragu | Dajte mu više vremena: `--budget-ms 0`, u jeziku JavaScript `budgetMs: 0`, u jeziku Python `budget_ms=0` |

## Česta pitanja

**Vidim kod, zašto ga skener ne nalazi?**<br>Najčešće je kod premali, zamućen, odsečen ili odštampan bez bele margine. Fotografišite ponovo izbliza i pravo spreda, pa probajte sa `--budget-ms 0`. Osam uzroka sa slikama: [zašto QR kod ne radi](https://qrcode-ai-com.github.io/sr/qr-kod-ne-radi/).

**Može li da pročita više kodova sa jedne fotografije?**<br>Da. Jedno skeniranje traži sve formate i vraća svaki kod sa njegovim položajem. Ako očekujete samo određene formate, navedite ih: `--formats ean13,code128`.

**A oštećen QR kod ili kod preko kojeg stoji logotip?**<br>Često se ipak čita, jer ispravljanje grešaka dopunjava ono što nedostaje. Ako je pokriven prevelik deo, nijedan skener ne može da povrati tekst.

**Da li se moje slike šalju na internet?**<br>Ne. Skener radi u vašem programu, ne povezuje se sa mrežom i ne šalje slike. Mreža je potrebna samo za instalaciju.

**Kako da pročitam QR kod u PDF datoteci?**<br>Prvo svaku stranicu pretvorite u sliku, na primer pomoću `pdftoppm -r 200 -png file.pdf page`, pa onda pročitajte slike.

**Da li je besplatan i za komercijalni proizvod?**<br>Da. Treba samo da sačuvate tekstove licenci koji stižu uz paket.

## QR Code AI

Mehanizam je napisan za QR Code AI. Ako želite odmah nešto da skenirate, otvorite [onlajn QR skener](https://qrcode-ai.com/sr-RS/skener-qr-koda) ili [onlajn čitač bar-kodova](https://qrcode-ai.com/sr-RS/barkod-skener). Oba rade sa kamerom, datotekom ili nalepljenom slikom, bez naloga. Za iPhone i Android postoje [aplikacija za skeniranje QR kodova](https://qrcode-ai.com/sr-RS/skener-qr-koda/app) i [aplikacija za skeniranje bar-kodova](https://qrcode-ai.com/sr-RS/barkod-skener/app). Besplatne su, bez reklama, i rade i bez interneta.

Ovaj projekat čita kodove, ali ih ne pravi. Za to možete da [napravite QR kod](https://qrcode-ai.com/sr-RS/napravite-qr-kod) sa svojim logotipom i bojama ili da koristite [generator bar-kodova](https://qrcode-ai.com/sr-RS/generator-barkodova) za EAN-13, UPC-A, Code 128 ili Data Matrix. Vodiči na srpskom pokazuju kako da [čitanje QR kodova](https://qrcode-ai.com/sr-RS/skener-qr-koda/integrations) i [čitanje bar-kodova](https://qrcode-ai.com/sr-RS/barkod-skener/integrations) dodate alatima koje već koristite. Sve ostalo je na [qrcode-ai.com](https://qrcode-ai.com/sr-RS).

## Dokumentacija, pomoć i licenca

Postoji i kratak vodič na srpskom: [skeniranje QR koda ili bar koda sa fotografije](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/sr).

Detaljna dokumentacija je na engleskom: [vodič sa vežbama](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), [komanda `qrscan`](../api/cli.mdx), stranice o temama [Node.js](../api/node.mdx), [pregledač](../api/wasm.mdx), [Python](https://qrcode-barcode-scanner.readthedocs.io/en/latest/) i [Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/), [izveštaj polje po polje](../api/report.mdx) i [poređenje sa drugim skenerima](../comparison.mdx).

Imate kod koji ne može da se pročita? Otvorite [prijavu](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) sa fotografijom i verzijom koju koristite. Bezbednosni propust prijavite prema [bezbednosnim pravilima](../../SECURITY.md) (na engleskom).

Kod projekta je pod [licencom MIT](../../LICENSE), a paketi koji sadrže mehanizam pod `MIT AND Apache-2.0 AND ISC`. Možete da ih koristite, menjate i delite, i u proizvodu koji se plaća, ako sačuvate tekstove licenci. [Vodič kroz licence](../../LICENSING.md) (na engleskom) obrađuje svaki paket.

<sub>Nazivi i logotipi jezika i alata pripadaju njihovim vlasnicima. Ovde samo označavaju alat i ne znače partnerstvo. Brendovi, događaj i cene na slikama su izmišljeni.</sub>
