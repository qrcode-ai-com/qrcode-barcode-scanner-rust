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
