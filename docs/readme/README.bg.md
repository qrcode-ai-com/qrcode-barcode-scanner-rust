<p align="center">
  <b>Български</b>&nbsp;· <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>Още езици</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/bg-BG">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-bg-dark.webp?v=b9899c4ca229">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-bg-light.webp?v=18cebee7b350" alt="Един двигател, написан на Rust, чете QR кода от концертен плакат, баркода EAN-13 от кутийка безалкохолно и кода Aztec от бордна карта, за Rust, Node.js, браузъра, Python, Go, PHP и командния ред" width="100%">
    </picture>
  </a>
</p>

# Сканиране на QR код и баркод с отворен код

Този четец с отворен код е за сканиране на QR код и баркод на Вашия компютър или във Вашата собствена програма. Дайте му снимка, екранна снимка или кадър от камера и ще получите текста, формата и мястото на всеки QR код и всеки баркод. Използва се чрез командата `qrscan` или като библиотека за JavaScript, Python, Rust, .NET, Go, PHP, Swift, Kotlin и Flutter. Кодовете се четат на Вашето устройство и нито едно изображение не се изпраща никъде.

[![Версия](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=%D0%92%D0%B5%D1%80%D1%81%D0%B8%D1%8F&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![Лиценз MIT](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=%D0%9B%D0%B8%D1%86%D0%B5%D0%BD%D0%B7)](../../LICENSING.md)

[Бърз старт](#бърз-старт) · [Примери](#примери-с-изображения) · [Инсталиране](#инсталиране) · [Камера](#сканиране-с-камера) · [Формати](#поддържани-формати) · [Грешки](#чести-грешки) · [Въпроси](#често-задавани-въпроси)

## За какво е полезен

- **Пратки и склад.** Една снимка на етикета дава номера на пратката и кода на артикула. Нищо не се въвежда повторно на ръка.
- **Стоки на рафта.** Номерът EAN-13 на продукт или GS1 Data Matrix върху кутия, с GTIN, партида и срок на годност.
- **Билети и бордни карти.** Текстът от QR, Aztec и PDF417 кодовете. Дали билетът е валиден, решава след това Вашата система.
- **Плакати, менюта и опаковки.** Проверявате преди печат дали QR код с лого и цветове все още се чете.
- **Екранни снимки.** Взимате връзката от QR код на екрана, без да вадите телефона.

## Бърз старт

<p align="center">
  <a href="../assets/scenes/bg/parcel.jpg"><img src="../assets/scenes/bg/parcel.jpg" alt="Жълта пратка сред орехи и мед. На етикета има тъмнолилав QR код на светлолилав фон, а под него дълъг баркод" width="100%"></a>
</p>

На етикета на тази пратка с мед и орехи има един QR код и един баркод. Инсталирайте `qrscan` с Homebrew на macOS или Linux ([Windows и други системи](#команден-ред)), после прочетете изображението:

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/bg/parcel.jpg
qrscan parcel.jpg --plain
```

Едно сканиране връща и двата кода: връзката от QR кода и кода на артикула от баркода.

```text
qr_code	https://qrcode-ai.com/bg-BG
code128	STOCK-4827
```

Тук `--plain` извежда по един ред за всеки код с неговия формат и текст. Без `--plain` командата `qrscan parcel.jpg` извежда целия отчет във формат JSON с мястото на всеки код в изображението, а `qrscan parcel.jpg --pretty` показва обобщение, което се чете лесно.

Искате ли да опитате без инсталиране? Тази [демонстрационна страница](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/bg/) чете Вашите изображения направо в браузъра със същия двигател.

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/bg/video/rust-chetene-qr-kod-barkod-ot-snimka/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="Вижте как работи скенерът" width="640"></a>
</p>

**[Вижте как работи скенерът](https://qrcode-ai-com.github.io/bg/video/rust-chetene-qr-kod-barkod-ot-snimka/)**<br>
Филмът влиза бавно в едно сканиране: квадратчетата, ъглите, буквите и какво става, когато върху кода капне сок от череши. Със субтитри.<!-- /qrcode-ai-readme-film:v1 -->

## Примери с изображения

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/bg/market.jpg"><img src="../assets/scenes/bg/market.jpg" alt="Пазарна маса, видяна отгоре: грозде, чушки, сирене, три етикета и касова бележка с общо пет отпечатани кода" width="100%"></a>
      <p><b>Няколко кода наведнъж</b><br>Три етикета и касова бележка, пет кода, пет формата:</p>
      <p>QR код: <code>https://qrcode-ai.com/bg-BG</code><br>EAN-13: <code>2400612002405</code><br>Data Matrix: <code>SHTAYGA-07</code><br>Code 128: <code>48120612</code><br>Aztec: <code>EUR 14,00</code>, тоест 14 евро</p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="Избелял плакат на лилава стена: от QR кода е останало само бледолилаво на кремав фон" width="100%"></a>
      <p><b>Избелял код</b><br>Този плакат е стоял месеци на слънце. Мастилото е избеляло, QR кодът още се чете, но оценката му е паднала до 55 от 100. <a href="../assets/samples/poster-clear.jpg">Когато беше нов</a>, плакатът получаваше 92.</p>
      <p>QR код: <code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="Кутийка газирана напитка от червен портокал с нарисувана лисица и ясно отпечатан баркод отстрани" width="100%"></a>
      <p><b>Ясен баркод</b><br>Кутийка безалкохолно, точно както на касата. Скенерът прочита и тринайсетте цифри:</p>
      <p>EAN-13: <code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="Чаша кафе и кроасан на слънчева маса в кафене, без нито един код в кадъра" width="100%"></a>
      <p><b>Няма код</b><br>Кафе, кроасан и нищо за сканиране. Списъкът <code>detections</code> е празен, а <code>qrscan</code> завършва с код за изход <code>1</code>. Това е отговор, не повреда.</p>
    </td>
  </tr>
</table>

За да прочетете сами изображението от пазара, махнете ограничението за време с `--budget-ms 0`:

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/bg/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

Осемте [примерни изображения](../assets/scenes/README.md) и точният текст на всеки код са в хранилището (на английски).

## Инсталиране

Всички пакети използват един и същ двигател, а отчетът навсякъде има еднакъв вид. Публикуваната версия е 0.16.0. Страниците на пакетите и магазините за разширения са предимно на английски.

### Команден ред

На macOS и Linux командата се инсталира от [хранилището за Homebrew](https://github.com/qrcode-ai-com/homebrew-tap) с `brew install qrcode-ai-com/tap/qrscan`. На Windows използвайте [хранилището за Scoop](https://github.com/qrcode-ai-com/scoop-bucket):

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

Има пакети и за Debian, Ubuntu, Fedora, Arch Linux, Nix и Termux. Командата за всяка система е на [страницата за инсталиране](https://qrcode-ai-com.github.io/bg/instalirane-na-barkod-chetets/).

### JavaScript

Един пакет е [за Node.js](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner), а друг е [за браузъра](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm) и е изграден върху WebAssembly:

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

Така се чете изображението на пратката с Node.js:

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

В уеб страница `file` е файлът, който посетителят избира. Файлът не напуска браузъра му:

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

[Пакетът от PyPI](https://pypi.org/project/qrcode-barcode-scanner/) се инсталира с `pip`:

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

Самият двигател е [библиотека в crates.io](https://crates.io/crates/qrcode-barcode-scanner):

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

[Публичният образ](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) чете снимка от текущата папка без достъп до мрежата, на Linux с AMD64 и ARM64:

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### Мобилни приложения и други езици

| Платформа | Инсталиране |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android, на Kotlin<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS и macOS, на Swift<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C# и .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

Пакетите за Go и PHP стартират командата `qrscan`, затова първо инсталирайте нея. За Android добавете в Gradle хранилището `https://jitpack.io`. На кои системи са изпробвани пакетите за Flutter, Android и iOS, пише в [ръководството за избор на пакет](../guides/choosing-a-surface.mdx) (на английски).

Предпочитате да тръгнете от своя език за програмиране? Страниците на български за [SDK за QR кодове](https://qrcode-ai.com/bg-BG/qr-%D0%BA%D0%BE%D0%B4-%D1%81%D0%BA%D0%B5%D0%BD%D0%B5%D1%80/sdk) и [SDK за баркодове](https://qrcode-ai.com/bg-BG/%D0%B1%D0%B0%D1%80%D0%BA%D0%BE%D0%B4-%D1%81%D0%BA%D0%B5%D0%BD%D0%B5%D1%80/sdk) представят пакетите един по един с първи пример за код.

### Редактори, браузър и автоматизация

| Къде | Какво можете да правите |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner), а за подобни редактори [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) | Щраквате с десния бутон върху изображение в проекта и виждате текста на всеки код<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/en-US/firefox/addon/qr-code-barcode-scanner/) (на английски)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | Четете QR код или баркод от уеб страница, екранна снимка или файл |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | Вмъквате в бележката текста на кодовете от изображение в хранилището Ви |
| [WordPress](https://bg.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | Поставяте скенер на страница от сайта си с блок или кратък код |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | Добавяте модул със скенер в страниците на сайта |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | Спирате издаването на версия, когато в изображение от хранилището липсва очакван код |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | Четете изображения в работен процес на собствения си сървър. Инсталира се от менюто community nodes:<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | Четете изображенията, които минават през потока<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | Щраквате с десния бутон върху изображение до Вашите тетрадки<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [Агенти за програмиране](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | Агент с изкуствен интелект чете кодовете от изображение в проекта през MCP сървър<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

[Пълният списък](../../distribution/README.md) (на английски) показва състоянието на всеки пакет и всяко разширение.

## Сканиране с камера

В уеб страница пакетът WebAssembly включва камерата, на телефон избира задната и чете кадър по кадър:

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

Функциите `showCodes` и `showMessage` пишете Вие. Браузърът включва камерата само на HTTPS страница или на `localhost`, и то след съгласието на посетителя. Прочетена връзка никога не се отваря сама. [Ръководството за браузъра](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (на английски) показва и как да очертаете рамка около всеки код в кадъра.

## Проверка на качеството на QR код

QR код, който се чете на екрана, може да не се прочете, когато е отпечатан в малък размер. Профилът `full` подлага кода на изпитание: размер, размазване, контраст, перспектива, завъртане, осветление, бяло поле и запас за корекция на грешки. Получавате оценка от 0 до 100 и няколко съвета. В скрипт този ред успява само ако плакатът получи поне 70:

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| Профил | Кога да го изберете |
|---|---|
| `full` | По подразбиране: най-задълбочено търсене с оценка на качеството |
| `fast` | По-бърз отговор за ясни изображения |
| `frame` | Кадри от камера, без оценка |

Измерванията следват принципите на стандарта ISO 15415 и не заместват сертифициране. [Как се изчислява оценката](../SCORING.md), е обяснено на английски.

## Поддържани формати

| Група | Формати |
|---|---|
| QR кодове | QR Code, Micro QR, правоъгълен Micro QR (rMQR) |
| Други 2D кодове | Data Matrix, Aztec, PDF417, MaxiCode |
| Търговия | EAN-13, EAN-8, UPC-A, UPC-E |
| Други баркодове | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

Код Aztec встрани от центъра на кадъра или силно наклонен Aztec или PDF417 понякога може да бъде пропуснат. Не знаете как се казва кодът пред Вас? Ръководството показва [всеки формат върху истински предмет](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) (на английски).

## Чести грешки

| Какво виждате | Защо | Какво да направите |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | Файлът е PDF, снимка HEIC или уеб страница, запазена като `.png` | Преобразувайте го в PNG, JPEG, WebP или GIF |
| `exceeds limit`<br>`QRS-002` или `QRS-003` | Едната страна на изображението е над 10&nbsp;000 пиксела или цялото изображение е над 64 милиона пиксела | Намалете изображението или вдигнете ограничението за файлове, на които имате доверие |
| `buffer length … does not match expected …`<br>`QRS-004` | Кадърът от камерата не е в RGBA | Изпратете точно `width * height * 4` байта в последователност RGBA |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | Имената на форматите трябва да са като в отчета | Напишете `qr_code`. Съобщението за грешка изброява всички имена |
| Липсват кодове, а стойността на `trace.budget_exhausted` е `true` | Ограничението за време е спряло търсенето | Дайте му повече време: `--budget-ms 0`, в JavaScript `budgetMs: 0`, в Python `budget_ms=0` |

## Често задавани въпроси

**Виждам кода, защо скенерът не го намира?**<br>Най-често кодът е твърде малък, размазан, отрязан или отпечатан без бяло поле. Снимайте отново по-отблизо и точно отпред и опитайте с `--budget-ms 0`. Осем причини с изображения: [защо QR кодът не работи](https://qrcode-ai-com.github.io/bg/qr-kod-ne-raboti/).

**Може ли да прочете няколко кода от една снимка?**<br>Да. Едно сканиране търси всички формати и връща всеки код с мястото му. Ако очаквате само определени формати, посочете ги: `--formats ean13,code128`.

**А повреден QR код или код, закрит от лого?**<br>Често пак се чете, защото корекцията на грешки допълва липсващото. Ако е закрита твърде голяма част, никой скенер не може да възстанови текста.

**Изпращат ли се изображенията ми в интернет?**<br>Не. Скенерът работи във Вашата програма, не се свързва с мрежата и не изпраща изображения. Мрежа е нужна само при инсталирането.

**Как да прочета QR код в PDF?**<br>Първо превърнете всяка страница в изображение, например с `pdftoppm -r 200 -png file.pdf page`, а после прочетете изображенията.

**Безплатен ли е и за търговски продукт?**<br>Да. Трябва само да запазите текстовете на лицензите, които идват с пакета.

## QR Code AI

Двигателят е написан за QR Code AI. Ако искате да сканирате нещо веднага, отворете [онлайн скенера за QR кодове](https://qrcode-ai.com/bg-BG/qr-%D0%BA%D0%BE%D0%B4-%D1%81%D0%BA%D0%B5%D0%BD%D0%B5%D1%80) или [онлайн скенера за баркодове](https://qrcode-ai.com/bg-BG/%D0%B1%D0%B0%D1%80%D0%BA%D0%BE%D0%B4-%D1%81%D0%BA%D0%B5%D0%BD%D0%B5%D1%80). И двата работят с камера, файл или поставено изображение, без регистрация. За iPhone и Android има [приложение за сканиране на QR кодове](https://qrcode-ai.com/bg-BG/qr-%D0%BA%D0%BE%D0%B4-%D1%81%D0%BA%D0%B5%D0%BD%D0%B5%D1%80/app) и [приложение за сканиране на баркодове](https://qrcode-ai.com/bg-BG/%D0%B1%D0%B0%D1%80%D0%BA%D0%BE%D0%B4-%D1%81%D0%BA%D0%B5%D0%BD%D0%B5%D1%80/app). Те са безплатни, без реклами и работят и без интернет.

Този проект чете кодове, но не ги създава. За това можете да [създадете QR код](https://qrcode-ai.com/bg-BG/%D1%81%D1%8A%D0%B7%D0%B4%D0%B0%D0%B9%D1%82%D0%B5-qr-%D0%BA%D0%BE%D0%B4) със свое лого и цветове или да използвате [генератора на баркодове](https://qrcode-ai.com/bg-BG/%D0%B1%D0%B0%D1%80%D0%BA%D0%BE%D0%B4-%D0%B3%D0%B5%D0%BD%D0%B5%D1%80%D0%B0%D1%82%D0%BE%D1%80) за EAN-13, UPC-A, Code 128 или Data Matrix. Ръководства на български показват как да добавите [четене на QR кодове](https://qrcode-ai.com/bg-BG/qr-%D0%BA%D0%BE%D0%B4-%D1%81%D0%BA%D0%B5%D0%BD%D0%B5%D1%80/integrations) и [четене на баркодове](https://qrcode-ai.com/bg-BG/%D0%B1%D0%B0%D1%80%D0%BA%D0%BE%D0%B4-%D1%81%D0%BA%D0%B5%D0%BD%D0%B5%D1%80/integrations) към инструментите, които вече използвате. Всичко останало е на [qrcode-ai.com](https://qrcode-ai.com/bg-BG).

## Документация, помощ и лиценз

Има и кратко ръководство на български: [сканиране на QR код или баркод от снимка](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/bg).

Подробната документация е на английски: [ръководството с упражнения](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), [командата `qrscan`](../api/cli.mdx), страниците за [Node.js](../api/node.mdx), [браузъра](../api/wasm.mdx), [Python](https://qrcode-barcode-scanner.readthedocs.io/en/latest/) и [Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/), [отчетът поле по поле](../api/report.mdx) и [сравнението с други скенери](../comparison.mdx).

Имате код, който не се чете? Отворете [заявка](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) със снимката и версията, която използвате. За уязвимости съобщавайте според [политиката за сигурност](../../SECURITY.md) (на английски).

Кодът на проекта е с [лиценз MIT](../../LICENSE), а пакетите, които съдържат двигателя, са с `MIT AND Apache-2.0 AND ISC`. Можете да ги използвате, променяте и разпространявате, включително в платен продукт, стига да запазите текстовете на лицензите. [Ръководството за лицензите](../../LICENSING.md) (на английски) разглежда всеки пакет.

<sub>Имената и логата на езиците и инструментите принадлежат на собствениците им. Тук те само посочват инструмента и не означават партньорство. Марките, събитието и цените на изображенията са измислени.</sub>
