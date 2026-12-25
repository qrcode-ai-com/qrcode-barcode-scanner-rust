# QR Code & Barcode Scanner for JavaScript and Deno

Read QR codes and barcodes from an image in JavaScript or TypeScript. One scan returns every code of the image, of any supported format, with its text, its exact bytes and its position. The engine is a WebAssembly module written in Rust. It runs in your process: no account, no API key, and the image is never uploaded.

![Five printed codes on a green market table: a barcode on a price card, a QR code on a pesto tag, a Data Matrix on a basil card, then a barcode and an Aztec code on a receipt](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg)

One scan of this picture returns its five codes:

| Code | Text |
|---|---|
| QR Code | `https://qrcode-ai.com` |
| Data Matrix | `CRATE-07` |
| Aztec | `PAID 14.50` |
| EAN-13 | `2400612002405` |
| Code 128 | `48120612` |

## Add the package

```sh
deno add jsr:@qrcode-ai-com/qrcode-barcode-scanner
```

It writes the name in `deno.json`, and the script below imports it by that name. For a web page built with npm, install [the same engine from npm](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm).

## Scan an image with Deno

Download this sample picture of a parcel, whose label holds a QR code and a Code 128 barcode:

```sh
curl -fL -o label.jpg https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg
```

Save this as `scan.js`:

```js
import { loadScanner } from '@qrcode-ai-com/qrcode-barcode-scanner/auto';

const scanner = await loadScanner();
const report = scanner.scan(await Deno.readFile(Deno.args[0]));
if (report.detections.length === 0) console.log('no code found');
for (const code of report.detections) console.log(code.symbology, code.content.text);
```

Run it:

```sh
deno run --allow-read --allow-net=jsr.io scan.js label.jpg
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

## Questions

**Can a script use it without `deno add`?** Yes, by its full name: `import { loadScanner } from 'jsr:@qrcode-ai-com/qrcode-barcode-scanner@0.14.2/auto'`.
Deno waits 24 hours before it takes a new release. On the day of a release, it answers `Could not find version … that matches`
for the newest number; `deno add` picks the release before it.

**Why does it miss a code in a photo?** The code is often too small, blurred or cut. Send the original file rather than a preview, and keep the white margin around the code.

**Can it scan with a camera?** Yes, in a web page: `/camera` opens the camera and scans one frame at a time. It needs HTTPS and the visitor's consent.

**Does it work in Node.js?** Use the [native npm package](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner), which is made and tested for it. This package is tested in Deno.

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

The WebAssembly file is the same, byte for byte, as in the npm package `@qrcode-ai-com/qrcode-barcode-scanner-wasm`.

## Guides

The [QR code scanner JavaScript guide](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/javascript) and the [barcode scanner JavaScript guide](https://qrcode-ai.com/en-US/barcode-scanner/sdk/javascript) explain every option and every field of the report. To compare a result, open the same image in the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner), or make a test code with the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator). On a phone, the free [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) and [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) read the same printed codes without a line of code. The [changelog](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/CHANGELOG.md) lists each version. Questions and bugs go to [GitHub](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues).

## License

`MIT AND Apache-2.0`: MIT for the project's own code, Apache-2.0 for the GS1 tables and the reader code it retains. JSR can name one license only, so its page shows Apache-2.0. The package holds both license texts, the GS1 `NOTICE` and the third-party notices: keep them with any copy.

Open source from [QR Code AI](https://qrcode-ai.com/en-US).
