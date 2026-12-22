# Launchpad PPA

The values and the steps for a PPA that serves `qrscan` to Ubuntu. Not published: on 22 December 2026 no PPA had this package. The [package page](README.md) tells how to install it until then.

## Fields

| Field | Value |
|---|---|
| URL name | `qrcode-barcode-scanner` |
| Display name | `QR Code & Barcode Scanner` |
| Series | `noble` (24.04) and `resolute` (26.04) |
| Processors | AMD x86-64 (`amd64`) and ARM ARMv8 (`arm64`) |
| Description | the text below |

```text
qrscan reads every QR code and barcode in an image file and prints a JSON report. It works offline: no account, no upload and no network access.

Install it:
sudo add-apt-repository ppa:OWNER/qrcode-barcode-scanner
sudo apt install qrcode-barcode-scanner

Try it on a label that holds a QR code and a Code 128 barcode:
curl -fL -o label.png https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/v0.14.1/fixtures/symbology/mixed-code128-qr.png
qrscan label.png | jq -r '.detections[].content.text'

It prints:
https://qrc-ai.com/76xMa
STOCK-4827

It exits with 0 when it found a code, 1 when it found none and 2 when it could not read the image.

Guides: https://qrcode-ai.com/en-US/qr-code-scanner/cli and https://qrcode-ai.com/en-US/barcode-scanner/cli
License: MIT AND Apache-2.0
```

## Steps

1. **Owner in person.** Create an Ubuntu One account at `https://login.ubuntu.com/` and sign in at `https://launchpad.net/`. The Snap Store uses the same account.
2. **Owner in person.** Add the OpenPGP key that signs the uploads at `https://launchpad.net/~/+editpgpkeys`, then sign the Ubuntu Code of Conduct at `https://launchpad.net/codeofconduct`. Launchpad asks for both before it takes a package.
3. Open the profile page, **Create a new PPA**, and fill in the fields above. The processors are in **Change details** of the PPA.
4. On Ubuntu 24.04, from a checkout of `main`, prepare the source package of each series. Nothing is signed or sent yet.

   ```sh
   sudo apt install build-essential cargo-1.97 rustc-1.97 debhelper devscripts dput
   export PATH="/usr/lib/rust-1.97/bin:$PATH"
   sh distribution/ppa/prepare-source.sh noble "$PWD/ppa-noble"
   sh distribution/ppa/prepare-source.sh resolute "$PWD/ppa-resolute"
   ```

5. Sign with that key and send. The two source packages carry the same upstream archives, so send `noble` first and wait for its acceptance mail before `resolute`.

   ```sh
   debsign -k KEY_FINGERPRINT ppa-noble/*_source.changes
   dput ppa:OWNER/qrcode-barcode-scanner ppa-noble/*_source.changes
   debsign -k KEY_FINGERPRINT ppa-resolute/*_source.changes
   dput ppa:OWNER/qrcode-barcode-scanner ppa-resolute/*_source.changes
   ```

For the next version, repeat steps 4 and 5.

## Check that it is public

Wait until the PPA page shows the builds of both series as published. In a new container of each series, run the commands of the description: they must print the two texts. Then give the PPA as the first way to install in the [package page](README.md) and in the table of [distribution/README.md](../README.md).
