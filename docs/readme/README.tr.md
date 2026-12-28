<p align="center">
  <b>Türkçe</b>&nbsp;· <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>Diğer diller</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/tr-TR">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-tr-dark.webp?v=23c238d00a1a">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-tr-light.webp?v=2a1b8eaa8b61" alt="Rust ile yazılmış tek bir motor, bir konser afişindeki QR kodu, bir içecek kutusundaki EAN-13 barkodunu ve bir biniş kartındaki Aztec kodunu okuyor. Rust, Node.js, tarayıcı, Python, Go, PHP ve komut satırı için" width="100%">
    </picture>
  </a>
</p>

# Açık kaynaklı barkod okuyucu ve QR kod okuyucu

Bu, bilgisayarınıza kurabileceğiniz veya kendi programınıza ekleyebileceğiniz açık kaynaklı bir barkod okuyucu ve QR kod okuyucudur. Bir fotoğraf, ekran görüntüsü veya kamera görüntüsü verin; içindeki her QR kodun ve her barkodun metnini, biçimini ve konumunu alın. `qrscan` adlı bir komut olarak ve JavaScript, Python, Rust, .NET, Go, PHP, Swift, Kotlin ve Flutter için kütüphane olarak kullanılır. Okuma kendi cihazınızda yapılır, hiçbir görsel başka bir yere gönderilmez.

