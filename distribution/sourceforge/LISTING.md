# SourceForge project

The project `https://sourceforge.net/projects/qrcode-barcode-scanner/` answered 404 on 21 December 2026. It offers the files of each GitHub release for people who look for downloads there.

## Fields

| Field | Value |
|---|---|
| Project name | `QR Code and Barcode Scanner` |
| URL name | `qrcode-barcode-scanner` |
| Homepage | `https://qrcode-ai.com/en-US/qr-code-scanner` |
| Short summary | `Read QR codes and barcodes in images from the command line` |
| Full description | the text below |
| Licence | MIT License and Apache License V2.0: choose both |
| Operating system | Windows, Mac, Linux |
| Programming language | Rust, Python, JavaScript |
| Topic | Bar Code Scanners, or the nearest entry of the list |
| Tools | **Files** only: no wiki, tickets, forum or code repository |
| Support page | `https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues` |
| Icon | `integrations/vscode/images/icon.png`, 512 by 512 pixels |
| Screenshot 1 | `docs/assets/brand/examples-mixed-light.png`, caption `A QR code and a Code 128 barcode read from the same image` |
| Screenshot 2 | `docs/assets/scenes/market.jpg`, caption `A sample image: one scan reads the five codes on this market table` |

### Full description

```text
QR Code & Barcode Scanner reads every QR code and barcode in an image and prints a JSON report: the format, text, raw bytes and position of each code. It runs on your computer and needs no network.

It reads QR Code, Micro QR, rMQR, Data Matrix, Aztec, PDF417, MaxiCode, EAN-13, EAN-8, UPC-A, UPC-E, Code 128, Code 39, Code 93, Codabar, ITF, Telepen and the GS1 DataBar family, from PNG, JPEG, WebP and GIF files. For a QR code the report also gives a quality score.

The files here are the qrscan command line for Windows, macOS and Linux, copied from the GitHub releases. The same engine is a package for Rust, Node.js, browsers and Python.

Open source from QR Code AI, licensed MIT AND Apache-2.0. To scan without installing anything, use the online QR code scanner at https://qrcode-ai.com/en-US/qr-code-scanner or the barcode scanner at https://qrcode-ai.com/en-US/barcode-scanner
```

The folder of each release shows its own `README.md`, written from [FILES.md](FILES.md): which file to take, the checksums and the ten QR Code AI pages.

## Steps

1. **Owner in person.** Create the account at `https://sourceforge.net/user/registration`, accept the terms and pass the phone check if it is asked.
2. Open `https://sourceforge.net/p/add_project`, enter the name and URL name, keep only **Files**, and create the project.
3. In **Admin › Metadata**, fill the fields above.
4. Add an SSH key to the account, in **Account Settings › SSH Settings**, or use the password when `rsync` asks.
5. From a checkout of `main`, stage the files and send them:

   ```sh
   python3 scripts/mirror-release.py files --out /tmp/qrscan-0.14.1
   rsync -av -e ssh /tmp/qrscan-0.14.1/ <sourceforge user>@frs.sourceforge.net:/home/frs/project/qrcode-barcode-scanner/v0.14.1/
   ```

   The script downloads the nine files of the GitHub release and refuses one whose size or SHA-256 is not the recorded one.
6. In **Files**, open `v0.14.1` and use the **i** button of three files to make them the default download: the `x86_64-pc-windows-msvc.zip` for Windows, the `aarch64-apple-darwin.tar.gz` for Mac and the `x86_64-unknown-linux-gnu.tar.gz` for Linux.

Repeat steps 5 and 6 for each release.

## Check that it is public

```sh
python3 scripts/mirror-release.py files --check https://downloads.sourceforge.net/project/qrcode-barcode-scanner/v0.14.1
```

It downloads the nine files again without a login and compares each with the GitHub release.
