<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-cli-dark.gif?v=42c69ec66215">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-cli-light.gif?v=b05b1c90c0a4" alt="QR Code &amp; Barcode Scanner CLI: qrscan commands in a terminal, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner for MSYS2

`qrscan` reads QR codes and barcodes from image files on Windows and prints a JSON report. This folder holds a PKGBUILD for the UCRT64, CLANG64 and CLANGARM64 environments of MSYS2. MSYS2 does not serve the package, so build it from this folder, or take the ready-made command from Scoop or Chocolatey.

## Install

In PowerShell, without compiling:

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

In a UCRT64 shell of MSYS2, from a checkout of this repository, build in a folder with a short path. The build writes deep folders, and `dlltool` cannot open a path over 260 characters:

```sh
pacman -S --needed base-devel mingw-w64-ucrt-x86_64-jq
mkdir -p /c/_
cp distribution/msys2/mingw-w64-qrcode-barcode-scanner/PKGBUILD /c/_/
cd /c/_
MINGW_ARCH=ucrt64 makepkg-mingw --syncdeps --noconfirm
pacman -U ./*.pkg.tar.zst
```

## Scan an image

```sh
curl -fLO https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg
qrscan parcel.jpg | jq -ac '.detections[] | [.symbology, .content.text]'
```

The parcel carries a QR code and a Code 128 barcode, and one scan returns both:

```text
["qr_code","https://qrc-ai.com/76xMa"]
["code128","STOCK-4827"]
```

The picture stays on your computer. Without `jq`, the command prints the full JSON report, with the place of each code in the picture. `qrscan --pretty parcel.jpg` prints a short summary for a person. The [command line tutorial](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/tutorials/command-line) goes further, with a folder of photos.

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#examples">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-dark.png?v=f17e7cda09dd">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-light.png?v=8f49f18f6114" alt="A yellow parcel with a blue QR code and a Code 128 barcode, each outlined where the scanner measured it, next to the two values it read: https://qrc-ai.com/76xMa and STOCK-4827" width="100%">
    </picture>
  </a>
</p>

The exit code is 0 when at least one code was read, 1 when the picture holds none, and 2 when the picture could not be opened or decoded.

<!-- qrcode-ai-readme-actions:v2 -->

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20build%20the%20qrscan%20package%20for%20MSYS2%20and%20test%20it%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20MSYS2%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20qrscan%20reads%20QR%20codes%20and%20barcodes%20from%20image%20files%20on%20Windows%20and%20prints%20a%20JSON%20report.%20This%20folder%20holds%20a%20PKGBUILD%20for%20the%20UCRT64%2C%20CLANG64%20and%20CLANGARM64%20environments%20of%20MSYS2.%20MSYS2%20does%20not%20serve%20the%20package%2C%20so%20build%20it%20from%20this%20folder%2C%20or%20take%20the%20ready-made%20command%20from%20Scoop%20or%20Chocolatey.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fmsys2%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20build%20the%20qrscan%20package%20for%20MSYS2%20and%20test%20it%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20MSYS2%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20qrscan%20reads%20QR%20codes%20and%20barcodes%20from%20image%20files%20on%20Windows%20and%20prints%20a%20JSON%20report.%20This%20folder%20holds%20a%20PKGBUILD%20for%20the%20UCRT64%2C%20CLANG64%20and%20CLANGARM64%20environments%20of%20MSYS2.%20MSYS2%20does%20not%20serve%20the%20package%2C%20so%20build%20it%20from%20this%20folder%2C%20or%20take%20the%20ready-made%20command%20from%20Scoop%20or%20Chocolatey.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fmsys2%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20build%20the%20qrscan%20package%20for%20MSYS2%20and%20test%20it%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20MSYS2%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20qrscan%20reads%20QR%20codes%20and%20barcodes%20from%20image%20files%20on%20Windows%20and%20prints%20a%20JSON%20report.%20This%20folder%20holds%20a%20PKGBUILD%20for%20the%20UCRT64%2C%20CLANG64%20and%20CLANGARM64%20environments%20of%20MSYS2.%20MSYS2%20does%20not%20serve%20the%20package%2C%20so%20build%20it%20from%20this%20folder%2C%20or%20take%20the%20ready-made%20command%20from%20Scoop%20or%20Chocolatey.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fmsys2%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20build%20the%20qrscan%20package%20for%20MSYS2%20and%20test%20it%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20MSYS2%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20qrscan%20reads%20QR%20codes%20and%20barcodes%20from%20image%20files%20on%20Windows%20and%20prints%20a%20JSON%20report.%20This%20folder%20holds%20a%20PKGBUILD%20for%20the%20UCRT64%2C%20CLANG64%20and%20CLANGARM64%20environments%20of%20MSYS2.%20MSYS2%20does%20not%20serve%20the%20package%2C%20so%20build%20it%20from%20this%20folder%2C%20or%20take%20the%20ready-made%20command%20from%20Scoop%20or%20Chocolatey.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fmsys2%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I build the qrscan package for MSYS2 and test it? This is about QR Code & Barcode Scanner for MSYS2, open source and published by QR Code AI. Provided README context (verify against the sources): qrscan reads QR codes and barcodes from image files on Windows and prints a JSON report. This folder holds a PKGBUILD for the UCRT64, CLANG64 and CLANGARM64 environments of MSYS2. MSYS2 does not serve the package, so build it from this folder, or take the ready-made command from Scoop or Chocolatey. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/msys2/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/cli https://qrcode-ai.com/en-US/barcode-scanner/cli https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## If something goes wrong

