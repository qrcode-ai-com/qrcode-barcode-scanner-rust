# QR Code & Barcode Scanner · archived image 0.10.0

**This repository is an archive.** It keeps the 0.10.0 image and receives no new version. The current image is on GitHub Container Registry, for Linux AMD64 and ARM64:

```sh
docker pull ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.14.1
```

Its [package page](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) lists newer versions. There is no `latest` tag there either, so name the version you want.

`qrscan` reads the QR codes and barcodes in an image file and prints a JSON report. It works offline.

## Scan an image

This downloads a photograph of a market table and reads it. The folder is mounted read-only and the network is off:

```sh
curl -fsSL -o market.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg
docker run --rm --network none --read-only --cap-drop ALL \
  --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.14.1 /input/market.jpg \
  | jq -r '.detections[] | "\(.symbology) \(.content.text)"'
```

It prints the five codes of the picture:

```text
qr_code https://qrcode-ai.com
data_matrix CRATE-07
aztec PAID 14.50
ean13 2400612002405
code128 48120612
```

![A market table photographed from above and the five codes the scanner read in it](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-light.jpg)

The [container README](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/distribution/docker) lists every published version with its digest.

## Codes it reads

QR codes and Micro QR codes, matrix and stacked codes such as Data Matrix, Aztec and PDF417, retail barcodes such as EAN-13 and UPC-A, and other linear barcodes such as Code 128 and Code 39. The [full list of formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats) is in the README of the source.

![The codes the scanner reads, in four families: QR codes on a museum placard, matrix and stacked codes such as Aztec on a boarding pass, retail barcodes such as EAN-13 on a can, and other linear barcodes such as Code 39 on a tool case](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-light.gif)

## Guides and tools

| | QR codes | Barcodes |
| --- | --- | --- |
| **Docker guide** | [QR code scanner in Docker](https://qrcode-ai.com/en-US/qr-code-scanner/docker) | [Barcode scanner in Docker](https://qrcode-ai.com/en-US/barcode-scanner/docker) |
| **Scan in a browser** | [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) | [Barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) |
| **Scan on a phone** | [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) | [Barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) |
| **Create a code** | [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) | [Barcode generator](https://qrcode-ai.com/en-US/barcode-generator) |
| **Make a test image** | [QR code for a link](https://qrcode-ai.com/en-US/qr-code-generator/link) | [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128) |

<!-- qrcode-ai-readme-actions:v2 -->

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20scan%20an%20image%20with%20the%20current%20container%20and%20keep%20the%20file%20on%20my%20machine%3F%20This%20is%20about%20the%20archived%20Docker%20image%20of%20QR%20Code%20%26%20Barcode%20Scanner%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Docker%20Hub%20keeps%20the%200.10.0%20image%20as%20an%20archive.%20The%20current%20image%20is%20ghcr.io%2Fqrcode-ai-com%2Fqrcode-barcode-scanner%3A0.14.1.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fhub.docker.com%2Fr%2Fthibautmelen%2Fqrcode-ai-scanner%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Ftree%2Fmain%2Fdistribution%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fdocker)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20scan%20an%20image%20with%20the%20current%20container%20and%20keep%20the%20file%20on%20my%20machine%3F%20This%20is%20about%20the%20archived%20Docker%20image%20of%20QR%20Code%20%26%20Barcode%20Scanner%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Docker%20Hub%20keeps%20the%200.10.0%20image%20as%20an%20archive.%20The%20current%20image%20is%20ghcr.io%2Fqrcode-ai-com%2Fqrcode-barcode-scanner%3A0.14.1.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fhub.docker.com%2Fr%2Fthibautmelen%2Fqrcode-ai-scanner%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Ftree%2Fmain%2Fdistribution%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fdocker)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20scan%20an%20image%20with%20the%20current%20container%20and%20keep%20the%20file%20on%20my%20machine%3F%20This%20is%20about%20the%20archived%20Docker%20image%20of%20QR%20Code%20%26%20Barcode%20Scanner%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Docker%20Hub%20keeps%20the%200.10.0%20image%20as%20an%20archive.%20The%20current%20image%20is%20ghcr.io%2Fqrcode-ai-com%2Fqrcode-barcode-scanner%3A0.14.1.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fhub.docker.com%2Fr%2Fthibautmelen%2Fqrcode-ai-scanner%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Ftree%2Fmain%2Fdistribution%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fdocker)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20scan%20an%20image%20with%20the%20current%20container%20and%20keep%20the%20file%20on%20my%20machine%3F%20This%20is%20about%20the%20archived%20Docker%20image%20of%20QR%20Code%20%26%20Barcode%20Scanner%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Docker%20Hub%20keeps%20the%200.10.0%20image%20as%20an%20archive.%20The%20current%20image%20is%20ghcr.io%2Fqrcode-ai-com%2Fqrcode-barcode-scanner%3A0.14.1.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fhub.docker.com%2Fr%2Fthibautmelen%2Fqrcode-ai-scanner%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Ftree%2Fmain%2Fdistribution%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fdocker)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

**Copy the plain-text prompt**

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I scan an image with the current container and keep the file on my machine? This is about the archived Docker image of QR Code & Barcode Scanner, open source and published by QR Code AI. Provided README context (verify against the sources): Docker Hub keeps the 0.10.0 image as an archive. The current image is ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.14.1. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://hub.docker.com/r/thibautmelen/qrcode-ai-scanner https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/distribution/docker https://qrcode-ai.com/en-US/qr-code-scanner/docker https://qrcode-ai.com/en-US/barcode-scanner/docker
```

<!-- /qrcode-ai-readme-actions:v2 -->

## If you still use the 0.10.0 image

It keeps working as it is, for Linux AMD64 and ARM64. There is no `latest` tag, so name the version:

```sh
docker pull thibautmelen/qrcode-ai-scanner:0.10.0
```

```text
thibautmelen/qrcode-ai-scanner@sha256:48b40b5f1abcf6eeb52b93bc0c8b9413babfe24801b8a8925b2bdaba507df23b
```

- It can miss a barcode that sits beside a QR code. The current image reads both.
- Its report carries scanner `0.10.0`, pipeline `3` and score contract `5`. The current image writes a newer report, so test your parser before you change the version.
- It is licensed under **AGPL-3.0-or-later** ([license](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.10.0/LICENSE), [source of 0.10.0](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/v0.10.0)). The current image is under `MIT AND Apache-2.0`.

[Scanner source](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust) · [Every way to install it](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/README.md) · [QR Code AI](https://qrcode-ai.com/en-US)
