<p align="center">
  <a href="../../README.md">English</a>&nbsp;· <b>Français</b>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>Autres langues</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/fr-FR">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-fr-dark.webp?v=9d72f3796d4f">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-fr-light.webp?v=22784a250030" alt="Un seul moteur écrit en Rust lit le QR code d’une affiche de concert, le code-barres EAN-13 d’une canette et le code Aztec d’une carte d’embarquement, pour Rust, Node.js, le navigateur, Python, Go, PHP et la ligne de commande" width="100%">
    </picture>
  </a>
</p>

# Scanner QR code et code-barres, open source

Un scanner QR code open source, à installer sur votre ordinateur ou à intégrer dans votre programme. Donnez-lui une photo, une capture d’écran ou l’image d’une caméra : il donne le texte, le format et la position de chaque QR code et de chaque code-barres. C’est une commande, `qrscan`, et une bibliothèque pour JavaScript, Python, Rust, .NET, Go, PHP, Swift, Kotlin et Flutter. La lecture se fait sur votre appareil, et aucune image n’est envoyée.

[![Version](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=version&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![Licence MIT](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=licence%20du%20code)](../../LICENSING.md)

[Démarrage rapide](#démarrage-rapide) · [Exemples en images](#exemples-en-images) · [Installation](#installation) · [Caméra](#lire-un-code-avec-la-caméra) · [Formats](#formats-reconnus) · [Erreurs](#erreurs-courantes) · [Questions](#questions-fréquentes)

## À quoi ça sert

- **Colis et stock.** La photo d’une étiquette donne le numéro du colis et la référence de l’article, sans rien ressaisir.
- **Articles en rayon.** L’EAN-13 d’un produit, ou le Data Matrix GS1 d’une boîte avec son GTIN, son lot et sa date de péremption.
- **Billets et cartes d’embarquement.** Le texte des codes QR, Aztec et PDF417. Votre logiciel décide ensuite si le billet est valable.
- **Affiches, menus et emballages.** Avant d’imprimer, vous vérifiez que le QR code se lit encore avec son logo et ses couleurs.
- **Captures d’écran.** Vous récupérez le lien d’un QR code affiché à l’écran, sans sortir votre téléphone.

## Démarrage rapide

<p align="center">
  <a href="../assets/scenes/fr/parcel.jpg"><img src="../assets/scenes/fr/parcel.jpg" alt="Un colis vert vu de dessus, entouré de poires et de noix. Son étiquette porte un QR code vert foncé sur fond vert clair et, dessous, un long code-barres" width="100%"></a>
</p>

Sur l’étiquette de ce colis de poires et de noix, il y a un QR code et un code-barres. Installez `qrscan` avec Homebrew, sur macOS ou Linux ([Windows et autres systèmes](#ligne-de-commande)), puis lisez l’image :

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/fr/parcel.jpg
qrscan parcel.jpg --plain
```

Une seule lecture donne les deux codes, le lien du QR code et la référence du code-barres :

```text
qr_code	https://qrcode-ai.com/fr-FR
code128	STOCK-4827
```

Ici, `--plain` écrit une ligne par code, avec son format et son texte. Sans `--plain`, `qrscan parcel.jpg` écrit tout le rapport en JSON, avec la position de chaque code dans l’image, et `qrscan parcel.jpg --pretty` en donne un résumé à lire.

Rien à installer pour essayer : cette [page de démonstration](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/fr/) lit vos images dans le navigateur, avec le même moteur.

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/fr/videos/rust-lire-qr-codes-codes-barres-image/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="Voir le scanner à l’œuvre" width="640"></a>
</p>

**[Voir le scanner à l’œuvre](https://qrcode-ai-com.github.io/fr/videos/rust-lire-qr-codes-codes-barres-image/)**<br>
Ce film entre dans un scan, au ralenti : les carrés, les coins, les lettres, et ce qui se passe quand du jus de cerise tombe sur le code. Avec sous-titres.<!-- /qrcode-ai-readme-film:v1 -->

## Exemples en images

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/fr/market.jpg"><img src="../assets/scenes/fr/market.jpg" alt="Une nappe de marché couleur abricot vue de dessus : abricots, courgettes, thym, fromages de chèvre, trois étiquettes et un ticket de caisse, avec cinq codes imprimés" width="100%"></a>
      <p><b>Plusieurs codes à la fois</b><br>Trois étiquettes et un ticket de caisse, cinq codes, cinq formats :</p>
      <p>QR code : <code>https://qrcode-ai.com/fr-FR</code><br>EAN-13 : <code>2400612002405</code><br>Data Matrix : <code>CAGETTE-07</code><br>Code 128 : <code>48120612</code><br>Aztec : <code>PAYE 14,50</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="Une affiche pâlie sur un mur violet : le QR code n’est plus que mauve clair sur crème" width="100%"></a>
      <p><b>Un code usé</b><br>Une affiche restée des mois au soleil. L’encre a pâli, le QR code se lit encore, et sa note est tombée à 55 sur 100. <a href="../assets/samples/poster-clear.jpg">Neuve</a>, l’affiche obtenait 92.</p>
      <p>QR code : <code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="Une canette de soda à l’orange sanguine, illustrée d’un renard, avec un code-barres net sur le côté" width="100%"></a>
      <p><b>Un code-barres bien net</b><br>Une canette de soda à l’orange sanguine, comme en caisse. Le scanner lit les treize chiffres :</p>
      <p>EAN-13 : <code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="Une tasse de café et un croissant sur une table de café au soleil, sans aucun code" width="100%"></a>
      <p><b>Aucun code</b><br>Un café, un croissant et rien à lire. La liste <code>detections</code> est vide et <code>qrscan</code> se termine avec le code <code>1</code> : c’est une réponse, pas une panne.</p>
    </td>
  </tr>
</table>

Pour lire vous-même l’image du marché, retirez la limite de temps avec `--budget-ms 0` :

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/fr/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

Les huit [images d’exemple](../assets/scenes/README.md) et le texte exact de leurs codes sont dans le dépôt (en anglais).

## Installation

Le même moteur est derrière chaque paquet, et le rapport a partout la même forme. La version publiée est la 0.16.0.

### Ligne de commande

Sur macOS et Linux, le [dépôt Homebrew](https://github.com/qrcode-ai-com/homebrew-tap) installe la commande avec `brew install qrcode-ai-com/tap/qrscan`. Sur Windows, passez par le [dépôt Scoop](https://github.com/qrcode-ai-com/scoop-bucket) :

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

Debian, Ubuntu, Fedora, Arch Linux, Nix et Termux ont aussi leur paquet : la [page d’installation](https://qrcode-ai-com.github.io/fr/installer-lecteur-qr-code/) donne la commande de chacun.

### JavaScript

Il y a un paquet [pour Node.js](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) et un autre [pour le navigateur](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm), en WebAssembly :

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

Avec Node.js, lisez l’image du colis :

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

Dans une page web, `file` est le fichier choisi par le visiteur. Il reste dans son navigateur :

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

Le [paquet PyPI](https://pypi.org/project/qrcode-barcode-scanner/) s’installe avec `pip` :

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

Le moteur est une [bibliothèque publiée sur crates.io](https://crates.io/crates/qrcode-barcode-scanner) :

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

### Conteneur Docker

L’[image publique](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) lit une photo du dossier courant sans réseau, sur Linux AMD64 et ARM64 :

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### Applications mobiles et autres langages

| Pour | Installation |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android, en Kotlin<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS et macOS, en Swift<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C# et .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

Go et PHP pilotent la commande `qrscan`, à installer d’abord. Pour Android, ajoutez le dépôt `https://jitpack.io` à Gradle. Pour Flutter, Android et iOS, le [guide de choix](../guides/choosing-a-surface.mdx) (en anglais) dit sur quels systèmes chaque paquet a été essayé.

Pour partir de votre langage, ouvrez la page en français du [SDK scanner QR code](https://qrcode-ai.com/fr-FR/scanner-qr-code/sdk) ou celle du [SDK scanner code-barres](https://qrcode-ai.com/fr-FR/scanner-code-barres/sdk) : chacune présente les paquets un par un, avec un premier exemple de code.

### Éditeurs, navigateur et automatisation

| Où | Ce que vous y faites |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner), et [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) pour les éditeurs voisins | Clic droit sur une image du projet : le texte de chaque code s’affiche<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/fr/firefox/addon/qr-code-barcode-scanner/)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | Lire un QR code ou un code-barres vu dans une page, une capture d’écran ou un fichier |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | Insérer dans une note le texte des codes d’une image du coffre |
| [WordPress](https://fr.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | Ajouter un scanner à une page du site, avec un bloc ou un code court |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | Ajouter un module scanner aux pages du site |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | Arrêter une publication quand un code attendu manque dans une image du dépôt |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | Lire les images d’un workflow, sur votre propre serveur. À installer depuis les nœuds communautaires :<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | Lire les images qui passent dans un flux<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | Clic droit sur une image, à côté de vos notebooks<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [Assistants de code](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | Laisser un agent lire les codes d’une image du projet, avec un serveur MCP<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

La [liste complète](../../distribution/README.md) (en anglais) donne l’état de chaque paquet et de chaque extension.

## Lire un code avec la caméra

Dans une page web, le paquet WebAssembly ouvre la caméra, choisit celle du dos du téléphone et lit image après image :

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

`showCodes` et `showMessage` sont vos propres fonctions. Le navigateur n’ouvre la caméra que sur une page HTTPS ou sur `localhost`, après l’accord du visiteur, et un lien lu n’est jamais ouvert tout seul. Le [guide du navigateur](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (en anglais) montre aussi comment entourer chaque code dans l’image.

## Vérifier la qualité d’un QR code

Un QR code peut se lire sur votre écran et refuser de se lire une fois imprimé en petit. Le profil `full` le met à l’épreuve : taille, flou, contraste, perspective, rotation, lumière, marge blanche et réserve de correction. Il donne une note de 0 à 100 et des conseils. Dans un script, cette ligne ne réussit que si l’affiche obtient au moins 70 :

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| Profil | Quand le choisir |
|---|---|
| `full` | Par défaut : la recherche la plus poussée, avec la note de qualité |
| `fast` | Une réponse plus rapide sur des images nettes |
| `frame` | Les images d’une caméra, sans note |

Ces mesures s’inspirent de la norme ISO 15415 et ne valent pas une certification. Le [calcul de la note](../SCORING.md) est expliqué en anglais.

## Formats reconnus

| Famille | Formats |
|---|---|
| QR codes | QR Code, Micro QR, Micro QR rectangulaire (rMQR) |
| Codes 2D et empilés | Data Matrix, Aztec, PDF417, MaxiCode |
| Commerce | EAN-13, EAN-8, UPC-A, UPC-E |
| Autres codes-barres | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

Un code Aztec décentré, ou un Aztec ou un PDF417 très incliné, peut échapper à la lecture. Vous hésitez sur le nom d’un code ? Le guide montre [chaque format sur un objet réel](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) (en anglais).

## Erreurs courantes

| Ce que vous voyez | Pourquoi | Que faire |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | Le fichier est un PDF, une photo HEIC ou une page web enregistrée en `.png` | Convertissez-le en PNG, JPEG, WebP ou GIF |
| `exceeds limit`<br>`QRS-002` ou `QRS-003` | L’image dépasse 10 000 pixels de côté ou 64 millions de pixels en tout | Réduisez-la, ou relevez la limite pour des fichiers sûrs |
| `buffer length … does not match expected …`<br>`QRS-004` | L’image de la caméra n’est pas en RGBA | Envoyez exactement `width * height * 4` octets, dans l’ordre RGBA |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | Les noms de formats sont ceux du rapport | Écrivez `qr_code` : le message donne tous les noms |
| Il manque des codes et `trace.budget_exhausted` vaut `true` | La limite de temps a arrêté la recherche | Donnez plus de temps : `--budget-ms 0`, `budgetMs: 0` en JavaScript, `budget_ms=0` en Python |

## Questions fréquentes

**Pourquoi aucun code n’est trouvé alors que j’en vois un ?**<br>Le plus souvent, il est trop petit, flou, coupé ou imprimé sans sa marge blanche. Reprenez la photo de plus près, bien en face, puis relancez avec `--budget-ms 0`. Huit causes et leurs solutions, images à l’appui : [pourquoi un QR code ne fonctionne pas](https://qrcode-ai-com.github.io/fr/qr-code-ne-fonctionne-pas/).

**Peut-on lire plusieurs codes sur une seule photo ?**<br>Oui. Une lecture cherche tous les formats et renvoie chaque code avec sa position. Si vous n’attendez que certains formats, nommez-les : `--formats ean13,code128`.

**Et un QR code abîmé ou couvert par un logo ?**<br>Souvent oui : la correction d’erreurs retrouve ce qui manque. Quand une trop grande partie est cachée, aucun lecteur ne peut retrouver le texte.

**Mes images partent-elles sur Internet ?**<br>Non. Le scanner tourne dans votre programme, n’ouvre aucune connexion et n’envoie aucune image. Seule l’installation a besoin du réseau.

**Comment lire un QR code dans un PDF ?**<br>Transformez d’abord chaque page en image, par exemple avec `pdftoppm -r 200 -png file.pdf page`, puis lisez les images.

**Est-ce gratuit, même pour un produit commercial ?**<br>Oui. Gardez les textes de licence fournis avec le paquet.

## QR Code AI

Ce moteur a été écrit pour QR Code AI. Pour lire un code tout de suite, ouvrez le [scanner QR code en ligne](https://qrcode-ai.com/fr-FR/scanner-qr-code) ou le [lecteur de code-barres en ligne](https://qrcode-ai.com/fr-FR/scanner-code-barres) : ils prennent la caméra, un fichier ou une image collée, sans compte. Sur iPhone et Android, l’[application pour scanner un QR code](https://qrcode-ai.com/fr-FR/scanner-qr-code/app) et l’[application pour les codes-barres](https://qrcode-ai.com/fr-FR/scanner-code-barres/app) sont gratuites et marchent sans connexion.

Ce projet lit les codes, il n’en fabrique pas. Pour cela, vous pouvez [créer un QR code](https://qrcode-ai.com/fr-FR/cr%C3%A9er-qr-code) avec votre logo et vos couleurs, ou passer par le [générateur de codes-barres](https://qrcode-ai.com/fr-FR/g%C3%A9n%C3%A9rateur-codes-barres) pour un EAN-13, un UPC-A, un Code 128 ou un Data Matrix. Des guides en français expliquent comment brancher la [lecture des QR codes](https://qrcode-ai.com/fr-FR/scanner-qr-code/integrations) et la [lecture des codes-barres](https://qrcode-ai.com/fr-FR/scanner-code-barres/integrations) dans vos outils, et le reste est sur [qrcode-ai.com](https://qrcode-ai.com/fr-FR).

## Documentation, aide et licence

Un guide court existe en français : [scanner un QR code ou un code-barres dans une photo](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/fr). La [documentation Python](https://qrcode-barcode-scanner.readthedocs.io/fr/latest/) est aussi en français, tout comme le [notebook pour Google Colab](https://colab.research.google.com/github/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/examples/notebooks/scan-images.fr.ipynb), qui lit un QR code et un code-barres pas à pas.

La documentation détaillée est en anglais : le [guide et ses tutoriels](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), la [commande `qrscan`](../api/cli.mdx), les pages [Node.js](../api/node.mdx), [navigateur](../api/wasm.mdx) et [Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/), le [rapport champ par champ](../api/report.mdx) et la [comparaison avec d’autres lecteurs](../comparison.mdx).

Un code qui résiste ? Ouvrez un [ticket](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) avec la photo et la version utilisée. Une faille se signale selon la [politique de sécurité](../../SECURITY.md) (en anglais).

Le code du projet est sous [licence MIT](../../LICENSE), et les paquets qui contiennent le moteur sous `MIT AND Apache-2.0 AND ISC`. Vous pouvez l’utiliser, le modifier et le redistribuer, y compris dans un produit payant, en gardant les textes de licence. Le [guide des licences](../../LICENSING.md) (en anglais) détaille chaque paquet.

<sub>Les noms et les logos des langages et des outils appartiennent à leurs propriétaires. Ils désignent un outil et n’indiquent aucun partenariat. Les marques, l’événement et les prix visibles sur les images sont inventés.</sub>