| What you see | What to do |
|---|---|
| `error: target not found: mingw-w64-ucrt-x86_64-qrcode-barcode-scanner` | MSYS2 does not serve the package. Build it as above, or use Scoop. |
| `dlltool` cannot open a file | The path is too long. Build in a folder such as `/c/_`. |
| `qrscan: command not found` after Scoop | MSYS2 shells leave the Windows PATH out. Run `export PATH="$PATH:$(cygpath "$USERPROFILE")/scoop/shims"`, then try again. |
| `"detections":[]` for a picture that shows a code | Crop closer, use a sharper photo, and read [why a code does not scan](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/fix-a-code/code-not-scanning). |

Report a problem in the [scanner repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues).

## What the package builds

[PKGBUILD](mingw-w64-qrcode-barcode-scanner/PKGBUILD) uses the Rust package of each environment. It compiles only the `qrcode-barcode-scanner-cli` crate from the [release source archive](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/v0.14.2/qrcode-barcode-scanner-cli-0.14.2-source.tar.gz), whose SHA-256 it pins, with the exact crates of its `Cargo.lock`. makepkg then runs the tests of the crate, and scans the mixed label in the `fast`, `frame` and `full` profiles: a build that misses one of the two codes fails. The [build workflow](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/workflows/integration-packaging-build.yml) builds and installs the UCRT64 package on Windows, then scans the label.

## What it reads

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-dark.gif?v=5ff78a54fe52">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-light.gif?v=e1461b6e7066" alt="The code families the engine reads: QR codes, matrix and stacked codes such as Data Matrix, retail barcodes such as EAN-13, and other linear barcodes such as Code 128" width="100%">
    </picture>
  </a>
</p>

Codes of different formats in one image come back in one report.

- QR: QR Code, Micro QR, rectangular Micro QR (rMQR)
- Matrix and stacked: Data Matrix, Aztec, PDF417, MaxiCode
- Retail: EAN-13, EAN-8, UPC-A, UPC-E
- Other linear: Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen

The [supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats) section states the known limits.

## Learn more, or try it in a browser

The [QR code scanner command line guide](https://qrcode-ai.com/en-US/qr-code-scanner/cli) and the [barcode scanner command line guide](https://qrcode-ai.com/en-US/barcode-scanner/cli) explain every option and every field of the report. The [free guide](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner) adds step-by-step tutorials and one page for each code format, with pictures.

To read one code without installing anything, open the [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or the [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) in a browser. On a phone, use the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app).

To make your own test label, create a code with the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator). A [QR code for a link](https://qrcode-ai.com/en-US/qr-code-generator/link) and a [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128) are good first tests: scan them and compare the text with what you typed.

## License

qrscan 0.14.2 is licensed `MIT AND Apache-2.0`: MIT for the project's own code, Apache-2.0 for the GS1 tables and the reader code it retains. The package installs the license texts, the GS1 `NOTICE` and the third-party notices with the command.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**.

<!-- qrscan-source-license:v1 -->

## Source license

Project-authored scanner code and documentation in this checkout are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute this source in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version. A pinned engine, adapter or bundle may therefore have different terms from this working source. Read its packaged license and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) before reuse. The source change does not replace an archive or publish a new version.

<!-- /qrscan-source-license:v1 -->
