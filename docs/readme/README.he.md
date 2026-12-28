<p align="center">
  <b>עברית</b>&nbsp;· <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>שפות נוספות</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/he-IL">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-he-dark.webp?v=5b1227e7f582">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-he-light.webp?v=cccff72d75a3" alt="מנוע אחד שנכתב ב־Rust קורא קוד QR מכרזה של הופעה, ברקוד EAN-13 מפחית משקה וקוד Aztec מכרטיס עלייה למטוס, עבור Rust, ‏Node.js, הדפדפן, Python, ‏Go, ‏PHP ושורת הפקודה" width="100%">
    </picture>
  </a>
</p>

<div dir="rtl" lang="he">

# סורק ברקוד ו־QR בקוד פתוח

זהו סורק ברקוד בקוד פתוח, שקורא גם קודי QR ורץ במחשב שלכם או בתוך התוכנה שלכם. נותנים לו תמונה, צילום מסך או פריים מהמצלמה, ומקבלים את הטקסט, הסוג והמיקום של כל קוד QR וכל ברקוד בתמונה. אפשר להשתמש בו כפקודה <span dir="ltr">`qrscan`</span> או כספרייה ל־JavaScript, ‏Python, ‏Rust, ‏<span dir="ltr">.NET</span>, ‏Go, ‏PHP, ‏Swift, ‏Kotlin ו־Flutter. הקריאה מתבצעת במכשיר שלכם, ושום תמונה לא נשלחת לשום מקום.

<p dir="rtl">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases"><img src="https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&amp;label=&amp;color=6366f1" alt="גרסה"></a>
  <a href="../../LICENSING.md"><img src="https://img.shields.io/badge/MIT-6366f1?style=flat-square&amp;label=" alt="רישיון MIT"></a>
</p>

