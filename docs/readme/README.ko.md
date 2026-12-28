<p align="center">
  <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <b>한&NoBreak;국&NoBreak;어</b>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>다른 언어</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/ko-KR">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-ko-dark.webp?v=f5fc88f4105f">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-ko-light.webp?v=79e408516614" alt="Rust로 만든 엔진 하나가 콘서트 포스터의 QR코드, 음료 캔의 EAN-13 바코드, 탑승권의 Aztec 코드를 읽는 그림. Rust, Node.js, 브라우저, Python, Go, PHP, 명령줄에서 사용" width="100%">
    </picture>
  </a>
</p>

# QR코드 스캔과 바코드 스캔을 위한 오픈 소스 스캐너

내 컴퓨터나 직접 만드는 프로그램에서 QR코드 스캔과 바코드 스캔을 할 수 있는 오픈 소스 스캐너입니다. 사진이나 스크린샷, 카메라 화면을 넣으면 그 안에 있는 QR코드와 바코드의 내용, 종류, 위치를 알려 줍니다. `qrscan` 명령어로 쓸 수 있고, JavaScript, Python, Rust, .NET, Go, PHP, Swift, Kotlin, Flutter용 라이브러리도 있습니다. 코드는 사용하는 기기에서 바로 읽으며, 이미지를 외부로 보내지 않습니다.

