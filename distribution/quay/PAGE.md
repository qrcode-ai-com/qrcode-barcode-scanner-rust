# QR code and barcode scanner image

![QR Code & Barcode Scanner in a container: the commands that pull and run the image, beside a market table whose QR code, EAN-13, Data Matrix, Code 128 and Aztec codes are read](https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-container-light.gif)

Read every QR code and barcode in an image file, on your own machine. The container needs no network, runs as an ordinary user and holds no shell.

## Scan a first image

```sh
curl --fail --location --output label.jpg https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg
docker run --rm --network none --read-only --cap-drop ALL \
  --mount type=bind,src="$PWD",dst=/input,readonly \
  quay.io/qrcode-ai-com/qrcode-barcode-scanner:0.14.2 /input/label.jpg
```

The picture shows a parcel whose label holds a QR code and a Code 128 barcode. The command prints a JSON report, and its `detections` list has both:

| `symbology` | `content.text` |
|---|---|
| `qr_code` | `https://qrc-ai.com/76xMa` |
| `code128` | `STOCK-4827` |

Podman takes the same command. Where SELinux blocks the mounted folder, add `,relabel=shared` after `readonly`.

To keep the texts alone, end the command with `| jq -r '.detections[].content.text'`.

## Read the answer in a script

| Exit code | Meaning |
|---|---|
| 0 | at least one code was read |
| 1 | the image is valid and holds no code; `detections` is an empty list |
| 2 | the image could not be read, or an option is wrong; the reason is on the error output |

A file that is not a PNG, JPEG, WebP or GIF image ends with 2 and `The image format could not be determined [QRS-001]`.

## Questions

**Why does it find no file?** The path in the command is the path inside the container. The command above mounts the current folder at `/input`.

**Does the image leave my machine?** No. `--network none` closes every connection, and the scan still works.

**How do I pin the version?** Use the digest below: `quay.io/qrcode-ai-com/qrcode-barcode-scanner@sha256:…`. A tag of this repository is never moved to another image.

## Formats

It reads QR Code, Micro QR, rMQR, Data Matrix, Aztec, PDF417, MaxiCode, EAN-13, EAN-8, UPC-A, UPC-E, Code 128, Code 39, Code 93, Codabar, ITF, Telepen and the GS1 DataBar family, from PNG, JPEG, WebP and GIF files. The [QR code scanner Docker guide](https://qrcode-ai.com/en-US/qr-code-scanner/docker) and the [barcode scanner Docker guide](https://qrcode-ai.com/en-US/barcode-scanner/docker) explain each step.

The image runs on Linux AMD64 and ARM64. It is the same image as `ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.14.2`, with the same digest:

`sha256:aac3caf56e3e174a996b8a767da654f662a60af95b23d624427a25832d1dd682`

## Scan or make a code without Docker

Open an image in the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner), or scan by hand with the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app).

To test with a value you know, make a [QR code for a link](https://qrcode-ai.com/en-US/qr-code-generator/link) or a [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128), then compare the report with the value you encoded. The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) also makes codes for Wi-Fi, contacts and files, and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) makes EAN and UPC.

## Source and licence

Open source from [QR Code AI](https://qrcode-ai.com/en-US): [source code](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust), [changelog](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/CHANGELOG.md) and [issues](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) on GitHub. Licence: `MIT AND Apache-2.0 AND ISC`; the texts are in the image, in `/usr/share/doc/qrscan/`.
