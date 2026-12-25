<p align="center">
  <a href="https://aur.archlinux.org/packages/qrcode-barcode-scanner-bin">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-arch-dark.gif?v=7bcc8b4ea3b0">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-arch-light.gif?v=7b6d678f975d" alt="QR Code &amp; Barcode Scanner CLI for Arch Linux: the Arch Linux logo, the commands that build the AUR package, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner for Arch Linux

The AUR package `qrcode-barcode-scanner-bin` installs `qrscan`, a command that reads QR codes, Data Matrix and barcodes from image files and prints a JSON report. It installs the official program of the release on Arch Linux x86_64 and on Arch Linux ARM aarch64. Nothing is compiled.

## Install and scan an image

Read the `PKGBUILD` first, as with every AUR package, then build and install it:

```sh
git clone https://aur.archlinux.org/qrcode-barcode-scanner-bin.git
cd qrcode-barcode-scanner-bin
less PKGBUILD
makepkg -si
```

With an AUR helper, `yay -S qrcode-barcode-scanner-bin` or `paru -S qrcode-barcode-scanner-bin` does the same.

Scan the sample picture of a parcel. `jq` picks the format and the text of each code (`sudo pacman -S jq`):

```sh
curl -fLO https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg
qrscan parcel.jpg | jq -ac '.detections[] | [.symbology, .content.text]'
```

```text
["qr_code","https://qrc-ai.com/76xMa"]
["code128","STOCK-4827"]
```

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#examples">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-dark.png?v=f17e7cda09dd">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-light.png?v=8f49f18f6114" alt="A yellow parcel with a blue QR code and a Code 128 barcode, each outlined where the scanner measured it, next to the two values it read: https://qrc-ai.com/76xMa and STOCK-4827" width="100%">
    </picture>
  </a>
</p>

`qrscan parcel.jpg` alone prints the full report, and `qrscan --pretty parcel.jpg` prints a short summary for a person. The picture stays on your computer. A picture without a code gives an empty list and the exit code 1; a file that is not a picture gives the exit code 2.

<!-- qrcode-ai-readme-actions:v2 -->

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20install%20the%20qrscan%20command%20on%20Arch%20Linux%20and%20scan%20an%20image%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Arch%20Linux%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20The%20AUR%20package%20qrcode-barcode-scanner-bin%20installs%20qrscan%2C%20a%20command%20that%20reads%20QR%20codes%2C%20Data%20Matrix%20and%20barcodes%20from%20image%20files%20and%20prints%20a%20JSON%20report.%20It%20installs%20the%20official%20program%20of%20the%20release%20on%20Arch%20Linux%20x86_64%20and%20on%20Arch%20Linux%20ARM%20aarch64.%20Nothing%20is%20compiled.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Faur%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20install%20the%20qrscan%20command%20on%20Arch%20Linux%20and%20scan%20an%20image%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Arch%20Linux%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20The%20AUR%20package%20qrcode-barcode-scanner-bin%20installs%20qrscan%2C%20a%20command%20that%20reads%20QR%20codes%2C%20Data%20Matrix%20and%20barcodes%20from%20image%20files%20and%20prints%20a%20JSON%20report.%20It%20installs%20the%20official%20program%20of%20the%20release%20on%20Arch%20Linux%20x86_64%20and%20on%20Arch%20Linux%20ARM%20aarch64.%20Nothing%20is%20compiled.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Faur%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20install%20the%20qrscan%20command%20on%20Arch%20Linux%20and%20scan%20an%20image%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Arch%20Linux%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20The%20AUR%20package%20qrcode-barcode-scanner-bin%20installs%20qrscan%2C%20a%20command%20that%20reads%20QR%20codes%2C%20Data%20Matrix%20and%20barcodes%20from%20image%20files%20and%20prints%20a%20JSON%20report.%20It%20installs%20the%20official%20program%20of%20the%20release%20on%20Arch%20Linux%20x86_64%20and%20on%20Arch%20Linux%20ARM%20aarch64.%20Nothing%20is%20compiled.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Faur%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20install%20the%20qrscan%20command%20on%20Arch%20Linux%20and%20scan%20an%20image%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Arch%20Linux%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20The%20AUR%20package%20qrcode-barcode-scanner-bin%20installs%20qrscan%2C%20a%20command%20that%20reads%20QR%20codes%2C%20Data%20Matrix%20and%20barcodes%20from%20image%20files%20and%20prints%20a%20JSON%20report.%20It%20installs%20the%20official%20program%20of%20the%20release%20on%20Arch%20Linux%20x86_64%20and%20on%20Arch%20Linux%20ARM%20aarch64.%20Nothing%20is%20compiled.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Faur%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I install the qrscan command on Arch Linux and scan an image? This is about QR Code & Barcode Scanner for Arch Linux, open source and published by QR Code AI. Provided README context (verify against the sources): The AUR package qrcode-barcode-scanner-bin installs qrscan, a command that reads QR codes, Data Matrix and barcodes from image files and prints a JSON report. It installs the official program of the release on Arch Linux x86_64 and on Arch Linux ARM aarch64. Nothing is compiled. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/aur/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/cli https://qrcode-ai.com/en-US/barcode-scanner/cli https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Update or remove it

