<p align="center">
  <b>Ελληνικά</b>&nbsp;· <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>Περισσότερες γλώσσες</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/el-GR">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-el-dark.webp?v=ca69657701ac">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-el-light.webp?v=6afc4943ec21" alt="Μία μηχανή γραμμένη σε Rust διαβάζει τον κωδικό QR μιας αφίσας συναυλίας, το barcode EAN-13 ενός κουτιού αναψυκτικού και τον κωδικό Aztec μιας κάρτας επιβίβασης, για Rust, Node.js, πρόγραμμα περιήγησης, Python, Go, PHP και γραμμή εντολών" width="100%">
    </picture>
  </a>
</p>

# QR code scanner και barcode scanner ανοιχτού κώδικα

Αυτός ο QR code scanner ανοιχτού κώδικα διαβάζει και barcode, και λειτουργεί στον υπολογιστή σας ή μέσα στο δικό σας πρόγραμμα. Του δίνετε μια φωτογραφία, ένα στιγμιότυπο οθόνης ή την εικόνα μιας κάμερας και παίρνετε το κείμενο, τη μορφή και τη θέση κάθε κωδικού QR και κάθε barcode. Θα τον βρείτε ως εντολή `qrscan` και ως βιβλιοθήκη για JavaScript, Python, Rust, .NET, Go, PHP, Swift, Kotlin και Flutter. Η ανάγνωση γίνεται στη συσκευή σας και καμία εικόνα δεν στέλνεται πουθενά.

