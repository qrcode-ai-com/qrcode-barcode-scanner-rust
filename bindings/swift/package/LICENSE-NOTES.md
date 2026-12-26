# License notes for the QRCodeBarcodeScanner Swift package

This repository is written from
[qrcode-barcode-scanner-rust](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust) by
`scripts/stage-swift-package.py`. Its content comes from two places, and each keeps its own
license.

| Content | Files | License |
| --- | --- | --- |
| The engine's library for iOS and macOS, compiled from the engine tag that `SOURCE.json` names, and fetched by SwiftPM from that release | the binary target `QrcodeAiScannerFFI` (`QrcodeAiScannerFFI.xcframework.zip`) | The license of that engine version, in the files copied from the tag. For engine 0.15.0 this is `MIT AND Apache-2.0 AND ISC`, all three at once: the MIT License (`LICENSE`) for the project-authored source, the Apache License 2.0 (`LICENSE-APACHE-2.0`) for the GS1 Barcode Syntax Dictionary the engine holds, the tables and checks generated or rewritten from it, and the parts of its reader that derive from rxing, a Rust port of ZXing, and the ISC License for the parts of the QR code search that rqrr takes from quirc. `NOTICE` is the GS1 notice, `THIRD-PARTY.md` names the rxing-derived code and holds the notices of rqrr and quirc, the ISC text included, and `LICENSING.md` explains how the licenses apply. Engine tags 0.13.0 to 0.14.2 declare `MIT AND Apache-2.0`, engine tags 0.12.0 to 0.12.3 were licensed under the MIT License, and engine tags through 0.11.0 under the GNU Affero General Public License, version 3 or later; each keeps its license. UniFFI's runtime includes MPL-2.0 components; the other Rust dependencies keep their declared licenses. The zip carries the same five files. |
| The Swift that UniFFI generates from that library | `Sources/QRCodeBarcodeScanner/qrcode_ai_scanner_uniffi.swift` | Generated from the engine source of that tag, under its license; UniFFI itself is MPL-2.0 |
| The manifest and the documentation written by the stage | `Package.swift`, `README.md`, `LICENSE-NOTES.md`, `.gitignore` | MIT, from the engine repository's source |

An application that links this package links the engine library, so the license of the engine
version in `SOURCE.json` applies to that use. Keep `LICENSE`, `LICENSE-APACHE-2.0`, `NOTICE`,
`LICENSING.md`, `THIRD-PARTY.md` and this file with any copy of the package or of its library.

A published version keeps the license it shipped with. The
[licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md)
and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx)
explain the engine's grants and their dates.
