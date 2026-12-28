# Changelog

## 0.1.10

- Engine 0.16.0. Each hint now names what the picture shows: `reduce_art_texture` comes when a logo, an image or a pattern covers too much of the code, `increase_contrast` when the two tones are close, `enlarge_modules` when the squares are small. The way the score is counted does not change.
- The `full` profile also reads a QR code with a covered corner, and more small or blurred ones.
- The score stays at 60 or under when the light margin around the code is missing: that margin is now measured on more codes.
- `versions.pipeline` in the report is now 7, and `engines` says `qr_grid` where it said `rqrr`.

## 0.1.9

- Engine 0.15.0. The `frame` profile now reads 157 of our 172 artistic test pictures, against 44 before. An image with several QR codes gives more of them with `fast` and `full`.
- Fewer barcodes that are not there are reported. `versions.pipeline` in the report is now 6.

## 0.1.8

- Engine 0.14.2. It is a security update: a crafted picture could hold a scan or exhaust the memory ([the two advisories](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/security/advisories)).

## 0.1.7

- The node now speaks your language. Its name, its inputs and outputs, their tooltips, its help page and the empty result box follow the language of ComfyUI, in Arabic, Brazilian Portuguese, Simplified and Traditional Chinese, French, Hebrew, Italian, Japanese, Korean, Persian, Russian, Spanish and Turkish. German is ready for the day ComfyUI offers it.
- Only the names on the screen change. Saved workflows, the API and the lines of a result stay the same in every language.
- Each help page starts with the photo of a parcel label in its language, and gives the two lines the node must show.
- Engine 0.14.0, as before.

## 0.1.6

- The node now shows its result in the graph: one line for each image, then whether the expected text was found. In earlier versions the outputs were right, but the graph showed nothing after a run.
- A second workflow, **check-a-qr-code**, joins **verify-a-product-label** in the template browser. Both have a picture.
- The template browser no longer lists **scan-mixed-fixture**, a file made for the ComfyUI API that the browser could not open. It is now `api/scan-mixed-fixture.json`.
- Engine 0.14.0, published under `MIT AND Apache-2.0`. It gives up faster on unreadable patterns, and the report says when an EAN or UPC number is reserved for use inside a company or a region, so it is not a product's GTIN.
- Runs on ComfyUI 0.3.75 or later.

## 0.1.5

- In-app help for the node, an example workflow and three sample images. Engine 0.13.0.

## 0.1.4

- Engine 0.13.0, published under `MIT AND Apache-2.0`. Each detection in the report states its ISO/IEC 15424 symbology identifier, and GS1 DataBar Limited is read.

## 0.1.3

- Engine 0.12.3, MIT.

## 0.1.2

- Engine 0.12.1, MIT.

## 0.1.1

- Engine 0.12.0, MIT.

## 0.1.0

- First version: read every QR code and barcode of an image batch, and compare the result with an expected text. Engine 0.11.0, published under AGPL-3.0-or-later.
