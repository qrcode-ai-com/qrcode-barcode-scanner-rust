# Fedora COPR project

The values and the steps of the [COPR project](https://copr.fedorainfracloud.org/coprs/thibautmelen/qrcode-barcode-scanner/) that serves `qrscan` to Fedora and Enterprise Linux. Public since 23 December 2026 under the account `thibautmelen`. The [package page](README.md) gives it as the first way to install.

## Fields

| Field | Value |
|---|---|
| Owner | `thibautmelen` |
| Project name | `qrcode-barcode-scanner` |
| Chroots | `fedora-43`, `fedora-44`, `fedora-45`, `fedora-rawhide`, `epel-9` and `epel-10`, each for `x86_64` and `aarch64` |
| Homepage | `https://qrcode-ai.com/en-US/qr-code-scanner/cli` |
| Contact | `https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues` |
| Internet access during builds | off |
| Generate AppStream metadata | off: the package is a command, not a desktop application |
| Description, Instructions | the two texts below; COPR reads CommonMark and shows no HTML. It shows a picture at its own width, over the right column when it is wider than 690 pixels: the two pictures are the 680-pixel copies, and the commands download the full ones. At the end of the description, paste the nine assistant links that follow `### Ask AI` in the [package page](README.md), without the folded prompt |

### Description

```markdown
Read every QR code and barcode in an image file, on your own computer. **qrscan** prints a JSON report with the text, the format and the position of each code. No account, no upload, no network.

![A yellow parcel with a label that carries a QR code and a Code 128 barcode](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel-680.jpg)

One scan of this picture returns `https://qrc-ai.com/76xMa` and `STOCK-4827`.

**Formats**: QR Code, Micro QR, rMQR, Data Matrix, Aztec, PDF417, MaxiCode, EAN-13, EAN-8, UPC-A, UPC-E, Code 128, Code 39, Code 93, Codabar, ITF, Telepen and the GS1 DataBar family.

**Files**: PNG, JPEG, WebP and GIF.

**Package**: the program of the GitHub release for x86_64 and aarch64, checked by SHA-256 before it is packed. License: MIT AND Apache-2.0 AND ISC, with the notices of the libraries it links.

- [QR code scanner on the command line](https://qrcode-ai.com/en-US/qr-code-scanner/cli) and [barcode scanner on the command line](https://qrcode-ai.com/en-US/barcode-scanner/cli)
- [Source code](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust) and [changelog](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/CHANGELOG.md)
- Without a terminal: open a picture in the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner), or point a phone at the label with the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app)
- Made by [QR Code AI](https://qrcode-ai.com/en-US): [make a QR code](https://qrcode-ai.com/en-US/qr-code-generator) or [a barcode](https://qrcode-ai.com/en-US/barcode-generator) with a text you know, then check that `qrscan` returns it
- [When a code does not scan](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/fix-a-code/code-not-scanning): what to try, step by step

### Ask AI

Open an assistant with a question about this package. Check the answer against the documentation.
```

### Instructions

````markdown
## Install

```bash
sudo dnf copr enable thibautmelen/qrcode-barcode-scanner
sudo dnf install qrcode-barcode-scanner
```

## Scan a first picture

```bash
curl -fL -o parcel.jpg https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg
qrscan parcel.jpg --plain
```

The parcel carries a QR code and a Code 128 barcode, and the command prints the format and the text of both:

```text
qr_code	https://qrc-ai.com/76xMa
code128	STOCK-4827
```

## Read five codes in one picture

![A green market table with vegetables: a QR code on a hanging tag, a Data Matrix on a basil card, a barcode on a label for limes, and a barcode and an Aztec code on a receipt](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market-680.jpg)

```bash
curl -fL -o market.jpg https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

```text
qr_code	https://qrcode-ai.com
data_matrix	CRATE-07
aztec	PAID 14.50
ean13	2400612002405
code128	48120612
```

`--budget-ms 0` removes the time limit: use it when every code of the picture matters.

## When the picture holds no code

![A cup of coffee and a croissant on a table, with no code in the picture](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/objects/coffee-without-code.jpg)

For this picture the `detections` list is empty and the command ends with 1. That is an answer, not an error.

## In a script

Without `--plain`, `qrscan` prints the whole report as JSON, with the position of each code. It ends with 0 when it found a code, 1 when it found none and 2 when it could not read the image. `qrscan --help` lists every option.

## Remove

```bash
sudo dnf remove qrcode-barcode-scanner
sudo dnf copr remove thibautmelen/qrcode-barcode-scanner
```
````

## Publish a version

1. Sign in at `https://copr.fedorainfracloud.org/` with the Fedora account. It has its own password and offers neither GitHub nor Google.
2. In the project, open **Builds**, **New Build**, **From URLs**, and give the address of the spec. COPR downloads the three archives the spec names, and `%prep` checks their SHA-256.

   ```text
   https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/distribution/rpm/qrcode-barcode-scanner.spec
   ```

No token is involved. COPR keeps the newest build of the package and removes the others after 14 days. It accepts the package as it is: its rules ask for a license Fedora allows and do not ask for the Fedora packaging guidelines.

## Check that it is public

In a new Fedora container, run the commands of the instructions: they must print the two texts.

Build [11585162](https://copr.fedorainfracloud.org/coprs/thibautmelen/qrcode-barcode-scanner/build/11585162/) of 23 December 2026 succeeded in the twelve chroots. The same day, a new Fedora 44 aarch64 container installed the package from the project, read both codes of the parcel and removed the package. Its `qrscan` was the program of the current release, byte for byte.
