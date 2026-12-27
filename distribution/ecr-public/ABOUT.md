# QR Code AI Scanner for Docker

A workshop pass can scan perfectly and still send guests to last year's guide. With **QR Code AI**, you can check the QR destination and the Code 128 badge ID against the same image before printing a batch.

**Have a file?** Save one of the sample PNGs below. In the [online QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner), select **Upload image** and **Choose an image**. Check the address under **Decoded content**. Choose **Scan another code** to test a second file.

**Holding a printed pass?** Open the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) page for iPhone and Android. On your phone, frame the QR code and check the destination before opening it. Then scan the ID with the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) and compare it with the guest list.

**Checking a batch?** Follow the Docker walkthrough in **Usage**. One run reads both codes from a single file and returns their text, formats and positions in JSON. Repeat the check for each file in your print workflow.

## Read a server tag

![QR Code AI reads a guide URL and EDGE-042 from a rack-mounted server](https://cdn.jsdelivr.net/gh/qrcode-ai-com/.github@f6cc94d2a3c06eb8e4627aec90a436369d8434de/profile/assets/ecr-public/rack.gif)

[Save the server tag PNG](https://cdn.jsdelivr.net/gh/qrcode-ai-com/.github@f6cc94d2a3c06eb8e4627aec90a436369d8434de/profile/assets/ecr-public/rack.png). The QR code leads to the [Docker guide for barcode scanning](https://qrcode-ai.com/en-US/barcode-scanner/docker). The Code 128 identifies one machine, `EDGE-042`. Two servers can share a setup guide and still need different inventory records.

Keep the entire ID. If you export the numeric part to a spreadsheet, store `042` as text. Rebuilding the ID from the number `42` gives you the wrong machine key. Step 5 in **Usage** checks both strings exactly.

## One image, two results

![QR Code AI reads the guide URL and LAB-007 from an orange workshop pass](https://cdn.jsdelivr.net/gh/qrcode-ai-com/.github@f6cc94d2a3c06eb8e4627aec90a436369d8434de/profile/assets/ecr-public/workshop.gif)

[Download the workshop pass](https://cdn.jsdelivr.net/gh/qrcode-ai-com/.github@f6cc94d2a3c06eb8e4627aec90a436369d8434de/profile/assets/ecr-public/workshop.png) and follow steps 1–3 in **Usage**. The QR code should point to the [Docker guide for QR code scanning](https://qrcode-ai.com/en-US/qr-code-scanner/docker). Match each value by format because the order of the two detections can change.

| Symbol | Expected text | What to check |
| --- | --- | --- |
| QR code | `https://qrcode-ai.com/en-US/qr-code-scanner/docker` | The host, language and page all match the approved guide. |
| Code 128 | `LAB-007` | The ID matches the badge record. |

**Try a deliberate mismatch.** Change only the expected ID to `LAB-008` in the test. The image still scans and the URL still matches, but the check fails. That is the error a check for “two codes found” would miss.

## Check a print run

![A kraft parcel carries a QR code and the Code 128 stock number STOCK-4827](https://cdn.jsdelivr.net/gh/qrcode-ai-com/.github@f6cc94d2a3c06eb8e4627aec90a436369d8434de/profile/assets/ecr-public/parcel-scan.gif)

[Save the shipping label PNG](https://cdn.jsdelivr.net/gh/qrcode-ai-com/.github@f6cc94d2a3c06eb8e4627aec90a436369d8434de/profile/assets/ecr-public/parcel.png) and upload it to the [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner). Look for **Code 128** and `STOCK-4827`. Look at the end of the QR address. The parcel should open `/en-US/qr-code-scanner`. The workshop pass adds `/docker`. Step 4 in **Usage** catches a mix-up even if the stock number is correct.

Before approving a batch, scan the exported artwork and a photo of the actual print at its intended size. If only the photo fails, move glare off the label and check whether a fold cuts through the bars. If the reader warns that a code is small, move closer while keeping its entire blank border in view.

## See the command at work

The image runs `qrscan`, the command line reader. This film shows it on Linux, installed with Snap instead of Docker: one command reads the five codes of a market table, in 32 seconds. [Watch it on YouTube](https://www.youtube.com/watch?v=xjEwnzV0dQE), with captions in 40 languages.

[![Film: qrscan reads the QR code, the two barcodes, the Data Matrix and the Aztec code of a market table with one command](https://cdn.jsdelivr.net/gh/qrcode-ai-com/qrcode-barcode-scanner-rust@2882a577b5848e0060a23082f90a12cd4a65cedd/docs/assets/films/qrscan.jpg)](https://www.youtube.com/watch?v=xjEwnzV0dQE)

## Design your own label

| [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) | [Barcode generator](https://qrcode-ai.com/en-US/barcode-generator) |
| --- | --- |
| ![QR Code AI shows logo, shape and color choices for a QR code](https://cdn.jsdelivr.net/gh/qrcode-ai-com/.github@f6cc94d2a3c06eb8e4627aec90a436369d8434de/profile/assets/create-qr-code-light.gif) | ![QR Code AI previews barcode formats, spacing and color choices](https://cdn.jsdelivr.net/gh/qrcode-ai-com/.github@f6cc94d2a3c06eb8e4627aec90a436369d8434de/profile/assets/create-barcode-light.gif) |
| Enter the full URL, including the language. Scan it again after adding a logo. | Choose Code 128 and enter `LAB-007`. Keep both ends of the bars clear. |

The animations show the design controls. Use the PNGs above for scan tests. When you print your own label, save the approved URL and ID separately so you can compare them with the scan.

## Try all three examples without Docker

Open the [Scan Lab guide on GitHub](https://github.com/qrcode-ai-com/.github/tree/f6cc94d2a3c06eb8e4627aec90a436369d8434de/profile/assets/ecr-public). Under **Try it on your device**, select **Download QR Code AI Scan Lab**. Extract the ZIP, open **index.html** and select **Scan this image**. Tap a numbered frame to inspect a code, try **Use my image** with a different label or save the JSON.

Scan Lab runs version 0.14.0 in your browser. Its optional Docker examples use GitHub Container Registry. For Amazon ECR Public, use the commands in **Usage**. Both registries serve the same Docker image, digest for digest. Compare decoded text and formats across the browser and Docker runs. Timing and scores can vary.

The scanner, the generators and the phone app are made by [QR Code AI](https://qrcode-ai.com/en-US).
