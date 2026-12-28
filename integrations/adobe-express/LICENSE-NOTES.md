# License notes for the add-on for Adobe Express

The source in this folder is under the MIT License. The package built from it also holds the
scanner engine, under `MIT AND Apache-2.0 AND ISC`. This note lists each part.

## The source in this folder

The add-on's own code and documents here (`src/`, `scripts/`, `test/`, these notes, the README and
the listing kit) are under the MIT License, in [LICENSE](LICENSE). The two pictures in `media/` are
screenshots of the built add-on in its test page, under the same license.

This folder holds no Adobe code and no engine. `npm ci` installs the engine and the build tools
from the npm registry, at the exact versions of `package-lock.json`.

## The parts of the package

`scripts/build.mjs` writes the package, `build/qrcode-barcode-scanner-adobe-express-<version>.zip`,
from these parts. Its `NOTICE.md` lists them again inside the package.

| Files in the package | What they are | Version | License |
| --- | --- | --- | --- |
| `manifest.json`, `index.html`, `index.js`, `clipboard.js`, `dom.js`, `i18n.js`, `image.js`, `messages.js`, `regions.js`, `regions-data.js`, `results.js`, `scanner.js`, `panel-palm.png`, `styles.css` | the add-on's panel, copied from `src/` | 0.1.11 | MIT, in `LICENSE-MIT.txt` |
| `scanner-worker.js` | the add-on's worker code, from `src/worker.js`, with the scanner engine `@qrcode-ai-com/qrcode-barcode-scanner-wasm` inlined by [integrations/wasm-inline](../wasm-inline/) | 0.1.11, engine 0.16.0 | MIT for the worker code; `MIT AND Apache-2.0 AND ISC` for the engine, Apache-2.0 covering its GS1 Barcode Syntax Dictionary material and the code derived from rxing |
| `LICENSE`, `LICENSE-APACHE-2.0`, `NOTICE`, `THIRD-PARTY.md` | the engine package's own license and notice files, copied byte for byte | 0.16.0 | |
| `LICENSE-MIT.txt`, `NOTICE.md` | the MIT License of the add-on's code, and the list of parts with the engine's source revision | 0.1.11 | |

The package as a whole is distributed under `MIT AND Apache-2.0 AND ISC`: the add-on's code and the
engine's project-authored source are MIT, and Apache-2.0 covers the GS1 Barcode Syntax Dictionary
the engine 0.16.0 holds, the tables and checks generated or rewritten from it, and its reader parts
derived from rxing. Its search for the grids of QR codes derives from
rqrr and quirc, whose MIT and ISC notices are in `THIRD-PARTY.md`. Version 0.1.2, prepared with the MIT engine 0.12.3, version 0.1.1, prepared with
the MIT engine 0.12.0, and version 0.1.0, prepared with the engine 0.11.0 under
AGPL-3.0-or-later, were never submitted.

The engine module inside `scanner-worker.js` is the one of the published npm package, byte for byte:
SHA-256 `f210687f005d8240f82f1064db82ab375effd4f8b6d0a587ea07c0dae42b0df7`, built from revision
`5ea7888781268ca5be238836ed05b2b9926d6161` (tag `v0.16.0`) of this repository. Only its loader changes, so that it
takes the module from the file instead of fetching it. The engine's source is that
revision of <https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust>, named in `NOTICE.md`.

## Adobe's code is not in the package

The panel imports the Adobe Express add-on SDK from `https://express.adobe.com/static/add-on-sdk/sdk.js`
when it runs, as Adobe's documentation shows. The SDK is Adobe's, served by Adobe, and no copy of
it is in this folder or in the package. The panel only imports code from this SDK and its own files. Links open on request.

So the package combines no code under another vendor's license, and `MIT AND Apache-2.0 AND ISC` applies
to it as it is. Adobe's developer terms, which the owner accepts in the Adobe Express distribution flow,
govern the listing and the use of the SDK; they are not a license of the package.

## If the engine's license changes

`scripts/build.mjs` refuses an engine that is not `MIT AND Apache-2.0 AND ISC` or does not ship its MIT text, its Apache-2.0 text and its NOTICE, so a future
engine under other terms needs `notice()`, the footer of `src/index.html` and this file reviewed
before it can be built.

This note describes the licenses as written. It is not legal advice.
