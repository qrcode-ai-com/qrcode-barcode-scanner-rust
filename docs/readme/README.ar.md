<p align="center">
  <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <b>العربية</b>
</p>

<details align="center">
<summary>لغات أخرى</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/ar-AE">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-ar-dark.webp?v=c3f890c9fd0c">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-ar-light.webp?v=dd124a7bd541" alt="محرّك واحد مكتوب بلغة Rust يقرأ رمز QR على ملصق حفل، وباركود EAN-13 على علبة مشروب، ورمز Aztec على بطاقة صعود الطائرة، ويعمل مع Rust وNode.js والمتصفح وPython وGo وPHP وسطر الأوامر" width="100%">
    </picture>
  </a>
</p>

<div dir="rtl" lang="ar">

# قارئ الباركود ورمز QR مفتوح المصدر

قارئ الباركود ورمز QR هذا مفتوح المصدر، ويعمل على حاسوبك أو داخل برنامجك. أعطه صورة أو لقطة شاشة أو صورة من الكاميرا، فيعطيك نص كل رمز QR وكل باركود فيها، مع نوعه وموضعه. تستخدمه أمرًا باسم <span dir="ltr">`qrscan`</span> أو مكتبةً في JavaScript وPython وRust و<span dir="ltr">.NET</span> وGo وPHP وSwift وKotlin وFlutter. تتم القراءة على جهازك، ولا تُرسَل أي صورة إلى أي مكان.

<p dir="rtl">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases"><img src="https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&amp;label=&amp;color=6366f1" alt="الإصدار"></a>
  <a href="../../LICENSING.md"><img src="https://img.shields.io/badge/MIT-6366f1?style=flat-square&amp;label=" alt="رخصة MIT"></a>
</p>

