# Retail situations — provenance

Inputs of `crates/qrcode-ai-scanner/tests/retail_situations.rs`, whose
expected verdicts are in [`situations.json`](situations.json). Each situation
mirrors one of the 35 tests of the GS1 2D Barcodes in Retail test suite
(release 1.1), cited by its test number, and every symbol carries this
project's own data: a self-run replay, not a GS1 certification. They are test
inputs, not corpus entries: corpus.toml does not list them, and no fixture
walker reads this folder.

The data: the GTINs of the committed symbology fixtures (EAN-8 `96385074`,
UPC-A `036000291452`, UPC-E `01234565`, whose GTIN is `012345000065`, and
EAN-13 `9506000134352`) and one more GTIN-13, `9506000134369`, its check digit
computed for it; the expiry date (17) `271231`, lot (10) `L4827`, serial
number (21) `S1001`, variant (22) `V2` and net weight in pounds (3202)
`000750`; Digital Link URIs on `https://id.gs1.org`; and, as symbols that
carry no retail item, the Data Matrix text `INT-4827-A` and the QR Code URL
`https://qrcode-ai.com/p/4827`.

Situations 01, 02, 03 and 09 read the committed `../symbology/ean8.png`,
`upca.png`, `ean13.png` and `upce.png` (corpus.toml,
`../symbology/CONTENT-FIXTURES.md`). zxing-cpp 3.1.1 reads them as `]E4`
`96385074`, `]E0` `0036000291452`, `]E0` `9506000134352` and `]E0`
`0012345000065`: it transmits a UPC-A in its 13-digit EAN-13 form (and names
its format EAN-13 unless asked for UPC-A only) and a UPC-E expanded, while the
scanner reports each symbol's own digits, `036000291452` and `01234565`, as
`../consumer-truth.json` does.

## Single symbols

Writer: bwip-js 4.11.4, `bwipjs.toBuffer(options)` with `scale: 4,
paddingwidth: 12, paddingheight: 12, backgroundcolor: 'FFFFFF'` plus the
options listed, as the GS1 rows of `../symbology/CONTENT-FIXTURES.md`. The
reversed renders put light modules on a dark ground, the quiet zone dark too.
The two `part-` files are pasted into co-located situations only. zxing-cpp
3.1.1 (`zxingcpp.read_barcodes`) reads each back with the identifier and text
listed: the bracketed form for a GS1 element string, whose transmitted data
(`text_mode=TextMode.Plain`, GS as 0x1D) is the text `situations.json`
expects.

