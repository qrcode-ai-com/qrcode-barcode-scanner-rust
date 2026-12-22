<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-cli-dark.gif?v=e84805b8f980">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-cli-light.gif?v=1dc243096583" alt="QR Code &amp; Barcode Scanner CLI: qrscan commands in a terminal, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner for Wasmer

<!-- qrcode-ai-readme-actions:v2 -->

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Wasmer%20%28distribution%2Fwasmer%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20every%20QR%20code%20and%20barcode%20in%20an%20image%20with%20Wasmer.%20This%20folder%20builds%20the%20Wasmer%20package%20of%20qrscan%200.14.0%2C%20the%20scanner%27s%20command%20line%20compiled%20to%20WebAssembly%20%28wasm32-wasip1%29.%20It%20reads%20an%20image%20file%20and%20prints%20a%20JSON%20report%2C%20on%20any%20machine%20that%20runs%20Wasmer%2C%20without%20a%20network%20connection.%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fwasmer%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Wasmer%20%28distribution%2Fwasmer%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20every%20QR%20code%20and%20barcode%20in%20an%20image%20with%20Wasmer.%20This%20folder%20builds%20the%20Wasmer%20package%20of%20qrscan%200.14.0%2C%20the%20scanner%27s%20command%20line%20compiled%20to%20WebAssembly%20%28wasm32-wasip1%29.%20It%20reads%20an%20image%20file%20and%20prints%20a%20JSON%20report%2C%20on%20any%20machine%20that%20runs%20Wasmer%2C%20without%20a%20network%20connection.%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fwasmer%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Wasmer%20%28distribution%2Fwasmer%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20every%20QR%20code%20and%20barcode%20in%20an%20image%20with%20Wasmer.%20This%20folder%20builds%20the%20Wasmer%20package%20of%20qrscan%200.14.0%2C%20the%20scanner%27s%20command%20line%20compiled%20to%20WebAssembly%20%28wasm32-wasip1%29.%20It%20reads%20an%20image%20file%20and%20prints%20a%20JSON%20report%2C%20on%20any%20machine%20that%20runs%20Wasmer%2C%20without%20a%20network%20connection.%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fwasmer%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Wasmer%20%28distribution%2Fwasmer%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20every%20QR%20code%20and%20barcode%20in%20an%20image%20with%20Wasmer.%20This%20folder%20builds%20the%20Wasmer%20package%20of%20qrscan%200.14.0%2C%20the%20scanner%27s%20command%20line%20compiled%20to%20WebAssembly%20%28wasm32-wasip1%29.%20It%20reads%20an%20image%20file%20and%20prints%20a%20JSON%20report%2C%20on%20any%20machine%20that%20runs%20Wasmer%2C%20without%20a%20network%20connection.%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fwasmer%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

Choose an AI assistant to explain this destination using its public sources. Gemini opens gemini.google.com. Gemini, Copilot, DeepSeek, Meta AI and Qwen require pasting the prompt below; the other links include it in their URL. Sign-in or a manual paste may still be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
Help me understand QR Code & Barcode Scanner for Wasmer (distribution/wasmer/README.md) for QR Code & Barcode Scanner, the open-source scanner. Source documentation; publication is not implied. Provided README context (verify against the sources): Read every QR code and barcode in an image with Wasmer. This folder builds the Wasmer package of qrscan 0.14.0, the scanner's command line compiled to WebAssembly (wasm32-wasip1). It reads an image file and prints a JSON report, on any machine that runs Wasmer, without a network connection. Read the public documentation below. Explain what this destination does, its documented installation or access steps, a minimal example if supported, prerequisites, limitations and license. Distinguish published packages from working source and preparation. Cite your sources; if a page is unavailable or a fact cannot be checked, say so. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/wasmer/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/cli https://qrcode-ai.com/en-US/barcode-scanner/cli https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

Read every QR code and barcode in an image with Wasmer. This folder builds the Wasmer package of `qrscan` 0.14.0, the scanner's command line compiled to WebAssembly (`wasm32-wasip1`). It reads an image file and prints a JSON report, on any machine that runs Wasmer, without a network connection.

