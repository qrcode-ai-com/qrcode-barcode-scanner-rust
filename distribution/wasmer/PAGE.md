# QR code and barcode scanner

Read every QR code and barcode in an image with one command, on any computer that runs Wasmer. The image stays on your computer: the module opens no network connection.

```sh
curl --fail --location --output label.png https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/v0.14.1/fixtures/symbology/mixed-code128-qr.png
wasmer run --volume "$PWD:/data" qrcode-ai-com/qrcode-barcode-scanner -- /data/label.png
```

The sample holds a QR code and a Code 128 barcode. The command prints a JSON report, and its `detections` list has both:

| `symbology` | `content.text` |
|---|---|
| `qr_code` | `https://qrc-ai.com/76xMa` |
| `code128` | `STOCK-4827` |

![A QR code and a Code 128 barcode read from the same image, each outlined where the scanner measured it](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-light.png)

Each code comes with its format, text, raw bytes and position. A QR code also gets a quality score.

## Use your own image

The module sees only the folder you map. `--volume "$PWD:/data"` maps the current folder to `/data`, so `photo.jpg` in this folder is `/data/photo.jpg` for the scanner. It reads PNG, JPEG, WebP and GIF files.

Options go after `--`:

| Option | What it does |
|---|---|
| `--budget-ms 0` | removes the time limit: use it when every code of the image matters |
| `--profile fast` | a shorter search, for clear photos |
| `--formats ean13,upc_a` | looks only for these formats |

The command exits with 0 when it found a code, 1 when it found none and 2 when it could not read the image. The [QR code scanner command line guide](https://qrcode-ai.com/en-US/qr-code-scanner/cli) and the [barcode scanner command line guide](https://qrcode-ai.com/en-US/barcode-scanner/cli) explain the other options and the report.

## What it reads

QR Code, Micro QR, rMQR, Data Matrix, Aztec, PDF417, MaxiCode, EAN-13, EAN-8, UPC-A, UPC-E, Code 128, Code 39, Code 93, Codabar, ITF, Telepen, GS1 DataBar, GS1 DataBar Expanded and GS1 DataBar Limited.

## Limits

- The module uses one thread, so it finds less within a time limit than the native command. `--budget-ms 0` gives it the time it needs.
- It reads files from mapped folders only, not from standard input.

## Scan or make a code without a terminal

Open an image in the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner), or scan by hand with the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app).

To test with a value you know, make a [QR code for a link](https://qrcode-ai.com/en-US/qr-code-generator/link) or a [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128), then compare the report with the value you encoded. The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) also makes codes for Wi-Fi, contacts and files, and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) makes EAN and UPC.

## Source and licence

Open source from [QR Code AI](https://qrcode-ai.com/): [source code](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust) and [issues](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) on GitHub. Licence: `MIT AND Apache-2.0`. The licence texts and notices are in the package, in `/notices`.
