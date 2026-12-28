# License notes

This folder builds one Python wheel, `jupyterlab-qrcode-barcode-scanner`, that holds the extension's
own code and the scanner engine it bundles. The extension's code is under the MIT License; the
engine is published under `MIT AND Apache-2.0 AND ISC`. The wheel holds both, so its metadata declares
`MIT AND Apache-2.0 AND ISC`.

## The extension's own code: MIT

The source in `src/`, `style/`, `scripts/`, `tests/` and `jupyterlab_qrcode_barcode_scanner/`, and
the JavaScript the build compiles from it into the labextension's `static/` folder, is available
under the MIT License in [LICENSE](LICENSE). The bundle also holds the small runtime helpers of
`css-loader` and `style-loader`, both MIT; `static/third-party-licenses.json` lists them with their
texts.

## The bundled scanner engine: MIT AND Apache-2.0 AND ISC

The labextension's `static/*.wasm` file and the JavaScript glue bundled with it are the published
npm package `@qrcode-ai-com/qrcode-barcode-scanner-wasm@0.16.0`, unchanged. The module's SHA-256 is
`f210687f005d8240f82f1064db82ab375effd4f8b6d0a587ea07c0dae42b0df7`; the build refuses any other.
That package is distributed under `MIT AND Apache-2.0 AND ISC`: MIT for the engine's project-authored
source, Apache-2.0 for the GS1 Barcode Syntax Dictionary it holds and the tables and checks
generated or rewritten from it, and for three isolated parts of its reader, which derive from rxing
and keep their original Apache-2.0 copyright and license notices. Its search for QR Code grids
derives from rqrr and quirc, whose MIT and ISC notices are in the same `THIRD-PARTY.md`. Its source is the
[`v0.16.0` tag](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/v0.16.0) of the
scanner repository, revision `5ea7888781268ca5be238836ed05b2b9926d6161`.

The build copies the package's own license files, unchanged, into `licenses/`:
`ENGINE-0.16.0-LICENSE` (MIT), `ENGINE-0.16.0-LICENSE-APACHE-2.0`, `ENGINE-0.16.0-NOTICE` (the GS1
notice) and `ENGINE-0.16.0-THIRD-PARTY.md`, with `ENGINE.json`, the record of the bundled module. The wheel carries them in its
`.dist-info/licenses/` folder, and the installed labextension carries them, with this file and
[LICENSE](LICENSE), in its own `licenses/` folder.

Whoever distributes the wheel keeps those notices with it. Versions 0.1.7 and 0.1.8 of the extension bundled
engine 0.15.0, module SHA-256
`6f25b0df95f64f842737af38de55e2db6057e6bada4d9eea2695c200cb30d33d`, from the `v0.15.0` tag, revision
`a807a04f8dd7b46db7147f2306fa51e2ee81ce3a`, under `MIT AND Apache-2.0`. Version 0.1.6 of the extension bundled
engine 0.14.2, module SHA-256
`a800100abfe4fc52dae1a23d2a5c461001ef5491ca187bedbd13ea02fd46937a`, from the `v0.14.2` tag, revision
`d835ee1999b4aa9395fb40041c5c0133eb40403d`, under `MIT AND Apache-2.0`. Versions 0.1.4 and 0.1.5 of the extension bundled
engine 0.14.1, module SHA-256
`b1cac1d54aaa8073a7cb7e69da4ac041a0bacf6602b7df95d45488451fe046a3`, from the `v0.14.1` tag, revision
`9c880467ba37e8e412cfe37b1b14d7f9f5bf4d6a`, under the same `MIT AND Apache-2.0`. Version 0.1.3 of the extension bundled
engine 0.14.0, module SHA-256
`f8c856d828549baf05350bd4d78df53213d4495f5b149424af76b271c72642eb`, from the `v0.14.0` tag, revision
`2cf442052d9c0da247a7e80f6f87db4a28c0314a`, under the same `MIT AND Apache-2.0`. Version 0.1.2 bundled
engine 0.13.0, module SHA-256
`874e1d933e6dd4a857984f8ba8dd83311a8261160bf6fc63ba63c032ca2dd1ef`, from the `v0.13.0` tag, revision
`fd5df49c1a10168c867a337c5834b57b718274f0`, under the same `MIT AND Apache-2.0`. Version 0.1.1 of the extension bundled
the MIT engine 0.12.3, module SHA-256
`82f5310a063f8e0ae921d58824d4cac5dbc5450ed0dac84878a2761f68061c35`, from the `v0.12.3` tag, revision
`0fe9f1c52ace92fc9eee086ee62adbae98a4abd3`, and declared `MIT`. Version 0.1.0 bundled the MIT
engine 0.12.0, module SHA-256
`298fd9df8bc23639d00cb8effd5f1d1a742db2f53866868aec21723468f08868`, from the `v0.12.0` tag, revision
`897dd50cdf27cbde54d408bf65e1ca4622035d42`. Engine 0.11.0 keeps its AGPL-3.0-or-later license in
its own published archives; no release of this extension bundles it.
