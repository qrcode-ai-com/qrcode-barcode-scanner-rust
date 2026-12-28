# Changelog

## 0.1

- Scanner engine 0.16.0. An EAN-13 or UPC-A barcode now reads in a picture cut at its bars. A QR code on a bottle or a bag, or half in the shade, reads more often. The `full` profile also reads a QR code with a covered corner, and more small or blurred ones. So a row can hold a code where it held none. `versions.pipeline` in the report is now 7, and `engines` says `qr_grid` where it said `rqrr`.

- The page links to ten ready-made tasks: five uses, and one task in French, German, Spanish, Portuguese and Japanese. The Actor does not change.

- The page shows a film of 32 seconds: the same engine reads five codes in one photo. The Actor does not change.

- Scanner engine 0.15.0. A picture with several QR codes gives more of them, so a row can hold more codes than before, and fewer barcodes that are not there. A PDF, a HEIC photo or a web page behind an image address is named in `error`. `versions.pipeline` in the report is now 6.

- Scanner engine 0.14.2. It is a security update: a crafted picture could hold a scan or exhaust the memory ([the two advisories](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/security/advisories)).

- The engine moves from 0.14.0 to 0.14.1. The readings and the shape of the rows do not change.

- Added the Orbit example, a second scannable mobile card and two illustrated guides. The engine and permissions are unchanged.

- First version: read every QR code and barcode in images given by URL or uploaded to a key-value store, with the engine 0.14.0, published under MIT AND Apache-2.0. One dataset item per image, with the decoded texts, each code's format and the engine's full report. Fast, frame and full profiles, and a time budget per image.
