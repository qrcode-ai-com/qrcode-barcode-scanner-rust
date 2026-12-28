# License notes · QR Code & Barcode Scanner Wasmer package

The Wasmer package `qrcode-ai-com/qrcode-barcode-scanner` holds one WebAssembly module,
`qrscan.wasm`: the `qrscan` command of the QR Code & Barcode Scanner, compiled for the
`wasm32-wasip1` target from the source of engine tag `v0.16.0`, commit
`5ea7888781268ca5be238836ed05b2b9926d6161` of
<https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust>.

## The module

That source is licensed under **`MIT AND Apache-2.0 AND ISC`**, all at once, and so are the module and
the package: the MIT License for the project-authored source, the Apache License 2.0 for the
GS1 Barcode Syntax Dictionary the engine holds, the tables and checks generated or rewritten
from it, and three parts of its reader that derive from rxing, a Rust port of ZXing, and the ISC
License for the parts of its QR code search that derive from quirc. The package
carries the same license and notice texts as the qrscan 0.16.0 release archives, byte for byte:

- `LICENSE`, at the root of the package: the MIT text. It is the package's license file.
- `notices/LICENSE-APACHE-2.0`: the Apache-2.0 text.
- `notices/NOTICE`: the GS1 notice, which names the GS1 material and how it was modified.
- `notices/THIRD-PARTY.md`: the notices of the reader code derived from rxing, and the MIT and ISC
  notices of rqrr and quirc, from which the search for the grids of QR codes derives.
- `notices/LICENSING.md`: the licensing guide of the 0.16.0 source, which explains how the two
  licenses apply. Its link to `LICENSE` points to the file at the root of the package.

The corresponding source is the tag above:

<https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/v0.16.0>

`notices/SOURCE.json` records that revision, the target, the Rust release that compiled the
module and the sha256 of every file of the package. The build command is in the README of
`distribution/wasmer` in that repository, and the workflow `.github/workflows/wasmer.yml` runs it.

The module is a new build of that source for a new target. It is not one of the files published
for 0.14.2, which keep their own bytes. Earlier engine releases keep the
licenses they shipped with.

## Code the module contains

The notices below sit in the `notices` directory of the package, beside this file, and the
package maps that directory to `/notices` inside the module's filesystem.

- The decoder the engine depends on, `qrcode-ai-rxing`, and the other Rust crates the command
  links for `wasm32-wasip1` keep their own licenses. `notices/THIRD-PARTY-LICENSES.txt` lists
  each one with its version, checksum, license expression and license texts.
- The Rust standard library notice is `notices/COPYRIGHT-rust-std.html`, as the compiler ships
  it.

Keep `LICENSE` and every file of `notices/` with any copy of the package or of its module.

## The package files

`wasmer.toml`, `README.md` and this file (`notices/LICENSE-NOTES.md`) are project source of the
repository above, available under the MIT License:

```text
MIT License

Copyright (c) 2026 SuperNovae Studio — QR Code AI, by Thibaut Mélen & Nicolas Cella

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

The QR Code AI name and logo are trademarks; no license of the package grants a trademark right.