[![Sürüm](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=S%C3%BCr%C3%BCm&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![MIT lisansı](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=Lisans)](../../LICENSING.md)

[Hızlı başlangıç](#hızlı-başlangıç) · [Örnekler](#görsellerle-örnekler) · [Kurulum](#kurulum) · [Kamera](#kamerayla-okuma) · [Biçimler](#okunan-biçimler) · [Hatalar](#sık-karşılaşılan-hatalar) · [Sorular](#sık-sorulan-sorular)

## Ne işe yarar

- **Kargo ve stok.** Etiketin fotoğrafı size kargo numarasını ve ürün kodunu verir, hiçbir şeyi yeniden yazmazsınız.
- **Raftaki ürünler.** Bir ürünün EAN-13 numarasını ya da bir ilaç kutusundaki GS1 Data Matrix kodunu (karekodu) GTIN, parti numarası ve son kullanma tarihiyle okursunuz.
- **Biletler ve biniş kartları.** QR kod, Aztec ve PDF417 kodlarının metnini alırsınız. Biletin geçerli olup olmadığına sizin yazılımınız karar verir.
- **Afişler, menüler ve ambalajlar.** Baskıdan önce QR kodun logosu ve renkleriyle hâlâ okunduğunu kontrol edersiniz.
- **Ekran görüntüleri.** Ekrandaki bir QR kodun bağlantısını, telefonunuzu çıkarmadan alırsınız.

## Hızlı başlangıç

<p align="center">
  <a href="../assets/scenes/tr/parcel.jpg"><img src="../assets/scenes/tr/parcel.jpg" alt="Mandalinalar ve bademler arasında turuncu bir koli. Etiketinde açık mavi zemin üzerine lacivert bir QR kod, altında da uzun bir barkod var" width="100%"></a>
</p>

Bu mandalina ve badem kolisinin etiketinde bir QR kod ve bir barkod var. macOS veya Linux’ta `qrscan` komutunu Homebrew ile kurun ([Windows ve diğer sistemler](#komut-satırı)), sonra görseli okutun:

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/tr/parcel.jpg
qrscan parcel.jpg --plain
```

Tek okumada iki kod da gelir: QR koddaki bağlantı ve barkoddaki ürün kodu.

```text
qr_code	https://qrcode-ai.com/tr-TR
code128	STOCK-4827
```

Burada `--plain` her kod için bir satır yazıyor: kodun biçimi ve metni. `--plain` olmadan `qrscan parcel.jpg`, her kodun görseldeki konumunu da içeren raporun tamamını JSON olarak yazar. `qrscan parcel.jpg --pretty` ise kolay okunan bir özet gösterir.

Denemek için bir şey kurmanız gerekmez: bu [demo sayfası](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/tr/) görsellerinizi aynı motorla tarayıcınızda okur.

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/tr/videolar/rust-gorselden-qr-kod-barkod-okuma/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="Tarayıcıyı iş başında görün" width="640"></a>
</p>

**[Tarayıcıyı iş başında görün](https://qrcode-ai-com.github.io/tr/videolar/rust-gorselden-qr-kod-barkod-okuma/)**<br>
Bu video tek bir taramanın içine yavaşça girer: kareler, köşeler, harfler ve kodun üstüne vişne suyu damlayınca olanlar. Türkçe altyazılı.<!-- /qrcode-ai-readme-film:v1 -->

## Görsellerle örnekler

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/tr/market.jpg"><img src="../assets/scenes/tr/market.jpg" alt="Yukarıdan görünen bir pazar tezgâhı: domates, yeşil biber, biberiye, üç etiket ve bir fiş. Üzerlerinde toplam beş kod var" width="100%"></a>
      <p><b>Aynı anda birden çok kod</b><br>Üç etiket ve bir kasa fişi, beş kod, beş biçim:</p>
      <p>QR kod: <code>https://qrcode-ai.com/tr-TR</code><br>EAN-13: <code>2400612002405</code><br>Data Matrix: <code>KASA-07</code><br>Code 128: <code>48120612</code><br>Aztec: <code>TRY 520,00</code>, yani “520 lira”</p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="Mor bir duvarda rengi solmuş bir afiş: QR kod krem zemin üzerinde artık yalnızca açık leylak rengi" width="100%"></a>
      <p><b>Solmuş bir kod</b><br>Aylarca güneşte kalmış bir afiş. Mürekkebi solmuş; QR kod hâlâ okunuyor ama puanı 100 üzerinden 55’e düşmüş. Afiş <a href="../assets/samples/poster-clear.jpg">yeniyken</a> 92 almıştı.</p>
      <p>QR kod: <code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="Üzerinde tilki çizimi olan bir kan portakallı gazoz kutusu. Yan tarafında net basılmış bir barkod var" width="100%"></a>
      <p><b>Net bir barkod</b><br>Bir kutu kan portakallı gazoz, tıpkı kasadaki gibi. Okuyucu on üç rakamın hepsini okur:</p>
      <p>EAN-13: <code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="Güneş alan bir kafe masasında bir fincan kahve ve bir kruvasan, hiçbir yerde kod yok" width="100%"></a>
      <p><b>Kod yok</b><br>Kahve, kruvasan ve okunacak hiçbir şey yok. <code>detections</code> listesi boş kalır ve <code>qrscan</code>, <code>1</code> çıkış koduyla biter. Bu bir arıza değil, bir yanıttır.</p>
    </td>
  </tr>
</table>

Pazar görselini kendiniz okutmak için süre sınırını `--budget-ms 0` ile kaldırın:

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/tr/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

Sekiz [örnek görsel](../assets/scenes/README.md) ve kodlarının tam metinleri depoda duruyor (İngilizce).

## Kurulum

Her pakette aynı motor vardır ve rapor her yerde aynı yapıdadır. Yayındaki sürüm 0.16.0’dir. Paket dizinlerindeki ve mağazalardaki sayfaların çoğu İngilizcedir.

### Komut satırı

macOS ve Linux’ta komut, [Homebrew deposundan](https://github.com/qrcode-ai-com/homebrew-tap) `brew install qrcode-ai-com/tap/qrscan` ile kurulur. Windows’ta [Scoop deposunu](https://github.com/qrcode-ai-com/scoop-bucket) kullanın:

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

Debian, Ubuntu, Fedora, Arch Linux, Nix ve Termux için de paket var. Her birinin komutu [kurulum sayfasında](https://qrcode-ai-com.github.io/tr/barkod-okuyucu-kurulumu/).

### JavaScript

[Node.js için](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) bir paket, [tarayıcı için](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm) de WebAssembly ile çalışan ayrı bir paket var:

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

Koli görselini Node.js ile okuyun:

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

Bir web sayfasında `file`, ziyaretçinin seçtiği dosyadır. Dosya onun tarayıcısından dışarı çıkmaz:

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

[PyPI paketi](https://pypi.org/project/qrcode-barcode-scanner/) `pip` ile kurulur:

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

Motorun kendisi, [crates.io’da yayımlanan bir kütüphanedir](https://crates.io/crates/qrcode-barcode-scanner):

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

### Docker konteyneri

[Herkese açık imaj](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner), bulunduğunuz klasördeki bir fotoğrafı ağ bağlantısı olmadan okur. Linux AMD64 ve ARM64’te çalışır:

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### Mobil uygulamalar ve diğer diller

| Ne için | Kurulum |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android, Kotlin ile<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS ve macOS, Swift ile<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C# ve .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

Go ve PHP paketleri `qrscan` komutunu çalıştırır, bu yüzden önce komutu kurun. Android için Gradle’a `https://jitpack.io` deposunu ekleyin. Flutter, Android ve iOS paketlerinin hangi sistemlerde denendiği [paket seçme kılavuzunda](../guides/choosing-a-surface.mdx) (İngilizce) yazıyor.

Kendi programlama dilinizden başlamak isterseniz Türkçe [QR kod okuyucu SDK](https://qrcode-ai.com/tr-TR/qr-kod-okuyucu/sdk) ve [barkod okuyucu SDK](https://qrcode-ai.com/tr-TR/barkod-okuyucu/sdk) sayfalarını açın: her paket ayrı ayrı tanıtılır ve ilk kod örneği verilir.

### Editörler, tarayıcı ve otomasyon

| Nerede | Ne yaparsınız |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner), benzer editörler için [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) | Projedeki bir görsele sağ tıklarsınız, her kodun metni görünür<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/tr/firefox/addon/qr-code-barcode-scanner/)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | Bir web sayfasındaki, ekran görüntüsündeki veya dosyadaki QR kodu ya da barkodu okursunuz |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | Kasanızdaki bir görselin kodlarını okuyup metinlerini nota eklersiniz |
| [WordPress](https://tr.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | Sitenizin bir sayfasına blok veya kısa kodla okuyucu eklersiniz |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | Sitenizin sayfalarına okuyucu modülü eklersiniz |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | Depodaki bir görselde beklenen kod yoksa yayını durdurursunuz |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | Kendi sunucunuzdaki bir iş akışında görselleri okursunuz. Topluluk düğümlerinden kurulur:<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | Bir akıştan geçen görselleri okursunuz<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | Not defterlerinizin yanındaki bir görsele sağ tıklayıp okutursunuz<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [Kodlama ajanları](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | Bir yapay zekâ ajanına projedeki bir görselin kodlarını MCP sunucusuyla okutursunuz<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

[Tam liste](../../distribution/README.md) (İngilizce) her paketin ve eklentinin durumunu gösterir.

## Kamerayla okuma

Bir web sayfasında WebAssembly paketi kamerayı açar, telefonda arka kamerayı seçer ve görüntüyü kare kare okur:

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

`showCodes` ve `showMessage` sizin yazacağınız işlevlerdir. Tarayıcı kamerayı yalnızca HTTPS sayfasında veya `localhost` üzerinde, ziyaretçi izin verdikten sonra açar. Okunan bir bağlantı hiçbir zaman kendiliğinden açılmaz. [Tarayıcı kılavuzu](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (İngilizce), görüntüdeki her kodun nasıl çerçeve içine alınacağını da gösterir.

## QR kod kalitesini kontrol etme

Bir QR kod ekranda okunur ama küçük basıldığında okunmayabilir. `full` profili kodu boyut, bulanıklık, kontrast, perspektif, döndürme, ışık, beyaz kenar boşluğu ve hata düzeltme payı açısından sınar. 0 ile 100 arasında bir puan ve öneriler verir. Bir betikte bu satır yalnızca afiş en az 70 alırsa başarılı olur:

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| Profil | Ne zaman seçilir |
|---|---|
| `full` | Varsayılan: en ayrıntılı arama, kalite puanıyla birlikte |
| `fast` | Net görsellerde daha hızlı yanıt |
| `frame` | Kamera görüntüleri, puansız |

Bu ölçümler ISO 15415 standardını örnek alır ama sertifika yerine geçmez. [Puanın nasıl hesaplandığı](../SCORING.md) İngilizce olarak anlatılıyor.

## Okunan biçimler

| Grup | Biçimler |
|---|---|
| QR kodlar | QR Code, Micro QR, dikdörtgen Micro QR (rMQR) |
| Diğer 2D kodlar | Data Matrix, Aztec, PDF417, MaxiCode |
| Perakende | EAN-13, EAN-8, UPC-A, UPC-E |
| Diğer barkodlar | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

Görselin ortasında olmayan bir Aztec kodu ya da çok eğik duran bir Aztec veya PDF417 kodu gözden kaçabilir. Bir kodun adından emin değil misiniz? Kılavuz [her biçimi gerçek bir nesne üzerinde](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) gösterir (İngilizce).

## Sık karşılaşılan hatalar

| Gördüğünüz | Nedeni | Çözümü |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | Dosya bir PDF, bir HEIC fotoğrafı ya da `.png` adıyla kaydedilmiş bir web sayfası | PNG, JPEG, WebP veya GIF biçimine dönüştürün |
| `exceeds limit`<br>`QRS-002` veya `QRS-003` | Görselin bir kenarı 10.000 pikselden ya da tamamı 64 milyon pikselden büyük | Görseli küçültün veya güvendiğiniz dosyalar için sınırı yükseltin |
| `buffer length … does not match expected …`<br>`QRS-004` | Kamera görüntüsü RGBA biçiminde değil | RGBA sırasıyla tam olarak `width * height * 4` bayt gönderin |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | Biçim adları rapordaki adlarla aynı olmalı | `qr_code` yazın. Hata iletisi bütün adları listeler |
| Bazı kodlar eksik ve `trace.budget_exhausted` değeri `true` | Süre sınırı aramayı durdurdu | Daha fazla süre verin: `--budget-ms 0`, JavaScript’te `budgetMs: 0`, Python’da `budget_ms=0` |

## Sık sorulan sorular

**Kodu görüyorum ama neden bulunamıyor?**<br>Çoğu zaman kod çok küçük, bulanık, kesik ya da beyaz kenar boşluğu olmadan basılmıştır. Fotoğrafı daha yakından ve tam karşıdan yeniden çekin, sonra `--budget-ms 0` ile tekrar deneyin. Görsellerle sekiz neden: [telefon karekodu neden okumaz](https://qrcode-ai-com.github.io/tr/telefon-karekod-okumuyor/).

**Tek fotoğraftan birden çok kod okunabilir mi?**<br>Evet. Tek okumada bütün biçimler aranır ve her kod konumuyla birlikte verilir. Yalnızca belirli biçimleri bekliyorsanız adlarını yazın: `--formats ean13,code128`.

**Hasarlı veya üzerinde logo olan bir QR kod okunur mu?**<br>Çoğu zaman evet, çünkü hata düzeltme eksik kısmı tamamlar. Kapalı kısım çok büyükse hiçbir okuyucu metni geri getiremez.

**Görsellerim internete gönderiliyor mu?**<br>Hayır. Okuyucu sizin programınızın içinde çalışır, hiçbir bağlantı açmaz ve hiçbir görsel göndermez. Ağ bağlantısı yalnızca kurulum için gerekir.

**PDF içindeki bir QR kod nasıl okunur?**<br>Önce her sayfayı görsele dönüştürün, örneğin `pdftoppm -r 200 -png file.pdf page` ile, sonra görselleri okutun.

**Ücretsiz mi, ticari bir üründe de kullanılabilir mi?**<br>Evet, ücretsizdir ve ticari ürünlerde de kullanılabilir. Paketle gelen lisans metinlerini korumanız yeterli.

## QR Code AI

Bu motor QR Code AI için yazıldı. Hemen bir kod okutmak isterseniz [online QR kod okuyucuyu](https://qrcode-ai.com/tr-TR/qr-kod-okuyucu) veya [online barkod okuyucuyu](https://qrcode-ai.com/tr-TR/barkod-okuyucu) açın. İkisi de kamerayla, bir dosyayla veya yapıştırılan bir görselle, hesap açmadan çalışır. iPhone ve Android için [QR kod okuyucu uygulaması](https://qrcode-ai.com/tr-TR/qr-kod-okuyucu/app) ve [barkod okuyucu uygulaması](https://qrcode-ai.com/tr-TR/barkod-okuyucu/app) ücretsiz ve reklamsızdır, internet olmadan da çalışır.

Bu proje kodları okur, oluşturmaz. Bunun için kendi logonuz ve renklerinizle [QR kod oluşturabilir](https://qrcode-ai.com/tr-TR/qr-kod-olu%C5%9Fturma) ya da EAN-13, UPC-A, Code 128 veya Data Matrix için [barkod oluşturma sayfasını](https://qrcode-ai.com/tr-TR/barkod-olu%C5%9Fturma) kullanabilirsiniz. Türkçe kılavuzlar, [QR kod okumayı](https://qrcode-ai.com/tr-TR/qr-kod-okuyucu/integrations) ve [barkod okumayı](https://qrcode-ai.com/tr-TR/barkod-okuyucu/integrations) kullandığınız programlara nasıl ekleyeceğinizi anlatır. Geri kalan her şey [qrcode-ai.com](https://qrcode-ai.com/tr-TR) adresinde.

## Belgeler, destek ve lisans

Türkçe kısa bir kılavuz da var: [fotoğraftaki QR kodu veya barkodu okuma](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/tr).

Ayrıntılı belgeler İngilizcedir: [kılavuz ve uygulamalı dersler](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), [`qrscan` komutu](../api/cli.mdx), [Node.js](../api/node.mdx), [tarayıcı](../api/wasm.mdx), [Python](https://qrcode-barcode-scanner.readthedocs.io/en/latest/) ve [Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/) sayfaları, [raporun bütün alanları](../api/report.mdx) ve [diğer okuyucularla karşılaştırma](../comparison.mdx).

Okunmayan bir kod mu var? Fotoğrafı ve kullandığınız sürümü ekleyerek bir [issue](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) açın. Güvenlik açıklarını [güvenlik politikasına](../../SECURITY.md) (İngilizce) göre bildirin.

Projenin kaynak kodu [MIT lisansı](../../LICENSE) ile, motoru içeren paketler `MIT AND Apache-2.0 AND ISC` ile sunulur. Lisans metinlerini koruduğunuz sürece ücretli ürünler dâhil her yerde kullanabilir, değiştirebilir ve yeniden dağıtabilirsiniz. [Lisans kılavuzu](../../LICENSING.md) (İngilizce) her paketi ayrı ayrı açıklar.

<sub>Dillerin ve araçların adları ile logoları sahiplerine aittir. Yalnızca ilgili aracı belirtir, bir ortaklık anlamına gelmez. Görsellerdeki markalar, etkinlik ve fiyatlar uydurmadır.</sub>
