<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/linux-packages-v0.15.0">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-debian-dark.gif?v=1d7d9cf4c4e5">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-debian-light.gif?v=dddc6916e22b" alt="QR Code &amp; Barcode Scanner CLI for Debian and Ubuntu: the Debian logo, the apt commands, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner for Debian and Ubuntu

`qrscan` reads QR codes and barcodes from image files on Debian and Ubuntu and prints one line for each code, or a full JSON report. This package installs the official Linux program of the release, for `amd64` and `arm64`. Download it from the release: it is not in the Debian or Ubuntu archives.

## Install

```sh
arch=$(dpkg --print-architecture)
curl -fLO "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/linux-packages-v0.15.0/qrcode-barcode-scanner_0.15.0-1_$arch.deb"
sudo apt install "./qrcode-barcode-scanner_0.15.0-1_$arch.deb"
qrscan --version
```

The SHA-256 of each file is on the [package release](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/linux-packages-v0.15.0). `sudo apt purge qrcode-barcode-scanner` removes the package.

## Read five codes in one picture

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/README.md">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-dark.jpg?v=c7f0a8f02ed0">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-light.jpg?v=49a6a7bb0f1f" alt="A market table seen from above and the five codes the scanner read in it: a QR code on a pesto tag, a Data Matrix on a basil card, an Aztec code and a Code 128 on a receipt, and an EAN-13 on a lime sticker" width="100%">
    </picture>
  </a>
</p>