[البداية السريعة](#البداية-السريعة) · [أمثلة](#أمثلة-من-الصور) · [التثبيت](#التثبيت) · [الكاميرا](#المسح-بالكاميرا) · [الأنواع](#الأنواع-التي-يقرؤها) · [الأخطاء](#أخطاء-شائعة) · [الأسئلة](#أسئلة-متكررة)

## فيم تستخدمه

- **الطرود والمخزون.** صورة واحدة للملصق تعطيك رقم الشحنة ورمز الصنف، من غير إعادة كتابة.
- **المنتجات على الرف.** رقم EAN-13 لأي منتج، أو رمز GS1 Data Matrix على العبوة مع رقم GTIN ورقم التشغيلة وتاريخ انتهاء الصلاحية.
- **التذاكر وبطاقات الصعود.** النص الموجود في رمز QR أو Aztec أو PDF417. أما صلاحية التذكرة فيقررها نظامك أنت.
- **الملصقات وقوائم الطعام والعبوات.** تأكد قبل الطباعة من أن رمز QR بشعاره وألوانه ما زال يُقرأ.
- **لقطات الشاشة.** استخرج الرابط من رمز QR الظاهر على شاشتك من غير أن تُخرج هاتفك.

## البداية السريعة

<p align="center">
  <a href="../assets/scenes/ar/parcel.jpg"><img src="../assets/scenes/ar/parcel.jpg" alt="طرد وردي بين حبات التمر وبراعم الورد، على ملصقه رمز QR أخضر داكن فوق خلفية ذهبية وتحته باركود طويل" width="100%"></a>
</p>

على ملصق طرد التمر وماء الورد هذا رمز QR واحد وباركود واحد. ثبّت <span dir="ltr">`qrscan`</span> عن طريق Homebrew على macOS أو Linux ([لنظام Windows والأنظمة الأخرى](#سطر-الأوامر))، ثم اقرأ الصورة:

<div dir="ltr">

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/ar/parcel.jpg
qrscan parcel.jpg --plain
```

</div>

عملية مسح واحدة تعطيك الرمزين معًا: الرابط من رمز QR ورمز الصنف من الباركود.

<div dir="ltr">

```text
qr_code	https://qrcode-ai.com/ar-AE
code128	STOCK-4827
```

</div>

هنا يكتب الخيار <span dir="ltr">`--plain`</span> سطرًا واحدًا لكل رمز، فيه نوعه ونصه. ومن دون <span dir="ltr">`--plain`</span> يكتب الأمر <span dir="ltr">`qrscan parcel.jpg`</span> التقرير كاملًا بصيغة JSON مع موضع كل رمز في الصورة، بينما يعرض <span dir="ltr">`qrscan parcel.jpg --pretty`</span> ملخصًا سهل القراءة.

هل تريد التجربة من غير تثبيت أي شيء؟ [صفحة التجربة](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/ar/) هذه تقرأ صورك داخل المتصفح بالمحرّك نفسه.

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/ar/videos/rust-read-qr-codes-barcodes-image/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="شاهد القارئ أثناء العمل" width="640"></a>
</p>

**[شاهد القارئ أثناء العمل](https://qrcode-ai-com.github.io/ar/videos/rust-read-qr-codes-barcodes-image/)**<br>
يدخل هذا الفيديو ببطء إلى قلب عملية مسح واحدة: المربعات والزوايا والحروف، وما يحدث حين يسقط عصير الكرز على الرمز. مع ترجمة عربية.<!-- /qrcode-ai-readme-film:v1 -->

## أمثلة من الصور

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/ar/market.jpg"><img src="../assets/scenes/ar/market.jpg" alt="طاولة سوق من الأعلى: رمان ونعناع وليمون وثلاثة ملصقات وإيصال، وعليها خمسة رموز مطبوعة" width="100%"></a>
      <p><b>عدة رموز دفعة واحدة</b><br>ثلاثة ملصقات وإيصال شراء، خمسة رموز من خمسة أنواع:</p>
      <p>رمز QR: <span dir="ltr"><code>https://qrcode-ai.com/ar-AE</code></span><br>EAN-13: <span dir="ltr"><code>2400612002405</code></span><br>Data Matrix: <span dir="ltr"><code>SANDUQ-07</code></span><br>Code 128: <span dir="ltr"><code>48120612</code></span><br>Aztec: <span dir="ltr"><code>AED 61.00</code></span>، أي «61 درهمًا»</p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="ملصق باهت على جدار بنفسجي، لم يبقَ من رمز QR فيه سوى لون ليلكي فاتح على خلفية كريمية" width="100%"></a>
      <p><b>رمز باهت</b><br>بقي هذا الملصق أشهرًا تحت الشمس فبهت حبره. ما زال رمز QR يُقرأ، لكن درجته نزلت إلى 55 من 100. وكانت 92 حين كان الملصق <a href="../assets/samples/poster-clear.jpg">جديدًا</a>.</p>
      <p>رمز QR: <span dir="ltr"><code>https://qrcode-ai.com</code></span></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="علبة صودا بالبرتقال الأحمر عليها رسم ثعلب، وعلى جانبها باركود واضح الطباعة" width="100%"></a>
      <p><b>باركود واضح</b><br>علبة صودا بالبرتقال الأحمر كما تمر عند صندوق الدفع. يقرأ الماسح الأرقام الثلاثة عشر كلها:</p>
      <p>رقم EAN-13: <span dir="ltr"><code>2400482700159</code></span></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="فنجان قهوة وكرواسون على طاولة مقهى مشمسة، ولا يظهر أي رمز في الصورة" width="100%"></a>
      <p><b>لا يوجد رمز</b><br>قهوة وكرواسون ولا شيء يُقرأ. تكون القائمة <span dir="ltr"><code>detections</code></span> فارغة وينتهي <span dir="ltr"><code>qrscan</code></span> برمز الخروج <span dir="ltr"><code>1</code></span>. هذا جواب وليس عطلًا.</p>
    </td>
  </tr>
</table>

لقراءة صورة السوق بنفسك، ألغِ حد الوقت بالخيار <span dir="ltr">`--budget-ms 0`</span>:

<div dir="ltr">

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/ar/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

</div>

تجد [صور الاختبار](../assets/scenes/README.md) الثماني والنص الدقيق لكل رمز فيها في المستودع (بالإنجليزية).

## التثبيت

تستخدم كل الحزم المحرّك نفسه، ويأتي التقرير بالبنية نفسها في كل مكان. الإصدار المتاح الآن هو 0.16.0. ومعظم صفحات الحزم ومتاجر الإضافات بالإنجليزية.

### سطر الأوامر

على macOS وLinux تثبّت الأمر من [مستودع Homebrew](https://github.com/qrcode-ai-com/homebrew-tap) بكتابة <span dir="ltr">`brew install qrcode-ai-com/tap/qrscan`</span>. وعلى Windows استخدم [مستودع Scoop](https://github.com/qrcode-ai-com/scoop-bucket):

<div dir="ltr">

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

</div>

توجد أيضًا حزم لأنظمة Debian وUbuntu وFedora وArch Linux وNix وTermux. تجد أمر كل نظام في [صفحة التثبيت](https://qrcode-ai-com.github.io/ar/install-barcode-scanner/).

### لغة JavaScript

توجد حزمة [لبيئة Node.js](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) وحزمة أخرى [للمتصفح](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm) تعمل بتقنية WebAssembly:

<div dir="ltr">

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

</div>

<div dir="ltr">

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

</div>

هكذا تقرأ صورة الطرد باستخدام Node.js:

<div dir="ltr">

```js
// scan.mjs
import { readFile } from "node:fs/promises";
import { scan } from "@qrcode-ai-com/qrcode-barcode-scanner";

const report = await scan(await readFile("parcel.jpg"), { profile: "fast" });
for (const detection of report.detections) {
  console.log(detection.symbology, detection.content.text);
}
```

</div>

<div dir="ltr">

```sh
node scan.mjs
```

</div>

في صفحة الويب، <span dir="ltr">`file`</span> هو الملف الذي يختاره الزائر، ولا يغادر هذا الملف متصفحه:

<div dir="ltr">

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

</div>

### لغة Python

ثبّت [الحزمة من PyPI](https://pypi.org/project/qrcode-barcode-scanner/) بالأمر <span dir="ltr">`pip`</span>:

<div dir="ltr">

```sh
pip install qrcode-barcode-scanner
```

</div>

<div dir="ltr">

```python
# scan.py
from pathlib import Path
import qrcode_barcode_scanner as qr

report = qr.scan(Path("parcel.jpg").read_bytes(), "fast")
for detection in report["detections"]:
    print(detection["symbology"], detection["content"]["text"])
```

</div>

<div dir="ltr">

```sh
python scan.py
```

</div>

### لغة Rust

المحرّك نفسه [مكتبة على crates.io](https://crates.io/crates/qrcode-barcode-scanner):

<div dir="ltr">

```sh
cargo init --name first-scan
cargo add qrcode-barcode-scanner
```

</div>

<div dir="ltr">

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

</div>

<div dir="ltr">

```sh
cargo run --release
```

</div>

### حاوية Docker

تقرأ [الصورة العامة للحاوية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) صورةً من المجلد الحالي من غير شبكة، على Linux بمعالجات AMD64 وARM64:

<div dir="ltr">

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

</div>

### تطبيقات الهاتف واللغات الأخرى

| المنصة | التثبيت |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | <span dir="ltr">`flutter pub add qr_barcode_scanner`</span> |
| Android بلغة Kotlin<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | <span dir="ltr">`implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")`</span> |
| iOS وmacOS بلغة Swift<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | <span dir="ltr">`.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")`</span> |
| <span dir="ltr">C#</span> و<span dir="ltr">.NET</span><br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | <span dir="ltr">`dotnet add package QRCodeAI.QRCodeBarcodeScanner`</span> |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | <span dir="ltr">`go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest`</span> |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | <span dir="ltr">`composer require qrcode-ai-com/qrcode-barcode-scanner`</span> |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | <span dir="ltr">`gem install qrcode-barcode-scanner`</span> |

تستدعي حزمتا Go وPHP الأمر <span dir="ltr">`qrscan`</span>، لذلك ثبّته أولًا. في Android أضف المستودع <span dir="ltr">`https://jitpack.io`</span> إلى Gradle. أما حزم Flutter وAndroid وiOS فيبيّن [دليل اختيار الحزمة](../guides/choosing-a-surface.mdx) (بالإنجليزية) الأنظمة التي جُرّبت عليها كل واحدة.

وإذا أردت البدء من لغة البرمجة التي تستخدمها، فستجد في الصفحتين العربيتين عن [حزمة SDK لمسح رمز QR](https://qrcode-ai.com/ar-AE/%D9%85%D8%A7%D8%B3%D8%AD-%D8%B1%D9%85%D8%B2-qr/sdk) و[حزمة SDK لمسح الباركود](https://qrcode-ai.com/ar-AE/%D9%85%D8%A7%D8%B3%D8%AD-%D8%A7%D9%84%D8%A8%D8%A7%D8%B1%D9%83%D9%88%D8%AF/sdk) شرحًا لكل لغة ومثالًا أول من الكود.

### المحررات والمتصفح والأتمتة

| أين | ماذا تفعل به |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner)، ومتجر [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) للمحررات المشابهة | انقر بالزر الأيمن على صورة في مشروعك فيظهر نص كل رمز فيها<br><span dir="ltr">`code --install-extension qrcode-ai-com.qrcode-barcode-scanner`</span> |
| [Firefox](https://addons.mozilla.org/ar/firefox/addon/qr-code-barcode-scanner/) (بالإنجليزية)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | اقرأ رمز QR أو باركود من صفحة ويب أو لقطة شاشة أو ملف |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | أدرج في ملاحظتك نصوص الرموز الموجودة في صورة من خزنتك |
| [WordPress](https://ar.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | أضف الماسح إلى صفحة في موقعك بواسطة مكوّن أو كود قصير |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | أضف وحدة الماسح إلى صفحات موقعك |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | أوقف النشر إذا غاب رمز منتظر عن صورة في المستودع |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | اقرأ الصور في سير عمل على خادمك الخاص. التثبيت من قائمة community nodes:<br><span dir="ltr">`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner`</span> |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | اقرأ الصور التي تمر عبر التدفق<br><span dir="ltr">`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner`</span> |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | انقر بالزر الأيمن على صورة موجودة بجانب دفاترك<br><span dir="ltr">`python -m pip install jupyterlab-qrcode-barcode-scanner`</span> |
| [وكلاء البرمجة](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | اطلب من وكيل ذكاء اصطناعي قراءة رموز صورة في مشروعك عبر خادم MCP<br><span dir="ltr">`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner`</span> |

تعرض [القائمة الكاملة](../../distribution/README.md) (بالإنجليزية) حالة كل حزمة وكل إضافة.

## المسح بالكاميرا

في صفحة الويب تفتح حزمة WebAssembly الكاميرا، وتختار الكاميرا الخلفية في الهاتف، ثم تقرأ الصورة إطارًا بعد إطار:

<div dir="ltr">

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

</div>

الدالتان <span dir="ltr">`showCodes`</span> و<span dir="ltr">`showMessage`</span> تكتبهما أنت. لا يفتح المتصفح الكاميرا إلا في صفحة HTTPS أو على <span dir="ltr">`localhost`</span>، وبعد أن يوافق الزائر، والرابط المقروء لا يُفتح تلقائيًا أبدًا. ويشرح [دليل المتصفح](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (بالإنجليزية) أيضًا كيف ترسم إطارًا حول كل رمز في الصورة.

## فحص جودة رمز QR

قد يُقرأ رمز QR على الشاشة ثم لا يُقرأ حين يُطبع صغيرًا. يختبر الوضع <span dir="ltr">`full`</span> الحجم والضبابية والتباين والمنظور والدوران والإضاءة والهامش الأبيض واحتياطي تصحيح الأخطاء، ثم يعطيك درجة من 0 إلى 100 مع نصائح. وفي السكربت ينجح هذا السطر فقط إذا نال الملصق 70 على الأقل:

<div dir="ltr">

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

</div>

| الوضع | متى تختاره |
|---|---|
| <span dir="ltr">`full`</span> | الوضع الافتراضي: أدق بحث مع درجة للجودة |
| <span dir="ltr">`fast`</span> | جواب أسرع مع الصور الواضحة |
| <span dir="ltr">`frame`</span> | صور الكاميرا، من غير درجة |

تستند هذه القياسات إلى معيار ISO 15415 ولا تغني عن شهادة معتمدة. وتجد شرح [طريقة حساب الدرجة](../SCORING.md) بالإنجليزية.

## الأنواع التي يقرؤها

| المجموعة | الأنواع |
|---|---|
| رموز QR | رمز QR العادي وMicro QR وMicro QR المستطيل (rMQR) |
| رموز أخرى ثنائية الأبعاد | Data Matrix, Aztec, PDF417, MaxiCode |
| تجارة التجزئة | EAN-13, EAN-8, UPC-A, UPC-E |
| أنواع باركود أخرى | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

قد يفوت الماسحَ رمز Aztec بعيد عن وسط الصورة، أو رمز Aztec أو PDF417 شديد الميل. لا تعرف اسم الرمز الذي أمامك؟ يعرض الدليل [كل نوع على غرض حقيقي](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) (بالإنجليزية).

## أخطاء شائعة

| ما يظهر لك | السبب | الحل |
|---|---|---|
| <span dir="ltr">`unsupported or corrupt image`</span><br><span dir="ltr">`QRS-001`</span> | الملف بصيغة PDF أو صورة HEIC أو صفحة ويب محفوظة باسم <span dir="ltr">`.png`</span> | حوّله إلى PNG أو JPEG أو WebP أو GIF |
| <span dir="ltr">`exceeds limit`</span><br><span dir="ltr">`QRS-002`</span> أو <span dir="ltr">`QRS-003`</span> | أحد أضلاع الصورة أطول من 10,000 بكسل، أو مجموعها أكثر من 64 مليون بكسل | صغّر الصورة، أو ارفع الحد للملفات التي تثق بها |
| <span dir="ltr">`buffer length … does not match expected …`</span><br><span dir="ltr">`QRS-004`</span> | صورة الكاميرا ليست بصيغة RGBA | أرسل <span dir="ltr">`width * height * 4`</span> بايت بالضبط وبترتيب RGBA |
| <span dir="ltr">``unknown symbology `qrcode` ``</span><br><span dir="ltr">`QRS-006`</span> | يجب أن تطابق أسماء الأنواع ما يظهر في التقرير | اكتب <span dir="ltr">`qr_code`</span>. تذكر رسالة الخطأ كل الأسماء |
| رموز ناقصة وقيمة <span dir="ltr">`trace.budget_exhausted`</span> هي <span dir="ltr">`true`</span> | أوقف حدُّ الوقت البحثَ | امنحه وقتًا أطول: <span dir="ltr">`--budget-ms 0`</span>، أو <span dir="ltr">`budgetMs: 0`</span> في JavaScript، أو <span dir="ltr">`budget_ms=0`</span> في Python |

## أسئلة متكررة

**أرى الرمز بعيني، فلماذا لا يجده الماسح؟**<br>غالبًا لأن الرمز صغير جدًا أو ضبابي أو مقصوص أو مطبوع من غير هامش أبيض. أعد التصوير من مسافة أقرب وبزاوية مستقيمة، ثم جرّب مع <span dir="ltr">`--budget-ms 0`</span>. ثمانية أسباب بالصور: [لماذا لا يقرأ الهاتف رمز QR](https://qrcode-ai-com.github.io/ar/qr-code-not-scanning/).

**هل يقرأ عدة رموز في صورة واحدة؟**<br>نعم. تبحث عملية المسح الواحدة عن كل الأنواع وتعطيك كل رمز مع موضعه. وإن كنت تنتظر أنواعًا محددة فاذكر أسماءها: <span dir="ltr">`--formats ean13,code128`</span>.

**وماذا عن رمز QR تالف أو مغطى بشعار؟**<br>يُقرأ في الغالب، لأن تصحيح الأخطاء يعوّض الجزء الناقص. لكن إذا كان الجزء المغطى كبيرًا جدًا فلن يستعيد أي قارئ النص.

**هل تُرسَل صوري إلى الإنترنت؟**<br>لا. يعمل الماسح داخل برنامجك، ولا يفتح أي اتصال، ولا يرسل أي صورة. لا تحتاج إلى الشبكة إلا عند التثبيت.

**كيف أقرأ رمز QR داخل ملف PDF؟**<br>حوّل كل صفحة إلى صورة أولًا، مثلًا بالأمر <span dir="ltr">`pdftoppm -r 200 -png file.pdf page`</span>، ثم اقرأ الصور.

**هل هو مجاني حتى في منتج تجاري؟**<br>نعم. يكفي أن تُبقي نصوص الرخصة المرفقة بالحزمة.

## موقع QR Code AI

كُتب هذا المحرّك من أجل QR Code AI. إذا أردت المسح الآن فافتح [ماسح رمز QR أونلاين](https://qrcode-ai.com/ar-AE/%D9%85%D8%A7%D8%B3%D8%AD-%D8%B1%D9%85%D8%B2-qr) أو [ماسح الباركود أونلاين](https://qrcode-ai.com/ar-AE/%D9%85%D8%A7%D8%B3%D8%AD-%D8%A7%D9%84%D8%A8%D8%A7%D8%B1%D9%83%D9%88%D8%AF). يعمل كلاهما بالكاميرا أو بملف أو بصورة ملصقة، من غير حساب. وعلى iPhone وAndroid يوجد [تطبيق قارئ رمز QR](https://qrcode-ai.com/ar-AE/%D9%85%D8%A7%D8%B3%D8%AD-%D8%B1%D9%85%D8%B2-qr/app) و[تطبيق قارئ الباركود](https://qrcode-ai.com/ar-AE/%D9%85%D8%A7%D8%B3%D8%AD-%D8%A7%D9%84%D8%A8%D8%A7%D8%B1%D9%83%D9%88%D8%AF/app)، وهما مجانيان وبلا إعلانات ويعملان من غير إنترنت.

هذا المشروع يقرأ الرموز ولا ينشئها. لذلك يمكنك [إنشاء رمز QR](https://qrcode-ai.com/ar-AE/%D8%A7%D9%86%D8%B4%D8%A7%D8%A1-%D8%A8%D8%A7%D8%B1%D9%83%D9%88%D8%AF) بشعارك وألوانك، أو [عمل باركود](https://qrcode-ai.com/ar-AE/%D9%85%D9%88%D9%84%D8%AF-%D8%A8%D8%A7%D8%B1%D9%83%D9%88%D8%AF-%D9%84%D9%84%D9%85%D9%86%D8%AA%D8%AC%D8%A7%D8%AA) من نوع EAN-13 أو UPC-A أو Code 128 أو Data Matrix. وتشرح الأدلة العربية كيف تضيف [قراءة رموز QR](https://qrcode-ai.com/ar-AE/%D9%85%D8%A7%D8%B3%D8%AD-%D8%B1%D9%85%D8%B2-qr/integrations) و[قراءة الباركود](https://qrcode-ai.com/ar-AE/%D9%85%D8%A7%D8%B3%D8%AD-%D8%A7%D9%84%D8%A8%D8%A7%D8%B1%D9%83%D9%88%D8%AF/integrations) إلى البرامج التي تستخدمها. وكل ما عدا ذلك على [qrcode-ai.com](https://qrcode-ai.com/ar-AE).

## التوثيق والمساعدة والرخصة

يوجد أيضًا دليل قصير بالعربية: [قراءة رمز QR أو الباركود من صورة](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/ar).

التوثيق المفصّل بالإنجليزية: [الدليل والدروس العملية](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner)، و[الأمر `qrscan`](../api/cli.mdx)، وصفحات [Node.js](../api/node.mdx) و[المتصفح](../api/wasm.mdx) و[Python](https://qrcode-barcode-scanner.readthedocs.io/en/latest/) و[Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/)، و[كل حقول التقرير](../api/report.mdx)، و[المقارنة بقارئات أخرى](../comparison.mdx).

لديك رمز لا يُقرأ؟ افتح [بلاغًا](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) وأرفق الصورة والإصدار الذي تستخدمه. وأبلغ عن الثغرات الأمنية وفق [سياسة الأمان](../../SECURITY.md) (بالإنجليزية).

يخضع مصدر المشروع [لرخصة MIT](../../LICENSE)، وتخضع الحزم التي تحوي المحرّك للرخصة <span dir="ltr">`MIT AND Apache-2.0 AND ISC`</span>. يحق لك استخدامها وتعديلها وإعادة توزيعها، حتى في منتجات مدفوعة، ما دمت تُبقي نصوص الرخصة. ويشرح [دليل التراخيص](../../LICENSING.md) (بالإنجليزية) كل حزمة.

<sub>أسماء اللغات والأدوات وشعاراتها ملك لأصحابها، وهي هنا للدلالة على الأداة فقط ولا تعني وجود شراكة. والعلامات والحفل والأسعار الظاهرة في الصور من نسج الخيال.</sub>

</div>
