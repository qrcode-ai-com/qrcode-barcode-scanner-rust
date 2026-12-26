<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/appimage-v0.15.0">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-appimage-dark.gif?v=278205e3ab47">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-appimage-light.gif?v=1efd6c0c4953" alt="QR Code &amp; Barcode Scanner CLI as one Linux file: the AppImage logo, the commands that run the file, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner AppImage

This AppImage is `qrscan` in one file: it reads QR codes and barcodes from images on Linux and prints one line for each code, or a full JSON report, with nothing to install. It is the official command line program of the release, for x86_64 and aarch64.

## Download and run

```sh
curl -fL -o qrscan.AppImage \
  "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/appimage-v0.15.0/qrcode-barcode-scanner-0.15.0-$(uname -m).AppImage"
chmod +x qrscan.AppImage
./qrscan.AppImage --version
```

An AppImage mounts itself with FUSE. Where FUSE is missing, as in most containers, set `APPIMAGE_EXTRACT_AND_RUN=1` before the command. The [AppImage catalogue](https://appimage.github.io/qrcode-barcode-scanner/) lists the application too. To remove it, delete the file.

## Scan an image

```sh
curl -fLO https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg
./qrscan.AppImage parcel.jpg --plain
```

The parcel carries a QR code and a Code 128 barcode, and one scan returns both:

```text
qr_code	https://qrc-ai.com/76xMa
code128	STOCK-4827
```

The picture stays on your computer. Without `--plain`, the command prints the full JSON report, with the place of each code in the picture. `./qrscan.AppImage --pretty parcel.jpg` prints a short summary for a person.

![A yellow parcel with a QR code and a Code 128 barcode, each outlined, next to a terminal where qrscan prints https://qrc-ai.com/76xMa and STOCK-4827](screenshot.png)

A picture without a code prints no line; in the JSON report, its list is empty, `"detections":[]`. A script can rely on the exit code:

| Exit code | Meaning |
|---|---|
| 0 | At least one code was read |
| 1 | The picture was read, and no code was found |
| 2 | The picture could not be opened or decoded |

The [command line tutorial](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/tutorials/command-line) goes further, with a script that turns a folder of photos into a CSV file.

<!-- qrcode-ai-readme-actions:v2 -->

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20run%20the%20qrscan%20AppImage%20on%20Linux%20and%20scan%20an%20image%20with%20it%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20AppImage%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20AppImage%20is%20qrscan%20in%20one%20file%3A%20it%20reads%20QR%20codes%20and%20barcodes%20from%20images%20on%20Linux%20and%20prints%20one%20line%20for%20each%20code%2C%20or%20a%20full%20JSON%20report%2C%20with%20nothing%20to%20install.%20It%20is%20the%20official%20command%20line%20program%20of%20the%20release%2C%20for%20x86_64%20and%20aarch64.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fappimage%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20run%20the%20qrscan%20AppImage%20on%20Linux%20and%20scan%20an%20image%20with%20it%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20AppImage%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20AppImage%20is%20qrscan%20in%20one%20file%3A%20it%20reads%20QR%20codes%20and%20barcodes%20from%20images%20on%20Linux%20and%20prints%20one%20line%20for%20each%20code%2C%20or%20a%20full%20JSON%20report%2C%20with%20nothing%20to%20install.%20It%20is%20the%20official%20command%20line%20program%20of%20the%20release%2C%20for%20x86_64%20and%20aarch64.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fappimage%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20run%20the%20qrscan%20AppImage%20on%20Linux%20and%20scan%20an%20image%20with%20it%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20AppImage%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20AppImage%20is%20qrscan%20in%20one%20file%3A%20it%20reads%20QR%20codes%20and%20barcodes%20from%20images%20on%20Linux%20and%20prints%20one%20line%20for%20each%20code%2C%20or%20a%20full%20JSON%20report%2C%20with%20nothing%20to%20install.%20It%20is%20the%20official%20command%20line%20program%20of%20the%20release%2C%20for%20x86_64%20and%20aarch64.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fappimage%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20run%20the%20qrscan%20AppImage%20on%20Linux%20and%20scan%20an%20image%20with%20it%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20AppImage%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20AppImage%20is%20qrscan%20in%20one%20file%3A%20it%20reads%20QR%20codes%20and%20barcodes%20from%20images%20on%20Linux%20and%20prints%20one%20line%20for%20each%20code%2C%20or%20a%20full%20JSON%20report%2C%20with%20nothing%20to%20install.%20It%20is%20the%20official%20command%20line%20program%20of%20the%20release%2C%20for%20x86_64%20and%20aarch64.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fappimage%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I run the qrscan AppImage on Linux and scan an image with it? This is about QR Code & Barcode Scanner AppImage, open source and published by QR Code AI. Provided README context (verify against the sources): This AppImage is qrscan in one file: it reads QR codes and barcodes from images on Linux and prints one line for each code, or a full JSON report, with nothing to install. It is the official command line program of the release, for x86_64 and aarch64. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/appimage/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/cli https://qrcode-ai.com/en-US/barcode-scanner/cli https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## If something goes wrong

| What you see | What to do |
|---|---|
| `Permission denied` | Run `chmod +x qrscan.AppImage` first. |
| An error that names FUSE | Set `APPIMAGE_EXTRACT_AND_RUN=1` before the command. |
| `Exec format error` | The file is for another processor. Take the one that ends in the answer of `uname -m`. |
| A double click opens nothing | `qrscan` is a command. Run it in a terminal with a picture. |
| `"detections":[]` for a picture that shows a code | Crop closer, use a sharper photo, and read [why a code does not scan](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/fix-a-code/code-not-scanning). |

Report a problem in the [scanner repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues).

## Which systems it runs on

The file holds the static musl program of the 0.15.0 release, which asks for no C library: it runs on Alpine as on Debian, Ubuntu, Fedora and AlmaLinux 8.

## Update it

The file carries update information, and its release holds a `.zsync` file. [AppImageUpdate](https://github.com/AppImageCommunity/AppImageUpdate) then downloads only the parts that changed. The [changelog](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/CHANGELOG.md) says what each version changes.

## Build it

On a Linux machine of the target architecture, with `bash`, `coreutils`, `tar`, `gzip` and `zsync`, put four files in one folder:

| File | From |
| --- | --- |
| `qrcode-barcode-scanner-cli-0.15.0-SHA256SUMS` | the [engine release](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/v0.15.0) |
| `qrcode-barcode-scanner-cli-0.15.0-<architecture>-unknown-linux-musl.tar.gz` | the same release |
| `appimagetool-<architecture>.AppImage` | [appimagetool 1.9.1](https://github.com/AppImage/appimagetool/releases/tag/1.9.1) |
| `runtime-<architecture>` | [type2-runtime 20251108](https://github.com/AppImage/type2-runtime/releases/tag/20251108) |

```sh
mkdir -p out
bash distribution/appimage/build.sh x86_64 /path/to/inputs out
```

[build.sh](build.sh) checks the SHA-256 of each input and of the program, compiles nothing, and gives the same bytes at each run. [The workflow](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/workflows/appimage.yml) builds both architectures twice, validates the desktop entry and the AppStream description, then scans the label with [judge.sh](judge.sh) on the runner and on Alpine, Debian, AlmaLinux 8, Ubuntu 22.04 and Fedora, without network.

The desktop entry and the AppStream description carry the name, a summary, three paragraphs and the search words in 38 languages besides English. A software centre shows the ones of its user. Keep three paragraphs or more in each language: AppStream drops a shorter one, and the workflow fails if that happens.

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

qrscan 0.15.0 is licensed `MIT AND Apache-2.0 AND ISC`: MIT for the project's own code, Apache-2.0 for the GS1 tables and the rxing reader code it retains, ISC for its QR code search, derived from quirc. The AppImage carries the license texts, the GS1 `NOTICE`, the third-party notices and the address of the source. Its AppStream description is CC0-1.0.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**.

<!-- qrscan-source-license:v1 -->

## Source license

Project-authored scanner code and documentation in this checkout are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute this source in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version. A pinned engine, adapter or bundle may therefore have different terms from this working source. Read its packaged license and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) before reuse. The source change does not replace an archive or publish a new version.

<!-- /qrscan-source-license:v1 -->
