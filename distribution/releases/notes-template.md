# Release notes, as a user reads them

`cli-release.py notes` prints the changelog section and the statement on the archives. A person who
opens the release page needs four answers before those: what changed for me, which file is mine, how do I
install it, how do I know it works. Put this text above the generated one, fill the parts in angle
brackets, and remove what does not apply. Keep every version exact.

The title is what lists and feeds show. Write `X.Y.Z: <what a user gains, in one line>`, not the bare tag.

~~~markdown
Read QR codes and barcodes from images on your own machine. One Rust engine, the same report in the command line and in every language.

**What X.Y.Z changes**

- **<A result a user sees.>** <What it did before, in one sentence.>

<Say if the engine reads the same codes as the version before, or name the formats that changed.>

## Which file do I need?

| Your computer | File below |
|---|---|
| Windows, 64 bits | `qrcode-barcode-scanner-cli-X.Y.Z-x86_64-pc-windows-msvc.zip` |
| Mac with Apple silicon | `qrcode-barcode-scanner-cli-X.Y.Z-aarch64-apple-darwin.tar.gz` |
| Mac with Intel | `qrcode-barcode-scanner-cli-X.Y.Z-x86_64-apple-darwin.tar.gz` |
| Linux on a PC | `qrcode-barcode-scanner-cli-X.Y.Z-x86_64-unknown-linux-gnu.tar.gz` |
| Linux on ARM 64 bits | `qrcode-barcode-scanner-cli-X.Y.Z-aarch64-unknown-linux-gnu.tar.gz` |
| Alpine, or an older or minimal Linux | the two `-unknown-linux-musl` files |

## Install

<One row for each package that serves this version when the release is published.>

## First scan

<The picture of the market table, the command, and the five lines it prints: copy them from the README after running them with this version. A reader of this page holds an archive, so open it with `tar -xzf` or `Expand-Archive` first, enter its folder and write `./qrscan`.>

## Guides and tools

- Learn with sample pictures: [the guide](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner)
- The command, step by step: [for QR codes](https://qrcode-ai.com/en-US/qr-code-scanner/cli) and [for barcodes](https://qrcode-ai.com/en-US/barcode-scanner/cli)
- Scan in the browser: [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner)
- Scan with a phone, offline: [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) and [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app)
- Make a code to test with: [QR code](https://qrcode-ai.com/en-US/qr-code-generator) and [barcode](https://qrcode-ai.com/en-US/barcode-generator)

Made by [QR Code AI](https://qrcode-ai.com/en-US).

**All commits:** <the compare link from the version before> · **Something is wrong?** [Open an issue](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues/new/choose)
~~~

The notes of the [latest release](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/latest) are an example.
