# QR code and barcode scanner

![QR Code & Barcode Scanner on GitLab: the commands that install and run qrscan, beside a yellow parcel whose QR code and Code 128 barcode are read](https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-gitlab-light.gif)

Read the QR codes and barcodes of an image, on your own machine: one open-source engine for the command line, Rust, Node.js, browsers and Python.

- [Source code](https://gitlab.com/qrcode-ai-com/qrcode-barcode-scanner), a copy of the [GitHub repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust), where issues and releases are.
- [Container image](https://gitlab.com/qrcode-ai-com/qrcode-barcode-scanner/container_registry) for Linux AMD64 and ARM64.

## Scan an image with Docker

```sh
curl --fail --location --output label.jpg https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg
docker run --rm --network none --read-only --cap-drop ALL \
  --mount type=bind,src="$PWD",dst=/input,readonly \
  registry.gitlab.com/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/label.jpg
```

The sample picture shows a parcel whose label holds a QR code and a Code 128 barcode. The command prints a JSON report, and its `detections` list has both:

| `symbology` | `content.text` |
|---|---|
| `qr_code` | `https://qrc-ai.com/76xMa` |
| `code128` | `STOCK-4827` |

## See it at work

Two films, 37 and 32 seconds long, with captions in 40 languages: a photo sent to the container, and one command in a terminal.

| [As a container](https://www.youtube.com/watch?v=OU9zu_WBAfg) | [In a terminal](https://www.youtube.com/watch?v=xjEwnzV0dQE) |
|---|---|
| [![Film: a photo of a crate of pomegranates goes into a brass slot, the text of its code comes out, and the words Photo in, Text out](https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/film-http.webp?v=23ded2c90eda)](https://www.youtube.com/watch?v=OU9zu_WBAfg) | [![Film: a market table with five codes, and the five lines that qrscan prints](https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/film-qrscan.webp?v=82cdc3eda33e)](https://www.youtube.com/watch?v=xjEwnzV0dQE) |

## Check labels in a GitLab pipeline

The program ends with 0 when it read a code, 1 when the image holds none and 2 when it could not read the image, so a job fails by itself when a label does not scan:

```yaml
check-label:
  image: alpine:3.22
  variables:
    ARCHIVE: qrcode-barcode-scanner-cli-0.16.0-x86_64-unknown-linux-musl
  before_script:
    - wget -q "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/v0.16.0/$ARCHIVE.tar.gz"
    - echo "cd1fda495d94f433b495601a2b1e18d76f09251c0331eab8adc69f64324bb349  $ARCHIVE.tar.gz" | sha256sum -c
    - tar -xzf "$ARCHIVE.tar.gz"
  script:
    - '"$ARCHIVE/qrscan" label.jpg'
```

## Formats

It reads QR Code, Micro QR, rMQR, Data Matrix, Aztec, PDF417, MaxiCode, EAN-13, EAN-8, UPC-A, UPC-E, Code 128, Code 39, Code 93, Codabar, ITF, Telepen and the GS1 DataBar family, from PNG, JPEG, WebP and GIF files. The [QR code scanner Docker guide](https://qrcode-ai.com/en-US/qr-code-scanner/docker) and the [barcode scanner Docker guide](https://qrcode-ai.com/en-US/barcode-scanner/docker) explain each step.

## Scan or make a code without Docker

Open an image in the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner), or scan by hand with the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app).

To test with a value you know, make a [QR code for a link](https://qrcode-ai.com/en-US/qr-code-generator/link) or a [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128), then compare the report with the value you encoded. The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) also makes codes for Wi-Fi, contacts and files, and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) makes EAN and UPC. All of them are made by [QR Code AI](https://qrcode-ai.com/en-US).
