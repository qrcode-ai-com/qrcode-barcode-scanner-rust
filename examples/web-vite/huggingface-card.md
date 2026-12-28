---
title: QR Code & Barcode Scanner
emoji: 🔍
colorFrom: blue
colorTo: indigo
sdk: static
app_file: index.html
pinned: true
thumbnail: https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/social-card.jpg
short_description: Scan QR codes and barcodes from an image, in your browser
license: other
license_name: mit-and-apache-2.0-and-isc
license_link: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/LICENSING.md
tags:
  - qr-code
  - barcode
  - barcode-scanner
  - barcode-reader
  - qr-code-scanner
  - qr-code-reader
  - data-matrix
  - webassembly
---

# Scan a QR code or barcode from an image

The page scans its first picture at once. Press another picture, choose your own, paste one or drop it on the page. The QR codes and barcodes are outlined on the image, each with a card for its format and its exact text. The image stays on your device: a WebAssembly module reads it in your browser. The button at the top of the page changes its language: there are 39, from Afrikaans to Vietnamese, each with pictures of its own country.

The parcel picture holds a QR code, `https://qrc-ai.com/76xMa`, and a Code 128 barcode, `STOCK-4827`.

![A yellow parcel whose QR code and Code 128 barcode are outlined, with a card for each value read](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/preview.png)

## Scan with a camera, or make a code to test

To use a camera, open the [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or the [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) of [QR Code AI](https://qrcode-ai.com/en-US). On a phone, take the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app).

To test with a value you know, make a [QR code for a link](https://qrcode-ai.com/en-US/qr-code-generator/link) or a [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128). The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) also makes codes for Wi-Fi, contacts and files, and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) makes EAN and UPC.

## When a picture gives no code

Press **No code**, the last picture of the row, to see that answer. With a picture of your own, run the thorough search, then take the photo closer and straight, without glare, with the plain margin around the code. The guide shows [why a QR code or a barcode does not scan](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/fix-a-code/code-not-scanning).

## Use it in your code

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

The [QR code scanner JavaScript guide](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/javascript) and the [barcode scanner JavaScript guide](https://qrcode-ai.com/en-US/barcode-scanner/sdk/javascript) show images, cameras and workers, and the [browser tutorial](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/tutorials/browser) builds a scanner page step by step. The [source of this page](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/examples/web-vite) is a small Vite project you can copy.

It reads QR Code, Micro QR, rMQR, Data Matrix, Aztec, PDF417, MaxiCode, EAN-13, EAN-8, UPC-A, UPC-E, Code 128, Code 39, Code 93, Codabar, ITF, Telepen, GS1 DataBar, GS1 DataBar Limited and GS1 DataBar Expanded.

The engine is version 0.16.0, licensed MIT AND Apache-2.0 AND ISC. Its licence texts and the GS1 notice are in this Space.
