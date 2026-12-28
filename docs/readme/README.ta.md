<p align="center">
  <b>தமிழ்</b>&nbsp;· <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>மேலும் மொழிகள்</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/ta-IN">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-ta-dark.webp?v=979998b83cbc">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-ta-light.webp?v=d6e47a750044" alt="Rust மொழியில் எழுதப்பட்ட ஒரே இயந்திரம் இசை நிகழ்ச்சி சுவரொட்டியின் QR குறியீட்டையும், குளிர்பானக் கேனின் EAN-13 பார்கோடையும், போர்டிங் பாஸின் Aztec குறியீட்டையும் படிக்கிறது. Rust, Node.js, உலாவி, Python, Go, PHP மற்றும் கட்டளை வரிக்குக் கிடைக்கிறது" width="100%">
    </picture>
  </a>
</p>

# QR கோடு ஸ்கேனர் மற்றும் பார்கோடு ஸ்கேனர், திறந்த மூலம்

இந்த QR கோடு ஸ்கேனர் திறந்த மூல மென்பொருள். இது பார்கோடுகளையும் படிக்கும், உங்கள் கணினியிலோ உங்கள் சொந்த நிரலுக்குள்ளோ இயங்கும். ஒரு புகைப்படம், திரைப்பிடிப்பு அல்லது கேமரா படத்தைக் கொடுத்தால், ஒவ்வொரு QR குறியீட்டின், ஒவ்வொரு பார்கோடின் உரை, வடிவம், இடம் ஆகியவை கிடைக்கும். இதை `qrscan` கட்டளையாகப் பயன்படுத்தலாம், அல்லது JavaScript, Python, Rust, .NET, Go, PHP, Swift, Kotlin, Flutter ஆகியவற்றுக்கான நூலகமாகப் பயன்படுத்தலாம். குறியீடுகள் உங்கள் சாதனத்திலேயே படிக்கப்படுகின்றன, எந்தப் படமும் எங்கும் அனுப்பப்படுவதில்லை.