```sh
curl -fLO https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

```text
qr_code	https://qrcode-ai.com
data_matrix	CRATE-07
aztec	PAID 14.50
ean13	2400612002405
code128	48120612
```

Without `--plain`, the command prints the full JSON report, and `qrscan --pretty market.jpg` prints a short summary for a person. It exits with 0 when it found a code, 1 when it found none and 2 when it could not read the image. The picture stays on your computer.

<!-- qrcode-ai-readme-actions:v2 -->

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20install%20the%20qrscan%20command%20on%20Debian%20or%20Ubuntu%20and%20scan%20an%20image%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Debian%20and%20Ubuntu%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20qrscan%20reads%20QR%20codes%20and%20barcodes%20from%20image%20files%20on%20Debian%20and%20Ubuntu%20and%20prints%20one%20line%20for%20each%20code%2C%20or%20a%20full%20JSON%20report.%20This%20package%20installs%20the%20official%20Linux%20program%20of%20the%20release%2C%20for%20amd64%20and%20arm64.%20Download%20it%20from%20the%20release%3A%20it%20is%20not%20in%20the%20Debian%20or%20Ubuntu%20archives.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fdebian%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20install%20the%20qrscan%20command%20on%20Debian%20or%20Ubuntu%20and%20scan%20an%20image%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Debian%20and%20Ubuntu%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20qrscan%20reads%20QR%20codes%20and%20barcodes%20from%20image%20files%20on%20Debian%20and%20Ubuntu%20and%20prints%20one%20line%20for%20each%20code%2C%20or%20a%20full%20JSON%20report.%20This%20package%20installs%20the%20official%20Linux%20program%20of%20the%20release%2C%20for%20amd64%20and%20arm64.%20Download%20it%20from%20the%20release%3A%20it%20is%20not%20in%20the%20Debian%20or%20Ubuntu%20archives.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fdebian%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20install%20the%20qrscan%20command%20on%20Debian%20or%20Ubuntu%20and%20scan%20an%20image%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Debian%20and%20Ubuntu%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20qrscan%20reads%20QR%20codes%20and%20barcodes%20from%20image%20files%20on%20Debian%20and%20Ubuntu%20and%20prints%20one%20line%20for%20each%20code%2C%20or%20a%20full%20JSON%20report.%20This%20package%20installs%20the%20official%20Linux%20program%20of%20the%20release%2C%20for%20amd64%20and%20arm64.%20Download%20it%20from%20the%20release%3A%20it%20is%20not%20in%20the%20Debian%20or%20Ubuntu%20archives.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fdebian%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20install%20the%20qrscan%20command%20on%20Debian%20or%20Ubuntu%20and%20scan%20an%20image%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Debian%20and%20Ubuntu%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20qrscan%20reads%20QR%20codes%20and%20barcodes%20from%20image%20files%20on%20Debian%20and%20Ubuntu%20and%20prints%20one%20line%20for%20each%20code%2C%20or%20a%20full%20JSON%20report.%20This%20package%20installs%20the%20official%20Linux%20program%20of%20the%20release%2C%20for%20amd64%20and%20arm64.%20Download%20it%20from%20the%20release%3A%20it%20is%20not%20in%20the%20Debian%20or%20Ubuntu%20archives.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fdebian%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I install the qrscan command on Debian or Ubuntu and scan an image? This is about QR Code & Barcode Scanner for Debian and Ubuntu, open source and published by QR Code AI. Provided README context (verify against the sources): qrscan reads QR codes and barcodes from image files on Debian and Ubuntu and prints one line for each code, or a full JSON report. This package installs the official Linux program of the release, for amd64 and arm64. Download it from the release: it is not in the Debian or Ubuntu archives. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/debian/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/cli https://qrcode-ai.com/en-US/barcode-scanner/cli https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## If something goes wrong

| What you see | What to do |
|---|---|
| `Unsupported file ./qrcode-barcode-scanner…` | `apt` found no such file. Run it in the folder of the download and keep the `./` before the name. |
| `package architecture (amd64) does not match system` | You downloaded the file of another processor. Take the name that ends with the answer of `dpkg --print-architecture`. |
| `"detections":[]` for a picture that shows a code | Crop closer, use a sharper photo, and read [why a code does not scan](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/fix-a-code/code-not-scanning). |

`apt` does not look for a new version of a downloaded package: install the next file the same way. The [changelog](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/CHANGELOG.md) says what each version changes, and the [scanner repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) takes your problem reports.

## Build the package

The recipe wraps the 0.15.0 Linux archives and keeps the program as published. Put `qrcode-barcode-scanner-cli-0.15.0-SHA256SUMS`, the two GNU/Linux archives and the source archive of the [engine release](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/v0.15.0) in one folder. On Debian 12 with Bash, GNU tar, gzip and `dpkg-deb`:

```sh
mkdir out
distribution/debian/build.sh amd64 ./input ./out
distribution/debian/build.sh arm64 ./input ./out
```

[build.sh](build.sh) checks every input before it writes a package. The [source archive](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/v0.15.0/qrcode-barcode-scanner-cli-0.15.0-source.tar.gz) of the program stays on the release. Its SHA-256 is:

`ce877c009b615fb3c29c62d3e69746af91277f1bfb684edf3ee710b3df3e1655`.

## What an official Debian package needs

Debian packages each Rust crate on its own, so a `qrscan` package in the Debian archive needs its crates there first. On Linux, `qrscan` 0.15.0 uses 92 crates from crates.io. On 21 December 2026, Debian sid had 81 of them in a compatible version.

7 crates are in sid only in another major version:

| Crate | Used here | In Debian sid |
| --- | --- | --- |
| `anstream` | 1.0.0 | 0.6.21 |
| `anstyle-parse` | 1.0.0 | 0.2.7 |
| `base64` | 0.22.1 | 0.23.1 |
| `hashbrown` | 0.17.1 | 0.14.5, 0.16.1 |
| `lru` | 0.18.5 | 0.16.4 |
| `miniz_oxide` | 0.8.9 | 0.9.1 |
| `weezl` | 0.1.12 | 0.2.1 |

4 crates are not in sid: `qrcode-ai-rxing` 0.10.1, `rxing-one-d-proc-derive` 0.9.0, `core_detect` 1.0.0 and `multiversion_no_op` 1.0.0.

This list compares names and versions of the normal and build dependencies. It does not compare crate features or test dependencies. The [Ubuntu source package](../ppa/README.md) builds today with a copy of the crates beside the source.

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

The [QR code scanner command line guide](https://qrcode-ai.com/en-US/qr-code-scanner/cli) and the [barcode scanner command line guide](https://qrcode-ai.com/en-US/barcode-scanner/cli) explain every option and every field of the report.

To read one code without installing anything, open the [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or the [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) in a browser. On a phone, use the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app).

To make your own test label, create a code with the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator). A [QR code for a link](https://qrcode-ai.com/en-US/qr-code-generator/link) and a [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128) are good first tests: scan them and compare the text with what you typed.

## License

qrscan 0.15.0 is licensed `MIT AND Apache-2.0 AND ISC`: MIT for the project's own code, Apache-2.0 for the GS1 tables and the rxing reader code it retains, ISC for its QR code search, derived from quirc. The package installs the license texts, the GS1 `NOTICE` and the third-party notices with the command.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**.

<!-- qrscan-source-license:v1 -->

## Source license

Project-authored scanner code and documentation in this checkout are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute this source in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version. A pinned engine, adapter or bundle may therefore have different terms from this working source. Read its packaged license and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) before reuse. The source change does not replace an archive or publish a new version.

<!-- /qrscan-source-license:v1 -->