| File | `bcid` | Input | Extra options (size) | zxing-cpp reads | sha256 |
|---|---|---|---|---|---|
| `r04-gs1dm-gtin12.png` | `gs1datamatrix` | `(01)00036000291452` | none (224 × 224) | `]d2` `(01)00036000291452` | `228cfacf918288c0db7c64cce8d939c8e7b75b9e3fec73318a553b5890cb6ebf` |
| `r05-qr-dl-gtin.png` | `qrcode` | `https://id.gs1.org/01/09506000134352` | none (328 × 328) | `]Q1` `https://id.gs1.org/01/09506000134352` | `fb17c9c6b398c4e0dfc9ca8bf55de711071b12a6d9621ddd29d34c79b768bce7` |
| `r06-dm-dl-gtin.png` | `datamatrix` | `https://id.gs1.org/01/09506000134352` | none (272 × 272) | `]d1` `https://id.gs1.org/01/09506000134352` | `085b6cbde75fea8fa489999ef8f6baf6114cd25a927525a524335c03f855c214` |
| `r07-qr-dl-gtin-reversed.png` | `qrcode` | `https://id.gs1.org/01/09506000134352` | `backgroundcolor: '000000', barcolor: 'FFFFFF'` (328 × 328) | `]Q1` `https://id.gs1.org/01/09506000134352` | `0f65804e2b4e1688b9342959e5c4e1a77f5545f4bdd62030cd99abf9dec9f734` |
| `r08-gs1dm-gtin12-reversed.png` | `gs1datamatrix` | `(01)00036000291452` | `backgroundcolor: '000000', barcolor: 'FFFFFF'` (224 × 224) | `]d2` `(01)00036000291452` | `f7e94ef5f2800017d25366002ff10f340b6b65aaaf75b3b6ba392afa4a658f4d` |
| `r10-databar-expanded-stacked-gtin.png` | `databarexpandedstacked` | `(01)09506000134352` | none (500 × 380) | `]e0` `(01)09506000134352` | `807e8b31a3ac5e3451791f06a774242ffc720506b40daf3b83f02f1a70939ef7` |
| `r11-dm-not-gs1.png` | `datamatrix` | `INT-4827-A` | none (208 × 208) | `]d1` `INT-4827-A` | `870c9ca15615adec70a1482c582a517e3bd326fa55420a3b801ca59032fb321f` |
| `r12-qr-url.png` | `qrcode` | `https://qrcode-ai.com/p/4827` | none (328 × 328) | `]Q1` `https://qrcode-ai.com/p/4827` | `59ae8edfe362ed95848379c588ad3b308231e68dcb02d1547aef656248c7fdc0` |
| `r13-gs1dm-gtin-expiry.png` | `gs1datamatrix` | `(01)00036000291452(17)271231` | none (240 × 240) | `]d2` `(01)00036000291452(17)271231` | `dff1907151b7acf395b2fae6e6bb263ecadbf08dbe1673e84c39f1e3cd4fcc28` |
| `r14-gs1dm-expiry-first.png` | `gs1datamatrix` | `(17)271231(01)00036000291452` | none (240 × 240) | `]d2` `(17)271231(01)00036000291452` | `697c2d48e2aaf2abf364b9593ee126efd4cb4a6e8368771e3c9281c2dce5dcc5` |
| `r15-gs1dm-gtin-expiry-lot.png` | `gs1datamatrix` | `(01)00036000291452(17)271231(10)L4827` | none (240 × 240) | `]d2` `(01)00036000291452(17)271231(10)L4827` | `438136410b9078bdbec110f52dfe6b8eeca5affa3845202a515efad96792a13e` |
| `r16-gs1dm-lot-before-serial.png` | `gs1datamatrix` | `(01)00036000291452(10)L4827(17)271231(21)S1001` | none (256 × 256) | `]d2` `(01)00036000291452(10)L4827(17)271231(21)S1001` | `4ead4e34b1d8f76264996f40da913b8b0b29207acbe35c91c8558e4a211cb3b7` |
| `r17-gs1dm-net-weight.png` | `gs1datamatrix` | `(01)00036000291452(3202)000750(17)271231` | none (240 × 240) | `]d2` `(01)00036000291452(3202)000750(17)271231` | `ef28e376d9e3b64b3b951e038722b7bd9e0dd99ef4c92c366d77b8f9ac3d7442` |
| `r18-qr-dl-expiry.png` | `qrcode` | `https://id.gs1.org/01/09506000134352?17=271231` | none (328 × 328) | `]Q1` `https://id.gs1.org/01/09506000134352?17=271231` | `ccca9271d8302664f2bf122e6a721b97eadcbdb6ab2bcbe393ea1d88e6fd8cad` |
| `r19-qr-dl-variant.png` | `qrcode` | `https://id.gs1.org/01/09506000134352/22/V2?17=271231` | none (360 × 360) | `]Q1` `https://id.gs1.org/01/09506000134352/22/V2?17=271231` | `1b1d9c43e2133070c5d1ce825d343e65f241bd737cbab2ff79a67692cc3103b1` |
| `r20-qr-dl-lot.png` | `qrcode` | `https://id.gs1.org/01/09506000134352/10/L4827?17=271231` | none (360 × 360) | `]Q1` `https://id.gs1.org/01/09506000134352/10/L4827?17=271231` | `f27d41142eb79ea890ff7448276f5a29b4ee199b1229dbcf31e21d0cbbe85545` |
| `r21-qr-dl-lot-serial.png` | `qrcode` | `https://id.gs1.org/01/09506000134352/10/L4827/21/S1001?17=271231` | none (360 × 360) | `]Q1` `https://id.gs1.org/01/09506000134352/10/L4827/21/S1001?17=271231` | `6c082bdaa3174f76c047146d69769a73d85037612423768d425426bbac841f5c` |
| `r22-qr-dl-net-weight.png` | `qrcode` | `https://id.gs1.org/01/09506000134352?17=271231&3202=000750` | none (360 × 360) | `]Q1` `https://id.gs1.org/01/09506000134352?17=271231&3202=000750` | `2b303dd68dda9f4b1c43eb60f98d15d6848c4de840df1ad219547487209bd21f` |
| `r23-dm-dl-expiry.png` | `datamatrix` | `https://id.gs1.org/01/09506000134352?17=271231` | none (288 × 288) | `]d1` `https://id.gs1.org/01/09506000134352?17=271231` | `f1b2408a96e73dd4607fbbd2fcc33651584121625af83435c14877ac8d707d57` |
| `r24-dm-dl-variant.png` | `datamatrix` | `https://id.gs1.org/01/09506000134352/22/V2?17=271231` | none (304 × 304) | `]d1` `https://id.gs1.org/01/09506000134352/22/V2?17=271231` | `44e0d897e064a4852524e312529f4a0df0beed5272fb697999c57f2f54cb0ab9` |
| `r25-dm-dl-lot.png` | `datamatrix` | `https://id.gs1.org/01/09506000134352/10/L4827?17=271231` | none (304 × 304) | `]d1` `https://id.gs1.org/01/09506000134352/10/L4827?17=271231` | `903d1a63a4370e60acfb140fa5c60997b0848570ffa7870a20d93c6967f88178` |
| `r26-dm-dl-lot-serial.png` | `datamatrix` | `https://id.gs1.org/01/09506000134352/10/L4827/21/S1001?17=271231` | none (352 × 352) | `]d1` `https://id.gs1.org/01/09506000134352/10/L4827/21/S1001?17=271231` | `fb95a7993f84f7848c410692d06410b736c4d867216f6b4a1d97d1f2baf9723a` |
| `r27-dm-dl-net-weight.png` | `datamatrix` | `https://id.gs1.org/01/09506000134352?17=271231&3202=000750` | none (304 × 304) | `]d1` `https://id.gs1.org/01/09506000134352?17=271231&3202=000750` | `2fa379ab91c8c0c34e9b8570e03d1cd0b27d3ce39d4af8522adc353e736e2ac3` |
| `part-gs1dm-full.png` | `gs1datamatrix` | `(01)00036000291452(17)271231(10)L4827(21)S1001` | none (256 × 256) | `]d2` `(01)00036000291452(17)271231(10)L4827(21)S1001` | `451d8e9a234b6367a939f7e7a213855163978243581dd5f68cc14a33584e9972` |
| `part-qr-dl-other-gtin.png` | `qrcode` | `https://id.gs1.org/01/09506000134369/10/L4827/21/S1001?17=271231` | none (360 × 360) | `]Q1` `https://id.gs1.org/01/09506000134369/10/L4827/21/S1001?17=271231` | `420a06b35269a9529a4aed3cfb006b3d3c12d03dc745e95cd90f5c07f18904bc` |

