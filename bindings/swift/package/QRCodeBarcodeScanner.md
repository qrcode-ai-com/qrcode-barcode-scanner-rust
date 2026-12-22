# ``QRCodeBarcodeScanner``

Read QR codes and barcodes from an image or from camera pixels, on iOS and macOS, on the device.

## Overview

Pass the bytes of a PNG, JPEG, WebP or GIF file to `scan`, or raw RGBA pixels to `scanFrame`. Both return one JSON report with every
code of the picture: its format, its text and its position. A picture without a code gives an empty `detections` list, not an error.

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

let image = try Data(contentsOf: URL(fileURLWithPath: "label.png"))
let report = try JSONDecoder().decode(Report.self, from: Data(scan(image: image).utf8))
```

Both functions return when the scan is done, so call them off the main thread. The
[report format](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/spec/01-report.md) describes every field, and the
[iOS guide](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/ios) shows a scan in an app.

## Topics

### Scan

- ``scan(image:profile:maxDimension:maxPixels:budgetMs:scoreSkipAxes:scoreSkipChecks:alphaBackground:alphaPalette:scorePreset:formats:retail:)``
- ``scanFrame(rgba:width:height:profile:maxDimension:maxPixels:budgetMs:scoreSkipAxes:scoreSkipChecks:alphaBackground:alphaPalette:scorePreset:formats:retail:)``

### What the library reads

- ``capabilities()``

### Errors

- ``ScanBindingError``
