<p align="center">
  <b>Română</b>&nbsp;· <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>Alte limbi</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/ro-RO">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-ro-dark.webp?v=320c688b1cb1">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-ro-light.webp?v=3328b92fd693" alt="Un singur motor scris în Rust citește codul QR de pe un afiș de concert, codul de bare EAN-13 de pe o doză de suc și codul Aztec de pe o carte de îmbarcare, pentru Rust, Node.js, browser, Python, Go, PHP și linia de comandă" width="100%">
    </picture>
  </a>
</p>

# Scanare cod QR și cod de bare, cu sursă deschisă

Acest cititor cu sursă deschisă scanează coduri QR și coduri de bare, pe calculatorul tău sau în propriul tău program. Îi dai o fotografie, o captură de ecran sau o imagine de la cameră și primești textul, formatul și poziția fiecărui cod QR și ale fiecărui cod de bare. Îl folosești prin comanda `qrscan` sau ca bibliotecă pentru JavaScript, Python, Rust, .NET, Go, PHP, Swift, Kotlin și Flutter. Citirea se face pe dispozitivul tău și nicio imagine nu este trimisă nicăieri.

[![Versiune](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=Versiune&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![Licență MIT](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=Licen%C8%9B%C4%83)](../../LICENSING.md)

[Start rapid](#start-rapid) · [Exemple](#exemple-din-imagini) · [Instalare](#instalare) · [Cameră](#scanare-cu-camera) · [Formate](#formate-acceptate) · [Erori](#erori-frecvente) · [Întrebări](#întrebări-frecvente)

## La ce te ajută

- **Colete și stocuri.** O singură fotografie a etichetei îți dă numărul coletului și codul articolului. Nu mai scrii nimic de mână.
- **Produse la raft.** Numărul EAN-13 al unui produs sau un GS1 Data Matrix de pe o cutie, cu GTIN, lot și data expirării.
- **Bilete și cărți de îmbarcare.** Textul din codurile QR, Aztec și PDF417. Dacă biletul este valabil sau nu, hotărăște apoi sistemul tău.
- **Afișe, meniuri și ambalaje.** Înainte de tipar verifici dacă un cod QR cu logo și culori încă se citește.
- **Capturi de ecran.** Scoți linkul dintr-un cod QR afișat pe ecran fără să mai cauți telefonul.

## Start rapid

<p align="center">
  <a href="../assets/scenes/ro/parcel.jpg"><img src="../assets/scenes/ro/parcel.jpg" alt="Un colet galben printre nuci și miere. Pe etichetă se află un cod QR vișiniu pe fond roz și, dedesubt, un cod de bare lung" width="100%"></a>
</p>

Pe eticheta acestui colet cu miere și nuci se află un cod QR și un cod de bare. Instalează `qrscan` cu Homebrew pe macOS sau Linux ([Windows și alte sisteme](#linia-de-comandă)), apoi citește imaginea:

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/ro/parcel.jpg
qrscan parcel.jpg --plain
```

O singură scanare îți dă ambele coduri: linkul din codul QR și codul articolului din codul de bare.

```text
qr_code	https://qrcode-ai.com/ro-RO
code128	STOCK-4827
```

Aici, `--plain` scrie câte un rând pentru fiecare cod, cu formatul și textul lui. Fără `--plain`, `qrscan parcel.jpg` scrie tot raportul în format JSON, cu poziția fiecărui cod în imagine, iar `qrscan parcel.jpg --pretty` afișează un rezumat ușor de citit.

Vrei să încerci fără să instalezi nimic? Această [pagină demonstrativă](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/ro/) îți citește imaginile direct în browser, cu același motor.

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/ro/videoclipuri/rust-coduri-qr-coduri-de-bare-imagine/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="Vezi scanerul la lucru" width="640"></a>
</p>

**[Vezi scanerul la lucru](https://qrcode-ai-com.github.io/ro/videoclipuri/rust-coduri-qr-coduri-de-bare-imagine/)**<br>
Acest videoclip intră încet într-o singură scanare: pătratele, colțurile, literele și ce se întâmplă când pe cod cade suc de cireșe. Cu subtitrare.<!-- /qrcode-ai-readme-film:v1 -->

## Exemple din imagini

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/ro/market.jpg"><img src="../assets/scenes/ro/market.jpg" alt="O tarabă din piață văzută de sus: struguri, ardei, telemea, trei etichete și un bon, cu cinci coduri tipărite în total" width="100%"></a>
      <p><b>Mai multe coduri deodată</b><br>Trei etichete și un bon, cinci coduri, cinci formate:</p>
      <p>Cod QR: <code>https://qrcode-ai.com/ro-RO</code><br>EAN-13: <code>2400612002405</code><br>Data Matrix: <code>LADA-07</code><br>Code 128: <code>48120612</code><br>Aztec: <code>RON 68</code>, adică 68 de lei</p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="Un afiș decolorat pe un perete violet: din codul QR a rămas doar un liliachiu pal pe fond crem" width="100%"></a>
      <p><b>Un cod decolorat</b><br>Afișul acesta a stat luni întregi la soare. Cerneala s-a decolorat, codul QR se citește încă, dar nota i-a scăzut la 55 din 100. <a href="../assets/samples/poster-clear.jpg">Când era nou</a>, afișul primea 92.</p>
      <p>Cod QR: <code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="O doză de suc de portocale roșii, cu o vulpe desenată și un cod de bare tipărit clar pe o parte" width="100%"></a>
      <p><b>Un cod de bare clar</b><br>O doză de suc, exact ca la casă. Scanerul citește toate cele treisprezece cifre:</p>
      <p>EAN-13: <code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="O ceașcă de cafea și un croissant pe masa însorită a unei cafenele, fără niciun cod în imagine" width="100%"></a>
      <p><b>Niciun cod</b><br>O cafea, un croissant și nimic de scanat. Lista <code>detections</code> este goală, iar <code>qrscan</code> se încheie cu codul de ieșire <code>1</code>. Este un răspuns, nu o eroare.</p>
    </td>
  </tr>
</table>

Ca să citești și tu imaginea din piață, elimină limita de timp cu `--budget-ms 0`:

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/ro/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

Cele opt [imagini de exemplu](../assets/scenes/README.md) și textul exact al fiecărui cod se află în depozitul de cod (în engleză).

## Instalare

Toate pachetele folosesc același motor, iar raportul arată la fel peste tot. Versiunea publicată este 0.16.0. Paginile pachetelor și magazinele de extensii sunt în mare parte în engleză.

### Linia de comandă

Pe macOS și Linux instalezi comanda din [depozitul Homebrew](https://github.com/qrcode-ai-com/homebrew-tap) cu `brew install qrcode-ai-com/tap/qrscan`. Pe Windows folosești [depozitul Scoop](https://github.com/qrcode-ai-com/scoop-bucket):

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

Există pachete și pentru Debian, Ubuntu, Fedora, Arch Linux, Nix și Termux. Comanda pentru fiecare sistem se găsește pe [pagina de instalare](https://qrcode-ai-com.github.io/ro/instalare-cititor-coduri-de-bare/).

### JavaScript

Există un pachet [pentru Node.js](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) și altul [pentru browser](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm), bazat pe WebAssembly:

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

Așa citești imaginea coletului cu Node.js:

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

Într-o pagină web, `file` este fișierul ales de vizitator. Fișierul rămâne în browserul lui:

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

[Pachetul de pe PyPI](https://pypi.org/project/qrcode-barcode-scanner/) se instalează cu `pip`:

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

Motorul în sine este o [bibliotecă de pe crates.io](https://crates.io/crates/qrcode-barcode-scanner):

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

### Container Docker

[Imaginea publică](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) citește o fotografie din directorul curent, fără rețea, pe Linux AMD64 și ARM64:

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### Aplicații mobile și alte limbaje

| Platformă | Instalare |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android, în Kotlin<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS și macOS, în Swift<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C# și .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

Pachetele pentru Go și PHP pornesc comanda `qrscan`, așa că instaleaz-o mai întâi. Pentru Android, adaugă în Gradle depozitul `https://jitpack.io`. Sistemele pe care au fost testate pachetele pentru Flutter, Android și iOS sunt trecute în [ghidul de alegere a pachetului](../guides/choosing-a-surface.mdx) (în engleză).

Preferi să pornești de la limbajul tău de programare? Paginile în română despre [SDK-ul pentru coduri QR](https://qrcode-ai.com/ro-RO/scanare-cod-qr/sdk) și [SDK-ul pentru coduri de bare](https://qrcode-ai.com/ro-RO/cititor-cod-de-bare/sdk) prezintă pe rând fiecare pachet, cu un prim exemplu de cod.

### Editoare, browser și automatizare

| Unde | Ce poți face |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner), iar pentru editoare similare [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) | Dai clic dreapta pe o imagine din proiect și apare textul fiecărui cod<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/ro/firefox/addon/qr-code-barcode-scanner/)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | Citești un cod QR sau un cod de bare dintr-o pagină web, dintr-o captură de ecran sau dintr-un fișier |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | Introduci în notiță textul codurilor dintr-o imagine din seiful tău |
| [WordPress](https://ro.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | Pui un scaner pe o pagină a site-ului, cu un bloc sau un scurtcod |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | Adaugi un modul de scanare în paginile site-ului |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | Oprești lansarea unei versiuni când lipsește un cod așteptat dintr-o imagine a depozitului |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | Citești imagini într-un flux de lucru, pe propriul tău server. Se instalează din meniul community nodes:<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | Citești imaginile care trec printr-un flux<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | Dai clic dreapta pe o imagine aflată lângă notebookurile tale<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [Agenți de programare](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | Un agent AI citește codurile dintr-o imagine a proiectului printr-un server MCP<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

[Lista completă](../../distribution/README.md) (în engleză) arată stadiul fiecărui pachet și al fiecărei extensii.

## Scanare cu camera

Într-o pagină web, pachetul WebAssembly pornește camera, o alege pe cea din spate la telefon și citește cadru cu cadru:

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

Funcțiile `showCodes` și `showMessage` le scrii tu. Browserul pornește camera numai pe o pagină HTTPS sau pe `localhost` și numai după acordul vizitatorului. Un link citit nu se deschide niciodată singur. [Ghidul pentru browser](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (în engleză) arată și cum încadrezi fiecare cod în imagine.

## Verificarea calității unui cod QR

Un cod QR care se citește pe ecran poate să nu se mai citească atunci când este tipărit mic. Profilul `full` pune codul la încercare: dimensiune, neclaritate, contrast, perspectivă, rotație, lumină, margine albă și rezerva de corectare a erorilor. Primești o notă de la 0 la 100 și câteva sfaturi. Într-un script, linia aceasta reușește doar dacă afișul obține cel puțin 70:

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| Profil | Când îl alegi |
|---|---|
| `full` | Implicit: cea mai atentă căutare, cu notă de calitate |
| `fast` | Răspuns mai rapid pentru imagini clare |
| `frame` | Imagini de la cameră, fără notă |

Măsurătorile urmează principiile standardului ISO 15415 și nu înlocuiesc o certificare. [Calculul notei](../SCORING.md) este explicat în engleză.

## Formate acceptate

| Grup | Formate |
|---|---|
| Coduri QR | QR Code, Micro QR, Micro QR dreptunghiular (rMQR) |
| Alte coduri 2D | Data Matrix, Aztec, PDF417, MaxiCode |
| Comerț | EAN-13, EAN-8, UPC-A, UPC-E |
| Alte coduri de bare | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

Un cod Aztec care nu se află în centrul imaginii, precum și un Aztec sau un PDF417 foarte înclinat pot scăpa uneori scanării. Nu știi cum se numește codul din fața ta? Ghidul arată [fiecare format pe un obiect real](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) (în engleză).

## Erori frecvente

| Ce vezi | De ce | Ce faci |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | Fișierul este un PDF, o fotografie HEIC sau o pagină web salvată ca `.png` | Convertește-l în PNG, JPEG, WebP sau GIF |
| `exceeds limit`<br>`QRS-002` sau `QRS-003` | O latură a imaginii depășește 10.000 de pixeli sau imaginea întreagă depășește 64 de milioane de pixeli | Micșorează imaginea sau ridică limita pentru fișierele în care ai încredere |
| `buffer length … does not match expected …`<br>`QRS-004` | Imaginea camerei nu este în format RGBA | Trimite exact `width * height * 4` octeți, în ordinea RGBA |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | Numele formatelor trebuie să fie cele din raport | Scrie `qr_code`. Mesajul de eroare enumeră toate numele |
| Lipsesc coduri, iar `trace.budget_exhausted` are valoarea `true` | Limita de timp a oprit căutarea | Dă-i mai mult timp: `--budget-ms 0`, în JavaScript `budgetMs: 0`, în Python `budget_ms=0` |

## Întrebări frecvente

**Văd codul, de ce nu este găsit?**<br>De cele mai multe ori codul este prea mic, neclar, tăiat sau tipărit fără margine albă. Fă din nou fotografia, mai de aproape și drept din față, apoi încearcă cu `--budget-ms 0`. Opt cauze cu imagini: [de ce nu funcționează un cod QR](https://qrcode-ai-com.github.io/ro/codul-qr-nu-functioneaza/).

**Poate citi mai multe coduri dintr-o singură fotografie?**<br>Da. O scanare caută toate formatele și întoarce fiecare cod cu poziția lui. Dacă aștepți doar anumite formate, numește-le: `--formats ean13,code128`.

**Dar un cod QR deteriorat sau acoperit de un logo?**<br>Adesea se citește, pentru că mecanismul de corectare a erorilor completează ce lipsește. Dacă este acoperită o parte prea mare, niciun cititor nu mai poate recupera textul.

**Imaginile mele ajung pe internet?**<br>Nu. Scanerul rulează în programul tău, nu deschide nicio conexiune și nu trimite imagini. Ai nevoie de rețea doar la instalare.

**Cum citesc un cod QR dintr-un PDF?**<br>Transformă mai întâi fiecare pagină în imagine, de exemplu cu `pdftoppm -r 200 -png file.pdf page`, apoi citește imaginile.

**Este gratuit, chiar și într-un produs comercial?**<br>Da. Trebuie doar să păstrezi textele licențelor care vin cu pachetul.

## QR Code AI

Motorul a fost scris pentru QR Code AI. Dacă vrei să scanezi ceva chiar acum, deschide [cititorul de coduri QR online](https://qrcode-ai.com/ro-RO/scanare-cod-qr) sau [cititorul de coduri de bare online](https://qrcode-ai.com/ro-RO/cititor-cod-de-bare). Amândouă merg cu camera, cu un fișier sau cu o imagine lipită, fără cont. Pentru iPhone și Android există [aplicația de scanat coduri QR](https://qrcode-ai.com/ro-RO/scanare-cod-qr/app) și [aplicația de scanat coduri de bare](https://qrcode-ai.com/ro-RO/cititor-cod-de-bare/app). Sunt gratuite, fără reclame, și merg și fără internet.

Proiectul acesta citește coduri, nu le creează. Pentru asta poți [crea un cod QR](https://qrcode-ai.com/ro-RO/creare-cod-qr) cu logoul și culorile tale sau poți folosi [generatorul de coduri de bare](https://qrcode-ai.com/ro-RO/generator-de-coduri-de-bare) pentru EAN-13, UPC-A, Code 128 ori Data Matrix. Ghidurile în română îți arată cum să adaugi [citirea codurilor QR](https://qrcode-ai.com/ro-RO/scanare-cod-qr/integrations) și [citirea codurilor de bare](https://qrcode-ai.com/ro-RO/cititor-cod-de-bare/integrations) în instrumentele pe care le folosești deja. Restul se găsește pe [qrcode-ai.com](https://qrcode-ai.com/ro-RO).

## Documentație, ajutor și licență

Există și un ghid scurt în română: [scanarea unui cod QR sau de bare dintr-o fotografie](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/ro).

Documentația detaliată este în engleză: [ghidul cu exerciții](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), [comanda `qrscan`](../api/cli.mdx), paginile despre [Node.js](../api/node.mdx), [browser](../api/wasm.mdx), [Python](https://qrcode-barcode-scanner.readthedocs.io/en/latest/) și [Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/), [raportul câmp cu câmp](../api/report.mdx) și [comparația cu alte cititoare](../comparison.mdx).

Ai un cod care nu se citește? Deschide un [tichet](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) cu fotografia și versiunea pe care o folosești. O vulnerabilitate se raportează conform [politicii de securitate](../../SECURITY.md) (în engleză).

Codul proiectului este sub [licența MIT](../../LICENSE), iar pachetele care conțin motorul sub `MIT AND Apache-2.0 AND ISC`. Le poți folosi, modifica și distribui, inclusiv în produse cu plată, cât timp păstrezi textele licențelor. [Ghidul licențelor](../../LICENSING.md) (în engleză) prezintă fiecare pachet.

<sub>Numele și logourile limbajelor și ale instrumentelor aparțin proprietarilor lor. Ele indică doar instrumentul și nu înseamnă un parteneriat. Mărcile, evenimentul și prețurile din imagini sunt inventate.</sub>
