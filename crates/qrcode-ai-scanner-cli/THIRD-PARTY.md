# Third-party source notices

First-party scanner source is licensed under MIT. Three isolated parts of its rxing
adapter derive from rxing (`rxing-core/rxing`), a Rust port of ZXing, two of
them from version 0.9.3 and the third from its fork at 0.10.1, and retain
their original Apache-2.0 copyright and license notices. The Apache
license is included as `LICENSE-APACHE-2.0`. The search for QR Code grids
derives from rqrr, a Rust port of quirc, and retains their MIT and ISC notices
([QR Code grid search](#qr-code-grid-search)). The GS1 validator uses Apache-2.0
data and code of GS1 AISBL ([GS1 Barcode Syntax Dictionary](#gs1-barcode-syntax-dictionary)).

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
around each symbol found, with nine local modifications documented at the top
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
   physical symbol, so equal printed copies are no longer collapsed;
6. the walk can end at the first read its caller accepts;
7. a region whose pixels all have one value is not read;
8. the scan can end the walk between two regions: once it is cancelled, or
   past its deadline once a fixed number of pixels is read;
9. a reader that panics loses its own read, and no other one's.

Remove this local copy when an upstream release preserves equal linear copies
and stable reads through the scanner's adapter and its occurrence tests.

## QR Code grid search

`src/engine/qr_grids.rs` derives from rqrr 0.11.0
(<https://github.com/WanzenBug/rqrr>, `src/detect.rs`, `src/geometry.rs`,
`src/prepare.rs` and `src/identify/`), a Rust port of quirc
(<https://github.com/dlbeer/quirc>). It finds the grids. The local
modifications are documented at the top of the file: the search for an
alignment pattern stays in the image, a region is flooded once, the work on
one image is bounded, a perspective that has no answer gives no grid, and the
far side of a large code is followed from one alignment pattern to the next.
The tests hold that every code rqrr's own grids read is read, from answers
of rqrr kept as text (`tests/data/qr-grid`).

Three parts beside that search follow rqrr too: the threshold it runs on, in
`src/engine/qr_grid_engine.rs` (`src/prepare.rs`), and, from rqrr 0.10.1, the
table of versions, `src/matrix/version_db.rs` (`src/version_db.rs`), and the
order of the modules, `src/matrix/zigzag.rs` (`src/decode.rs`). What corrects
and parses a grid is the scanner's own. The scanner does not depend on the
rqrr crate.

rqrr is licensed under (MIT OR Apache-2.0) AND ISC. Its notices:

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

```text
quirc -- QR-code recognition library
Copyright (C) 2010-2012 Daniel Beer <dlbeer@gmail.com>

ISC License
===========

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

## Linear row loop

`src/engine/linear_rows.rs` derives from the row loop of
`src/oned/one_d_reader.rs` and from the quarter turn that rxing's derive
macro adds to it (`rxing-one-d-proc-derive`), as published in
`qrcode-ai-rxing` 0.10.1. The readers of each row stay the dependency's.
Four local modifications are documented at the top of the file:

1. a read the caller refuses does not end the loop, up to a count of them:
   the same row is read again without that format, then the next rows are,
   so a false read does not hide the symbol another row reads;
2. a Codabar or a Telepen read says where its bars start and end on the row,
   which upstream counts from the row's first light pixel;
3. a row that gives nothing is read again with light added where the edge of
   the picture cuts the quiet zone of one whole EAN or UPC symbol
   (`src/engine/cropped.rs`);
4. a row of fewer than 14 bars and spaces, which gives no reader anything,
   is not read. This one changes the time of a read and nothing else.

Remove this local copy when an upstream release takes the caller's word on
each row's read, measures those two symbologies and reads a retail symbol
cropped to its bars.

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

This notice applies to the copied reader and search source and to the GS1
material above.
It does not change the license of the scanner or infer licensing terms for a
consuming application.
