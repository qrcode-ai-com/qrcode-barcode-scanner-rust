# README media

## Pictures of 0.14.1 scans

The `examples-*` and `formats-*` pictures of the root README, in [`../brand/`](../brand/ABOUT.md), are made
from the eight [sample scenes](../scenes/README.md) and from the nine objects below.
[scene-results.json](scene-results.json) holds the whole report and the SHA-256 of each of the seventeen
pictures. The reports come from the `qrcode-barcode-scanner` 0.14.1 package on PyPI, profile `full`,
`budget_ms: 0`. The times in them come from a busy computer and measure nothing.

| Object | Format | Exact text |
| --- | --- | --- |
| [Circuit board](objects/circuit-board.jpg) | Micro QR Code | `PCB-7Q41-R3` |
| [Sample tube](objects/sample-tube.jpg) | rMQR | `SAMPLE-0427-B` |
| [Train ticket](objects/train-ticket.jpg) | PDF417 | `RL 2207 SEAT 14C COACH 6 FARE FLEX` |
| [Tool case](objects/tool-case.jpg) | Code 39 | `KIT-0093` |
| [Cereal box](objects/cereal-box.jpg) | UPC-A | `412345678903` |
| [Pack of pastilles](objects/pastilles.jpg) | GS1 Data Matrix | `01095060001343521728063010B27A14` |
| [Business card](objects/business-card.jpg) | QR Code, contact | `MECARD:N:Fiore,Nina;` and its phone, email and website, `https://qrcode-ai.com` |
| [Wi-Fi card](objects/wifi-card.jpg) | QR Code, Wi-Fi network | `WIFI:T:WPA;S:Cafe Guest;P:flat-white-26;;` |
| [Cinema ticket](objects/cinema-ticket.jpg) | QR Code, event | `BEGIN:VEVENT`, title, date and place |

One more picture, [a flat white and a croissant](objects/coffee-without-code.jpg), holds no code: it is the right side of
the [cafe scene](../scenes/cafe.jpg), without its menu card. `qrscan` 0.14.1 finds nothing in it and exits with 1. The
package READMEs use it to show what a scan returns when there is nothing to read.

An image model painted the settings with blank labels. The labels were then typeset and printed onto the
paper of the picture, in its own perspective and light, with codes from a generator: no image model drew a
code. Every brand, person, train and event is invented. The phone number is in the range the French
regulator keeps for films, the UPC-A is in the range GS1 keeps for use inside one company, and the GTIN is
the GS1 example number. The objects are project-authored and under the MIT License of this repository.

In the README pictures, a QR code or another matrix code is outlined on its measured corners, and a barcode
is underlined between its two measured ends. The colours and the numbers are presentation. The animation
replays reports: it is not a camera, and it does not measure the speed of a scan.

## Earlier illustrations, 0.11

The illustrations of this section use versioned scanner fixtures and actual local scans from
the 0.11 development artifact. The animation is a **post-decode visualization
of a static report**, not a physical-camera recording or a capture of the camera
example's interface. It illustrates selecting occurrences from an existing
report. It does not measure real-time tracking, frame rate or scan latency.

| Asset | Content |
| --- | --- |
| [hero.png](hero.png) | Editorial illustration made from the clean QR, artistic QR and Code 128 fixtures. The perspective cards are a composition, not measured scan geometry or a camera UI. |
| [gallery.png](gallery.png) | Twelve fixture examples: clean/artistic QR, Micro QR, rMQR, Data Matrix, GS1 Data Matrix, centered Aztec, PDF417, Code 128, EAN-13, Code 39 and UPC-A. Each source fixture decoded as its labelled format. |
| [payloads.png](payloads.png) | Public QR fixtures carrying Wi-Fi, MECARD, SMS and GS1 Digital Link content. Showing a decoded payload does not execute it. |
| [mixed-codes.png](mixed-codes.png) | Actual full-profile results for QR `https://qrc-ai.com/76xMa` beside Code 128 `STOCK-4827`. |
| [scan-replay.gif](scan-replay.gif) | Six-second selection visualization: two physical copies of one QR payload and one Code 128. |
| [scan-replay.mp4](scan-replay.mp4) | The same six-second visualization, H.264 / yuv420p, no audio. |
| [scan-replay-poster.png](scan-replay-poster.png) | Still frame selecting the Code 128. |
| [scan-results.json](scan-results.json) | Exact reports, source fixture hashes and development-artifact provenance for all eighteen fixtures. |
| [qr-website.png](qr-website.png) | QR link encoding `https://qrcode-ai.com/`. |
| [qr-scanner.png](qr-scanner.png) | QR link encoding `https://qrcode-ai.com/en-US/qr-code-scanner`. |
| [barcode-scanner.png](barcode-scanner.png) | QR link encoding `https://qrcode-ai.com/en-US/barcode-scanner`; this link code is a QR, not a linear barcode. |

