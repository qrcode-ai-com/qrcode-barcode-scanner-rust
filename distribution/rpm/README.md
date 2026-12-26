<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/rpm-packages-v0.14.2">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-fedora-dark.gif?v=661af61590a8">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-fedora-light.gif?v=64ad0a34939a" alt="QR Code &amp; Barcode Scanner CLI for Fedora: the Fedora logo, the dnf commands, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner for Fedora

`qrscan` reads QR codes and barcodes from image files on Fedora and prints a JSON report. Install it with two commands from the [COPR project](https://copr.fedorainfracloud.org/coprs/thibautmelen/qrcode-barcode-scanner/). The package holds the official Linux program of the release, for x86_64 and aarch64.

## Install

```sh
sudo dnf copr enable thibautmelen/qrcode-barcode-scanner
sudo dnf install qrcode-barcode-scanner
qrscan --version
```

COPR serves Fedora 43, 44, 45 and Rawhide, and Enterprise Linux 9 and 10 with EPEL. `sudo dnf upgrade` then brings each new version. The package is not in the official Fedora repositories.

To remove it:

```sh
sudo dnf remove qrcode-barcode-scanner
sudo dnf copr remove thibautmelen/qrcode-barcode-scanner
```

### Install one file

On Fedora 44, without adding a repository:

```sh
sudo dnf install \
  "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/rpm-packages-v0.14.2/qrcode-barcode-scanner-0.14.2-1.fc44.$(uname -m).rpm"
```

The SHA-256 of each file is on the [package release](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/rpm-packages-v0.14.2).

## Scan an image

```sh
curl -fL -o label.jpg https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg
qrscan label.jpg --plain
```

The picture shows a parcel. Its label holds a QR code and a Code 128 barcode, and one scan returns both:

```text
qr_code	https://qrc-ai.com/76xMa
code128	STOCK-4827
```

Without `--plain`, the command prints the full JSON report. It exits with 0 when it found a code, 1 when it found none and 2 when it could not read the image. The image stays on your computer.

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#examples">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-dark.png?v=f17e7cda09dd">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-light.png?v=8f49f18f6114" alt="A QR code and Code 128 decoded from the same image, each outlined where the engine measured it" width="100%">
    </picture>
  </a>
</p>
<!-- qrcode-ai-readme-actions:v2 -->

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20install%20the%20qrscan%20command%20on%20Fedora%20and%20scan%20an%20image%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Fedora%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20qrscan%20reads%20QR%20codes%20and%20barcodes%20from%20image%20files%20on%20Fedora%20and%20prints%20a%20JSON%20report.%20Install%20it%20with%20two%20commands%20from%20the%20COPR%20project.%20The%20package%20holds%20the%20official%20Linux%20program%20of%20the%20release%2C%20for%20x86_64%20and%20aarch64.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Frpm%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20install%20the%20qrscan%20command%20on%20Fedora%20and%20scan%20an%20image%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Fedora%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20qrscan%20reads%20QR%20codes%20and%20barcodes%20from%20image%20files%20on%20Fedora%20and%20prints%20a%20JSON%20report.%20Install%20it%20with%20two%20commands%20from%20the%20COPR%20project.%20The%20package%20holds%20the%20official%20Linux%20program%20of%20the%20release%2C%20for%20x86_64%20and%20aarch64.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Frpm%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20install%20the%20qrscan%20command%20on%20Fedora%20and%20scan%20an%20image%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Fedora%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20qrscan%20reads%20QR%20codes%20and%20barcodes%20from%20image%20files%20on%20Fedora%20and%20prints%20a%20JSON%20report.%20Install%20it%20with%20two%20commands%20from%20the%20COPR%20project.%20The%20package%20holds%20the%20official%20Linux%20program%20of%20the%20release%2C%20for%20x86_64%20and%20aarch64.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Frpm%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20install%20the%20qrscan%20command%20on%20Fedora%20and%20scan%20an%20image%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Fedora%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20qrscan%20reads%20QR%20codes%20and%20barcodes%20from%20image%20files%20on%20Fedora%20and%20prints%20a%20JSON%20report.%20Install%20it%20with%20two%20commands%20from%20the%20COPR%20project.%20The%20package%20holds%20the%20official%20Linux%20program%20of%20the%20release%2C%20for%20x86_64%20and%20aarch64.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Frpm%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I install the qrscan command on Fedora and scan an image? This is about QR Code & Barcode Scanner for Fedora, open source and published by QR Code AI. Provided README context (verify against the sources): qrscan reads QR codes and barcodes from image files on Fedora and prints a JSON report. Install it with two commands from the COPR project. The package holds the official Linux program of the release, for x86_64 and aarch64. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/rpm/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/cli https://qrcode-ai.com/en-US/barcode-scanner/cli https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Build the package

The spec wraps the 0.15.0 Linux archives and keeps the program as published. On Fedora 44 with `rpm-build`, put both GNU/Linux archives and the source archive of the [engine release](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/v0.15.0) in `rpm-build/SOURCES`, then run:

```sh
rpmbuild -ba --define "_topdir $PWD/rpm-build" distribution/rpm/qrcode-barcode-scanner.spec
```

[The spec](qrcode-barcode-scanner.spec) pins the SHA-256 of the three archives and checks the program before it packages it. The source RPM holds the same archives, so it rebuilds without network.

## Rebuild the published files

The published `0.14.2-1.fc44` RPMs come from the spec of the tag
`rpm-packages-v0.14.2` and two commands on Fedora 44. The spec on `main`
can be at a later release. On aarch64, `rpmbuild -ba` writes the aarch64 RPM and the source RPM: two separate
runs wrote the same bytes. On x86_64, `rpmbuild --rebuild` of that source RPM
writes the x86_64 RPM. The build host, set
here by `_buildhost`, and the top directory of the first command, which the
source RPM keeps in its expanded spec, end up in the files: keep both as
written. `rpmbuild -ba` on x86_64 and `--rebuild` on aarch64 write RPMs that
differ from the published bytes. Check the three files against the SHA-256
manifest of the release.

```sh
git checkout rpm-packages-v0.14.2
# aarch64, with the three engine archives in /tmp/rpm/SOURCES
rpmbuild -ba --define "_topdir /tmp/rpm" --define "_buildhost reproducible.invalid" \
  distribution/rpm/qrcode-barcode-scanner.spec
# x86_64, with the source RPM written above or the one of the release
rpmbuild --rebuild --define "_topdir /tmp/rpm" --define "_buildhost reproducible.invalid" \
  qrcode-barcode-scanner-0.14.2-1.fc44.src.rpm
sha256sum --check --ignore-missing qrcode-barcode-scanner-rpm-0.14.2-1.fc44-SHA256SUMS
```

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