**The package is not in the Wasmer registry yet.** Until it is, run it from a folder: take the artifact `qrscan-wasmer-package` of the latest [Wasmer workflow run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/workflows/wasmer.yml?query=branch%3Amain+is%3Asuccess), which needs a GitHub account, or [build it](#build-and-check-it). Then, from a checkout of this repository:

```sh
wasmer run --offline --volume "$PWD/fixtures/symbology:/data" ./qrscan-wasmer-package -- /data/mixed-code128-qr.png
```

The sample holds a QR code and a Code 128 barcode. The report's `detections` list has both:

| `symbology` | `content.text` |
|---|---|
| `qr_code` | `https://qrc-ai.com/76xMa` |
| `code128` | `STOCK-4827` |

No Wasmer? Open your image in the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner), or scan by hand with the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app). The [QR code scanner command line guide](https://qrcode-ai.com/en-US/qr-code-scanner/cli) and the [barcode scanner command line guide](https://qrcode-ai.com/en-US/barcode-scanner/cli) install the native command and explain its options and report.

To test with a value you know, make a [QR code for a link](https://qrcode-ai.com/en-US/qr-code-generator/link) or a [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128). The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) also makes codes for Wi-Fi, contacts and files, and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) makes EAN and UPC.

## Use your own image

The module sees only the folders you map. `--volume HOST:GUEST` maps a folder of your computer to a path inside the module, and the image path you pass is the inside one. Options after `--` go to `qrscan`, for example `--profile fast` or `--budget-ms 0`. It exits with 0 when it found a code, 1 when it found none and 2 when it could not read the image.

`qrscan-in-wasmer.sh` maps the folder of the image for you:

```sh
QRSCAN_WASMER_PACKAGE=./qrscan-wasmer-package \
  distribution/wasmer/qrscan-in-wasmer.sh fixtures/symbology/mixed-code128-qr.png --profile full
```

## Limits

- **One thread.** The module finds less within a time limit than the native command, which uses several threads. Pass `--budget-ms 0` when every code of the image matters.
- **Files only.** It reads an image from a mapped folder, not from standard input.
- **A crash ends the module.** The native command survives a crash inside one reader and still prints a report. The module stops without one. None of the images it is tested on does this.
- **Colour.** Wasmer presents its streams as a terminal, so messages on stderr can hold colour codes. Add `--env NO_COLOR=1` for plain text. The JSON report has none.
- **Memory.** A `wasm32` module addresses at most 4 GiB. The scanner's own size limits apply too.

## Build and check it

The module is built from tag v0.14.0 (commit `2cf442052d9c0da247a7e80f6f87db4a28c0314a`), never from a branch, so the version and the license the package states are those of its source. From the root of a checkout of the engine repository, with Rust 1.99.1, its `wasm32-wasip1` target and Python 3:

```sh
git clone --depth 1 --branch v0.14.0 https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust /tmp/engine-0.14.0
(cd /tmp/engine-0.14.0 && cargo build --locked --release --target wasm32-wasip1 -p qrcode-barcode-scanner-cli --bin qrscan)
python3 distribution/wasmer/package.py assemble --engine /tmp/engine-0.14.0 \
  --module /tmp/engine-0.14.0/target/wasm32-wasip1/release/qrscan.wasm --out /tmp/qrscan-wasmer-package
python3 distribution/wasmer/package.py verify /tmp/qrscan-wasmer-package
python3 distribution/wasmer/package.py --self-test
python3 distribution/wasmer/consume.py --self-test
```

`assemble` refuses a checkout whose commit is not the one of v0.14.0, a license or notice text that is not the one of the 0.14.0 release archives, and an output folder that is not empty. It lists the third-party crates with the same code as the release archives of the command line (`scripts/cli-release.py`), from `Cargo.lock`, for the `wasm32-wasip1` target. `verify` checks the exact list of files, `SHA256SUMS`, `SOURCE.json`, the manifest fields, the `notices` mapping, that the files taken from this folder are the ones of the checkout and that each license and notice text is the one of the 0.14.0 source, by its sha256. The workflow sets `RUSTFLAGS` to remap the build directory and the Cargo home to fixed paths, so the module does not depend on where it was built.

The module is a new build of the 0.14.0 source for a new target. It is not one of the files published for 0.14.0, which keep their bytes, and building it changes neither the tag nor the release.

## How it is tested

The workflow [`wasmer.yml`](../../.github/workflows/wasmer.yml) builds the module twice, in two directories, and requires the same bytes. On a new machine it then runs the package under Wasmer 7.6.0 on every image of the shared test set, and requires the exit code and the codes that the native `qrscan` 0.14.0 gives. It scans the sample with the three profiles, checks that the package Wasmer builds holds every licence notice, and removes everything. Nothing is published from CI.

[PAGE.md](PAGE.md) is the text of the registry page, and [LISTING.md](LISTING.md) has the steps to publish.

## Licence

The module and the package are `MIT AND Apache-2.0`, like the 0.14.0 source: MIT for the project's own source, Apache-2.0 for the GS1 Barcode Syntax Dictionary, the code made from it, and the reader code derived from rxing. `notices/` in the package holds the texts and notices of every part, and [LICENSE-NOTES.md](LICENSE-NOTES.md) names each one. The files of this folder are [MIT](LICENSE).

Maintained by **Thibaut Mélen & Nicolas Cella** for **QR Code AI**, a product of **SuperNovae Studio**.

<!-- qrscan-source-license:v1 -->

## Source license

Project-authored scanner code and documentation in this checkout are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute this source in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version. A pinned engine, adapter or bundle may therefore have different terms from this working source. Read its packaged license and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) before reuse. The source change does not replace an archive or publish a new version.

<!-- /qrscan-source-license:v1 -->
