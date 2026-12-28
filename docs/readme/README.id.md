<p align="center">
  <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <b>Bahasa&nbsp;Indonesia</b>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>Bahasa lainnya</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/id-ID">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-id-dark.webp?v=61cc704d41c3">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-id-light.webp?v=b578a28b8ea9" alt="Satu mesin yang ditulis dalam Rust membaca kode QR di poster konser, barcode EAN-13 di kaleng minuman, dan kode Aztec di boarding pass, untuk Rust, Node.js, browser, Python, Go, PHP, dan baris perintah" width="100%">
    </picture>
  </a>
</p>

# Scan barcode dan QR code, sumber terbuka

Scan barcode dan QR code langsung di komputer atau di dalam program Anda sendiri dengan pemindai sumber terbuka ini. Berikan foto, tangkapan layar, atau gambar dari kamera: Anda mendapat teks, format, dan posisi setiap kode QR dan setiap barcode. Pemindai ini tersedia sebagai perintah `qrscan` dan sebagai pustaka untuk JavaScript, Python, Rust, .NET, Go, PHP, Swift, Kotlin, dan Flutter. Kode dibaca di perangkat Anda, dan tidak ada gambar yang dikirim ke mana pun.

[![Versi](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=Versi&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![Lisensi MIT](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=Lisensi)](../../LICENSING.md)

[Mulai cepat](#mulai-cepat) · [Contoh gambar](#contoh-pada-gambar) · [Instalasi](#instalasi) · [Kamera](#scan-dengan-kamera) · [Format](#format-yang-didukung) · [Kesalahan](#kesalahan-umum) · [Pertanyaan](#pertanyaan-umum)

## Kegunaannya

- **Paket dan stok.** Foto label memberi nomor resi dan kode barang, tanpa perlu mengetik ulang.
- **Barang di rak.** Nomor EAN-13 sebuah produk, atau GS1 Data Matrix di kemasan beserta GTIN, nomor batch, dan tanggal kedaluwarsanya.
- **Tiket dan boarding pass.** Teks di dalam kode QR, Aztec, dan PDF417. Sistem Anda sendiri yang kemudian menentukan apakah tiketnya berlaku.
- **Poster, menu, dan kemasan.** Sebelum mencetak, pastikan kode QR tetap terbaca dengan logo dan warnanya.
- **Tangkapan layar.** Ambil tautan dari kode QR yang tampil di layar tanpa mengeluarkan ponsel.

## Mulai cepat

<p align="center">
  <a href="../assets/scenes/id/parcel.jpg"><img src="../assets/scenes/id/parcel.jpg" alt="Paket warna toska di antara rambutan dan manggis. Labelnya memuat kode QR merah tua di atas latar merah muda dan, di bawahnya, sebuah barcode panjang" width="100%"></a>
</p>

Label pada paket rambutan dan manggis ini memuat satu kode QR dan satu barcode. Pasang `qrscan` dengan Homebrew di macOS atau Linux ([Windows dan sistem lain](#baris-perintah)), lalu baca gambarnya:

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/id/parcel.jpg
qrscan parcel.jpg --plain
```

Sekali scan, kedua kode langsung terbaca: tautan dari kode QR dan kode barang dari barcode.

```text
qr_code	https://qrcode-ai.com/id-ID
code128	STOCK-4827
```

Di sini `--plain` menulis satu baris untuk setiap kode, berisi format dan teksnya. Tanpa `--plain`, `qrscan parcel.jpg` menulis seluruh laporan dalam format JSON, lengkap dengan posisi setiap kode di gambar. Untuk ringkasan yang mudah dibaca, pakai `qrscan parcel.jpg --pretty`.

Ingin mencoba tanpa memasang apa pun? [Halaman demo](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/id/) ini membaca gambar Anda di browser dengan mesin yang sama.

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/id/video/rust-baca-qr-code-barcode-gambar/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="Lihat cara kerja scanner" width="640"></a>
</p>

**[Lihat cara kerja scanner](https://qrcode-ai-com.github.io/id/video/rust-baca-qr-code-barcode-gambar/)**<br>
Video ini masuk pelan-pelan ke dalam satu pemindaian: kotak, sudut, huruf, dan apa yang terjadi saat jus ceri menetes ke kodenya. Ada subtitle.<!-- /qrcode-ai-readme-film:v1 -->

## Contoh pada gambar

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/id/market.jpg"><img src="../assets/scenes/id/market.jpg" alt="Meja pasar dilihat dari atas: jeruk nipis, pisang kecil, serai, tiga label, dan selembar struk, dengan lima kode tercetak" width="100%"></a>
      <p><b>Beberapa kode sekaligus</b><br>Tiga label dan satu struk belanja, lima kode, lima format:</p>
      <p>Kode QR: <code>https://qrcode-ai.com/id-ID</code><br>EAN-13: <code>2400612002405</code><br>Data Matrix: <code>PETI-07</code><br>Code 128: <code>48120612</code><br>Aztec: <code>LUNAS 53.000</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="Poster pudar di dinding ungu: kode QR-nya tinggal berwarna ungu muda di atas krem" width="100%"></a>
      <p><b>Kode yang pudar</b><br>Poster ini berbulan-bulan terkena sinar matahari. Tintanya memudar. Kode QR-nya masih terbaca, tetapi nilainya turun menjadi 55 dari 100. Sewaktu <a href="../assets/samples/poster-clear.jpg">masih baru</a>, nilainya 92.</p>
      <p>Kode QR: <code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="Kaleng soda jeruk merah bergambar rubah, dengan barcode yang tercetak tajam di sisinya" width="100%"></a>
      <p><b>Barcode yang jelas</b><br>Sekaleng soda jeruk merah, seperti di kasir. Pemindai membaca ketiga belas angkanya:</p>
      <p>EAN-13: <code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="Secangkir kopi dan croissant di meja kafe yang disinari matahari, tanpa kode apa pun" width="100%"></a>
      <p><b>Tidak ada kode</b><br>Hanya ada kopi dan croissant. Daftar <code>detections</code> kosong dan <code>qrscan</code> selesai dengan kode keluar <code>1</code>. Itu jawaban yang sah, bukan kerusakan.</p>
    </td>
  </tr>
</table>

Untuk membaca sendiri gambar pasar itu, hapus batas waktu dengan `--budget-ms 0`:

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/id/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

Kedelapan [gambar contoh](../assets/scenes/README.md) dan teks persis dari setiap kodenya tersedia di repositori (dalam bahasa Inggris).

## Instalasi

Setiap paket memakai mesin yang sama, dan bentuk laporannya sama di mana pun. Versi yang tersedia saat ini adalah 0.16.0. Halaman paket di registri dan toko ekstensi sebagian besar berbahasa Inggris.

### Baris perintah

Di macOS dan Linux, [repositori Homebrew](https://github.com/qrcode-ai-com/homebrew-tap) memasang perintah ini dengan `brew install qrcode-ai-com/tap/qrscan`. Di Windows, gunakan [repositori Scoop](https://github.com/qrcode-ai-com/scoop-bucket):

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

Paket untuk Debian, Ubuntu, Fedora, Arch Linux, Nix, dan Termux juga ada. [Halaman instalasi](https://qrcode-ai-com.github.io/id/instal-scan-barcode-qr/) memuat perintah untuk masing-masing.

### JavaScript

Ada satu paket [untuk Node.js](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) dan satu lagi [untuk browser](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm), yang berjalan dengan WebAssembly:

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

Membaca gambar paket tadi dengan Node.js:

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

Di halaman web, `file` adalah berkas yang dipilih pengunjung. Berkas itu tidak keluar dari browsernya:

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

Pasang [paket dari PyPI](https://pypi.org/project/qrcode-barcode-scanner/) dengan `pip`:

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

Mesin pemindainya sendiri adalah [pustaka di crates.io](https://crates.io/crates/qrcode-barcode-scanner):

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

### Kontainer Docker

[Image publik](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) ini membaca foto di folder tempat Anda berada, tanpa jaringan, di Linux AMD64 dan ARM64:

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### Aplikasi seluler dan bahasa lain

| Untuk | Instalasi |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android dengan Kotlin<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS dan macOS dengan Swift<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C# dan .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

Paket Go dan PHP menjalankan perintah `qrscan`, jadi pasang perintah itu lebih dulu. Untuk Android, tambahkan repositori `https://jitpack.io` di Gradle. Untuk Flutter, Android, dan iOS, [panduan memilih paket](../guides/choosing-a-surface.mdx) (dalam bahasa Inggris) menyebutkan di sistem mana setiap paket sudah diuji.

Kalau ingin mulai dari bahasa pemrograman Anda, buka halaman berbahasa Indonesia tentang [SDK pemindai QR code](https://qrcode-ai.com/id-ID/scan-qr-code/sdk) dan [SDK pemindai barcode](https://qrcode-ai.com/id-ID/scan-barcode/sdk): keduanya menjelaskan setiap paket dan memberi contoh kode pertama.

### Editor, browser, dan otomatisasi

| Di mana | Yang bisa Anda lakukan |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner), dan [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) untuk editor sejenis | Klik kanan gambar di proyek Anda: teks setiap kode langsung tampil<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/id/firefox/addon/qr-code-barcode-scanner/) (dalam bahasa Inggris)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | Membaca kode QR atau barcode di halaman web, tangkapan layar, atau berkas |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | Menyisipkan teks kode dari gambar di vault ke dalam catatan |
| [WordPress](https://id.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | Menambahkan pemindai ke halaman situs dengan blok atau shortcode |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | Menambahkan modul pemindai ke halaman situs |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | Menghentikan rilis jika kode yang seharusnya ada tidak ditemukan pada gambar di repositori |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | Membaca gambar dalam workflow di server Anda sendiri. Pasang lewat menu community nodes:<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | Membaca gambar yang melewati sebuah flow<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | Klik kanan gambar yang ada di samping notebook Anda<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [Agen pemrograman](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | Meminta agen AI membaca kode pada gambar proyek lewat server MCP<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

[Daftar lengkap](../../distribution/README.md) (dalam bahasa Inggris) menunjukkan status setiap paket dan ekstensi.

## Scan dengan kamera

Di halaman web, paket WebAssembly membuka kamera, memilih kamera belakang ponsel, lalu membaca gambarnya satu demi satu:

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

`showCodes` dan `showMessage` adalah fungsi yang Anda tulis sendiri. Browser hanya membuka kamera di halaman HTTPS atau di `localhost`, setelah pengunjung mengizinkannya, dan tautan yang terbaca tidak pernah terbuka sendiri. [Panduan untuk browser](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (dalam bahasa Inggris) juga menunjukkan cara membingkai setiap kode di gambar.

## Memeriksa kualitas kode QR

Kode QR bisa terbaca di layar, tetapi gagal dibaca setelah dicetak kecil. Profil `full` mengujinya dari segi ukuran, keburaman, kontras, perspektif, rotasi, cahaya, margin kosong, dan cadangan koreksi kesalahan. Hasilnya adalah nilai dari 0 sampai 100 beserta saran. Di dalam skrip, baris ini hanya berhasil jika posternya mendapat nilai minimal 70:

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| Profil | Kapan dipakai |
|---|---|
| `full` | Bawaan: pencarian paling teliti, lengkap dengan nilai kualitas |
| `fast` | Jawaban lebih cepat untuk gambar yang tajam |
| `frame` | Gambar dari kamera, tanpa nilai |

Pengujian ini mengacu pada ISO 15415 dan tidak menggantikan sertifikasi. [Cara menghitung nilainya](../SCORING.md) dijelaskan dalam bahasa Inggris.

## Format yang didukung

| Kelompok | Format |
|---|---|
| Kode QR | QR Code, Micro QR, Micro QR persegi panjang (rMQR) |
| Kode 2D dan bertumpuk | Data Matrix, Aztec, PDF417, MaxiCode |
| Ritel | EAN-13, EAN-8, UPC-A, UPC-E |
| Barcode lain | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

Kode Aztec yang tidak berada di tengah gambar, atau Aztec dan PDF417 yang sangat miring, bisa saja tidak terbaca. Tidak yakin dengan nama sebuah kode? Lihat [setiap format pada benda nyata](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) di panduan (dalam bahasa Inggris).

## Kesalahan umum

| Yang Anda lihat | Penyebabnya | Solusinya |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | Berkasnya PDF, foto HEIC, atau halaman web yang disimpan sebagai `.png` | Ubah ke PNG, JPEG, WebP, atau GIF |
| `exceeds limit`<br>`QRS-002` atau `QRS-003` | Satu sisi gambar melebihi 10.000 piksel, atau seluruh gambar melebihi 64 juta piksel | Perkecil gambarnya, atau naikkan batasnya untuk berkas yang Anda percaya |
| `buffer length … does not match expected …`<br>`QRS-004` | Gambar dari kamera tidak dalam format RGBA | Kirim tepat `width * height * 4` byte dengan urutan RGBA |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | Nama format harus sama dengan nama di laporan | Tulis `qr_code`. Pesan kesalahannya menyebutkan semua nama |
| Ada kode yang tidak muncul dan `trace.budget_exhausted` bernilai `true` | Batas waktu menghentikan pencarian | Beri waktu lebih lama: `--budget-ms 0`, `budgetMs: 0` di JavaScript, `budget_ms=0` di Python |

## Pertanyaan umum

**Mengapa tidak ada kode yang ditemukan, padahal saya melihatnya?**<br>Biasanya karena kodenya terlalu kecil, buram, terpotong, atau dicetak tanpa margin putih. Foto ulang dari jarak lebih dekat dan tegak lurus, lalu jalankan lagi dengan `--budget-ms 0`. Delapan penyebab dengan gambar: [kenapa barcode dan QR code tidak bisa di-scan](https://qrcode-ai-com.github.io/id/barcode-tidak-bisa-di-scan/).

**Bisakah membaca beberapa kode dalam satu foto?**<br>Bisa. Satu kali scan mencari semua format dan memberikan setiap kode beserta posisinya. Jika Anda hanya memerlukan format tertentu, sebutkan namanya: `--formats ean13,code128`.

**Bagaimana dengan kode QR yang rusak atau tertutup logo?**<br>Sering kali masih bisa, karena koreksi kesalahan memulihkan bagian yang hilang. Jika terlalu banyak yang tertutup, pembaca mana pun tidak dapat memulihkan teksnya.

**Apakah gambar saya dikirim ke internet?**<br>Tidak. Pemindai berjalan di dalam program Anda, tidak membuka koneksi, dan tidak mengirim gambar. Hanya instalasinya yang memerlukan jaringan.

**Bagaimana cara membaca kode QR di dalam PDF?**<br>Ubah dulu setiap halaman menjadi gambar, misalnya dengan `pdftoppm -r 200 -png file.pdf page`, lalu baca gambarnya.

**Apakah gratis, termasuk untuk produk komersial?**<br>Ya. Cukup sertakan teks lisensi yang ada di dalam paket.

## QR Code AI

Mesin ini dibuat untuk QR Code AI. Kalau ingin langsung memindai, buka halaman [scan QR code online](https://qrcode-ai.com/id-ID/scan-qr-code) atau [scan barcode online](https://qrcode-ai.com/id-ID/scan-barcode): keduanya menerima kamera, berkas, atau gambar yang ditempel, tanpa akun. Untuk iPhone dan Android ada [aplikasi scan QR code](https://qrcode-ai.com/id-ID/scan-qr-code/app) dan [aplikasi scan barcode](https://qrcode-ai.com/id-ID/scan-barcode/app) yang gratis, tanpa iklan, dan tetap berfungsi tanpa internet.

Proyek ini hanya membaca kode, tidak membuatnya. Untuk itu, Anda bisa [membuat QR code](https://qrcode-ai.com/id-ID/buat-qr-code) dengan logo dan warna sendiri, atau memakai [generator barcode](https://qrcode-ai.com/id-ID/generator-barcode-batang) untuk EAN-13, UPC-A, Code 128, atau Data Matrix. Panduan berbahasa Indonesia menjelaskan cara menambahkan [pemindaian kode QR](https://qrcode-ai.com/id-ID/scan-qr-code/integrations) dan [pemindaian barcode](https://qrcode-ai.com/id-ID/scan-barcode/integrations) ke perangkat lunak yang Anda pakai. Informasi lainnya ada di [qrcode-ai.com](https://qrcode-ai.com/id-ID).

## Dokumentasi, bantuan, dan lisensi

Ada panduan singkat dalam bahasa Indonesia: [scan QR code atau barcode dari foto](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/id).

Dokumentasi lengkapnya berbahasa Inggris: [panduan dan tutorial](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), [perintah `qrscan`](../api/cli.mdx), halaman [Node.js](../api/node.mdx), [browser](../api/wasm.mdx), [Python](https://qrcode-barcode-scanner.readthedocs.io/en/latest/), dan [Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/), [penjelasan setiap bagian laporan](../api/report.mdx), serta [perbandingan dengan pembaca lain](../comparison.mdx).

Ada kode yang tidak mau terbaca? Buka [issue](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) dengan fotonya dan versi yang Anda pakai. Laporkan celah keamanan sesuai [kebijakan keamanan](../../SECURITY.md) (dalam bahasa Inggris).

Kode sumber proyek ini memakai [lisensi MIT](../../LICENSE), sedangkan paket yang memuat mesinnya memakai `MIT AND Apache-2.0 AND ISC`. Anda boleh memakai, mengubah, dan menyebarkannya lagi, termasuk dalam produk berbayar, selama teks lisensinya disertakan. [Panduan lisensi](../../LICENSING.md) (dalam bahasa Inggris) menjelaskan setiap paket.

<sub>Nama dan logo bahasa pemrograman serta alat adalah milik pemiliknya masing-masing. Semuanya hanya menunjuk alat yang dimaksud dan tidak berarti ada kemitraan. Merek, acara, dan harga di gambar adalah rekaan.</sub>
