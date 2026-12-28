<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-container-dark.gif?v=990dcedb74b6">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-container-light.gif?v=983c3afa8c45" alt="QR Code &amp; Barcode Scanner CLI in a container: the Docker logo, the commands that pull and run the image, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# Read QR codes and barcodes with Docker

This image reads the QR codes, barcodes, Data Matrix, Aztec and PDF417 codes of a picture and prints them as JSON. It holds the `qrscan` command line and nothing else: no server, no shell, no account. It runs with the network off, so your pictures stay on your machine.

It works on Linux AMD64 and ARM64, and in Docker Desktop on macOS and Windows. The [public package page](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) lists every version.

## Scan your first picture

```sh
curl -fsSL -o market.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg
image=ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0
docker run --rm --network none --read-only --cap-drop ALL \
  --mount type=bind,src="$PWD",dst=/input,readonly "$image" /input/market.jpg --plain
```

The picture shows a market table with five codes on its labels. All five come back:

```text
qr_code	https://qrcode-ai.com
data_matrix	CRATE-07
aztec	PAID 14.50
ean13	2400612002405
code128	48120612
```

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-dark.jpg?v=c7f0a8f02ed0">
    <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-light.jpg?v=49a6a7bb0f1f" alt="A market table seen from above and the five codes the scanner read in it: a QR code on a pesto tag, a Data Matrix on a basil card, an Aztec code and a Code 128 on a receipt, and an EAN-13 on a lime sticker" width="100%">
  </picture>
</p>

`--plain` prints one line for each code: its format, a tab and its text. Without it you get the whole JSON report: the format, the text, the raw bytes and the position of each code, and for a QR code a score of how well it scans. With `--pretty` instead, you get a summary to read in the terminal.

<!-- qrcode-ai-readme-actions:v2 -->

