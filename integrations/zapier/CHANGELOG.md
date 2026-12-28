# Changelog

## 0.1.4 (28 December 2026)

- Runs the published scanner engine 0.16.0. An EAN-13 or UPC-A barcode now reads in a picture cut at its bars.
- A QR code on a bottle or a bag, or half in the shade, reads more often.

## 0.1.3 (26 December 2026)

- Runs the published scanner engine 0.15.0. A picture with several QR codes gives more of them, and fewer
  barcodes that are not there are returned.
- A PDF, a HEIC photo or a web page sent as a picture is named in the error of the step.

## 0.1.2 (24 December 2026)

- Runs the published scanner engine 0.14.2. It is a security update: a crafted picture could hold a scan or exhaust the memory ([the two advisories](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/security/advisories)).

## 0.1.1 (22 December 2026)

- First version for Zapier. The Scan Image action reads every QR code and barcode in an image file
  and returns each decoded text, inside the Zap step.
- The Profile field says when to use each profile: Fast for photos and uploads, Full for an artistic
  or damaged code that Fast does not find, and Frame for the quickest scan.
- Runs the published scanner engine 0.14.1.