## Co-located symbols

Situations 28 to 35: a linear symbol and one or two other symbols on one
canvas, laid *beside* each other as in `../symbology/CONTENT-FIXTURES.md`
§ Occurrence fixtures, the linear symbol first. Each input is converted to
8-bit luma (every input holds only opaque black and white pixels) and pasted
on a white canvas: two symbols on `w₁ + w₂ + 80` × `max(h) + 40`, at (20, 20)
and (w₁ + 60, 20); three on `w₁ + w₂ + w₃ + 120` × `max(h) + 40`, at x = 20,
w₁ + 60 and w₁ + w₂ + 100, y = 20. Saved by Pillow 12.3.0 with
`optimize=True`; composing again gave the same bytes. zxing-cpp 3.1.1 finds
every symbol of each.

| File | Symbols, left to right | Size | zxing-cpp reads | sha256 |
|---|---|---|---|---|
| `r28-upca-gs1dm.png` | `../symbology/upca.png`, `r04-gs1dm-gtin12.png` | 624 × 264 | `]E0` `0036000291452`; `]d2` `(01)00036000291452` | `e475590c20baf842c9beedf99cc9caccd5272675bb714b422bce1bc61f92441c` |
| `r29-ean13-qr-dl.png` | `../symbology/ean13.png`, `r05-qr-dl-gtin.png` | 728 × 368 | `]E0` `9506000134352`; `]Q1` `https://id.gs1.org/01/09506000134352` | `9b2340f58d5fb54351623060fdb6c225365eab96fcfa72337bb79ce3d62a6865` |
| `r30-ean13-dm-dl.png` | `../symbology/ean13.png`, `r06-dm-dl-gtin.png` | 672 × 312 | `]E0` `9506000134352`; `]d1` `https://id.gs1.org/01/09506000134352` | `ab3fac7d81f16284d194bc5fbe4c48b31799e837a6d9a51e54f86cde10fd98bf` |
| `r31-upca-gs1dm-full.png` | `../symbology/upca.png`, `part-gs1dm-full.png` | 656 × 296 | `]E0` `0036000291452`; `]d2` `(01)00036000291452(17)271231(10)L4827(21)S1001` | `4f3b6a7708818e3dfdd24703b45d772b7db353c101acf6a4fbcdd93233e3802b` |
| `r32-ean13-qr-dl-full.png` | `../symbology/ean13.png`, `r21-qr-dl-lot-serial.png` | 760 × 400 | `]E0` `9506000134352`; `]Q1` `https://id.gs1.org/01/09506000134352/10/L4827/21/S1001?17=271231` | `7d8cca98e7b902b67058680156d86dce7be4813dc598ddda97407d4e8eeaa494` |
| `r33-ean13-qr-dl-dm-not-gs1.png` | `../symbology/ean13.png`, `r21-qr-dl-lot-serial.png`, `r11-dm-not-gs1.png` | 1008 × 400 | `]E0` `9506000134352`; `]Q1` `https://id.gs1.org/01/09506000134352/10/L4827/21/S1001?17=271231`; `]d1` `INT-4827-A` | `e0a2b139f56501a9d2a1d3541b6746af7b4cf50359552dea1a5c028d0d7f0c22` |
| `r34-ean13-qr-dl-qr-url.png` | `../symbology/ean13.png`, `r21-qr-dl-lot-serial.png`, `r12-qr-url.png` | 1128 × 400 | `]E0` `9506000134352`; `]Q1` `https://id.gs1.org/01/09506000134352/10/L4827/21/S1001?17=271231`; `]Q1` `https://qrcode-ai.com/p/4827` | `c98df645b61d2c2783683a35cb6b3b8bcd504583ed778364d5d92a5467edfa17` |
| `r35-ean13-qr-dl-other-gtin.png` | `../symbology/ean13.png`, `part-qr-dl-other-gtin.png` | 760 × 400 | `]E0` `9506000134352`; `]Q1` `https://id.gs1.org/01/09506000134369/10/L4827/21/S1001?17=271231` | `a6d6575a215fd7c7f0ea63665e2e7cfd9dcff886a8b9de0f97b7c3cc71fe0c10` |

## The manifest

`situations.json` lists, per situation, the file, the test it mirrors and the
detections every listed profile must report (symbology, text, symbology
identifier, payload kind, conformance, GTIN), compared as a set keyed by
symbology and text. It also records what a scanner in GS1 retail mode 1 or 2
transmits for each item: its GTIN, its members and the source of the data,
keyed as `symbology:text`, the syntax and the data; and, under `suite`, how
that transmission relates to the forms the mirrored test accepts (`exact`,
`order` for the same elements in another order, `form` for the same GTIN in
another accepted form, `n/a` where the test gives none; one per item, joined
by `+`). The replay scans each file again with the scanner's `retail` option
in mode 1 and in mode 2 (spec/02 § Retail transmit mode), in every listed
profile: the `retail` block of each scan is that mode's column exactly, its
member and source keys resolved to indexes in the scan's own detections. A
scan in mode 3 is held to the mode 2 column, each pack with its label and one
transmission per member, the source's being the pack's data.

The GS1 Barcode Syntax Engine (npm `gs1encoder` 1.4.1) gives the element
string of every 2D input: it accepts each one, and each equals the `mode2`
data of its situation, element order included.
