# Scanner source

This image contains the unchanged Linux CLI from the public `v0.14.2` release
of [QR Code & Barcode Scanner](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust).
It does not rebuild Rust. `build-info.json` records its compiler (Rust 1.99.1),
locked dependencies, binary digest and original build producer. The image's
`org.opencontainers.image.revision` names immutable engine source
`d835ee1999b4aa9395fb40041c5c0133eb40403d`; the separate
`io.qrcode-ai.scanner.packaging-revision` names the reviewed image recipe revision.

`source/` contains the source of the program: its three crates as crates.io publishes
them (the command, the engine and the GS1 rules), verified against `inputs.json`. The
archive of the whole repository, with its tests, documents and pictures, is on the
release page. The MIT and Apache-2.0 licenses, the GS1 notice, the third-party notices,
the Rust standard-library notice and the original release source instructions are
installed alongside this file.

## The base

Everything else in the image comes from its base, pinned by digest in the recipe:
`cgr.dev/chainguard/glibc-dynamic@sha256:8d154854285799e1f29d173513103a977f92d5445dd67477cda6d81c63f6042d`.
It is Chainguard's `glibc-dynamic` image, built from the Wolfi distribution. It holds
the C library and the compiler runtime the binary links, a certificate bundle and
the base layout: seven packages, listed in `inputs.json`, with no shell and no
package manager. Each package has an SPDX file under `/var/lib/db/sbom/`. That file
names the package's version, its license and the commit of its build definition.
For the six packages built from an upstream source it also names that source's
commit and the address of the archive it was built from, on `tarballs.cgr.dev`;
the seventh, the base layout, is made by its definition alone. Image receipts
identify the platform of the base and every raw layer.

- [Immutable engine source](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/d835ee1999b4aa9395fb40041c5c0133eb40403d)
- [Public release and source archive](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/v0.14.2)
- [QR Code AI](https://qrcode-ai.com/)
- [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner)
- [Barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner)

The program is licensed `MIT AND Apache-2.0`: MIT for the project-authored source
(`LICENSE`), Apache-2.0 for the GS1 Barcode Syntax Dictionary material of the engine
and two isolated parts of the rxing adapter (`LICENSE-APACHE-2.0`, the GS1 `NOTICE`,
`THIRD-PARTY.md`). Linked crates keep their notices in `THIRD-PARTY-LICENSES.txt`.
The packages of the base keep their own licenses, named in their SPDX files. No
hosted service or runtime network is required.
