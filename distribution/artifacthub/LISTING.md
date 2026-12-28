[![QR Code & Barcode Scanner CLI in a container: the Docker logo, the commands that pull and run the image, and a QR code and a barcode being read](https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-container-light.gif?v=983c3afa8c45)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust)

# QR Code & Barcode Scanner · container image

This image runs `qrscan` 0.16.0, an offline QR code and barcode scanner. Give it a photo, a scan or
a screenshot: it prints the text of the QR codes, barcodes, Data Matrix, Aztec and PDF417 codes in it,
one line for each code or a JSON report. It has no server, needs no account and makes no network call, so your pictures stay on your machine.

## Scan your first picture

```sh
curl -fsSL -o market.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg
image=ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0
docker run --rm --network none --read-only --cap-drop ALL \
  --mount type=bind,src="$PWD",dst=/input,readonly "$image" /input/market.jpg --plain
```

The picture shows a market table with five codes on its labels. `--plain` prints one line for each
code, its format, a tab and its text:

```text
qr_code	https://qrcode-ai.com
data_matrix	CRATE-07
aztec	PAID 14.50
ean13	2400612002405
code128	48120612
```

[![A market table seen from above and the five codes the scanner read in it: a QR code on a pesto tag, a Data Matrix on a basil card, an Aztec code and a Code 128 on a receipt, and an EAN-13 on a lime sticker](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-light.jpg?v=49a6a7bb0f1f)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#examples)

<!-- qrcode-ai-readme-actions:v2 -->

This image runs `qrscan`. The film shows that command on Linux, installed with Snap instead of Docker, reading a photo with five codes. It lasts 32 seconds: [watch it on YouTube](https://www.youtube.com/watch?v=xjEwnzV0dQE), with captions in 40 languages.

[![Film: qrscan reads the QR code, the two barcodes, the Data Matrix and the Aztec code of a market table with one command](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/qrscan.jpg?v=e34ad55f0ae9)](https://www.youtube.com/watch?v=xjEwnzV0dQE)

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20scan%20an%20image%20with%20this%20container%20without%20giving%20it%20network%20access%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20container%20image%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20image%20runs%20qrscan%200.16.0%2C%20an%20offline%20QR%20code%20and%20barcode%20scanner.%20Give%20it%20a%20photo%2C%20a%20scan%20or%20a%20screenshot%3A%20it%20prints%20the%20text%20of%20the%20QR%20codes%2C%20barcodes%2C%20Data%20Matrix%2C%20Aztec%20and%20PDF417%20codes%20in%20it%2C%20one%20line%20for%20each%20code%20or%20a%20JSON%20report.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fartifacthub%2FLISTING.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20scan%20an%20image%20with%20this%20container%20without%20giving%20it%20network%20access%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20container%20image%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20image%20runs%20qrscan%200.16.0%2C%20an%20offline%20QR%20code%20and%20barcode%20scanner.%20Give%20it%20a%20photo%2C%20a%20scan%20or%20a%20screenshot%3A%20it%20prints%20the%20text%20of%20the%20QR%20codes%2C%20barcodes%2C%20Data%20Matrix%2C%20Aztec%20and%20PDF417%20codes%20in%20it%2C%20one%20line%20for%20each%20code%20or%20a%20JSON%20report.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fartifacthub%2FLISTING.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20scan%20an%20image%20with%20this%20container%20without%20giving%20it%20network%20access%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20container%20image%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20image%20runs%20qrscan%200.16.0%2C%20an%20offline%20QR%20code%20and%20barcode%20scanner.%20Give%20it%20a%20photo%2C%20a%20scan%20or%20a%20screenshot%3A%20it%20prints%20the%20text%20of%20the%20QR%20codes%2C%20barcodes%2C%20Data%20Matrix%2C%20Aztec%20and%20PDF417%20codes%20in%20it%2C%20one%20line%20for%20each%20code%20or%20a%20JSON%20report.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fartifacthub%2FLISTING.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20scan%20an%20image%20with%20this%20container%20without%20giving%20it%20network%20access%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20container%20image%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20image%20runs%20qrscan%200.16.0%2C%20an%20offline%20QR%20code%20and%20barcode%20scanner.%20Give%20it%20a%20photo%2C%20a%20scan%20or%20a%20screenshot%3A%20it%20prints%20the%20text%20of%20the%20QR%20codes%2C%20barcodes%2C%20Data%20Matrix%2C%20Aztec%20and%20PDF417%20codes%20in%20it%2C%20one%20line%20for%20each%20code%20or%20a%20JSON%20report.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fartifacthub%2FLISTING.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

**Copy the plain-text prompt**

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I scan an image with this container without giving it network access? This is about QR Code & Barcode Scanner · container image, open source and published by QR Code AI. Provided README context (verify against the sources): This image runs qrscan 0.16.0, an offline QR code and barcode scanner. Give it a photo, a scan or a screenshot: it prints the text of the QR codes, barcodes, Data Matrix, Aztec and PDF417 codes in it, one line for each code or a JSON report. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/artifacthub/LISTING.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/docker https://qrcode-ai.com/en-US/barcode-scanner/docker https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

<!-- /qrcode-ai-readme-actions:v2 -->

## What you can do with it

- Read the labels, tickets, receipts and product barcodes of a folder of pictures in one loop.
- Check in a pipeline that the QR code of a poster or a package still reads before you print it:
  `--score-only` gives a number out of 100.
- Look for one kind of code only: `--formats ean13,upc_a`.
- Copy the program into your own Debian or Ubuntu image with one `COPY --from` line.

The [Docker page](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/docker/README.md)
has the command for each of these, and the [changelog](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/CHANGELOG.md)
says what every version changed.

## What it returns

Without `--plain`, the image prints a JSON report. It lists each code with its format, its text, its
raw bytes and its position. A QR code also gets a score of how well it scans. Use `--pretty` for a
summary to read in the terminal.

| Exit | Meaning |
| --- | --- |
| 0 | At least one code was read |
| 1 | The picture was read and holds no code: the list is empty |
| 2 | The file or an option is wrong: the message is on the error output |

To see exit 1, scan [this cup of coffee](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/readme/objects/coffee-without-code.jpg),
which holds no code.

## How it works

![Run the scanner in a container from GitHub Container Registry, on Linux AMD64 or ARM64, in three steps: choose the version and architecture, mount the image file, read the result on the host.](https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/journey-containers-light.gif?v=b435767bb0c1)

The picture shows the three steps of the container route: choose the version and the
architecture, mount the image file read-only, and read the report on the host.

## Questions

**Why does it say `manifest unknown`?** There is no `latest` tag. Name a version, as in `:0.16.0`.

**Why does it say `No such file or directory`?** The path is the one inside the container. It starts
with `/input/`, the folder the command mounts.

**Why does it say `Permission denied`?** The image runs as user 65532. Make the picture readable
with `chmod a+r`, or add `--user "$(id -u):$(id -g)"`.

**Which systems can run it?** Linux on AMD64 and ARM64, and Docker Desktop on macOS and Windows.

**Does it follow the links it reads?** No. The text of a code is data, and the image runs with the
network off.

**What is inside?** The unchanged public Linux program of release v0.16.0 and the C library it
links. There is no shell and no package manager, so `--entrypoint sh` starts nothing. To get the same
bytes on every pull, use the digest in the
[container guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/docker/v0.16.0/README.md).

## What it reads

[![The code families the engine reads: QR codes, matrix and stacked codes such as Data Matrix, retail barcodes such as EAN-13, and other linear barcodes such as Code 128](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-light.gif?v=e1461b6e7066)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats)

It reads QR Code, Micro QR, rMQR, Data Matrix, Aztec, PDF417, MaxiCode, EAN-13, EAN-8, UPC-A,
UPC-E, Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar
Expanded and Telepen. Codes of different formats in one image come back in one report.

## Try it in a browser first

You can try the same engine in a browser on the [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner)
and [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) pages. The
[QR code Docker guide](https://qrcode-ai.com/en-US/qr-code-scanner/docker) and the
[barcode Docker guide](https://qrcode-ai.com/en-US/barcode-scanner/docker) explain the container
step by step. To make a code to test with, use the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator)
or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator).

People who check labels by hand need no container: the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app)
and the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) read them with a phone, offline.

## The same engine in other languages

[![One engine in the language you write: Rust on crates.io, Node.js and the browser on npm, Python on PyPI, Go, PHP, and the qrscan command line](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/runtimes-light.png?v=6dbd5a8cf5ba)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#get-started)

The scanner also ships as packages for Rust, Node.js, the browser and Python, as Go and PHP packages
that start `qrscan`, and as a separate [HTTP service image](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner-http).
The [scanner repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust) lists every route.

## Get help

Open an [issue](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) with the picture that does not read and the command you ran. For a
security problem, follow the [security policy](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/SECURITY.md).

## License

The 0.16.0 program in this image is licensed `MIT AND Apache-2.0 AND ISC`: MIT for the project's own
source, Apache-2.0 for the GS1 Barcode Syntax Dictionary material of its engine and the reader code
derived from rxing, ISC for the parts of the QR code search that come from quirc. The linked crates keep their own licenses. Those license texts, the
GS1 notice, the third-party notices and the source of the program ship inside the image. The recipe and the build record are in
[the engine repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/distribution/docker/v0.16.0).
The tag `0.15.0` holds the program of that version under the same licenses. The tags `0.14.2`, `0.14.1`, `0.14.0` and `0.13.0` hold the programs of those versions, licensed
`MIT AND Apache-2.0`. The
tags `0.12.3`, `0.12.2`, `0.12.1` and `0.12.0` hold the programs of those versions, licensed MIT. The earlier tags `0.11.0`, `0.11.0-r1` and `0.11.0-r2` hold the 0.11.0 program,
which stays licensed AGPL-3.0-or-later.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of
**SuperNovae Studio**.
