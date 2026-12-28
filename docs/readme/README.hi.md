<p align="center">
  <b>हिन्दी</b>&nbsp;· <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>और भाषाएँ</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/hi-IN">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-hi-dark.webp?v=640d4b535e46">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-hi-light.webp?v=2959527b8665" alt="Rust में लिखा एक ही इंजन कॉन्सर्ट के पोस्टर का QR कोड, कोल्ड ड्रिंक के कैन का EAN-13 बारकोड और बोर्डिंग पास का Aztec कोड पढ़ता है, और Rust, Node.js, ब्राउज़र, Python, Go, PHP और कमांड लाइन के लिए मिलता है" width="100%">
    </picture>
  </a>
</p>

# क्यूआर कोड स्कैनर और बारकोड स्कैनर, ओपन सोर्स

यह ओपन सोर्स क्यूआर कोड स्कैनर और बारकोड स्कैनर आपके कंप्यूटर पर या आपके अपने प्रोग्राम के अंदर चलता है। इसे कोई फ़ोटो, स्क्रीनशॉट या कैमरे की तस्वीर दीजिए और हर QR कोड और बारकोड का टेक्स्ट, फ़ॉर्मैट और जगह पाइए। यह `qrscan` कमांड के रूप में मिलता है, और JavaScript, Python, Rust, .NET, Go, PHP, Swift, Kotlin और Flutter के लिए लाइब्रेरी के रूप में भी। कोड आपके डिवाइस पर ही पढ़े जाते हैं, कोई तस्वीर कहीं नहीं भेजी जाती।

