# openSUSE Build Service project

The values and the steps for a home project that serves `qrscan` to openSUSE Tumbleweed. Public since 26 December 2026: [`qrcode-barcode-scanner` 0.15.0](https://build.opensuse.org/package/show/home:qrcode-ai-com/qrcode-barcode-scanner), built from the five files of [run 51971280165](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/51971280165). Installed from its repository in a new Tumbleweed container the same day, it read both values of the package page, and its removal left no file.

## Fields

| Field | Value |
|---|---|
| Account | `qrcode-ai-com`: the name can never change, and it is part of the project |
| Project | `home:qrcode-ai-com`, made with the account |
| Project title | `QR Code AI` |
| Project description | `Command-line tools by QR Code AI. qrscan reads QR codes and barcodes from image files. https://qrcode-ai.com/en-US` |
| Repository | openSUSE Tumbleweed, `x86_64` |
| Package | `qrcode-barcode-scanner` |
| Title | `Offline QR code and barcode scanner for the command line` |
| Description | the text below; the page shows it as plain text |
| URL | `https://qrcode-ai.com/en-US/qr-code-scanner/cli` |

```text
qrscan reads every QR code and barcode in an image file and prints a JSON report with the text, the format and the position of each code. It works offline: no account, no upload and no network access.

Print the format and the text of each code, one per line:
qrscan label.jpg --plain

It ends with 0 when it found a code, 1 when it found none and 2 when it could not read the image. It reads PNG, JPEG, WebP and GIF files.

Formats: QR Code, Micro QR, rMQR, Data Matrix, Aztec, PDF417, MaxiCode, EAN-13, EAN-8, UPC-A, UPC-E, Code 128, Code 39, Code 93, Codabar, ITF, Telepen and the GS1 DataBar family.

The command, step by step:
https://qrcode-ai.com/en-US/qr-code-scanner/cli
https://qrcode-ai.com/en-US/barcode-scanner/cli

Read a picture in the browser, with nothing to install:
https://qrcode-ai.com/en-US/qr-code-scanner
https://qrcode-ai.com/en-US/barcode-scanner

Scan a printed label with a phone, offline, with the free app for iPhone and Android:
https://qrcode-ai.com/en-US/qr-code-scanner/app
https://qrcode-ai.com/en-US/barcode-scanner/app

Make a code to test with:
https://qrcode-ai.com/en-US/qr-code-generator
https://qrcode-ai.com/en-US/barcode-generator

Made by QR Code AI: https://qrcode-ai.com/en-US
Source and changelog: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust
```

Tumbleweed is the only openSUSE this package builds on: the engine needs Rust 1.95 or later.

## Steps

1. **Owner in person.** At `https://build.opensuse.org/`, **Sign Up** opens a SUSE ID form: community user name, address, password twice; first and last name are optional. It offers neither GitHub nor Google. Confirm the mail, come back, **Log In**, and open **Your Home Project** once.
2. In the project, **Repositories**, **Add from a Distribution**, choose **openSUSE Tumbleweed**.
3. Get the sources. The job **openSUSE Tumbleweed** of the workflow `integration-packaging-build` builds and scans the package, then keeps what the Build Service needs as the artifact `opensuse-sources`: the release archive, `vendor.tar.zst`, the spec, its changes and `_service`.

   ```sh
   gh run download RUN_ID --repo qrcode-ai-com/qrcode-barcode-scanner-rust --name opensuse-sources --dir opensuse-sources
   ```

4. In the browser: **Create Package** with the fields above, then **Add File** for each of the five files. The build starts by itself.

On Tumbleweed, `osc` does steps 3 and 4 from a checkout of `main`, and asks for the user name and the password of the account the first time:

```sh
sudo zypper install osc obs-service-download_files obs-service-cargo_vendor
recipe="$PWD/distribution/obs"
osc checkout home:qrcode-ai-com && cd home:qrcode-ai-com
osc mkpac qrcode-barcode-scanner && cd qrcode-barcode-scanner
cp "$recipe"/qrcode-barcode-scanner.spec "$recipe"/qrcode-barcode-scanner.changes "$recipe"/_service .
osc service manualrun
osc addremove
osc commit -m "qrscan 0.15.0"
osc results --watch
```

For the next version, replace the files with those of its run, and delete the archive of the version before.

## Check that it is public

The download page is `https://software.opensuse.org/download/package?package=qrcode-barcode-scanner&project=home:qrcode-ai-com`. In a new Tumbleweed container, add the repository it names, install `qrcode-barcode-scanner` and run the scan of the [package page](README.md): it must read both values. Then give this repository as the first way to install in that page and in the table of [distribution/README.md](../README.md).