[![버전](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=%EB%B2%84%EC%A0%84&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![MIT 라이선스](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=%EB%9D%BC%EC%9D%B4%EC%84%A0%EC%8A%A4)](../../LICENSING.md)

[빠른 시작](#빠른-시작) · [이미지 예시](#이미지로-보는-예시) · [설치](#설치) · [카메라](#카메라로-스캔하기) · [지원 형식](#지원하는-형식) · [오류](#자주-나오는-오류) · [질문](#자주-묻는-질문)

## 이런 일에 씁니다

- **택배와 재고.** 라벨 사진 한 장으로 운송장 번호와 품목 코드를 얻습니다. 다시 입력할 필요가 없습니다.
- **매장 상품.** 상품의 EAN-13 번호를 읽거나, 상자에 있는 GS1 Data Matrix에서 GTIN, 제조 번호, 사용 기한을 읽습니다.
- **티켓과 탑승권.** QR코드, Aztec, PDF417에 담긴 내용을 읽습니다. 티켓이 유효한지는 사용 중인 시스템이 판단합니다.
- **포스터, 메뉴판, 포장.** 로고와 색을 넣은 QR코드가 여전히 읽히는지 인쇄하기 전에 확인합니다.
- **스크린샷.** 화면에 보이는 QR코드의 링크를 휴대폰 없이 바로 꺼냅니다.

## 빠른 시작

<p align="center">
  <a href="../assets/scenes/ko/parcel.jpg"><img src="../assets/scenes/ko/parcel.jpg" alt="단감과 홍차 잎 사이에 놓인 연둣빛 택배 상자. 라벨에는 연한 살구색 바탕의 짙은 갈색 QR코드가 있고 그 아래에 긴 바코드가 있습니다" width="100%"></a>
</p>

이 단감과 홍차 상자의 라벨에는 QR코드와 바코드가 하나씩 있습니다. macOS나 Linux에서 Homebrew로 `qrscan`을 설치하고([Windows와 다른 시스템](#명령줄)) 이미지를 읽어 보세요.

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/ko/parcel.jpg
qrscan parcel.jpg --plain
```

한 번만 스캔해도 QR코드의 링크와 바코드의 품목 코드가 함께 나옵니다.

```text
qr_code	https://qrcode-ai.com/ko-KR
code128	STOCK-4827
```

여기서는 `--plain`을 붙여 코드마다 종류와 내용을 한 줄로 출력했습니다. `--plain` 없이 `qrscan parcel.jpg`만 실행하면 이미지 속 각 코드의 위치까지 담긴 전체 결과가 JSON으로 나옵니다. `qrscan parcel.jpg --pretty`는 읽기 쉬운 요약을 보여 줍니다.

설치하지 않고 먼저 써 보고 싶다면 [데모 페이지](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/ko/)를 열어 보세요. 같은 엔진이 브라우저 안에서 이미지를 읽습니다.

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/ko/videos/rust-read-qr-codes-barcodes-image/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="스캐너가 작동하는 모습 보기" width="640"></a>
</p>

**[스캐너가 작동하는 모습 보기](https://qrcode-ai-com.github.io/ko/videos/rust-read-qr-codes-barcodes-image/)**<br>
이 영상은 한 번의 스캔 속으로 천천히 들어갑니다. 네모 칸, 모서리, 글자, 그리고 코드에 체리즙이 떨어지면 어떤 일이 생기는지 보여 줍니다. 한국어 자막 제공.<!-- /qrcode-ai-readme-film:v1 -->

## 이미지로 보는 예시

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/ko/market.jpg"><img src="../assets/scenes/ko/market.jpg" alt="위에서 내려다본 시장 진열대. 감귤, 배추, 쪽파, 라벨 세 장, 영수증 한 장에 코드가 모두 다섯 개 인쇄되어 있습니다" width="100%"></a>
      <p><b>한 번에 여러 개</b><br>라벨 세 장과 영수증 한 장, 코드 다섯 개, 형식도 다섯 가지입니다.</p>
      <p>QR코드: <code>https://qrcode-ai.com/ko-KR</code><br>EAN-13: <code>2400612002405</code><br>Data Matrix: <code>SANGJA-07</code><br>Code 128: <code>48120612</code><br>Aztec: <code>KRW 22,500</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="보라색 벽에 붙은 빛바랜 포스터. QR코드가 크림색 바탕에 연한 보라색으로만 남아 있습니다" width="100%"></a>
      <p><b>빛바랜 코드</b><br>몇 달 동안 햇볕을 받은 포스터입니다. 잉크가 바래도 QR코드는 아직 읽히지만 점수는 100점 만점에 55점으로 떨어졌습니다. <a href="../assets/samples/poster-clear.jpg">새 포스터</a>일 때는 92점이었습니다.</p>
      <p>QR코드: <code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="여우 그림이 있는 블러드 오렌지 탄산음료 캔. 옆면에 바코드가 또렷하게 인쇄되어 있습니다" width="100%"></a>
      <p><b>선명한 바코드</b><br>계산대에서 흔히 보는 음료 캔입니다. 스캐너가 열세 자리 숫자를 모두 읽습니다.</p>
      <p>EAN-13: <code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="햇살이 드는 카페 탁자 위의 커피 한 잔과 크루아상. 코드는 어디에도 없습니다" width="100%"></a>
      <p><b>코드가 없는 이미지</b><br>커피와 크루아상뿐이라 읽을 것이 없습니다. <code>detections</code> 목록은 비어 있고 <code>qrscan</code>은 종료 코드 <code>1</code>로 끝납니다. 고장이 아니라 “코드 없음”이라는 답입니다.</p>
    </td>
  </tr>
</table>

시장 이미지를 직접 읽어 보려면 `--budget-ms 0`으로 시간 제한을 푸세요.

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/ko/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

[예시 이미지](../assets/scenes/README.md) 여덟 장과 각 코드의 정확한 내용은 저장소에 있습니다(영어).

## 설치

모든 패키지가 같은 엔진을 쓰고, 결과의 구조도 어디서나 같습니다. 지금 받을 수 있는 버전은 0.16.0입니다. 패키지 저장소와 확장 프로그램 스토어의 페이지는 대부분 영어로 되어 있습니다.

### 명령줄

macOS와 Linux에서는 [Homebrew 저장소](https://github.com/qrcode-ai-com/homebrew-tap)에서 `brew install qrcode-ai-com/tap/qrscan`으로 설치합니다. Windows에서는 [Scoop 저장소](https://github.com/qrcode-ai-com/scoop-bucket)를 사용하세요.

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

Debian, Ubuntu, Fedora, Arch Linux, Nix, Termux용 패키지도 있습니다. 시스템별 명령어는 [설치 페이지](https://qrcode-ai-com.github.io/ko/install-qr-code-scanner/)에 있습니다.

### JavaScript

[Node.js용](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) 패키지와 WebAssembly로 동작하는 [브라우저용](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm) 패키지가 따로 있습니다.

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

Node.js로 택배 이미지를 읽습니다.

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

웹 페이지에서 `file`은 방문자가 고른 파일입니다. 이 파일은 방문자의 브라우저 밖으로 나가지 않습니다.

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

[PyPI 패키지](https://pypi.org/project/qrcode-barcode-scanner/)는 `pip`로 설치합니다.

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

엔진 자체는 [crates.io에 있는 라이브러리](https://crates.io/crates/qrcode-barcode-scanner)입니다.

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

### Docker 컨테이너

[공개 이미지](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner)는 현재 폴더에 있는 사진을 네트워크 없이 읽습니다. Linux AMD64와 ARM64에서 쓸 수 있습니다.

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### 모바일 앱과 다른 언어

| 대상 | 설치 방법 |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android(Kotlin)<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS와 macOS(Swift)<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C#과 .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

Go와 PHP 패키지는 `qrscan` 명령어를 실행하므로 명령어부터 설치하세요. Android에서는 Gradle에 `https://jitpack.io` 저장소를 추가합니다. Flutter, Android, iOS 패키지를 어떤 시스템에서 시험했는지는 [패키지 고르기 안내](../guides/choosing-a-surface.mdx)(영어)에 나와 있습니다.

쓰는 프로그래밍 언어부터 고르고 싶다면 한국어로 된 [QR코드 스캐너 SDK](https://qrcode-ai.com/ko-KR/qr%EC%BD%94%EB%93%9C-%EC%8A%A4%EC%BA%90%EB%84%88/sdk)와 [바코드 스캐너 SDK](https://qrcode-ai.com/ko-KR/%EB%B0%94%EC%BD%94%EB%93%9C-%EC%8A%A4%EC%BA%90%EB%84%88/sdk) 페이지를 보세요. 언어별 패키지와 첫 코드 예제를 소개합니다.

### 편집기, 브라우저, 자동화

| 사용하는 곳 | 할 수 있는 일 |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner), 비슷한 편집기는 [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) | 프로젝트의 이미지를 마우스 오른쪽 버튼으로 누르면 코드마다 내용이 표시됩니다<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/ko/firefox/addon/qr-code-barcode-scanner/)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | 웹 페이지, 스크린샷, 파일에 있는 QR코드나 바코드를 읽습니다 |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | 보관소에 있는 이미지에서 코드 내용을 읽어 노트에 넣습니다 |
| [WordPress](https://ko.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | 블록이나 단축코드로 사이트 페이지에 스캐너를 넣습니다 |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | 사이트 페이지에 스캐너 모듈을 넣습니다 |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | 저장소의 이미지에 있어야 할 코드가 없으면 배포를 멈춥니다 |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | 직접 운영하는 서버의 워크플로에서 이미지를 읽습니다. community nodes 메뉴에서 설치하세요.<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | 플로를 지나가는 이미지를 읽습니다<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | 노트북과 같은 폴더에 있는 이미지를 마우스 오른쪽 버튼으로 눌러 읽습니다<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [코딩 에이전트](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | AI 에이전트가 MCP 서버를 통해 프로젝트 이미지의 코드를 읽게 합니다<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

[전체 목록](../../distribution/README.md)(영어)에서 패키지와 확장 프로그램의 현재 상태를 볼 수 있습니다.

## 카메라로 스캔하기

웹 페이지에서는 WebAssembly 패키지가 카메라를 열고, 휴대폰이라면 후면 카메라를 골라 화면을 한 장씩 읽습니다.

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

`showCodes`와 `showMessage`는 직접 작성하는 함수입니다. 브라우저는 HTTPS 페이지나 `localhost`에서만, 그것도 방문자가 허용한 뒤에만 카메라를 엽니다. 읽은 링크가 저절로 열리는 일은 없습니다. [브라우저 안내](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera)(영어)에는 화면 속 코드마다 테두리를 그리는 방법도 있습니다.

## QR코드 품질 확인

화면에서는 잘 읽히던 QR코드도 작게 인쇄하면 읽히지 않을 수 있습니다. `full` 프로필은 크기, 흐림, 대비, 원근, 회전, 조명, 여백, 오류 정정 여유를 시험하고 0점부터 100점까지의 점수와 조언을 줍니다. 스크립트에서 다음 줄은 포스터가 70점 이상일 때만 성공합니다.

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| 프로필 | 알맞은 경우 |
|---|---|
| `full` | 기본값. 가장 꼼꼼하게 찾고 품질 점수도 매깁니다 |
| `fast` | 선명한 이미지를 더 빨리 읽습니다 |
| `frame` | 카메라 화면용. 점수는 매기지 않습니다 |

ISO 15415를 참고한 측정이며 인증을 대신하지는 않습니다. [점수를 매기는 방법](../SCORING.md)은 영어로 설명되어 있습니다.

## 지원하는 형식

| 분류 | 형식 |
|---|---|
| QR코드 | QR Code, Micro QR, 직사각형 Micro QR(rMQR) |
| 그 밖의 2차원 코드 | Data Matrix, Aztec, PDF417, MaxiCode |
| 소매용 | EAN-13, EAN-8, UPC-A, UPC-E |
| 그 밖의 바코드 | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

이미지 가운데에 있지 않은 Aztec 코드나 많이 기울어진 Aztec, PDF417 코드는 놓칠 수 있습니다. 코드의 이름을 모르겠다면 안내서에서 [실제 물건에 인쇄된 형식별 이미지](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats)(영어)를 보세요.

## 자주 나오는 오류

| 보이는 내용 | 원인 | 해결 방법 |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | 파일이 PDF나 HEIC 사진이거나, 웹 페이지를 `.png`로 저장한 것입니다 | PNG, JPEG, WebP, GIF 가운데 하나로 변환하세요 |
| `exceeds limit`<br>`QRS-002` 또는 `QRS-003` | 이미지의 한 변이 10,000픽셀을 넘거나 전체가 6,400만 픽셀을 넘습니다 | 이미지를 줄이거나, 믿을 수 있는 파일이라면 제한을 늘리세요 |
| `buffer length … does not match expected …`<br>`QRS-004` | 카메라 화면이 RGBA 형식이 아닙니다 | RGBA 순서로 정확히 `width * height * 4`바이트를 보내세요 |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | 형식 이름은 결과에 나오는 이름과 같아야 합니다 | `qr_code`라고 쓰세요. 오류 메시지에 모든 이름이 나옵니다 |
| 빠진 코드가 있고 `trace.budget_exhausted`가 `true`입니다 | 시간 제한 때문에 검색이 멈췄습니다 | 시간을 더 주세요. `--budget-ms 0`, JavaScript는 `budgetMs: 0`, Python은 `budget_ms=0` |

## 자주 묻는 질문

**눈에는 코드가 보이는데 왜 찾지 못하나요?**<br>코드가 너무 작거나 흐릿하거나 잘렸거나, 둘레에 흰 여백 없이 인쇄된 경우가 많습니다. 더 가까이에서 정면으로 다시 찍고 `--budget-ms 0`을 붙여 실행해 보세요. 이미지로 보는 여덟 가지 원인: [QR코드 인식이 안 되는 이유](https://qrcode-ai-com.github.io/ko/qr-code-not-scanning/).

**사진 한 장에서 코드를 여러 개 읽을 수 있나요?**<br>네. 한 번 스캔할 때 모든 형식을 찾고, 코드마다 위치를 함께 알려 줍니다. 필요한 형식만 찾으려면 이름을 적으세요. `--formats ean13,code128`

**손상되었거나 로고에 가려진 QR코드도 읽나요?**<br>대부분 읽습니다. 오류 정정 기능이 빠진 부분을 채워 주기 때문입니다. 너무 많이 가려지면 어떤 리더로도 내용을 되살릴 수 없습니다.

**이미지가 인터넷으로 전송되나요?**<br>아니요. 스캐너는 프로그램 안에서 실행되고, 네트워크에 연결하지 않으며, 이미지를 보내지 않습니다. 네트워크는 설치할 때만 필요합니다.

**PDF 안의 QR코드는 어떻게 읽나요?**<br>먼저 각 페이지를 이미지로 바꾼 다음 읽으면 됩니다. 예: `pdftoppm -r 200 -png file.pdf page`

**무료인가요? 상업용 제품에도 쓸 수 있나요?**<br>네, 둘 다 가능합니다. 패키지에 들어 있는 라이선스 문서만 함께 두면 됩니다.

## QR Code AI

이 엔진은 QR Code AI를 위해 만들었습니다. 지금 바로 스캔하려면 [온라인 QR코드 스캐너](https://qrcode-ai.com/ko-KR/qr%EC%BD%94%EB%93%9C-%EC%8A%A4%EC%BA%90%EB%84%88)나 [온라인 바코드 스캐너](https://qrcode-ai.com/ko-KR/%EB%B0%94%EC%BD%94%EB%93%9C-%EC%8A%A4%EC%BA%90%EB%84%88)를 여세요. 카메라, 파일, 붙여넣은 이미지를 모두 읽고 계정도 필요 없습니다. iPhone과 Android용 [QR코드 스캐너 앱](https://qrcode-ai.com/ko-KR/qr%EC%BD%94%EB%93%9C-%EC%8A%A4%EC%BA%90%EB%84%88/app)과 [바코드 스캐너 앱](https://qrcode-ai.com/ko-KR/%EB%B0%94%EC%BD%94%EB%93%9C-%EC%8A%A4%EC%BA%90%EB%84%88/app)은 무료이고 광고가 없으며 인터넷 없이도 작동합니다.

이 프로젝트는 코드를 읽기만 하고 만들지는 않습니다. 로고와 색을 넣은 코드가 필요하면 [QR코드 만들기](https://qrcode-ai.com/ko-KR/QR%EC%BD%94%EB%93%9C-%EB%A7%8C%EB%93%A4%EA%B8%B0)를, EAN-13, UPC-A, Code 128, Data Matrix가 필요하면 [바코드 생성기](https://qrcode-ai.com/ko-KR/%EB%B0%94%EC%BD%94%EB%93%9C-%EC%83%9D%EC%84%B1%EA%B8%B0)를 이용하세요. 쓰고 있는 프로그램에 [QR코드 읽기 기능](https://qrcode-ai.com/ko-KR/qr%EC%BD%94%EB%93%9C-%EC%8A%A4%EC%BA%90%EB%84%88/integrations)과 [바코드 읽기 기능](https://qrcode-ai.com/ko-KR/%EB%B0%94%EC%BD%94%EB%93%9C-%EC%8A%A4%EC%BA%90%EB%84%88/integrations)을 넣는 방법은 한국어 가이드에 있습니다. 그 밖의 내용은 [qrcode-ai.com](https://qrcode-ai.com/ko-KR)에서 볼 수 있습니다.

## 문서, 도움말, 라이선스

한국어로 된 짧은 안내서도 있습니다: [사진 속 QR코드와 바코드 읽기](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/ko).

자세한 문서는 영어로 제공됩니다. [안내서와 튜토리얼](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), [`qrscan` 명령어](../api/cli.mdx), [Node.js](../api/node.mdx), [브라우저](../api/wasm.mdx), [Python](https://qrcode-barcode-scanner.readthedocs.io/en/latest/), [Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/) 페이지, [결과의 모든 항목](../api/report.mdx), [다른 리더와의 비교](../comparison.mdx)를 볼 수 있습니다.

읽히지 않는 코드가 있나요? 사진과 사용한 버전을 적어 [이슈](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues)를 열어 주세요. 보안 취약점은 [보안 정책](../../SECURITY.md)(영어)에 따라 알려 주세요.

프로젝트의 소스 코드는 [MIT 라이선스](../../LICENSE)를 따르고, 엔진이 들어 있는 패키지는 `MIT AND Apache-2.0 AND ISC`를 따릅니다. 라이선스 문서를 함께 두면 유료 제품을 포함해 어디서든 쓰고, 고치고, 다시 배포할 수 있습니다. 패키지별 내용은 [라이선스 안내](../../LICENSING.md)(영어)에 있습니다.

<sub>언어와 도구의 이름 및 로고는 각 소유자의 것입니다. 해당 도구를 가리키기 위해서만 썼으며 제휴 관계를 뜻하지 않습니다. 이미지 속 브랜드, 행사, 가격은 모두 가상입니다.</sub>
