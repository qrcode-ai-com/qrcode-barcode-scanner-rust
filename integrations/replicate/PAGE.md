# QR code and barcode scanner

Send an image and get back the QR codes and barcodes in it: the format, the text, the raw bytes and the position of each code, as JSON.

![A market table seen from above, and the five codes the scanner read in it](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-light.jpg)

The example on this page is [a sample picture of a market table](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg). The report has five detections:

| `symbology` | `content.text` |
|---|---|
| `qr_code` | `https://qrcode-ai.com` |
| `data_matrix` | `CRATE-07` |
| `aztec` | `PAID 14.50` |
| `ean13` | `2400612002405` |
| `code128` | `48120612` |

## Inputs

- `image`: a PNG, JPEG, WebP or GIF file of at most 8 MiB and 4,096 pixels per side.
- `profile`: `fast` (the default) suits photos and uploads. `full` searches longer and is the one for artistic QR codes. `frame` only reads the codes and gives no quality score.
- `budget_ms`: a time limit from 0 to 60,000 milliseconds. 0, the default, sets no limit.

An image without a code gives an empty `detections` list. A file that is not an image fails with the error `QRS-001`.

## What it reads

QR Code, Micro QR, rMQR, Data Matrix, Aztec, PDF417, MaxiCode, EAN-13, EAN-8, UPC-A, UPC-E, Code 128, Code 39, Code 93, Codabar, ITF, Telepen, GS1 DataBar, GS1 DataBar Expanded and GS1 DataBar Limited.

## Your images are uploaded to Replicate

This model runs on Replicate's servers, so each image you send is uploaded there. Replicate keeps predictions under its [data retention rules](https://replicate.com/docs/topics/predictions/data-retention). Send only images you may share with Replicate. The model never opens the link a code contains.

To keep your images on your own machine, run the same scanner with `pip install qrcode-barcode-scanner`. The [QR code scanner Python guide](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/python) and the [barcode scanner Python guide](https://qrcode-ai.com/en-US/barcode-scanner/sdk/python) show the first scan.

## Scan or make a code without code

Open an image in the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner), or scan by hand with the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app).

To test the model with a value you know, make a [QR code for a link](https://qrcode-ai.com/en-US/qr-code-generator/link) or a [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128), then compare `content.text` with the value you encoded. The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) also makes codes for Wi-Fi, contacts and files, and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) makes EAN and UPC.

## Source and licence

The model runs QR Code & Barcode Scanner 0.15.0, open source from [QR Code AI](https://qrcode-ai.com/en-US):

- [the scanner engine, version 0.15.0](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/v0.15.0), also on [PyPI](https://pypi.org/project/qrcode-barcode-scanner/0.15.0/);
- [this version of the model](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/<commit>/integrations/replicate).

The model's own source is MIT. The engine package inside it is `MIT AND Apache-2.0 AND ISC`; the [licence notes](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/replicate/LICENSE-NOTES.md) name each part. Questions and bugs: [GitHub issues](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues).