[התחלה מהירה](#התחלה-מהירה) · [דוגמאות](#דוגמאות-בתמונות) · [התקנה](#התקנה) · [מצלמה](#סריקה-במצלמה) · [סוגי קודים](#סוגי-הקודים-הנתמכים) · [שגיאות](#שגיאות-נפוצות) · [שאלות](#שאלות-נפוצות)

## למה זה טוב

- **חבילות ומלאי.** צילום אחד של התווית נותן את מספר החבילה ואת מספר הפריט. אין צורך להקליד שוב.
- **מוצרים על המדף.** מספר EAN-13 של מוצר, או קוד GS1 Data Matrix על אריזה עם מספר GTIN, מספר אצווה ותאריך תפוגה.
- **כרטיסים וכרטיסי עלייה למטוס.** הטקסט שבקודי QR, ‏Aztec ו־PDF417. אם הכרטיס בתוקף, את זה כבר מחליטה המערכת שלכם.
- **כרזות, תפריטים ואריזות.** בודקים לפני ההדפסה שקוד QR עם לוגו וצבעים עדיין נקרא.
- **צילומי מסך.** מוציאים את הקישור מקוד QR שמופיע על המסך, בלי לשלוף את הטלפון.

## התחלה מהירה

<p align="center">
  <a href="../assets/scenes/he/parcel.jpg"><img src="../assets/scenes/he/parcel.jpg" alt="חבילה כחולה כהה בין קלמנטינות ושקדים. על התווית שלה קוד QR סגול כהה על רקע ורוד, ומתחתיו ברקוד ארוך" width="100%"></a>
</p>

על התווית של חבילת הקלמנטינות הזו יש קוד QR אחד וברקוד אחד. התקינו את <span dir="ltr">`qrscan`</span> באמצעות Homebrew ב־macOS או ב־Linux‏ ([Windows ומערכות אחרות](#שורת-הפקודה)), ואז קראו את התמונה:

<div dir="ltr">

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/he/parcel.jpg
qrscan parcel.jpg --plain
```

</div>

סריקה אחת מחזירה את שני הקודים: הקישור מקוד ה־QR ומספר הפריט מהברקוד.

<div dir="ltr">

```text
qr_code	https://qrcode-ai.com/he-IL
code128	STOCK-4827
```

</div>

כאן האפשרות <span dir="ltr">`--plain`</span> כותבת שורה אחת לכל קוד, עם הסוג והטקסט שלו. בלי <span dir="ltr">`--plain`</span>, הפקודה <span dir="ltr">`qrscan parcel.jpg`</span> כותבת את הדוח המלא בפורמט JSON, כולל המיקום של כל קוד בתמונה, והפקודה <span dir="ltr">`qrscan parcel.jpg --pretty`</span> מציגה סיכום קצר ונוח לקריאה.

רוצים לנסות בלי להתקין? [דף ההדגמה](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/he/) הזה קורא את התמונות שלכם בתוך הדפדפן, עם אותו מנוע.

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/he/videos/rust-read-qr-codes-barcodes-image/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="כך הסורק עובד" width="640"></a>
</p>

**[כך הסורק עובד](https://qrcode-ai-com.github.io/he/videos/rust-read-qr-codes-barcodes-image/)**<br>
הסרטון נכנס לאט לתוך סריקה אחת: הריבועים, הפינות, האותיות, ומה קורה כשמיץ דובדבנים נופל על הקוד. עם כתוביות בעברית.<!-- /qrcode-ai-readme-film:v1 -->

## דוגמאות בתמונות

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/he/market.jpg"><img src="../assets/scenes/he/market.jpg" alt="שולחן בשוק במבט מלמעלה: תפוזים, נענע, עגבניות שרי, שלוש תוויות וקבלה, ועליהם חמישה קודים מודפסים" width="100%"></a>
      <p><b>כמה קודים בבת אחת</b><br>שלוש תוויות וקבלה, חמישה קודים, חמישה סוגים:</p>
      <p>קוד QR: <span dir="ltr"><code>https://qrcode-ai.com/he-IL</code></span><br>EAN-13: <span dir="ltr"><code>2400612002405</code></span><br>Data Matrix: <span dir="ltr"><code>ARGAZ-07</code></span><br>Code 128: <span dir="ltr"><code>48120612</code></span><br>Aztec: <span dir="ltr"><code>ILS 70</code></span>, כלומר 70 שקלים</p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="כרזה דהויה על קיר סגול: מקוד ה־QR נשאר רק סגול בהיר על רקע קרם" width="100%"></a>
      <p><b>קוד דהוי</b><br>הכרזה הזו הייתה חודשים בשמש והצבע דהה. קוד ה־QR עדיין נקרא, אבל הציון שלו ירד ל־55 מתוך 100. כשהכרזה <a href="../assets/samples/poster-clear.jpg">הייתה חדשה</a> הציון היה 92.</p>
      <p>קוד QR: <span dir="ltr"><code>https://qrcode-ai.com</code></span></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="פחית משקה בטעם תפוז דם עם ציור של שועל, ובצידה ברקוד מודפס היטב" width="100%"></a>
      <p><b>ברקוד ברור</b><br>פחית משקה, בדיוק כמו בקופה. הסורק קורא את כל שלוש עשרה הספרות:</p>
      <p>EAN-13: <span dir="ltr"><code>2400482700159</code></span></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="כוס קפה וקרואסון על שולחן בית קפה שטוף שמש, בלי שום קוד בתמונה" width="100%"></a>
      <p><b>אין קוד</b><br>קפה, קרואסון ואין מה לסרוק. הרשימה <span dir="ltr"><code>detections</code></span> ריקה, והפקודה <span dir="ltr"><code>qrscan</code></span> מסתיימת בקוד יציאה <span dir="ltr"><code>1</code></span>. זו תשובה, לא תקלה.</p>
    </td>
  </tr>
</table>

כדי לקרוא בעצמכם את התמונה מהשוק, בטלו את מגבלת הזמן עם <span dir="ltr">`--budget-ms 0`</span>:

<div dir="ltr">

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/he/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

</div>

שמונה [תמונות הדוגמה](../assets/scenes/README.md) והטקסט המדויק של כל קוד נמצאים במאגר (באנגלית).

## התקנה

כל החבילות משתמשות באותו מנוע, ומבנה הדוח זהה בכולן. הגרסה הזמינה היא 0.16.0. דפי החבילות וחנויות התוספים הם ברובם באנגלית.

### שורת הפקודה

ב־macOS וב־Linux מתקינים את הפקודה מתוך [מאגר Homebrew](https://github.com/qrcode-ai-com/homebrew-tap) עם <span dir="ltr">`brew install qrcode-ai-com/tap/qrscan`</span>. ב־Windows משתמשים [במאגר Scoop](https://github.com/qrcode-ai-com/scoop-bucket):

<div dir="ltr">

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

</div>

יש גם חבילות ל־Debian, ‏Ubuntu, ‏Fedora, ‏Arch Linux, ‏Nix ו־Termux. הפקודה לכל מערכת מופיעה [בדף ההתקנה](https://qrcode-ai-com.github.io/he/install-barcode-scanner/).

### שפת JavaScript

יש חבילה אחת [ל־Node.js](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) וחבילה נוספת [לדפדפן](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm), המבוססת על WebAssembly:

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

כך קוראים את תמונת החבילה ב־Node.js:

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

בדף אינטרנט, <span dir="ltr">`file`</span> הוא הקובץ שהמבקר בוחר. הקובץ לא יוצא מהדפדפן שלו:

<div dir="ltr">

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

</div>

### שפת Python

את [החבילה מ־PyPI](https://pypi.org/project/qrcode-barcode-scanner/) מתקינים עם <span dir="ltr">`pip`</span>:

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

### שפת Rust

המנוע עצמו הוא [ספרייה ב־crates.io](https://crates.io/crates/qrcode-barcode-scanner):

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

### קונטיינר Docker

[ה־image הציבורי](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) קורא תמונה מהתיקייה הנוכחית בלי רשת, ב־Linux על מעבדי AMD64 ו־ARM64:

<div dir="ltr">

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

</div>

### אפליקציות לנייד ושפות נוספות

| פלטפורמה | התקנה |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | <span dir="ltr">`flutter pub add qr_barcode_scanner`</span> |
| אנדרואיד, בשפת Kotlin<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | <span dir="ltr">`implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")`</span> |
| מערכות iOS ו־macOS, בשפת Swift<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | <span dir="ltr">`.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")`</span> |
| <span dir="ltr">C#</span> ו־<span dir="ltr">.NET</span><br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | <span dir="ltr">`dotnet add package QRCodeAI.QRCodeBarcodeScanner`</span> |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | <span dir="ltr">`go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest`</span> |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | <span dir="ltr">`composer require qrcode-ai-com/qrcode-barcode-scanner`</span> |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | <span dir="ltr">`gem install qrcode-barcode-scanner`</span> |

החבילות ל־Go ול־PHP מפעילות את הפקודה <span dir="ltr">`qrscan`</span>, ולכן התקינו אותה קודם. באנדרואיד הוסיפו ל־Gradle את המאגר <span dir="ltr">`https://jitpack.io`</span>. באילו מערכות נבדקו החבילות ל־Flutter, לאנדרואיד ול־iOS? הפירוט נמצא [במדריך לבחירת חבילה](../guides/choosing-a-surface.mdx) (באנגלית).

מעדיפים להתחיל משפת התכנות שלכם? הדפים בעברית על [SDK לסריקת קודי QR](https://qrcode-ai.com/he-IL/sorek-qr-code/sdk) ועל [SDK לסריקת ברקודים](https://qrcode-ai.com/he-IL/sorek-barkod/sdk) מציגים כל חבילה עם דוגמת קוד ראשונה.

### עורכי קוד, דפדפן ואוטומציה

| איפה | מה אפשר לעשות |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner), ולעורכים דומים [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) | לחיצה ימנית על תמונה בפרויקט מציגה את הטקסט של כל קוד<br><span dir="ltr">`code --install-extension qrcode-ai-com.qrcode-barcode-scanner`</span> |
| [Firefox](https://addons.mozilla.org/he/firefox/addon/qr-code-barcode-scanner/)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | קריאת קוד QR או ברקוד מדף אינטרנט, מצילום מסך או מקובץ |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | הוספת הטקסט מהקודים שבתמונה בכספת שלכם ישירות לפתק |
| [WordPress](https://he.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | סורק בדף באתר שלכם, עם בלוק או שורטקוד |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | מודול סורק בדפי האתר |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | עצירת הפרסום של גרסה כשקוד שציפיתם לו חסר בתמונה במאגר |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | קריאת תמונות בתהליך עבודה בשרת שלכם. מתקינים מתפריט community nodes:<br><span dir="ltr">`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner`</span> |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | קריאת התמונות שעוברות בתהליך<br><span dir="ltr">`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner`</span> |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | לחיצה ימנית על תמונה שנמצאת ליד המחברות שלכם<br><span dir="ltr">`python -m pip install jupyterlab-qrcode-barcode-scanner`</span> |
| [סוכני תכנות](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | סוכן בינה מלאכותית קורא את הקודים בתמונה מהפרויקט דרך שרת MCP<br><span dir="ltr">`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner`</span> |

[הרשימה המלאה](../../distribution/README.md) (באנגלית) מציגה את המצב של כל חבילה וכל תוסף.

## סריקה במצלמה

בדף אינטרנט, חבילת WebAssembly פותחת את המצלמה, בוחרת בטלפון את המצלמה האחורית וקוראת פריים אחר פריים:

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

את הפונקציות <span dir="ltr">`showCodes`</span> ו־<span dir="ltr">`showMessage`</span> אתם כותבים. הדפדפן פותח את המצלמה רק בדף HTTPS או ב־<span dir="ltr">`localhost`</span>, ורק אחרי שהמבקר אישר. קישור שנקרא לעולם לא נפתח מעצמו. [המדריך לדפדפן](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (באנגלית) מראה גם איך לצייר מסגרת סביב כל קוד בתמונה.

## בדיקת איכות של קוד QR

קוד QR יכול להיקרא על המסך ולהפסיק להיקרא כשמדפיסים אותו קטן. הפרופיל <span dir="ltr">`full`</span> בודק גודל, טשטוש, ניגודיות, פרספקטיבה, סיבוב, תאורה, שוליים לבנים ואת הרזרבה של תיקון השגיאות. מקבלים ציון מ־0 עד 100 ועצות לשיפור. בסקריפט, השורה הזו מצליחה רק אם הכרזה מקבלת לפחות 70:

<div dir="ltr">

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

</div>

| פרופיל | מתי לבחור בו |
|---|---|
| <span dir="ltr">`full`</span> | ברירת המחדל: החיפוש היסודי ביותר, עם ציון איכות |
| <span dir="ltr">`fast`</span> | תשובה מהירה יותר לתמונות חדות |
| <span dir="ltr">`frame`</span> | תמונות מהמצלמה, בלי ציון |

המדידות מבוססות על העקרונות של תקן ISO 15415 ואינן תחליף להסמכה. [אופן חישוב הציון](../SCORING.md) מוסבר באנגלית.

## סוגי הקודים הנתמכים

| קבוצה | סוגים |
|---|---|
| קודי QR | קוד QR רגיל, Micro QR ו־Micro QR מלבני (rMQR) |
| קודים דו־ממדיים נוספים | Data Matrix, Aztec, PDF417, MaxiCode |
| קמעונאות | EAN-13, EAN-8, UPC-A, UPC-E |
| ברקודים נוספים | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

קוד Aztec שאינו במרכז התמונה, או קוד Aztec או PDF417 בהטיה חזקה, עלולים להתפספס. לא יודעים איך קוראים לקוד שמולכם? המדריך מציג [כל סוג על חפץ אמיתי](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) (באנגלית).

## שגיאות נפוצות

| מה רואים | למה | מה עושים |
|---|---|---|
| <span dir="ltr">`unsupported or corrupt image`</span><br><span dir="ltr">`QRS-001`</span> | הקובץ הוא PDF, תמונת HEIC או דף אינטרנט שנשמר בשם <span dir="ltr">`.png`</span> | המירו אותו ל־PNG, ‏JPEG, ‏WebP או GIF |
| <span dir="ltr">`exceeds limit`</span><br><span dir="ltr">`QRS-002`</span> או <span dir="ltr">`QRS-003`</span> | אחת מצלעות התמונה ארוכה מ־10,000 פיקסלים, או שבתמונה כולה יש יותר מ־64 מיליון פיקסלים | הקטינו את התמונה, או העלו את המגבלה לקבצים שאתם סומכים עליהם |
| <span dir="ltr">`buffer length … does not match expected …`</span><br><span dir="ltr">`QRS-004`</span> | התמונה מהמצלמה אינה בפורמט RGBA | שלחו בדיוק <span dir="ltr">`width * height * 4`</span> בתים, בסדר RGBA |
| <span dir="ltr">``unknown symbology `qrcode` ``</span><br><span dir="ltr">`QRS-006`</span> | שמות הסוגים צריכים להיות כמו בדוח | כתבו <span dir="ltr">`qr_code`</span>. הודעת השגיאה מפרטת את כל השמות |
| חסרים קודים, והערך של <span dir="ltr">`trace.budget_exhausted`</span> הוא <span dir="ltr">`true`</span> | מגבלת הזמן עצרה את החיפוש | תנו לו יותר זמן: <span dir="ltr">`--budget-ms 0`</span>, ב־JavaScript‏ <span dir="ltr">`budgetMs: 0`</span>, ב־Python‏ <span dir="ltr">`budget_ms=0`</span> |

## שאלות נפוצות

**אני רואה את הקוד, אז למה הסורק לא מוצא אותו?**<br>בדרך כלל הקוד קטן מדי, מטושטש, חתוך או מודפס בלי שוליים לבנים. צלמו שוב מקרוב ובדיוק מלפנים, ונסו עם <span dir="ltr">`--budget-ms 0`</span>. שמונה סיבות עם תמונות: [למה הטלפון לא סורק קוד QR](https://qrcode-ai-com.github.io/he/qr-code-not-scanning/).

**אפשר לקרוא כמה קודים מצילום אחד?**<br>כן. סריקה אחת מחפשת את כל הסוגים ומחזירה כל קוד עם המיקום שלו. אם אתם מצפים רק לסוגים מסוימים, ציינו אותם: <span dir="ltr">`--formats ean13,code128`</span>.

**ומה עם קוד QR פגום או מכוסה בלוגו?**<br>לעיתים קרובות הוא עדיין נקרא, כי תיקון השגיאות משלים את מה שחסר. אם חלק גדול מדי מכוסה, שום סורק לא יוכל לשחזר את הטקסט.

**התמונות שלי נשלחות לאינטרנט?**<br>לא. הסורק רץ בתוך התוכנה שלכם, לא פותח שום חיבור ולא שולח תמונות. רק בהתקנה צריך רשת.

**איך קוראים קוד QR בתוך PDF?**<br>קודם הופכים כל עמוד לתמונה, למשל עם <span dir="ltr">`pdftoppm -r 200 -png file.pdf page`</span>, ואז קוראים את התמונות.

**זה בחינם, גם במוצר מסחרי?**<br>כן. צריך רק לשמור את נוסחי הרישיון שמגיעים עם החבילה.

## האתר QR Code AI

המנוע הזה נכתב עבור QR Code AI. רוצים לסרוק משהו עכשיו? פתחו את [סורק קודי ה־QR אונליין](https://qrcode-ai.com/he-IL/sorek-qr-code) או את [סורק הברקוד אונליין](https://qrcode-ai.com/he-IL/sorek-barkod). שניהם עובדים עם מצלמה, קובץ או תמונה מודבקת, בלי חשבון. לאייפון ולאנדרואיד יש [אפליקציה לסריקת קודי QR](https://qrcode-ai.com/he-IL/sorek-qr-code/app) ו[אפליקציה לסריקת ברקוד](https://qrcode-ai.com/he-IL/sorek-barkod/app). הן בחינם, בלי פרסומות, ועובדות גם בלי אינטרנט.

הפרויקט הזה קורא קודים ולא יוצר אותם. בשביל זה אפשר [ליצור קוד QR](https://qrcode-ai.com/he-IL/%D7%99%D7%A6%D7%99%D7%A8%D7%AA-%D7%A7%D7%95%D7%93-qr) עם הלוגו והצבעים שלכם, או להשתמש [במחולל הברקודים](https://qrcode-ai.com/he-IL/yetsirat-barkod-lamutsar) ל־EAN-13, ‏UPC-A, ‏Code 128 או Data Matrix. מדריכים בעברית מסבירים איך להוסיף [קריאת קודי QR](https://qrcode-ai.com/he-IL/sorek-qr-code/integrations) ו[קריאת ברקודים](https://qrcode-ai.com/he-IL/sorek-barkod/integrations) לכלים שכבר יש לכם. כל השאר נמצא באתר [qrcode-ai.com](https://qrcode-ai.com/he-IL).

## תיעוד, עזרה ורישיון

יש גם מדריך קצר בעברית: [קריאת ברקוד או קוד QR מתוך תמונה](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/he).

התיעוד המפורט הוא באנגלית: [המדריך והתרגולים](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), [הפקודה `qrscan`](../api/cli.mdx), הדפים על [Node.js](../api/node.mdx), על [הדפדפן](../api/wasm.mdx), על [Python](https://qrcode-barcode-scanner.readthedocs.io/en/latest/) ועל [Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/), [כל שדות הדוח](../api/report.mdx) ו[ההשוואה לסורקים אחרים](../comparison.mdx).

יש קוד שלא נקרא? פתחו [issue](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) עם התמונה ועם הגרסה שבה אתם משתמשים. על פרצת אבטחה מדווחים לפי [מדיניות האבטחה](../../SECURITY.md) (באנגלית).

קוד המקור של הפרויקט מופץ [ברישיון MIT](../../LICENSE), והחבילות שמכילות את המנוע ברישיון <span dir="ltr">`MIT AND Apache-2.0 AND ISC`</span>. מותר להשתמש, לשנות ולהפיץ, גם במוצר בתשלום, כל עוד שומרים את נוסחי הרישיון. [מדריך הרישיונות](../../LICENSING.md) (באנגלית) מפרט כל חבילה.

<sub>השמות והסמלים של השפות והכלים שייכים לבעליהם. הם מופיעים כאן רק כדי לציין את הכלי ואינם מעידים על שיתוף פעולה. המותגים, האירוע והמחירים בתמונות הומצאו.</sub>

</div>
