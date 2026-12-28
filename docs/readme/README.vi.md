<p align="center">
  <b>Tiếng&nbsp;Việt</b>&nbsp;· <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>Ngôn ngữ khác</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/vi-VN">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-vi-dark.webp?v=1650d2f49f44">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-vi-light.webp?v=9d91717a3245" alt="Một bộ giải mã viết bằng Rust đọc mã QR trên áp phích hòa nhạc, mã vạch EAN-13 trên lon nước và mã Aztec trên thẻ lên máy bay, dùng cho Rust, Node.js, trình duyệt, Python, Go, PHP và dòng lệnh" width="100%">
    </picture>
  </a>
</p>

# Quét mã QR và mã vạch, mã nguồn mở

Quét mã QR và mã vạch ngay trên máy tính hoặc trong chương trình của bạn bằng công cụ mã nguồn mở này. Đưa vào một bức ảnh, ảnh chụp màn hình hay hình từ camera, bạn sẽ nhận được nội dung, định dạng và vị trí của từng mã QR, từng mã vạch. Công cụ gồm lệnh `qrscan` và thư viện cho JavaScript, Python, Rust, .NET, Go, PHP, Swift, Kotlin và Flutter. Mã được đọc ngay trên thiết bị của bạn, không có ảnh nào bị gửi đi.