This image runs `qrscan`. The film shows that command on Linux, installed with Snap instead of Docker, reading a photo with five codes. It lasts 32 seconds: [watch it on YouTube](https://www.youtube.com/watch?v=xjEwnzV0dQE), with captions in 40 languages.

[![Film: qrscan reads the QR code, the two barcodes, the Data Matrix and the Aztec code of a market table with one command](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/qrscan.jpg?v=e34ad55f0ae9)](https://www.youtube.com/watch?v=xjEwnzV0dQE)

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20scan%20an%20image%20with%20the%20qrscan%20container%20and%20keep%20the%20file%20on%20my%20machine%3F%20This%20is%20about%20Read%20QR%20codes%20and%20barcodes%20with%20Docker%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20image%20reads%20the%20QR%20codes%2C%20barcodes%2C%20Data%20Matrix%2C%20Aztec%20and%20PDF417%20codes%20of%20a%20picture%20and%20prints%20them%20as%20JSON.%20It%20holds%20the%20qrscan%20command%20line%20and%20nothing%20else%3A%20no%20server%2C%20no%20shell%2C%20no%20account.%20It%20runs%20with%20the%20network%20off%2C%20so%20your%20pictures%20stay%20on%20your%20machine.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fdocker%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20scan%20an%20image%20with%20the%20qrscan%20container%20and%20keep%20the%20file%20on%20my%20machine%3F%20This%20is%20about%20Read%20QR%20codes%20and%20barcodes%20with%20Docker%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20image%20reads%20the%20QR%20codes%2C%20barcodes%2C%20Data%20Matrix%2C%20Aztec%20and%20PDF417%20codes%20of%20a%20picture%20and%20prints%20them%20as%20JSON.%20It%20holds%20the%20qrscan%20command%20line%20and%20nothing%20else%3A%20no%20server%2C%20no%20shell%2C%20no%20account.%20It%20runs%20with%20the%20network%20off%2C%20so%20your%20pictures%20stay%20on%20your%20machine.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fdocker%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20scan%20an%20image%20with%20the%20qrscan%20container%20and%20keep%20the%20file%20on%20my%20machine%3F%20This%20is%20about%20Read%20QR%20codes%20and%20barcodes%20with%20Docker%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20image%20reads%20the%20QR%20codes%2C%20barcodes%2C%20Data%20Matrix%2C%20Aztec%20and%20PDF417%20codes%20of%20a%20picture%20and%20prints%20them%20as%20JSON.%20It%20holds%20the%20qrscan%20command%20line%20and%20nothing%20else%3A%20no%20server%2C%20no%20shell%2C%20no%20account.%20It%20runs%20with%20the%20network%20off%2C%20so%20your%20pictures%20stay%20on%20your%20machine.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fdocker%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20scan%20an%20image%20with%20the%20qrscan%20container%20and%20keep%20the%20file%20on%20my%20machine%3F%20This%20is%20about%20Read%20QR%20codes%20and%20barcodes%20with%20Docker%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20image%20reads%20the%20QR%20codes%2C%20barcodes%2C%20Data%20Matrix%2C%20Aztec%20and%20PDF417%20codes%20of%20a%20picture%20and%20prints%20them%20as%20JSON.%20It%20holds%20the%20qrscan%20command%20line%20and%20nothing%20else%3A%20no%20server%2C%20no%20shell%2C%20no%20account.%20It%20runs%20with%20the%20network%20off%2C%20so%20your%20pictures%20stay%20on%20your%20machine.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fdocker%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I scan an image with the qrscan container and keep the file on my machine? This is about Read QR codes and barcodes with Docker, part of the open-source QR Code & Barcode Scanner by QR Code AI. Provided README context (verify against the sources): This image reads the QR codes, barcodes, Data Matrix, Aztec and PDF417 codes of a picture and prints them as JSON. It holds the qrscan command line and nothing else: no server, no shell, no account. It runs with the network off, so your pictures stay on your machine. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/docker/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/docker https://qrcode-ai.com/en-US/barcode-scanner/docker https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Read your own pictures

Keep your folder mounted read-only and change the file name. The path is the one inside the container, so it starts with `/input/`.

- **Look for one kind of code**: `--formats ean13,upc_a`. Fewer formats, faster scan.
- **Go faster on many pictures**: `--profile fast`, or `--profile frame` to read without a score.
- **Save the report**: end the command with `> report.json`. The container never writes in your folder.
- **Read every picture of a folder**: call the image once for each file.

```sh
for file in *.jpg; do
  docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
    "$image" "/input/$file" --profile fast > "${file%.jpg}.json"
done
```

PNG, JPEG, WebP and GIF files are accepted. For a service that answers over HTTP, use the [HTTP service](../http/README.md) image instead.

## Know when nothing was found

The exit status tells a script what happened, and the report is printed in the first two cases.

| Exit | Meaning |
| --- | --- |
| 0 | At least one code was read |
| 1 | The picture was read and holds no code: `detections` is an empty list |
| 2 | The file or an option is wrong: the message is on the error output |

[This cup of coffee](../../docs/assets/readme/objects/coffee-without-code.jpg) holds no code. Scan it to see exit 1.

## Put the scanner in your own image

The program needs only a C library, glibc 2.28 or later, which Debian 12 and Ubuntu 24.04 have. Copy it from the public image:

```dockerfile
FROM debian:12-slim
COPY --from=ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /usr/local/bin/qrscan /usr/local/bin/qrscan
```

On Alpine, which has another C library, use the `musl` archive of the [release](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/v0.16.0).

## Fix a common error

- **`manifest unknown`**: there is no `latest` tag. Name a version, as in `:0.16.0`.
- **`cannot read /input/photo.jpg: No such file or directory`**: the folder you mounted does not hold that file, or the path is the one of your machine. Inside the container it starts with `/input/`.
- **`Permission denied`**: the image runs as user 65532, not as you. Make the picture readable with `chmod a+r photo.jpg`, or add `--user "$(id -u):$(id -g)"`.
- **`exec: "sh": executable file not found`**: the image has no shell, on purpose. Loops and pipes run on your machine.
- **A code is in the picture but not in the report**: scan the original file rather than a screenshot, and keep the empty margin around the code.

## Check what you run

To get the same bytes on every pull, use the digest of the [0.16.0 guide](v0.16.0/README.md#run-the-public-image). That page also says how the image is built, tested on both architectures and scanned for known vulnerabilities. The licenses, the notices and the source archive are inside the image, in `/usr/share/doc/qrscan/`.

## Learn more

Try a picture first in the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner). The [QR code scanner Docker guide](https://qrcode-ai.com/en-US/qr-code-scanner/docker) and the [barcode scanner Docker guide](https://qrcode-ai.com/en-US/barcode-scanner/docker) go through the container step by step.

To make a code to test with, use the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator), and keep the text you encoded to compare it with the report.

Colleagues who check labels by hand can do it without a container. The [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) and the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) are free and work offline on iPhone and Android.

A question or a picture that does not read: [open an issue](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues). What each version changed is in the [changelog](../../CHANGELOG.md).

## The first recipe, for 0.10.0

The `Dockerfile`, `verify.py` and `publish.py` of this folder made the 0.10.0 image and are kept as its record. Each later version has a folder of its own, from [v0.11](v0.11/README.md) to [v0.14.2](v0.14.2/README.md).

```sh
docker build -f distribution/docker/Dockerfile -t qrscan:0.10.0 .
python3 distribution/docker/verify.py qrscan:0.10.0 fixtures/clean/gen_v5_q.png
```

The corresponding source of that image is in [SOURCE.md](SOURCE.md).

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**. The license of each component is stated in its own license files.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
