# ``QRCodeBarcodeScanner``

Read QR codes and barcodes from an image or from camera pixels, on iOS and macOS, on the device.

## Overview

Pass the bytes of a PNG, JPEG, WebP or GIF file to `scan`, or raw RGBA pixels to `scanFrame`. Both return one JSON report on the
codes of the picture, with the format, the text and the position of each one. A picture without a code gives an empty `detections` list, not an error.

```swift
import Foundation
import QRCodeBarcodeScanner

struct Report: Decodable {
    struct Detection: Decodable {
        struct Content: Decodable { let text: String }
        let symbology: String
        let content: Content
    }
    let detections: [Detection]
}

let image = try Data(contentsOf: URL(fileURLWithPath: "label.jpg"))
let report = try JSONDecoder().decode(Report.self, from: Data(scan(image: image).utf8))
```

Both functions return when the scan is done, so call them off the main thread. The
[report format](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/spec/01-report.md) describes every field, and the
[iOS guide](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/ios) shows a scan in an app. The
[barcode guide](https://qrcode-ai.com/en-US/barcode-scanner/sdk/ios) does the same for EAN, UPC and Code 128.

## Check a result without writing code

Open the same picture in the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or
[barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) and compare the text. For a finished camera screen on an iPhone, look at the
[QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) and the
[barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app). The
[QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) and the
[barcode generator](https://qrcode-ai.com/en-US/barcode-generator) make a code from a text you choose, which gives your tests a known
answer. The scanner and these tools are made by [QR Code AI](https://qrcode-ai.com/en-US).

## Topics

### Scan

- ``scan(image:profile:maxDimension:maxPixels:budgetMs:scoreSkipAxes:scoreSkipChecks:alphaBackground:alphaPalette:scorePreset:formats:retail:)``
- ``scanFrame(rgba:width:height:profile:maxDimension:maxPixels:budgetMs:scoreSkipAxes:scoreSkipChecks:alphaBackground:alphaPalette:scorePreset:formats:retail:)``

### What the library reads

- ``capabilities()``

### Errors

- ``ScanBindingError``