[![Phiên bản](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=Phi%C3%AAn%20b%E1%BA%A3n&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![Giấy phép MIT](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=Gi%E1%BA%A5y%20ph%C3%A9p)](../../LICENSING.md)

[Bắt đầu nhanh](#bắt-đầu-nhanh) · [Ví dụ](#ví-dụ-qua-hình-ảnh) · [Cài đặt](#cài-đặt) · [Camera](#quét-mã-bằng-camera) · [Định dạng](#các-định-dạng-đọc-được) · [Lỗi](#lỗi-thường-gặp) · [Câu hỏi](#câu-hỏi-thường-gặp)

## Dùng để làm gì

- **Bưu kiện và kho hàng.** Từ ảnh chụp nhãn, bạn lấy được mã vận đơn và mã hàng mà không phải gõ lại.
- **Hàng trên kệ.** Mã EAN-13 của sản phẩm, hoặc mã GS1 Data Matrix trên hộp cùng với GTIN, số lô và hạn sử dụng.
- **Vé và thẻ lên máy bay.** Nội dung của mã QR, Aztec và PDF417. Vé có hợp lệ hay không là do phần mềm của bạn quyết định.
- **Áp phích, thực đơn và bao bì.** Trước khi in, bạn kiểm tra xem mã QR có logo và màu sắc còn quét được không.
- **Ảnh chụp màn hình.** Lấy liên kết từ mã QR đang hiện trên màn hình mà không cần đến điện thoại.

## Bắt đầu nhanh

<p align="center">
  <a href="../assets/scenes/vi/parcel.jpg"><img src="../assets/scenes/vi/parcel.jpg" alt="Kiện hàng màu ngọc lam giữa chôm chôm và măng cụt. Trên nhãn có mã QR tím đậm trên nền tím nhạt và một mã vạch dài ở bên dưới" width="100%"></a>
</p>

Nhãn của kiện chôm chôm và măng cụt này có một mã QR và một mã vạch. Cài `qrscan` bằng Homebrew trên macOS hoặc Linux ([Windows và hệ thống khác](#dòng-lệnh)), rồi đọc ảnh:

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/vi/parcel.jpg
qrscan parcel.jpg --plain
```

Chỉ một lần quét đã cho cả hai mã, gồm liên kết trong mã QR và mã hàng trong mã vạch:

```text
qr_code	https://qrcode-ai.com/vi-VN
code128	STOCK-4827
```

Ở đây, `--plain` ghi mỗi mã trên một dòng, gồm định dạng và nội dung của mã. Nếu không dùng `--plain`, `qrscan parcel.jpg` ghi toàn bộ báo cáo dạng JSON, kèm vị trí của từng mã trong ảnh, còn `qrscan parcel.jpg --pretty` cho bản tóm tắt dễ đọc.

Muốn thử mà không cần cài gì? [Trang demo](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/vi/) này đọc ảnh của bạn ngay trong trình duyệt, với cùng bộ giải mã đó.

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/vi/video/rust-doc-ma-qr-ma-vach-tu-anh/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="Xem công cụ quét hoạt động" width="640"></a>
</p>

**[Xem công cụ quét hoạt động](https://qrcode-ai-com.github.io/vi/video/rust-doc-ma-qr-ma-vach-tu-anh/)**<br>
Video này đi chậm rãi vào bên trong một lần quét: các ô vuông, các góc, các chữ cái, và chuyện gì xảy ra khi nước anh đào rơi lên mã. Có phụ đề tiếng Việt.<!-- /qrcode-ai-readme-film:v1 -->

## Ví dụ qua hình ảnh

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/vi/market.jpg"><img src="../assets/scenes/vi/market.jpg" alt="Quầy chợ nhìn từ trên xuống: chanh, chuối cau, sả, ba tấm nhãn và một hóa đơn, có in tất cả năm mã" width="100%"></a>
      <p><b>Nhiều mã cùng lúc</b><br>Ba tấm nhãn và một hóa đơn, năm mã, năm định dạng:</p>
      <p>Mã QR: <code>https://qrcode-ai.com/vi-VN</code><br>EAN-13: <code>2400612002405</code><br>Data Matrix: <code>THUNG-07</code><br>Code 128: <code>48120612</code><br>Aztec: <code>DA TRA 68.000</code>, nghĩa là “đã trả 68.000”</p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="Tấm áp phích bạc màu trên tường tím: mã QR chỉ còn màu tím nhạt trên nền kem" width="100%"></a>
      <p><b>Mã đã phai màu</b><br>Tấm áp phích này phơi nắng nhiều tháng. Mực đã phai, mã QR vẫn đọc được nhưng điểm chỉ còn 55 trên 100. Khi <a href="../assets/samples/poster-clear.jpg">còn mới</a>, áp phích đạt 92 điểm.</p>
      <p>Mã QR: <code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="Lon soda cam đỏ vẽ hình con cáo, bên hông có mã vạch in rõ nét" width="100%"></a>
      <p><b>Mã vạch rõ nét</b><br>Một lon soda cam đỏ, giống như ở quầy thu ngân. Trình quét đọc đủ mười ba chữ số:</p>
      <p>EAN-13: <code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="Tách cà phê và bánh sừng bò trên bàn quán dưới nắng, không có mã nào" width="100%"></a>
      <p><b>Không có mã</b><br>Cà phê, bánh sừng bò và không có gì để đọc. Danh sách <code>detections</code> trống và <code>qrscan</code> kết thúc với mã thoát <code>1</code>. Đó là một câu trả lời, không phải sự cố.</p>
    </td>
  </tr>
</table>

Để tự đọc ảnh quầy chợ, hãy bỏ giới hạn thời gian bằng `--budget-ms 0`:

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/vi/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

Tám [ảnh thử nghiệm](../assets/scenes/README.md) cùng nội dung chính xác của từng mã đều có trong kho mã nguồn (bằng tiếng Anh).

## Cài đặt

Gói nào cũng dùng chung một bộ giải mã, và báo cáo ở đâu cũng có cùng cấu trúc. Phiên bản hiện tại là 0.16.0. Trang giới thiệu các gói và tiện ích phần lớn bằng tiếng Anh.

### Dòng lệnh

Trên macOS và Linux, [kho Homebrew](https://github.com/qrcode-ai-com/homebrew-tap) cài lệnh này bằng `brew install qrcode-ai-com/tap/qrscan`. Trên Windows, hãy dùng [kho Scoop](https://github.com/qrcode-ai-com/scoop-bucket):

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

Debian, Ubuntu, Fedora, Arch Linux, Nix và Termux cũng có gói riêng. [Trang cài đặt](https://qrcode-ai-com.github.io/vi/cai-dat-quet-ma-qr/) ghi lệnh cho từng hệ thống.

### JavaScript

Có một gói [cho Node.js](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) và một gói [cho trình duyệt](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm) chạy bằng WebAssembly:

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

Đọc ảnh kiện hàng bằng Node.js:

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

Trên trang web, `file` là tệp mà người truy cập chọn. Tệp này không rời khỏi trình duyệt của họ:

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

Cài [gói trên PyPI](https://pypi.org/project/qrcode-barcode-scanner/) bằng `pip`:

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

Bản thân bộ giải mã là một [thư viện trên crates.io](https://crates.io/crates/qrcode-barcode-scanner):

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

### Container Docker

[Image công khai](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) đọc ảnh trong thư mục hiện tại mà không cần mạng, trên Linux AMD64 và ARM64:

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### Ứng dụng di động và ngôn ngữ khác

| Dành cho | Cài đặt |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android, với Kotlin<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS và macOS, với Swift<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C# và .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

Gói Go và PHP gọi lệnh `qrscan`, vì vậy hãy cài lệnh này trước. Với Android, hãy thêm kho `https://jitpack.io` vào Gradle. Với Flutter, Android và iOS, [hướng dẫn chọn gói](../guides/choosing-a-surface.mdx) (bằng tiếng Anh) cho biết từng gói đã được thử trên hệ thống nào.

Nếu muốn bắt đầu từ ngôn ngữ lập trình của mình, hãy xem trang tiếng Việt về [SDK quét mã QR](https://qrcode-ai.com/vi-VN/quet-ma-qr/sdk) và [SDK quét mã vạch](https://qrcode-ai.com/vi-VN/quet-ma-vach/sdk): cả hai giới thiệu từng gói và có đoạn mã mẫu đầu tiên.

### Trình soạn thảo, trình duyệt và tự động hóa

| Ở đâu | Bạn làm được gì |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner), và [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) cho các trình soạn thảo tương tự | Nhấp chuột phải vào ảnh trong dự án: nội dung của từng mã sẽ hiện ra<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/vi/firefox/addon/qr-code-barcode-scanner/)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | Đọc mã QR hoặc mã vạch trên trang web, trong ảnh chụp màn hình hoặc trong tệp |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | Chèn vào ghi chú nội dung các mã trong một ảnh của vault |
| [WordPress](https://vi.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | Thêm trình quét vào một trang của website bằng khối hoặc shortcode |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | Thêm mô-đun trình quét vào các trang của website |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | Dừng việc phát hành khi ảnh trong repository thiếu một mã cần có |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | Đọc ảnh trong workflow chạy trên máy chủ của riêng bạn. Cài từ mục community nodes:<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | Đọc ảnh đi qua một flow<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | Nhấp chuột phải vào ảnh nằm cạnh notebook của bạn<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [Trợ lý lập trình](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | Để trợ lý AI đọc các mã trong ảnh của dự án qua máy chủ MCP<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

[Danh sách đầy đủ](../../distribution/README.md) (bằng tiếng Anh) cho biết tình trạng của từng gói và tiện ích.

## Quét mã bằng camera

Trên trang web, gói WebAssembly mở camera, chọn camera sau của điện thoại và đọc từng khung hình:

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

`showCodes` và `showMessage` là các hàm do bạn tự viết. Trình duyệt chỉ mở camera trên trang HTTPS hoặc `localhost`, sau khi người truy cập cho phép, và liên kết đọc được không bao giờ tự mở. [Hướng dẫn cho trình duyệt](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (bằng tiếng Anh) còn chỉ cách khoanh từng mã trong hình.

## Kiểm tra chất lượng mã QR

Có mã QR quét được trên màn hình nhưng in nhỏ lại thì không. Cấu hình `full` thử mã về kích thước, độ nhòe, độ tương phản, phối cảnh, góc xoay, ánh sáng, lề trắng và phần dự phòng để sửa lỗi. Bạn nhận được điểm từ 0 đến 100 cùng lời khuyên. Trong script, dòng này chỉ thành công khi áp phích đạt ít nhất 70 điểm:

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| Cấu hình | Khi nào nên dùng |
|---|---|
| `full` | Mặc định: tìm kỹ nhất, có chấm điểm chất lượng |
| `fast` | Trả lời nhanh hơn với ảnh rõ nét |
| `frame` | Hình từ camera, không chấm điểm |

Các phép đo này dựa theo tiêu chuẩn ISO 15415 và không thay cho chứng nhận. [Cách tính điểm](../SCORING.md) được giải thích bằng tiếng Anh.

## Các định dạng đọc được

| Nhóm | Định dạng |
|---|---|
| Mã QR | QR Code, Micro QR, Micro QR hình chữ nhật (rMQR) |
| Mã 2D và mã xếp chồng | Data Matrix, Aztec, PDF417, MaxiCode |
| Bán lẻ | EAN-13, EAN-8, UPC-A, UPC-E |
| Mã vạch khác | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

Mã Aztec nằm lệch khỏi tâm ảnh, hoặc mã Aztec và PDF417 bị nghiêng nhiều, có thể không đọc được. Chưa chắc một loại mã tên là gì? Trang hướng dẫn có ảnh [từng định dạng trên đồ vật thật](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) (bằng tiếng Anh).

## Lỗi thường gặp

| Bạn thấy gì | Vì sao | Cách xử lý |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | Tệp là PDF, ảnh HEIC hoặc trang web được lưu với đuôi `.png` | Chuyển sang PNG, JPEG, WebP hoặc GIF |
| `exceeds limit`<br>`QRS-002` hoặc `QRS-003` | Ảnh có cạnh dài hơn 10.000 pixel hoặc tổng cộng hơn 64 triệu pixel | Thu nhỏ ảnh, hoặc nâng giới hạn cho những tệp bạn tin cậy |
| `buffer length … does not match expected …`<br>`QRS-004` | Hình từ camera không ở dạng RGBA | Gửi đúng `width * height * 4` byte theo thứ tự RGBA |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | Tên định dạng phải giống tên trong báo cáo | Viết `qr_code`. Thông báo lỗi liệt kê mọi tên |
| Thiếu mã và `trace.budget_exhausted` là `true` | Việc tìm kiếm bị dừng vì hết thời gian | Cho thêm thời gian: `--budget-ms 0`, `budgetMs: 0` trong JavaScript, `budget_ms=0` trong Python |

## Câu hỏi thường gặp

**Tôi nhìn thấy mã, sao công cụ không tìm ra?**<br>Thường là do mã quá nhỏ, bị nhòe, bị cắt mất một phần hoặc được in thiếu lề trắng. Hãy chụp lại gần hơn, vuông góc với mã, rồi chạy lại với `--budget-ms 0`. Tám nguyên nhân kèm ảnh: [vì sao điện thoại không quét được mã QR](https://qrcode-ai-com.github.io/vi/dien-thoai-khong-quet-duoc-ma-qr/).

**Có đọc được nhiều mã trong một ảnh không?**<br>Có. Mỗi lần quét tìm mọi định dạng và trả về từng mã kèm vị trí. Nếu chỉ cần vài định dạng, hãy nêu tên: `--formats ean13,code128`.

**Mã QR bị hỏng hoặc bị logo che thì sao?**<br>Thường vẫn đọc được, vì cơ chế sửa lỗi bù lại phần bị mất. Khi phần bị che quá lớn thì không trình đọc nào khôi phục được nội dung.

**Ảnh của tôi có bị gửi lên Internet không?**<br>Không. Trình quét chạy trong chương trình của bạn, không mở kết nối nào và không gửi ảnh nào. Chỉ khi cài đặt mới cần mạng.

**Làm sao đọc mã QR trong tệp PDF?**<br>Trước hết hãy chuyển từng trang thành ảnh, ví dụ bằng `pdftoppm -r 200 -png file.pdf page`, rồi đọc các ảnh đó.

**Có miễn phí không, kể cả cho sản phẩm thương mại?**<br>Có. Bạn chỉ cần giữ lại các văn bản giấy phép đi kèm gói.

## QR Code AI

Bộ giải mã này được viết cho QR Code AI. Nếu cần quét ngay, hãy mở trang [quét mã QR online](https://qrcode-ai.com/vi-VN/quet-ma-qr) hoặc [quét mã vạch online](https://qrcode-ai.com/vi-VN/quet-ma-vach): cả hai nhận camera, tệp hoặc ảnh dán vào, không cần tài khoản. Trên iPhone và Android, [ứng dụng quét mã QR](https://qrcode-ai.com/vi-VN/quet-ma-qr/app) và [ứng dụng quét mã vạch](https://qrcode-ai.com/vi-VN/quet-ma-vach/app) miễn phí, không quảng cáo và dùng được cả khi không có mạng.

Dự án này chỉ đọc mã chứ không tạo mã. Khi cần, bạn có thể [tạo mã QR](https://qrcode-ai.com/vi-VN/tao-ma-qr) với logo và màu sắc của mình, hoặc dùng trang [tạo mã vạch](https://qrcode-ai.com/vi-VN/tao-ma-vach) cho EAN-13, UPC-A, Code 128 hay Data Matrix. Các bài hướng dẫn bằng tiếng Việt chỉ cách thêm việc [đọc mã QR](https://qrcode-ai.com/vi-VN/quet-ma-qr/integrations) và [đọc mã vạch](https://qrcode-ai.com/vi-VN/quet-ma-vach/integrations) vào những công cụ bạn đang dùng. Mọi thứ khác có trên [qrcode-ai.com](https://qrcode-ai.com/vi-VN).

## Tài liệu, hỗ trợ và giấy phép

Có hướng dẫn ngắn bằng tiếng Việt: [quét mã QR hoặc mã vạch từ ảnh](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/vi).

Tài liệu chi tiết bằng tiếng Anh: [hướng dẫn và các bài thực hành](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), [lệnh `qrscan`](../api/cli.mdx), các trang [Node.js](../api/node.mdx), [trình duyệt](../api/wasm.mdx), [Python](https://qrcode-barcode-scanner.readthedocs.io/en/latest/) và [Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/), [từng trường của báo cáo](../api/report.mdx) và [so sánh với các trình đọc khác](../comparison.mdx).

Có mã không quét được? Hãy mở một [issue](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) kèm ảnh và phiên bản bạn dùng. Nếu phát hiện lỗ hổng bảo mật, hãy báo theo [chính sách bảo mật](../../SECURITY.md) (bằng tiếng Anh).

Mã nguồn của dự án theo [giấy phép MIT](../../LICENSE), còn các gói chứa bộ giải mã theo `MIT AND Apache-2.0 AND ISC`. Bạn được dùng, sửa và phân phối lại, kể cả trong sản phẩm trả phí, miễn là giữ lại văn bản giấy phép. [Hướng dẫn về giấy phép](../../LICENSING.md) (bằng tiếng Anh) trình bày từng gói.

<sub>Tên và logo của các ngôn ngữ và công cụ thuộc về chủ sở hữu của chúng. Chúng chỉ dùng để gọi tên công cụ và không có nghĩa là có quan hệ hợp tác. Thương hiệu, sự kiện và giá trên ảnh đều là hư cấu.</sub>
