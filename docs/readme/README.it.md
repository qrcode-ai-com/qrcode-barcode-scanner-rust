<p align="center">
  <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <b>Italiano</b>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>Altre lingue</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/it-IT">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-it-dark.webp?v=396683a0a1bd">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-it-light.webp?v=5c3cf4b3a57a" alt="Un solo motore scritto in Rust legge il QR code di un manifesto da concerto, il codice a barre EAN-13 di una lattina e il codice Aztec di una carta d’imbarco, per Rust, Node.js, browser, Python, Go, PHP e riga di comando" width="100%">
    </picture>
  </a>
</p>

# Lettore QR code e codici a barre, open source

Un lettore QR code open source da installare sul tuo computer o da inserire nel tuo programma. Dagli una foto, uno screenshot o l’immagine di una fotocamera: ti restituisce il testo, il formato e la posizione di ogni QR code e di ogni codice a barre. È un comando, `qrscan`, e una libreria per JavaScript, Python, Rust, .NET, Go, PHP, Swift, Kotlin e Flutter. La lettura avviene sul tuo dispositivo e nessuna immagine viene inviata altrove.

[![Versione](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=versione&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![Licenza MIT](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=licenza)](../../LICENSING.md)

[Per iniziare](#per-iniziare) · [Esempi con immagini](#esempi-con-immagini) · [Installazione](#installazione) · [Fotocamera](#leggere-un-codice-con-la-fotocamera) · [Formati](#formati-riconosciuti) · [Errori](#errori-comuni) · [Domande](#domande-frequenti)

## A che cosa serve

- **Pacchi e magazzino.** Dalla foto di un’etichetta ricavi il numero del pacco e il codice dell’articolo, senza riscrivere nulla.
- **Prodotti sullo scaffale.** L’EAN-13 di un prodotto, o il Data Matrix GS1 di una confezione con GTIN, lotto e scadenza.
- **Biglietti e carte d’imbarco.** Il testo dei codici QR, Aztec e PDF417. Poi è il tuo programma a decidere se il biglietto è valido.
- **Manifesti, menù e confezioni.** Prima di stampare controlli che il QR code si legga ancora, con il logo e i colori scelti.
- **Screenshot.** Recuperi il link di un QR code che hai sullo schermo, senza prendere il telefono.

## Per iniziare

<p align="center">
  <a href="../assets/scenes/it/parcel.jpg"><img src="../assets/scenes/it/parcel.jpg" alt="Un pacco di cartone tra bergamotti, olive e pasta corta. Sull’etichetta ci sono un QR code marrone scuro su fondo verde chiaro e, sotto, un lungo codice a barre" width="100%"></a>
</p>

Sull’etichetta di questo pacco di bergamotti e olive ci sono un QR code e un codice a barre. Installa `qrscan` con Homebrew, su macOS o Linux ([Windows e altri sistemi](#riga-di-comando)), poi leggi l’immagine:

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/it/parcel.jpg
qrscan parcel.jpg --plain
```

Una sola lettura dà entrambi i codici, il link del QR code e la sigla del codice a barre:

```text
qr_code	https://qrcode-ai.com/it-IT
code128	STOCK-4827
```

Qui `--plain` scrive una riga per ogni codice, con il formato e il testo. Senza `--plain`, `qrscan parcel.jpg` scrive tutto il rapporto in JSON, con la posizione di ogni codice nell’immagine, e `qrscan parcel.jpg --pretty` ne mostra un riassunto leggibile.

Per provare senza installare nulla, questa [pagina dimostrativa](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/it/) legge le tue immagini nel browser, con lo stesso motore.

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/it/video/rust-leggere-qr-code-codici-a-barre/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="Guarda lo scanner al lavoro" width="640"></a>
</p>

**[Guarda lo scanner al lavoro](https://qrcode-ai-com.github.io/it/video/rust-leggere-qr-code-codici-a-barre/)**<br>
Questo video entra lentamente in una sola scansione: i quadratini, gli angoli, le lettere e cosa succede quando il succo di ciliegia cade sul codice. Con sottotitoli.<!-- /qrcode-ai-readme-film:v1 -->

## Esempi con immagini

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/it/market.jpg"><img src="../assets/scenes/it/market.jpg" alt="Un banco del mercato visto dall’alto: pomodorini, zucchine con il fiore, basilico, tre cartellini e uno scontrino, con cinque codici stampati" width="100%"></a>
      <p><b>Più codici insieme</b><br>Tre cartellini e uno scontrino: cinque codici, cinque formati.</p>
      <p>QR code: <code>https://qrcode-ai.com/it-IT</code><br>EAN-13: <code>2400612002405</code><br>Data Matrix: <code>CASSETTA-07</code><br>Code 128: <code>48120612</code><br>Aztec: <code>PAGATO 14,50</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="Un manifesto sbiadito su un muro viola: il QR code è ormai lilla chiaro su crema" width="100%"></a>
      <p><b>Un codice consumato</b><br>Un manifesto rimasto mesi al sole. L’inchiostro è sbiadito, il QR code si legge ancora e il voto è sceso a 55 su 100. <a href="../assets/samples/poster-clear.jpg">Appena stampato</a>, il manifesto prendeva 92.</p>
      <p>QR code: <code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="Una lattina di aranciata rossa con una volpe disegnata e un codice a barre nitido sul lato" width="100%"></a>
      <p><b>Un codice a barre nitido</b><br>Una lattina di aranciata rossa, come alla cassa. Il lettore dà tutte e tredici le cifre:</p>
      <p>EAN-13: <code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="Una tazza di caffè e un cornetto sul tavolino di un bar, al sole, senza nessun codice" width="100%"></a>
      <p><b>Nessun codice</b><br>Un caffè, un cornetto e niente da leggere. L’elenco <code>detections</code> resta vuoto e <code>qrscan</code> termina con il codice di uscita <code>1</code>: è una risposta, non un guasto.</p>
    </td>
  </tr>
</table>

Per leggere tu stesso l’immagine del mercato, togli il limite di tempo con `--budget-ms 0`:

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/it/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

Le otto [immagini di esempio](../assets/scenes/README.md) e il testo esatto dei loro codici sono nel repository (in inglese).

## Installazione

In ogni pacchetto c’è lo stesso motore, e il rapporto ha ovunque la stessa forma. La versione pubblicata è la 0.16.0.

### Riga di comando

Su macOS e Linux, il [repository Homebrew](https://github.com/qrcode-ai-com/homebrew-tap) installa il comando con `brew install qrcode-ai-com/tap/qrscan`. Su Windows usa il [repository Scoop](https://github.com/qrcode-ai-com/scoop-bucket):

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

Anche Debian, Ubuntu, Fedora, Arch Linux, Nix e Termux hanno il loro pacchetto: la [pagina di installazione](https://qrcode-ai-com.github.io/it/installare-lettore-codici-a-barre/) riporta il comando di ciascuno.

### JavaScript

C’è un pacchetto [per Node.js](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) e uno [per il browser](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm), in WebAssembly:

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

Con Node.js, leggi l’immagine del pacco:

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

In una pagina web, `file` è il file scelto dal visitatore, e resta nel suo browser:

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

Il [pacchetto su PyPI](https://pypi.org/project/qrcode-barcode-scanner/) si installa con `pip`:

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

Il motore è una [libreria pubblicata su crates.io](https://crates.io/crates/qrcode-barcode-scanner):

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

L’[immagine pubblica](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) legge una foto della cartella corrente senza usare la rete, su Linux AMD64 e ARM64:

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### App mobili e altri linguaggi

| Per | Installazione |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android, con Kotlin<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS e macOS, con Swift<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C# e .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

I pacchetti per Go e PHP richiamano il comando `qrscan`, che va installato prima. Per Android, aggiungi a Gradle il repository `https://jitpack.io`. Per Flutter, Android e iOS, la [guida alla scelta](../guides/choosing-a-surface.mdx) (in inglese) dice su quali sistemi è stato provato ogni pacchetto.

Se preferisci partire dal tuo linguaggio di programmazione, le pagine in italiano sull’[SDK per leggere QR code](https://qrcode-ai.com/it-IT/lettore-qr-code/sdk) e sull’[SDK per leggere codici a barre](https://qrcode-ai.com/it-IT/lettore-codice-barre/sdk) presentano ogni pacchetto e un primo esempio di codice.

### Editor, browser e automazione

| Dove | Che cosa ci fai |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner) e, per gli editor compatibili, [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) | Clic destro su un’immagine del progetto: compare il testo di ogni codice<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/it/firefox/addon/qr-code-barcode-scanner/)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | Leggere un QR code o un codice a barre che vedi in una pagina, in uno screenshot o in un file |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | Inserire in una nota il testo dei codici di un’immagine del tuo vault |
| [WordPress](https://it.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | Mettere un lettore in una pagina del sito, con un blocco o uno shortcode |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | Mettere un modulo di lettura nelle pagine del sito |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | Fermare una pubblicazione quando in un’immagine del repository manca un codice atteso |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | Leggere le immagini di un flusso di lavoro sul tuo server. Si installa dai nodi della community:<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | Leggere le immagini che passano in un flusso<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | Clic destro su un’immagine, accanto ai tuoi notebook<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [Agenti di programmazione](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | Far leggere a un agente i codici di un’immagine del progetto, con un server MCP<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

L’[elenco completo](../../distribution/README.md) (in inglese) riporta lo stato di ogni pacchetto e di ogni estensione.

## Leggere un codice con la fotocamera

In una pagina web, il pacchetto WebAssembly apre la fotocamera, sceglie quella posteriore del telefono e legge un’immagine dopo l’altra:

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

`showCodes` e `showMessage` sono funzioni tue. Il browser apre la fotocamera solo in una pagina HTTPS o su `localhost`, e solo con il consenso del visitatore. Un link letto non si apre mai da solo. La [guida per il browser](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (in inglese) mostra anche come disegnare una cornice intorno a ogni codice.

## Controllare la qualità di un QR code

Un QR code può leggersi bene sullo schermo e non leggersi più quando è stampato in piccolo. Il profilo `full` lo mette alla prova: dimensione, sfocatura, contrasto, prospettiva, rotazione, luce, margine bianco e riserva di correzione. Ti dà un voto da 0 a 100 e qualche consiglio. In uno script, questa riga riesce solo se il manifesto arriva almeno a 70:

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| Profilo | Quando sceglierlo |
|---|---|
| `full` | Quello predefinito: la ricerca più approfondita, con il voto di qualità |
| `fast` | Una risposta più rapida su immagini nitide |
| `frame` | Le immagini di una fotocamera, senza voto |

Queste misure si ispirano alla norma ISO 15415 e non valgono come certificazione. Il [calcolo del voto](../SCORING.md) è spiegato in inglese.

## Formati riconosciuti

| Famiglia | Formati |
|---|---|
| QR code | QR code, Micro QR, Micro QR rettangolare (rMQR) |
| Altri codici 2D | Data Matrix, Aztec, PDF417, MaxiCode |
| Commercio | EAN-13, EAN-8, UPC-A, UPC-E |
| Altri codici a barre | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

Un codice Aztec lontano dal centro dell’immagine, oppure un Aztec o un PDF417 molto inclinato, può sfuggire alla lettura. Non sai come si chiama il tuo codice? La guida mostra [ogni formato su un oggetto reale](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) (in inglese).

## Errori comuni

| Che cosa vedi | Perché | Che cosa fare |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | Il file è un PDF, una foto HEIC o una pagina web salvata come `.png` | Convertilo in PNG, JPEG, WebP o GIF |
| `exceeds limit`<br>`QRS-002` o `QRS-003` | L’immagine supera i 10.000 pixel per lato o i 64 milioni di pixel in tutto | Riducila, oppure alza il limite se ti fidi del file |
| `buffer length … does not match expected …`<br>`QRS-004` | L’immagine della fotocamera non è in RGBA | Passa esattamente `width * height * 4` byte, nell’ordine RGBA |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | I formati hanno gli stessi nomi del rapporto | Scrivi `qr_code`: il messaggio riporta tutti i nomi |
| Mancano dei codici e `trace.budget_exhausted` vale `true` | Il limite di tempo ha fermato la ricerca | Dai più tempo: `--budget-ms 0`, `budgetMs: 0` in JavaScript, `budget_ms=0` in Python |

## Domande frequenti

**Perché non trova nessun codice, se io ne vedo uno?**<br>Quasi sempre è troppo piccolo, sfocato, tagliato o stampato senza il margine bianco. Rifai la foto più da vicino e di fronte, poi riprova con `--budget-ms 0`. Otto cause con immagini: [perché un QR code non funziona](https://qrcode-ai-com.github.io/it/qr-code-non-funziona/).

**Può leggere più codici in una sola foto?**<br>Sì. Una lettura cerca tutti i formati e restituisce ogni codice con la sua posizione. Se ti servono solo alcuni formati, indicali: `--formats ean13,code128`.

**E un QR code rovinato o coperto da un logo?**<br>Spesso sì: la correzione degli errori recupera ciò che manca. Se la parte coperta è troppo grande, nessun lettore può ricostruire il testo.

**Le mie immagini finiscono su Internet?**<br>No. Il lettore lavora dentro il tuo programma, non apre connessioni e non invia immagini. La rete serve solo per l’installazione.

**Come leggo un QR code dentro un PDF?**<br>Prima trasforma ogni pagina in un’immagine, per esempio con `pdftoppm -r 200 -png file.pdf page`, poi leggi le immagini.

**È gratis, anche per un prodotto commerciale?**<br>Sì. Conserva i testi di licenza che trovi nel pacchetto.

## QR Code AI

Questo motore è nato per QR Code AI. Per leggere subito un codice, apri il [lettore QR code online](https://qrcode-ai.com/it-IT/lettore-qr-code) o il [lettore di codici a barre online](https://qrcode-ai.com/it-IT/lettore-codice-barre): usano la fotocamera, un file o un’immagine incollata, senza account. Per iPhone e Android ci sono l’[app per leggere i QR code](https://qrcode-ai.com/it-IT/lettore-qr-code/app) e l’[app per i codici a barre](https://qrcode-ai.com/it-IT/lettore-codice-barre/app), gratuite, senza pubblicità e utilizzabili anche offline.

Questo progetto legge i codici, non li crea. Per quello puoi [creare un QR code](https://qrcode-ai.com/it-IT/crea-qr-code) con il tuo logo e i tuoi colori, o usare il [generatore di codici a barre](https://qrcode-ai.com/it-IT/generatore-barcode) per un EAN-13, un UPC-A, un Code 128 o un Data Matrix. Le guide in italiano spiegano come portare nei tuoi strumenti la [lettura dei QR code](https://qrcode-ai.com/it-IT/lettore-qr-code/integrations) e la [lettura dei codici a barre](https://qrcode-ai.com/it-IT/lettore-codice-barre/integrations). Tutto il resto è su [qrcode-ai.com](https://qrcode-ai.com/it-IT).

## Documentazione, assistenza e licenza

C’è una guida breve in italiano: [leggere un QR code o un codice a barre da una foto](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/it). Sono in italiano anche la [documentazione Python](https://qrcode-barcode-scanner.readthedocs.io/it/latest/) e il [notebook per Google Colab](https://colab.research.google.com/github/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/examples/notebooks/scan-images.it.ipynb), che legge un QR code e un codice a barre passo per passo.

La documentazione dettagliata è in inglese: la [guida con i tutorial](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), il [comando `qrscan`](../api/cli.mdx), le pagine su [Node.js](../api/node.mdx), [browser](../api/wasm.mdx) e [Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/), il [rapporto campo per campo](../api/report.mdx) e il [confronto con altri lettori](../comparison.mdx).

Un codice non si lascia leggere? Apri una [segnalazione](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) con la foto e la versione che usi. Per una falla di sicurezza, segui la [politica di sicurezza](../../SECURITY.md) (in inglese).

Il codice del progetto è sotto [licenza MIT](../../LICENSE), i pacchetti che contengono il motore sotto `MIT AND Apache-2.0 AND ISC`. Puoi usarlo, modificarlo e ridistribuirlo, anche in un prodotto a pagamento, conservando i testi di licenza. La [guida alle licenze](../../LICENSING.md) (in inglese) descrive ogni pacchetto.

<sub>I nomi e i loghi dei linguaggi e degli strumenti appartengono ai rispettivi proprietari. Indicano uno strumento, non una collaborazione. I marchi, il concerto e i prezzi nelle immagini sono inventati.</sub>
