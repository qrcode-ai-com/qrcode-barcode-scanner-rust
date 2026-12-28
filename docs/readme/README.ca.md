<p align="center">
  <b>Català</b>&nbsp;· <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>Més idiomes</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/ca-ES">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-ca-dark.webp?v=3d977f694903">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-ca-light.webp?v=9845326d417f" alt="Un sol motor escrit en Rust llegeix el codi QR d'un cartell de concert, el codi de barres EAN-13 d'una llauna de refresc i el codi Aztec d'una targeta d'embarcament, per a Rust, Node.js, el navegador, Python, Go, PHP i la línia d'ordres" width="100%">
    </picture>
  </a>
</p>

# Escanejar codi QR i codi de barres amb codi obert

Aquest lector de codi obert serveix per escanejar codis QR i codis de barres al teu ordinador o dins del teu propi programa. Dona-li una foto, una captura de pantalla o la imatge d'una càmera i obtindràs el text, el format i la posició de cada codi QR i de cada codi de barres. El fas servir amb l'ordre `qrscan` o com a biblioteca per a JavaScript, Python, Rust, .NET, Go, PHP, Swift, Kotlin i Flutter. Els codis es llegeixen al teu dispositiu i cap imatge no s'envia enlloc.

[![Versió](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=Versi%C3%B3&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![Llicència MIT](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=Llic%C3%A8ncia)](../../LICENSING.md)

[Inici ràpid](#inici-ràpid) · [Exemples](#exemples-amb-imatges) · [Instal·lació](#installació) · [Càmera](#escanejar-amb-la-càmera) · [Formats](#formats-admesos) · [Errors](#errors-freqüents) · [Preguntes](#preguntes-freqüents)

## Per a què serveix

- **Paquets i existències.** Una sola foto de l'etiqueta et dona el número del paquet i la referència de l'article. No cal tornar a teclejar res.
- **Productes al prestatge.** El número EAN-13 d'un producte, o un GS1 Data Matrix en una capsa, amb el GTIN, el lot i la data de caducitat.
- **Entrades i targetes d'embarcament.** El text dels codis QR, Aztec i PDF417. Si l'entrada és vàlida, ho decideix després el teu sistema.
- **Cartells, menús i envasos.** Comprova abans d'imprimir que un codi QR amb logotip i colors encara es llegeix.
- **Captures de pantalla.** Treu l'enllaç d'un codi QR de la pantalla sense haver d'agafar el mòbil.

## Inici ràpid

<p align="center">
  <a href="../assets/scenes/ca/parcel.jpg"><img src="../assets/scenes/ca/parcel.jpg" alt="Un paquet blau fosc entre mandarines i ametlles. A l'etiqueta hi ha un codi QR verd fosc sobre fons verd clar i, a sota, un codi de barres llarg" width="100%"></a>
</p>

L'etiqueta d'aquest paquet de mandarines porta un codi QR i un codi de barres. Instal·la `qrscan` amb Homebrew a macOS o Linux ([Windows i altres sistemes](#línia-dordres)) i llegeix la imatge:

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/ca/parcel.jpg
qrscan parcel.jpg --plain
```

Un sol escaneig dona els dos codis: l'enllaç del codi QR i la referència de l'article del codi de barres.

```text
qr_code	https://qrcode-ai.com/ca-ES
code128	STOCK-4827
```

Aquí, `--plain` escriu una línia per a cada codi, amb el format i el text. Sense `--plain`, `qrscan parcel.jpg` escriu tot l'informe en JSON, amb la posició de cada codi a la imatge, i `qrscan parcel.jpg --pretty` mostra un resum fàcil de llegir.

Ho vols provar sense instal·lar res? Aquesta [pàgina de demostració](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/ca/) llegeix les teves imatges al navegador mateix, amb el mateix motor.

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/ca/videos/rust-llegir-codis-qr-barres-imatge/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="Mira com funciona l’escàner" width="640"></a>
</p>

**[Mira com funciona l’escàner](https://qrcode-ai-com.github.io/ca/videos/rust-llegir-codis-qr-barres-imatge/)**<br>
Aquest vídeo entra a poc a poc dins d’un escaneig: els quadrats, les cantonades, les lletres i què passa quan cau suc de cirera sobre el codi. Amb subtítols.<!-- /qrcode-ai-readme-film:v1 -->

## Exemples amb imatges

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/ca/market.jpg"><img src="../assets/scenes/ca/market.jpg" alt="Una taula de mercat vista des de dalt: tomàquets, olives, pebrots verds, tres etiquetes i un tiquet, amb cinc codis impresos en total" width="100%"></a>
      <p><b>Diversos codis alhora</b><br>Tres etiquetes i un tiquet, cinc codis, cinc formats:</p>
      <p>Codi QR: <code>https://qrcode-ai.com/ca-ES</code><br>EAN-13: <code>2400612002405</code><br>Data Matrix: <code>CAIXA-07</code><br>Code 128: <code>48120612</code><br>Aztec: <code>EUR 15,00</code>, és a dir, 15 euros</p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="Un cartell descolorit en una paret lila: del codi QR només en queda un lila pàl·lid sobre fons crema" width="100%"></a>
      <p><b>Un codi descolorit</b><br>Aquest cartell ha passat mesos al sol. La tinta s'ha descolorit, el codi QR encara es llegeix, però la puntuació ha baixat a 55 sobre 100. <a href="../assets/samples/poster-clear.jpg">Quan era nou</a>, el cartell obtenia 92.</p>
      <p>Codi QR: <code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="Una llauna de refresc de taronja sanguina amb una guineu dibuixada i un codi de barres ben imprès al costat" width="100%"></a>
      <p><b>Un codi de barres net</b><br>Una llauna de refresc, igual que a la caixa. L'escàner llegeix les tretze xifres:</p>
      <p>EAN-13: <code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="Una tassa de cafè i un croissant en una taula assolellada d'una cafeteria, sense cap codi a la imatge" width="100%"></a>
      <p><b>Cap codi</b><br>Un cafè, un croissant i res per escanejar. La llista <code>detections</code> és buida i <code>qrscan</code> acaba amb el codi de sortida <code>1</code>. És una resposta, no una avaria.</p>
    </td>
  </tr>
</table>

Per llegir tu mateix la imatge del mercat, treu el límit de temps amb `--budget-ms 0`:

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/ca/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

Les vuit [imatges d'exemple](../assets/scenes/README.md) i el text exacte de cada codi són al repositori (en anglès).

## Instal·lació

Tots els paquets fan servir el mateix motor i l'informe té la mateixa forma a tot arreu. La versió publicada és la 0.16.0. Les pàgines dels paquets i les botigues d'extensions són gairebé totes en anglès.

### Línia d'ordres

A macOS i Linux, l'ordre s'instal·la des del [repositori de Homebrew](https://github.com/qrcode-ai-com/homebrew-tap) amb `brew install qrcode-ai-com/tap/qrscan`. A Windows, fes servir el [repositori de Scoop](https://github.com/qrcode-ai-com/scoop-bucket):

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

També hi ha paquets per a Debian, Ubuntu, Fedora, Arch Linux, Nix i Termux. Trobaràs l'ordre de cada sistema a la [pàgina d'instal·lació](https://qrcode-ai-com.github.io/ca/installar-lector-codis-de-barres/).

### JavaScript

Hi ha un paquet [per a Node.js](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) i un altre [per al navegador](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm), basat en WebAssembly:

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

Així es llegeix la imatge del paquet amb Node.js:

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

En una pàgina web, `file` és el fitxer que tria el visitant. Aquest fitxer no surt del seu navegador:

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

El [paquet de PyPI](https://pypi.org/project/qrcode-barcode-scanner/) s'instal·la amb `pip`:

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

El motor mateix és una [biblioteca a crates.io](https://crates.io/crates/qrcode-barcode-scanner):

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

### Contenidor Docker

La [imatge pública](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) llegeix una foto de la carpeta actual sense xarxa, a Linux AMD64 i ARM64:

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### Aplicacions mòbils i altres llenguatges

| Plataforma | Instal·lació |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android, en Kotlin<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS i macOS, en Swift<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C# i .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

Els paquets de Go i PHP criden l'ordre `qrscan`, així que instal·la-la primer. Per a Android, afegeix el repositori `https://jitpack.io` al Gradle. La [guia per triar un paquet](../guides/choosing-a-surface.mdx) (en anglès) diu en quins sistemes s'han provat els paquets de Flutter, Android i iOS.

T'estimes més començar pel teu llenguatge de programació? Les pàgines en català sobre l'[SDK de codis QR](https://qrcode-ai.com/ca-ES/esc%C3%A0ner-codis-qr/sdk) i l'[SDK de codis de barres](https://qrcode-ai.com/ca-ES/lector-codis-barres/sdk) presenten els paquets un per un, amb un primer exemple de codi.

### Editors, navegador i automatització

| On | Què hi pots fer |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner), i [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) per a editors semblants | Fer clic amb el botó dret en una imatge del projecte i veure el text de cada codi<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/en-US/firefox/addon/qr-code-barcode-scanner/) (en anglès)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | Llegir un codi QR o un codi de barres d'una pàgina web, d'una captura de pantalla o d'un fitxer |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | Inserir a la nota el text dels codis d'una imatge de la teva arca |
| [WordPress](https://ca.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | Posar un escàner en una pàgina del teu lloc web, amb un bloc o un codi de substitució |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | Afegir un mòdul d'escàner a les pàgines del lloc web |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | Aturar una publicació quan falta un codi esperat en una imatge del repositori |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | Llegir imatges en un flux de treball, al teu propi servidor. S'instal·la des del menú community nodes:<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | Llegir les imatges que passen per un flux<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | Fer clic amb el botó dret en una imatge que tens al costat dels teus quaderns<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [Agents de programació](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | Un agent d'IA llegeix els codis d'una imatge del projecte a través d'un servidor MCP<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

La [llista completa](../../distribution/README.md) (en anglès) mostra l'estat de cada paquet i de cada extensió.

## Escanejar amb la càmera

En una pàgina web, el paquet WebAssembly obre la càmera, tria la del darrere en un mòbil i llegeix fotograma a fotograma:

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

Les funcions `showCodes` i `showMessage` les escrius tu. El navegador només obre la càmera en una pàgina HTTPS o a `localhost`, i només quan el visitant hi està d'acord. Un enllaç llegit no s'obre mai sol. La [guia del navegador](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (en anglès) també ensenya a dibuixar un marc al voltant de cada codi de la imatge.

## Comprovar la qualitat d'un codi QR

Un codi QR que es llegeix a la pantalla pot deixar de llegir-se quan s'imprimeix petit. El perfil `full` posa a prova el codi: mida, desenfocament, contrast, perspectiva, rotació, llum, marge blanc i reserva de correcció d'errors. Reps una puntuació de 0 a 100 i alguns consells. En un script, aquesta línia només té èxit si el cartell obté almenys 70:

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| Perfil | Quan triar-lo |
|---|---|
| `full` | Per defecte: la cerca més minuciosa, amb puntuació de qualitat |
| `fast` | Resposta més ràpida per a imatges nítides |
| `frame` | Imatges de càmera, sense puntuació |

Les mesures segueixen els principis de la norma ISO 15415 i no substitueixen una certificació. El [càlcul de la puntuació](../SCORING.md) s'explica en anglès.

## Formats admesos

| Grup | Formats |
|---|---|
| Codis QR | QR Code, Micro QR, Micro QR rectangular (rMQR) |
| Altres codis 2D | Data Matrix, Aztec, PDF417, MaxiCode |
| Comerç | EAN-13, EAN-8, UPC-A, UPC-E |
| Altres codis de barres | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

Un codi Aztec que no és al centre de la imatge, o un codi Aztec o PDF417 molt inclinat, de vegades es pot escapar. No saps com es diu el codi que tens al davant? La guia ensenya [cada format en un objecte real](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) (en anglès).

## Errors freqüents

| Què veus | Per què | Què has de fer |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | El fitxer és un PDF, una foto HEIC o una pàgina web desada com a `.png` | Converteix-lo a PNG, JPEG, WebP o GIF |
| `exceeds limit`<br>`QRS-002` o `QRS-003` | Un costat de la imatge passa de 10.000 píxels, o la imatge sencera passa de 64 milions de píxels | Redueix la imatge o apuja el límit per als fitxers en què confies |
| `buffer length … does not match expected …`<br>`QRS-004` | La imatge de la càmera no és en RGBA | Envia exactament `width * height * 4` bytes, en l'ordre RGBA |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | Els noms dels formats han de ser els de l'informe | Escriu `qr_code`. El missatge d'error enumera tots els noms |
| Falten codis i `trace.budget_exhausted` val `true` | El límit de temps ha aturat la cerca | Dona-li més temps: `--budget-ms 0`, en JavaScript `budgetMs: 0`, en Python `budget_ms=0` |

## Preguntes freqüents

**Jo veig el codi, per què no el troba?**<br>Gairebé sempre és massa petit, borrós, retallat o imprès sense marge blanc. Torna a fer la foto de més a prop i ben de cara, i prova amb `--budget-ms 0`. Vuit causes amb imatges: [per què no funciona un codi QR](https://qrcode-ai-com.github.io/ca/codi-qr-no-funciona/).

**Pot llegir diversos codis d'una sola foto?**<br>Sí. Un escaneig busca tots els formats i retorna cada codi amb la seva posició. Si només esperes alguns formats, digues quins: `--formats ean13,code128`.

**I un codi QR malmès o tapat per un logotip?**<br>Sovint es llegeix igualment, perquè la correcció d'errors completa el que falta. Si n'hi ha una part massa gran tapada, cap escàner no pot recuperar el text.

**Les meves imatges s'envien a internet?**<br>No. L'escàner s'executa dins del teu programa, no obre cap connexió i no envia imatges. Només necessites xarxa per instal·lar-lo.

**Com llegeixo un codi QR dins d'un PDF?**<br>Primer converteix cada pàgina en una imatge, per exemple amb `pdftoppm -r 200 -png file.pdf page`, i després llegeix les imatges.

**És gratuït, també en un producte comercial?**<br>Sí. Només cal que conservis els textos de les llicències que acompanyen el paquet.

## QR Code AI

El motor es va escriure per a QR Code AI. Si vols escanejar alguna cosa ara mateix, obre el [lector de codis QR en línia](https://qrcode-ai.com/ca-ES/esc%C3%A0ner-codis-qr) o el [lector de codis de barres en línia](https://qrcode-ai.com/ca-ES/lector-codis-barres). Tots dos funcionen amb la càmera, un fitxer o una imatge enganxada, sense compte. Per a iPhone i Android hi ha l'[aplicació per escanejar codis QR](https://qrcode-ai.com/ca-ES/esc%C3%A0ner-codis-qr/app) i l'[aplicació per escanejar codis de barres](https://qrcode-ai.com/ca-ES/lector-codis-barres/app). Són gratuïtes, sense anuncis, i també funcionen sense internet.

Aquest projecte llegeix codis, no en crea. Per a això pots [crear un codi QR](https://qrcode-ai.com/ca-ES/crear-codi-qr) amb el teu logotip i els teus colors, o fer servir el [generador de codis de barres](https://qrcode-ai.com/ca-ES/generador-codis-barres) per a EAN-13, UPC-A, Code 128 o Data Matrix. Les guies en català expliquen com afegir la [lectura de codis QR](https://qrcode-ai.com/ca-ES/esc%C3%A0ner-codis-qr/integrations) i la [lectura de codis de barres](https://qrcode-ai.com/ca-ES/lector-codis-barres/integrations) a les eines que ja fas servir. Tota la resta és a [qrcode-ai.com](https://qrcode-ai.com/ca-ES).

## Documentació, ajuda i llicència

També hi ha una guia breu en català: [escanejar un codi QR o de barres des d’una foto](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/ca).

La documentació detallada és en anglès: la [guia amb exercicis](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), l'[ordre `qrscan`](../api/cli.mdx), les pàgines sobre [Node.js](../api/node.mdx), el [navegador](../api/wasm.mdx), [Python](https://qrcode-barcode-scanner.readthedocs.io/en/latest/) i [Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/), l'[informe camp per camp](../api/report.mdx) i la [comparació amb altres escàners](../comparison.mdx).

Tens un codi que no es llegeix? Obre una [incidència](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) amb la foto i la versió que fas servir. Les vulnerabilitats es comuniquen segons la [política de seguretat](../../SECURITY.md) (en anglès).

El codi del projecte té [llicència MIT](../../LICENSE), i els paquets que contenen el motor, `MIT AND Apache-2.0 AND ISC`. Els pots fer servir, modificar i distribuir, també en un producte de pagament, sempre que conservis els textos de les llicències. La [guia de llicències](../../LICENSING.md) (en anglès) repassa cada paquet.

<sub>Els noms i els logotips dels llenguatges i de les eines pertanyen als seus propietaris. Aquí només indiquen l'eina i no signifiquen cap col·laboració. Les marques, l'esdeveniment i els preus de les imatges són inventats.</sub>
