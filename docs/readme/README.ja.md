<p align="center">
  <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <b>日&NoBreak;本&NoBreak;語</b>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>ほかの言語</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/ja-JP">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-ja-dark.webp?v=356315120a89">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-ja-light.webp?v=9bad2552c1a7" alt="Rustで書かれたひとつのエンジンが、コンサートのポスターのQRコード、飲み物の缶のEAN-13バーコード、搭乗券のAztecコードを読み取っている図。Rust、Node.js、ブラウザ、Python、Go、PHP、コマンドラインに対応" width="100%">
    </picture>
  </a>
</p>

# QRコード読み取り・バーコードリーダー（オープンソース）

QRコード読み取りを、お使いのパソコンや自作のプログラムですぐに使えるようにするオープンソースのソフトウェアです。写真、スクリーンショット、カメラの映像を渡すと、写っているQRコードとバーコードについて、文字列、種類、位置を返します。`qrscan`コマンドのほか、JavaScript、Python、Rust、.NET、Go、PHP、Swift、Kotlin、Flutter用のライブラリがあります。読み取りはお使いの端末の中で行われ、画像が外部に送信されることはありません。

[![バージョン](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=%E3%83%90%E3%83%BC%E3%82%B8%E3%83%A7%E3%83%B3&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![MITライセンス](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=%E3%83%A9%E3%82%A4%E3%82%BB%E3%83%B3%E3%82%B9)](../../LICENSING.md)

[クイックスタート](#クイックスタート) · [画像で見る読み取り例](#画像で見る読み取り例) · [インストール](#インストール) · [カメラ](#カメラで読み取る) · [対応する種類](#対応するコードの種類) · [エラー](#よくあるエラー) · [質問](#よくある質問)

## こんなときに使えます

- **荷物と在庫の管理**：ラベルの写真から、荷物の番号や商品の管理番号を取り出せます。手で入力し直す必要はありません。
- **店頭の商品**：JANコード（EAN-13、EAN-8）の数字を読み取れます。GS1 DataBar ExpandedやGS1 DataMatrixに入っているGTIN、ロット番号、有効期限も取り出せます。
- **チケットと搭乗券**：QRコード、Aztec、PDF417の文字列を読み取ります。チケットが有効かどうかは、お使いのシステムで判定してください。
- **ポスター、メニュー、パッケージ**：ロゴや色を入れたQRコードがきちんと読み取れるか、印刷する前に確かめられます。
- **スクリーンショット**：画面に表示されたQRコードのリンクを、スマートフォンを使わずに取り出せます。

## クイックスタート

<p align="center">
  <a href="../assets/scenes/ja/parcel.jpg"><img src="../assets/scenes/ja/parcel.jpg" alt="柚子と煎茶に囲まれた、クラフト紙色の小包。ラベルには、淡い黄色の地に紺色で印刷されたQRコードと、その下に横長のバーコードがある" width="100%"></a>
</p>

柚子と煎茶が入ったこの小包のラベルには、QRコードとバーコードがひとつずつ付いています。macOSまたはLinuxでは、Homebrewで`qrscan`をインストールして、画像を読み取ります（[Windowsなどほかの環境はこちら](#コマンドライン)）。

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/ja/parcel.jpg
qrscan parcel.jpg --plain
```

一度の読み取りで、QRコードのリンクとバーコードの管理番号の両方が返ってきます。

```text
qr_code	https://qrcode-ai.com/ja-JP
code128	STOCK-4827
```

ここでは`--plain`を付けて、コードごとに種類と文字列を1行で出力しています。`qrscan parcel.jpg`だけで実行すると、画像の中での位置も含むレポート全体をJSONで出力します。`qrscan parcel.jpg --pretty`なら、読みやすい要約になります。

インストールせずに試すこともできます。この[デモページ](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/ja/)では、同じエンジンがブラウザの中で画像を読み取ります。

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/ja/videos/rust-read-qr-codes-barcodes-image/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="スキャナーの動きを動画で見る" width="640"></a>
</p>

**[スキャナーの動きを動画で見る](https://qrcode-ai-com.github.io/ja/videos/rust-read-qr-codes-barcodes-image/)**<br>
この動画では、1回のスキャンの中をゆっくり見ていきます。四角、角の目印、文字、そしてコードにさくらんぼの果汁が落ちたとき何が起こるか。日本語字幕付き。<!-- /qrcode-ai-readme-film:v1 -->

## 画像で見る読み取り例

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/ja/market.jpg"><img src="../assets/scenes/ja/market.jpg" alt="真上から見た朝市のテーブル。なす、大葉、みょうがのそばに3枚の札と1枚のレシートがあり、5つのコードが印刷されている" width="100%"></a>
      <p><b>複数のコードを一度に</b><br>札が3枚、レシートが1枚。種類の違う5つのコードをまとめて読み取ります。</p>
      <p>QRコード：<code>https://qrcode-ai.com/ja-JP</code><br>EAN-13（JAN）：<code>2400612002405</code><br>Data Matrix：<code>HAKO-07</code><br>Code 128：<code>48120612</code><br>Aztec：<code>JPY 1930</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="紫の壁に貼られた、色あせたポスター。QRコードはクリーム色の地に薄い藤色でかろうじて見える" width="100%"></a>
      <p><b>色あせたコード</b><br>何か月も日に当たって、インクが薄くなったポスターです。QRコードはまだ読み取れますが、点数は100点満点の55点まで下がりました。<a href="../assets/samples/poster-clear.jpg">貼ったばかりのとき</a>は92点でした。</p>
      <p>QRコード：<code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="キツネの絵が描かれたブラッドオレンジソーダの缶。側面にくっきりしたバーコードが印刷されている" width="100%"></a>
      <p><b>くっきりしたバーコード</b><br>ブラッドオレンジソーダの缶です。レジと同じように、13桁の数字を読み取ります。</p>
      <p>EAN-13：<code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="日の当たるカフェのテーブルに置かれたコーヒーとクロワッサン。コードはどこにもない" width="100%"></a>
      <p><b>コードがない画像</b><br>写っているのはコーヒーとクロワッサンだけです。<code>detections</code>は空になり、<code>qrscan</code>は終了コード<code>1</code>を返します。これは故障ではなく、「見つからなかった」という結果です。</p>
    </td>
  </tr>
</table>

市場の画像は、`--budget-ms 0`で時間制限を外すと、お手元でも同じ結果になります。

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/ja/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

[サンプル画像](../assets/scenes/README.md)は全部で8枚あり、それぞれのコードの正確な文字列と一緒にリポジトリに入っています（英語）。

## インストール

どのパッケージも中身は同じエンジンで、レポートの形も共通です。公開中のバージョンは0.16.0です。

### コマンドライン

macOSとLinuxでは、[Homebrewのリポジトリ](https://github.com/qrcode-ai-com/homebrew-tap)から`brew install qrcode-ai-com/tap/qrscan`でインストールします。Windowsでは、[Scoopのリポジトリ](https://github.com/qrcode-ai-com/scoop-bucket)を使います。

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

Debian、Ubuntu、Fedora、Arch Linux、Nix、Termux用のパッケージもあります。それぞれのコマンドは[インストールのページ](https://qrcode-ai-com.github.io/ja/%E3%82%A4%E3%83%B3%E3%82%B9%E3%83%88%E3%83%BC%E3%83%AB/)をご覧ください。

### JavaScript

[Node.js用](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner)と、WebAssemblyで動く[ブラウザ用](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm)の2つのパッケージがあります。

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

Node.jsで小包の画像を読み取る例です。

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

ウェブページでは、`file`が利用者の選んだファイルです。ファイルはブラウザの外に出ません。

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

[PyPIのパッケージ](https://pypi.org/project/qrcode-barcode-scanner/)を`pip`でインストールします。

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

エンジン本体は[crates.ioで公開しているライブラリ](https://crates.io/crates/qrcode-barcode-scanner)です。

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

### Dockerコンテナ

[公開イメージ](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner)は、ネットワークを使わずに現在のフォルダーの写真を読み取ります。LinuxのAMD64とARM64に対応しています。

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### モバイルアプリとその他の言語

| 用途 | インストール |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android（Kotlin）<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS、macOS（Swift）<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C#、.NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

GoとPHPのパッケージは`qrscan`コマンドを呼び出すため、先にコマンドをインストールしてください。Androidでは、Gradleのリポジトリに`https://jitpack.io`を追加します。Flutter、Android、iOSの動作を確認した環境は、[パッケージの選び方](../guides/choosing-a-surface.mdx)（英語）にまとめています。

お使いのプログラミング言語から選びたいときは、日本語の[QRコード読み取りSDK](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/sdk)と[バーコード読み取りSDK](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/sdk)のページをご覧ください。言語ごとのパッケージと、最初のコード例を紹介しています。

### エディタ、ブラウザ、自動化ツール

| 使う場所 | できること |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner)、互換エディタ用の[Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) | プロジェクト内の画像を右クリックして、コードの文字列を表示する<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/ja/firefox/addon/qr-code-barcode-scanner/)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | ウェブページ、スクリーンショット、ファイルのQRコードやバーコードを読み取る |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | 保管庫にある画像のコードを読み取り、文字列をノートに挿入する |
| [WordPress](https://ja.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | ブロックかショートコードで、サイトのページにスキャナーを置く |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | サイトのページにスキャナーのモジュールを置く |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | あるはずのコードがリポジトリの画像から読み取れないとき、公開を止める |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | 自分のサーバーで動くワークフローの画像を読み取る。コミュニティノードの画面からインストール：<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | フローに流れてくる画像を読み取る<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | ノートブックのそばにある画像を右クリックして読み取る<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [コーディングエージェント](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | MCPサーバーを通じて、プロジェクト内の画像のコードをAIに読み取らせる<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

すべてのパッケージと拡張機能の公開状況は、[配布先の一覧](../../distribution/README.md)（英語）で確認できます。

## カメラで読み取る

ウェブページでは、WebAssembly版のパッケージがカメラを開き、スマートフォンなら背面カメラを選んで、映像を1コマずつ読み取ります。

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

`showCodes`と`showMessage`は、ご自分で用意する関数です。ブラウザがカメラを開くのは、HTTPSのページか`localhost`で、利用者が許可したときだけです。読み取ったリンクが自動で開くことはありません。映像の中のコードを枠で囲む方法などは、[ブラウザ用パッケージの説明](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera)（英語）にあります。

## QRコードの読み取りやすさを調べる

画面では読み取れたQRコードが、小さく印刷すると読み取れないことがあります。`full`プロファイルは、大きさ、ぼけ、コントラスト、傾き、回転、明るさ、余白、誤り訂正の余力を調べ、0から100の点数と改善のヒントを返します。次の1行は、ポスターが70点以上のときだけ成功するので、スクリプトでの確認に使えます。

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| プロファイル | 使いどころ |
|---|---|
| `full` | 標準の設定。時間をかけて探し、点数も付ける |
| `fast` | はっきりした画像を短い時間で読み取る |
| `frame` | カメラの映像用。点数は付けない |

調べる項目はISO 15415を参考にしていますが、規格の認証に代わるものではありません。[点数の計算方法](../SCORING.md)は英語で説明しています。

## 対応するコードの種類

| 分類 | 種類 |
|---|---|
| QRコード | QRコード、マイクロQRコード、rMQRコード |
| そのほかの二次元コード | Data Matrix、Aztec、PDF417、MaxiCode |
| 商品のバーコード | EAN-13（JAN）、EAN-8（JAN短縮）、UPC-A、UPC-E |
| そのほかのバーコード | Code 128、Code 39、Code 93、Codabar（NW-7）、ITF、GS1 DataBar、GS1 DataBar Limited、GS1 DataBar Expanded、Telepen |

画像の中心から外れたAztecや、大きく傾いたAztecとPDF417は、読み取れないことがあります。コードの名前がわからないときは、[印刷例の画像で見る種類の一覧](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats)（英語）が役に立ちます。

## よくあるエラー

| 表示 | 原因 | 対処 |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | PDF、HEICの写真、`.png`という名前で保存したウェブページなどを渡した | PNG、JPEG、WebP、GIFに変換する |
| `exceeds limit`<br>`QRS-002`、`QRS-003` | 一辺が10,000ピクセル、または全体で6,400万ピクセルを超えている | 画像を小さくする。信頼できるファイルなら上限を上げる |
| `buffer length … does not match expected …`<br>`QRS-004` | カメラの画像がRGBA形式ではない | RGBAの順で、ちょうど`width * height * 4`バイトを渡す |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | コードの種類は、レポートと同じ名前で指定する | `qr_code`と書く。使える名前はメッセージに表示される |
| 一部のコードが足りず、`trace.budget_exhausted`が`true` | 時間制限で読み取りが途中で終わった | 制限を外す：`--budget-ms 0`、JavaScriptは`budgetMs: 0`、Pythonは`budget_ms=0` |

## よくある質問

**コードが写っているのに、見つからないのはなぜですか？**<br>多くの場合、コードが小さすぎる、ぼけている、端が切れている、まわりの余白がない、のどれかです。正面から近づいて撮り直し、`--budget-ms 0`を付けてもう一度お試しください。8つの原因を画像つきで説明：[QRコードが読み取れない原因と対処法](https://qrcode-ai-com.github.io/ja/qr-%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8C%E3%81%AA%E3%81%84/)。

**1枚の写真から複数のコードを読み取れますか？**<br>はい。すべての種類を一度に探し、それぞれのコードを位置と一緒に返します。必要な種類が決まっていれば、`--formats ean13,code128`のように指定できます。

**汚れたQRコードや、ロゴが重なったQRコードも読み取れますか？**<br>誤り訂正のおかげで、読み取れることがよくあります。ただし、隠れた部分が大きすぎると、どのリーダーでも復元できません。

**画像はインターネットに送信されますか？**<br>いいえ。スキャナーはお使いのプログラムの中で動き、通信をせず、画像も送信しません。ネットワークが必要なのはインストールのときだけです。

**PDFの中のQRコードを読み取るには？**<br>まず`pdftoppm -r 200 -png file.pdf page`などで各ページを画像に変換してから、その画像を読み取ってください。

**無料ですか？商用の製品にも使えますか？**<br>はい、どちらも無料です。パッケージに付いているライセンス文を残してお使いください。

## QR Code AI

このエンジンは、QR Code AIのために開発したものです。すぐに読み取りたいときは、[オンラインのQRコード読み取り](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A)や[オンラインのバーコードリーダー](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A)をご利用ください。カメラ、ファイル、貼り付けた画像に対応し、アカウントは不要です。iPhoneとAndroidには、広告なしの無料アプリ、[QRコード読み取りアプリ](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/app)と[バーコードリーダーアプリ](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/app)があり、オフラインでも使えます。

このプロジェクトは読み取り専用で、コードを作る機能はありません。作るときは、ロゴや色を入れられる[QRコード作成](https://qrcode-ai.com/ja-JP/QR%E3%82%B3%E3%83%BC%E3%83%89%E4%BD%9C%E6%88%90)のページや、EAN-13、UPC-A、Code 128、Data Matrixに対応した[バーコード作成](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E4%BD%9C%E6%88%90)のページが便利です。普段のツールに組み込む手順は、日本語の[QRコード読み取りの連携ガイド](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/integrations)と[バーコード読み取りの連携ガイド](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/integrations)で紹介しています。サービス全体のご案内は[qrcode-ai.com](https://qrcode-ai.com/ja-JP)をご覧ください。

## ドキュメント、サポート、ライセンス

日本語の短いガイドもあります：[写真の中のQRコードとバーコードを読み取る](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/ja)。[Python用ドキュメント](https://qrcode-barcode-scanner.readthedocs.io/ja/latest/)と、QRコードとバーコードを順に読み取る[Google Colab用ノートブック](https://colab.research.google.com/github/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/examples/notebooks/scan-images.ja.ipynb)も日本語で読めます。

詳しいドキュメントは英語です：[ガイドとチュートリアル](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner)、[`qrscan`コマンド](../api/cli.mdx)、[Node.js](../api/node.mdx)、[ブラウザ](../api/wasm.mdx)、[Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/)、[レポートの全項目](../api/report.mdx)、[ほかのリーダーとの比較](../comparison.mdx)。

うまく読み取れないコードがあれば、写真とお使いのバージョンを添えて[Issue](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues)でお知らせください。脆弱性の報告は、[セキュリティポリシー](../../SECURITY.md)（英語）の手順でお願いします。

プロジェクトのコードは[MITライセンス](../../LICENSE)、エンジンを含むパッケージは`MIT AND Apache-2.0 AND ISC`です。ライセンス文を残せば、有料の製品も含めて、自由に利用、変更、再配布できます。パッケージごとの詳細は[ライセンスの説明](../../LICENSING.md)（英語）にあります。

<sub>言語やツールの名称とロゴは、それぞれの権利者に帰属します。ツールを示すために使っているもので、提携を意味するものではありません。画像の中のブランド、催し、価格は架空のものです。</sub>
