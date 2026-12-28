<p align="center">
  <b>Bahasa&nbsp;Melayu</b>&nbsp;· <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>Bahasa lain</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/ms-MY">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-ms-dark.webp?v=c380f178d0ec">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-ms-light.webp?v=307245ab26cb" alt="Satu enjin yang ditulis dalam Rust membaca kod QR pada poster konsert, kod bar EAN-13 pada tin minuman dan kod Aztec pada pas masuk pesawat, untuk Rust, Node.js, pelayar, Python, Go, PHP dan baris perintah" width="100%">
    </picture>
  </a>
</p>

# Imbas kod QR dan kod bar dengan pengimbas sumber terbuka

Imbas kod QR dan kod bar pada komputer anda sendiri atau di dalam program anda, dengan pengimbas sumber terbuka ini. Berikan gambar, tangkapan skrin atau imej daripada kamera, dan anda mendapat teks, format serta kedudukan setiap kod QR dan setiap kod bar. Ia tersedia sebagai perintah `qrscan` dan sebagai pustaka untuk JavaScript, Python, Rust, .NET, Go, PHP, Swift, Kotlin dan Flutter. Kod dibaca pada peranti anda sendiri dan tiada imej dihantar ke mana-mana.

[![Versi](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=Versi&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![Lesen MIT](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=Lesen)](../../LICENSING.md)

[Mula pantas](#mula-pantas) · [Contoh](#contoh-pada-gambar) · [Pemasangan](#pemasangan) · [Kamera](#imbas-dengan-kamera) · [Format](#format-yang-disokong) · [Ralat](#ralat-biasa) · [Soalan](#soalan-lazim)

## Kegunaannya

- **Bungkusan dan stok.** Satu gambar label memberikan nombor bungkusan dan kod barang. Tidak perlu menaip semula.
- **Barang di rak.** Nombor EAN-13 sesuatu produk, atau GS1 Data Matrix pada kotak yang memuatkan GTIN, nombor kelompok dan tarikh luput.
- **Tiket dan pas masuk pesawat.** Teks dalam kod QR, Aztec dan PDF417. Sama ada tiket itu sah atau tidak, sistem anda yang menentukannya kemudian.
- **Poster, menu dan pembungkusan.** Semak sebelum mencetak bahawa kod QR yang berlogo dan berwarna masih boleh dibaca.
- **Tangkapan skrin.** Dapatkan pautan daripada kod QR pada skrin tanpa mengeluarkan telefon.

## Mula pantas

<p align="center">
  <a href="../assets/scenes/ms/parcel.jpg"><img src="../assets/scenes/ms/parcel.jpg" alt="Bungkusan warna firus di antara rambutan dan manggis. Pada labelnya ada kod QR ungu tua di atas latar ungu muda dan satu kod bar panjang di bawahnya" width="100%"></a>
</p>

Label pada bungkusan buah-buahan ini mempunyai satu kod QR dan satu kod bar. Pasang `qrscan` dengan Homebrew pada macOS atau Linux ([Windows dan sistem lain](#baris-perintah)), kemudian baca gambarnya:

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/ms/parcel.jpg
qrscan parcel.jpg --plain
```

Satu imbasan memberikan kedua-dua kod: pautan daripada kod QR dan kod barang daripada kod bar.

```text
qr_code	https://qrcode-ai.com/ms-MY
code128	STOCK-4827
```

Di sini `--plain` menulis satu baris bagi setiap kod, dengan format dan teksnya. Tanpanya, `qrscan parcel.jpg` menulis laporan penuh dalam JSON, termasuk kedudukan setiap kod dalam gambar, manakala `qrscan parcel.jpg --pretty` memaparkan ringkasan yang mudah dibaca.

Mahu mencuba tanpa memasang apa-apa? [Halaman demo](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/ms/) ini membaca imej anda terus dalam pelayar dengan enjin yang sama.

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/ms/video/rust-baca-kod-qr-kod-bar-imej/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="Lihat pengimbas ini berfungsi" width="640"></a>
</p>

**[Lihat pengimbas ini berfungsi](https://qrcode-ai-com.github.io/ms/video/rust-baca-kod-qr-kod-bar-imej/)**<br>
Video ini masuk perlahan-lahan ke dalam satu imbasan: petak, penjuru, huruf, dan apa yang berlaku apabila jus ceri menitis pada kod. Dengan sari kata.<!-- /qrcode-ai-readme-film:v1 -->

## Contoh pada gambar

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/ms/market.jpg"><img src="../assets/scenes/ms/market.jpg" alt="Meja pasar dilihat dari atas: limau nipis, pisang, daun ketumbar, tiga label dan satu resit, dengan lima kod bercetak kesemuanya" width="100%"></a>
      <p><b>Beberapa kod serentak</b><br>Tiga label dan satu resit, lima kod, lima format:</p>
      <p>Kod QR: <code>https://qrcode-ai.com/ms-MY</code><br>EAN-13: <code>2400612002405</code><br>Data Matrix: <code>KOTAK-07</code><br>Code 128: <code>48120612</code><br>Aztec: <code>MYR 32.00</code>, iaitu 32 ringgit</p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="Poster pudar pada dinding ungu: kod QR hanya tinggal warna ungu muda di atas latar krim" width="100%"></a>
      <p><b>Kod yang pudar</b><br>Poster ini berbulan-bulan terkena cahaya matahari. Dakwatnya sudah pudar, kod QR itu masih boleh dibaca, tetapi markahnya turun kepada 55 daripada 100. <a href="../assets/samples/poster-clear.jpg">Semasa baharu</a>, poster ini mendapat 92.</p>
      <p>Kod QR: <code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="Tin soda oren merah dengan lukisan musang dan kod bar yang dicetak jelas di sisinya" width="100%"></a>
      <p><b>Kod bar yang jelas</b><br>Tin minuman, sama seperti di kaunter bayaran. Pengimbas membaca kesemua tiga belas digit:</p>
      <p>EAN-13: <code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="Secawan kopi dan croissant di atas meja kafe yang disinari matahari, tanpa sebarang kod dalam gambar" width="100%"></a>
      <p><b>Tiada kod</b><br>Secawan kopi, croissant dan tiada apa-apa untuk diimbas. Senarai <code>detections</code> kosong dan <code>qrscan</code> tamat dengan kod keluar <code>1</code>. Itu satu jawapan, bukan kerosakan.</p>
    </td>
  </tr>
</table>

Untuk membaca sendiri gambar pasar itu, buang had masa dengan `--budget-ms 0`:

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/ms/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

Lapan [gambar ujian](../assets/scenes/README.md) dan teks tepat bagi setiap kod ada dalam repositori (dalam bahasa Inggeris).

## Pemasangan

Semua pakej menggunakan enjin yang sama dan bentuk laporannya sama di mana-mana. Versi yang diterbitkan ialah 0.16.0. Halaman pakej dan kedai sambungan kebanyakannya dalam bahasa Inggeris.

### Baris perintah

Pada macOS dan Linux, perintah ini dipasang daripada [repositori Homebrew](https://github.com/qrcode-ai-com/homebrew-tap) dengan `brew install qrcode-ai-com/tap/qrscan`. Pada Windows, gunakan [repositori Scoop](https://github.com/qrcode-ai-com/scoop-bucket):

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

Ada juga pakej untuk Debian, Ubuntu, Fedora, Arch Linux, Nix dan Termux. Perintah untuk setiap sistem ada pada [halaman pemasangan](https://qrcode-ai-com.github.io/ms/pasang-barcode-scanner/).

### JavaScript

Satu pakej dibuat [untuk Node.js](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) dan satu lagi [untuk pelayar](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm), berasaskan WebAssembly:

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

Begini cara membaca gambar bungkusan dengan Node.js:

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

Dalam halaman web, `file` ialah fail yang dipilih oleh pelawat. Fail itu tidak keluar daripada pelayarnya:

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

[Pakej PyPI](https://pypi.org/project/qrcode-barcode-scanner/) dipasang dengan `pip`:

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

Enjin itu sendiri ialah [pustaka di crates.io](https://crates.io/crates/qrcode-barcode-scanner):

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

### Kontena Docker

[Imej awam](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) ini membaca gambar daripada folder semasa tanpa rangkaian, pada Linux AMD64 dan ARM64:

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### Aplikasi mudah alih dan bahasa lain

| Platform | Pemasangan |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android, dalam Kotlin<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS dan macOS, dalam Swift<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C# dan .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

Pakej Go dan PHP menjalankan perintah `qrscan`, jadi pasang perintah itu dahulu. Untuk Android, tambahkan repositori `https://jitpack.io` dalam Gradle. Sistem yang telah digunakan untuk mencuba pakej Flutter, Android dan iOS disenaraikan dalam [panduan memilih pakej](../guides/choosing-a-surface.mdx) (dalam bahasa Inggeris).

Lebih suka bermula dengan bahasa pengaturcaraan anda? Halaman bahasa Melayu tentang [SDK kod QR](https://qrcode-ai.com/ms-MY/pengimbas-kod-qr/sdk) dan [SDK kod bar](https://qrcode-ai.com/ms-MY/pengimbas-kod-bar/sdk) memperkenalkan setiap pakej satu demi satu, dengan contoh kod pertama.

### Editor, pelayar dan automasi

| Di mana | Apa yang boleh dibuat |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner), dan [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) untuk editor yang serupa | Klik kanan imej dalam projek untuk melihat teks setiap kod<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/en-US/firefox/addon/qr-code-barcode-scanner/) (dalam bahasa Inggeris)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | Baca kod QR atau kod bar daripada halaman web, tangkapan skrin atau fail |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | Masukkan teks kod daripada imej dalam peti nota anda ke dalam nota |
| [WordPress](https://ms.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | Letakkan pengimbas pada halaman laman anda dengan blok atau kod ringkas |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | Tambahkan modul pengimbas pada halaman laman web |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | Hentikan keluaran apabila kod yang dijangka tiada pada imej dalam repositori |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | Baca imej dalam aliran kerja pada pelayan anda sendiri. Dipasang daripada menu community nodes:<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | Baca imej yang melalui sesuatu aliran<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | Klik kanan imej di sebelah buku nota anda<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [Ejen pengekodan](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | Ejen AI membaca kod pada imej projek melalui pelayan MCP<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

[Senarai penuh](../../distribution/README.md) (dalam bahasa Inggeris) menunjukkan status setiap pakej dan setiap sambungan.

## Imbas dengan kamera

Dalam halaman web, pakej WebAssembly membuka kamera, memilih kamera belakang pada telefon dan membaca bingkai demi bingkai:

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

Fungsi `showCodes` dan `showMessage` anda tulis sendiri. Pelayar hanya membuka kamera pada halaman HTTPS atau `localhost`, dan hanya selepas pelawat memberikan kebenaran. Pautan yang dibaca tidak sekali-kali terbuka dengan sendirinya. [Panduan pelayar](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (dalam bahasa Inggeris) turut menunjukkan cara melukis bingkai di sekeliling setiap kod dalam imej.

## Semak kualiti kod QR

Kod QR yang boleh dibaca pada skrin mungkin tidak dapat dibaca lagi apabila dicetak kecil. Profil `full` menguji kod itu dari segi saiz, kekaburan, kontras, perspektif, putaran, pencahayaan, jidar putih dan baki pembetulan ralat. Anda mendapat markah daripada 0 hingga 100 serta beberapa nasihat. Dalam skrip, baris ini hanya berjaya jika poster mendapat sekurang-kurangnya 70:

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| Profil | Bila memilihnya |
|---|---|
| `full` | Lalai: carian paling teliti, dengan markah kualiti |
| `fast` | Jawapan lebih pantas untuk imej yang jelas |
| `frame` | Imej daripada kamera, tanpa markah |

Ukuran ini mengikut prinsip piawaian ISO 15415 dan tidak menggantikan pensijilan. [Cara markah dikira](../SCORING.md) diterangkan dalam bahasa Inggeris.

## Format yang disokong

| Kumpulan | Format |
|---|---|
| Kod QR | QR Code, Micro QR, Micro QR segi empat tepat (rMQR) |
| Kod 2D lain | Data Matrix, Aztec, PDF417, MaxiCode |
| Runcit | EAN-13, EAN-8, UPC-A, UPC-E |
| Kod bar lain | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

Kod Aztec yang tersasar dari tengah gambar, atau kod Aztec atau PDF417 yang terlalu condong, kadangkala terlepas. Tidak tahu nama kod di hadapan anda? Panduan menunjukkan [setiap format pada objek sebenar](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) (dalam bahasa Inggeris).

## Ralat biasa

| Apa yang anda lihat | Sebabnya | Apa yang perlu dibuat |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | Fail itu PDF, gambar HEIC, atau halaman web yang disimpan sebagai `.png` | Tukarkannya kepada PNG, JPEG, WebP atau GIF |
| `exceeds limit`<br>`QRS-002` atau `QRS-003` | Satu sisi imej melebihi 10,000 piksel, atau keseluruhan imej melebihi 64 juta piksel | Kecilkan imej, atau naikkan had untuk fail yang anda percayai |
| `buffer length … does not match expected …`<br>`QRS-004` | Imej kamera bukan dalam format RGBA | Hantar tepat `width * height * 4` bait mengikut susunan RGBA |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | Nama format mesti sama seperti dalam laporan | Tulis `qr_code`. Mesej ralat menyenaraikan semua nama |
| Sesetengah kod tidak ditemui, dan `trace.budget_exhausted` bernilai `true` | Had masa menghentikan carian | Berikan lebih masa: `--budget-ms 0`, dalam JavaScript `budgetMs: 0`, dalam Python `budget_ms=0` |

## Soalan lazim

**Saya nampak kod itu, mengapa pengimbas tidak menemuinya?**<br>Biasanya kod itu terlalu kecil, kabur, terpotong atau dicetak tanpa jidar putih. Ambil semula gambar dengan lebih dekat dan tepat dari hadapan, kemudian cuba dengan `--budget-ms 0`. Lapan punca dengan gambar: [mengapa kod QR tidak boleh diimbas](https://qrcode-ai-com.github.io/ms/kod-qr-tidak-boleh-diimbas/).

**Bolehkah ia membaca beberapa kod dalam satu gambar?**<br>Boleh. Satu imbasan mencari semua format dan memulangkan setiap kod bersama kedudukannya. Jika anda hanya menjangkakan format tertentu, namakannya: `--formats ean13,code128`.

**Bagaimana dengan kod QR yang rosak atau ditutup logo?**<br>Kerap kali masih boleh dibaca, kerana pembetulan ralat mengisi bahagian yang hilang. Jika terlalu banyak yang tertutup, tiada pengimbas yang dapat memulihkan teksnya.

**Adakah imej saya dihantar ke internet?**<br>Tidak. Pengimbas berjalan di dalam program anda, tidak membuka sebarang sambungan dan tidak menghantar imej. Rangkaian hanya diperlukan semasa pemasangan.

**Bagaimana membaca kod QR di dalam PDF?**<br>Tukar dahulu setiap halaman kepada imej, misalnya dengan `pdftoppm -r 200 -png file.pdf page`, kemudian baca imej tersebut.

**Adakah ia percuma, termasuk untuk produk komersial?**<br>Ya. Anda hanya perlu mengekalkan teks lesen yang disertakan dengan pakej.

## QR Code AI

Enjin ini ditulis untuk QR Code AI. Untuk mengimbas sesuatu sekarang, buka [pengimbas kod QR dalam talian](https://qrcode-ai.com/ms-MY/pengimbas-kod-qr) atau [pengimbas kod bar dalam talian](https://qrcode-ai.com/ms-MY/pengimbas-kod-bar). Kedua-duanya berfungsi dengan kamera, fail atau imej yang ditampal, tanpa akaun. Untuk iPhone dan Android ada [aplikasi mengimbas kod QR](https://qrcode-ai.com/ms-MY/pengimbas-kod-qr/app) dan [aplikasi mengimbas kod bar](https://qrcode-ai.com/ms-MY/pengimbas-kod-bar/app). Kedua-duanya percuma, tanpa iklan, dan berfungsi juga tanpa internet.

Projek ini membaca kod, bukan membuatnya. Untuk itu, anda boleh [membuat kod QR](https://qrcode-ai.com/ms-MY/qr-code-generator) dengan logo dan warna anda sendiri, atau menggunakan [penjana kod bar](https://qrcode-ai.com/ms-MY/penjana-kod-bar) untuk EAN-13, UPC-A, Code 128 atau Data Matrix. Panduan bahasa Melayu menunjukkan cara menambahkan [pembacaan kod QR](https://qrcode-ai.com/ms-MY/pengimbas-kod-qr/integrations) dan [pembacaan kod bar](https://qrcode-ai.com/ms-MY/pengimbas-kod-bar/integrations) pada alat yang sudah anda gunakan. Yang lain semuanya ada di [qrcode-ai.com](https://qrcode-ai.com/ms-MY).

## Dokumentasi, bantuan dan lesen

Terdapat juga panduan ringkas dalam bahasa Melayu: [imbas kod QR atau kod bar daripada gambar](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/ms).

Dokumentasi terperinci adalah dalam bahasa Inggeris: [panduan dengan latihan](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), [perintah `qrscan`](../api/cli.mdx), halaman tentang [Node.js](../api/node.mdx), [pelayar](../api/wasm.mdx), [Python](https://qrcode-barcode-scanner.readthedocs.io/en/latest/) dan [Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/), [laporan medan demi medan](../api/report.mdx) dan [perbandingan dengan pengimbas lain](../comparison.mdx).

Ada kod yang tidak dapat dibaca? Buka satu [isu](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) dengan gambar dan versi yang anda gunakan. Kelemahan keselamatan dilaporkan mengikut [dasar keselamatan](../../SECURITY.md) (dalam bahasa Inggeris).

Kod projek ini di bawah [lesen MIT](../../LICENSE), dan pakej yang mengandungi enjin di bawah `MIT AND Apache-2.0 AND ISC`. Anda boleh menggunakan, mengubah dan mengedarkannya, termasuk dalam produk berbayar, selagi anda mengekalkan teks lesen. [Panduan lesen](../../LICENSING.md) (dalam bahasa Inggeris) menerangkan setiap pakej.

<sub>Nama dan logo bahasa serta alat adalah milik pemiliknya. Di sini ia hanya menunjukkan alat yang dimaksudkan dan tidak bermaksud ada kerjasama. Jenama, acara dan harga dalam gambar adalah rekaan.</sub>