`yay -Syu` or `paru -Syu` updates it with your other AUR packages. Without a helper, run `git pull` in the cloned folder, then `makepkg -si` again. `sudo pacman -Rns qrcode-barcode-scanner-bin` removes it.

## If something goes wrong

| What you see | What to do |
|---|---|
| `… are in conflict (qrscan)` | `qrscan-bin` is another program that also installs `/usr/bin/qrscan`. Keep one of the two. |
| `One or more files did not pass the validity check!` | The download is incomplete, or the recipe is older than the release. Run `git pull`, remove the archive and run `makepkg -si` again. |
| `"detections":[]` for a picture that shows a code | Crop closer, use a sharper photo, and read [why a code does not scan](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/fix-a-code/code-not-scanning). |

Report a scanning problem in the [scanner repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues), and a packaging problem in the comments of the [AUR page](https://aur.archlinux.org/packages/qrcode-barcode-scanner-bin).

## Learn more

The [QR code scanner command line guide](https://qrcode-ai.com/en-US/qr-code-scanner/cli) and the [barcode scanner command line guide](https://qrcode-ai.com/en-US/barcode-scanner/cli) explain the options and the report. The [command line tutorial](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/tutorials/command-line) turns a folder of photos into a CSV file.

To read one code without installing anything, open the [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or the [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) in a browser. On a phone, use the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app). To make a label of your own to test with, use the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator).

## What the recipe does

The [`PKGBUILD`](PKGBUILD) downloads the [0.14.2 release archive](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/v0.14.2) of your processor, checks its SHA-256 and installs the program without changing a byte. The license texts and the build record go to `/usr/share/licenses/qrcode-barcode-scanner-bin`. The [changelog](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/CHANGELOG.md) says what each version changes.

The recipe is licensed under [0BSD](LICENSE). The program keeps its own license, `MIT AND Apache-2.0`, and the release publishes the
[corresponding source archive](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/v0.14.2/qrcode-barcode-scanner-cli-0.14.2-source.tar.gz)
and the [SHA-256 list](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/v0.14.2/qrcode-barcode-scanner-cli-0.14.2-SHA256SUMS).

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**. The license of each component is stated in its own license files.

<!-- qrscan-source-license:v1 -->

## Source license

Project-authored scanner code and documentation in this checkout are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute this source in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version. A pinned engine, adapter or bundle may therefore have different terms from this working source. Read its packaged license and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) before reuse. The source change does not replace an archive or publish a new version.

<!-- /qrscan-source-license:v1 -->
