<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-cli-dark.gif?v=42c69ec66215">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-cli-light.gif?v=b05b1c90c0a4" alt="QR Code &amp; Barcode Scanner CLI: qrscan commands in a terminal, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner for Wasmer

Read every QR code and barcode in an image with Wasmer. This folder builds the Wasmer package of `qrscan` 0.15.0, the scanner's command line compiled to WebAssembly (`wasm32-wasip1`). It reads an image file and prints a JSON report, on any machine that runs Wasmer, without a network connection.

The package is public in the [Wasmer registry](https://wasmer.io/qrcode-ai-com/qrcode-barcode-scanner). From the root of a checkout of this repository, run it on the [sample picture of a market table](../../docs/assets/scenes/market.jpg):

```sh
wasmer run --volume "$PWD/docs/assets/scenes:/data" qrcode-ai-com/qrcode-barcode-scanner@0.15.0 -- /data/market.jpg
```

Wasmer downloads the package the first time.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-dark.jpg?v=c7f0a8f02ed0">
    <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-light.jpg?v=49a6a7bb0f1f" alt="A market table seen from above and the five codes the scanner read in it: a QR code on a pesto tag, a Data Matrix on a basil card, an Aztec code and a Code 128 on a receipt, and an EAN-13 on a lime sticker" width="100%">
  </picture>
</p>

The picture holds five codes. The report's `detections` list has them all:

| `symbology` | `content.text` |
|---|---|
| `qr_code` | `https://qrcode-ai.com` |
| `data_matrix` | `CRATE-07` |
| `aztec` | `PAID 14.50` |
| `ean13` | `2400612002405` |
| `code128` | `48120612` |

Add `--pretty` for a summary that people can read.

No Wasmer? Open your image in the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner), or scan by hand with the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app). The [QR code scanner command line guide](https://qrcode-ai.com/en-US/qr-code-scanner/cli) and the [barcode scanner command line guide](https://qrcode-ai.com/en-US/barcode-scanner/cli) install the native command and explain its options and report.

To test with a value you know, make a [QR code for a link](https://qrcode-ai.com/en-US/qr-code-generator/link) or a [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128). The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) also makes codes for Wi-Fi, contacts and files, and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) makes EAN and UPC.

## Use your own image

The module sees only the folders you map. `--volume HOST:GUEST` maps a folder of your computer to a path inside the module, and the image path you pass is the inside one. Options after `--` go to `qrscan`, for example `--profile fast` or `--budget-ms 0`. It exits with 0 when it found a code, 1 when it found none and 2 when it could not read the image.

`qrscan-in-wasmer.sh` maps the folder of the image for you:

```sh
QRSCAN_WASMER_ONLINE=1 QRSCAN_WASMER_PACKAGE=qrcode-ai-com/qrcode-barcode-scanner@0.15.0 \
  distribution/wasmer/qrscan-in-wasmer.sh docs/assets/scenes/parcel.jpg --profile full
```

To run a package you [built](#build-and-check-it), name its folder in `QRSCAN_WASMER_PACKAGE` and leave out `QRSCAN_WASMER_ONLINE`: Wasmer then runs offline.

<!-- qrcode-ai-readme-actions:v2 -->

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20run%20the%20qrscan%20command%20with%20Wasmer%20and%20give%20it%20a%20folder%20of%20images%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Wasmer%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20every%20QR%20code%20and%20barcode%20in%20an%20image%20with%20Wasmer.%20This%20folder%20builds%20the%20Wasmer%20package%20of%20qrscan%200.15.0%2C%20the%20scanner%27s%20command%20line%20compiled%20to%20WebAssembly%20%28wasm32-wasip1%29.%20It%20reads%20an%20image%20file%20and%20prints%20a%20JSON%20report%2C%20on%20any%20machine%20that%20runs%20Wasmer%2C%20without%20a%20network%20connection.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fwasmer%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20run%20the%20qrscan%20command%20with%20Wasmer%20and%20give%20it%20a%20folder%20of%20images%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Wasmer%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20every%20QR%20code%20and%20barcode%20in%20an%20image%20with%20Wasmer.%20This%20folder%20builds%20the%20Wasmer%20package%20of%20qrscan%200.15.0%2C%20the%20scanner%27s%20command%20line%20compiled%20to%20WebAssembly%20%28wasm32-wasip1%29.%20It%20reads%20an%20image%20file%20and%20prints%20a%20JSON%20report%2C%20on%20any%20machine%20that%20runs%20Wasmer%2C%20without%20a%20network%20connection.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fwasmer%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20run%20the%20qrscan%20command%20with%20Wasmer%20and%20give%20it%20a%20folder%20of%20images%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Wasmer%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20every%20QR%20code%20and%20barcode%20in%20an%20image%20with%20Wasmer.%20This%20folder%20builds%20the%20Wasmer%20package%20of%20qrscan%200.15.0%2C%20the%20scanner%27s%20command%20line%20compiled%20to%20WebAssembly%20%28wasm32-wasip1%29.%20It%20reads%20an%20image%20file%20and%20prints%20a%20JSON%20report%2C%20on%20any%20machine%20that%20runs%20Wasmer%2C%20without%20a%20network%20connection.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fwasmer%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20run%20the%20qrscan%20command%20with%20Wasmer%20and%20give%20it%20a%20folder%20of%20images%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Wasmer%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20every%20QR%20code%20and%20barcode%20in%20an%20image%20with%20Wasmer.%20This%20folder%20builds%20the%20Wasmer%20package%20of%20qrscan%200.15.0%2C%20the%20scanner%27s%20command%20line%20compiled%20to%20WebAssembly%20%28wasm32-wasip1%29.%20It%20reads%20an%20image%20file%20and%20prints%20a%20JSON%20report%2C%20on%20any%20machine%20that%20runs%20Wasmer%2C%20without%20a%20network%20connection.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fwasmer%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I run the qrscan command with Wasmer and give it a folder of images? This is about QR Code & Barcode Scanner for Wasmer, open source and published by QR Code AI. Provided README context (verify against the sources): Read every QR code and barcode in an image with Wasmer. This folder builds the Wasmer package of qrscan 0.15.0, the scanner's command line compiled to WebAssembly (wasm32-wasip1). It reads an image file and prints a JSON report, on any machine that runs Wasmer, without a network connection. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/wasmer/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/cli https://qrcode-ai.com/en-US/barcode-scanner/cli https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Limits

- **One thread.** The module finds less within a time limit than the native command, which uses several threads. Pass `--budget-ms 0` when every code of the image matters.
- **Files only.** It reads an image from a mapped folder, not from standard input.
- **A crash ends the module.** The native command survives a crash inside one reader and still prints a report. The module stops without one. None of the images it is tested on does this.
- **Colour.** Wasmer presents its streams as a terminal, so messages on stderr can hold colour codes. Add `--env NO_COLOR=1` for plain text. The JSON report has none.
- **Memory.** A `wasm32` module addresses at most 4 GiB. The scanner's own size limits apply too.

## Build and check it

The module is built from tag v0.15.0 (commit `a807a04f8dd7b46db7147f2306fa51e2ee81ce3a`), never from a branch, so the version and the license the package states are those of its source. From the root of a checkout of the engine repository, with Rust 1.99.1, its `wasm32-wasip1` target and Python 3:

```sh
git clone --depth 1 --branch v0.15.0 https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust /tmp/engine-0.15.0
(cd /tmp/engine-0.15.0 && cargo build --locked --release --target wasm32-wasip1 -p qrcode-barcode-scanner-cli --bin qrscan)
python3 distribution/wasmer/package.py assemble --engine /tmp/engine-0.15.0 \
  --module /tmp/engine-0.15.0/target/wasm32-wasip1/release/qrscan.wasm --out /tmp/qrscan-wasmer-package
python3 distribution/wasmer/package.py verify /tmp/qrscan-wasmer-package
python3 distribution/wasmer/package.py --self-test
python3 distribution/wasmer/consume.py --self-test
```

`assemble` refuses a checkout whose commit is not the one of v0.15.0, a license or notice text that is not the one of the 0.15.0 release archives, and an output folder that is not empty. It lists the third-party crates with the same code as the release archives of the command line (`scripts/cli-release.py`), from `Cargo.lock`, for the `wasm32-wasip1` target. `verify` checks the exact list of files, `SHA256SUMS`, `SOURCE.json`, the manifest fields, the `notices` mapping, that the files taken from this folder are the ones of the checkout and that each license and notice text is the one of the 0.15.0 source, by its sha256. The workflow sets `RUSTFLAGS` to remap the build directory and the Cargo home to fixed paths, so the module does not depend on where it was built.

The module is a new build of the 0.15.0 source for a new target. It is not one of the files published for 0.15.0, which keep their bytes, and building it changes neither the tag nor the release.

## How it is tested

The workflow [`wasmer.yml`](../../.github/workflows/wasmer.yml) builds the module twice, in two directories, and requires the same bytes. On a new machine it then runs the package under Wasmer 7.6.0 on every image of the shared test set, and requires the exit code and the codes that the native `qrscan` 0.15.0 gives. It scans the sample with the three profiles, checks that the package Wasmer builds holds every licence notice, and removes everything. CI publishes nothing: the owner uploads each version.

[PAGE.md](PAGE.md) is the text of the registry page, and [LISTING.md](LISTING.md) has the steps to publish a version.

## Licence

The module and the package are `MIT AND Apache-2.0 AND ISC`, like the 0.15.0 source: MIT for the project's own source, Apache-2.0 for the GS1 Barcode Syntax Dictionary, the code made from it, and the reader code derived from rxing, ISC for the parts of its QR code search derived from quirc. `notices/` in the package holds the texts and notices of every part, and [LICENSE-NOTES.md](LICENSE-NOTES.md) names each one. The files of this folder are [MIT](LICENSE).

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**.

<!-- qrscan-source-license:v1 -->

## Source license

Project-authored scanner code and documentation in this checkout are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute this source in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version. A pinned engine, adapter or bundle may therefore have different terms from this working source. Read its packaged license and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) before reuse. The source change does not replace an archive or publish a new version.

<!-- /qrscan-source-license:v1 -->
