# README media

## Pictures of 0.14.2 scans

The `examples-*` and `formats-*` pictures of the root README, in [`../brand/`](../brand/ABOUT.md), are made
from the eight [sample scenes](../scenes/README.md) and from the nine objects below.
[scene-results.json](scene-results.json) holds the whole report and the SHA-256 of each of the seventeen
pictures. The reports come from the `qrcode-barcode-scanner` 0.14.2 package on PyPI, profile `full`,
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
the [cafe scene](../scenes/cafe.jpg), without its menu card. `qrscan` 0.14.2 finds nothing in it and exits with 1. The
package READMEs use it to show what a scan returns when there is nothing to read.

An image model painted the settings with blank labels. The labels were then typeset and printed onto the
paper of the picture, in its own perspective and light, with codes from a generator: no image model drew a
code. Every brand, person, train and event is invented. The phone number is in the range the French
regulator keeps for films, the UPC-A is in the range GS1 keeps for use inside one company, and the GTIN is
the GS1 example number. The objects are project-authored and under the MIT License of this repository.

In the README pictures, a QR code or another matrix code is outlined on its measured corners, and a barcode
is underlined between its two measured ends. The colours and the numbers are presentation. The animation
replays reports: it is not a camera, and it does not measure the speed of a scan.

## Names that earlier versions show

The README of the tag 0.11.0 loads eight pictures of this folder from `main`. They now show the photographed
scenes, so that an old page and a current one look alike.

| File | What it shows |
| --- | --- |
| [hero.png](hero.png) | A still of the animated hero of the root README. |
| [gallery.png](gallery.png) | Twelve codes on objects, the picture `examples-gallery-light.webp`. |
| [payloads.png](payloads.png) | Link, Wi-Fi, contact, event and GS1 payloads, the picture `examples-payloads-light.png`. |
| [mixed-codes.png](mixed-codes.png) | The two codes of the parcel, the picture `examples-mixed-light.png`. |
| [scan-replay.gif](scan-replay.gif) | The five codes of the market and the QR code of the concert, the animation `examples-replay-light.gif`. |
| [qr-website.png](qr-website.png) | The QR code of the [market scene](../scenes/market.jpg), which opens `https://qrcode-ai.com`. |
| [qr-scanner.png](qr-scanner.png) | The QR code of the [concert scene](../scenes/concert.jpg), which opens `https://qrcode-ai.com/qr-code-scanner`. |
| [barcode-scanner.png](barcode-scanner.png) | The QR code of the [museum scene](../scenes/museum.jpg), which opens `https://qrcode-ai.com/barcode-scanner`. |

The illustrations of 0.11, their recorded reports and the program that drew them are in the source of the tag
[v0.11.0](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/v0.11.0/docs/assets/readme).
