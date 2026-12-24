# Scan QR Codes and Barcodes

Reads every QR code and barcode of an image, and says whether it holds the text you expect. The scan runs on your own machine. The node never opens a decoded address.

## Check a product label

1. Save the [coffee bag picture](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/80637cf220679427985faee6cf5bc978e1f8aeaa/docs/assets/brand/comfyui-sola.png) with **Download raw file** and choose it in **Load Image**.
2. Connect **Load Image** to this node. Keep the profile `fast` and set `expected_text` to `STOCK-4827`.
3. Run. The node shows `image 1: 1 found: code128 'STOCK-4827'`, then `expected 'STOCK-4827': found`.

Change the last digit to 8 and run again. The barcode still reads, but the expected text is not found. The [barcode guide for ComfyUI](https://qrcode-ai.com/en-US/barcode-scanner/integrations/comfyui) shows how to compare a product number, leading zeros included.

## Check a QR code after an edit

1. Load the [event pass](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/80637cf220679427985faee6cf5bc978e1f8aeaa/docs/assets/brand/comfyui-forma.png) or the [record sleeve](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/80637cf220679427985faee6cf5bc978e1f8aeaa/docs/assets/brand/comfyui-echo.png) and leave `expected_text` empty.
2. Run, then copy the address from `texts` into `expected_text`.
3. Connect the edited image and run again. Use the profile `full` for artistic QR codes.

The [QR code guide for ComfyUI](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/comfyui) shows the same check on a generated image, and the [16-second demo](https://github.com/user-attachments/assets/06a12f66-03ca-4de7-8494-e600f62f4c99) shows it in motion.

## When the result surprises you

- **No code found**: try the original size, and keep the clear border around the code.
- **Another text**: compare every character, capitals and the last slash of an address included.
- **A batch**: every image must hold the expected text. `count` adds up the codes of all images, and `report_json` has one report for each image.
- **Profiles**: `fast` for most images, `full` for artistic QR codes, `frame` to decode only. A `budget_ms` of 0 means no time limit.

## Make a test image

The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) and the [link to QR code page](https://qrcode-ai.com/en-US/qr-code-generator/link) make a code whose text you know. For labels, use the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) or its [Code 128 page](https://qrcode-ai.com/en-US/barcode-generator/code-128).

To check an exported picture outside ComfyUI, use the [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or the [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) in the browser. On a phone, the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) and the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) work offline. The node and these tools are made by [QR Code AI](https://qrcode-ai.com/en-US).
