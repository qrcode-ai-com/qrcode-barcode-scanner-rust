# Launchpad PPA

The values and the steps for a PPA that serves `qrscan` to Ubuntu. Public since 26 December 2026: [`qrcode-barcode-scanner`](https://launchpad.net/~qrcode-ai-com/+archive/ubuntu/qrcode-barcode-scanner) for both series and both processors. Installed from the archive the same day in new containers of Ubuntu 24.04 and 26.04, each on arm64 and on amd64, it read both values of the package page, and its removal left no `qrscan`.

## Fields

| Field | Value |
|---|---|
| Owner | the Ubuntu One account `qrcode-ai-com`, the same as the Snap Store. No team: a team cannot carry the name of a person |
| URL name | `qrcode-barcode-scanner` |
| Display name | `QR Code & Barcode Scanner` |
| Series | `noble` (24.04) and `resolute` (26.04), read from each upload |
| Processors | AMD x86-64 (`amd64`) and ARM ARMv8 (`arm64`). Launchpad ticks only the first: tick the second before the first upload |
| Description | the text below; the page shows plain text and turns addresses into links |

```text
QR code and barcode reader for the Ubuntu command line. The command, qrscan, reads the QR codes and barcodes in a picture and gives the text, the format and the position of each one. It works offline: no account, no upload and no network access.

1. Install it on Ubuntu 24.04 or 26.04, amd64 or arm64
sudo add-apt-repository ppa:qrcode-ai-com/qrcode-barcode-scanner
sudo apt install qrcode-barcode-scanner

2. Try it on a sample label with a QR code and a Code 128 barcode
sudo apt install curl
curl -fL -o label.jpg https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/v0.16.0/docs/assets/scenes/parcel.jpg
qrscan label.jpg --plain

It prints one line for each code, the format and then the text:
qr_code	https://qrc-ai.com/76xMa
code128	STOCK-4827

3. Read a folder of pictures
for f in labels/*.jpg; do echo "== $f"; qrscan "$f" --plain; done

4. Keep the text alone in a file, from the JSON report
sudo apt install jq
qrscan label.jpg | jq -r '.detections[].content.text' > codes.txt

5. Check a code before you print it
if qrscan label.jpg --plain | grep -q 'https://qrc-ai.com/76xMa'; then echo "right code"; else echo "wrong code"; fi

The command ends with 0 when it found a code, 1 when it found none and 2 when it could not read the image. It reads PNG, JPEG, WebP and GIF files. A code that is covered or too blurred is left out, so compare the list with what you expect.

The 20 formats: QR Code, Micro QR, rMQR, Data Matrix, Aztec, PDF417, MaxiCode, EAN-13, EAN-8, UPC-A, UPC-E, Code 128, Code 39, Code 93, Codabar, ITF, Telepen and three kinds of GS1 DataBar.

See the command at work, a short film:
https://www.youtube.com/watch?v=xjEwnzV0dQE

QR code scanner and barcode scanner in the browser, with nothing to install:
https://qrcode-ai.com/en-US/qr-code-scanner
https://qrcode-ai.com/en-US/barcode-scanner

QR code scanner app and barcode scanner app for a printed label, on iPhone and Android:
https://qrcode-ai.com/en-US/qr-code-scanner/app
https://qrcode-ai.com/en-US/barcode-scanner/app

QR code generator and barcode generator, to make a code to test with:
https://qrcode-ai.com/en-US/qr-code-generator
https://qrcode-ai.com/en-US/barcode-generator

Guides to the command, step by step, for QR codes and for barcodes:
https://qrcode-ai.com/en-US/qr-code-scanner/cli
https://qrcode-ai.com/en-US/barcode-scanner/cli

Made by QR Code AI: https://qrcode-ai.com/en-US
Source and questions: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust
License: MIT AND Apache-2.0 AND ISC
```

## Steps

1. **Owner in person.** Create the Ubuntu One account at `https://login.ubuntu.com/`: address, full name, user name, password twice. It offers neither GitHub nor Google. Then sign in at `https://launchpad.net/`.
2. **Owner in person.** At `https://launchpad.net/codeofconduct`, **Affirm the Code of Conduct**. No key is needed for this.
3. Get the two source packages. The jobs **Ubuntu 24.04 source package** and **Ubuntu 26.04 source package** of the workflow `integration-packaging-build` prepare them, build them without network and scan with the result, then keep them unsigned as artifacts:

   ```sh
   gh run download RUN_ID --repo qrcode-ai-com/qrcode-barcode-scanner-rust --pattern 'ubuntu-source-*' --dir ubuntu
   ```

   Without them, on Ubuntu 24.04 with `cargo-1.97`, `rustc-1.97`, `debhelper` and `devscripts`, `sh distribution/ppa/prepare-source.sh noble "$PWD/ubuntu/ubuntu-source-noble"` writes the same files; the second series is `resolute`.
4. Open an Ubuntu shell that keeps the signing key, on any computer with Docker, and make the key once. Launchpad mails an encrypted message, so the key needs its second part, which decrypts.

   ```sh
   docker run --rm -it -v launchpad-key:/root/.gnupg -v "$PWD/ubuntu:/work" -w /work ubuntu:24.04 bash
   apt-get update && apt-get install -y devscripts dput gnupg
   export GPG_TTY=$(tty)
   gpg --quick-generate-key 'QR Code AI <contact@qrcode-ai.com>' rsa4096 sign 2y
   key=$(gpg --list-keys --with-colons contact@qrcode-ai.com | awk -F: '/^fpr/ {print $10; exit}')
   gpg --quick-add-key "$key" rsa4096 encr 2y
   gpg --keyserver hkps://keyserver.ubuntu.com --send-keys "$key"
   echo "$key"
   ```

   Keep the key and its passphrase in the password manager.
5. At `https://launchpad.net/~/+editpgpkeys`, paste that fingerprint and import it; the key server can take thirty minutes to show it. Save the encrypted part of the mail as `ubuntu/mail.txt`, run `gpg --decrypt mail.txt` in that shell and open the link it prints.
6. On the profile page, **Create a new PPA**, fill in the fields above, accept the terms and **Activate**. Then **Change details**: tick ARM ARMv8 (`arm64`) and save.
7. In the same shell, sign and send. The two source packages carry the same upstream archives, so send `noble` first and wait for its acceptance mail before `resolute`.

   ```sh
   debsign -k"$key" ubuntu-source-noble/*_source.changes
   dput ppa:qrcode-ai-com/qrcode-barcode-scanner ubuntu-source-noble/*_source.changes
   debsign -k"$key" ubuntu-source-resolute/*_source.changes
   dput ppa:qrcode-ai-com/qrcode-barcode-scanner ubuntu-source-resolute/*_source.changes
   ```

For the next version, repeat steps 3 and 7.

## Check that it is public

Wait until the PPA page shows the builds of both series as published. In a new container of each series, install `software-properties-common`, then run the commands of the description: they must print the two texts. Then give the PPA as the first way to install in the [package page](README.md) and in the table of [distribution/README.md](../README.md).