The QR outlines use the engine's measured quadrilaterals. The Code 128 is drawn
as the measured **segment**, with its two endpoints; it is not expanded into an
invented rectangular extent. The two identical QR copies remain two
occurrences of one decoded content. The replay dims and blurs the scene outside
a selected measured QR quadrilateral. A barcode remains a segment, without an
invented rectangular focus mask. Colors and selection controls are
illustrative presentation, not object recognition or a new scanner capability.

### Where the root README showed them

From 18 November to 22 December 2026 the root README showed these fixtures and recorded reports through the
earlier `examples-*` GIF and PNG pictures in [`../brand/`](../brand/ABOUT.md). Since then it shows the
pictures of the first section. The README of the tags 0.12.0 to 0.14.1 names those GIF and PNG files on
`main`: the gallery and the payloads there now hold the new pictures, and the animation is still the
earlier one. Only the README of the tag 0.11.0 names the pictures of the table, which are an earlier
rendering; they stay here with their generator.

### Provenance

- Source revision: `5767d3d262421037a1ae2c75824cac59c078a102`.
- Engine version: `0.11.0`, development build, not a tagged/public package release.
- Producer: [npm rehearsal 41695982902](https://github.com/qrcode-ai-com/qrcode-barcode-scanner/actions/runs/41695982902), artifact `npm-wasm-tarball` / `13263444117`.
- Tarball SHA-256: `02b5ef3e31274f2032ff88701553334bfda8b8fd4136198f4e2a757b6b95737c`.
- WASM SHA-256: `a5d684cec3863e210bbb7f473267dcf07a8321ff57bf17a321af58f5d261ab68`.
- Every scan uses profile `full`, `budget_ms: 0`; recorded budget/saturation flags are false.
- The three generated link codes are decoded and recorded separately under `generated_qr_links`; their content matches the three exact canonical URLs. Page reachability is separate from QR decoding.
- Original fixture provenance at the recorded revision: [symbology fixtures](https://github.com/qrcode-ai-com/qrcode-barcode-scanner/blob/5767d3d262421037a1ae2c75824cac59c078a102/fixtures/symbology/CONTENT-FIXTURES.md), [consumer truth](https://github.com/qrcode-ai-com/qrcode-barcode-scanner/blob/5767d3d262421037a1ae2c75824cac59c078a102/fixtures/consumer-truth.json) and [corpus](https://github.com/qrcode-ai-com/qrcode-barcode-scanner/blob/5767d3d262421037a1ae2c75824cac59c078a102/corpus.toml).

The recorded reports remain available in this repository when the CI artifact
expires. They establish these fixture observations, not universal recall or
physical-device qualification. In particular, the centered Aztec example does
not remove the documented off-center Aztec limitation.

### Rebuild

Use Python with Pillow, Node and ffmpeg. Fresh link-code generation also uses
Python's `qrcode` package; recorded replay does not. No Rust compilation, registry install
or network request is performed by the generator. Pass a checkout containing
the 0.11 fixtures explicitly when rebuilding from another branch:

```sh
python3 scripts/readme-media.py \
  --source /path/to/scanner-0.11-checkout \
  --recorded
```

The recorded mode checks every fixture hash before rendering. To collect new
reports instead, supply an already extracted, inspected WASM package and its
producer information:

```sh
python3 scripts/readme-media.py \
  --source /path/to/scanner-0.11-checkout \
  --package /path/to/extracted/package \
  --artifact-url https://github.com/qrcode-ai-com/qrcode-barcode-scanner/actions/runs/RUN_ID \
  --tarball-sha256 TARBALL_SHA256
```

The generator verifies the WASM hash against the package's `build-info.json`,
checks the expected formats, requires both mixed-scene contents and the three
physical occurrences, and preserves the actual report geometry. Public output
contains no local filesystem paths. Display type uses Onest when installed, with SF Pro body type and a system mono. Fonts fall back to Arial/DejaVu;
pixel-identical rendering across operating systems is not promised.
