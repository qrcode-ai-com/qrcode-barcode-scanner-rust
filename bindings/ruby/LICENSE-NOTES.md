# License notes for the qrcode-barcode-scanner gem

Each platform gem of `qrcode-barcode-scanner` holds three kinds of content. Each keeps its own
license.

| Content | Files in the gem | License |
| --- | --- | --- |
| The Ruby of this folder: the public module, `Report`, `ScanError` and the loader of the native library | `lib/qrcode_barcode_scanner.rb`, `lib/qrcode_barcode_scanner/*.rb` | MIT, see `LICENSE` |
| The Ruby that UniFFI generates from the native library | `lib/qrcode_barcode_scanner/generated/qrcode_ai_scanner_uniffi.rb` | Generated from MIT source by UniFFI's Ruby generator; UniFFI itself is MPL-2.0 |
| The engine's native library, compiled from `crates/qrcode-ai-scanner-uniffi` and its locked Rust dependencies | `lib/qrcode_barcode_scanner/native/` | `MIT AND Apache-2.0 AND ISC`. The engine's own source is MIT. It holds the GS1 Barcode Syntax Dictionary and code generated or rewritten from it, under Apache-2.0 (see `NOTICE`), and two parts of its reader derive from rxing, a Rust port of ZXing, and keep their Apache-2.0 notices (see `THIRD-PARTY.md`); `LICENSE-APACHE-2.0` is the license text of both. Its search for QR codes derives from rqrr, under MIT, and through it from quirc, under ISC; `THIRD-PARTY.md` holds both notices. UniFFI's runtime includes MPL-2.0 components; the other Rust dependencies keep their declared licenses. |

The gem depends on the [ffi](https://rubygems.org/gems/ffi) gem, which RubyGems installs
separately under its own license.

The gem's metadata lists `MIT`, `Apache-2.0` and `ISC`. They apply together, as
`MIT AND Apache-2.0 AND ISC`:

RubyGems takes one SPDX identifier per entry, not an expression. The MIT grant does not relicense
the third-party parts above. Keep `LICENSE`, `LICENSE-APACHE-2.0`, `NOTICE`, `THIRD-PARTY.md` and
this file with any copy of the gem or of its native library.

A published gem keeps the license it shipped with. The
[licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md)
and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx)
explain the engine's grants and their dates.
