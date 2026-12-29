# Scan a label with Docker

Run QR Code AI on a saved image, then use the JSON output to decide whether a label is ready to print. The container reads one file, prints a report and exits. It does not start a web server or open the links it finds.

Use Linux containers on AMD64 or ARM64. Keep the same Bash or Zsh session open throughout. You need Docker and `curl` for the examples, plus `jq` for the comparisons. The initial pull and sample downloads need internet access. Use an empty working directory so the examples can write their PNG and JSON files safely. Each scan runs offline with a read-only input file.

## 1. Choose the image

Use the published 0.16.0 release for this walkthrough. Docker selects the image for your Linux architecture.

```sh
image=public.ecr.aws/w6p7l2o2/qrcode-barcode-scanner:0.16.0
```

Pull it once and check the CLI version. For repeatable builds, keep the digest printed by Docker with your test results.

```sh
docker pull "$image"
docker run --rm --network none "$image" --version
```

The version should read `qrscan 0.16.0`. To repeat the exact release in CI, set `image` to the following multi-architecture reference before pulling it. Both architectures use this same reference.

`public.ecr.aws/w6p7l2o2/qrcode-barcode-scanner@sha256:f6e9155492fbd6f49270aeaa822ab763c56ab4469b2b00e5ffa45c744847619a`

Run `docker run --rm --network none "$image" --help` to see available options.

## 2. Scan the sample

The Docker image contains the scanner. The PNG below is the workshop pass it will read. Use a directory with no commas in its path so Docker can parse the mount. The command downloads the PNG, mounts only that file and saves the full report on your computer.

```sh
curl -fsSL -o label.png \
  https://cdn.jsdelivr.net/gh/qrcode-ai-com/.github@f6cc94d2a3c06eb8e4627aec90a436369d8434de/profile/assets/ecr-public/workshop.png &&
docker run --rm --network none --read-only --cap-drop ALL \
  --mount type=bind,src="$PWD/label.png",dst=/label.png,readonly \
  "$image" /label.png > report.json &&
cat report.json
```

To see a compact list of formats and values, run the following command. Keep the full report if you need the detected corners.

```sh
jq -ac '.detections[] | [.symbology, .content.text]' report.json
```

The two lines below can appear in either order. The same data is available in the JSON under `detections`. Keep the ID as a string so leading zeros survive export. `jq -a` escapes what the text of a code could send to your terminal.

```text
["code128","LAB-007"]
["qr_code","https://qrcode-ai.com/en-US/qr-code-scanner/docker"]
```

## 3. Check both values in CI

The assertion below exits successfully only when the workshop pass returns the two expected pairs. A missing, duplicated or changed value fails the check. Their order does not matter.

```sh
jq -e '
  [.detections[] | [.symbology, .content.text]] | sort ==
  [["code128", "LAB-007"], ["qr_code", "https://qrcode-ai.com/en-US/qr-code-scanner/docker"]]
' report.json
```

A match prints `true` and returns exit status `0`. To see what your pipeline would catch, change just the expected pass ID to `LAB-008`. The same report should now produce `false` and exit status `1`. Restore the original value before saving the test.

## 4. Scan a shipping label

