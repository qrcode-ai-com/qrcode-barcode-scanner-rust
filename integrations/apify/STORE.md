## What does QR Code & Barcode Scanner do?

Read the URL on an event pass and the stock ID on its parcel in a single picture. QR Code AI returns **one dataset row per image**, even when the image contains several codes. The Actor reads the text without opening the decoded link.

[![QR Code AI on Apify scans the Orbit badge and shipping label, then displays two readings in a single row](https://cdn.jsdelivr.net/gh/qrcode-ai-com/.github@9c2c45c33c02a488ea424c4e434103e9e777a344/profile/assets/apify-qr-barcode-scan.gif)](https://cdn.jsdelivr.net/gh/qrcode-ai-com/.github@9c2c45c33c02a488ea424c4e434103e9e777a344/profile/assets/orbit-labels.jpg)

[Open the full-size Orbit picture](https://cdn.jsdelivr.net/gh/qrcode-ai-com/.github@9c2c45c33c02a488ea424c4e434103e9e777a344/profile/assets/orbit-labels.jpg) · [Check the QR workflow](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/apify) · [Check the barcode workflow](https://qrcode-ai.com/en-US/barcode-scanner/integrations/apify)

## How to scan images

![Three steps on Apify. Paste the picture URL, start the Fast scan and open the output dataset.](https://cdn.jsdelivr.net/gh/qrcode-ai-com/.github@9c2c45c33c02a488ea424c4e434103e9e777a344/profile/assets/apify-image-to-dataset.gif)

1. **Input** · Keep the Orbit example in **Image URLs**. If you have saved input from a previous run, replace it with the JSON below.
2. **Start** · Choose **Fast**. When the run finishes, open **Output** and switch to the JSON view.
3. **Check** · Find the two entries under `codes`. Compare each value by format, including letter case and hyphens.

| Printed object | Format | Expected reading |
| --- | --- | --- |
| Orbit pass | QR Code | [Apify QR guide](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/apify) |
| Crew kit | Code 128 | `STOCK-4827` |

## Start from a ready-made task

Each task holds its sample pictures and its settings. Open one, run it as it is, then put your own images in it.

| Task | Sample |
| --- | --- |
| [Scan a QR code from an image or a list of image URLs](https://apify.com/qrcode-ai-com/qrcode-barcode-scanner/examples/scan-qr-code-from-image) | QR codes of a café card, a concert poster and a museum sign |
| [Read EAN and UPC barcodes from product images](https://apify.com/qrcode-ai-com/qrcode-barcode-scanner/examples/read-barcode-from-image) | EAN-13 of a drink and UPC-A of a gift card |
| [Data Matrix scanner for photos of small labels](https://apify.com/qrcode-ai-com/qrcode-barcode-scanner/examples/data-matrix-scanner) | Data Matrix of a skincare box and a notebook label |
| [Read Aztec codes on tickets and boarding passes](https://apify.com/qrcode-ai-com/qrcode-barcode-scanner/examples/aztec-code-reader) | Aztec code of a boarding pass, and a market receipt |
| [Batch barcode scanner for carton and stock labels](https://apify.com/qrcode-ai-com/qrcode-barcode-scanner/examples/batch-barcode-scanner) | GS1-128 of a carton, and a box with two codes |

In your language: [Scanner un QR code sur une photo ou une image](https://apify.com/qrcode-ai-com/qrcode-barcode-scanner/examples/scanner-qr-code-photo) · [QR-Code von einem Bild scannen und auslesen](https://apify.com/qrcode-ai-com/qrcode-barcode-scanner/examples/qr-code-von-bild-scannen) · [Leer un código QR de una imagen](https://apify.com/qrcode-ai-com/qrcode-barcode-scanner/examples/leer-qr-de-imagen) · [Ler QR Code de imagem](https://apify.com/qrcode-ai-com/qrcode-barcode-scanner/examples/ler-qr-code-de-imagem) · [画像からQRコードを読み取る](https://apify.com/qrcode-ai-com/qrcode-barcode-scanner/examples/qr-code-image-yomitori)

## See the scanner at work

The Actor runs the same engine as the `qrscan` command. This film shows that command on Linux, reading a photo with five codes. It lasts 32 seconds and has captions in 40 languages.

https://www.youtube.com/watch?v=xjEwnzV0dQE

## Input

Copy this public example into the JSON editor. It needs no private store access.

```json
{
  "imageUrls": ["https://cdn.jsdelivr.net/gh/qrcode-ai-com/.github@9c2c45c33c02a488ea424c4e434103e9e777a344/profile/assets/orbit-labels.jpg"],
  "profile": "fast",
  "budgetMs": 0
}
```

**Try your own photo.** Add addresses to `imageUrls` or upload files to **Image files** (`imageFiles`). For private uploads, choose the matching store in **Private image stores** (`imageStores`). The run can read every record in a selected store. Use a dedicated store and keep permissions limited.

| Profile | Best for | Quality score |
| --- | --- | --- |
| `fast` | Uploaded photos and label batches | Reduced |
| `frame` | A still frame from a camera | None |
| `full` | Stylized QR codes and difficult prints | Full |

## Output

Here is the Orbit result with the engine report shortened. Export JSON to keep the original detections, geometry and trace.

```json
{
  "source": "https://cdn.jsdelivr.net/gh/qrcode-ai-com/.github@9c2c45c33c02a488ea424c4e434103e9e777a344/profile/assets/orbit-labels.jpg",
  "input": "imageUrls",
  "ok": true,
  "count": 2,
  "texts": ["https://qrcode-ai.com/en-US/qr-code-scanner/integrations/apify", "STOCK-4827"],
  "codes": [
    {"symbology": "qr_code", "text": "https://qrcode-ai.com/en-US/qr-code-scanner/integrations/apify"},
    {"symbology": "code128", "text": "STOCK-4827"}
  ],
  "complete": true,
  "error": null,
  "report": {"trace": {"budget_exhausted": false}}
}
```

Before printing a batch, filter for `ok: true` and `complete: true`, then compare each decoded value with your campaign URL or inventory list. An old campaign link can be perfectly readable and still lead to the wrong page.

## Try a second image or scan on your phone

[![Miro café card beside a latte. Scan the teal QR code or tap the image to open the QR Code AI mobile scanner page.](https://cdn.jsdelivr.net/gh/qrcode-ai-com/.github@9c2c45c33c02a488ea424c4e434103e9e777a344/profile/assets/apify-miro-mobile.jpg)](https://qrcode-ai.com/en-US/qr-code-scanner/app)

**In Apify** · Add the [Miro card picture](https://cdn.jsdelivr.net/gh/qrcode-ai-com/.github@9c2c45c33c02a488ea424c4e434103e9e777a344/profile/assets/apify-miro-mobile.jpg) as a second URL. Expect **two rows and three codes** in total. The card returns the QR Code AI mobile app page.

**On paper** · Scan the card from another screen, or open the [QR Code AI mobile scanner for iPhone and Android](https://qrcode-ai.com/en-US/qr-code-scanner/app) on this device. For parcel labels, see the [mobile barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner/app).

## Build a test batch

| Goal | Create a sample | Check one file before the batch |
| --- | --- | --- |
| Campaign | Use the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) to [encode a URL](https://qrcode-ai.com/en-US/qr-code-generator/link). | Upload it to the [online QR scanner](https://qrcode-ai.com/en-US/qr-code-scanner). Check the complete URL. |
| Inventory | Use the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) to [make a Code 128 label](https://qrcode-ai.com/en-US/barcode-generator/code-128). | Read it with the [online barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner). Keep leading zeros. |

Both sample QR codes were rendered with QR Code AI’s Rust generator and checked with its scanner. The badge links to the guide and the café card links to the mobile app page.

## Formats and limits

- **Images** · PNG, JPEG, WebP and GIF. Convert PDF pages to images first.
- **QR and 2D** · QR Code, Micro QR, rMQR, Data Matrix, Aztec, PDF417 and MaxiCode.
- **Retail and linear** · EAN-13, EAN-8, UPC-A, UPC-E, Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded and Telepen.
- **Limits** · 8 MiB per image, up to 4,096 pixels per side and 16 million pixels in total. Downloads allow 30 seconds and up to five redirects. Set `budgetMs` from 0 to 60,000 per image. Zero disables the scan time budget.

## How much does it cost?

There is no additional Actor fee. Apify charges for platform usage. Images are processed one at a time. Start with one photo and check the run cost before sending a batch.

## FAQ

### Why did the run succeed with a failed row?

The Actor continues after a bad file. Look at `error` on each row. For HTTP 403 on a private upload, check the selected store. For an incomplete scan, increase the time budget or try Full.

### Why are the texts empty?

If `ok` and `complete` are true and `count` is zero, the scanner finished without decoding a code. Try the original image with the entire label and its blank border in view.

### Where are my images and results?

The engine runs inside the Actor container. Uploaded files live in your Apify key-value store. Source addresses and decoded text can appear in the dataset. Review sharing settings before exporting or sharing a run.

### Can I test the scanner outside Apify?

Try the [browser demo](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/) or inspect the [open-source scanner and Actor](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust). The Actor uses the MIT license. Engine 0.15.0 ships under MIT AND Apache-2.0 AND ISC with its license texts and notices. The Actor, the scanners and the generators are made by [QR Code AI](https://qrcode-ai.com/en-US).
