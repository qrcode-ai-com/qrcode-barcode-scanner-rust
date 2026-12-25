# Licensing

Project-authored QR Code & Barcode Scanner source and documentation in this checkout use the
**[MIT License](LICENSE)**. This covers our engine, runtime bindings, command adapters, MCP
adapter, portable skill and bundle helpers. Thibaut Mélen & Nicolas Cella develop the scanner
for **QR Code AI**, a product of **SuperNovae Studio**.

## Using the MIT source

MIT permits use, modification, redistribution, sublicensing and sale of this source, including
use in proprietary applications. Keep the copyright and permission notice in copies or
substantial portions. The license contains its warranty and liability terms. A separate
commercial license is not required for project-authored MIT source.

## Packages that ship the engine

The engine holds third-party material under the Apache License 2.0: the
[GS1 Barcode Syntax Dictionary](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/crates/qrcode-ai-gs1/third_party/gs1-syntax-dictionary/gs1-syntax-dictionary.txt),
copied unchanged, the tables and checks generated or rewritten from it, and the reader code
derived from rxing. A package built from this source that holds the engine (the Rust crates, the
`qrscan` archives, the Node.js addon and its platform packages, the WebAssembly package, the
Python wheel, the Flutter package, the Android AAR, the iOS xcframework, the Ruby gems and the
.NET package) therefore declares `MIT AND Apache-2.0`: MIT for the project-authored source,
Apache-2.0 for that material, both at once. Each carries the MIT `LICENSE`, the Apache-2.0 text
`LICENSE-APACHE-2.0`, the GS1
[NOTICE](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/crates/qrcode-ai-gs1/third_party/gs1-syntax-dictionary/NOTICE) and
`THIRD-PARTY.md`, the notices of the reader code derived from rxing, rqrr and quirc; keep them with
any copy. The Flutter package's `LICENSE` holds the MIT text, then the Apache-2.0 text, because
pub.dev reads licenses from that one file; its `THIRD-PARTY.md` is with the engine source it bundles.
On crates.io the GS1 material is a crate of its own, `qrcode-ai-gs1`, which carries the first three;
the core crate `qrcode-barcode-scanner` depends on it, holds no GS1 material of its own and carries
`LICENSE`, `LICENSE-APACHE-2.0` and `THIRD-PARTY.md`. RubyGems takes one license identifier per
entry, so the gems list `MIT` and `Apache-2.0`, which apply together. A wrapper that holds no engine (the Go and PHP packages,
which run `qrscan`) stays MIT, and the engine it runs keeps its own terms.

## Published versions and pinned dependencies

The source change does not replace or relabel a published archive. Each archive retains its
packaged license. The [dated license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) records earlier
engine, adapter and portable-helper grants. Source, an installed package and a hosted listing
can show different licenses until a new qualified version is published. Identify an unreleased
source build by its exact commit and archive hash, not just its version.

Some examples and helpers install an earlier published engine. Their MIT-authored wrapper
does not change that runtime's license. Inspect the complete dependency set before treating an
installation as an MIT engine distribution. New tags and registry uploads need their normal
qualification and owner approval.

## Third-party components and data

Retain upstream licenses and notices. The GS1 Barcode Syntax Dictionary and the code generated
or rewritten from it keep the Apache-2.0 license and the
[notice](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/crates/qrcode-ai-gs1/third_party/gs1-syntax-dictionary/NOTICE) that names them.
The copied rxing/ZXing reader source keeps its Apache-2.0
notices and [license text](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/crates/qrcode-ai-scanner/LICENSE-APACHE-2.0), as described in
[THIRD-PARTY.md](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/crates/qrcode-ai-scanner/THIRD-PARTY.md).
The search for the grids of QR codes derives from [rqrr](https://crates.io/crates/rqrr) and, through
it, from quirc. The same file holds their notices, the ISC one included.
The decoder the engine depends on is [qrcode-ai-rxing](https://github.com/qrcode-ai-com/rxing),
our fork of [rxing](https://github.com/rxing-core/rxing) by its authors, a Rust port of ZXing. It
is published under that package name with rxing's Apache-2.0 license and keeps its upstream
notices; its library keeps the name `rxing`. UniFFI dependencies include MPL-2.0
components; other dependencies retain their declared licenses. Our MIT grant does not relicense
those dependencies, third-party fixtures, datasets or the separate QR Code AI service.

CLI archives carry LICENSE, LICENSE-APACHE-2.0, the GS1 NOTICE, THIRD-PARTY.md, this guide, source references
and third-party license material.
Their build-info.json records dependencies and checksums; SOURCE.md identifies the corresponding
source and registry crates. Keep this material with redistributed archives. AUR, AppImage and
container recipes pinned to older public CLI bytes retain that CLI's actual license until a
new qualified artifact replaces the pin.
The MCP Bundle built from `distribution/mcpb` holds the published MCP server, engine and native
packages unchanged, under their published terms, with the Apache-2.0 and MIT dependencies they
install. The server is MIT in every bundle since 0.3.2. The engine is MIT in the bundles 0.3.2
to 0.3.6 and `MIT AND Apache-2.0` from bundle 0.3.7. Bundle 0.3.1 keeps the AGPL-3.0-or-later
terms of the server and the engine it was released with. In each file, LICENSE.md lists every
part and SOURCE.md names its source.

## Ask AI artwork

The retained marks and badges use [Lobe Icons](https://github.com/lobehub/lobe-icons) under its
[MIT license](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/actions/brands/LICENSE-Lobe-Icons.txt). Source revision and hashes are
in [the provenance](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/actions/brands/provenance.json); each colored image embeds the
notice. Trademarks remain with their owners and imply no endorsement. OpenAI uses a green
display tint; Grok retains black. Vendored Cargokit keeps its upstream MIT notice.

## Contributions

New project-authored contributions are accepted under MIT, matching this source. Retain
third-party notices and identify imports and their license. Earlier contributions and releases
retain their existing grants; this document claims no retroactive change to packaged metadata.

Developed by **Thibaut Mélen & Nicolas Cella** for **QR Code AI**, a product of
**SuperNovae Studio**. © SuperNovae Studio.
