<p align="center">
  <b>繁&NoBreak;體&NoBreak;中&NoBreak;文</b>&nbsp;· <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>其他語言</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/zh-TW">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-zh-TW-dark.webp?v=f3cc05abab6c">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-zh-TW-light.webp?v=377ed1bd0988" alt="同一個以 Rust 撰寫的引擎，讀出演唱會海報上的 QR Code、飲料罐上的 EAN-13 條碼，以及登機證上的 Aztec 碼，可用於 Rust、Node.js、瀏覽器、Python、Go、PHP 與命令列" width="100%">
    </picture>
  </a>
</p>

<div lang="zh-TW">

# QR Code 掃描器與條碼掃描器，開放原始碼

這是一套開放原始碼的 QR Code 掃描器與條碼掃描器，可以在您的電腦上執行，也可以放進您自己的程式。給它一張照片、螢幕截圖或相機畫面，就能取得其中每個 QR Code 與條碼的內容、格式和位置。您可以使用 `qrscan` 指令，或是 JavaScript、Python、Rust、.NET、Go、PHP、Swift、Kotlin 與 Flutter 的函式庫。讀取全程在您的裝置上完成，不會把任何圖片傳送出去。

[![版本](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=%E7%89%88%E6%9C%AC&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![MIT 授權](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=%E6%8E%88%E6%AC%8A)](../../LICENSING.md)

[快速開始](#快速開始) · [圖片範例](#圖片範例) · [安裝](#安裝) · [相機](#用相機掃描) · [支援格式](#支援的格式) · [錯誤](#常見錯誤) · [問答](#常見問題)

## 可以用來做什麼

- **包裹與庫存。** 拍下標籤，就能取得貨運單號與料號，不必重新輸入。
- **架上商品。** 讀出商品的 EAN-13 號碼，或包裝盒上 GS1 Data Matrix 裡的 GTIN、批號與有效期限。
- **票券與登機證。** 讀出 QR Code、Aztec 與 PDF417 的內容。票券是否有效，再由您的系統判斷。
- **海報、菜單與包裝。** 印刷之前，先確認加了標誌與顏色的 QR Code 還掃得出來。
- **螢幕截圖。** 直接取出畫面上 QR Code 的連結，不必拿出手機。

## 快速開始

<p align="center">
  <a href="../assets/scenes/zh-tw/parcel.jpg"><img src="../assets/scenes/zh-tw/parcel.jpg" alt="甜柿與紅茶之間的灰綠色包裹，標籤的黃底上有深綠色的 QR Code，下方是一條長長的條碼" width="100%"></a>
</p>

這箱甜柿與紅茶的標籤上有一個 QR Code 和一個條碼。在 macOS 或 Linux 上用 Homebrew 安裝 `qrscan`（[Windows 與其他系統](#命令列)），然後讀取這張圖片：

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/zh-tw/parcel.jpg
qrscan parcel.jpg --plain
```

掃描一次，兩個碼都讀到了：QR Code 裡的連結，以及條碼裡的料號。

```text
qr_code	https://qrcode-ai.com/zh-TW
code128	STOCK-4827
```

這裡用 `--plain` 為每個碼輸出一行，包含它的格式和內容。不用 `--plain` 時，`qrscan parcel.jpg` 會以 JSON 輸出完整報告，包含每個碼在圖片中的位置；`qrscan parcel.jpg --pretty` 則顯示容易閱讀的摘要。

想先試用、不想安裝？這個[示範頁面](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/zh-tw/)會用同一個引擎，直接在瀏覽器裡讀取您的圖片。

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/zh-tw/videos/rust-read-qr-codes-barcodes-image/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="看掃描器如何運作" width="640"></a>
</p>

**[看掃描器如何運作](https://qrcode-ai-com.github.io/zh-tw/videos/rust-read-qr-codes-barcodes-image/)**<br>
這支影片慢慢走進一次掃描的內部：方塊、角、字母，以及櫻桃汁滴到碼上時會發生什麼事。附中文字幕。<!-- /qrcode-ai-readme-film:v1 -->

## 圖片範例

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/zh-tw/market.jpg"><img src="../assets/scenes/zh-tw/market.jpg" alt="從上方俯視的市場攤位：橘子、大白菜、青蔥、三張標籤與一張收據，上面共印有五個碼" width="100%"></a>
      <p><b>一次讀取多個碼</b><br>三張標籤加一張收據，五個碼，五種格式：</p>
      <p>QR Code：<code>https://qrcode-ai.com/zh-TW</code><br>EAN-13：<code>2400612002405</code><br>Data Matrix：<code>XIANG-07</code><br>Code 128：<code>48120612</code><br>Aztec：<code>TWD 320</code>，意思是「320 元」</p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="紫色牆上一張褪色的海報，QR Code 只剩下米色底上的淡紫色" width="100%"></a>
      <p><b>褪色的碼</b><br>這張海報曬了好幾個月的太陽，油墨已經變淡。QR Code 仍然讀得到，但分數降到 55 分（滿分 100 分）。海報<a href="../assets/samples/poster-clear.jpg">全新時</a>是 92 分。</p>
      <p>QR Code：<code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="畫著狐狸的血橙汽水罐，側面印有清晰的條碼" width="100%"></a>
      <p><b>清晰的條碼</b><br>一罐血橙汽水，就像在收銀台前一樣。掃描器會讀出全部十三位數字：</p>
      <p>EAN-13：<code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="陽光灑落的咖啡店桌上有一杯咖啡和一個可頌，畫面中沒有任何碼" width="100%"></a>
      <p><b>沒有碼</b><br>只有咖啡和可頌，沒有東西可讀。<code>detections</code> 清單是空的，<code>qrscan</code> 以結束代碼 <code>1</code> 結束。這是答案，不是故障。</p>
    </td>
  </tr>
</table>

想親自讀取市場的圖片，請用 `--budget-ms 0` 取消時間限制：

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/zh-tw/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

八張[範例圖片](../assets/scenes/README.md)與每個碼的確切內容都在儲存庫裡（英文）。

## 安裝

所有套件都使用同一個引擎，報告的結構也完全一致。目前可安裝的版本是 0.16.0。各套件與擴充功能商店的頁面大多是英文。

### 命令列

在 macOS 與 Linux 上，從 [Homebrew 儲存庫](https://github.com/qrcode-ai-com/homebrew-tap)執行 `brew install qrcode-ai-com/tap/qrscan` 即可安裝。在 Windows 上請使用 [Scoop 儲存庫](https://github.com/qrcode-ai-com/scoop-bucket)：

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

另外也有 Debian、Ubuntu、Fedora、Arch Linux、Nix 與 Termux 的套件，各系統的指令請見[安裝頁面](https://qrcode-ai-com.github.io/zh-tw/install-qr-code-scanner/)。

### JavaScript

[Node.js](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) 與[瀏覽器](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm)各有一個套件，瀏覽器的版本以 WebAssembly 執行：

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

用 Node.js 讀取包裹的圖片：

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

在網頁中，`file` 是訪客選擇的檔案，這個檔案不會離開訪客的瀏覽器：

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

用 `pip` 安裝 [PyPI 上的套件](https://pypi.org/project/qrcode-barcode-scanner/)：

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

引擎本身是 [crates.io 上的函式庫](https://crates.io/crates/qrcode-barcode-scanner)：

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

### Docker 容器

這個[公開映像檔](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner)不需要網路，就能讀取目前資料夾裡的照片，支援 Linux AMD64 與 ARM64：

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### 行動應用程式與其他語言

| 適用 | 安裝方式 |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android（Kotlin）<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS 與 macOS（Swift）<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C# 與 .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

Go 與 PHP 套件會呼叫 `qrscan` 指令，請先安裝這個指令。使用 Android 時，請在 Gradle 加入儲存庫 `https://jitpack.io`。Flutter、Android 與 iOS 套件在哪些系統上測試過，請見[套件選擇指南](../guides/choosing-a-surface.mdx)（英文）。

想從您使用的程式語言開始，請看繁體中文的 [QR Code 掃描器 SDK](https://qrcode-ai.com/zh-TW/qr-code-%E6%8E%83%E6%8F%8F%E5%99%A8/sdk) 與[條碼掃描器 SDK](https://qrcode-ai.com/zh-TW/%E6%A2%9D%E7%A2%BC%E6%8E%83%E6%8F%8F%E5%99%A8/sdk) 頁面：裡面逐一介紹每個套件，並附上第一個程式碼範例。

### 編輯器、瀏覽器與自動化

| 使用環境 | 可以做的事 |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner)，類似的編輯器請用 [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) | 在專案中的圖片上按右鍵，就會顯示每個碼的內容<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/zh-TW/firefox/addon/qr-code-barcode-scanner/)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | 讀取網頁、螢幕截圖或檔案中的 QR Code 與條碼 |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | 把儲存庫（vault）中圖片裡的碼轉成文字，插入筆記 |
| [WordPress](https://tw.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | 用區塊或短代碼，在網站頁面加入掃描器 |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | 在網站頁面加入掃描器模組 |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | 儲存庫的圖片少了應有的碼時，停止發行 |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | 在您自己伺服器的工作流程中讀取圖片，請從 community nodes 選單安裝：<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | 讀取經過流程的圖片<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | 在筆記本旁的圖片上按右鍵即可讀取<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [程式設計代理](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | 讓 AI 代理透過 MCP 伺服器讀取專案圖片中的碼<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

[完整清單](../../distribution/README.md)（英文）列出每個套件與擴充功能目前的狀態。

## 用相機掃描

在網頁中，WebAssembly 套件會開啟相機，在手機上選擇後鏡頭，並逐格讀取畫面：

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

`showCodes` 與 `showMessage` 是由您自己撰寫的函式。瀏覽器只會在 HTTPS 頁面或 `localhost` 上，並經訪客同意後才開啟相機；讀到的連結絕不會自動開啟。[瀏覽器指南](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera)（英文）也說明如何在畫面中框出每個碼。

## 檢查 QR Code 的品質

在螢幕上掃得到的 QR Code，縮小印刷後可能就掃不到了。`full` 設定檔會測試尺寸、模糊、對比、透視、旋轉、光線、留白與錯誤修正的餘裕，給出 0 到 100 分的分數與建議。在指令碼中，只有海報達到 70 分以上，這一行才會成功：

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| 設定檔 | 適合的情況 |
|---|---|
| `full` | 預設值：搜尋最仔細，並評定品質分數 |
| `fast` | 圖片清晰時，更快得到結果 |
| `frame` | 相機畫面，不評分 |

這些測量參考 ISO 15415，但不能取代正式認證。[分數的計算方式](../SCORING.md)以英文說明。

## 支援的格式

| 類別 | 格式 |
|---|---|
| QR Code | QR Code、Micro QR、長方形 Micro QR（rMQR） |
| 其他二維條碼 | Data Matrix、Aztec、PDF417、MaxiCode |
| 零售 | EAN-13、EAN-8、UPC-A、UPC-E |
| 其他條碼 | Code 128、Code 39、Code 93、Codabar、ITF、GS1 DataBar、GS1 DataBar Limited、GS1 DataBar Expanded、Telepen |

不在圖片中央的 Aztec 碼，或是傾斜得很厲害的 Aztec 與 PDF417，可能會漏讀。不確定手上的碼叫什麼名字？指南裡有[每種格式印在實物上的圖片](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats)（英文）。

## 常見錯誤

| 看到的訊息 | 原因 | 解決方法 |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | 檔案是 PDF、HEIC 照片，或是存成 `.png` 的網頁 | 請轉成 PNG、JPEG、WebP 或 GIF |
| `exceeds limit`<br>`QRS-002` 或 `QRS-003` | 圖片有一邊超過 10,000 像素，或整張超過 6,400 萬像素 | 請縮小圖片；如果檔案來源可信，也可以提高上限 |
| `buffer length … does not match expected …`<br>`QRS-004` | 相機畫面不是 RGBA 格式 | 請依 RGBA 順序傳入剛好 `width * height * 4` 個位元組 |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | 格式名稱必須與報告中的名稱相同 | 請寫 `qr_code`。錯誤訊息會列出所有名稱 |
| 少了幾個碼，而且 `trace.budget_exhausted` 是 `true` | 達到時間限制，搜尋提前停止 | 請給它更多時間：`--budget-ms 0`，JavaScript 用 `budgetMs: 0`，Python 用 `budget_ms=0` |

## 常見問題

**明明看得到碼，為什麼找不到？**<br>多半是因為碼太小、模糊、被裁切，或印刷時四周沒有留白。請靠近一點、從正面重拍，再加上 `--budget-ms 0` 試一次。八個原因，附照片：[手機為什麼掃不到 QR Code](https://qrcode-ai-com.github.io/zh-tw/qr-code-not-scanning/)。

**一張照片可以讀取多個碼嗎？**<br>可以。每次掃描都會尋找所有格式，並回傳每個碼及其位置。如果只需要特定格式，請寫出名稱：`--formats ean13,code128`。

**QR Code 破損或被標誌遮住也讀得到嗎？**<br>通常可以，因為錯誤修正會補回缺少的部分。如果遮住的範圍太大，任何讀取器都無法還原內容。

**我的圖片會傳到網路上嗎？**<br>不會。掃描器在您的程式裡執行，不會建立任何連線，也不會傳送任何圖片。只有安裝時需要網路。

**怎麼讀取 PDF 裡的 QR Code？**<br>先把每一頁轉成圖片，例如 `pdftoppm -r 200 -png file.pdf page`，再讀取這些圖片。

**免費嗎？商業產品也可以用嗎？**<br>免費，商業產品也可以使用，只要保留套件隨附的授權條款即可。

## QR Code AI

這個引擎是為 QR Code AI 撰寫的。如果想馬上掃描，請開啟[線上 QR Code 掃描器](https://qrcode-ai.com/zh-TW/qr-code-%E6%8E%83%E6%8F%8F%E5%99%A8)或[線上條碼掃描器](https://qrcode-ai.com/zh-TW/%E6%A2%9D%E7%A2%BC%E6%8E%83%E6%8F%8F%E5%99%A8)：兩者都支援相機、檔案與貼上的圖片，而且不需要帳號。iPhone 與 Android 上有 [QR Code 掃描器 App](https://qrcode-ai.com/zh-TW/qr-code-%E6%8E%83%E6%8F%8F%E5%99%A8/app) 與[條碼掃描器 App](https://qrcode-ai.com/zh-TW/%E6%A2%9D%E7%A2%BC%E6%8E%83%E6%8F%8F%E5%99%A8/app)，免費、沒有廣告，離線也能使用。

這個專案只讀取碼，不產生碼。需要新的碼時，您可以[製作 QR Code](https://qrcode-ai.com/zh-TW/QR-Code%E7%94%A2%E7%94%9F%E5%99%A8)，加上自己的標誌與顏色；也可以用[條碼產生器](https://qrcode-ai.com/zh-TW/%E6%A2%9D%E7%A2%BC%E7%94%A2%E7%94%9F%E5%99%A8)製作 EAN-13、UPC-A、Code 128 或 Data Matrix。繁體中文指南會說明如何在您使用的軟體中加入 [QR Code 讀取](https://qrcode-ai.com/zh-TW/qr-code-%E6%8E%83%E6%8F%8F%E5%99%A8/integrations)與[條碼讀取](https://qrcode-ai.com/zh-TW/%E6%A2%9D%E7%A2%BC%E6%8E%83%E6%8F%8F%E5%99%A8/integrations)功能。其他內容都在 [qrcode-ai.com](https://qrcode-ai.com/zh-TW)。

## 文件、協助與授權

另有中文簡短指南：[從照片讀取 QR Code 或條碼](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/zh-tw)。

詳細文件為英文：[指南與教學](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner)、[`qrscan` 指令](../api/cli.mdx)、[Node.js](../api/node.mdx)、[瀏覽器](../api/wasm.mdx)、[Python](https://qrcode-barcode-scanner.readthedocs.io/en/latest/) 與 [Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/) 的頁面、[報告的所有欄位](../api/report.mdx)，以及[與其他讀取器的比較](../comparison.mdx)。

有掃不出來的碼嗎？請開一個 [issue](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues)，附上照片與您使用的版本。安全性漏洞請依照[安全性政策](../../SECURITY.md)（英文）回報。

專案的原始碼採用 [MIT 授權](../../LICENSE)，內含引擎的套件採用 `MIT AND Apache-2.0 AND ISC`。只要保留授權條款，您就可以使用、修改與再散佈，付費產品也包括在內。[授權指南](../../LICENSING.md)（英文）逐一說明每個套件。

<sub>各語言與工具的名稱及標誌屬於其擁有者，在此僅用來指明該工具，不代表合作關係。圖片中的品牌、活動與價格皆為虛構。</sub>

</div>
