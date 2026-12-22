# QR Code & Barcode Scanner

Version 0.1.10 replaces 0.1.9, which Adobe reviewed on 22 December 2026 and returned with seven requests. It is not submitted yet, and no version is public. This folder holds its exact source: the build gives the ZIP to submit, byte for byte. Once it is submitted, do not change that ZIP or submit another one before Adobe answers.

QR Code AI is the publisher. Adobe does not accept an ampersand in the title. Use the accepted 23-character title in the listing and keep the full name in the panel. The [manifest reference](https://developer.adobe.com/express/add-ons/docs/references/manifest/) defines the optional name as a development label. This package omits it.

| Field | Limit | Value |
| --- | --- | --- |
| Add-on name | 25 | `QR Code Barcode Scanner` |
| Summary | 50 | `Check QR codes and barcodes before you print` |
| Keywords | 100 | `QR code scanner, QR code reader, barcode scanner, barcode reader, Data Matrix, Code 128, EAN-13, UPC` |
| Publisher | | QR Code AI |
| Price | | Free |
| Panel languages | | 43 bundled dictionaries covering 51 regional settings with automatic host detection |
| Support | | contact@qrcode-ai.com |
| Help | | https://qrcode-ai-com.github.io/support/#adobe-express |
| Privacy | | https://qrcode-ai-com.github.io/privacy/#adobe-express |
| Terms | | https://qrcode-ai-com.github.io/terms/#adobe |

**Full description** (968 characters)

```text
Check what a QR code or barcode says before you print a poster, menu or label.

Scan the current page, the first 20 pages of your design, or an image file (PNG, JPG, JPEG, WebP or GIF, up to 32 MB). Each code appears with its format and decoded text.

- Paste the link or product number you expect. Each code then shows Matches or Differs, compared character by character.
- Copy a decoded value, or click a web address to open it in a new tab.
- Choose Full to find the most codes, Fast for clear codes, or Frame for one quick pass over large, sharp codes.
- Follow the progress of a scan and cancel it.

The add-on reads 20 formats, including QR Code, Data Matrix, PDF417, Code 128, EAN-13 and UPC-A.

Scanning runs in your browser. The add-on does not upload your pages or files, and needs no separate account.

Need to replace a code?
QR code generator: https://qrcode-ai.com/en-US/qr-code-generator
Barcode generator: https://qrcode-ai.com/en-US/barcode-generator
```

**Release notes** (510 characters)

```text
- Cancel a scan with the Cancel button or the Escape key.
- Follow the progress of a scan, page by page for a whole design.
- Click a decoded web address to open it in a new tab.
- Copy a decoded value with its Copy button. The rest of the panel can no longer be copied to the canvas.
- Close any message, or clear all the results.
- See the supported formats and the maximum file size before you choose a file.
- Read what Full, Fast and Frame do and compare them. Each result shows its profile and scan time.
```

## Package

| Field | Value |
| --- | --- |
| File | `build/qrcode-barcode-scanner-adobe-express-0.1.10.zip` |
| Size | 3,600,209 bytes |
| SHA-256 | `5f0ed21fbe00a26d18bfe85d024ec52563d10ee531ee62c5d565e02634b70b3f` |

See [build instructions](README.md) and [licenses](LICENSE-NOTES.md). The open-source scanner uses engine 0.14.1, reads preview renditions and requires no separate account. It uses no generative AI.

## Artwork and review

Run `npm run listing` to export both brand images and two 1360 × 800 captures from Adobe Express. The first shows the Alta Mar poster and its sample URL. The second shows the Melo citrus label and its Code 128 value. Both images are tested against the packaged worker in Full, Fast and Frame.

Both captures show the panel of build 0.1.8, which has no Copy button, link, file limits or profile description. Take them again in Adobe Express with 0.1.10 before submitting: Adobe asks for pictures of the interface as it is. Pictures from the test page do not go to the store.

The public description is in US English. Adobe lists the supported panel languages separately. The panel withholds tool links for bn-IN, cy-GB and fil-PH until matching pages are verified.