[![பதிப்பு](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![MIT உரிமம்](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=)](../../LICENSING.md)

[விரைவான தொடக்கம்](#விரைவான-தொடக்கம்) · [எடுத்துக்காட்டுகள்](#படங்களில்-எடுத்துக்காட்டுகள்) · [நிறுவுதல்](#நிறுவுதல்) · [கேமரா](#கேமராவால்-ஸ்கேன்-செய்தல்) · [வடிவங்கள்](#படிக்கக்கூடிய-வடிவங்கள்) · [பிழைகள்](#பொதுவான-பிழைகள்) · [கேள்விகள்](#அடிக்கடி-கேட்கப்படும்-கேள்விகள்)

## இது எதற்கு உதவும்

- **பார்சல்களும் இருப்பும்.** லேபிளின் ஒரே புகைப்படத்தில் பார்சல் எண்ணும் பொருளின் குறியீடும் கிடைக்கும். எதையும் மீண்டும் தட்டச்சு செய்ய வேண்டாம்.
- **கடை அலமாரியில் உள்ள பொருள்கள்.** ஒரு பொருளின் EAN-13 எண், அல்லது பெட்டியில் உள்ள GS1 Data Matrix, அதில் GTIN, தொகுதி எண், காலாவதி தேதி இருக்கும்.
- **நுழைவுச்சீட்டுகளும் போர்டிங் பாஸ்களும்.** QR, Aztec, PDF417 குறியீடுகளின் உரை. சீட்டு செல்லுமா என்பதை அதன் பிறகு உங்கள் அமைப்பு முடிவு செய்யும்.
- **சுவரொட்டிகள், உணவுப் பட்டியல்கள், பொதிகள்.** லோகோவும் நிறங்களும் கொண்ட QR குறியீடு இன்னும் படிக்கக்கூடியதா என்று அச்சிடும் முன் சரிபார்க்கலாம்.
- **திரைப்பிடிப்புகள்.** திரையில் தெரியும் QR குறியீட்டின் இணைப்பை, தொலைபேசியை எடுக்காமலே பெறலாம்.

## விரைவான தொடக்கம்

<p align="center">
  <a href="../assets/scenes/ta/parcel.jpg"><img src="../assets/scenes/ta/parcel.jpg" alt="தேயிலையும் மசாலாப் பொருள்களும் சுற்றியுள்ள இளஞ்சிவப்புப் பார்சல். அதன் லேபிளில் வெளிர் பச்சைப் பின்னணியில் அடர் பச்சை QR குறியீடும் அதன் கீழே நீளமான பார்கோடும் உள்ளன" width="100%"></a>
</p>

தேயிலை உள்ள இந்தப் பார்சலின் லேபிளில் ஒரு QR குறியீடும் ஒரு பார்கோடும் உள்ளன. macOS அல்லது Linux கணினியில் Homebrew மூலம் `qrscan` கட்டளையை நிறுவுங்கள் ([Windows மற்றும் பிற கணினிகள்](#கட்டளை-வரி)), பிறகு படத்தைப் படியுங்கள்:

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/ta/parcel.jpg
qrscan parcel.jpg --plain
```

ஒரே ஸ்கேனில் இரண்டு குறியீடுகளும் கிடைக்கும்: QR குறியீட்டின் இணைப்பும் பார்கோடின் பொருள் குறியீடும்.

```text
qr_code	https://qrcode-ai.com/ta-IN
code128	STOCK-4827
```

இங்கே `--plain` ஒவ்வொரு குறியீட்டுக்கும் ஒரு வரியை எழுதும், அதன் வடிவமும் உரையும் அதில் இருக்கும். `--plain` இல்லாமல் `qrscan parcel.jpg` முழு அறிக்கையையும் JSON வடிவில் எழுதும், படத்தில் ஒவ்வொரு குறியீடும் எங்கே உள்ளது என்பதும் அதில் இருக்கும். `qrscan parcel.jpg --pretty` எளிதில் படிக்கக்கூடிய சுருக்கத்தைக் காட்டும்.

எதையும் நிறுவாமல் முயன்று பார்க்க வேண்டுமா? இந்த [செயல்விளக்கப் பக்கம்](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/ta/) அதே இயந்திரத்தைக் கொண்டு உங்கள் படங்களை உலாவியிலேயே படிக்கும்.

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/ta/videos/rust-read-qr-codes-barcodes-image/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="ஸ்கேனர் வேலை செய்வதைப் பாருங்கள்" width="640"></a>
</p>

**[ஸ்கேனர் வேலை செய்வதைப் பாருங்கள்](https://qrcode-ai-com.github.io/ta/videos/rust-read-qr-codes-barcodes-image/)**<br>
வீடியோ ஒரு ஸ்கேனுக்குள் மெதுவாகச் செல்கிறது: சதுரங்கள், மூலைகள், எழுத்துகள், கோடு மீது செர்ரி சாறு விழுந்தால் என்ன ஆகும். தமிழ் வசனங்களுடன்.<!-- /qrcode-ai-readme-film:v1 -->

## படங்களில் எடுத்துக்காட்டுகள்

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/ta/market.jpg"><img src="../assets/scenes/ta/market.jpg" alt="மேலிருந்து தெரியும் சந்தை மேசை: மாம்பழம், வெண்டைக்காய், தக்காளி, மூன்று லேபிள்கள், ஒரு ரசீது. மொத்தம் ஐந்து குறியீடுகள் அச்சிடப்பட்டுள்ளன" width="100%"></a>
      <p><b>ஒரே நேரத்தில் பல குறியீடுகள்</b><br>மூன்று லேபிள்கள், ஒரு ரசீது, ஐந்து குறியீடுகள், ஐந்து வடிவங்கள்:</p>
      <p>QR குறியீடு: <code>https://qrcode-ai.com/ta-IN</code><br>EAN-13: <code>2400612002405</code><br>Data Matrix: <code>PETTI-07</code><br>Code 128: <code>48120612</code><br>Aztec: <code>INR 250</code>, அதாவது 250 ரூபாய்</p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="ஊதா சுவரில் மங்கிய சுவரொட்டி: QR குறியீட்டில் வெளிர் ஊதா நிறம் மட்டுமே கிரீம் பின்னணியில் மிஞ்சியுள்ளது" width="100%"></a>
      <p><b>மங்கிய குறியீடு</b><br>இந்தச் சுவரொட்டி பல மாதங்கள் வெயிலில் இருந்தது. மை மங்கிவிட்டது, QR குறியீட்டை இன்னும் படிக்க முடிகிறது, ஆனால் அதன் மதிப்பெண் 100க்கு 55 ஆகக் குறைந்துவிட்டது. <a href="../assets/samples/poster-clear.jpg">புதிதாக இருந்தபோது</a> அது 92 பெற்றது.</p>
      <p>QR குறியீடு: <code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="நரி ஓவியம் கொண்ட சிவப்பு ஆரஞ்சுக் குளிர்பான டின், அதன் பக்கத்தில் தெளிவாக அச்சிடப்பட்ட பார்கோடு" width="100%"></a>
      <p><b>தெளிவான பார்கோடு</b><br>கடையில் பணம் செலுத்தும் இடத்தில் இருப்பது போன்ற ஒரு குளிர்பான டின். ஸ்கேனர் பதின்மூன்று இலக்கங்களையும் படிக்கிறது:</p>
      <p>EAN-13: <code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="வெயில் படும் கஃபே மேசையில் ஒரு கோப்பை காபியும் ஒரு குரோசாண்ட்டும், படத்தில் எந்தக் குறியீடும் இல்லை" width="100%"></a>
      <p><b>குறியீடு இல்லை</b><br>ஒரு காபி, ஒரு குரோசாண்ட், ஸ்கேன் செய்ய எதுவும் இல்லை. <code>detections</code> பட்டியல் காலியாக உள்ளது, <code>qrscan</code> வெளியேறும் குறியீடு <code>1</code> உடன் முடிகிறது. இது ஒரு பதில், பழுது அல்ல.</p>
    </td>
  </tr>
</table>

சந்தைப் படத்தை நீங்களே படிக்க, `--budget-ms 0` மூலம் நேர வரம்பை நீக்குங்கள்:

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/ta/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

எட்டு [மாதிரிப் படங்களும்](../assets/scenes/README.md) ஒவ்வொரு குறியீட்டின் சரியான உரையும் களஞ்சியத்தில் உள்ளன (ஆங்கிலத்தில்).

## நிறுவுதல்

எல்லாத் தொகுப்புகளும் ஒரே இயந்திரத்தைப் பயன்படுத்துகின்றன, அறிக்கையின் அமைப்பும் எங்கும் ஒன்றே. வெளியிடப்பட்ட பதிப்பு 0.16.0. தொகுப்புப் பக்கங்களும் நீட்டிப்புக் கடைகளும் பெரும்பாலும் ஆங்கிலத்தில் உள்ளன.

### கட்டளை வரி

macOS மற்றும் Linux கணினிகளில் [Homebrew களஞ்சியத்திலிருந்து](https://github.com/qrcode-ai-com/homebrew-tap) `brew install qrcode-ai-com/tap/qrscan` மூலம் நிறுவலாம். Windows கணினியில் [Scoop களஞ்சியத்தைப்](https://github.com/qrcode-ai-com/scoop-bucket) பயன்படுத்துங்கள்:

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

Debian, Ubuntu, Fedora, Arch Linux, Nix, Termux ஆகியவற்றுக்கும் தொகுப்புகள் உள்ளன. ஒவ்வொன்றுக்குமான கட்டளை [நிறுவுதல் பக்கத்தில்](https://qrcode-ai-com.github.io/ta/barcode-scanner-niruvuthal/) உள்ளது.

### JavaScript

ஒரு தொகுப்பு [Node.js க்கானது](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner), மற்றொன்று [உலாவிக்கானது](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm), அது WebAssembly அடிப்படையிலானது:

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

Node.js மூலம் பார்சல் படத்தை இப்படிப் படிக்கலாம்:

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

இணையப் பக்கத்தில் `file` என்பது பார்வையாளர் தேர்ந்தெடுக்கும் கோப்பு. அந்தக் கோப்பு அவரது உலாவியை விட்டு வெளியேறாது:

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

[PyPI தொகுப்பை](https://pypi.org/project/qrcode-barcode-scanner/) `pip` மூலம் நிறுவலாம்:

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

இயந்திரமே [crates.io தளத்தில் உள்ள ஒரு நூலகம்](https://crates.io/crates/qrcode-barcode-scanner):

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

### Docker கொள்கலன்

[பொது Docker படிமம்](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) தற்போதைய கோப்புறையில் உள்ள புகைப்படத்தை நெட்வொர்க் இல்லாமல் படிக்கும். AMD64, ARM64 கொண்ட Linux கணினிகளில் இயங்கும்:

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### மொபைல் செயலிகளும் பிற மொழிகளும்

| தளம் | நிறுவுதல் |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android, Kotlin மொழியில்<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS, macOS, Swift மொழியில்<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C#, .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

Go, PHP தொகுப்புகள் `qrscan` கட்டளையை இயக்குகின்றன, எனவே முதலில் அதை நிறுவுங்கள். Android திட்டத்துக்கு Gradle இல் `https://jitpack.io` களஞ்சியத்தைச் சேருங்கள். Flutter, Android, iOS தொகுப்புகள் எந்தக் கணினிகளில் சோதிக்கப்பட்டன என்பது [தொகுப்பைத் தேர்ந்தெடுக்கும் வழிகாட்டியில்](../guides/choosing-a-surface.mdx) உள்ளது (ஆங்கிலத்தில்).

உங்கள் நிரல் மொழியிலிருந்து தொடங்க விரும்புகிறீர்களா? [QR குறியீடு SDK](https://qrcode-ai.com/ta-IN/qr-%E0%AE%95%E0%AF%8B%E0%AE%9F%E0%AF%81-%E0%AE%B8%E0%AF%8D%E0%AE%95%E0%AF%87%E0%AE%A9%E0%AE%B0%E0%AF%8D/sdk), [பார்கோடு SDK](https://qrcode-ai.com/ta-IN/%E0%AE%AA%E0%AE%BE%E0%AE%B0%E0%AF%8D%E0%AE%95%E0%AF%8B%E0%AE%9F%E0%AF%81-%E0%AE%B8%E0%AF%8D%E0%AE%95%E0%AF%87%E0%AE%A9%E0%AE%B0%E0%AF%8D/sdk) பற்றிய தமிழ்ப் பக்கங்கள் ஒவ்வொரு தொகுப்பையும் முதல் நிரல் எடுத்துக்காட்டுடன் அறிமுகப்படுத்துகின்றன.

### எடிட்டர்கள், உலாவி, தானியக்கம்

| எங்கே | என்ன செய்யலாம் |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner), இதே போன்ற எடிட்டர்களுக்கு [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) | திட்டத்தில் உள்ள படத்தில் வலது கிளிக் செய்து ஒவ்வொரு குறியீட்டின் உரையையும் பார்க்கலாம்<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/en-US/firefox/addon/qr-code-barcode-scanner/) (ஆங்கிலத்தில்)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | இணையப் பக்கம், திரைப்பிடிப்பு அல்லது கோப்பிலிருந்து QR குறியீட்டையோ பார்கோடையோ படிக்கலாம் |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | உங்கள் பெட்டகத்தில் உள்ள படத்தின் குறியீட்டு உரையைக் குறிப்பில் சேர்க்கலாம் |
| [WordPress](https://ta.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | தொகுதி அல்லது குறுங்குறியீடு மூலம் உங்கள் தளத்தின் பக்கத்தில் ஸ்கேனரை வைக்கலாம் |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | தளத்தின் பக்கங்களில் ஸ்கேனர் கூறு ஒன்றைச் சேர்க்கலாம் |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | களஞ்சியத்தில் உள்ள படத்தில் எதிர்பார்த்த குறியீடு இல்லாவிட்டால் வெளியீட்டை நிறுத்தலாம் |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | உங்கள் சொந்த சர்வரில் பணிப்பாய்வில் படங்களைப் படிக்கலாம். community nodes மெனுவிலிருந்து நிறுவலாம்:<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | பாய்வின் வழியே செல்லும் படங்களைப் படிக்கலாம்<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | உங்கள் நோட்புக்குகளுக்கு அருகில் உள்ள படத்தில் வலது கிளிக் செய்யலாம்<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [நிரலாக்க முகவர்கள்](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | AI முகவர் MCP சர்வர் மூலம் திட்டத்தின் படத்தில் உள்ள குறியீடுகளைப் படிக்கும்<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

[முழுப் பட்டியல்](../../distribution/README.md) (ஆங்கிலத்தில்) ஒவ்வொரு தொகுப்பின், ஒவ்வொரு நீட்டிப்பின் நிலையைக் காட்டுகிறது.

## கேமராவால் ஸ்கேன் செய்தல்

இணையப் பக்கத்தில் WebAssembly தொகுப்பு கேமராவைத் திறக்கும், தொலைபேசியில் பின்புறக் கேமராவைத் தேர்ந்தெடுக்கும், பிறகு ஒவ்வொரு சட்டமாகப் படிக்கும்:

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

`showCodes`, `showMessage` செயற்கூறுகளை நீங்களே எழுத வேண்டும். HTTPS பக்கத்திலோ `localhost` முகவரியிலோ மட்டுமே உலாவி கேமராவைத் திறக்கும், அதுவும் பார்வையாளர் அனுமதித்த பிறகுதான். படித்த இணைப்பு ஒருபோதும் தானாகத் திறக்காது. படத்தில் ஒவ்வொரு குறியீட்டையும் சுற்றிச் சட்டம் வரைவது எப்படி என்பதையும் [உலாவி வழிகாட்டி](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (ஆங்கிலத்தில்) காட்டுகிறது.

## QR குறியீட்டின் தரத்தைச் சரிபார்த்தல்

திரையில் படிக்க முடிகிற QR குறியீட்டைச் சிறியதாக அச்சிட்டால் படிக்க முடியாமல் போகலாம். `full` சுயவிவரம் குறியீட்டைப் பல வகைகளில் சோதிக்கிறது: அளவு, மங்கல், மாறுபாடு, கோணம், சுழற்சி, வெளிச்சம், வெள்ளை ஓரம், பிழை திருத்தத்தின் மீதித் திறன். 0 முதல் 100 வரை மதிப்பெண்ணும் சில ஆலோசனைகளும் கிடைக்கும். ஒரு ஸ்கிரிப்டில், சுவரொட்டி குறைந்தது 70 பெற்றால் மட்டுமே இந்த வரி வெற்றி பெறும்:

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| சுயவிவரம் | எப்போது தேர்ந்தெடுப்பது |
|---|---|
| `full` | இயல்புநிலை: மிக ஆழமான தேடல், தர மதிப்பெண்ணுடன் |
| `fast` | தெளிவான படங்களுக்கு விரைவான பதில் |
| `frame` | கேமரா படங்கள், மதிப்பெண் இல்லை |

இந்த அளவீடுகள் ISO 15415 தரநிலையின் கொள்கைகளைப் பின்பற்றுகின்றன, ஆனால் சான்றிதழுக்கு மாற்றாகாது. [மதிப்பெண் கணக்கிடும் முறை](../SCORING.md) ஆங்கிலத்தில் விளக்கப்பட்டுள்ளது.

## படிக்கக்கூடிய வடிவங்கள்

| குழு | வடிவங்கள் |
|---|---|
| QR குறியீடுகள் | QR Code, Micro QR, செவ்வக Micro QR (rMQR) |
| பிற 2D குறியீடுகள் | Data Matrix, Aztec, PDF417, MaxiCode |
| சில்லறை விற்பனை | EAN-13, EAN-8, UPC-A, UPC-E |
| பிற பார்கோடுகள் | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

படத்தின் நடுவில் இல்லாத Aztec குறியீடு, அல்லது மிகவும் சாய்ந்த Aztec அல்லது PDF417 குறியீடு சில நேரங்களில் தவறவிடப்படலாம். உங்கள் முன் உள்ள குறியீட்டின் பெயர் தெரியவில்லையா? வழிகாட்டி [ஒவ்வொரு வடிவத்தையும் உண்மையான பொருளில்](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) காட்டுகிறது (ஆங்கிலத்தில்).

## பொதுவான பிழைகள்

| நீங்கள் பார்ப்பது | ஏன் | என்ன செய்வது |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | கோப்பு PDF, HEIC புகைப்படம், அல்லது `.png` என்று சேமிக்கப்பட்ட இணையப் பக்கம் | அதை PNG, JPEG, WebP அல்லது GIF ஆக மாற்றுங்கள் |
| `exceeds limit`<br>`QRS-002` அல்லது `QRS-003` | படத்தின் ஒரு பக்கம் 10,000 பிக்சல்களைத் தாண்டுகிறது, அல்லது முழுப் படமும் 6.4 கோடி பிக்சல்களைத் தாண்டுகிறது | படத்தைச் சிறிதாக்குங்கள், அல்லது நீங்கள் நம்பும் கோப்புகளுக்கு வரம்பை உயர்த்துங்கள் |
| `buffer length … does not match expected …`<br>`QRS-004` | கேமரா படம் RGBA வடிவில் இல்லை | RGBA வரிசையில் சரியாக `width * height * 4` பைட்டுகளை அனுப்புங்கள் |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | வடிவங்களின் பெயர்கள் அறிக்கையில் உள்ளபடியே இருக்க வேண்டும் | `qr_code` என்று எழுதுங்கள். பிழைச் செய்தி எல்லாப் பெயர்களையும் பட்டியலிடும் |
| சில குறியீடுகள் கிடைக்கவில்லை, `trace.budget_exhausted` மதிப்பு `true` ஆக உள்ளது | நேர வரம்பு தேடலை நிறுத்திவிட்டது | அதிக நேரம் கொடுங்கள்: `--budget-ms 0`, JavaScript இல் `budgetMs: 0`, Python இல் `budget_ms=0` |

## அடிக்கடி கேட்கப்படும் கேள்விகள்

**எனக்குக் குறியீடு தெரிகிறது, ஸ்கேனருக்கு ஏன் கிடைக்கவில்லை?**<br>பெரும்பாலும் குறியீடு மிகச் சிறியதாக, மங்கலாக, வெட்டுப்பட்டதாக, அல்லது வெள்ளை ஓரம் இல்லாமல் அச்சிடப்பட்டதாக இருக்கும். அருகிலிருந்தும் நேர் எதிரிலிருந்தும் மீண்டும் புகைப்படம் எடுத்து, `--budget-ms 0` உடன் முயலுங்கள். படங்களுடன் எட்டுக் காரணங்கள்: [QR குறியீடு ஏன் ஸ்கேன் ஆகவில்லை](https://qrcode-ai-com.github.io/ta/qr-code-scan-aagavillai/).

**ஒரே புகைப்படத்தில் பல குறியீடுகளைப் படிக்க முடியுமா?**<br>முடியும். ஒரு ஸ்கேன் எல்லா வடிவங்களையும் தேடி, ஒவ்வொரு குறியீட்டையும் அதன் இடத்துடன் தரும். சில வடிவங்களை மட்டும் எதிர்பார்த்தால் அவற்றைக் குறிப்பிடுங்கள்: `--formats ean13,code128`.

**சேதமடைந்த அல்லது லோகோவால் மறைக்கப்பட்ட QR குறியீடு?**<br>பல நேரங்களில் படிக்க முடியும், ஏனெனில் பிழை திருத்தம் விடுபட்டதை நிரப்பும். மிகப் பெரிய பகுதி மறைந்திருந்தால், எந்த ஸ்கேனராலும் உரையை மீட்க முடியாது.

**என் படங்கள் இணையத்துக்கு அனுப்பப்படுகின்றனவா?**<br>இல்லை. ஸ்கேனர் உங்கள் நிரலுக்குள் இயங்குகிறது, நெட்வொர்க்குடன் இணைவதில்லை, படங்களை அனுப்புவதில்லை. நிறுவும்போது மட்டுமே நெட்வொர்க் தேவை.

**PDF கோப்பில் உள்ள QR குறியீட்டை எப்படிப் படிப்பது?**<br>முதலில் ஒவ்வொரு பக்கத்தையும் படமாக மாற்றுங்கள், உதாரணமாக `pdftoppm -r 200 -png file.pdf page` மூலம். பிறகு அந்தப் படங்களைப் படியுங்கள்.

**வணிகப் பொருளிலும் இது இலவசமா?**<br>ஆம். தொகுப்புடன் வரும் உரிம உரைகளை வைத்திருந்தால் போதும்.

## QR Code AI

இந்த இயந்திரம் QR Code AI தளத்துக்காக எழுதப்பட்டது. இப்போதே எதையாவது ஸ்கேன் செய்ய [ஆன்லைன் QR கோடு ஸ்கேனர்](https://qrcode-ai.com/ta-IN/qr-%E0%AE%95%E0%AF%8B%E0%AE%9F%E0%AF%81-%E0%AE%B8%E0%AF%8D%E0%AE%95%E0%AF%87%E0%AE%A9%E0%AE%B0%E0%AF%8D) அல்லது [ஆன்லைன் பார்கோடு ஸ்கேனர்](https://qrcode-ai.com/ta-IN/%E0%AE%AA%E0%AE%BE%E0%AE%B0%E0%AF%8D%E0%AE%95%E0%AF%8B%E0%AE%9F%E0%AF%81-%E0%AE%B8%E0%AF%8D%E0%AE%95%E0%AF%87%E0%AE%A9%E0%AE%B0%E0%AF%8D) பக்கத்தைத் திறங்கள். இரண்டும் கேமரா, கோப்பு அல்லது ஒட்டிய படத்துடன் வேலை செய்யும், கணக்கு தேவையில்லை. iPhone மற்றும் Android தொலைபேசிகளுக்கு [QR குறியீடுகளை ஸ்கேன் செய்யும் செயலியும்](https://qrcode-ai.com/ta-IN/qr-%E0%AE%95%E0%AF%8B%E0%AE%9F%E0%AF%81-%E0%AE%B8%E0%AF%8D%E0%AE%95%E0%AF%87%E0%AE%A9%E0%AE%B0%E0%AF%8D/app) [பார்கோடுகளை ஸ்கேன் செய்யும் செயலியும்](https://qrcode-ai.com/ta-IN/%E0%AE%AA%E0%AE%BE%E0%AE%B0%E0%AF%8D%E0%AE%95%E0%AF%8B%E0%AE%9F%E0%AF%81-%E0%AE%B8%E0%AF%8D%E0%AE%95%E0%AF%87%E0%AE%A9%E0%AE%B0%E0%AF%8D/app) உள்ளன. அவை இலவசம், விளம்பரங்கள் இல்லை, இணையம் இல்லாமலும் வேலை செய்யும்.

இந்தத் திட்டம் குறியீடுகளைப் படிக்கும், உருவாக்காது. அதற்கு உங்கள் லோகோ மற்றும் நிறங்களுடன் [QR குறியீட்டை உருவாக்கலாம்](https://qrcode-ai.com/ta-IN/qr-code-generator), அல்லது EAN-13, UPC-A, Code 128, Data Matrix ஆகியவற்றுக்கு [பார்கோடு உருவாக்கியைப்](https://qrcode-ai.com/ta-IN/%E0%AE%AA%E0%AE%BE%E0%AE%B0%E0%AF%8D%E0%AE%95%E0%AF%8B%E0%AE%9F%E0%AF%81-%E0%AE%9C%E0%AF%86%E0%AE%A9%E0%AE%B0%E0%AF%87%E0%AE%9F%E0%AF%8D%E0%AE%9F%E0%AE%B0%E0%AF%8D) பயன்படுத்தலாம். நீங்கள் ஏற்கெனவே பயன்படுத்தும் கருவிகளில் [QR குறியீடு படிப்பதை](https://qrcode-ai.com/ta-IN/qr-%E0%AE%95%E0%AF%8B%E0%AE%9F%E0%AF%81-%E0%AE%B8%E0%AF%8D%E0%AE%95%E0%AF%87%E0%AE%A9%E0%AE%B0%E0%AF%8D/integrations) அல்லது [பார்கோடு படிப்பதை](https://qrcode-ai.com/ta-IN/%E0%AE%AA%E0%AE%BE%E0%AE%B0%E0%AF%8D%E0%AE%95%E0%AF%8B%E0%AE%9F%E0%AF%81-%E0%AE%B8%E0%AF%8D%E0%AE%95%E0%AF%87%E0%AE%A9%E0%AE%B0%E0%AF%8D/integrations) எப்படிச் சேர்ப்பது என்று தமிழ் வழிகாட்டிகள் விளக்குகின்றன. மற்ற எல்லாம் [qrcode-ai.com](https://qrcode-ai.com/ta-IN) தளத்தில் உள்ளன.

## ஆவணங்கள், உதவி, உரிமம்

தமிழில் ஒரு சுருக்கமான வழிகாட்டியும் உள்ளது: [புகைப்படத்தில் உள்ள QR கோடு அல்லது பார்கோடை ஸ்கேன் செய்வது](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/ta).

விரிவான ஆவணங்கள் ஆங்கிலத்தில் உள்ளன: [பயிற்சிகளுடன் கூடிய வழிகாட்டி](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), [`qrscan` கட்டளை](../api/cli.mdx), [Node.js](../api/node.mdx), [உலாவி](../api/wasm.mdx), [Python](https://qrcode-barcode-scanner.readthedocs.io/en/latest/), [Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/) பற்றிய பக்கங்கள், [அறிக்கையின் ஒவ்வொரு புலமும்](../api/report.mdx), [பிற ஸ்கேனர்களுடன் ஒப்பீடு](../comparison.mdx).

படிக்க முடியாத குறியீடு உள்ளதா? புகைப்படத்துடனும் நீங்கள் பயன்படுத்தும் பதிப்புடனும் ஒரு [சிக்கலைப்](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) பதிவு செய்யுங்கள். பாதுகாப்புக் குறைபாட்டை [பாதுகாப்புக் கொள்கையின்படி](../../SECURITY.md) தெரிவியுங்கள் (ஆங்கிலத்தில்).

திட்டத்தின் நிரல் [MIT உரிமத்தின்](../../LICENSE) கீழும், இயந்திரத்தைக் கொண்ட தொகுப்புகள் `MIT AND Apache-2.0 AND ISC` கீழும் வருகின்றன. உரிம உரைகளை வைத்திருக்கும் வரை, விலைக்கு விற்கும் பொருளில்கூட அவற்றைப் பயன்படுத்தலாம், மாற்றலாம், பகிரலாம். [உரிம வழிகாட்டி](../../LICENSING.md) (ஆங்கிலத்தில்) ஒவ்வொரு தொகுப்பையும் விளக்குகிறது.

<sub>மொழிகள், கருவிகளின் பெயர்களும் லோகோக்களும் அவற்றின் உரிமையாளர்களுக்குச் சொந்தமானவை. இங்கே அவை எந்தக் கருவி என்பதை மட்டுமே காட்டுகின்றன, கூட்டாண்மையைக் குறிக்கவில்லை. படங்களில் உள்ள பிராண்டுகள், நிகழ்ச்சி, விலைகள் ஆகியவை கற்பனையானவை.</sub>
