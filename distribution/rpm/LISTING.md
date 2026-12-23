# Fedora COPR project

The values and the steps for a COPR project that serves `qrscan` to Fedora and Enterprise Linux. Not published: on 22 December 2026 COPR had no project named `qrcode-barcode-scanner`. The [package page](README.md) tells how to install the RPM of the GitHub release until then.

## Fields

| Field | Value |
|---|---|
| Project name | `qrcode-barcode-scanner` |
| Chroots | `fedora-43`, `fedora-44`, `fedora-45`, `fedora-rawhide`, `epel-9` and `epel-10`, each for `x86_64` and `aarch64` |
| Homepage | `https://qrcode-ai.com/en-US/qr-code-scanner/cli` |
| Contact | `https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues` |
| Internet access during builds | off |
| Generate AppStream metadata | off: the package is a command, not a desktop application |
| Description, Instructions | the two texts below; COPR reads CommonMark and shows no HTML |

### Description

```markdown
Read every QR code and barcode in an image file, on your own computer. **qrscan** prints a JSON report with the text, the format and the position of each code. No account, no upload, no network.

![A yellow parcel with a label that carries a QR code and a Code 128 barcode](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg)

One scan of this picture returns `https://qrc-ai.com/76xMa` and `STOCK-4827`.

**Formats**: QR Code, Micro QR, rMQR, Data Matrix, Aztec, PDF417, MaxiCode, EAN-13, EAN-8, UPC-A, UPC-E, Code 128, Code 39, Code 93, Codabar, ITF, Telepen and the GS1 DataBar family.

**Files**: PNG, JPEG, WebP and GIF.

**Package**: the program of the GitHub release for x86_64 and aarch64, checked by SHA-256 before it is packed. License: MIT AND Apache-2.0, with the notices of the libraries it links.

- [QR code scanner on the command line](https://qrcode-ai.com/en-US/qr-code-scanner/cli) and [barcode scanner on the command line](https://qrcode-ai.com/en-US/barcode-scanner/cli)
- [Source code](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust) and [changelog](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/CHANGELOG.md)
- Without a terminal: open a picture in the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner), or point a phone at the label with the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app)
- Made by [QR Code AI](https://qrcode-ai.com/en-US): [make a QR code](https://qrcode-ai.com/en-US/qr-code-generator) or [a barcode](https://qrcode-ai.com/en-US/barcode-generator) with a text you know, then check that `qrscan` returns it
```

### Instructions

Put the name of the COPR account in place of `OWNER`:

````markdown
## Install

```bash
sudo dnf copr enable OWNER/qrcode-barcode-scanner
sudo dnf install qrcode-barcode-scanner jq
```

## Scan a first picture

```bash
curl -fL -o parcel.jpg https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg
qrscan parcel.jpg | jq -r '.detections[].content.text'
```

The parcel carries a QR code and a Code 128 barcode, and the command prints both texts:

```text
https://qrc-ai.com/76xMa
STOCK-4827
```

## In a script

`qrscan` ends with 0 when it found a code, 1 when it found none and 2 when it could not read the image. `qrscan --help` lists every option.

## Remove

```bash
sudo dnf remove qrcode-barcode-scanner
sudo dnf copr remove OWNER/qrcode-barcode-scanner
```
````

## Steps

1. **Owner in person.** A Fedora account has its own password; it offers neither GitHub nor Google. At `https://accounts.fedoraproject.org/`, **Register** asks for a user name, a first and a last name, an address and a box that says you are over 16, then sends a mail to confirm. The user name becomes the name every visitor types in place of `OWNER`. Then sign in at `https://copr.fedorainfracloud.org/`.
2. Open `https://copr.fedorainfracloud.org/coprs/OWNER/add/`, the **New Project** button of the home page, and fill in the fields above.
3. In the project, open **Builds**, **New Build**, **From URLs**, and give the address of the spec. COPR downloads the three archives the spec names, and `%prep` checks their SHA-256.

   ```text
   https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/distribution/rpm/qrcode-barcode-scanner.spec
   ```

For the next version, repeat step 3 alone. No token is involved. COPR keeps the newest build of the package and removes the others after 14 days.

COPR accepts the package as it is: its rules ask for a license Fedora allows and do not ask for the Fedora packaging guidelines.

## Check that it is public

In a new Fedora container, run the commands of the instructions: they must print the two texts. Then give this project as the first way to install in the [package page](README.md) and in the table of [distribution/README.md](../README.md).
