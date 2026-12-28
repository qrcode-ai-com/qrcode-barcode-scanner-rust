<p align="center">
  <b>ไทย</b>&nbsp;· <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>ภาษาอื่น</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/th-TH">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-th-dark.webp?v=ec7935a7a2f4">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-th-light.webp?v=cebafadbe164" alt="เอนจินตัวเดียวที่เขียนด้วย Rust อ่านคิวอาร์โค้ดบนโปสเตอร์คอนเสิร์ต บาร์โค้ด EAN-13 บนกระป๋องเครื่องดื่ม และโค้ด Aztec บนบอร์ดดิ้งพาส ใช้ได้กับ Rust, Node.js, เบราว์เซอร์, Python, Go, PHP และบรรทัดคำสั่ง" width="100%">
    </picture>
  </a>
</p>

# สแกนคิวอาร์โค้ดและบาร์โค้ด แบบโอเพนซอร์ส

สแกนคิวอาร์โค้ดและบาร์โค้ดได้บนคอมพิวเตอร์หรือในโปรแกรมของคุณเอง ด้วยเครื่องมือโอเพนซอร์สตัวนี้ แค่ส่งรูปถ่าย ภาพหน้าจอ หรือภาพจากกล้องเข้าไป คุณจะได้ข้อความ รูปแบบ และตำแหน่งของคิวอาร์โค้ดและบาร์โค้ดแต่ละตัวในภาพ มีทั้งคำสั่ง `qrscan` และไลบรารีสำหรับ JavaScript, Python, Rust, .NET, Go, PHP, Swift, Kotlin และ Flutter การอ่านเกิดขึ้นในเครื่องของคุณ ไม่มีการส่งภาพออกไปที่ไหน

