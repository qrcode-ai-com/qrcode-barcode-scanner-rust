# Content fixtures — provenance

Synthetic symbols for the exact-content rows of
`crates/qrcode-ai-scanner/tests/exact_content.rs` (spec/01 § Content): non-QR
`raw` (the decoding engine's reading), Micro QR and rMQR Kanji. Every payload
is public test text. They are test inputs, not corpus entries: corpus.toml
does not list them.

Writers: zxing-cpp 3.1.1 (Python binding, `zxingcpp.create_barcode`, then
`to_image` saved as PNG through Pillow) and segno 1.6.6
(`segno.make_micro(text, mode='kanji')`, `save(path, scale=10, border=4)`).
Text written as UTF-8 bytes means `create_barcode(text.encode('utf-8'), …)`.

| File | Writer | Content | Parameters | sha256 |
|---|---|---|---|---|
| `datamatrix-utf8-url-japanese.png` | zxing-cpp, DataMatrix | UTF-8 bytes of `https://qrc-ai.com/日本語テスト` | `to_image(scale=8)` | `2cb024fb858ff68857631e08bc152132f0b9fe61f58971ac146ee7ce7d2a7efe` |
| `datamatrix-utf8-cafe.png` | zxing-cpp, DataMatrix | UTF-8 bytes of `Café crème brûlée` | `to_image(scale=8)` | `32f99b137033977c7559092b22dc425634fe7fd0c842a9db47cc14e1c9e9e7e7` |
| `datamatrix-utf8-url-cafe.png` | zxing-cpp, DataMatrix | UTF-8 bytes of `https://qrc-ai.com/café` | `to_image(scale=8)` | `4186f4f8b4e5db4d168e21100f3ef35a763368c2c27c08c94fe51ed6d4d730b6` |
| `datamatrix-pair-japanese.png` | zxing-cpp, DataMatrix ×2 | UTF-8 bytes of `https://a.example/日本語テスト` and `https://b.example/日本語テスト` | each `to_image(scale=8)`, converted to luma; canvas `w₁ + w₂ + 80` × `max(h) + 40`, white; pasted at (20, 20) and (w₁ + 60, 20) | `82e9db9525008438852995c8ec12bc061b8af4b4a4b4196f15e2e98404879755` |
| `pdf417-utf8-cafe.png` | zxing-cpp, PDF417 | UTF-8 bytes of `Café crème brûlée` | `to_image(scale=4)` | `3c3bf3c004abc7e2028ea3b18a22499c06cf0c4f0b35e04048cade8990e447c4` |
| `databar-gtin.png` | zxing-cpp, DataBar | `09506000134352` | `to_image(scale=4, add_quiet_zones=True)` | `026567259bfd62ffeccad16af1db7baff651436a4e6746ce795f8ad8a0614157` |
| `rmqr-url-kanji.png` | zxing-cpp, RMQRCode | `https://qrc-ai.com/日本` (the writer encodes 日本 in Kanji mode, no ECI) | `to_image(scale=6, add_quiet_zones=True)` | `97bcf495768b09cbcdd870deeac2497c03d7d4bebc90adfba81b5e667797995b` |
| `microqr-kanji-nihongo.png` | zxing-cpp, MicroQRCode | `日本語` (Kanji mode) | `to_image(scale=6, add_quiet_zones=True)` | `037e356ac1b9727bcba76ae4efc3c80f4e8b8bd6f2dfc3fe174cb44ab3153a7a` |
| `microqr-kanji-yamada.png` | segno, M3-M | `山田` (Shift JIS 8E 52 93 63) | `make_micro('山田', mode='kanji')` | `88be141cda9d6c27fe5c2044205b79b5261b46adb11a206385530ec5324c08d1` |
| `microqr-kanji-yamamoto.png` | segno, M3-M | `山本` (8E 52 96 7B) | `make_micro('山本', mode='kanji')` | `d6e6d7590f4374a031146bf7ba908c8aa3755639cb19a95a23e64cfe15f70cea` |
| `microqr-kanji-nihon.png` | segno, M3-M | `日本` (93 FA 96 7B) | `make_micro('日本', mode='kanji')` | `0f946999b2d65a63f4d6540dca0bd8d11ac91813cd4e8374cb1456732e8e5cd9` |
| `microqr-kanji-tesuto.png` | segno, M3-M | `テスト` (83 65 83 58 83 67) | `make_micro('テスト', mode='kanji')` | `554ff99dc319d0e793d5d34abab9f8bd30decc4a92d1b5080829e56b3ee131ed` |
| `datamatrix-gs1-fnc1.png` | zxing-cpp, DataMatrix, GS1 (FNC1 in first position; zxing-cpp reads it back as `]d2`) | `(01)09506000134352(10)AB12` | `create_barcode(…, gs1=True)`, `write_barcode_to_image(scale=8)`, 16 px white border, 8-bit greyscale PNG | `11b2ba0fb1b9d4cd7e547055c09d6b8cf2e6c4c771a7d5bb6fea28e62bbe1228` |
| `upce.png` | zxing-cpp, UPCE | `01234565` (number system 0, check digit 5; zxing-cpp's reader returns the expanded GTIN `0012345000065`, the writer input is the 8-digit UPC-E) | `to_image(scale=4, add_quiet_zones=True)`, converted to luma (268 × 220) | `397c6c02f8974b64e27c52fa927c8efb46dc3ffbc5351286e1fe63fce0719e90` |

`datamatrix-gs1.png` (a corpus fixture) is not GS1 mode: it carries the
element string after a literal GS character, with no FNC1 codeword.

## Occurrence fixtures

Inputs of `crates/qrcode-ai-scanner/tests/occurrences.rs` (spec/01
§ Occurrences): where a reader's geometry lies, or why it publishes none.
Same writer, zxing-cpp 3.1.1: `create_barcode(text, format)`, then
`to_image(scale=s, add_quiet_zones=True)` converted to luma. Two symbols
*beside* each other: canvas `w₁ + w₂ + 80` × `max(h) + 40`, white, pasted at
(20, 20) and (w₁ + 60, 20). *Stacked*: canvas `max(w) + 40` × `h₁ + h₂ + 60`,
pasted at (20, 20) and (20, h₁ + 40). Saved by Pillow with `optimize=True`.

| File | Symbols | Layout | sha256 |
|---|---|---|---|
| `maxicode-over-code128.png` | MaxiCode `MAXI-4827` (scale 2) above Code 128 `STOCK-4827` (scale 2) | stacked, 359 × 478 | `27c8f262a060e2f0b384e2e2523cbc35a99c7d3851afa6237103408a1c82a0d8` |
| `ean13-addon5-code128.png` | EAN-13 `5901234123457` with the add-on `12345` (written as `5901234123457+12345`, scale 3), then Code 128 `STOCK-4827` (scale 3) | beside, 1037 × 205 | `58e6e142bde63671684b931258a1f32618184e27565b99330c995696e4733440` |
| `codabar.png` | Codabar `A40156B` (scale 3; read back as `40156`) | alone, 276 × 150 | `5efff3c933372e70262d054d6ff12d674e50172468ed6d12694805c9c8e0486b` |
| `telepen.png` | Telepen `TELEPEN-4827` (scale 3) | alone, 780 × 150 | `f54a1bb0deb2ae7239bb71df262f9bb7c0bb4f03e13145ee6981bf0c347ccbff` |

Bars measured from the pixels (columns of dark pixels, inclusive): in
`ean13-addon5-code128.png` the main symbol 53–337, its add-on 359–499 and the
Code 128 585–986; in `maxicode-over-code128.png` the MaxiCode rows 30–327 and
the Code 128 rows 358–457.

## Linear and mixed-family regression fixtures

Inputs of `crates/qrcode-ai-scanner/tests/linear_formats.rs`,
`tests/mixed_symbols.rs`, the engine's unit tests and the packed WASM
consumer. Writer: bwip-js 4.11.4, `bwipjs.toBuffer(options)`. Each bwip-js
row was regenerated with those options and matched the committed bytes.

| File | Writer | Content | Parameters | sha256 |
|---|---|---|---|---|
| `code128-stock-4827.png` | bwip-js, `code128` | `STOCK-4827` | `scale: 3, height: 25, padding: 16, backgroundcolor: 'FFFFFF'` (498 × 310) | `a40f82c781ed634c99abbcac1801b7c5601d60819e39ecac537d4abbc0ab3b21` |
| `mixed-code128-qr.png` | the row above and a QR (`https://qrc-ai.com/76xMa`), composed in Chrome | `STOCK-4827` and `https://qrc-ai.com/76xMa` | white canvas `w₁ + w₂ + 144` × `max(h) + 96`; the Code 128 at (48, ⌊(H − h₁) / 2⌋), the QR at (w₁ + 96, ⌊(H − h₂) / 2⌋); `canvas.toDataURL('image/png')`, stored as RGB (1666 × 1120) | `c636e8d56df483ff1ec06dbe9b5bcba226c579f8fc1c3d10c4ccf4e100762ec8` |
| `code39-short-j.png` | bwip-js, `code39` | `J`, no optional check character | `scale: 3, height: 16, padding: 16, backgroundcolor: 'FFFFFF'` (238 × 233) | `190388184b2851d2b93e0187a585836b857387367df5b5bb7a4a34434c2f7340` |
| `code93-bwipp-checked.png` | bwip-js, `code93` | `SCANNER-93` with the C and K check characters | `scale: 4, padding: 12, backgroundcolor: 'FFFFFF', includecheck: true` (604 × 385) | `2aaec1b0c11ab80b3387be94f40386403ce3ddf3917510e83bbcf93a6db9f3b4` |
| `databar-expanded-bwipp-regression.png` | bwip-js, `databarexpanded` | `(01)09506000134352(10)DEMO` | `scale: 4, padding: 12, backgroundcolor: 'FFFFFF'` (892 × 233) | `1a25822c10eb5aaef326cacbc665d0c7b9e9ab7777ad14a99c2c5f8b90d7c08d` |
| `databar-small-regression.png` | zxing-cpp, DataBar: a byte copy of `databar-gtin.png` | `09506000134352` | as `databar-gtin.png` (384 × 200) | `026567259bfd62ffeccad16af1db7baff651436a4e6746ce795f8ad8a0614157` |

The composite's PNG bytes depend on the browser's encoder: a fresh render
gives the same pixels and other bytes, so only this sha256 names the file.

### GS1 linear carriers

Inputs of the `p1` to `p9` rows of `tests/exact_content.rs` and of the
engine's GS1-128 unit test (spec/05 § Symbology-aware routing, spec/01
§ `fnc1`). Same writer, bwip-js 4.11.4, `bwipjs.toBuffer(options)` with
`scale: 4, paddingwidth: 12, paddingheight: 12, backgroundcolor: 'FFFFFF'`
plus the options listed; each was regenerated with those options and
matched the committed bytes. zxing-cpp 3.1.1 (`zxingcpp.read_barcodes`)
reads each back with the symbology identifier and text listed, the
independent reading the tests pin against.

| File | `bcid` | Input | Extra options (size) | zxing-cpp reads | sha256 |
|---|---|---|---|---|---|
| `gs1-128-lot-then-serial.png` | `gs1-128` | `(01)09506000134352(10)ABC123(21)SER42` | none (1336 × 241) | `]C1` `(01)09506000134352(10)ABC123(21)SER42` | `ee3a5ca28fb9fd98b58edce75fb749ddc6c46c968eb3fe7610f7fd8e29bfd52c` |
| `gs1-128-lot-first.png` | `gs1-128` | `(10)ABC123(01)09506000134352(21)SER42` | none (1336 × 241) | `]C1` `(10)ABC123(01)09506000134352(21)SER42` | `28dbac5362d26237dca8afe099e1f7f116751272aeba0efb549ea44892d0a734` |
| `databar-stacked-omni-gtin.png` | `databarstackedomni` | `(01)09506000134352` | none (296 × 372) | `]e0` `(01)09506000134352` | `2a9ea577cecd150e87c2c2cc463ff4045e17df68adf9b5be9ec24bbeb5b40396` |
| `databar-expanded-stacked-lot-serial.png` | `databarexpandedstacked` | `(01)09506000134352(10)ABC123(21)SER42` | `segments: 4` (504 × 676) | `]e0` `(01)09506000134352(10)ABC123(21)SER42` | `c35378b1e568353f4e858d05b37478b349bda06a227b880efc71f4a9f3665e6d` |
| `itf-14-digits-bad-check.png` | `interleaved2of5` | `09506000134351` (14 digits, wrong check digit) | none (636 × 385) | `]I0` `09506000134351` | `01f5e55810a6f879321c5f25515bb8dc6bbc46e0a1ad86e408eedddad7d1130a` |
| `databar-omni-composite-linked.png` | `databaromnicomposite` | `(01)09506000134352\|(10)ABC123` (linkage flag set, CC-A component above) | none (496 × 256) | `]e0` `(01)09506000134352` (the linear component; the 2D component is not read) | `8ebb366f042de914286d18926bdcfabd62b57fb4f0e143d2dd031f76277c197b` |
| `databar-limited-gtin.png` | `databarlimited` | `(01)09506000134352` | none (388 × 137) | `]e0` `(01)09506000134352` | `edfa5ebf7ca399fd7234d08c381a5c955b4915ca0bc812036bd77296811307b8` |
| `databar-limited-composite-linked.png` | `databarlimitedcomposite` | `(01)09506000134352\|(10)ABC123` (linkage flag set, CC-A component above) | none (388 × 172) | `]e0` `(01)09506000134352` (the linear component; the 2D component is not read) | `ee6c7f5a209103d149dfa712993464525f47cda891874e7be1deb1430a1a8240` |

The same zxing-cpp reads `itf14.png` as `]I1` `15400141288763`, `code128.png`
as `]C0` `QRCAI-0042`, `code128-stock-4827.png` as `]C0` `STOCK-4827`,
`databar-gtin.png` as `]e0` `(01)09506000134352` and
`databar-expanded-bwipp-regression.png` as `]e0`
`(01)09506000134352(10)DEMO`.

### GS1 syntax witnesses

Inputs of the `s1` to `s11` rows of `tests/exact_content.rs` (spec/05
§ GS1 syntax, § GS1 Digital Link, spec/01 § `fnc1`): AIs outside the GS1
Barcode Syntax Dictionary, dates checked by its linters, FNC1 data in Aztec
Code, which is not a GS1 data carrier, and a GS1 Digital Link URI in four
symbologies that are not GS1 Digital Link carriers (`s8` to `s11`). Same
writer and base options as the GS1 linear carriers above (bwip-js 4.11.4,
`bwipjs.toBuffer(options)` with `scale: 4, paddingwidth: 12,
paddingheight: 12, backgroundcolor: 'FFFFFF'`) plus the options listed;
each of `s1` to `s7` was regenerated with those options and matched the
committed bytes. In `parsefnc` input `^FNC1` is an FNC1; in `parse` input
`^029` is the character GS (0x1D) as data; the Digital Link inputs are
plain text, with no parse option. zxing-cpp 3.1.1 reads each back with the
identifier and text listed: its text is the bracketed form when it can
resolve every AI, else the transmitted data. The PDF417 witness keeps the
`pdf417` prefix that the fixture walkers skip (rxing breaks PDF417 codeword
ties in hash order), so only its own row reads it.

| File | `bcid` | Input | Extra options (size) | zxing-cpp reads | sha256 |
|---|---|---|---|---|---|
| `d5-ai-418.png` | `qrcode` | `^FNC14189506000134352` (AI 418 is not defined) | `parsefnc: true` (264 × 264) | `]Q3` `4189506000134352` | `ae7d707b569a445fb2299872cb6c910e2163b537394588eafe4eefa26131b4b5` |
| `d5-ai-3170.png` | `qrcode` | `^FNC101095060001343523170000750` (AI 3170 is not defined) | `parsefnc: true` (264 × 264) | `]Q3` `01095060001343523170000750` | `12090144928f5e785d9771f0702b00621eabd8f350fb0262f19a052261ffd8b6` |
| `d6-date-feb-31.png` | `qrcode` | `^FNC1010950600013435217270231` (31 February) | `parsefnc: true` (264 × 264) | `]Q3` `(01)09506000134352(17)270231` | `38701afec750a0012a70926ef60a5804923033b8ac8b4adbeb739a16305c27e0` |
| `d6-date-day-00.png` | `qrcode` | `^FNC1010950600013435217271200` (day 00, allowed for AI 17) | `parsefnc: true` (264 × 264) | `]Q3` `(01)09506000134352(17)271200` | `877bba762d349738138bdac8ff5ccf844e4e74d6f54f326b59d5aaee674e94ee` |
| `d6-date-month-13.png` | `qrcode` | `^FNC1010950600013435217271331` (month 13) | `parsefnc: true` (264 × 264) | `]Q3` `(01)09506000134352(17)271331` | `10a765a7d8910eb52f7ea1ca7228780c20c0fb7725d0117bf3e09db672cfc2e1` |
| `d7-aztec-fnc1.png` | `azteccode` | `^FNC1010950600013435210ABC123^FNC121SER42` (FNC1 in first position, FLG(0)) | `parsefnc: true` (280 × 280) | `]z1` `(01)09506000134352(10)ABC123(21)SER42` | `fb94aedf33583e19512df1e3aabd1d481e856d980e126ed817609c43290524ae` |
| `d7-aztec-literal-gs.png` | `azteccode` | `^029010950600013435210ABC123` (a GS character as data, no FNC1) | `parse: true` (280 × 280) | `]z0` GS + `010950600013435210ABC123` | `219afc75002df741728c6fab7682243d7d2661243c0f513812d8445670744a3c` |
| `d8-aztec-digital-link.png` | `azteccode` | `https://id.gs1.org/01/09506000134352/10/LOT1?17=271231` (the URI of `spec/examples/gs1-digital-link.json`) | none (312 × 312) | `]z0` `https://id.gs1.org/01/09506000134352/10/LOT1?17=271231` | `b8a4c8427a160639641a61b84582bac531e39331e2c7f4e651fcf800d3a0f8bc` |
| `pdf417-digital-link.png` | `pdf417` | `https://id.gs1.org/01/09506000134352/10/LOT1?17=271231` | none (644 × 228) | `]L2` `https://id.gs1.org/01/09506000134352/10/LOT1?17=271231` | `5b09263367d438112c7d3504f0e9266643a9501f5964bb6d1523570a44239916` |
| `d8-code128-digital-link.png` | `code128` | `https://id.gs1.org/01/09506000134352` | `scale: 2` (778 × 193) | `]C0` `https://id.gs1.org/01/09506000134352` | `fb071cbf55dddb0c27857297a92e8aee22bc47891658ac3f66c5e22dcd756cf0` |
| `d8-rmqr-digital-link.png` | `rectangularmicroqrcode` | `https://id.gs1.org/01/09506000134352` | `version: 'R13x77'` (712 × 200) | `]Q1` `https://id.gs1.org/01/09506000134352` | `6b837b425a2de7b11b39b57bc842c41314c6700f0125648e0b5191d1e7a12ada` |

### Reversed reflectance and Digital Link in Data Matrix

Inputs of the `v1` to `v7` rows of `tests/exact_content.rs` and of
`gs1_digital_link_data_matrix_end_to_end` in `tests/scan_integration.rs`:
a GS1 Digital Link URI in a Data Matrix, the other carrier beside QR Code,
and two symbols rendered in reversed reflectance (light modules on a dark
ground, the quiet zone dark too). The `v` rows also invert committed
fixtures in the test, so the reversed inputs come from two independent
makers. Same writer and base options as the GS1 syntax witnesses above,
plus the options listed; the URI is that of
`spec/examples/gs1-digital-link.json`. The reversed GS1 DataMatrix was
rendered twice, a day apart, with equal bytes. zxing-cpp 3.1.1 reads each
back with the identifier and text listed.

| File | `bcid` | Input | Extra options (size) | zxing-cpp reads | sha256 |
|---|---|---|---|---|---|
| `datamatrix-digital-link.png` | `datamatrix` | `https://id.gs1.org/01/09506000134352/10/LOT1?17=271231` | none (304 × 304) | `]d1` `https://id.gs1.org/01/09506000134352/10/LOT1?17=271231` | `05854c5e6264306c64619938c23aaf273376d53c2e2f451f6193860e5e8b3536` |
| `datamatrix-gs1-reversed.png` | `gs1datamatrix` | `(01)09506000134352(10)ABC123(21)SER42` | `backgroundcolor: '000000', barcolor: 'FFFFFF'` (256 × 256) | `]d2` `(01)09506000134352(10)ABC123(21)SER42` | `913e476d5e558701dbfa48c82217cc80f761f100df2fe8e145faab20f8ea1b1c` |
| `qr-digital-link-reversed.png` | `qrcode` | `https://id.gs1.org/01/09506000134352/10/LOT1?17=271231` | `backgroundcolor: '000000', barcolor: 'FFFFFF'` (360 × 360) | `]Q1` `https://id.gs1.org/01/09506000134352/10/LOT1?17=271231` | `b4995b34fe966277cf4376691831b74cafce6c8a97f1b54a34a58ffd7781cdd4` |

### Symbology identifier witnesses

Inputs of `each_symbology_identifier_witness_reads_as_zxing_cpp_reads_it`
in `tests/exact_content.rs` and of the engine's Aztec fixture test
(spec/01 § `symbology_identifier`, § `fnc1`): one symbol per identifier
case where the decoding engine's own identifier or text differs from what
zxing-cpp transmits. Same writer and base options as the GS1 syntax
witnesses above, plus the options listed; `raw: true` input is Code 128
codeword values. zxing-cpp 3.1.1 reads each back with the identifier and
text listed (GS is the byte 0x1D it transmits).

| File | `bcid` | Input | Extra options (size) | zxing-cpp reads | sha256 |
|---|---|---|---|---|---|
| `sid-code128-aim-letter.png` | `code128` | `A^FNC1BC123` (FNC1 after one letter) | `parsefnc: true` (544 × 385) | `]C2` `ABC123` | `bdf3f77695e12455d7696148e199bbc0bd90e8dd4c9ca1c8f64dabb890b21658` |
| `sid-code128-aim-digits.png` | `code128` | `^105^037^102^100^033^034^035^017^018^019` (Start C, `37`, FNC1, Code B, `ABC123`, written as codeword values) | `raw: true` (632 × 385) | `]C2` `37ABC123` | `7dc9e8424d821e9447a0020964a3cf1118f69f9e92ff2d4bc3e34d4c0f8d5818` |
| `sid-code128-aim-digits-code-b.png` | `code128` | `^104^019^023^099^102^100^033^034^035^017^018^019` (Start B, `3`, `7`, CODE C, FNC1, Code B, `ABC123`: two Code B digits, the FNC1 read in Code C) | `raw: true` (720 × 385) | `]C2` `37ABC123` | `da55499415ae5892b2fcf99a3296ad834067cc415b81fe1a3b8b321ad8122428` |
| `sid-code128-fnc1-after-digit.png` | `code128` | `5^FNC1ABC123` (FNC1 after a lone digit) | `parsefnc: true` (588 × 385) | `]C0` `5` GS `ABC123` | `0fbcf0f77ed3c197121676b0edf391c3c725b511ad0f832c989f03e1660652ac` |
| `sid-code128-fnc1-after-punct.png` | `code128` | `!^FNC1ABC` (FNC1 after a punctuation mark) | `parsefnc: true` (456 × 385) | `]C0` `!` GS `ABC` | `338cdc2eec99ad6fd6259d207481e0f48c02f4461e8eb90ee150b6f1c90570c6` |
| `sid-code128-fnc2.png` | `code128` | `^FNC2ABC123` (FNC2 first) | `parsefnc: true` (544 × 385) | `]C0` `ABC123` | `96e860701c07671d26bd1fb9dc5340df61c8e53e080c2f0fabdbeb731e910db4` |
| `sid-aztec-aim-letter.png` | `azteccode` | `A^FNC1BC123` (FNC1 after one letter) | `parsefnc: true` (248 × 248) | `]z2` `ABC123` | `68e316d402f9a74ffcb27a9ceb746fec05d83b552fe7c29cd03c550fb5d43b39` |
| `sid-aztec-aim-digits.png` | `azteccode` | `37^FNC1ABC123` (FNC1 after two digits) | `parsefnc: true` (248 × 248) | `]z2` `37ABC123` | `895d5b9a21b3bba837e131f8257d66bde20f1566eff1f45b8e747c27bf57b982` |
| `sid-datamatrix-aim-letter.png` | `datamatrix` | `A^FNC1BC123` (FNC1 after one letter) | `parsefnc: true` (208 × 208) | `]d3` `ABC123` | `8117080bc006a48b833e78ebff9a44e4cdb92e8b3d024538ff9ca2c8fd18688e` |
| `sid-datamatrix-aim-digits.png` | `datamatrix` | `37^FNC1ABC123` (FNC1 after a digit pair) | `parsefnc: true` (208 × 208) | `]d3` `37ABC123` | `17119889e698ccd2ef52358e76e7541a830e07575e207665d1b5afca77dd5c59` |
| `sid-datamatrix-fnc1-after-digit.png` | `datamatrix` | `5^FNC1ABC123` (FNC1 after a lone digit) | `parsefnc: true` (208 × 208) | `]d1` `5` GS `ABC123` | `c8169cd352b8bd7a3e6a2be97488357feb4fef44d04887c2b1532c107b70c7b3` |
| `sid-datamatrix-fnc1-after-punct.png` | `datamatrix` | `!^FNC1ABC123` (FNC1 after a punctuation mark) | `parsefnc: true` (208 × 208) | `]d1` `!` GS `ABC123` | `cbdd4301a42e87a6fb75016b34c9de29a8f13f4e97c4c87c05489d2f6f1e0f70` |
| `sid-datamatrix-fnc1-later.png` | `datamatrix` | `AB^FNC1C123` (FNC1 after two letters) | `parsefnc: true` (208 × 208) | `]d1` `AB` GS `C123` | `73477899d4b86b51e490d56d818ee2d5f43f3fa5846b03df409994e593eed6f9` |
| `sid-datamatrix-double-fnc1.png` | `datamatrix` | `^FNC1^FNC10109506000134352` (FNC1 in first position, then another) | `parsefnc: true` (224 × 224) | `]d2` GS `0109506000134352` | `942b27bab73d52750b2a1ca642fc2d87e65ac1ce77693c9ec4239c2b0eaa00a9` |
| `sid-maxicode-mode2.png` | `maxicode` | `[)>^03001^02996152382802^029840^029001^0291Z00004951^029UPSN^02906X610^029159^0291234567^0291/1^029^029Y^029634 ALPHA DR^029PITTSBURGH^029PA^030^004` (a structured carrier message; `^030`, `^029`, `^004` are RS, GS, EOT) | `mode: 2, parse: true` (515 × 495) | `]U1` the ISO/IEC 15434 message | `56e441d92de2d296449392086ccdf6443867dc3df4e93e9b2ebbda454768fdbc` |
| `sid-itf-10.png` | `interleaved2of5` | `1234567890` (10 digits) | none (492 × 385) | `]I0` `1234567890` | `37b61f372a8bb5164785f8ae9568be89c9cebf2fa3f6ba37c870748ffc1cb743` |
| `sid-itf-14-bad-check.png` | `interleaved2of5` | `09506000134351` (14 digits, wrong check digit) | none (636 × 385) | `]I0` `09506000134351` | `01f5e55810a6f879321c5f25515bb8dc6bbc46e0a1ad86e408eedddad7d1130a` |
| `sid-rmqr-gs1.png` | `rectangularmicroqrcode` | `^FNC10109506000134352` (FNC1 in first position) | `parsefnc: true, version: 'R13x59'` (568 × 200) | `]Q3` `(01)09506000134352` | `b0838f787cc3400496c041372705c19fdf98ce11cfadb13e3ae9c2e4becbc24a` |

## Installed-package composites

Inputs of the shared truth set every installed-package consumer runs,
[`../consumer-truth.json`](../consumer-truth.json): the layouts of the
`occurrences` and `mixed_symbols` rows, as files. Written by `cargo run -p
xtask -- gen-fixtures` (re-running it is byte-identical); every symbol is
written there or by an independent maker, and pasted where its expected
geometry is known. QR symbols: the `qrcode` crate, EC M, with a four-module
quiet zone. The ECI witness of the same family is `../eci/eci4-eci26-equal-text.png`
(ECI 4 over byte A1 and ECI 26 over C4 84, both `Ą`, 5 px modules, pasted at
(40, 40) and (265, 40) on 490 × 265).

| File | Symbols | Layout | sha256 |
|---|---|---|---|
| `qr-twins-code128.png` | two identical QRs `https://qrc-ai.com/occurrences` (v3, 5 px modules) and the bwip-js Code 128 `STOCK-4827` beside them | QRs at (40, 40) and (265, 40), the Code 128 at (470, 60), 988 × 390: two contents, three occurrences | `4fe4cbd4b186dcab6f3f129b406010122975f3adf0cd8961e842ee849e4cf318` |
| `qr-small-datamatrix.png` | a QR `https://qrc-ai.com/mixed-symbols` (v3, 12 px modules) and the bwip-js 4.11.4 Data Matrix `DM-4827` (`raw({bcid: "datamatrix", text: "DM-4827", scale: 1})`, 3 px modules, four-module quiet zone) | QR at (40, 40), the Data Matrix at (1300, 240), 1600 × 600 | `645add40ae7c2524e93d86f58d35c3b3933c0b691d7ab9bac9bfae433a4beeb6` |
| `qr-small-beside-large.png` | two QRs, `https://qrcode-ai.com/large` (v3, 20 px modules) and `https://qrcode-ai.com/small` (v3, 3 px modules) | QRs at (40, 40) and (1200, 700), 1600 × 1000: the copy of 512 pixels reads the large one alone. The source of `spec/examples/small-beside-large.json`, not a row of the truth set | `2353a15f62d397068ffdf49c6268c8d088f240b37e18b7097641e16fde2904a5` |
| `qr-small-beside-ean13.png` | the shelf label of an invented bakery, drawn with Pillow 12.2.0 and segno: the EAN-13 `2001234567893` (an in-store number, 10 px modules, dark ink on white) and the QR `https://qrcode-ai.com` (v2, 3 px modules, plum on white) | EAN-13 at (110, 338), the QR at (1328, 520), 1600 × 900, 64 colours: the copy of 512 pixels reads the EAN-13 alone. The source of `spec/examples/small-beside-barcode.json`, not a row of the truth set | `69f4e6b6da8bb10c9d0511c44ff999f0c0525380ac7edd53a543394ac17dfb56` |

The red of a copy (`tests/red_ratio.rs`): `../clean/gs1-fnc1.png` at 3 pixels
a module, its dark pixels `#d00000` and its light ones white, saved by Pillow
12.2.0 as a JPEG whose colour is stored at half size
(`save(path, quality=90, subsampling='4:2:0')`).

| File | Symbol | sha256 |
|---|---|---|
| `qr-red-half-chroma.jpg` | the QR Code of `gs1-fnc1.png`, 111 × 111 | `8e7ddc104eb2d9fdea4f4dda890cdd2657b1e9982990830e302e555f55096d55` |
