# openSUSE Build Service project

The values and the steps for a home project that serves `qrscan` to openSUSE Tumbleweed. Public since 26 December 2026: [`qrcode-barcode-scanner` 0.16.0](https://build.opensuse.org/package/show/home:qrcode-ai-com/qrcode-barcode-scanner), built from the five files of [run 51971280165](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/51971280165). Installed from its repository in a new Tumbleweed container the same day, it read both values of the package page, and its removal left no file. The ARM repository is public since 27 December 2026: installed from it in a new Tumbleweed container for aarch64, `qrscan` 0.16.0 read a sample label.

## Fields

| Field | Value |
|---|---|
| Account | `qrcode-ai-com`: the name can never change, and it is part of the project |
| Project | `home:qrcode-ai-com`, made with the account |
| Project title | `QR Code AI` |
| Project description | `Command-line tools by QR Code AI. qrscan reads QR codes and barcodes from image files. https://qrcode-ai.com/en-US` |
| Repositories | openSUSE Tumbleweed, `x86_64`, and openSUSE Factory ARM, `aarch64` |
| Package | `qrcode-barcode-scanner` |
| Title | `Offline QR code and barcode scanner for the command line` |
| Description | the text below; the page shows it as plain text |
| URL | `https://qrcode-ai.com/en-US/qr-code-scanner/cli` |

```text
QR code and barcode reader for the openSUSE command line. The command, qrscan, reads the QR codes and barcodes in a picture and gives the text, the format and the position of each one. It works offline: no account, no upload and no network access.

1. Install it on openSUSE Tumbleweed
On an x86_64 computer, add this repository:
sudo zypper addrepo https://download.opensuse.org/repositories/home:/qrcode-ai-com/openSUSE_Tumbleweed/home:qrcode-ai-com.repo
On an ARM computer (aarch64), add this one:
sudo zypper addrepo https://download.opensuse.org/repositories/home:/qrcode-ai-com/openSUSE_Factory_ARM/home:qrcode-ai-com.repo
Then, on both:
sudo zypper install qrcode-barcode-scanner

2. Try it on a picture of a market table with five codes
curl -fL -o market.jpg https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/v0.16.0/docs/assets/scenes/market.jpg
qrscan market.jpg --plain

It prints one line for each code, the format and then the text:
qr_code	https://qrcode-ai.com
data_matrix	CRATE-07
aztec	PAID 14.50
ean13	2400612002405
code128	48120612

3. Read a folder of pictures
for f in labels/*.jpg; do echo "== $f"; qrscan "$f" --plain; done

4. Keep the text alone, from the JSON report
sudo zypper install jq
qrscan market.jpg | jq -r '.detections[].content.text'

5. Check a code before you print it
if qrscan market.jpg --plain | grep -q 'CRATE-07'; then echo "right code"; else echo "wrong code"; fi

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

Tumbleweed is the only openSUSE this package builds on: the engine needs Rust 1.95 or later.

## Steps

1. **Owner in person.** At `https://build.opensuse.org/`, **Sign Up** opens a SUSE ID form: community user name, address, password twice; first and last name are optional. It offers neither GitHub nor Google. Confirm the mail, come back, **Log In**, and open **Your Home Project** once.
2. In the project, **Repositories**, **Add from a Distribution**, choose **openSUSE Tumbleweed**, then **openSUSE Factory ARM**.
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
osc commit -m "qrscan 0.16.0"
osc results --watch
```

For the next version, replace the files with those of its run, and delete the archive of the version before.

## Check that it is public

The download page is `https://software.opensuse.org/download/package?package=qrcode-barcode-scanner&project=home:qrcode-ai-com`. In a new Tumbleweed container, add the repository it names, install `qrcode-barcode-scanner` and run the scan of the [package page](README.md): it must read both values. Then give this repository as the first way to install in that page and in the table of [distribution/README.md](../README.md).
