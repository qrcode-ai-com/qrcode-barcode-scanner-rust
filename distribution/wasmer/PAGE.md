# QR code and barcode scanner

Read every QR code and barcode in an image with one command, on any computer that runs Wasmer. The image stays on your computer: the module opens no network connection.

![A green market table with vegetables: a QR code on a hanging tag, a Data Matrix on a basil card, a barcode on a label for limes, and a barcode and an Aztec code on a receipt](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg)

Download this picture and read it:

```sh
curl --fail --location --output market.jpg https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg
wasmer run --volume "$PWD:/data" qrcode-ai-com/qrcode-barcode-scanner -- /data/market.jpg --plain
```

```text
qr_code	https://qrcode-ai.com
data_matrix	CRATE-07
aztec	PAID 14.50
ean13	2400612002405
code128	48120612
```

Five codes, one command, and one line for each: its format, a tab and its text. Without `--plain` the command prints a JSON report for a script: its `detections` list gives the format, the text, the raw bytes and the position of each code. A QR code also gets a quality score.

This film shows the same command on Linux, installed with Snap instead of Wasmer, reading a sample picture with five codes. It lasts 32 seconds: [watch it on YouTube](https://www.youtube.com/watch?v=xjEwnzV0dQE), with captions in 40 languages.

[![Film: qrscan reads the QR code, the two barcodes, the Data Matrix and the Aztec code of a market table with one command](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/qrscan.jpg?v=e34ad55f0ae9)](https://www.youtube.com/watch?v=xjEwnzV0dQE)

## Use your own image

The module sees only the folder you map. `--volume "$PWD:/data"` maps the current folder to `/data`, so `photo.jpg` in this folder is `/data/photo.jpg` for the scanner. It reads PNG, JPEG, WebP and GIF files.

Options go after `--`:

| Option | What it does |
|---|---|
| `--plain` | prints one line for each code instead of JSON |
| `--pretty` | prints a summary for people instead of JSON |
| `--budget-ms 0` | removes the time limit: use it when every code of the image matters |
| `--profile fast` | a shorter search, for clear photos |
| `--formats ean13,upc_a` | looks only for these formats |

The [QR code scanner command line guide](https://qrcode-ai.com/en-US/qr-code-scanner/cli) and the [barcode scanner command line guide](https://qrcode-ai.com/en-US/barcode-scanner/cli) explain the other options and the report.

## When there is no code

![A cup of coffee and a croissant on a table, with no code in the picture](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/objects/coffee-without-code.jpg)

For this picture the report has an empty `detections` list, `--plain` prints only the notice `no code found`, and the command exits with 1. A script can rely on the exit code:

| Exit code | Meaning |
|---|---|
| 0 | at least one code was read |
| 1 | the picture was read and holds no code the scanner can find |
| 2 | the file could not be read: wrong path, or not an image |

## Common questions

**Why does it say `No such file or directory`?** The module does not see your disk, only the folder you map. Give the path inside the module: `/data/photo.jpg`, not `photo.jpg`.

**My code is not found. What can I try?** Add `--budget-ms 0`, crop the picture around the code, or take a sharper photo. The guide [when a code does not scan](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/fix-a-code/code-not-scanning) goes further.

**Does it send my picture anywhere?** No. Wasmer downloads the package once. After that the scan works without a connection.

## What it reads

QR Code, Micro QR, rMQR, Data Matrix, Aztec, PDF417, MaxiCode, EAN-13, EAN-8, UPC-A, UPC-E, Code 128, Code 39, Code 93, Codabar, ITF, Telepen, GS1 DataBar, GS1 DataBar Expanded and GS1 DataBar Limited.

## Limits

- The module uses one thread, so it finds less within a time limit than the native command. `--budget-ms 0` gives it the time it needs.
- It reads files from mapped folders only, not from standard input.

## Scan or make a code without a terminal

Open an image in the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner), or scan by hand with the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app).

To test with a value you know, make a [QR code for a link](https://qrcode-ai.com/en-US/qr-code-generator/link) or a [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128), then compare the report with the value you encoded. The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) also makes codes for Wi-Fi, contacts and files, and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) makes EAN and UPC.

## Source and licence

Open source from [QR Code AI](https://qrcode-ai.com/en-US): [source code](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust) and [issues](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) on GitHub. Licence: `MIT AND Apache-2.0 AND ISC`. The licence texts and notices are in the package, in `/notices`.
