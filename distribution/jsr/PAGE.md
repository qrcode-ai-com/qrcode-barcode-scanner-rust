# QR Code & Barcode Scanner for JavaScript and Deno

Read QR codes and barcodes from an image in JavaScript or TypeScript. One scan returns every code of the image, of any supported format, with its text, its exact bytes and its position. The engine is a WebAssembly module written in Rust. It runs in your process: no account, no API key, and the image is never uploaded.

## Scan an image with Deno

Download a label that holds a QR code and a Code 128 barcode:

```sh
curl -fL -o label.png https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/v0.14.1/fixtures/symbology/mixed-code128-qr.png
```

Save this as `scan.js`:

```js
import { loadScanner } from 'jsr:@qrcode-ai-com/qrcode-barcode-scanner@0.14.1/auto';

const scanner = await loadScanner();
const report = scanner.scan(await Deno.readFile(Deno.args[0]));
if (report.detections.length === 0) console.log('no code found');
for (const code of report.detections) console.log(code.symbology, code.content.text);
```

Run it:

```sh
deno run --allow-read --allow-net=jsr.io scan.js label.png
```

It prints both codes:

```text
qr_code https://qrc-ai.com/76xMa
code128 STOCK-4827
```

`--allow-net=jsr.io` lets the package load its own WebAssembly file from JSR. It makes no other request.

## No code, or not an image

An image without a code is not an error: `report.detections` is an empty array, and the script above prints `no code found`.

A file that is not a PNG, JPEG, WebP or GIF image makes `scan` throw an `Error` with a code in its message:

```text
unsupported or corrupt image: The image format could not be determined [QRS-001]
```

## Read fewer formats, or faster

`scan` takes named options. This call looks only for QR codes and EAN-13 barcodes and stops after two seconds:

```js
const report = scanner.scan(bytes, { formats: ['qr_code', 'ean13'], budgetMs: 2000 });
```

`isFinal(report)`, exported by the same module, is `false` when the time limit cut the scan, so a code may be missing. The `fast` and `frame` profiles do less work than the default `full` profile, which also scores how well a QR code scans.

## Formats

- QR: QR Code, Micro QR, rectangular Micro QR (rMQR)
- Matrix and stacked: Data Matrix, Aztec, PDF417, MaxiCode
- Retail: EAN-13, EAN-8, UPC-A, UPC-E
- Other linear: Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen

## Modules

| Import | What it does |
|---|---|
| `/auto` | loads the WebAssembly file once and returns the scanner |
| `/scan` | the named options, for a module you load yourself |
| `/camera`, `/camera-overlay` | a live camera scanner for a web page |
| `/destination` | checks the web address in a scanned code; it requests nothing by itself |
| the root | the WebAssembly functions `scan_image` and `scan_frame` |

The same engine is on npm as [`@qrcode-ai-com/qrcode-barcode-scanner-wasm`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm). The WebAssembly file is the same, byte for byte, in both packages.

## Guides

The [QR code scanner JavaScript guide](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/javascript) and the [barcode scanner JavaScript guide](https://qrcode-ai.com/en-US/barcode-scanner/sdk/javascript) explain every option and every field of the report. Questions and bugs go to [GitHub](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues).

## License

`MIT AND Apache-2.0`: MIT for the project's own code, Apache-2.0 for the GS1 tables and the reader code it retains. The package holds the license texts, the GS1 `NOTICE` and the third-party notices.
