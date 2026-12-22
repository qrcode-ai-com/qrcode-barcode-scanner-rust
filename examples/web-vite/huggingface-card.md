---
title: QR Code & Barcode Scanner
emoji: 🔍
colorFrom: blue
colorTo: indigo
sdk: static
app_file: index.html
pinned: true
thumbnail: https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/preview.png
short_description: Read QR codes and barcodes from an image
license: other
license_name: mit-and-apache-2.0
license_link: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.14.1/LICENSING.md
tags:
  - qr-code
  - barcode
  - barcode-scanner
  - qr-code-scanner
  - webassembly
---

# Scan a QR code or barcode from an image

Press **Scan the sample**, or choose your own picture. The page lists every QR code and barcode it finds, with its exact text, and outlines each one on the image. The image stays on your device: a WebAssembly module reads it in your browser.

The sample holds a QR code, `https://qrc-ai.com/76xMa`, and a Code 128 barcode, `STOCK-4827`.

![A QR code and a Code 128 barcode in one image, each outlined, with the two values read](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/preview.png)

## Scan with a camera, or make a code to test

To use a camera, open the [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or the [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) of QR Code AI. On a phone, take the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app).

To test with a value you know, make a [QR code for a link](https://qrcode-ai.com/en-US/qr-code-generator/link) or a [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128). The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) also makes codes for Wi-Fi, contacts and files, and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) makes EAN and UPC.

## Use it in your code

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

The [QR code scanner JavaScript guide](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/javascript) and the [barcode scanner JavaScript guide](https://qrcode-ai.com/en-US/barcode-scanner/sdk/javascript) show images, cameras and workers. The [source of this page](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/demos-v0.14.1/examples/web-vite) is a small Vite project.

It reads QR Code, Micro QR, rMQR, Data Matrix, Aztec, PDF417, MaxiCode, EAN-13, EAN-8, UPC-A, UPC-E, Code 128, Code 39, Code 93, Codabar, ITF, Telepen, GS1 DataBar, GS1 DataBar Limited and GS1 DataBar Expanded.

The engine is version 0.14.1, licensed MIT AND Apache-2.0. Its licence texts and the GS1 notice are in this Space.
