# Scan QR Codes and Barcodes

Check whether a generated image still carries the right link or product number. The scanner reads the pixels locally. It never opens a decoded URL.

[Check QR artwork](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/comfyui) · [Verify product labels](https://qrcode-ai.com/en-US/barcode-scanner/integrations/comfyui) · [Watch the 16-second demo](https://github.com/user-attachments/assets/06a12f66-03ca-4de7-8494-e600f62f4c99)

## Try a label

1. Open the [Sola coffee bag](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/80637cf220679427985faee6cf5bc978e1f8aeaa/docs/assets/brand/comfyui-sola.png) and choose **Download raw file**.
2. Connect **Load Image** to this node. Select the PNG, choose `fast` and set `expected_text` to `STOCK-4827`.
3. Run the workflow. Expect `count = 1` and `matches = true`. Change the last digit to 8 and run again. The barcode still reads, but the comparison fails.

## Check a QR code after editing

Load the [Forma event pass](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/80637cf220679427985faee6cf5bc978e1f8aeaa/docs/assets/brand/comfyui-forma.png) or [Echo record sleeve](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/80637cf220679427985faee6cf5bc978e1f8aeaa/docs/assets/brand/comfyui-echo.png). Clear the SKU and run once. Copy the original URL from `texts` into `expected_text`. Connect the edited image and run again.

- **No detection** — try the original resolution and keep the clear border around the code.
- **Wrong value** — compare the entire decoded text, including capitalization and the last slash of a URL.
- **Batch** — every image must contain the expected value. `count` totals the codes across the batch. Check `report_json` for each image.

Use `frame` for decoding only, `fast` for a quick check or `full` for a detailed QR assessment. A zero time budget leaves the scan unlimited.

## Make another test image

Create a [QR code](https://qrcode-ai.com/en-US/qr-code-generator) or a [barcode](https://qrcode-ai.com/en-US/barcode-generator). To check an exported image in the browser, use the [QR scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner).
