# License notes for the HTTP service image

The files of this folder (`server.mjs`, `Dockerfile`, `package.json`, the tests and these notes)
are project source of the QR Code & Barcode Scanner, under the MIT License in `LICENSE`.

The image built from them is not only that source. It also holds:

| Part | Version | License | Where its text is in the image |
| --- | --- | --- | --- |
| `@qrcode-ai-com/qrcode-barcode-scanner`, the scanner engine for Node.js | 0.15.0 | MIT AND Apache-2.0 AND ISC | `LICENSE`, `LICENSE-APACHE-2.0` and `NOTICE` in `/opt/qrscan-http/node_modules/@qrcode-ai-com/qrcode-barcode-scanner/` |
| its native package for the image's platform (`linux-x64-gnu` or `linux-arm64-gnu`) | 0.15.0 | MIT AND Apache-2.0 AND ISC | `LICENSE`, `LICENSE-APACHE-2.0` and `NOTICE` in that package's folder under `node_modules/@qrcode-ai-com/` |
| the GS1 Barcode Syntax Dictionary, the tables and checks the engine generates or rewrites from it, and three reader parts the engine derives from rxing | as in engine 0.15.0 | Apache-2.0 | `/opt/qrscan-http/licenses/engine-0.15.0/` |
| the engine's search for the grids of QR codes, derived from rqrr 0.11.0 and, through it, from quirc | as in engine 0.15.0 | MIT and ISC notices | `/opt/qrscan-http/licenses/engine-0.15.0/THIRD-PARTY.md` |
| Node.js 26 and the Wolfi packages of Chainguard's `cgr.dev/chainguard/node` image | as pinned in `Dockerfile` | their own licenses | as that base image records them: the SPDX document of each package, under `/var/lib/db/sbom`, names its license |

The engine 0.15.0 is published under `MIT AND Apache-2.0 AND ISC`: MIT for its project-authored source,
Apache-2.0 for the GS1 Barcode Syntax Dictionary it holds, the tables and checks generated or rewritten from it, and its reader parts derived from rxing, ISC for its QR code search derived from quirc, all at once. The image's
`org.opencontainers.image.licenses` label is therefore `MIT AND Apache-2.0 AND ISC`, while this folder's
files stay MIT. The engine's npm packages ship its MIT `LICENSE`, the Apache-2.0 text
`LICENSE-APACHE-2.0` and the GS1 `NOTICE`. The image also carries the engine's notices itself, in
`licenses/engine-0.15.0/`: the same `LICENSE-APACHE-2.0` and `NOTICE`, and `THIRD-PARTY.md`, which
says which parts derive from rxing, from rqrr and quirc, and from GS1. Node.js and the packages of
the Chainguard base keep their own licenses.

Version 0.1.6 of the service ran the engine 0.13.0, under the same `MIT AND Apache-2.0`. Version
0.1.5 ran the engine 0.12.3, and version 0.1.4 the engine 0.12.2. All three are on earlier digests
of the same Chainguard base. Version 0.1.3 ran the engine 0.12.1, on Node.js 22
and the Debian base of the `node:22.22.2-bookworm-slim` image. Versions 0.1.1 and 0.1.2 ran the
engine 0.12.0. The engines 0.12.0 to 0.12.3 are MIT, two of their reader parts keeping their Apache-2.0 notice,
and the license label of those images is `MIT`. Version 0.1.0 of the service ran the engine 0.11.0,
which was published under AGPL-3.0-or-later and keeps that license; an image built from version
0.1.0 is therefore AGPL-3.0-or-later as a whole.

## Source

- The engine 0.15.0: tag `v0.15.0` of
  [qrcode-ai-com/qrcode-barcode-scanner-rust](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/v0.15.0),
  commit `a807a04f8dd7b46db7147f2306fa51e2ee81ce3a`. The npm packages were built from it.
- The service: the folder `distribution/http` of the same repository, at the commit that
  `SOURCE.json` names next to `server.mjs` in the image.

The service names its source on every answer: the `X-Source-Code` header and the `source` field of
`GET /` name the service's source at its commit and the engine's source at `v0.15.0`. If you
change the service and run it for others, point those links at your own source.

`licenses/engine-0.15.0/THIRD-PARTY.md` and `LICENSE-APACHE-2.0` are copies of
`crates/qrcode-ai-scanner/THIRD-PARTY.md` and `crates/qrcode-ai-scanner/LICENSE-APACHE-2.0` at tag
`v0.15.0`, byte for byte, and `licenses/engine-0.15.0/NOTICE` is a copy of the GS1 notice
`crates/qrcode-ai-gs1/NOTICE` at that tag, the `NOTICE` the npm packages ship.
