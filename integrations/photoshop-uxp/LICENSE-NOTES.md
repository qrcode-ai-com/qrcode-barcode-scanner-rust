# License notes for the Photoshop plugin

The source in this folder is under the MIT License. The plugin built from it also holds the
scanner engine, under `MIT AND Apache-2.0 AND ISC`. This note lists each part.

## The source in this folder

The plugin's own code and documents here (`src/`, `scripts/`, `test/`, these notes, the README and
the listing kit) are under the MIT License, in [LICENSE](LICENSE). The two screenshot previews in `media/` are
made from screenshots of the built plugin in its test page, under the same license. The panel also
takes the QR Code AI page addresses of `../adobe-express/src/regions-data.js`, under the same MIT
License. The QR Code AI artwork in `media/icons/` identifies the publisher. Use of the software does not imply endorsement.

This folder holds no Adobe code and no engine. `npm ci` installs the engine and the build tools
from the npm registry, at the exact versions of `package-lock.json`.

## The parts of the plugin

`scripts/build.mjs` writes the plugin folder, `dist/`, and the same files in
`build/qrcode-barcode-scanner-photoshop-<version>.zip`. Its `NOTICE.md` lists them again inside the
plugin.

| Files in the plugin | What they are | Version | License |
| --- | --- | --- | --- |
| `manifest.json`, `index.html`, `styles.css`, `icons/` | the plugin's panel, copied from `src/`, and its icons: the QR Code AI palm of `media/icons/`, tinted for each theme by `scripts/icons.mjs` | 0.1.6 | MIT, in `LICENSE-MIT.txt` |
| `index.js` | the plugin's code from `src/`, with the scanner engine `@qrcode-ai-com/qrcode-barcode-scanner-wasm` inlined by [integrations/wasm-inline](../wasm-inline/) | 0.1.6, engine 0.15.0 | MIT for the plugin's code; `MIT AND Apache-2.0 AND ISC` for the engine, Apache-2.0 covering its GS1 Barcode Syntax Dictionary material and the code derived from rxing |
| `LICENSE`, `LICENSE-APACHE-2.0`, `NOTICE`, `THIRD-PARTY.md` | the engine package's own license and notice files, copied byte for byte | 0.15.0 | |
| `LICENSE-MIT.txt`, `NOTICE.md` | the MIT License of the plugin's code, and the list of parts with the engine's source revision | 0.1.6 | |

The plugin as a whole is distributed under `MIT AND Apache-2.0 AND ISC`: the plugin's code and the engine's
project-authored source are MIT, and Apache-2.0 covers the GS1 Barcode Syntax Dictionary the engine
0.15.0 holds, the tables and checks generated or rewritten from it, and its reader parts derived
from rxing. Its search for the grids of QR codes derives from
rqrr and quirc, whose MIT and ISC notices are in `THIRD-PARTY.md`. Version 0.1.2, prepared with the MIT engine 0.12.3, version 0.1.1,
prepared with the MIT engine 0.12.0, and version 0.1.0, prepared with the engine 0.11.0 under
AGPL-3.0-or-later, were never submitted.

The engine module inside `index.js` is the one of the published npm package, byte for byte:
SHA-256 `6f25b0df95f64f842737af38de55e2db6057e6bada4d9eea2695c200cb30d33d`, built from revision
`a807a04f8dd7b46db7147f2306fa51e2ee81ce3a` (tag `v0.15.0`) of this repository. Only its loader changes, so that it
takes the module from the file instead of fetching it. The engine's source is that
revision of <https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust>, named in `NOTICE.md`.

The `TextDecoder`, `TextEncoder` and `performance` stand-ins in `src/polyfills.js` are this
plugin's own MIT code, written for it; no polyfill package is bundled.

## Adobe's code is not in the plugin

The plugin reaches Photoshop through `require('photoshop')` and `require('uxp')`, which Photoshop
answers when the panel runs. The build keeps both outside `index.js` and refuses any other
`require`. No Adobe code, SDK or sample is copied into this folder or the plugin. The way the
engine is started (the module inlined, then started synchronously) follows the pattern Adobe shows
in its `wasm-rust-sample`; the code here is written for this plugin.

So the plugin combines no code under another vendor's license, and `MIT AND Apache-2.0 AND ISC` applies
to it as it is. Adobe's Developer Terms of Use, which the owner accepts before using the UXP Developer
Tool and the Developer Distribution portal, govern packaging and the Marketplace listing; they are
not a license of the plugin. As read on 10 November 2026, those terms forbid putting Adobe's
developer tools under AGPL-type terms (clause 6.6), which is why none of them is in the plugin, and
ask for an end-user license agreement (clause 6.15), which is why the listing gives a terms URL.

## If the engine's license changes

`scripts/build.mjs` refuses an engine that is not `MIT AND Apache-2.0 AND ISC` or does not ship its MIT text, its Apache-2.0 text and its NOTICE, so a future
engine under other terms needs `banner()` and `notice()`, the footer of `src/index.html` and this
file reviewed before it can be built.

This note describes the licenses as written. It is not legal advice.
