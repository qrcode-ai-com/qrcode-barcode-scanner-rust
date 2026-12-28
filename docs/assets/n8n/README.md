# Pictures for n8n

The canvases of two workflows, and four pictures for the page of a template that checks a packed order before the parcel is closed.

| Picture | What it shows |
| --- | --- |
| [parcel.jpg](parcel.jpg) | A yellow parcel of winter lemons with a QR code and the barcode STOCK-4827 on its label |
| [what-the-packer-sees.jpg](what-the-packer-sees.jpg) | A yellow parcel with a QR code and a barcode on its label, above two phones: a red page that stops order 1043, and a green page that closes order 1042 |
| [from-a-file-to-the-packing-bench.jpg](from-a-file-to-the-packing-bench.jpg) | A CSV file with five rows of fruit orders, the form that loads it on a phone, the page that says 4 orders loaded, 5 codes to pack, and the parcel to check |
| [what-the-team-receives.jpg](what-the-team-receives.jpg) | Two emails: one names the missing label and the wrong code of order 1043 with the picture of the parcel, the other counts the checks of the day |
| [workflow-light.png](workflow-light.png), [workflow-dark.png](workflow-dark.png) | The workflow of the [n8n node](../../../integrations/n8n/README.md) on its canvas, on a light and on a dark page |
| [packed-order-check.png](packed-order-check.png) | The canvas of the [packed order check](../../../integrations/n8n/template/built-in-nodes/LISTING.md) |

`parcel.jpg` is the sample to send to the template. Its codes are real: the QR code holds `https://qrcode-ai.com`, the Code 128 barcode holds `STOCK-4827`.

The pages and the emails come from n8n running the template. The brand, the orders and the people are invented.

Set the template up with the [n8n guide for QR codes](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/n8n) or the [n8n guide for barcodes](https://qrcode-ai.com/en-US/barcode-scanner/integrations/n8n). To see what a label holds before you write your list of orders, scan it with the [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or the [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner), or on a phone with the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app). To print your own labels, use the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator). The scanner and these pages are made by [QR Code AI](https://qrcode-ai.com/en-US).

A template links a picture by an address that names a commit, so the picture never changes under it:

```text
https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/COMMIT/docs/assets/n8n/parcel.jpg
```
