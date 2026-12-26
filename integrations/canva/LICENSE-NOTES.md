# License notes for the Canva app

The source in this folder is under the MIT License. The file built from it, `dist/app.js`, also
holds Canva's packages under Canva's own license. This note lists each part.

## The source in this folder

The app's own code and documents here (`src/`, `scripts/`, `test/`, `canva-app.json`, these notes,
the README, the changelog and the listing kit) are under the MIT License, in [LICENSE](LICENSE). The
picture in `media/` shows the built app in its test page, under the same license.

This folder holds no Canva code, no engine and no other package. `npm ci` installs them from the
npm registry, at the exact versions of `package-lock.json`.

## The parts of `dist/app.js`

`scripts/build.mjs` bundles these parts into the one file Canva takes. The file ends with a comment
that holds the license text of every package in it, written from the files of each installed
package, and `build/build-receipt.json` lists them with their versions.

| Part | Version | License |
| --- | --- | --- |
| The app's own code, from `src/` | 0.1.10 | MIT |
| The scanner engine, `@qrcode-ai-com/qrcode-barcode-scanner-wasm`, inlined by [integrations/wasm-inline](../wasm-inline/) | 0.15.0 | `MIT AND Apache-2.0 AND ISC`: MIT for its project-authored source, Apache-2.0 for the GS1 Barcode Syntax Dictionary material and the code derived from rxing; its `LICENSE`, `LICENSE-APACHE-2.0`, GS1 `NOTICE` and `THIRD-PARTY.md` are kept in the file |
| Canva's packages: `@canva/app-ui-kit`, `@canva/app-i18n-kit`, `@canva/design`, `@canva/asset`, `@canva/intents` | as pinned | Canva's license, quoted below |
| React, React DOM, react-intl, FormatJS, MobX, Floating UI and their helpers | as pinned | MIT, BSD-3-Clause or 0BSD, each named in the file |

The engine module inside the file is the one of the published npm package, byte for byte: SHA-256
`6f25b0df95f64f842737af38de55e2db6057e6bada4d9eea2695c200cb30d33d`, built from revision
`a807a04f8dd7b46db7147f2306fa51e2ee81ce3a` (tag `v0.15.0`) of this repository. Only its loader
changes, so that it takes the module from the file instead of fetching it. The engine's source is
that revision of <https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust>.

## Canva's license

Canva's packages carry the same license file. Its terms that matter here:

> 1. You must only use the Software Components and any Derivative on the Canva Platform.
> 2. You must only use the Software Components and any Derivative for the purpose of building or
>    updating Permitted Apps, and for no other purpose.
> 3. You must include a copy of this Licence in all copies of any Software Component and
>    Derivative.

A "Derivative" is any software that contains a Software Component, so `dist/app.js` is one. The
build keeps the license in the file, as term 3 asks. The tests run the built file in a test page
that stands in for Canva's panel, only to build and check this app, as Canva's own testing
documentation does with its packages.

## The engine and Canva's terms

Version 0.1.0 of the app was prepared with engine 0.11.0, under AGPL-3.0-or-later, and was never
submitted. AGPL-3.0 lets anyone who receives the combined work use, change and pass it on anywhere,
and Canva's terms 1 and 2 restrict the Canva parts of the same file to the Canva Platform, so that
file could not meet both sets of terms without an additional permission from the engine's copyright
holder.

Version 0.1.1 pins engine 0.12.0, built from the source that is under the MIT License since
14 November 2026, which is the second route this note described. The file combines the MIT code of
the app and the engine, the Apache-2.0 notices of rxing, Canva's license and the permissive licenses
above. App versions 0.1.2 and 0.1.3 pin engine 0.12.3, under the same MIT License and with the
same Apache-2.0 notices.

App versions 0.1.5 to 0.1.7 pin engine 0.14.0 and versions 0.1.8 and 0.1.9 pin engine 0.14.1, both licensed
`MIT AND Apache-2.0`. Version 0.1.10 pins engine 0.15.0, licensed `MIT AND Apache-2.0 AND ISC`: MIT for the engine's
project-authored source, Apache-2.0 for the GS1 Barcode Syntax Dictionary it holds, the tables and checks generated or rewritten from it, and its reader parts derived from rxing, ISC for its QR code search derived from quirc. Apache-2.0 asks that
its text and the NOTICE file travel with the work, which the closing comment of `dist/app.js`
does, and it sets no limit on where the work is used, so it sits beside Canva's terms as the rxing
notices did. The publisher's terms page lists the licences outside the panel.

`scripts/build.mjs` refuses an engine that is not `MIT AND Apache-2.0 AND ISC` or does not ship its MIT
text, its Apache-2.0 text and its NOTICE, so a future engine under other terms needs the banner, the
publisher's terms page and this file reviewed before it can be built.

This note describes the licenses as written. It is not legal advice.
