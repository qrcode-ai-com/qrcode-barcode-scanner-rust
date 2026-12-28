<p align="center">
  <b>Українська</b>&nbsp;· <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>Інші мови</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/uk-UA">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-uk-dark.webp?v=72950d029c40">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-uk-light.webp?v=225aa677a0b5" alt="Один рушій, написаний мовою Rust, читає QR-код на концертній афіші, штрихкод EAN-13 на банці газованки та код Aztec на посадковому талоні, для Rust, Node.js, браузера, Python, Go, PHP і командного рядка" width="100%">
    </picture>
  </a>
</p>

# QR-сканер і сканер штрихкодів з відкритим кодом

Цей QR-сканер з відкритим кодом читає також штрихкоди й працює на вашому комп’ютері або у вашій програмі. Дайте йому фотографію, знімок екрана чи кадр із камери, і ви отримаєте текст, формат і розташування кожного QR-коду та кожного штрихкоду. Це команда `qrscan` і бібліотека для JavaScript, Python, Rust, .NET, Go, PHP, Swift, Kotlin та Flutter. Коди читаються на вашому пристрої, жодне зображення нікуди не надсилається.

[![Версія](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=%D0%92%D0%B5%D1%80%D1%81%D1%96%D1%8F&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![Ліцензія MIT](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=%D0%9B%D1%96%D1%86%D0%B5%D0%BD%D0%B7%D1%96%D1%8F)](../../LICENSING.md)

[Швидкий старт](#швидкий-старт) · [Приклади](#приклади-на-зображеннях) · [Встановлення](#встановлення) · [Камера](#сканування-камерою) · [Формати](#підтримувані-формати) · [Помилки](#поширені-помилки) · [Запитання](#часті-запитання)

## Для чого він потрібен

- **Посилки та склад.** Одне фото етикетки дає номер посилки й артикул товару. Нічого не треба передруковувати.
- **Товари на полиці.** Номер EAN-13 товару або GS1 Data Matrix на упаковці з кодом GTIN, номером партії та терміном придатності.
- **Квитки й посадкові талони.** Текст кодів QR, Aztec і PDF417. Чи дійсний квиток, вирішує вже ваша система.
- **Афіші, меню та упаковка.** Перевірте перед друком, чи читається QR-код із логотипом і кольорами.
- **Знімки екрана.** Отримайте посилання з QR-коду на екрані, не дістаючи телефон.

## Швидкий старт

<p align="center">
  <a href="../assets/scenes/uk/parcel.jpg"><img src="../assets/scenes/uk/parcel.jpg" alt="Жовта посилка серед волоських горіхів і меду. На етикетці темно-зелений QR-код на світло-зеленому тлі, а під ним довгий штрихкод" width="100%"></a>
</p>

На етикетці цієї посилки з медом і горіхами є QR-код і штрихкод. Встановіть `qrscan` через Homebrew на macOS або Linux ([Windows та інші системи](#командний-рядок)), а потім прочитайте зображення:

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/uk/parcel.jpg
qrscan parcel.jpg --plain
```

Одне сканування дає обидва коди: посилання з QR-коду й артикул зі штрихкоду.

```text
qr_code	https://qrcode-ai.com/uk-UA
code128	STOCK-4827
```

Тут `--plain` виводить по одному рядку для кожного коду: його формат і текст. Без `--plain` команда `qrscan parcel.jpg` виводить увесь звіт у форматі JSON із розташуванням кожного коду на зображенні, а `qrscan parcel.jpg --pretty` показує короткий підсумок, який легко прочитати.

Хочете спробувати без встановлення? Ця [демосторінка](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/uk/) читає ваші зображення просто в браузері тим самим рушієм.

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/uk/video/rust-chytannia-qr-kodiv-shtrykhkodiv-foto/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="Подивіться, як працює сканер" width="640"></a>
</p>

**[Подивіться, як працює сканер](https://qrcode-ai-com.github.io/uk/video/rust-chytannia-qr-kodiv-shtrykhkodiv-foto/)**<br>
Відео повільно заходить усередину одного сканування: квадратики, кути, літери й те, що буває, коли на код капає вишневий сік. Із субтитрами.<!-- /qrcode-ai-readme-film:v1 -->

## Приклади на зображеннях

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/uk/market.jpg"><img src="../assets/scenes/uk/market.jpg" alt="Стіл на ринку, вигляд згори: виноград, помідори, бринза, три етикетки й чек, разом п’ять надрукованих кодів" width="100%"></a>
      <p><b>Кілька кодів одразу</b><br>Три етикетки й чек, п’ять кодів, п’ять форматів:</p>
      <p>QR-код: <code>https://qrcode-ai.com/uk-UA</code><br>EAN-13: <code>2400612002405</code><br>Data Matrix: <code>YASHCHYK-07</code><br>Code 128: <code>48120612</code><br>Aztec: <code>UAH 500</code>, тобто 500 гривень</p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="Вицвіла афіша на фіолетовій стіні: від QR-коду лишився блідо-бузковий малюнок на кремовому тлі" width="100%"></a>
      <p><b>Вицвілий код</b><br>Ця афіша кілька місяців провисіла на сонці. Фарба вицвіла, QR-код ще читається, але його оцінка впала до 55 зі 100. <a href="../assets/samples/poster-clear.jpg">Коли афіша була новою</a>, вона мала 92.</p>
      <p>QR-код: <code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="Банка газованки зі смаком червоного апельсина з намальованою лисицею та чітким штрихкодом збоку" width="100%"></a>
      <p><b>Чіткий штрихкод</b><br>Банка газованки, як на касі. Сканер читає всі тринадцять цифр:</p>
      <p>EAN-13: <code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="Чашка кави й круасан на столику кав’ярні, залитому сонцем, жодного коду на зображенні немає" width="100%"></a>
      <p><b>Коду немає</b><br>Кава, круасан і нічого сканувати. Список <code>detections</code> порожній, а <code>qrscan</code> завершується з кодом <code>1</code>. Це відповідь, а не збій.</p>
    </td>
  </tr>
</table>

Щоб самостійно прочитати зображення з ринку, приберіть обмеження часу параметром `--budget-ms 0`:

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/uk/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

Вісім [зображень-прикладів](../assets/scenes/README.md) і точний текст кожного коду лежать у репозиторії (англійською).

## Встановлення

В усіх пакетах працює один рушій, і звіт усюди має однакову будову. Опублікована версія: 0.16.0. Сторінки пакетів і магазини розширень переважно англійською.

### Командний рядок

На macOS і Linux команду встановлюють із [репозиторію Homebrew](https://github.com/qrcode-ai-com/homebrew-tap): `brew install qrcode-ai-com/tap/qrscan`. На Windows скористайтеся [репозиторієм Scoop](https://github.com/qrcode-ai-com/scoop-bucket):

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

Є також пакети для Debian, Ubuntu, Fedora, Arch Linux, Nix і Termux. Команду для кожної системи наведено на [сторінці встановлення](https://qrcode-ai-com.github.io/uk/vstanovyty-qr-skaner/).

### JavaScript

Є окремий пакет [для Node.js](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) і окремий [для браузера](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm), на основі WebAssembly:

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

Ось як прочитати зображення посилки в Node.js:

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

На вебсторінці змінна `file` містить файл, який вибрав відвідувач. Цей файл не залишає його браузера:

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

[Пакет із PyPI](https://pypi.org/project/qrcode-barcode-scanner/) встановлює `pip`:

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

Сам рушій доступний як [бібліотека на crates.io](https://crates.io/crates/qrcode-barcode-scanner):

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

### Контейнер Docker

[Публічний образ](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) читає фото з поточної теки без доступу до мережі, на Linux AMD64 і ARM64:

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### Мобільні застосунки та інші мови

| Платформа | Встановлення |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android, мовою Kotlin<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS і macOS, мовою Swift<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C# і .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

Пакети для Go та PHP запускають команду `qrscan`, тому спершу встановіть її. Для Android додайте в Gradle репозиторій `https://jitpack.io`. На яких системах перевірено пакети для Flutter, Android та iOS, описано в [посібнику з вибору пакета](../guides/choosing-a-surface.mdx) (англійською).

Зручніше почати зі своєї мови програмування? Українські сторінки [SDK сканера QR-кодів](https://qrcode-ai.com/uk-UA/%D1%81%D0%BA%D0%B0%D0%BD%D0%B5%D1%80-qr-%D0%BA%D0%BE%D0%B4%D1%96%D0%B2/sdk) і [SDK сканера штрихкодів](https://qrcode-ai.com/uk-UA/%D1%81%D0%BA%D0%B0%D0%BD%D0%B5%D1%80-%D1%88%D1%82%D1%80%D0%B8%D1%85%D0%BA%D0%BE%D0%B4%D1%96%D0%B2/sdk) розповідають про кожен пакет і показують перший приклад коду.

### Редактори, браузер і автоматизація

| Де | Що можна зробити |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner), а для подібних редакторів [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) | Клацніть зображення в проєкті правою кнопкою миші, і з’явиться текст кожного коду<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/uk/firefox/addon/qr-code-barcode-scanner/)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | Прочитати QR-код або штрихкод на вебсторінці, знімку екрана чи у файлі |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | Вставити в нотатку текст кодів із зображення у вашому сховищі |
| [WordPress](https://uk.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | Додати сканер на сторінку сайту за допомогою блока або шорткоду |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | Додати модуль сканера на сторінки сайту |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | Зупинити випуск, якщо на зображенні в репозиторії бракує очікуваного коду |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | Читати зображення в робочому процесі на власному сервері. Встановлюється з меню community nodes:<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | Читати зображення, які проходять через потік<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | Клацніть правою кнопкою миші зображення, що лежить поруч із вашими блокнотами<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [Агенти для програмування](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | ШІ-агент читає коди на зображеннях проєкту через сервер MCP<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

[Повний список](../../distribution/README.md) (англійською) показує стан кожного пакета й розширення.

## Сканування камерою

На вебсторінці пакет WebAssembly вмикає камеру, на телефоні вибирає задню й читає кадр за кадром:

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

Функції `showCodes` і `showMessage` ви пишете самі. Браузер вмикає камеру лише на сторінці HTTPS або на `localhost` і тільки після згоди відвідувача. Прочитане посилання ніколи не відкривається саме. [Посібник для браузера](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (англійською) також показує, як обвести кожен код на зображенні.

## Перевірка якості QR-коду

QR-код може читатися на екрані й не читатися, коли його надрукували малим. Профіль `full` випробовує код за розміром, розмитістю, контрастом, перспективою, поворотом, освітленням, білим полем і запасом корекції помилок. Ви отримуєте оцінку від 0 до 100 і поради. У скрипті цей рядок виконається успішно, лише якщо афіша набере щонайменше 70:

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| Профіль | Коли вибирати |
|---|---|
| `full` | Типовий: найретельніший пошук з оцінкою якості |
| `fast` | Швидша відповідь для чітких зображень |
| `frame` | Кадри з камери, без оцінки |

Ці вимірювання спираються на стандарт ISO 15415, але не замінюють сертифікації. [Як обчислюється оцінка](../SCORING.md), пояснено англійською.

## Підтримувані формати

| Група | Формати |
|---|---|
| QR-коди | QR Code, Micro QR, прямокутний Micro QR (rMQR) |
| Інші двовимірні коди | Data Matrix, Aztec, PDF417, MaxiCode |
| Торгівля | EAN-13, EAN-8, UPC-A, UPC-E |
| Інші штрихкоди | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

Код Aztec не в центрі кадру, а також сильно нахилений Aztec чи PDF417 інколи лишаються непоміченими. Не знаєте, як називається код перед вами? Посібник показує [кожен формат на справжньому предметі](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) (англійською).

## Поширені помилки

| Що ви бачите | Чому | Що робити |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | Це PDF, фотографія HEIC або вебсторінка, збережена як `.png` | Перетворіть його на PNG, JPEG, WebP або GIF |
| `exceeds limit`<br>`QRS-002` або `QRS-003` | Одна зі сторін зображення довша за 10&nbsp;000 пікселів або в усьому зображенні понад 64&nbsp;мільйони пікселів | Зменште зображення або підвищте обмеження для файлів, яким довіряєте |
| `buffer length … does not match expected …`<br>`QRS-004` | Зображення з камери не у форматі RGBA | Передавайте рівно `width * height * 4` байтів у порядку RGBA |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | Назви форматів мають бути такими, як у звіті | Напишіть `qr_code`. Повідомлення про помилку перелічує всі назви |
| Деяких кодів бракує, а `trace.budget_exhausted` має значення `true` | Обмеження часу зупинило пошук | Дайте більше часу: `--budget-ms 0`, у JavaScript `budgetMs: 0`, у Python `budget_ms=0` |

## Часті запитання

**Я бачу код, чому сканер його не знаходить?**<br>Найчастіше код замалий, розмитий, обрізаний або надрукований без білого поля. Зніміть його ще раз ближче й прямо спереду, а потім спробуйте з `--budget-ms 0`. Вісім причин із зображеннями: [чому не сканується QR-код](https://qrcode-ai-com.github.io/uk/chomu-ne-skanuietsia-qr-kod/).

**Чи можна прочитати кілька кодів з одного фото?**<br>Так. Одне сканування шукає всі формати й повертає кожен код із його розташуванням. Якщо вам потрібні лише певні формати, назвіть їх: `--formats ean13,code128`.

**А якщо QR-код пошкоджений або закритий логотипом?**<br>Часто він усе одно читається, бо корекція помилок відновлює те, чого бракує. Та якщо закрито забагато, текст не поверне жоден сканер.

**Чи потрапляють мої зображення в інтернет?**<br>Ні. Сканер працює у вашій програмі, не відкриває з’єднань і не надсилає зображень. Мережа потрібна лише для встановлення.

**Як прочитати QR-код у PDF?**<br>Спершу перетворіть кожну сторінку на зображення, наприклад командою `pdftoppm -r 200 -png file.pdf page`, а потім прочитайте ці зображення.

**Чи він безкоштовний, навіть у комерційному продукті?**<br>Так. Треба лише зберегти тексти ліцензій, що йдуть разом із пакетом.

## QR Code AI

Цей рушій написано для QR Code AI. Щоб прочитати код просто зараз, відкрийте [сканер QR-кодів онлайн](https://qrcode-ai.com/uk-UA/%D1%81%D0%BA%D0%B0%D0%BD%D0%B5%D1%80-qr-%D0%BA%D0%BE%D0%B4%D1%96%D0%B2) або [сканер штрихкодів онлайн](https://qrcode-ai.com/uk-UA/%D1%81%D0%BA%D0%B0%D0%BD%D0%B5%D1%80-%D1%88%D1%82%D1%80%D0%B8%D1%85%D0%BA%D0%BE%D0%B4%D1%96%D0%B2). Обидва працюють із камерою, файлом або вставленим зображенням, без облікового запису. Для iPhone та Android є [застосунок для сканування QR-кодів](https://qrcode-ai.com/uk-UA/%D1%81%D0%BA%D0%B0%D0%BD%D0%B5%D1%80-qr-%D0%BA%D0%BE%D0%B4%D1%96%D0%B2/app) і [застосунок для сканування штрихкодів](https://qrcode-ai.com/uk-UA/%D1%81%D0%BA%D0%B0%D0%BD%D0%B5%D1%80-%D1%88%D1%82%D1%80%D0%B8%D1%85%D0%BA%D0%BE%D0%B4%D1%96%D0%B2/app). Вони безкоштовні, без реклами й працюють без інтернету.

Цей проєкт читає коди, але не створює їх. Для цього можна [створити QR-код](https://qrcode-ai.com/uk-UA/%D1%81%D1%82%D0%B2%D0%BE%D1%80%D0%B8%D1%82%D0%B8-qr-%D0%BA%D0%BE%D0%B4) зі своїм логотипом і кольорами або взяти [генератор штрихкодів](https://qrcode-ai.com/uk-UA/%D0%B3%D0%B5%D0%BD%D0%B5%D1%80%D0%B0%D1%82%D0%BE%D1%80-%D1%88%D1%82%D1%80%D0%B8%D1%85%D0%BA%D0%BE%D0%B4%D1%96%D0%B2) для EAN-13, UPC-A, Code 128 чи Data Matrix. Посібники українською пояснюють, як додати [читання QR-кодів](https://qrcode-ai.com/uk-UA/%D1%81%D0%BA%D0%B0%D0%BD%D0%B5%D1%80-qr-%D0%BA%D0%BE%D0%B4%D1%96%D0%B2/integrations) та [читання штрихкодів](https://qrcode-ai.com/uk-UA/%D1%81%D0%BA%D0%B0%D0%BD%D0%B5%D1%80-%D1%88%D1%82%D1%80%D0%B8%D1%85%D0%BA%D0%BE%D0%B4%D1%96%D0%B2/integrations) до інструментів, якими ви вже користуєтеся. Усе інше на [qrcode-ai.com](https://qrcode-ai.com/uk-UA).

## Документація, допомога та ліцензія

Є й короткий посібник українською: [як сканувати QR-код або штрихкод із фото](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/uk).

Докладна документація англійською: [посібник із вправами](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), [команда `qrscan`](../api/cli.mdx), сторінки про [Node.js](../api/node.mdx), [браузер](../api/wasm.mdx), [Python](https://qrcode-barcode-scanner.readthedocs.io/en/latest/) і [Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/), [усі поля звіту](../api/report.mdx) та [порівняння з іншими сканерами](../comparison.mdx).

Якийсь код не читається? Створіть [звернення](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) з фотографією та версією, якою користуєтеся. Про вразливості повідомляйте згідно з [політикою безпеки](../../SECURITY.md) (англійською).

Код проєкту поширюється за [ліцензією MIT](../../LICENSE), а пакети з рушієм за `MIT AND Apache-2.0 AND ISC`. Ви можете користуватися ними, змінювати й поширювати їх, зокрема в платних продуктах, якщо зберігаєте тексти ліцензій. [Посібник із ліцензій](../../LICENSING.md) (англійською) описує кожен пакет.

<sub>Назви й логотипи мов та інструментів належать їхнім власникам. Тут вони лише позначають інструмент і не означають партнерства. Бренди, подія та ціни на зображеннях вигадані.</sub>
