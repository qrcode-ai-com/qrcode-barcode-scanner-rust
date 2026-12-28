# License notes for the Actor image

The files of this folder (the `qrscan_actor` package, `Dockerfile`, `requirements.txt`, the
`.actor` definition, the tests and these notes) are project source of the QR Code & Barcode
Scanner, under the MIT License in `LICENSE`.

The image Apify builds from them is not only that source. It also holds:

| Part | Version | License | Where its text is in the image |
| --- | --- | --- | --- |
| `qrcode-barcode-scanner`, the scanner engine wheel from PyPI | 0.16.0 | MIT AND Apache-2.0 AND ISC | `LICENSE`, `LICENSE-APACHE-2.0` and `NOTICE` in `qrcode_barcode_scanner-0.16.0.dist-info/licenses/` in the image's `site-packages` |
| the GS1 Barcode Syntax Dictionary, the tables and checks the engine generates or rewrites from it, and three reader parts the engine derives from rxing | as in engine 0.16.0 | Apache-2.0 | `/usr/src/app/licenses/engine-0.16.0/` |
| the engine's search for the grids of QR codes, derived from rqrr 0.11.0 and, through it, from quirc | as in engine 0.16.0 | MIT and ISC notices | `/usr/src/app/licenses/engine-0.16.0/THIRD-PARTY.md` |
| the Apify SDK, HTTPX and their dependencies | as pinned in `requirements.txt` and resolved by `pip` | their own licenses | each package's `dist-info` folder in `site-packages` |
| Python and the base of the `apify/actor-python:3.12` image | as that tag resolves at build time | their own licenses | as that base image ships them |

The engine 0.16.0 is published under `MIT AND Apache-2.0 AND ISC`: MIT for its project-authored source,
Apache-2.0 for the GS1 Barcode Syntax Dictionary it holds, the tables and checks generated or rewritten from it, and its reader parts derived from rxing, ISC for its QR code search derived from quirc, all at once. The `Dockerfile`
therefore labels the image `MIT AND Apache-2.0 AND ISC`, while this folder's files stay MIT. The engine
wheel ships its MIT `LICENSE`, the Apache-2.0 text `LICENSE-APACHE-2.0` and the GS1 `NOTICE`. The
image also carries the engine's notices itself, in `licenses/engine-0.16.0/`: the same
`LICENSE-APACHE-2.0` and `NOTICE`, and `THIRD-PARTY.md`, which says which parts derive from rxing,
from rqrr and quirc, and from GS1, with the MIT and ISC notices the wheel does not ship. The other parts keep their own licenses. Earlier preparations of this Actor installed
the MIT engine 0.12.3, then labelled `MIT`, before it the MIT engine 0.12.0, and before it the
engine 0.11.0, which keeps the license it shipped with, AGPL-3.0-or-later; no image of them was
published.

## Corresponding source

- The engine 0.16.0: tag `v0.16.0` of
  [qrcode-ai-com/qrcode-barcode-scanner-rust](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/v0.16.0),
  commit `5ea7888781268ca5be238836ed05b2b9926d6161`. The wheel was built from it.
- The Actor: the folder `integrations/apify` of the same repository, at the commit the Actor's
  Git source names when it is built.

`licenses/engine-0.16.0/THIRD-PARTY.md` and `LICENSE-APACHE-2.0` are copies of
`crates/qrcode-ai-scanner/THIRD-PARTY.md` and `crates/qrcode-ai-scanner/LICENSE-APACHE-2.0` at tag
`v0.16.0`, byte for byte (sha256 `b2b01e5a0304b255525441adf61fdc25539c64363864e614314581868fdaf999`
and `865b180617725f20be71aa305e82efaa8e56b3c6936d68089bc63cf91cb23087`), and
`licenses/engine-0.16.0/NOTICE` is a copy of the GS1 notice `crates/qrcode-ai-gs1/NOTICE` at that
tag, the `NOTICE` the wheel ships (sha256
`39e8aa37c1e1c88876437d0ac3aeb3e9b8e566f115edb73c344529242a7a6222`).
