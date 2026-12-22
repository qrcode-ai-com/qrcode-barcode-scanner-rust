# QR Code & Barcode Scanner

Version 0.1.9 was submitted to Adobe on 17 December 2026 and is in review. It is not public. This folder holds its exact source: the build gives the submitted ZIP, byte for byte. Do not change that ZIP or submit another one before Adobe answers.

QR Code AI is the publisher. Adobe does not accept an ampersand in the title. Use the accepted 23-character title in the listing and keep the full name in the panel. The [manifest reference](https://developer.adobe.com/express/add-ons/docs/references/manifest/) defines the optional name as a development label. This package omits it.

| Field | Limit | Value |
| --- | --- | --- |
| Add-on name | 25 | `QR Code Barcode Scanner` |
| Summary | 50 | `Check QR codes and barcodes before you print` |
| Keywords | 100 | `QR code reader,barcode scanner,Code 128,EAN-13,Data Matrix` |
| Publisher | | QR Code AI |
| Price | | Free |
| Panel languages | | 43 bundled dictionaries covering 51 regional settings with automatic host detection |
| Support | | contact@qrcode-ai.com |
| Help | | https://qrcode-ai-com.github.io/support/#adobe-express |
| Privacy | | https://qrcode-ai-com.github.io/privacy/#adobe-express |
| Terms | | https://qrcode-ai-com.github.io/terms/#adobe |

**Full description** (874 characters)

```text
Before you print a poster or ship a label, check what the code actually says. Scan the current page, the first 20 pages of your design, or a PNG, JPEG, WebP or GIF file up to 32 MiB.

Paste the intended URL or product number into Expected text. The scanner compares every character, including leading zeros, and shows the format and decoded value. Scanning runs in your browser, never opens links automatically and requires no separate account.

Check a code outside your design
QR reader · https://qrcode-ai.com/en-US/qr-code-scanner
Barcode reader · https://qrcode-ai.com/en-US/barcode-scanner

Create a replacement
QR generator · https://qrcode-ai.com/en-US/qr-code-generator
Barcode generator · https://qrcode-ai.com/en-US/barcode-generator
Website QR · https://qrcode-ai.com/en-US/qr-code-generator/link
Code 128 · https://qrcode-ai.com/en-US/barcode-generator/code-128
```

**Release notes**

> Scan a page, check the first 20 pages or choose an image with scanner 0.14.0. Follow the Adobe Express language or select your region. Your results stay in the panel when you change languages. Six related QR and barcode tools are available in 48 regions.

## Package

| Field | Value |
| --- | --- |
| File | `build/qrcode-barcode-scanner-adobe-express-0.1.9.zip` |
| Size | 3,512,337 bytes |
| SHA-256 | `ce4265c78fb8ec09ed6cea24cb9752b9114e7dd65e93c56c8d8279d8530b40dd` |

See [build instructions](README.md) and [licenses](LICENSE-NOTES.md). The open-source scanner uses engine 0.14.0, reads preview renditions and requires no separate account. It uses no generative AI.

## Next change

Version 0.1.10 names GS1 DataBar Limited in the results. Version 0.1.9 reads this format but shows the technical name `data_bar_limited`, because `src/results.js` has no label for it. Build 0.1.10 after Adobe's answer on 0.1.9, with a unit test that checks a label for every format of the engine.

## Artwork and review

Run `npm run listing` to export both brand images and two 1360 × 800 captures from Express. The first shows the Alta Mar poster and its sample URL. The second shows the Melo citrus label and its Code 128 value. Both images are tested against the packaged worker in Full, Fast and Frame.

The public description is in US English. Adobe lists the supported panel languages separately. The panel withholds tool links for bn-IN, cy-GB and fil-PH until matching pages are verified.
