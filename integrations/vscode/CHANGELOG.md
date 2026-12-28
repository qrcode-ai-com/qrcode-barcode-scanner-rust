# Changelog

## 0.1.11 (28 December 2026)

- Bundles the scanner engine 0.16.0. An EAN-13 or UPC-A barcode now reads in an image cut at its bars, and so
  does a QR code with a covered corner.
- More small and blurred QR codes are found, within the time limit of a scan. Set
  `qrcodeBarcodeScanner.budgetMs` to `0` to scan without a limit.

## 0.1.10 (26 December 2026)

- Bundles the scanner engine 0.15.0. An image with several QR codes gives more of them, and fewer
  barcodes that are not there are listed.
- A PDF, a HEIC photo or a web page saved as `.png` is named in the message, with what to do about it.

## 0.1.9 (24 December 2026)

- Bundles the scanner engine 0.14.2. It is a security update: a crafted picture could hold a scan or exhaust the memory ([the two advisories](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/security/advisories)).

## 0.1.8 (23 December 2026)

- The extension follows the display language of the editor, in the 13 languages of Microsoft's
  language packs: the commands, the settings, the messages, the list and the output.
- A BMP file that the scanner does not read gets advice in a sentence, then the words of the
  decoder.
- When several chosen files are not images, the message names them in the plural.
- The first image to try is now the photo of the parcel, and the page prints its real result.
- The report, the format names, the settings and engine 0.14.1 are unchanged.

## 0.1.7 (23 December 2026)

- The page shows the extension on a photo of a parcel: the right-click menu, then the two codes of
  the label and their exact texts.
- The page and the short description say that it is a QR code reader and a barcode reader.
- The commands, menus, settings and engine 0.14.1 are unchanged.

## 0.1.6 (22 December 2026)

- The output opens on the answer, such as "2 codes found in label.png", then lists each code, the
  scan quality score and the settings. It no longer ends with the raw report, which filled the panel
  and hid the decoded texts.
- The full report is still one choice away: "Copy the engine report as JSON" in the list, and now
  also in the message for an image without a code.
- For a file it cannot read, the message says what is wrong in sentences and gives the error code
  once.
- Bundles the published `@qrcode-ai-com/qrcode-barcode-scanner-wasm` 0.14.1 module instead of
  0.14.0. Its SHA-256 is the one the engine's v0.14.1 release records.

## 0.1.5

- Bundles the published `@qrcode-ai-com/qrcode-barcode-scanner-wasm` 0.14.0 module instead of
  0.13.0. Its SHA-256 is the one the engine's v0.14.0 release records, and the output channel now
  names scanner 0.14.0. It reads the same 20 formats, and scores still follow contract 6.
- The output says "Scan quality score" instead of "QR quality score": an image that holds only a
  barcode is scored too, and the old label named the wrong kind of code.
- In the report, a retail barcode that carries a store or company number instead of a GTIN says so
  in `payload.restricted_circulation`.
- The README opens on what the extension does, with a picture of a real scan, then the install
  command and a first scan. It names all 20 formats, GS1 DataBar Limited included.
- The packaged extension is now installed and driven in a real VS Code, in the oldest version it
  accepts and in a current one, before each release.
- The commands, menus and settings are unchanged.

## 0.1.4

- Bundles the published `@qrcode-ai-com/qrcode-barcode-scanner-wasm` 0.13.0 module instead of
  0.12.3. Its SHA-256 is the one the engine's v0.13.0 release records, and the output channel now
  names scanner 0.13.0.
- The engine report can give each code its symbology identifier, `content.symbology_identifier`
  (such as `]Q1` for a QR code), and engine 0.13.0 checks GS1 element strings and GS1 Digital Link
  URIs against the GS1 Barcode Syntax Dictionary. Scores still follow contract 6.
- The engine is licensed `MIT AND Apache-2.0` from 0.13.0. The VSIX carries its `LICENSE`,
  `LICENSE-APACHE-2.0`, GS1 `NOTICE` and `THIRD-PARTY.md` in `dist/engine/`, `LICENSE.md` states
  both licenses, and the manifest declares `MIT AND Apache-2.0`.
- The commands, menus and settings are unchanged.

## 0.1.3

- Bundles the published `@qrcode-ai-com/qrcode-barcode-scanner-wasm` 0.12.3 module instead of
  0.12.1. Its SHA-256 is the one the engine's v0.12.3 release records. It reads the same 19
  formats, and the output channel now names scanner 0.12.3.
- A UPC-E, EAN-8, EAN-13 or UPC-A that engine 0.12.1 could read out of the modules of a styled QR
  code, and that could then hide the QR code, is no longer reported. A retail barcode whose bars
  are only a few modules tall is no longer read either. Scans of QR codes drawn with styled
  modules take less time. Scores still follow contract 6.
- The engine is MIT, like 0.12.1, and ships the same license files.
- The commands, menus and settings are unchanged.

## 0.1.2

- Bundles the published `@qrcode-ai-com/qrcode-barcode-scanner-wasm` 0.12.1 module instead of
  0.12.0. Its SHA-256 is the one the engine's v0.12.1 release records. It reads the same 19
  formats, and the output channel now names scanner 0.12.1.
- Engine 0.12.1 scores with contract 6 instead of 5: the report's `versions.score_contract` is 6.
  The engine is MIT, like 0.12.0, and ships the same license files.
- The commands, menus and settings are unchanged.

## 0.1.1

- Bundles the published `@qrcode-ai-com/qrcode-barcode-scanner-wasm` 0.12.0 module instead of
  0.11.0. Its SHA-256 is the one the engine's v0.12.0 release records. It reads the same 19
  formats, and the output channel now names scanner 0.12.0.
- The engine 0.12.0 is under the MIT License, like the extension's own code, so the manifest's
  license is now `MIT` instead of `MIT AND AGPL-3.0-or-later`. `LICENSE.md` holds the MIT text
  of the extension and of the engine; two reader parts of the engine keep their Apache-2.0
  notices in `dist/engine/`. Version 0.1.0 keeps engine 0.11.0 and its AGPL-3.0-or-later license.
- The commands, menus and settings are unchanged.

## 0.1.0

- First version of the extension. The command **Scan QR codes and barcodes** reads PNG, JPEG,
  WebP, GIF and uncompressed BMP files from the Explorer, the editor title or the Command
  Palette, writes each result and the engine report to an output channel, and offers each
  decoded text to copy.
- Settings `qrcodeBarcodeScanner.profile` (`full`, `fast` or `frame`) and
  `qrcodeBarcodeScanner.budgetMs`.
- Bundles the published `@qrcode-ai-com/qrcode-barcode-scanner-wasm` 0.11.0 module. Scans run
  locally in a worker thread, without network access.
