<p align="center">
  <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <b>Русский</b>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>Другие языки</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/ru-RU">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-ru-dark.webp?v=3a30af383c68">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-ru-light.webp?v=b546fc7175d3" alt="Один движок, написанный на Rust, считывает QR-код на афише концерта, штрихкод EAN-13 на банке напитка и код Aztec на посадочном талоне: для Rust, Node.js, браузера, Python, Go, PHP и командной строки" width="100%">
    </picture>
  </a>
</p>

# Сканер QR-кодов и штрихкодов с открытым исходным кодом

Этот сканер QR-кодов и штрихкодов с открытым исходным кодом работает на вашем компьютере или внутри вашей программы. Дайте ему фото, снимок экрана или кадр с камеры, и вы получите текст, формат и положение каждого QR-кода и каждого штрихкода. Его можно запускать командой `qrscan` или подключить как библиотеку в JavaScript, Python, Rust, .NET, Go, PHP, Swift, Kotlin и Flutter. Коды распознаются на вашем устройстве, изображения никуда не отправляются.

[![Версия](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=%D0%92%D0%B5%D1%80%D1%81%D0%B8%D1%8F&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![Лицензия MIT](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=%D0%9B%D0%B8%D1%86%D0%B5%D0%BD%D0%B7%D0%B8%D1%8F)](../../LICENSING.md)

[Быстрый старт](#быстрый-старт) · [Примеры](#примеры-на-изображениях) · [Установка](#установка) · [Камера](#сканирование-камерой) · [Форматы](#поддерживаемые-форматы) · [Ошибки](#частые-ошибки) · [Вопросы](#частые-вопросы)

## Для чего он нужен

- **Посылки и склад.** Фото этикетки даёт номер отправления и код товара, ничего не нужно вводить вручную.
- **Товары на полке.** Номер EAN-13 товара или код GS1 Data Matrix на упаковке с номером GTIN, номером партии и сроком годности.
- **Билеты и посадочные талоны.** Текст из QR-кода, кода Aztec или PDF417. Действителен ли билет, решает уже ваша система.
- **Афиши, меню и упаковка.** До печати можно проверить, что QR-код с логотипом и цветами по-прежнему считывается.
- **Снимки экрана.** Ссылку из QR-кода на экране можно получить, не доставая телефон.

## Быстрый старт

<p align="center">
  <a href="../assets/scenes/ru/parcel.jpg"><img src="../assets/scenes/ru/parcel.jpg" alt="Фиолетовая посылка среди слив и мёда. На этикетке тёмный QR-код на голубом фоне, под ним длинный штрихкод" width="100%"></a>
</p>

На этикетке этой посылки со сливами и мёдом один QR-код и один штрихкод. Установите `qrscan` через Homebrew в macOS или Linux ([Windows и другие системы](#командная-строка)) и прочитайте изображение:

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/ru/parcel.jpg
qrscan parcel.jpg --plain
```

За одно сканирование вы получаете оба кода: ссылку из QR-кода и код товара из штрихкода.

```text
qr_code	https://qrcode-ai.com/ru-RU
code128	STOCK-4827
```

Здесь `--plain` выводит по одной строке на каждый код: его формат и текст. Без `--plain` команда `qrscan parcel.jpg` выводит весь отчёт в формате JSON, включая положение каждого кода на изображении, а `qrscan parcel.jpg --pretty` показывает краткую сводку, которую удобно читать.

Хотите попробовать без установки? Эта [демостраница](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/ru/) распознаёт ваши изображения прямо в браузере тем же движком.

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/ru/video/rust-chtenie-qr-kodov-shtrikhkodov-foto/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="Посмотрите, как работает сканер" width="640"></a>
</p>

**[Посмотрите, как работает сканер](https://qrcode-ai-com.github.io/ru/video/rust-chtenie-qr-kodov-shtrikhkodov-foto/)**<br>
Ролик медленно входит внутрь одного сканирования: квадратики, углы, буквы и то, что бывает, когда на код капает вишнёвый сок. С субтитрами.<!-- /qrcode-ai-readme-film:v1 -->

## Примеры на изображениях

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/ru/market.jpg"><img src="../assets/scenes/ru/market.jpg" alt="Рыночный прилавок, вид сверху: черешня, белая спаржа, укроп, три ценника и чек, на них напечатано пять кодов" width="100%"></a>
      <p><b>Несколько кодов сразу</b><br>Три ценника и чек, пять кодов, пять форматов:</p>
      <p>QR-код: <code>https://qrcode-ai.com/ru-RU</code><br>EAN-13: <code>2400612002405</code><br>Data Matrix: <code>KOROB-07</code><br>Code 128: <code>48120612</code><br>Aztec: <code>OPLACHENO 1425</code>, то есть «оплачено 1425»</p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="Выцветшая афиша на фиолетовой стене: от QR-кода остался только светло-сиреневый цвет на кремовом фоне" width="100%"></a>
      <p><b>Выцветший код</b><br>Афиша несколько месяцев висела на солнце, и краска выцвела. QR-код всё ещё считывается, но его оценка упала до 55 из 100. Пока афиша <a href="../assets/samples/poster-clear.jpg">была новой</a>, он получал 92.</p>
      <p>QR-код: <code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="Банка газировки из красного апельсина с рисунком лисы и чётко напечатанным штрихкодом сбоку" width="100%"></a>
      <p><b>Чёткий штрихкод</b><br>Банка газировки, как на кассе. Сканер считывает все тринадцать цифр:</p>
      <p>EAN-13: <code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="Чашка кофе и круассан на столике кафе в солнечном свете, кодов на изображении нет" width="100%"></a>
      <p><b>Кода нет</b><br>Кофе, круассан, и считывать нечего. Список <code>detections</code> пуст, а <code>qrscan</code> завершается с кодом <code>1</code>. Это ответ, а не сбой.</p>
    </td>
  </tr>
</table>

Чтобы самостоятельно прочитать изображение рынка, снимите ограничение по времени параметром `--budget-ms 0`:

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/ru/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

Восемь [изображений-примеров](../assets/scenes/README.md) и точный текст каждого кода лежат в репозитории (на английском).

## Установка

Во всех пакетах один и тот же движок, и отчёт везде устроен одинаково. Сейчас доступна версия 0.16.0. Страницы пакетов и магазины расширений в основном на английском.

### Командная строка

В macOS и Linux команда устанавливается из [репозитория Homebrew](https://github.com/qrcode-ai-com/homebrew-tap): `brew install qrcode-ai-com/tap/qrscan`. В Windows используйте [репозиторий Scoop](https://github.com/qrcode-ai-com/scoop-bucket):

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

Есть также пакеты для Debian, Ubuntu, Fedora, Arch Linux, Nix и Termux. Команды для каждой системы собраны на [странице установки](https://qrcode-ai-com.github.io/ru/ustanovka-skanera-qr/).

### JavaScript

Есть отдельный пакет [для Node.js](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) и отдельный [для браузера](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm), он работает на WebAssembly:

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

Так изображение посылки считывается в Node.js:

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

В коде веб-страницы `file` обозначает файл, который выбрал посетитель. Этот файл не покидает его браузер:

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

[Пакет из PyPI](https://pypi.org/project/qrcode-barcode-scanner/) устанавливается через `pip`:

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

Сам движок опубликован как [библиотека на crates.io](https://crates.io/crates/qrcode-barcode-scanner):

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

[Публичный образ](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) считывает фото из текущей папки без доступа к сети, в Linux на AMD64 и ARM64:

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### Мобильные приложения и другие языки

| Платформа | Установка |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android, на Kotlin<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS и macOS, на Swift<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C# и .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

Пакеты для Go и PHP запускают команду `qrscan`, поэтому сначала установите её. Для Android добавьте в Gradle репозиторий `https://jitpack.io`. На каких системах проверены пакеты для Flutter, Android и iOS, сказано в [руководстве по выбору пакета](../guides/choosing-a-surface.mdx) (на английском).

Если удобнее начать со своего языка программирования, откройте страницы на русском о [SDK сканера QR-кодов](https://qrcode-ai.com/ru-RU/%D1%81%D0%BA%D0%B0%D0%BD%D0%B5%D1%80-qr-%D0%BA%D0%BE%D0%B4%D0%B0/sdk) и [SDK сканера штрихкодов](https://qrcode-ai.com/ru-RU/%D1%81%D0%BA%D0%B0%D0%BD%D0%B5%D1%80-%D1%88%D1%82%D1%80%D0%B8%D1%85%D0%BA%D0%BE%D0%B4%D0%BE%D0%B2/sdk): там описан каждый пакет и есть первый пример кода.

### Редакторы, браузер и автоматизация

| Где | Что можно сделать |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner), для похожих редакторов [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) | Щёлкнуть изображение в проекте правой кнопкой и увидеть текст каждого кода<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/ru/firefox/addon/qr-code-barcode-scanner/)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | Считать QR-код или штрихкод с веб-страницы, снимка экрана или из файла |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | Вставить в заметку текст кодов с изображения из вашего хранилища |
| [WordPress](https://ru.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | Добавить сканер на страницу сайта с помощью блока или шорткода |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | Добавить модуль сканера на страницы сайта |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | Остановить выпуск, если на изображении в репозитории нет нужного кода |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | Считывать изображения в рабочем процессе на своём сервере. Устанавливается из меню community nodes:<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | Считывать изображения, которые проходят через поток<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | Щёлкнуть правой кнопкой изображение, которое лежит рядом с блокнотами<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [ИИ-агенты для кода](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | Поручить ИИ-агенту прочитать коды на изображении проекта через сервер MCP<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

В [полном списке](../../distribution/README.md) (на английском) указано состояние каждого пакета и расширения.

## Сканирование камерой

На веб-странице пакет WebAssembly включает камеру, на телефоне выбирает заднюю и считывает изображение кадр за кадром:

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

Функции `showCodes` и `showMessage` вы пишете сами. Браузер включает камеру только на странице HTTPS или на `localhost` и только с согласия посетителя, а считанная ссылка никогда не открывается сама. В [руководстве для браузера](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (на английском) показано и то, как обвести рамкой каждый код в кадре.

## Проверка качества QR-кода

QR-код может читаться на экране и перестать читаться в мелкой печати. Профиль `full` проверяет размер, размытие, контраст, перспективу, поворот, освещение, белое поле и запас коррекции ошибок. В итоге вы получаете оценку от 0 до 100 и советы. В скрипте эта строка выполнится успешно, только если афиша наберёт не меньше 70:

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| Профиль | Когда выбирать |
|---|---|
| `full` | По умолчанию: самый тщательный поиск и оценка качества |
| `fast` | Быстрый ответ для чётких изображений |
| `frame` | Кадры с камеры, без оценки |

Измерения опираются на стандарт ISO 15415 и не заменяют сертификацию. [Как считается оценка](../SCORING.md), рассказано на английском.

## Поддерживаемые форматы

| Группа | Форматы |
|---|---|
| QR-коды | QR Code, Micro QR, прямоугольный Micro QR (rMQR) |
| Другие двумерные коды | Data Matrix, Aztec, PDF417, MaxiCode |
| Торговля | EAN-13, EAN-8, UPC-A, UPC-E |
| Другие штрихкоды | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

Сканер может пропустить код Aztec, который находится не в центре изображения, а также сильно наклонённый Aztec или PDF417. Не знаете, как называется код? В руководстве есть [изображение каждого формата на настоящем предмете](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) (на английском).

## Частые ошибки

| Что вы видите | Почему | Что делать |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | Это файл PDF, фото HEIC или веб-страница, сохранённая как `.png` | Сохраните изображение в PNG, JPEG, WebP или GIF |
| `exceeds limit`<br>`QRS-002` или `QRS-003` | Сторона изображения больше 10&nbsp;000 пикселей или всё изображение больше 64&nbsp;миллионов пикселей | Уменьшите изображение или повысьте предел для файлов, которым доверяете |
| `buffer length … does not match expected …`<br>`QRS-004` | Кадр с камеры не в формате RGBA | Передайте ровно `width * height * 4` байт в порядке RGBA |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | Названия форматов должны совпадать с названиями в отчёте | Напишите `qr_code`. В сообщении об ошибке перечислены все названия |
| Не хватает кодов, а `trace.budget_exhausted` равно `true` | Поиск остановлен по истечении времени | Дайте больше времени: `--budget-ms 0`, в JavaScript `budgetMs: 0`, в Python `budget_ms=0` |

## Частые вопросы

**Я вижу код, почему сканер его не находит?**<br>Чаще всего код слишком мелкий, размытый, обрезанный или напечатан без белого поля. Сфотографируйте код ближе и строго спереди, затем повторите попытку с параметром `--budget-ms 0`. Восемь причин с изображениями: [почему не сканируется QR-код](https://qrcode-ai-com.github.io/ru/ne-skaniruetsya-qr-kod/).

**Можно ли считать несколько кодов с одного фото?**<br>Да. За одно сканирование сканер ищет все форматы и возвращает каждый код с его положением. Если нужны только некоторые форматы, перечислите их: `--formats ean13,code128`.

**А если QR-код повреждён или закрыт логотипом?**<br>Обычно он читается, потому что коррекция ошибок восстанавливает недостающую часть. Если закрыто слишком много, текст не вернёт ни один сканер.

**Отправляются ли мои изображения в интернет?**<br>Нет. Сканер работает внутри вашей программы, не открывает соединений и не отправляет изображения. Сеть нужна только для установки.

**Как прочитать QR-код в файле PDF?**<br>Сначала превратите каждую страницу в изображение, например командой `pdftoppm -r 200 -png file.pdf page`, а затем прочитайте эти изображения.

**Он бесплатный? И для коммерческого продукта тоже?**<br>Да. Достаточно сохранить тексты лицензий, которые идут вместе с пакетом.

## QR Code AI

Этот движок написан для QR Code AI. Если нужно отсканировать код прямо сейчас, откройте [сканер QR-кода онлайн](https://qrcode-ai.com/ru-RU/%D1%81%D0%BA%D0%B0%D0%BD%D0%B5%D1%80-qr-%D0%BA%D0%BE%D0%B4%D0%B0) или [сканер штрихкодов онлайн](https://qrcode-ai.com/ru-RU/%D1%81%D0%BA%D0%B0%D0%BD%D0%B5%D1%80-%D1%88%D1%82%D1%80%D0%B8%D1%85%D0%BA%D0%BE%D0%B4%D0%BE%D0%B2). Оба работают с камерой, файлом или вставленным изображением, без регистрации. Для iPhone и Android есть [приложение для сканирования QR-кодов](https://qrcode-ai.com/ru-RU/%D1%81%D0%BA%D0%B0%D0%BD%D0%B5%D1%80-qr-%D0%BA%D0%BE%D0%B4%D0%B0/app) и [приложение для сканирования штрихкодов](https://qrcode-ai.com/ru-RU/%D1%81%D0%BA%D0%B0%D0%BD%D0%B5%D1%80-%D1%88%D1%82%D1%80%D0%B8%D1%85%D0%BA%D0%BE%D0%B4%D0%BE%D0%B2/app): бесплатные, без рекламы и работают без интернета.

Этот проект только считывает коды, но не создаёт их. Для этого можно [создать QR-код](https://qrcode-ai.com/ru-RU/%D1%81%D0%BE%D0%B7%D0%B4%D0%B0%D1%82%D1%8C-qr-%D0%BA%D0%BE%D0%B4) со своим логотипом и цветами или открыть [генератор штрихкодов](https://qrcode-ai.com/ru-RU/%D0%B3%D0%B5%D0%BD%D0%B5%D1%80%D0%B0%D1%82%D0%BE%D1%80-%D1%88%D1%82%D1%80%D0%B8%D1%85%D0%BA%D0%BE%D0%B4%D0%BE%D0%B2) для EAN-13, UPC-A, Code 128 или Data Matrix. Руководства на русском показывают, как добавить [считывание QR-кодов](https://qrcode-ai.com/ru-RU/%D1%81%D0%BA%D0%B0%D0%BD%D0%B5%D1%80-qr-%D0%BA%D0%BE%D0%B4%D0%B0/integrations) и [считывание штрихкодов](https://qrcode-ai.com/ru-RU/%D1%81%D0%BA%D0%B0%D0%BD%D0%B5%D1%80-%D1%88%D1%82%D1%80%D0%B8%D1%85%D0%BA%D0%BE%D0%B4%D0%BE%D0%B2/integrations) в программы, которыми вы пользуетесь. Всё остальное на [qrcode-ai.com](https://qrcode-ai.com/ru-RU).

## Документация, помощь и лицензия

Есть краткое руководство на русском: [как сканировать QR-код или штрихкод по фото](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/ru).

Подробная документация на английском: [руководство и уроки](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), [команда `qrscan`](../api/cli.mdx), страницы о [Node.js](../api/node.mdx), [браузере](../api/wasm.mdx), [Python](https://qrcode-barcode-scanner.readthedocs.io/en/latest/) и [Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/), [все поля отчёта](../api/report.mdx) и [сравнение с другими сканерами](../comparison.mdx).

Какой-то код не читается? Откройте [обращение](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues), приложите фото и укажите свою версию. Об уязвимостях сообщайте по правилам из [политики безопасности](../../SECURITY.md) (на английском).

Исходный код проекта распространяется по [лицензии MIT](../../LICENSE), а пакеты с движком по `MIT AND Apache-2.0 AND ISC`. Их можно использовать, изменять и распространять, в том числе в платных продуктах, если сохранить тексты лицензий. В [руководстве по лицензиям](../../LICENSING.md) (на английском) разобран каждый пакет.

<sub>Названия и логотипы языков и инструментов принадлежат их владельцам. Они лишь указывают на инструмент и не означают партнёрства. Бренды, концерт и цены на изображениях вымышлены.</sub>