[![संस्करण](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![MIT लाइसेंस](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=)](../../LICENSING.md)

[झटपट शुरुआत](#झटपट-शुरुआत) · [उदाहरण](#तस्वीरों-पर-उदाहरण) · [इंस्टॉल करना](#इंस्टॉल-करना) · [कैमरा](#कैमरे-से-स्कैन-करना) · [फ़ॉर्मैट](#कौन-से-फ़ॉर्मैट-पढ़े-जाते-हैं) · [गड़बड़ियाँ](#आम-गड़बड़ियाँ) · [सवाल](#अक्सर-पूछे-जाने-वाले-सवाल)

## यह किस काम आता है

- **पार्सल और स्टॉक।** लेबल की एक फ़ोटो से पार्सल का नंबर और सामान का कोड दोनों मिल जाते हैं। कुछ भी दोबारा टाइप नहीं करना पड़ता।
- **दुकान का सामान।** किसी प्रोडक्ट का EAN-13 नंबर, या डिब्बे पर छपा GS1 Data Matrix, जिसमें GTIN, बैच और एक्सपायरी की तारीख होती है।
- **टिकट और बोर्डिंग पास।** QR, Aztec और PDF417 कोड का टेक्स्ट। टिकट मान्य है या नहीं, यह आगे आपका सिस्टम तय करता है।
- **पोस्टर, मेन्यू और पैकेजिंग।** छपाई से पहले जाँच लीजिए कि लोगो और रंगों वाला QR कोड अब भी पढ़ा जा रहा है।
- **स्क्रीनशॉट।** स्क्रीन पर दिख रहे QR कोड का लिंक फ़ोन निकाले बिना पाइए।

## झटपट शुरुआत

<p align="center">
  <a href="../assets/scenes/hi/parcel.jpg"><img src="../assets/scenes/hi/parcel.jpg" alt="चाय और मसालों के बीच रखा गुलाबी पार्सल। लेबल पर हल्की बैंगनी पृष्ठभूमि पर गहरे बैंगनी रंग का QR कोड है और उसके नीचे एक लंबा बारकोड" width="100%"></a>
</p>

चाय और मसालों वाले इस पार्सल के लेबल पर एक QR कोड और एक बारकोड है। macOS या Linux पर Homebrew से `qrscan` इंस्टॉल कीजिए ([Windows और दूसरे सिस्टम](#कमांड-लाइन)), फिर तस्वीर पढ़िए:

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/hi/parcel.jpg
qrscan parcel.jpg --plain
```

एक ही स्कैन में दोनों कोड मिल जाते हैं: QR कोड का लिंक और बारकोड में लिखा सामान का कोड।

```text
qr_code	https://qrcode-ai.com/hi-IN
code128	STOCK-4827
```

यहाँ `--plain` हर कोड के लिए एक लाइन लिखता है, जिसमें उसका फ़ॉर्मैट और टेक्स्ट होता है। इसके बिना `qrscan parcel.jpg` पूरी रिपोर्ट JSON में लिखता है, जिसमें तस्वीर में हर कोड की जगह भी होती है, और `qrscan parcel.jpg --pretty` आसानी से पढ़ा जाने वाला सारांश दिखाता है।

बिना कुछ इंस्टॉल किए आज़माना चाहते हैं? यह [डेमो पेज](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/hi/) आपकी तस्वीरें ब्राउज़र में ही इसी इंजन से पढ़ता है।

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/hi/videos/rust-read-qr-codes-barcodes-image/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="स्कैनर को काम करते देखिए" width="640"></a>
</p>

**[स्कैनर को काम करते देखिए](https://qrcode-ai-com.github.io/hi/videos/rust-read-qr-codes-barcodes-image/)**<br>
यह वीडियो एक स्कैन के भीतर धीरे-धीरे जाता है: चौकोर, कोने, अक्षर, और कोड पर चेरी का रस गिरने पर क्या होता है। हिंदी सबटाइटल के साथ।<!-- /qrcode-ai-readme-film:v1 -->

## तस्वीरों पर उदाहरण

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/hi/market.jpg"><img src="../assets/scenes/hi/market.jpg" alt="ऊपर से दिखती बाज़ार की मेज़: आम, भिंडी, धनिया, तीन लेबल और एक रसीद, जिन पर कुल पाँच कोड छपे हैं" width="100%"></a>
      <p><b>एक साथ कई कोड</b><br>तीन लेबल और एक रसीद, पाँच कोड, पाँच फ़ॉर्मैट:</p>
      <p>QR कोड: <code>https://qrcode-ai.com/hi-IN</code><br>EAN-13: <code>2400612002405</code><br>Data Matrix: <code>PETI-07</code><br>Code 128: <code>48120612</code><br>Aztec: <code>INR 270</code>, यानी 270 रुपये</p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="बैंगनी दीवार पर फीका पड़ा पोस्टर: QR कोड का बस हल्का बैंगनी रंग क्रीम पृष्ठभूमि पर बचा है" width="100%"></a>
      <p><b>फीका पड़ा कोड</b><br>यह पोस्टर महीनों धूप में रहा और इसकी स्याही फीकी पड़ गई। QR कोड अब भी पढ़ा जाता है, पर इसका स्कोर 100 में से 55 रह गया है। <a href="../assets/samples/poster-clear.jpg">नया होने पर</a> इसका स्कोर 92 था।</p>
      <p>QR कोड: <code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="ब्लड ऑरेंज सोडा का कैन, जिस पर लोमड़ी का चित्र है और बगल में साफ़ छपा बारकोड" width="100%"></a>
      <p><b>साफ़ बारकोड</b><br>कोल्ड ड्रिंक का कैन, ठीक वैसे ही जैसे बिलिंग काउंटर पर। स्कैनर पूरे तेरह अंक पढ़ लेता है:</p>
      <p>EAN-13: <code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="कैफ़े की धूप वाली मेज़ पर कॉफ़ी का कप और क्रोइसाँ, तस्वीर में कोई कोड नहीं है" width="100%"></a>
      <p><b>कोई कोड नहीं</b><br>एक कॉफ़ी, एक क्रोइसाँ और स्कैन करने को कुछ नहीं। <code>detections</code> सूची खाली है और <code>qrscan</code> एग्ज़िट कोड <code>1</code> के साथ बंद होता है। यह एक जवाब है, गड़बड़ी नहीं।</p>
    </td>
  </tr>
</table>

बाज़ार वाली तस्वीर खुद पढ़ने के लिए `--budget-ms 0` से समय की सीमा हटा दीजिए:

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/hi/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

आठों [नमूना तस्वीरें](../assets/scenes/README.md) और हर कोड का सही टेक्स्ट रिपॉज़िटरी में हैं (अंग्रेज़ी में)।

## इंस्टॉल करना

सभी पैकेज एक ही इंजन इस्तेमाल करते हैं और रिपोर्ट का ढाँचा हर जगह एक जैसा है। जारी किया गया संस्करण 0.16.0 है। पैकेज के पेज और एक्सटेंशन स्टोर ज़्यादातर अंग्रेज़ी में हैं।

### कमांड लाइन

macOS और Linux पर यह कमांड [Homebrew रिपॉज़िटरी](https://github.com/qrcode-ai-com/homebrew-tap) से `brew install qrcode-ai-com/tap/qrscan` द्वारा इंस्टॉल होती है। Windows पर [Scoop रिपॉज़िटरी](https://github.com/qrcode-ai-com/scoop-bucket) का इस्तेमाल कीजिए:

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

Debian, Ubuntu, Fedora, Arch Linux, Nix और Termux के लिए भी पैकेज हैं। हर सिस्टम की कमांड [इंस्टॉल वाले पेज](https://qrcode-ai-com.github.io/hi/install-qr-code-scanner/) पर है।

### JavaScript

एक पैकेज [Node.js के लिए](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) है और दूसरा [ब्राउज़र के लिए](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm), जो WebAssembly पर चलता है:

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

Node.js में पार्सल की तस्वीर ऐसे पढ़िए:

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

वेब पेज पर `file` वह फ़ाइल है जिसे विज़िटर चुनता है। यह फ़ाइल उसके ब्राउज़र से बाहर नहीं जाती:

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

[PyPI का पैकेज](https://pypi.org/project/qrcode-barcode-scanner/) `pip` से इंस्टॉल होता है:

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

इंजन खुद [crates.io पर एक लाइब्रेरी](https://crates.io/crates/qrcode-barcode-scanner) है:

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

### Docker कंटेनर

[पब्लिक इमेज](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) मौजूदा फ़ोल्डर की फ़ोटो बिना नेटवर्क के पढ़ती है, AMD64 और ARM64 वाले Linux पर:

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### मोबाइल ऐप और दूसरी भाषाएँ

| प्लैटफ़ॉर्म | इंस्टॉल करना |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android, Kotlin में<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS और macOS, Swift में<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C# और .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

Go और PHP के पैकेज `qrscan` कमांड चलाते हैं, इसलिए पहले उसे इंस्टॉल कीजिए। Android के लिए Gradle में `https://jitpack.io` रिपॉज़िटरी जोड़िए। Flutter, Android और iOS के पैकेज किन सिस्टम पर आज़माए गए हैं, यह [पैकेज चुनने की गाइड](../guides/choosing-a-surface.mdx) में लिखा है (अंग्रेज़ी में)।

अपनी प्रोग्रामिंग भाषा से शुरू करना चाहते हैं? [QR कोड SDK](https://qrcode-ai.com/hi-IN/%E0%A4%95%E0%A5%8D%E0%A4%AF%E0%A5%82%E0%A4%86%E0%A4%B0-%E0%A4%95%E0%A5%8B%E0%A4%A1-%E0%A4%B8%E0%A5%8D%E0%A4%95%E0%A5%88%E0%A4%A8%E0%A4%B0/sdk) और [बारकोड SDK](https://qrcode-ai.com/hi-IN/%E0%A4%AC%E0%A4%BE%E0%A4%B0%E0%A4%95%E0%A5%8B%E0%A4%A1-%E0%A4%B8%E0%A5%8D%E0%A4%95%E0%A5%88%E0%A4%A8%E0%A4%B0/sdk) के हिंदी पेज हर पैकेज को कोड के पहले उदाहरण के साथ दिखाते हैं।

### एडिटर, ब्राउज़र और ऑटोमेशन

| कहाँ | क्या कर सकते हैं |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner), और इसी तरह के एडिटर के लिए [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) | प्रोजेक्ट की किसी तस्वीर पर राइट-क्लिक करके हर कोड का टेक्स्ट देखिए<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/en-US/firefox/addon/qr-code-barcode-scanner/) (अंग्रेज़ी में)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | वेब पेज, स्क्रीनशॉट या फ़ाइल से QR कोड या बारकोड पढ़िए |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | अपने वॉल्ट की किसी तस्वीर के कोड का टेक्स्ट नोट में डालिए |
| [WordPress](https://hi.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | ब्लॉक या शॉर्टकोड से अपनी साइट के किसी पेज पर स्कैनर लगाइए |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | साइट के पेजों में स्कैनर मॉड्यूल जोड़िए |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | रिपॉज़िटरी की तस्वीर में ज़रूरी कोड न मिले तो रिलीज़ रोक दीजिए |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | अपने सर्वर के वर्कफ़्लो में तस्वीरें पढ़िए। community nodes मेन्यू से इंस्टॉल होता है:<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | फ़्लो से गुज़रने वाली तस्वीरें पढ़िए<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | अपनी नोटबुक के साथ रखी तस्वीर पर राइट-क्लिक कीजिए<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [कोडिंग एजेंट](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | AI एजेंट MCP सर्वर के ज़रिए प्रोजेक्ट की तस्वीर के कोड पढ़ता है<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

[पूरी सूची](../../distribution/README.md) (अंग्रेज़ी में) हर पैकेज और हर एक्सटेंशन की स्थिति बताती है।

## कैमरे से स्कैन करना

वेब पेज पर WebAssembly पैकेज कैमरा चालू करता है, फ़ोन पर पीछे वाला कैमरा चुनता है और एक के बाद एक फ़्रेम पढ़ता है:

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

`showCodes` और `showMessage` फ़ंक्शन आप लिखते हैं। ब्राउज़र कैमरा सिर्फ़ HTTPS पेज या `localhost` पर चालू करता है, और वह भी विज़िटर की अनुमति के बाद। पढ़ा गया लिंक कभी अपने-आप नहीं खुलता। [ब्राउज़र गाइड](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (अंग्रेज़ी में) यह भी दिखाती है कि तस्वीर में हर कोड के चारों ओर फ़्रेम कैसे बनाएँ।

## QR कोड की क्वालिटी जाँचना

जो QR कोड स्क्रीन पर पढ़ा जाता है, वह छोटा छपने पर शायद न पढ़ा जाए। `full` प्रोफ़ाइल साइज़, धुंधलापन, कंट्रास्ट, तिरछापन, घुमाव, रोशनी, सफ़ेद किनारा और त्रुटि सुधार (एरर करेक्शन) की बची हुई गुंजाइश परखती है। आपको 0 से 100 तक का स्कोर और कुछ सुझाव मिलते हैं। स्क्रिप्ट में यह लाइन तभी सफल होती है जब पोस्टर को कम से कम 70 मिलें:

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| प्रोफ़ाइल | कब चुनें |
|---|---|
| `full` | डिफ़ॉल्ट: सबसे गहरी खोज, क्वालिटी स्कोर के साथ |
| `fast` | साफ़ तस्वीरों के लिए जल्दी जवाब |
| `frame` | कैमरे की तस्वीरें, बिना स्कोर |

ये माप ISO 15415 मानक के सिद्धांतों पर चलते हैं और किसी सर्टिफ़िकेट की जगह नहीं लेते। [स्कोर कैसे निकलता है](../SCORING.md), यह अंग्रेज़ी में समझाया गया है।

## कौन से फ़ॉर्मैट पढ़े जाते हैं

| समूह | फ़ॉर्मैट |
|---|---|
| QR कोड | QR Code, Micro QR, आयताकार Micro QR (rMQR) |
| दूसरे 2D कोड | Data Matrix, Aztec, PDF417, MaxiCode |
| दुकान के कोड | EAN-13, EAN-8, UPC-A, UPC-E |
| दूसरे बारकोड | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

तस्वीर के बीच से हटा हुआ Aztec कोड, या बहुत तिरछा Aztec या PDF417 कोड कभी-कभी छूट सकता है। सामने दिख रहे कोड का नाम नहीं पता? गाइड [हर फ़ॉर्मैट को असली चीज़ पर](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) दिखाती है (अंग्रेज़ी में)।

## आम गड़बड़ियाँ

| क्या दिखता है | क्यों | क्या करें |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | फ़ाइल PDF है, HEIC फ़ोटो है, या वेब पेज है जिसे `.png` नाम से सेव किया गया है | इसे PNG, JPEG, WebP या GIF में बदलिए |
| `exceeds limit`<br>`QRS-002` या `QRS-003` | तस्वीर की एक भुजा 10,000 पिक्सेल से लंबी है, या पूरी तस्वीर में 6.4 करोड़ से ज़्यादा पिक्सेल हैं | तस्वीर छोटी कीजिए, या भरोसे वाली फ़ाइलों के लिए सीमा बढ़ाइए |
| `buffer length … does not match expected …`<br>`QRS-004` | कैमरे की तस्वीर RGBA में नहीं है | RGBA क्रम में ठीक `width * height * 4` बाइट भेजिए |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | फ़ॉर्मैट के नाम वही होने चाहिए जो रिपोर्ट में हैं | `qr_code` लिखिए। गड़बड़ी के संदेश में सारे नाम दिए होते हैं |
| कुछ कोड नहीं मिले और `trace.budget_exhausted` का मान `true` है | समय की सीमा ने खोज रोक दी | ज़्यादा समय दीजिए: `--budget-ms 0`, JavaScript में `budgetMs: 0`, Python में `budget_ms=0` |

## अक्सर पूछे जाने वाले सवाल

**मुझे कोड दिख रहा है, स्कैनर को क्यों नहीं मिलता?**<br>अक्सर कोड बहुत छोटा, धुंधला, कटा हुआ या बिना सफ़ेद किनारे के छपा होता है। पास से और बिल्कुल सामने से दोबारा फ़ोटो लीजिए, फिर `--budget-ms 0` के साथ आज़माइए। तस्वीरों के साथ आठ वजहें: [क्यूआर कोड स्कैन क्यों नहीं होता](https://qrcode-ai-com.github.io/hi/qr-code-not-scanning/)।

**क्या एक फ़ोटो से कई कोड पढ़े जा सकते हैं?**<br>हाँ। एक स्कैन सभी फ़ॉर्मैट खोजता है और हर कोड उसकी जगह के साथ देता है। अगर आपको कुछ ही फ़ॉर्मैट चाहिए, तो उनके नाम दीजिए: `--formats ean13,code128`।

**अगर QR कोड खराब हो या लोगो से ढका हो?**<br>अक्सर वह फिर भी पढ़ा जाता है, क्योंकि त्रुटि सुधार की व्यवस्था छूटा हुआ हिस्सा भर देती है। बहुत बड़ा हिस्सा ढका हो, तो कोई भी स्कैनर टेक्स्ट वापस नहीं ला सकता।

**क्या मेरी तस्वीरें इंटरनेट पर जाती हैं?**<br>नहीं। स्कैनर आपके प्रोग्राम के अंदर चलता है, कोई कनेक्शन नहीं खोलता और तस्वीरें नहीं भेजता। नेटवर्क सिर्फ़ इंस्टॉल करते समय चाहिए।

**PDF के अंदर का QR कोड कैसे पढ़ें?**<br>पहले हर पेज को तस्वीर में बदलिए, जैसे `pdftoppm -r 200 -png file.pdf page` से, फिर उन तस्वीरों को पढ़िए।

**क्या यह व्यावसायिक प्रोडक्ट के लिए भी मुफ़्त है?**<br>हाँ। बस पैकेज के साथ आने वाले लाइसेंस के टेक्स्ट बनाए रखिए।

## QR Code AI

यह इंजन QR Code AI के लिए लिखा गया था। अभी कुछ स्कैन करना हो तो [ऑनलाइन QR कोड स्कैनर](https://qrcode-ai.com/hi-IN/%E0%A4%95%E0%A5%8D%E0%A4%AF%E0%A5%82%E0%A4%86%E0%A4%B0-%E0%A4%95%E0%A5%8B%E0%A4%A1-%E0%A4%B8%E0%A5%8D%E0%A4%95%E0%A5%88%E0%A4%A8%E0%A4%B0) या [ऑनलाइन बारकोड स्कैनर](https://qrcode-ai.com/hi-IN/%E0%A4%AC%E0%A4%BE%E0%A4%B0%E0%A4%95%E0%A5%8B%E0%A4%A1-%E0%A4%B8%E0%A5%8D%E0%A4%95%E0%A5%88%E0%A4%A8%E0%A4%B0) खोलिए। दोनों कैमरे, फ़ाइल या पेस्ट की गई तस्वीर से चलते हैं और अकाउंट नहीं चाहिए। iPhone और Android के लिए [QR कोड स्कैन करने वाला ऐप](https://qrcode-ai.com/hi-IN/%E0%A4%95%E0%A5%8D%E0%A4%AF%E0%A5%82%E0%A4%86%E0%A4%B0-%E0%A4%95%E0%A5%8B%E0%A4%A1-%E0%A4%B8%E0%A5%8D%E0%A4%95%E0%A5%88%E0%A4%A8%E0%A4%B0/app) और [बारकोड स्कैन करने वाला ऐप](https://qrcode-ai.com/hi-IN/%E0%A4%AC%E0%A4%BE%E0%A4%B0%E0%A4%95%E0%A5%8B%E0%A4%A1-%E0%A4%B8%E0%A5%8D%E0%A4%95%E0%A5%88%E0%A4%A8%E0%A4%B0/app) हैं। दोनों मुफ़्त हैं, इनमें विज्ञापन नहीं हैं और ये इंटरनेट के बिना भी चलते हैं।

यह प्रोजेक्ट कोड पढ़ता है, बनाता नहीं। इसके लिए आप अपने लोगो और रंगों के साथ [QR कोड बना सकते हैं](https://qrcode-ai.com/hi-IN/qr-code-generator), या EAN-13, UPC-A, Code 128 और Data Matrix के लिए [बारकोड जनरेटर](https://qrcode-ai.com/hi-IN/%E0%A4%AC%E0%A4%BE%E0%A4%B0%E0%A4%95%E0%A5%8B%E0%A4%A1-%E0%A4%9C%E0%A4%A8%E0%A4%B0%E0%A5%87%E0%A4%9F%E0%A4%B0) इस्तेमाल कर सकते हैं। हिंदी की गाइडें बताती हैं कि जो टूल आप पहले से इस्तेमाल करते हैं, उनमें [QR कोड पढ़ना](https://qrcode-ai.com/hi-IN/%E0%A4%95%E0%A5%8D%E0%A4%AF%E0%A5%82%E0%A4%86%E0%A4%B0-%E0%A4%95%E0%A5%8B%E0%A4%A1-%E0%A4%B8%E0%A5%8D%E0%A4%95%E0%A5%88%E0%A4%A8%E0%A4%B0/integrations) और [बारकोड पढ़ना](https://qrcode-ai.com/hi-IN/%E0%A4%AC%E0%A4%BE%E0%A4%B0%E0%A4%95%E0%A5%8B%E0%A4%A1-%E0%A4%B8%E0%A5%8D%E0%A4%95%E0%A5%88%E0%A4%A8%E0%A4%B0/integrations) कैसे जोड़ें। बाकी सब कुछ [qrcode-ai.com](https://qrcode-ai.com/hi-IN) पर है।

## दस्तावेज़, मदद और लाइसेंस

हिन्दी में एक छोटी गाइड भी है: [फ़ोटो से QR कोड या बारकोड पढ़ना](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/hi)।

विस्तृत दस्तावेज़ अंग्रेज़ी में हैं: [अभ्यास वाली गाइड](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), [`qrscan` कमांड](../api/cli.mdx), [Node.js](../api/node.mdx), [ब्राउज़र](../api/wasm.mdx), [Python](https://qrcode-barcode-scanner.readthedocs.io/en/latest/) और [Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/) के पेज, [रिपोर्ट का हर फ़ील्ड](../api/report.mdx) और [दूसरे स्कैनर से तुलना](../comparison.mdx)।

कोई कोड पढ़ा नहीं जा रहा? फ़ोटो और अपने संस्करण के साथ एक [इश्यू](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) खोलिए। सुरक्षा से जुड़ी कमी की सूचना [सुरक्षा नीति](../../SECURITY.md) के अनुसार दीजिए (अंग्रेज़ी में)।

प्रोजेक्ट का कोड [MIT लाइसेंस](../../LICENSE) के तहत है और इंजन वाले पैकेज `MIT AND Apache-2.0 AND ISC` के तहत। लाइसेंस के टेक्स्ट बनाए रखते हुए आप इन्हें इस्तेमाल कर सकते हैं, बदल सकते हैं और बाँट सकते हैं, पैसे लेकर बिकने वाले प्रोडक्ट में भी। [लाइसेंस गाइड](../../LICENSING.md) (अंग्रेज़ी में) हर पैकेज के बारे में बताती है।

<sub>भाषाओं और टूल के नाम और लोगो उनके मालिकों के हैं। यहाँ वे सिर्फ़ टूल की पहचान कराते हैं, उनका मतलब कोई साझेदारी नहीं है। तस्वीरों के ब्रांड, कार्यक्रम और दाम काल्पनिक हैं।</sub>
