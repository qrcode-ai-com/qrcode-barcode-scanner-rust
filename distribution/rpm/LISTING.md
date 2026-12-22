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
| Description, Instructions | the two texts below |

### Description

```text
qrscan reads every QR code and barcode in an image file and prints a JSON report. It works offline: no account, no upload and no network access.

It reads QR Code, Micro QR, rMQR, Data Matrix, Aztec, PDF417, MaxiCode, EAN-13, EAN-8, UPC-A, UPC-E, Code 128, Code 39, Code 93, Codabar, ITF, Telepen and the GS1 DataBar family, from PNG, JPEG, WebP and GIF files.

The package holds the program of the GitHub release, checked by SHA-256. License: MIT AND Apache-2.0.

Guides: https://qrcode-ai.com/en-US/qr-code-scanner/cli and https://qrcode-ai.com/en-US/barcode-scanner/cli
```

### Instructions

Put the name of the COPR account in place of `OWNER`:

```text
sudo dnf copr enable OWNER/qrcode-barcode-scanner
sudo dnf install qrcode-barcode-scanner

curl -fL -o label.png https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/v0.14.1/fixtures/symbology/mixed-code128-qr.png
qrscan label.png | jq -r '.detections[].content.text'

The label holds a QR code and a Code 128 barcode, and the command prints both texts:
https://qrc-ai.com/76xMa
STOCK-4827

qrscan exits with 0 when it found a code, 1 when it found none and 2 when it could not read the image.
```

## Steps

1. **Owner in person.** Create a Fedora account at `https://accounts.fedoraproject.org/`, accept its terms, then sign in at `https://copr.fedorainfracloud.org/`.
2. Open `https://copr.fedorainfracloud.org/coprs/add/` and fill in the fields above.
3. In the project, open **Builds**, **New Build**, **From URLs**, and give the address of the spec at a commit of `main`. COPR downloads the three archives the spec names, and `%prep` checks their SHA-256.

   ```text
   https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/COMMIT/distribution/rpm/qrcode-barcode-scanner.spec
   ```

For the next version, repeat step 3 alone.

## Check that it is public

In a new Fedora container, run the three commands of the instructions: they must print the two texts. Then give this project as the first way to install in the [package page](README.md) and in the table of [distribution/README.md](../README.md).