[![เวอร์ชัน](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![สัญญาอนุญาต MIT](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=)](../../LICENSING.md)

[เริ่มต้นอย่างรวดเร็ว](#เริ่มต้นอย่างรวดเร็ว) · [ตัวอย่าง](#ตัวอย่างจากภาพ) · [การติดตั้ง](#การติดตั้ง) · [กล้อง](#สแกนด้วยกล้อง) · [รูปแบบ](#รูปแบบที่อ่านได้) · [ข้อผิดพลาด](#ข้อผิดพลาดที่พบบ่อย) · [คำถาม](#คำถามที่พบบ่อย)

## ใช้ทำอะไรได้บ้าง

- **พัสดุและสต็อกสินค้า** ถ่ายรูปฉลากแล้วได้เลขพัสดุและรหัสสินค้า ไม่ต้องพิมพ์ใหม่
- **สินค้าบนชั้นวาง** อ่านเลข EAN-13 ของสินค้า หรือ GS1 Data Matrix บนกล่อง พร้อม GTIN เลขล็อต และวันหมดอายุ
- **ตั๋วและบอร์ดดิ้งพาส** อ่านข้อความในคิวอาร์โค้ด Aztec และ PDF417 ส่วนตั๋วใช้ได้หรือไม่ ระบบของคุณเป็นผู้ตัดสิน
- **โปสเตอร์ เมนู และบรรจุภัณฑ์** ก่อนสั่งพิมพ์ ตรวจได้ว่าคิวอาร์โค้ดที่ใส่โลโก้และสีแล้วยังสแกนได้
- **ภาพหน้าจอ** ดึงลิงก์จากคิวอาร์โค้ดที่อยู่บนหน้าจอ โดยไม่ต้องหยิบโทรศัพท์ออกมา

## เริ่มต้นอย่างรวดเร็ว

<p align="center">
  <a href="../assets/scenes/th/parcel.jpg"><img src="../assets/scenes/th/parcel.jpg" alt="กล่องพัสดุสีเขียวน้ำทะเลท่ามกลางเงาะและมังคุด บนฉลากมีคิวอาร์โค้ดสีน้ำตาลเข้มบนพื้นสีเหลืองทอง และมีบาร์โค้ดยาวอยู่ด้านล่าง" width="100%"></a>
</p>

ฉลากของกล่องเงาะและมังคุดนี้มีคิวอาร์โค้ดหนึ่งตัวและบาร์โค้ดหนึ่งตัว ติดตั้ง `qrscan` ด้วย Homebrew บน macOS หรือ Linux ([Windows และระบบอื่น](#บรรทัดคำสั่ง)) แล้วอ่านรูปนี้:

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/th/parcel.jpg
qrscan parcel.jpg --plain
```

สแกนครั้งเดียวได้ครบทั้งสองโค้ด คือลิงก์จากคิวอาร์โค้ดและรหัสสินค้าจากบาร์โค้ด:

```text
qr_code	https://qrcode-ai.com/th-TH
code128	STOCK-4827
```

ในตัวอย่างนี้ `--plain` เขียนหนึ่งบรรทัดต่อหนึ่งโค้ด โดยมีรูปแบบและข้อความของโค้ดนั้น ถ้าไม่ใช้ `--plain` คำสั่ง `qrscan parcel.jpg` จะเขียนรายงานทั้งหมดเป็น JSON พร้อมตำแหน่งของแต่ละโค้ดในรูป ส่วน `qrscan parcel.jpg --pretty` จะแสดงสรุปที่อ่านง่าย

อยากลองโดยไม่ต้องติดตั้งอะไรเลย [หน้าทดลองใช้](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/th/) อ่านภาพของคุณในเบราว์เซอร์ด้วยเอนจินตัวเดียวกัน

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/th/videos/rust-read-qr-codes-barcodes-image/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="ดูตัวสแกนทำงาน" width="640"></a>
</p>

**[ดูตัวสแกนทำงาน](https://qrcode-ai-com.github.io/th/videos/rust-read-qr-codes-barcodes-image/)**<br>
วิดีโอนี้ค่อย ๆ เข้าไปดูข้างในการสแกนหนึ่งครั้ง ทั้งช่องสี่เหลี่ยม มุม ตัวอักษร และสิ่งที่เกิดขึ้นเมื่อน้ำเชอร์รีหยดลงบนโค้ด มีคำบรรยายภาษาไทย<!-- /qrcode-ai-readme-film:v1 -->

## ตัวอย่างจากภาพ

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/th/market.jpg"><img src="../assets/scenes/th/market.jpg" alt="แผงขายของในตลาดเมื่อมองจากด้านบน มีมะนาว กล้วยไข่ ตะไคร้ ป้ายสามใบ และใบเสร็จ รวมแล้วมีโค้ดพิมพ์อยู่ห้าตัว" width="100%"></a>
      <p><b>หลายโค้ดในภาพเดียว</b><br>ป้ายสามใบกับใบเสร็จหนึ่งใบ ห้าโค้ด ห้ารูปแบบ:</p>
      <p>คิวอาร์โค้ด: <code>https://qrcode-ai.com/th-TH</code><br>EAN-13: <code>2400612002405</code><br>Data Matrix: <code>LANG-07</code><br>Code 128: <code>48120612</code><br>Aztec: <code>THB 145</code> หมายถึง 145 บาท</p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="โปสเตอร์สีซีดบนผนังสีม่วง คิวอาร์โค้ดเหลือเพียงสีม่วงอ่อนบนพื้นสีครีม" width="100%"></a>
      <p><b>โค้ดที่สีซีด</b><br>โปสเตอร์ใบนี้ตากแดดมาหลายเดือนจนหมึกจาง คิวอาร์โค้ดยังอ่านได้ แต่คะแนนเหลือ 55 จาก 100 ส่วน<a href="../assets/samples/poster-clear.jpg">ตอนที่ยังใหม่</a>ได้ 92 คะแนน</p>
      <p>คิวอาร์โค้ด: <code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="กระป๋องโซดาส้มเลือดลายสุนัขจิ้งจอก ด้านข้างมีบาร์โค้ดพิมพ์คมชัด" width="100%"></a>
      <p><b>บาร์โค้ดที่คมชัด</b><br>โซดาส้มเลือดหนึ่งกระป๋อง แบบเดียวกับที่แคชเชียร์สแกน อ่านได้ครบทั้งสิบสามหลัก:</p>
      <p>EAN-13: <code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="กาแฟหนึ่งถ้วยกับครัวซองต์บนโต๊ะในร้านกาแฟที่มีแดดส่อง ไม่มีโค้ดอยู่ในภาพเลย" width="100%"></a>
      <p><b>ไม่มีโค้ด</b><br>มีกาแฟ มีครัวซองต์ แต่ไม่มีอะไรให้อ่าน รายการ <code>detections</code> จึงว่าง และ <code>qrscan</code> จบด้วยรหัส <code>1</code> นี่คือคำตอบ ไม่ใช่ความผิดปกติ</p>
    </td>
  </tr>
</table>

ถ้าอยากอ่านรูปตลาดด้วยตัวเอง ให้ยกเลิกการจำกัดเวลาด้วย `--budget-ms 0`:

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/th/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

[ภาพทดสอบ](../assets/scenes/README.md) ทั้งแปดภาพ พร้อมข้อความที่ถูกต้องของทุกโค้ด อยู่ในรีโพซิทอรี (ภาษาอังกฤษ)

## การติดตั้ง

ทุกแพ็กเกจใช้เอนจินเดียวกัน และรายงานมีโครงสร้างเหมือนกันทุกที่ เวอร์ชันที่ใช้ได้ตอนนี้คือ 0.16.0 หน้าของแพ็กเกจและส่วนขยายบนเว็บที่ให้ดาวน์โหลดส่วนใหญ่เป็นภาษาอังกฤษ

### บรรทัดคำสั่ง

บน macOS และ Linux ให้ติดตั้งคำสั่งนี้จาก [รีโพซิทอรี Homebrew](https://github.com/qrcode-ai-com/homebrew-tap) ด้วย `brew install qrcode-ai-com/tap/qrscan` ส่วนบน Windows ให้ใช้ [รีโพซิทอรี Scoop](https://github.com/qrcode-ai-com/scoop-bucket):

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

มีแพ็กเกจสำหรับ Debian, Ubuntu, Fedora, Arch Linux, Nix และ Termux ด้วย ดูคำสั่งของแต่ละระบบได้ที่ [หน้าการติดตั้ง](https://qrcode-ai-com.github.io/th/install-qr-code-scanner/)

### JavaScript

มีแพ็กเกจหนึ่ง [สำหรับ Node.js](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) และอีกแพ็กเกจ [สำหรับเบราว์เซอร์](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm) ซึ่งทำงานด้วย WebAssembly:

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

อ่านรูปพัสดุด้วย Node.js:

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

ในหน้าเว็บ `file` คือไฟล์ที่ผู้เข้าชมเลือก ไฟล์นี้จะไม่ออกจากเบราว์เซอร์ของเขา:

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

ติดตั้ง [แพ็กเกจจาก PyPI](https://pypi.org/project/qrcode-barcode-scanner/) ด้วย `pip`:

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

ตัวเอนจินเองเป็น [ไลบรารีบน crates.io](https://crates.io/crates/qrcode-barcode-scanner):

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

### คอนเทนเนอร์ Docker

[อิมเมจสาธารณะ](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) อ่านรูปในโฟลเดอร์ปัจจุบันโดยไม่ใช้เครือข่าย รองรับ Linux AMD64 และ ARM64:

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### แอปมือถือและภาษาอื่น

| สำหรับ | วิธีติดตั้ง |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android ด้วย Kotlin<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS และ macOS ด้วย Swift<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C# และ .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

แพ็กเกจ Go และ PHP เรียกใช้คำสั่ง `qrscan` จึงต้องติดตั้งคำสั่งนี้ก่อน สำหรับ Android ให้เพิ่มรีโพซิทอรี `https://jitpack.io` ใน Gradle ส่วน Flutter, Android และ iOS ดูได้จาก [คู่มือเลือกแพ็กเกจ](../guides/choosing-a-surface.mdx) (ภาษาอังกฤษ) ว่าแต่ละตัวทดสอบบนระบบใดแล้วบ้าง

ถ้าอยากเริ่มจากภาษาโปรแกรมที่คุณใช้ ดูหน้าภาษาไทยของ [SDK สแกนคิวอาร์โค้ด](https://qrcode-ai.com/th-TH/%E0%B8%AA%E0%B9%81%E0%B8%81%E0%B8%99%E0%B8%84%E0%B8%B4%E0%B8%A7%E0%B8%AD%E0%B8%B2%E0%B8%A3%E0%B9%8C%E0%B9%82%E0%B8%84%E0%B9%89%E0%B8%94/sdk) และ [SDK สแกนบาร์โค้ด](https://qrcode-ai.com/th-TH/%E0%B8%AA%E0%B9%81%E0%B8%81%E0%B8%99%E0%B8%9A%E0%B8%B2%E0%B8%A3%E0%B9%8C%E0%B9%82%E0%B8%84%E0%B9%89%E0%B8%94/sdk) ซึ่งแนะนำแพ็กเกจทีละตัวพร้อมตัวอย่างโค้ดแรก

### โปรแกรมแก้ไขโค้ด เบราว์เซอร์ และระบบอัตโนมัติ

| ใช้ที่ไหน | ทำอะไรได้ |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner) และ [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) สำหรับโปรแกรมแบบเดียวกัน | คลิกขวาที่ภาพในโปรเจกต์ แล้วข้อความของทุกโค้ดจะแสดงขึ้นมา<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/th/firefox/addon/qr-code-barcode-scanner/) (ภาษาอังกฤษ)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | อ่านคิวอาร์โค้ดหรือบาร์โค้ดจากหน้าเว็บ ภาพหน้าจอ หรือไฟล์ |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | แทรกข้อความจากโค้ดในภาพที่อยู่ใน vault ลงในโน้ต |
| [WordPress](https://th.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | เพิ่มตัวสแกนในหน้าเว็บไซต์ด้วยบล็อกหรือชอร์ตโค้ด |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | เพิ่มโมดูลสแกนในหน้าต่าง ๆ ของเว็บไซต์ |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | หยุดการปล่อยเวอร์ชันใหม่ เมื่อภาพในรีโพซิทอรีขาดโค้ดที่ควรมี |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | อ่านภาพในเวิร์กโฟลว์บนเซิร์ฟเวอร์ของคุณเอง ติดตั้งจากเมนู community nodes:<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | อ่านภาพที่ส่งผ่านเข้ามาใน flow<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | คลิกขวาที่ภาพซึ่งอยู่ข้างโน้ตบุ๊กของคุณ<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [ผู้ช่วยเขียนโค้ด](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | ให้ผู้ช่วย AI อ่านโค้ดในภาพของโปรเจกต์ผ่านเซิร์ฟเวอร์ MCP<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

[รายการทั้งหมด](../../distribution/README.md) (ภาษาอังกฤษ) บอกสถานะของแพ็กเกจและส่วนขยายแต่ละตัว

## สแกนด้วยกล้อง

ในหน้าเว็บ แพ็กเกจ WebAssembly จะเปิดกล้อง เลือกกล้องหลังของโทรศัพท์ แล้วอ่านภาพทีละเฟรม:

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

`showCodes` และ `showMessage` เป็นฟังก์ชันที่คุณเขียนเอง เบราว์เซอร์จะเปิดกล้องเฉพาะในหน้า HTTPS หรือบน `localhost` หลังจากผู้เข้าชมอนุญาตแล้ว และลิงก์ที่อ่านได้จะไม่เปิดขึ้นเอง [คู่มือสำหรับเบราว์เซอร์](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (ภาษาอังกฤษ) ยังสอนวิธีวาดกรอบรอบแต่ละโค้ดในภาพด้วย

## ตรวจคุณภาพคิวอาร์โค้ด

คิวอาร์โค้ดที่สแกนได้บนหน้าจอ อาจสแกนไม่ได้เมื่อพิมพ์ออกมาขนาดเล็ก โปรไฟล์ `full` จึงทดสอบโค้ดทั้งเรื่องขนาด ความเบลอ คอนทราสต์ มุมมองเอียง การหมุน แสง ขอบว่างรอบโค้ด และส่วนสำรองสำหรับแก้ข้อผิดพลาด แล้วให้คะแนน 0 ถึง 100 พร้อมคำแนะนำ ในสคริปต์ บรรทัดนี้จะผ่านก็ต่อเมื่อโปสเตอร์ได้อย่างน้อย 70 คะแนน:

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| โปรไฟล์ | ควรใช้เมื่อไร |
|---|---|
| `full` | ค่าเริ่มต้น ค้นหาละเอียดที่สุดและให้คะแนนคุณภาพ |
| `fast` | ตอบเร็วขึ้นเมื่อภาพคมชัด |
| `frame` | ภาพจากกล้อง ไม่ให้คะแนน |

การวัดนี้อ้างอิงแนวทางของ ISO 15415 แต่ใช้แทนการรับรองไม่ได้ อ่าน[วิธีคิดคะแนน](../SCORING.md)ได้เป็นภาษาอังกฤษ

## รูปแบบที่อ่านได้

| กลุ่ม | รูปแบบ |
|---|---|
| คิวอาร์โค้ด | QR Code, Micro QR, Micro QR แบบสี่เหลี่ยมผืนผ้า (rMQR) |
| โค้ด 2 มิติแบบอื่น | Data Matrix, Aztec, PDF417, MaxiCode |
| ค้าปลีก | EAN-13, EAN-8, UPC-A, UPC-E |
| บาร์โค้ดอื่น | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

โค้ด Aztec ที่ไม่ได้อยู่กลางภาพ หรือ Aztec และ PDF417 ที่เอียงมาก อาจอ่านไม่พบ ไม่แน่ใจว่าโค้ดที่เห็นเรียกว่าอะไร ในคู่มือมี[ภาพของทุกรูปแบบบนของจริง](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) (ภาษาอังกฤษ)

## ข้อผิดพลาดที่พบบ่อย

| สิ่งที่เห็น | สาเหตุ | วิธีแก้ |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | ไฟล์เป็น PDF ภาพ HEIC หรือหน้าเว็บที่บันทึกเป็น `.png` | แปลงเป็น PNG, JPEG, WebP หรือ GIF |
| `exceeds limit`<br>`QRS-002` หรือ `QRS-003` | ภาพมีด้านใดด้านหนึ่งยาวเกิน 10,000 พิกเซล หรือรวมทั้งภาพเกิน 64 ล้านพิกเซล | ย่อภาพ หรือเพิ่มขีดจำกัดสำหรับไฟล์ที่คุณเชื่อถือ |
| `buffer length … does not match expected …`<br>`QRS-004` | ภาพจากกล้องไม่ได้อยู่ในรูปแบบ RGBA | ส่งข้อมูล `width * height * 4` ไบต์พอดี เรียงลำดับเป็น RGBA |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | ชื่อรูปแบบต้องตรงกับชื่อในรายงาน | เขียนว่า `qr_code` ข้อความแจ้งข้อผิดพลาดจะแสดงชื่อที่ใช้ได้ทั้งหมด |
| โค้ดบางตัวหายไป และ `trace.budget_exhausted` มีค่าเป็น `true` | การค้นหาหยุดลงเพราะหมดเวลา | ให้เวลาเพิ่ม: `--budget-ms 0` หรือ `budgetMs: 0` ใน JavaScript หรือ `budget_ms=0` ใน Python |

## คำถามที่พบบ่อย

**มองเห็นโค้ดอยู่ ทำไมจึงอ่านไม่พบ**<br>ส่วนใหญ่เป็นเพราะโค้ดเล็กเกินไป เบลอ ถูกตัดขอบ หรือพิมพ์โดยไม่เว้นขอบขาว ลองถ่ายใหม่ให้ใกล้ขึ้นและตรงขึ้น แล้วสั่งอีกครั้งด้วย `--budget-ms 0` 8 สาเหตุพร้อมรูปประกอบ: [ทำไมสแกนคิวอาร์โค้ดไม่ได้](https://qrcode-ai-com.github.io/th/qr-code-not-scanning/)

**อ่านหลายโค้ดจากรูปเดียวได้ไหม**<br>ได้ การสแกนหนึ่งครั้งค้นหาทุกรูปแบบ แล้วแสดงแต่ละโค้ดพร้อมตำแหน่ง ถ้าต้องการเฉพาะบางรูปแบบ ให้ระบุชื่อ: `--formats ean13,code128`

**คิวอาร์โค้ดที่ชำรุดหรือมีโลโก้ทับอ่านได้ไหม**<br>ส่วนใหญ่ได้ เพราะระบบแก้ข้อผิดพลาดช่วยเติมส่วนที่หายไป แต่ถ้าถูกบังมากเกินไป เครื่องอ่านใดก็กู้ข้อความกลับมาไม่ได้

**ภาพของฉันถูกส่งขึ้นอินเทอร์เน็ตหรือไม่**<br>ไม่ ตัวสแกนทำงานอยู่ในโปรแกรมของคุณ ไม่เปิดการเชื่อมต่อ และไม่ส่งภาพใดออกไป ใช้เครือข่ายเฉพาะตอนติดตั้งเท่านั้น

**จะอ่านคิวอาร์โค้ดในไฟล์ PDF ได้อย่างไร**<br>แปลงแต่ละหน้าเป็นภาพก่อน เช่น `pdftoppm -r 200 -png file.pdf page` แล้วจึงอ่านภาพเหล่านั้น

**ใช้ฟรีหรือไม่ รวมถึงในสินค้าเชิงพาณิชย์ด้วยไหม**<br>ใช้ฟรี รวมถึงในเชิงพาณิชย์ เพียงเก็บข้อความสัญญาอนุญาตที่มากับแพ็กเกจไว้ด้วย

## QR Code AI

เอนจินนี้เขียนขึ้นเพื่อ QR Code AI ถ้าต้องการสแกนทันที เปิดหน้า [สแกนคิวอาร์โค้ดออนไลน์](https://qrcode-ai.com/th-TH/%E0%B8%AA%E0%B9%81%E0%B8%81%E0%B8%99%E0%B8%84%E0%B8%B4%E0%B8%A7%E0%B8%AD%E0%B8%B2%E0%B8%A3%E0%B9%8C%E0%B9%82%E0%B8%84%E0%B9%89%E0%B8%94) หรือ [สแกนบาร์โค้ดออนไลน์](https://qrcode-ai.com/th-TH/%E0%B8%AA%E0%B9%81%E0%B8%81%E0%B8%99%E0%B8%9A%E0%B8%B2%E0%B8%A3%E0%B9%8C%E0%B9%82%E0%B8%84%E0%B9%89%E0%B8%94) ได้เลย ใช้ได้ทั้งกล้อง ไฟล์ และภาพที่วางลงไป โดยไม่ต้องมีบัญชี บน iPhone และ Android มี [แอปสแกนคิวอาร์โค้ด](https://qrcode-ai.com/th-TH/%E0%B8%AA%E0%B9%81%E0%B8%81%E0%B8%99%E0%B8%84%E0%B8%B4%E0%B8%A7%E0%B8%AD%E0%B8%B2%E0%B8%A3%E0%B9%8C%E0%B9%82%E0%B8%84%E0%B9%89%E0%B8%94/app) และ [แอปสแกนบาร์โค้ด](https://qrcode-ai.com/th-TH/%E0%B8%AA%E0%B9%81%E0%B8%81%E0%B8%99%E0%B8%9A%E0%B8%B2%E0%B8%A3%E0%B9%8C%E0%B9%82%E0%B8%84%E0%B9%89%E0%B8%94/app) ให้ใช้ฟรี ไม่มีโฆษณา และใช้ได้แม้ไม่มีอินเทอร์เน็ต

โปรเจกต์นี้อ่านโค้ดอย่างเดียว ไม่ได้สร้างโค้ด ถ้าอยากได้โค้ดใหม่ คุณ[สร้างคิวอาร์โค้ด](https://qrcode-ai.com/th-TH/%E0%B8%AA%E0%B8%A3%E0%B9%89%E0%B8%B2%E0%B8%87-QR-Code)ที่ใส่โลโก้และสีของตัวเองได้ หรือ[สร้างบาร์โค้ด](https://qrcode-ai.com/th-TH/%E0%B8%AA%E0%B8%A3%E0%B9%89%E0%B8%B2%E0%B8%87%E0%B8%9A%E0%B8%B2%E0%B8%A3%E0%B9%8C%E0%B9%82%E0%B8%84%E0%B9%89%E0%B8%94)แบบ EAN-13, UPC-A, Code 128 หรือ Data Matrix คู่มือภาษาไทยอธิบายวิธีเพิ่ม[การอ่านคิวอาร์โค้ด](https://qrcode-ai.com/th-TH/%E0%B8%AA%E0%B9%81%E0%B8%81%E0%B8%99%E0%B8%84%E0%B8%B4%E0%B8%A7%E0%B8%AD%E0%B8%B2%E0%B8%A3%E0%B9%8C%E0%B9%82%E0%B8%84%E0%B9%89%E0%B8%94/integrations)และ[การอ่านบาร์โค้ด](https://qrcode-ai.com/th-TH/%E0%B8%AA%E0%B9%81%E0%B8%81%E0%B8%99%E0%B8%9A%E0%B8%B2%E0%B8%A3%E0%B9%8C%E0%B9%82%E0%B8%84%E0%B9%89%E0%B8%94/integrations)ในโปรแกรมที่คุณใช้อยู่ เรื่องอื่น ๆ ดูได้ที่ [qrcode-ai.com](https://qrcode-ai.com/th-TH)

## เอกสาร ความช่วยเหลือ และสัญญาอนุญาต

มีคู่มือฉบับย่อภาษาไทย: [สแกน QR code หรือบาร์โค้ดจากรูปภาพ](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/th)

เอกสารฉบับละเอียดเป็นภาษาอังกฤษ ได้แก่ [คู่มือและบทเรียน](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), [คำสั่ง `qrscan`](../api/cli.mdx), หน้า [Node.js](../api/node.mdx), [เบราว์เซอร์](../api/wasm.mdx), [Python](https://qrcode-barcode-scanner.readthedocs.io/en/latest/) และ [Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/), [ข้อมูลทุกส่วนในรายงาน](../api/report.mdx) และ [การเปรียบเทียบกับเครื่องอ่านอื่น](../comparison.mdx)

มีโค้ดที่อ่านไม่ออกใช่ไหม เปิด [issue](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) พร้อมแนบรูปและบอกเวอร์ชันที่ใช้ หากพบช่องโหว่ด้านความปลอดภัย โปรดแจ้งตาม[นโยบายความปลอดภัย](../../SECURITY.md) (ภาษาอังกฤษ)

ซอร์สโค้ดของโปรเจกต์ใช้ [สัญญาอนุญาต MIT](../../LICENSE) ส่วนแพ็กเกจที่มีเอนจินอยู่ภายในใช้ `MIT AND Apache-2.0 AND ISC` คุณนำไปใช้ แก้ไข และเผยแพร่ต่อได้ รวมถึงในสินค้าที่ขาย ขอเพียงเก็บข้อความสัญญาอนุญาตไว้ [คู่มือสัญญาอนุญาต](../../LICENSING.md) (ภาษาอังกฤษ) อธิบายแยกทีละแพ็กเกจ

<sub>ชื่อและโลโก้ของภาษาและเครื่องมือต่าง ๆ เป็นของเจ้าของแต่ละราย ใช้เพื่อระบุเครื่องมือเท่านั้น ไม่ได้หมายความว่าเป็นพันธมิตรกัน แบรนด์ งาน และราคาในภาพเป็นเรื่องสมมติ</sub>