[![Έκδοση](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=%CE%88%CE%BA%CE%B4%CE%BF%CF%83%CE%B7&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![Άδεια MIT](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=%CE%86%CE%B4%CE%B5%CE%B9%CE%B1)](../../LICENSING.md)

[Γρήγορη αρχή](#γρήγορη-αρχή) · [Παραδείγματα](#παραδείγματα-σε-εικόνες) · [Εγκατάσταση](#εγκατάσταση) · [Κάμερα](#σάρωση-με-την-κάμερα) · [Μορφές](#μορφές-που-διαβάζει) · [Σφάλματα](#συχνά-σφάλματα) · [Ερωτήσεις](#συχνές-ερωτήσεις)

## Πού χρησιμεύει

- **Δέματα και αποθήκη.** Μία φωτογραφία της ετικέτας δίνει τον αριθμό του δέματος και τον κωδικό του είδους. Δεν ξαναπληκτρολογείτε τίποτα.
- **Προϊόντα στο ράφι.** Ο αριθμός EAN-13 ενός προϊόντος ή ένα GS1 Data Matrix σε συσκευασία, με GTIN, παρτίδα και ημερομηνία λήξης.
- **Εισιτήρια και κάρτες επιβίβασης.** Το κείμενο των κωδικών QR, Aztec και PDF417. Αν το εισιτήριο ισχύει, το αποφασίζει μετά το δικό σας σύστημα.
- **Αφίσες, μενού και συσκευασίες.** Ελέγχετε πριν από την εκτύπωση ότι ένας κωδικός QR με λογότυπο και χρώματα διαβάζεται ακόμη.
- **Στιγμιότυπα οθόνης.** Παίρνετε τον σύνδεσμο από έναν κωδικό QR που βλέπετε στην οθόνη, χωρίς να βγάλετε το κινητό.

## Γρήγορη αρχή

<p align="center">
  <a href="../assets/scenes/el/parcel.jpg"><img src="../assets/scenes/el/parcel.jpg" alt="Βαθύ μπλε δέμα ανάμεσα σε μανταρίνια και αμύγδαλα. Στην ετικέτα του υπάρχει σκούρος καφέ κωδικός QR σε ανοιχτό πορτοκαλί φόντο και από κάτω ένα μακρύ barcode" width="100%"></a>
</p>

Η ετικέτα σε αυτό το δέμα με μανταρίνια έχει έναν κωδικό QR και ένα barcode. Εγκαταστήστε το `qrscan` με το Homebrew σε macOS ή Linux ([Windows και άλλα συστήματα](#γραμμή-εντολών)) και διαβάστε την εικόνα:

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/el/parcel.jpg
qrscan parcel.jpg --plain
```

Μία σάρωση δίνει και τους δύο κωδικούς: τον σύνδεσμο του κωδικού QR και τον κωδικό είδους του barcode.

```text
qr_code	https://qrcode-ai.com/el-GR
code128	STOCK-4827
```

Εδώ το `--plain` γράφει μία γραμμή για κάθε κωδικό, με τη μορφή και το κείμενό του. Χωρίς αυτό, το `qrscan parcel.jpg` γράφει ολόκληρη την αναφορά σε JSON, με τη θέση κάθε κωδικού στην εικόνα, ενώ το `qrscan parcel.jpg --pretty` δείχνει μια σύνοψη που διαβάζεται εύκολα.

Θέλετε να δοκιμάσετε χωρίς εγκατάσταση; Αυτή η [σελίδα επίδειξης](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/el/) διαβάζει τις εικόνες σας μέσα στο πρόγραμμα περιήγησης, με την ίδια μηχανή.

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/el/vinteo/rust-anagnosi-qr-code-barcode-eikona/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="Δείτε πώς λειτουργεί ο σαρωτής" width="640"></a>
</p>

**[Δείτε πώς λειτουργεί ο σαρωτής](https://qrcode-ai-com.github.io/el/vinteo/rust-anagnosi-qr-code-barcode-eikona/)**<br>
Η ταινία μπαίνει αργά μέσα σε μία σάρωση: τα τετραγωνάκια, οι γωνίες, τα γράμματα και τι γίνεται όταν στάζει χυμός κεράσι στον κωδικό. Με υπότιτλους.<!-- /qrcode-ai-readme-film:v1 -->

## Παραδείγματα σε εικόνες

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/el/market.jpg"><img src="../assets/scenes/el/market.jpg" alt="Πάγκος λαϊκής αγοράς από ψηλά: λεμόνια, φέτα, ντομάτες, τρεις ετικέτες και μια απόδειξη, με πέντε τυπωμένους κωδικούς συνολικά" width="100%"></a>
      <p><b>Πολλοί κωδικοί μαζί</b><br>Τρεις ετικέτες και μια απόδειξη, πέντε κωδικοί, πέντε μορφές:</p>
      <p>Κωδικός QR: <code>https://qrcode-ai.com/el-GR</code><br>EAN-13: <code>2400612002405</code><br>Data Matrix: <code>KAFASI-07</code><br>Code 128: <code>48120612</code><br>Aztec: <code>EUR 14,00</code>, δηλαδή 14 ευρώ</p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="Ξεθωριασμένη αφίσα σε μοβ τοίχο: από τον κωδικό QR έχει μείνει μόνο ανοιχτό λιλά πάνω σε κρεμ" width="100%"></a>
      <p><b>Ένας ξεθωριασμένος κωδικός</b><br>Η αφίσα έμεινε μήνες στον ήλιο και το μελάνι ξεθώριασε. Ο κωδικός QR διαβάζεται ακόμη, αλλά η βαθμολογία του έπεσε στο 55 στα 100. <a href="../assets/samples/poster-clear.jpg">Όταν ήταν καινούργια</a>, η αφίσα έπαιρνε 92.</p>
      <p>Κωδικός QR: <code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="Κουτί αναψυκτικού σαγκουίνι με μια ζωγραφισμένη αλεπού και καθαρά τυπωμένο barcode στο πλάι" width="100%"></a>
      <p><b>Ένα καθαρό barcode</b><br>Ένα κουτί αναψυκτικού, όπως στο ταμείο. Ο σαρωτής διαβάζει και τα δεκατρία ψηφία:</p>
      <p>EAN-13: <code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="Ένα φλιτζάνι καφέ και ένα κρουασάν στο ηλιόλουστο τραπέζι ενός καφέ, χωρίς κανέναν κωδικό στην εικόνα" width="100%"></a>
      <p><b>Κανένας κωδικός</b><br>Ένας καφές, ένα κρουασάν και τίποτα για σάρωση. Η λίστα <code>detections</code> είναι κενή και το <code>qrscan</code> τελειώνει με κωδικό εξόδου <code>1</code>. Είναι απάντηση, όχι βλάβη.</p>
    </td>
  </tr>
</table>

Για να διαβάσετε κι εσείς την εικόνα της αγοράς, αφαιρέστε το χρονικό όριο με το `--budget-ms 0`:

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/el/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

Οι οκτώ [εικόνες παραδείγματος](../assets/scenes/README.md) και το ακριβές κείμενο κάθε κωδικού βρίσκονται στο αποθετήριο (στα αγγλικά).

## Εγκατάσταση

Όλα τα πακέτα χρησιμοποιούν την ίδια μηχανή και η αναφορά έχει παντού την ίδια δομή. Η δημοσιευμένη έκδοση είναι η 0.16.0. Οι σελίδες των πακέτων και τα καταστήματα επεκτάσεων είναι κυρίως στα αγγλικά.

### Γραμμή εντολών

Σε macOS και Linux η εντολή εγκαθίσταται από το [αποθετήριο Homebrew](https://github.com/qrcode-ai-com/homebrew-tap) με το `brew install qrcode-ai-com/tap/qrscan`. Στα Windows χρησιμοποιήστε το [αποθετήριο Scoop](https://github.com/qrcode-ai-com/scoop-bucket):

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

Υπάρχουν πακέτα και για Debian, Ubuntu, Fedora, Arch Linux, Nix και Termux. Την εντολή για κάθε σύστημα θα τη βρείτε στη [σελίδα εγκατάστασης](https://qrcode-ai-com.github.io/el/egkatastasi-qr-code-scanner/).

### JavaScript

Υπάρχει ένα πακέτο [για το Node.js](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) και άλλο ένα [για το πρόγραμμα περιήγησης](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm), που βασίζεται στο WebAssembly:

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

Έτσι διαβάζετε την εικόνα του δέματος με το Node.js:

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

Σε μια ιστοσελίδα, το `file` είναι το αρχείο που επιλέγει ο επισκέπτης. Το αρχείο δεν φεύγει από το πρόγραμμα περιήγησής του:

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

Το [πακέτο του PyPI](https://pypi.org/project/qrcode-barcode-scanner/) εγκαθίσταται με το `pip`:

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

Η ίδια η μηχανή είναι μια [βιβλιοθήκη στο crates.io](https://crates.io/crates/qrcode-barcode-scanner):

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

### Κοντέινερ Docker

Η [δημόσια εικόνα](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) διαβάζει μια φωτογραφία από τον τρέχοντα φάκελο χωρίς δίκτυο, σε Linux AMD64 και ARM64:

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### Εφαρμογές για κινητά και άλλες γλώσσες

| Πλατφόρμα | Εγκατάσταση |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android, σε Kotlin<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS και macOS, σε Swift<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C# και .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

Τα πακέτα για Go και PHP καλούν την εντολή `qrscan`, οπότε εγκαταστήστε την πρώτα. Για Android, προσθέστε στο Gradle το αποθετήριο `https://jitpack.io`. Σε ποια συστήματα δοκιμάστηκαν τα πακέτα για Flutter, Android και iOS αναφέρεται στον [οδηγό επιλογής πακέτου](../guides/choosing-a-surface.mdx) (στα αγγλικά).

Προτιμάτε να ξεκινήσετε από τη γλώσσα προγραμματισμού σας; Οι ελληνικές σελίδες για το [SDK σάρωσης κωδικών QR](https://qrcode-ai.com/el-GR/%CF%83%CE%B1%CF%81%CF%89%CF%84%CE%AE%CF%82-qr-code/sdk) και το [SDK σάρωσης barcode](https://qrcode-ai.com/el-GR/%CF%83%CE%B1%CF%81%CF%89%CF%84%CE%AE%CF%82-barcode/sdk) παρουσιάζουν ένα ένα τα πακέτα, με ένα πρώτο παράδειγμα κώδικα.

### Επεξεργαστές κώδικα, πρόγραμμα περιήγησης και αυτοματισμοί

| Πού | Τι κάνετε εκεί |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner), και [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) για παρόμοιους επεξεργαστές | Κάνετε δεξί κλικ σε μια εικόνα του έργου και εμφανίζεται το κείμενο κάθε κωδικού<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/el/firefox/addon/qr-code-barcode-scanner/)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | Διαβάζετε έναν κωδικό QR ή ένα barcode από ιστοσελίδα, στιγμιότυπο οθόνης ή αρχείο |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | Εισάγετε στη σημείωση το κείμενο των κωδικών μιας εικόνας από το θησαυροφυλάκιό σας |
| [WordPress](https://el.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | Βάζετε έναν σαρωτή σε μια σελίδα του ιστότοπού σας, με μπλοκ ή με shortcode |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | Προσθέτετε ένα ένθεμα σαρωτή στις σελίδες του ιστότοπου |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | Σταματάτε την κυκλοφορία μιας έκδοσης όταν λείπει ένας αναμενόμενος κωδικός από εικόνα του αποθετηρίου |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | Διαβάζετε εικόνες σε μια ροή εργασίας, στον δικό σας διακομιστή. Εγκατάσταση από το μενού community nodes:<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | Διαβάζετε τις εικόνες που περνούν από μια ροή<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | Κάνετε δεξί κλικ σε μια εικόνα δίπλα στα σημειωματάριά σας<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [Πράκτορες προγραμματισμού](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | Ένας πράκτορας ΤΝ διαβάζει τους κωδικούς μιας εικόνας του έργου μέσω διακομιστή MCP<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

Ο [πλήρης κατάλογος](../../distribution/README.md) (στα αγγλικά) δείχνει την κατάσταση κάθε πακέτου και κάθε επέκτασης.

## Σάρωση με την κάμερα

Σε μια ιστοσελίδα, το πακέτο WebAssembly ανοίγει την κάμερα, στο κινητό διαλέγει την πίσω και διαβάζει καρέ καρέ:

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

Τις συναρτήσεις `showCodes` και `showMessage` τις γράφετε εσείς. Το πρόγραμμα περιήγησης ανοίγει την κάμερα μόνο σε σελίδα HTTPS ή στο `localhost`, και μόνο αφού συμφωνήσει ο επισκέπτης. Ένας σύνδεσμος που διαβάστηκε δεν ανοίγει ποτέ μόνος του. Ο [οδηγός για το πρόγραμμα περιήγησης](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (στα αγγλικά) δείχνει επίσης πώς να σχεδιάσετε ένα πλαίσιο γύρω από κάθε κωδικό.

## Έλεγχος ποιότητας ενός κωδικού QR

Ένας κωδικός QR που διαβάζεται στην οθόνη μπορεί να μη διαβάζεται όταν τυπωθεί μικρός. Το προφίλ `full` ελέγχει τον κωδικό ως προς το μέγεθος, το θόλωμα, την αντίθεση, την προοπτική, την περιστροφή, τον φωτισμό, το λευκό περιθώριο και το απόθεμα διόρθωσης σφαλμάτων. Παίρνετε μια βαθμολογία από 0 έως 100 και συμβουλές. Σε ένα σενάριο εντολών, αυτή η γραμμή πετυχαίνει μόνο αν η αφίσα πάρει τουλάχιστον 70:

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| Προφίλ | Πότε το διαλέγετε |
|---|---|
| `full` | Προεπιλογή: η πιο προσεκτική αναζήτηση, με βαθμολογία ποιότητας |
| `fast` | Ταχύτερη απάντηση για καθαρές εικόνες |
| `frame` | Εικόνες από κάμερα, χωρίς βαθμολογία |

Οι μετρήσεις ακολουθούν τις αρχές του προτύπου ISO 15415 και δεν αντικαθιστούν μια πιστοποίηση. Ο [υπολογισμός της βαθμολογίας](../SCORING.md) εξηγείται στα αγγλικά.

## Μορφές που διαβάζει

| Ομάδα | Μορφές |
|---|---|
| Κωδικοί QR | QR Code, Micro QR, ορθογώνιο Micro QR (rMQR) |
| Άλλοι δισδιάστατοι κωδικοί | Data Matrix, Aztec, PDF417, MaxiCode |
| Λιανικό εμπόριο | EAN-13, EAN-8, UPC-A, UPC-E |
| Άλλα barcode | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

Ένας κωδικός Aztec εκτός κέντρου, ή ένας κωδικός Aztec ή PDF417 με μεγάλη κλίση, μπορεί να μη βρεθεί. Δεν ξέρετε πώς λέγεται ο κωδικός που βλέπετε; Ο οδηγός δείχνει [κάθε μορφή πάνω σε ένα πραγματικό αντικείμενο](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) (στα αγγλικά).

## Συχνά σφάλματα

| Τι βλέπετε | Γιατί | Τι κάνετε |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | Το αρχείο είναι PDF, φωτογραφία HEIC ή ιστοσελίδα αποθηκευμένη ως `.png` | Μετατρέψτε το σε PNG, JPEG, WebP ή GIF |
| `exceeds limit`<br>`QRS-002` ή `QRS-003` | Μία πλευρά της εικόνας ξεπερνά τα 10.000 pixel ή όλη η εικόνα τα 64 εκατομμύρια pixel | Μικρύνετε την εικόνα ή ανεβάστε το όριο για αρχεία που εμπιστεύεστε |
| `buffer length … does not match expected …`<br>`QRS-004` | Η εικόνα της κάμερας δεν είναι σε RGBA | Στείλτε ακριβώς `width * height * 4` byte, με σειρά RGBA |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | Τα ονόματα των μορφών πρέπει να είναι όπως στην αναφορά | Γράψτε `qr_code`. Το μήνυμα σφάλματος αναφέρει όλα τα ονόματα |
| Λείπουν κωδικοί και το `trace.budget_exhausted` είναι `true` | Το χρονικό όριο σταμάτησε την αναζήτηση | Δώστε περισσότερο χρόνο: `--budget-ms 0`, σε JavaScript `budgetMs: 0`, σε Python `budget_ms=0` |

## Συχνές ερωτήσεις

**Βλέπω τον κωδικό, γιατί δεν τον βρίσκει;**<br>Συνήθως ο κωδικός είναι πολύ μικρός, θολός, κομμένος ή τυπωμένος χωρίς λευκό περιθώριο. Βγάλτε ξανά τη φωτογραφία από πιο κοντά και ακριβώς από μπροστά, και δοκιμάστε με `--budget-ms 0`. Οκτώ αιτίες με εικόνες: [γιατί ένα QR code δεν λειτουργεί](https://qrcode-ai-com.github.io/el/qr-code-den-leitourgei/).

**Μπορεί να διαβάσει πολλούς κωδικούς σε μία φωτογραφία;**<br>Ναι. Μία σάρωση ψάχνει όλες τις μορφές και επιστρέφει κάθε κωδικό με τη θέση του. Αν περιμένετε μόνο ορισμένες μορφές, δώστε τα ονόματά τους: `--formats ean13,code128`.

**Και αν ο κωδικός QR είναι φθαρμένος ή καλυμμένος από λογότυπο;**<br>Συχνά διαβάζεται, γιατί η διόρθωση σφαλμάτων συμπληρώνει ό,τι λείπει. Αν έχει καλυφθεί πολύ μεγάλο μέρος, κανένας σαρωτής δεν μπορεί να ανακτήσει το κείμενο.

**Στέλνονται οι εικόνες μου στο διαδίκτυο;**<br>Όχι. Ο σαρωτής εκτελείται μέσα στο πρόγραμμά σας, δεν ανοίγει καμία σύνδεση και δεν στέλνει εικόνες. Δίκτυο χρειάζεται μόνο για την εγκατάσταση.

**Πώς διαβάζω έναν κωδικό QR μέσα σε PDF;**<br>Μετατρέψτε πρώτα κάθε σελίδα σε εικόνα, για παράδειγμα με το `pdftoppm -r 200 -png file.pdf page`, και μετά διαβάστε τις εικόνες.

**Είναι δωρεάν, ακόμη και για εμπορικό προϊόν;**<br>Ναι. Χρειάζεται μόνο να κρατήσετε τα κείμενα των αδειών που συνοδεύουν το πακέτο.

## QR Code AI

Η μηχανή γράφτηκε για το QR Code AI. Για να σαρώσετε κάτι αμέσως, ανοίξτε τον [σαρωτή QR code online](https://qrcode-ai.com/el-GR/%CF%83%CE%B1%CF%81%CF%89%CF%84%CE%AE%CF%82-qr-code) ή τον [σαρωτή barcode online](https://qrcode-ai.com/el-GR/%CF%83%CE%B1%CF%81%CF%89%CF%84%CE%AE%CF%82-barcode). Λειτουργούν και οι δύο με κάμερα, με αρχείο ή με επικολλημένη εικόνα, χωρίς λογαριασμό. Για iPhone και Android υπάρχουν η [εφαρμογή για σάρωση QR code](https://qrcode-ai.com/el-GR/%CF%83%CE%B1%CF%81%CF%89%CF%84%CE%AE%CF%82-qr-code/app) και η [εφαρμογή για σάρωση barcode](https://qrcode-ai.com/el-GR/%CF%83%CE%B1%CF%81%CF%89%CF%84%CE%AE%CF%82-barcode/app). Είναι δωρεάν, χωρίς διαφημίσεις, και λειτουργούν και χωρίς ίντερνετ.

Αυτό το έργο διαβάζει κωδικούς, δεν δημιουργεί. Για τη [δημιουργία QR code](https://qrcode-ai.com/el-GR/%CE%B4%CE%B7%CE%BC%CE%B9%CE%BF%CF%85%CF%81%CE%B3%CE%AF%CE%B1-qr-code) με το δικό σας λογότυπο και χρώματα υπάρχει το QR Code AI, και για EAN-13, UPC-A, Code 128 ή Data Matrix η [γεννήτρια barcode](https://qrcode-ai.com/el-GR/%CE%B4%CE%B7%CE%BC%CE%B9%CE%BF%CF%85%CF%81%CE%B3%CE%AF%CE%B1-barcode). Οδηγοί στα ελληνικά εξηγούν πώς να προσθέσετε την [ανάγνωση κωδικών QR](https://qrcode-ai.com/el-GR/%CF%83%CE%B1%CF%81%CF%89%CF%84%CE%AE%CF%82-qr-code/integrations) και την [ανάγνωση barcode](https://qrcode-ai.com/el-GR/%CF%83%CE%B1%CF%81%CF%89%CF%84%CE%AE%CF%82-barcode/integrations) στα εργαλεία που ήδη χρησιμοποιείτε. Όλα τα υπόλοιπα βρίσκονται στο [qrcode-ai.com](https://qrcode-ai.com/el-GR).

## Τεκμηρίωση, βοήθεια και άδεια χρήσης

Υπάρχει και σύντομος οδηγός στα ελληνικά: [σκανάρισμα QR code ή barcode από φωτογραφία](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/el).

Η αναλυτική τεκμηρίωση είναι στα αγγλικά: ο [οδηγός με τις ασκήσεις](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), η [εντολή `qrscan`](../api/cli.mdx), οι σελίδες για [Node.js](../api/node.mdx), [πρόγραμμα περιήγησης](../api/wasm.mdx), [Python](https://qrcode-barcode-scanner.readthedocs.io/en/latest/) και [Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/), η [αναφορά πεδίο προς πεδίο](../api/report.mdx) και η [σύγκριση με άλλους σαρωτές](../comparison.mdx).

Έχετε έναν κωδικό που δεν διαβάζεται; Ανοίξτε ένα [αίτημα](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) με τη φωτογραφία και την έκδοση που χρησιμοποιείτε. Τα κενά ασφαλείας αναφέρονται σύμφωνα με την [πολιτική ασφαλείας](../../SECURITY.md) (στα αγγλικά).

Ο κώδικας του έργου διατίθεται με [άδεια MIT](../../LICENSE) και τα πακέτα που περιέχουν τη μηχανή με `MIT AND Apache-2.0 AND ISC`. Μπορείτε να τα χρησιμοποιείτε, να τα τροποποιείτε και να τα διανέμετε, ακόμη και σε προϊόν επί πληρωμή, αρκεί να κρατάτε τα κείμενα των αδειών. Ο [οδηγός αδειών](../../LICENSING.md) (στα αγγλικά) εξετάζει κάθε πακέτο.

<sub>Τα ονόματα και τα λογότυπα των γλωσσών και των εργαλείων ανήκουν στους κατόχους τους. Εδώ δείχνουν μόνο το εργαλείο και δεν σημαίνουν συνεργασία. Οι μάρκες, η εκδήλωση και οι τιμές στις εικόνες είναι φανταστικές.</sub>
