# Changelog

What each version of the napari plugin `napari-qrcode-barcode-scanner` changed. The dates are those
of the releases on PyPI; the newest entry carries the date it was prepared.

## 0.1.10 (28 December 2026)

- Installs the scanner engine 0.16.0. An EAN-13 or UPC-A barcode now reads in an image cut at its bars. A QR code on a bottle or a bag, or half in the shade, reads more often.
- The `full` profile also reads a QR code with a covered corner, and more small or blurred ones.

## 0.1.9 (26 December 2026)

- Installs the scanner engine 0.15.0. An image layer with several QR codes gives more of them, and fewer barcodes that are not there are drawn.

## 0.1.8 (24 December 2026)

- Installs the scanner engine 0.14.2. It is a security update: a crafted picture could hold a scan or exhaust the memory ([the two advisories](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/security/advisories)).

## 0.1.7 (23 December 2026)

- **File**, **Open Sample** holds two pictures to scan: a parcel with two codes and a market stall with
  five. napari downloads one when you choose it.
- The PyPI page links the guide and this changelog.

## 0.1.6 (22 December 2026)

- Pressing **Run** with no image, on a stack or on another layer the plugin cannot scan now shows one
  warning that says what to do. Before, napari opened an error box whose text looked empty.
- The advice for a stack names the menu that napari has: right-click the layer, then **Split Stack**.
- `scan_layer` still raises the same sentence as a `ValueError` in a script, and now names a layer
  that is not an image, such as a points or a labels layer.
- Installs the engine 0.14.1 instead of 0.14.0.

## 0.1.5 (22 December 2026)

- Labels each outline with the format as people write it and the exact text, such as
  `Code 128: STOCK-4827`.
- Installs the engine 0.14.0.

## 0.1.4 (11 December 2026)

- Installs the engine 0.13.0, the first one published under `MIT AND Apache-2.0`.

## 0.1.3 (5 December 2026)

- Installs the engine 0.12.3.

## 0.1.2 (27 November 2026)

- Installs the engine 0.12.1.

## 0.1.1 (24 November 2026)

- Installs the engine 0.12.0, published under MIT.

## 0.1.0 (22 November 2026)

- First version, on the engine 0.11.0, which keeps the license it shipped with, AGPL-3.0-or-later.
