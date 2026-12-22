# QR code and barcode scanner

Read every QR code and barcode in an image, on your own machine. The container needs no network, runs as an ordinary user and holds no shell.

```sh
curl --fail --location --output label.png https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/v0.14.1/fixtures/symbology/mixed-code128-qr.png
docker run --rm --network none --read-only --cap-drop ALL \
  --mount type=bind,src="$PWD",dst=/input,readonly \
  quay.io/qrcode-ai-com/qrcode-barcode-scanner:0.14.1 /input/label.png
```

The sample holds a QR code and a Code 128 barcode. The command prints a JSON report, and its `detections` list has both:

| `symbology` | `content.text` |
|---|---|
| `qr_code` | `https://qrc-ai.com/76xMa` |
| `code128` | `STOCK-4827` |

It reads QR Code, Micro QR, rMQR, Data Matrix, Aztec, PDF417, MaxiCode, EAN-13, EAN-8, UPC-A, UPC-E, Code 128, Code 39, Code 93, Codabar, ITF, Telepen and the GS1 DataBar family, from PNG, JPEG, WebP and GIF files. The [QR code scanner Docker guide](https://qrcode-ai.com/en-US/qr-code-scanner/docker) and the [barcode scanner Docker guide](https://qrcode-ai.com/en-US/barcode-scanner/docker) explain each step.

The image runs on Linux AMD64 and ARM64. It is the same image as `ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.14.1`, with the same digest:

`sha256:a16119a7bbe956c4259a34dbe11ef37f39081db69d855b90a6bdfbf50588baa3`

## Scan or make a code without Docker

Open an image in the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner), or scan by hand with the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app).

To test with a value you know, make a [QR code for a link](https://qrcode-ai.com/en-US/qr-code-generator/link) or a [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128), then compare the report with the value you encoded. The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) also makes codes for Wi-Fi, contacts and files, and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) makes EAN and UPC.

## Source and licence

Open source from [QR Code AI](https://qrcode-ai.com/en-US): [source code](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust) and [issues](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) on GitHub. Licence: `MIT AND Apache-2.0`; the texts are in the image, in `/usr/share/doc/qrscan/`.
