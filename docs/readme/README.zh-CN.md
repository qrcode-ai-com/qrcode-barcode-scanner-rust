<p align="center">
  <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <b>简&NoBreak;体&NoBreak;中&NoBreak;文</b>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>其他语言</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/zh-CN">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-zh-CN-dark.webp?v=8b0f742348b5">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-zh-CN-light.webp?v=83dc4ffe9f2d" alt="用 Rust 编写的同一个引擎，读出演唱会海报上的二维码、饮料罐上的 EAN-13 条形码和登机牌上的 Aztec 码，可用于 Rust、Node.js、浏览器、Python、Go、PHP 和命令行" width="100%">
    </picture>
  </a>
</p>

<div lang="zh-CN">

# 开源的二维码扫描器和条形码扫描器

这是一款开源的二维码扫描器和条形码扫描器，可以在你自己的电脑上运行，也可以放进你自己的程序。给它一张照片、一张截图或一帧摄像头画面，就能得到其中每个二维码和条形码的内容、格式和位置。你可以使用 `qrscan` 命令，也可以使用 JavaScript、Python、Rust、.NET、Go、PHP、Swift、Kotlin 和 Flutter 的库。识别全部在你的设备上完成，不会把任何图片发送出去。

[![版本](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=%E7%89%88%E6%9C%AC&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![MIT 许可证](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=%E8%AE%B8%E5%8F%AF%E8%AF%81)](../../LICENSING.md)

[快速开始](#快速开始) · [图片示例](#图片示例) · [安装](#安装) · [摄像头](#用摄像头扫码) · [支持格式](#支持的格式) · [错误](#常见错误) · [问答](#常见问题)

## 能用来做什么

- **包裹和库存。** 给标签拍张照，就能得到运单号和物料编码，不用再手动输入。
- **货架上的商品。** 读出商品的 EAN-13 编号，或者包装盒上 GS1 Data Matrix 里的 GTIN、批号和有效期。
- **门票和登机牌。** 读出二维码、Aztec 和 PDF417 里的内容。票是否有效，再由你自己的系统判断。
- **海报、菜单和包装。** 付印之前，先确认加了标志和颜色的二维码还能扫出来。
- **截图。** 直接取出屏幕上二维码里的链接，不用掏出手机。

## 快速开始

<p align="center">
  <a href="../assets/scenes/zh-cn/parcel.jpg"><img src="../assets/scenes/zh-cn/parcel.jpg" alt="甜柿和红茶之间的灰绿色包裹，标签的浅粉色底上印着深红色二维码，下面是一条长长的条形码" width="100%"></a>
</p>

这箱甜柿和红茶的标签上有一个二维码和一个条形码。在 macOS 或 Linux 上用 Homebrew 安装 `qrscan`（[Windows 和其他系统](#命令行)），然后读取这张图片：

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/zh-cn/parcel.jpg
qrscan parcel.jpg --plain
```

扫描一次，两个码都读到了：二维码里的链接，以及条形码里的物料编码。

```text
qr_code	https://qrcode-ai.com/zh-CN
code128	STOCK-4827
```

这里用 `--plain` 为每个码输出一行，包含它的格式和内容。不用 `--plain` 时，`qrscan parcel.jpg` 会以 JSON 输出完整报告，包括每个码在图片中的位置；`qrscan parcel.jpg --pretty` 则显示便于阅读的摘要。

想先试试，不想安装？这个[演示页面](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/zh-cn/)用同一个引擎，直接在浏览器里识别你的图片。

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/zh-cn/videos/rust-read-qr-codes-barcodes-image/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="看扫描器如何工作" width="640"></a>
</p>

**[看扫描器如何工作](https://qrcode-ai-com.github.io/zh-cn/videos/rust-read-qr-codes-barcodes-image/)**<br>
本视频慢慢走进一次扫描的内部：方块、角、字母，以及樱桃汁滴到码上时会发生什么。配中文字幕。<!-- /qrcode-ai-readme-film:v1 -->

## 图片示例

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/zh-cn/market.jpg"><img src="../assets/scenes/zh-cn/market.jpg" alt="从上方俯视的集市摊位：橘子、大白菜、小葱、三张标签和一张小票，上面一共印着五个码" width="100%"></a>
      <p><b>一次读取多个码</b><br>三张标签加一张小票，五个码，五种格式：</p>
      <p>二维码：<code>https://qrcode-ai.com/zh-CN</code><br>EAN-13：<code>2400612002405</code><br>Data Matrix：<code>XIANG-07</code><br>Code 128：<code>48120612</code><br>Aztec：<code>CNY 45.00</code>，意思是“45.00 元”</p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="紫色墙上一张褪色的海报，二维码只剩下米色底上的淡紫色" width="100%"></a>
      <p><b>褪色的码</b><br>这张海报晒了好几个月，油墨已经变淡。二维码还能读出来，但分数降到了 55 分（满分 100 分）。海报<a href="../assets/samples/poster-clear.jpg">刚贴上时</a>是 92 分。</p>
      <p>二维码：<code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="画着狐狸的血橙汽水罐，侧面印着清晰的条形码" width="100%"></a>
      <p><b>清晰的条形码</b><br>一罐血橙汽水，就像在收银台前一样。扫描器读出了全部十三位数字：</p>
      <p>EAN-13：<code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="阳光下的咖啡馆桌上放着一杯咖啡和一个可颂，画面里没有任何码" width="100%"></a>
      <p><b>没有码</b><br>只有咖啡和可颂，没有东西可读。<code>detections</code> 列表为空，<code>qrscan</code> 以退出码 <code>1</code> 结束。这是一个答案，不是故障。</p>
    </td>
  </tr>
</table>

想自己读取集市的图片，请用 `--budget-ms 0` 取消时间限制：

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/zh-cn/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

八张[示例图片](../assets/scenes/README.md)和每个码的准确内容都在仓库里（英文）。

## 安装

所有软件包都使用同一个引擎，报告的结构也完全一致。目前可以安装的版本是 0.16.0。各软件包和扩展商店的页面大多是英文。

### 命令行

在 macOS 和 Linux 上，从 [Homebrew 仓库](https://github.com/qrcode-ai-com/homebrew-tap)运行 `brew install qrcode-ai-com/tap/qrscan` 即可安装。在 Windows 上请使用 [Scoop 仓库](https://github.com/qrcode-ai-com/scoop-bucket)：

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

另外还有 Debian、Ubuntu、Fedora、Arch Linux、Nix 和 Termux 的软件包，各系统的命令见[安装页面](https://qrcode-ai-com.github.io/zh-cn/install-qr-code-scanner/)。

### JavaScript

[Node.js](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) 和[浏览器](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm)各有一个软件包，浏览器版通过 WebAssembly 运行：

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

用 Node.js 读取包裹的图片：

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

在网页中，`file` 是访问者选择的文件，它不会离开访问者的浏览器：

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

用 `pip` 安装 [PyPI 上的软件包](https://pypi.org/project/qrcode-barcode-scanner/)：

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

引擎本身是 [crates.io 上的一个库](https://crates.io/crates/qrcode-barcode-scanner)：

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

这个[公开镜像](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner)不需要网络，就能读取当前文件夹里的照片，支持 Linux AMD64 和 ARM64：

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### 移动应用和其他语言

| 适用于 | 安装方式 |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android（Kotlin）<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS 和 macOS（Swift）<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C# 和 .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

Go 和 PHP 的软件包会调用 `qrscan` 命令，请先安装这个命令。在 Android 上，请在 Gradle 中添加仓库 `https://jitpack.io`。Flutter、Android 和 iOS 的软件包在哪些系统上测试过，见[软件包选择指南](../guides/choosing-a-surface.mdx)（英文）。

想从你使用的编程语言开始，请看简体中文的[二维码扫描器 SDK](https://qrcode-ai.com/zh-CN/er-wei-ma-sao-miao-qi/sdk) 和[条形码扫描器 SDK](https://qrcode-ai.com/zh-CN/tiao-xing-ma-sao-miao-qi/sdk) 页面：里面逐一介绍每个软件包，并附有第一个代码示例。

### 编辑器、浏览器和自动化

| 在哪里用 | 能做什么 |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner)，类似的编辑器请用 [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) | 右键点击项目中的图片，就会显示每个码的内容<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/zh-CN/firefox/addon/qr-code-barcode-scanner/)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | 读取网页、截图或文件中的二维码和条形码 |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | 读取仓库（vault）里图片中的码，把文字插入笔记 |
| [WordPress](https://cn.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | 用区块或短代码，在网站页面中加入扫描器 |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | 在网站页面中加入扫描器模块 |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | 仓库里的图片缺少应有的码时，停止发布 |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | 在你自己服务器的工作流中读取图片，从 community nodes 菜单安装：<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | 读取流经流程的图片<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | 右键点击与笔记本放在一起的图片即可读取<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [编程智能体](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | 让 AI 智能体通过 MCP 服务器读取项目图片中的码<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

[完整列表](../../distribution/README.md)（英文）列出了每个软件包和扩展的当前状态。

## 用摄像头扫码

在网页中，WebAssembly 软件包会打开摄像头，在手机上选用后置摄像头，并逐帧识别画面：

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

`showCodes` 和 `showMessage` 是由你自己编写的函数。浏览器只会在 HTTPS 页面或 `localhost` 上，并在访问者同意后才打开摄像头；读到的链接绝不会自动打开。[浏览器指南](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera)（英文）还介绍了如何在画面中框出每个码。

## 检查二维码的质量

在屏幕上能扫出来的二维码，缩小印刷后可能就扫不出来了。`full` 配置会测试尺寸、模糊、对比度、透视、旋转、光线、留白和纠错余量，给出 0 到 100 分的分数和建议。在脚本中，只有海报达到 70 分以上，这一行才会成功：

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| 配置 | 适用情况 |
|---|---|
| `full` | 默认：查找最仔细，并给出质量分数 |
| `fast` | 图片清晰时更快得到结果 |
| `frame` | 摄像头画面，不打分 |

这些测量参考了 ISO 15415，但不能代替正式认证。[分数的计算方法](../SCORING.md)用英文说明。

## 支持的格式

| 类别 | 格式 |
|---|---|
| 二维码（QR） | QR Code、Micro QR、矩形 Micro QR（rMQR） |
| 其他二维条码 | Data Matrix、Aztec、PDF417、MaxiCode |
| 零售 | EAN-13、EAN-8、UPC-A、UPC-E |
| 其他条形码 | Code 128、Code 39、Code 93、Codabar、ITF、GS1 DataBar、GS1 DataBar Limited、GS1 DataBar Expanded、Telepen |

不在图片中央的 Aztec 码，或者倾斜得很厉害的 Aztec 和 PDF417，可能会漏读。不确定手上的码叫什么？指南里有[每种格式印在实物上的图片](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats)（英文）。

## 常见错误

| 看到的提示 | 原因 | 解决办法 |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | 文件是 PDF、HEIC 照片，或者保存成 `.png` 的网页 | 请转换成 PNG、JPEG、WebP 或 GIF |
| `exceeds limit`<br>`QRS-002` 或 `QRS-003` | 图片有一边超过 10,000 像素，或者整张超过 6,400 万像素 | 请缩小图片；如果文件来源可信，也可以提高上限 |
| `buffer length … does not match expected …`<br>`QRS-004` | 摄像头画面不是 RGBA 格式 | 请按 RGBA 顺序传入正好 `width * height * 4` 个字节 |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | 格式名称必须与报告中的名称一致 | 请写 `qr_code`。错误信息会列出所有名称 |
| 少了几个码，并且 `trace.budget_exhausted` 为 `true` | 达到时间限制，查找提前停止 | 请给它更多时间：`--budget-ms 0`，JavaScript 用 `budgetMs: 0`，Python 用 `budget_ms=0` |

## 常见问题

**明明能看到码，为什么找不到？**<br>多半是因为码太小、模糊、被裁掉一部分，或者印刷时四周没有留白。请靠近一些，从正面重新拍摄，再加上 `--budget-ms 0` 试一次。八个原因，附照片：[二维码为什么扫不出来](https://qrcode-ai-com.github.io/zh-cn/qr-code-not-scanning/)。

**一张照片能读取多个码吗？**<br>能。每次扫描都会查找所有格式，并返回每个码及其位置。如果只需要某几种格式，请写出名称：`--formats ean13,code128`。

**二维码破损或者被标志遮住，还能读吗？**<br>通常可以，因为纠错功能会补全缺失的部分。如果遮住的面积太大，任何读取器都无法还原内容。

**我的图片会上传到网上吗？**<br>不会。扫描器在你的程序里运行，不建立任何连接，也不发送任何图片。只有安装时需要网络。

**怎么读取 PDF 里的二维码？**<br>先把每一页转换成图片，例如 `pdftoppm -r 200 -png file.pdf page`，再读取这些图片。

**免费吗？商业产品也能用吗？**<br>免费，商业产品也可以使用，只要保留软件包附带的许可证文本即可。

## QR Code AI

这个引擎是为 QR Code AI 编写的。如果想马上扫码，请打开[在线二维码扫描器](https://qrcode-ai.com/zh-CN/er-wei-ma-sao-miao-qi)或[在线条形码扫描器](https://qrcode-ai.com/zh-CN/tiao-xing-ma-sao-miao-qi)：两者都支持摄像头、文件和粘贴的图片，而且不需要账号。iPhone 和 Android 上有[二维码扫描器 App](https://qrcode-ai.com/zh-CN/er-wei-ma-sao-miao-qi/app) 和[条形码扫描器 App](https://qrcode-ai.com/zh-CN/tiao-xing-ma-sao-miao-qi/app)，免费、没有广告，离线也能用。

这个项目只读取码，不生成码。需要新的码时，你可以[制作二维码](https://qrcode-ai.com/zh-CN/%E4%BA%8C%E7%BB%B4%E7%A0%81%E7%94%9F%E6%88%90%E5%99%A8)，加上自己的标志和颜色；也可以用[条形码生成器](https://qrcode-ai.com/zh-CN/tiao-xing-ma-sheng-cheng-qi)制作 EAN-13、UPC-A、Code 128 或 Data Matrix。简体中文指南会介绍如何在你使用的软件中加入[二维码读取](https://qrcode-ai.com/zh-CN/er-wei-ma-sao-miao-qi/integrations)和[条形码读取](https://qrcode-ai.com/zh-CN/tiao-xing-ma-sao-miao-qi/integrations)功能。其他内容都在 [qrcode-ai.com](https://qrcode-ai.com/zh-CN)。

## 文档、帮助和许可证

另有中文简短指南：[从照片中识别二维码或条形码](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/zh-cn)。

详细文档为英文：[指南和教程](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner)、[`qrscan` 命令](../api/cli.mdx)、[Node.js](../api/node.mdx)、[浏览器](../api/wasm.mdx)、[Python](https://qrcode-barcode-scanner.readthedocs.io/en/latest/) 和 [Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/) 的页面、[报告的所有字段](../api/report.mdx)，以及[与其他读取器的对比](../comparison.mdx)。

有扫不出来的码？请提交一个 [issue](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues)，附上照片和你使用的版本。安全漏洞请按照[安全政策](../../SECURITY.md)（英文）报告。

项目源代码采用 [MIT 许可证](../../LICENSE)，包含引擎的软件包采用 `MIT AND Apache-2.0 AND ISC`。只要保留许可证文本，你就可以使用、修改和再分发，付费产品也包括在内。[许可证指南](../../LICENSING.md)（英文）逐一说明每个软件包。

<sub>各语言和工具的名称及标志归其所有者所有，在此仅用于指明相应的工具，不代表合作关系。图片中的品牌、活动和价格均为虚构。</sub>

</div>
