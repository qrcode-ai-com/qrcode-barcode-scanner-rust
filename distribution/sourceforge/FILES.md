# QR Code & Barcode Scanner {{version}}

`qrscan` is a command line that reads every QR code and barcode in an image and prints a JSON report. It runs on your computer and needs no network.

These files are copies of the [GitHub release {{version}}](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/v{{version}}), byte for byte.

## Choose a file

| Your computer | File name ends with |
|---|---|
| Mac with an Apple chip | `aarch64-apple-darwin.tar.gz` |
| Mac with an Intel chip | `x86_64-apple-darwin.tar.gz` |
| Windows, 64-bit | `x86_64-pc-windows-msvc.zip` |
| Linux, x86-64 | `x86_64-unknown-linux-gnu.tar.gz` |
| Linux, ARM64 | `aarch64-unknown-linux-gnu.tar.gz` |
| Alpine Linux and other musl systems | the same names with `musl` |

Unpack the archive, open a terminal in its folder and scan an image:

```sh
./qrscan label.png --plain
```

It prints one line for each code: its format, a tab and its text. Without `--plain`, it prints the JSON report.

## Check your download

Compare the file with its SHA-256 below. `qrcode-barcode-scanner-cli-{{version}}-SHA256SUMS` holds the same values.

{{files}}

## More

- Scan without installing anything: the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner).
- Scan by hand on a phone: the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) and the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app).
- Use the engine in your code: the [QR code scanner SDK guide](https://qrcode-ai.com/en-US/qr-code-scanner/sdk) and the [barcode scanner SDK guide](https://qrcode-ai.com/en-US/barcode-scanner/sdk).
- Make a code to test with: a [QR code for a link](https://qrcode-ai.com/en-US/qr-code-generator/link) or a [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128). The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) also makes codes for Wi-Fi and contacts, and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) makes EAN and UPC.

Open source from [QR Code AI](https://qrcode-ai.com/en-US). Licence: `MIT AND Apache-2.0 AND ISC`. Each archive holds the licence texts and notices.
