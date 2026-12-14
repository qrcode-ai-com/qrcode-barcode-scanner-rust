# Third-party source notices

First-party scanner source is licensed under MIT. Two isolated parts of its rxing
adapter derive from rxing 0.9.3 (`rxing-core/rxing`), a Rust port of ZXing, and
retain their original Apache-2.0 copyright and license notices. The Apache
license is included as `LICENSE-APACHE-2.0`. The GS1 validator uses Apache-2.0
data and code of GS1 AISBL ([GS1 Barcode Syntax Dictionary](#gs1-barcode-syntax-dictionary)).
The QR grid detector and the QR version table derive from rqrr, a Rust port of
quirc, under MIT and ISC ([QR grid detector](#qr-grid-detector-rqrr-and-quirc)).

The upstream repository is <https://github.com/rxing-core/rxing>.
The versioned published crate source is available at
<https://docs.rs/crate/rxing/0.9.3/source/>.

## Decoder dependency

The scanner's rxing engine links `qrcode-ai-rxing`, our fork of rxing
(<https://github.com/qrcode-ai-com/rxing>). rxing is the work of its authors
(<https://github.com/rxing-core/rxing>), a Rust port of ZXing; the fork is
published on crates.io under that package name and its library keeps the
name `rxing`. It keeps rxing's Apache-2.0 license and notices, and its
`FORK.md` lists what it changes from rxing. It is a dependency, not source
copied into this crate.

## DataBar Expanded reader

`src/engine/databar_expanded.rs` and its four modules derive from
`src/oned/rss/expanded/`.

Local modifications recover finder candidates rejected by the upstream spacing
test while preserving checksum, complete finder-sequence validation and the
existing acceptance checks. The rows stored by the upright pass are cleared
before the rotated pass, so the reader never assembles a symbol from rows of
two frames. The positive BWIPP vectors and illegal finder sequence regression
are retained in the scanner tests. Remove this local copy when an upstream
release passes both sets of vectors through the scanner's adapter; do not
remove the acceptance guards merely to improve recall.

## Multiple-barcode reader

`src/engine/multi_reader.rs` derives from `src/multi/generic_multiple_barcode_reader.rs`
and `src/multi_use_multi_format_reader.rs`. It keeps the upstream recursion
around each symbol found, with five local modifications documented at the top
of the file:

1. one fixed reader dispatch order, so a restricted pass reads, and crops,
   the same way on every run;
2. every read's points normalized into the image's frame, and points no
   reader measured in that image dropped, never guessed;
3. a read without points no longer ends its node: the node is read again
   past that read's format;
4. a fresh reader state for each read, so a stateful reader never assembles
   a symbol from another crop's rows;
5. duplicates decided by kind of symbol and by pixels, not by point count:
   two equal linear reads are one only when the image proves them the same
   physical symbol, so equal printed copies are no longer collapsed.

Remove this local copy when an upstream release preserves equal linear copies
and stable reads through the scanner's adapter and its occurrence tests.

## QR grid detector (rqrr and quirc)

`src/engine/qr_grid/` ports the QR grid detector of rqrr 0.11.0
(<https://github.com/WanzenBug/rqrr>, source at
<https://docs.rs/crate/rqrr/0.11.0/source/>), a Rust port of quirc
(<https://github.com/dlbeer/quirc>). rqrr is licensed
`(MIT OR Apache-2.0) AND ISC`: its own code under MIT or Apache-2.0, at the
user's choice, and what it derives from quirc under ISC. The scanner takes
rqrr's code under MIT; both notices follow.

- `mod.rs` (`Point`, `Perspective`) ports `src/identify/mod.rs` and
  `src/geometry.rs`;
- `bitmap.rs` ports the region labels and the flood fill of `src/prepare.rs`;
- `finder.rs` ports the finder pattern detection of `src/detect.rs`.

Local modifications change how values are computed, never which values: the
binarizer's bitmap is read in place instead of copied; every region keeps an
exact label instead of a 251-entry least-recently-used cache that fills
evicted regions again; one flood records a ring's spans for both corner
searches; where rqrr asserts, the port returns no value instead of
panicking. The detector's tests (not compiled into the library) carry
rqrr's own unit tests and its four finder test images, rewritten as text,
and `rqrr_reference.rs`, a verbatim copy of rqrr's finder detection that the
port is compared with.

`src/matrix/version_db.rs` was extracted from rqrr 0.10.1's
`src/version_db.rs` (quirc's version table), under the same terms.

rqrr's MIT notice:

```text
Copyright 2019 Moritz Wanzenböck <moritz@wanzenbug.xyz>

Permission is hereby granted, free of charge, to any person obtaining
a copy of this software and associated documentation files (the
"Software"), to deal in the Software without restriction, including
without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so, subject
to the following conditions:

The above copyright notice and this permission notice shall be included
in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS
OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

quirc's ISC notice:

```text
quirc -- QR-code recognition library
Copyright (C) 2010-2012 Daniel Beer <dlbeer@gmail.com>

Permission to use, copy, modify, and/or distribute this software for
any purpose with or without fee is hereby granted, provided that the
above copyright notice and this permission notice appear in all
copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL
WARRANTIES WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE
AUTHOR BE LIABLE FOR ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL
DAMAGES OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR
PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER
TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR
PERFORMANCE OF THIS SOFTWARE.
```

## GS1 Barcode Syntax Dictionary

The GS1 element-string validator is the crate `qrcode-ai-gs1`, which the scanner
depends on (`crates/qrcode-ai-gs1/` in the source repository). It is driven by
the GS1 Barcode Syntax Dictionary, release 2026-01-27, by GS1 AISBL
(<https://github.com/gs1/gs1-syntax-dictionary>), under the Apache License 2.0.
In that crate:

- `third_party/gs1-syntax-dictionary/gs1-syntax-dictionary.txt` and its
  `LICENSE` are copied unchanged; `NOTICE` next to them records the commit,
  the file's SHA-256 and what derives from it;
- `src/dict_generated.rs` is generated from the dictionary;
- `src/lint/` rewrites the dictionary's reference linters (the GS1 Barcode
  Syntax Tests) in Rust: their checks, error codes and messages, with one
  documented difference; `src/lint/tables.rs` is generated from their code
  tables.

The validator's tests (not compiled into the library) carry the reference
linter vectors and test cases rewritten from the GS1 Syntax Engine
(<https://github.com/gs1/gs1-syntax-engine>), also Apache-2.0 by GS1 AISBL:
its element-string cases (`src/c-lib/ai.c`) in `src/syntax_tests/` and its
Digital Link cases (`src/c-lib/dl.c`) in `src/digital_link/tests.rs`. The
Digital Link reader (`src/digital_link.rs`) takes its primary keys,
qualifiers and data attributes from the dictionary.
The compiled library, and so every binary and package built from the scanner,
contains the dictionary table, the linters and their messages.

This notice applies to the copied reader source, the ported QR grid detector
and version table, and the GS1 material above.
It does not change the license of the scanner or infer licensing terms for a
consuming application.