Save the [shipping label](https://cdn.jsdelivr.net/gh/qrcode-ai-com/.github@f6cc94d2a3c06eb8e4627aec90a436369d8434de/profile/assets/ecr-public/parcel.png) as `parcel.png` in your working directory. Run this command first with the supplied file. Expect the stock number `STOCK-4827` and the scanner URL ending in `/en-US/qr-code-scanner`.

```sh
docker run --rm --network none --read-only --cap-drop ALL \
  --mount type=bind,src="$PWD/parcel.png",dst=/parcel.png,readonly \
  "$image" /parcel.png > parcel-report.json &&
jq -ac '.detections[] | [.symbology, .content.text]' parcel-report.json
```

Treat decoded URLs as text. Compare them without opening them automatically.

### Check the shipping label

With the supplied parcel image, verify the two values in the report from step 4.

```sh
jq -e '
  [.detections[] | [.symbology, .content.text]] | sort ==
  [["code128", "STOCK-4827"], ["qr_code", "https://qrcode-ai.com/en-US/qr-code-scanner"]]
' parcel-report.json
```

A passing check prints `true`. Try replacing `STOCK-4827` with `STOCK-4828` in the assertion. The same input should now fail.

![The scan report confirms both values](https://cdn.jsdelivr.net/gh/qrcode-ai-com/.github@f6cc94d2a3c06eb8e4627aec90a436369d8434de/profile/assets/ecr-public/check-results.gif)

## 5. Check a server tag

The workshop pass and the server tag each carry two codes. The server tag should point to the **barcode** guide. This check catches a swapped QR code even when the inventory ID is correct.

```sh
curl -fsSL -o rack.png \
  https://cdn.jsdelivr.net/gh/qrcode-ai-com/.github@f6cc94d2a3c06eb8e4627aec90a436369d8434de/profile/assets/ecr-public/rack.png &&
docker run --rm --network none --read-only --cap-drop ALL \
  --mount type=bind,src="$PWD/rack.png",dst=/rack.png,readonly \
  "$image" /rack.png > rack-report.json &&
jq -e '
  [.detections[] | [.symbology, .content.text]] | sort ==
  [["code128", "EDGE-042"], ["qr_code", "https://qrcode-ai.com/en-US/barcode-scanner/docker"]]
' rack-report.json
```

## Read the exit code

| Exit code | Meaning |
| --- | --- |
| 0 | At least one code was read. |
| 1 | The image is valid and holds no code. The report is still written and `detections` is empty. |
| 2 | The image could not be read, or an option is wrong. The reason is on the error output, for example `[QRS-001]` for a file that is not a PNG, JPEG, WebP or GIF image. |

`docker run` returns the same code, so a CI step stops by itself when a label does not scan.

## Test your own artwork

In a separate folder, create a [QR code for a URL](https://qrcode-ai.com/en-US/qr-code-generator/link) with your intended language path and add a stock ID with the [Code 128 generator](https://qrcode-ai.com/en-US/barcode-generator/code-128). Try `000742` to check that your workflow preserves leading zeros.

Save the finished label as `parcel.png`. In that folder, repeat step 4 with the same Docker image. Set the two expected strings in the assertion from your approved records before comparing them with the report. Copying them from the scan would let a misprint pass.

Before the full print run, read one printed copy with a phone. The free [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) shows the address, and the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) shows the stock ID. A colleague without Docker can drop the same PNG on the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner). For a Wi-Fi code or an EAN-13, start from the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) of [QR Code AI](https://qrcode-ai.com/en-US).

The guides for [QR codes in Docker](https://qrcode-ai.com/en-US/qr-code-scanner/docker) and [barcodes in Docker](https://qrcode-ai.com/en-US/barcode-scanner/docker) take you through the container step by step.

## How to act on a failed check

| Observation | What to inspect first |
| --- | --- |
| The ID matches but the URL differs | Compare the host, the full locale and the last path segment. Look for an old QR layer in the design file. |
| The link matches but the ID differs | Check the source column used for the print run. An ID such as `007` can become `7` in a spreadsheet. |
| The export passes but a phone photo fails | Photograph the whole label straight on, without glare. If a code is small, move closer and leave blank space around it. |
| An extra code appears | Check for a second product or another label in the frame before changing the expected list. |

## Troubleshooting

- **File access denied.** The scanner runs as a non-root user. For the supplied samples only, check that the mounted PNG can be read by that user. Keep private files restricted. The input mount is read-only.
- **Only one value in the terminal.** Inspect the original JSON with `jq '.detections | length' report.json`. The example expects two entries. Check the input before filtering by format.
- **Missing code.** Check the symbol’s clear margin and inspect `trace.budget_exhausted`. Repeat with a sharp export before changing the design.
- **Unexpected results.** Include the image digest, architecture and a non-sensitive sample when [reporting an issue](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues).

Use the [qrscan command reference](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/api/cli.mdx) to compare scan profiles. Check the [Docker 0.16.0 build recipe](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/distribution/docker/v0.16.0) for image contents and licenses.
