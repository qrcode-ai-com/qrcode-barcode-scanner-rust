# SourceForge project

The project `https://sourceforge.net/projects/qrcode-barcode-scanner/` answered 404 on 22 December 2026. It offers the files of each GitHub release for people who look for downloads there.

## Fields

| Field | Value |
|---|---|
| Project name | `QR Code and Barcode Scanner` |
| URL name | `qrcode-barcode-scanner` |
| Homepage | `https://qrcode-ai.com/en-US/qr-code-scanner` |
| Short summary | `Read QR codes and barcodes in images from the command line` |
| Full description | the text below |
| Licence | MIT License, Apache License V2.0 and ISC License (ISCL): choose the three |
| Operating system | Windows, Mac, Linux |
| Programming language | Rust, Python, JavaScript |
| Topic | Bar Code Scanners, or the nearest entry of the list |
| Tools | **Files** only: no wiki, tickets, forum or code repository |
| Support page | `https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues` |
| Icon | `integrations/vscode/images/icon.png`, 512 by 512 pixels |
| Features | the list below, one line per feature |
| Screenshots | six at most. The first shows one picture and every code read in it, the second a real terminal. Never a bare code on a white background |

### Full description

```text
QR Code & Barcode Scanner reads every QR code and barcode in an image and prints a JSON report: the format, text, raw bytes and position of each code. It runs on your computer and needs no network.

It reads QR Code, Micro QR, rMQR, Data Matrix, Aztec, PDF417, MaxiCode, EAN-13, EAN-8, UPC-A, UPC-E, Code 128, Code 39, Code 93, Codabar, ITF, Telepen and the GS1 DataBar family, from PNG, JPEG, WebP and GIF files. For a QR code the report also gives a quality score.

The files here are the qrscan command line for Windows, macOS and Linux, copied from the GitHub releases. The same engine is a package for Rust, Node.js, browsers and Python.

To scan without installing anything, use the online QR code scanner at https://qrcode-ai.com/en-US/qr-code-scanner or the barcode scanner at https://qrcode-ai.com/en-US/barcode-scanner

On a phone, the free app reads codes offline: https://qrcode-ai.com/en-US/qr-code-scanner/app for QR codes and https://qrcode-ai.com/en-US/barcode-scanner/app for barcodes

To make a code whose text you know, open https://qrcode-ai.com/en-US/qr-code-generator or https://qrcode-ai.com/en-US/barcode-generator

The guides show the command step by step: https://qrcode-ai.com/en-US/qr-code-scanner/cli and https://qrcode-ai.com/en-US/barcode-scanner/cli

Open source from QR Code AI, licensed MIT AND Apache-2.0 AND ISC: https://qrcode-ai.com/en-US
```

### Features

```text
Reads every QR code and barcode of an image in one scan
20 formats, from QR Code and EAN-13 to Data Matrix, Aztec and PDF417
Opens PNG, JPEG, WebP and GIF files
JSON report with the text, the format and the position of each code
Exit codes for scripts: 0 found, 1 nothing found, 2 file not readable
Works offline: images are not uploaded
Separate fields for links, contacts, Wi-Fi, events and GS1 product data
Quality score for QR codes
```

The folder of each release shows its own `README.md`, written from [FILES.md](FILES.md): which file to take, the checksums and the ten QR Code AI pages.

## Steps

1. **Owner in person.** Create the account at `https://sourceforge.net/user/registration` and accept the terms. The name and user name of the account are public. SourceForge checks a phone number when the account creates its first project: the code is good for five minutes.
2. Open `https://sourceforge.net/p/add_project`, enter the name and URL name, keep only **Files**, and create the project. Only their support can change the URL name later.
3. In **Admin › Metadata**, fill the fields above. The pictures go in **Admin › Screenshots**.
4. Add an SSH key to the account, in **Account Settings › SSH Settings**, or use the password when `rsync` asks.
5. From a checkout of `main`, stage the files and send them:

   ```sh
   version=0.15.0
   python3 scripts/mirror-release.py files --version $version --out /tmp/qrscan-$version
   rsync -av -e ssh /tmp/qrscan-$version/ <sourceforge user>@frs.sourceforge.net:/home/frs/project/qrcode-barcode-scanner/v$version/
   ```

   The script downloads the nine files of the GitHub release and refuses one whose size or SHA-256 is not the recorded one.
6. In **Files**, open the folder of the release and use the **i** button of three files to make them the default download: the `x86_64-pc-windows-msvc.zip` for Windows, the `aarch64-apple-darwin.tar.gz` for Mac and the `x86_64-unknown-linux-gnu.tar.gz` for Linux.

Repeat steps 5 and 6 for each release, with its version.

## Check that it is public

```sh
version=0.15.0
python3 scripts/mirror-release.py files --version $version --check https://downloads.sourceforge.net/project/qrcode-barcode-scanner/v$version
```

It downloads the nine files again without a login and compares each with the GitHub release.
