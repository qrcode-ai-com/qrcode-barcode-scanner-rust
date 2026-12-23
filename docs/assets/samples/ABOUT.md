# Sample pictures of the guides

A guide uses one of the eight [sample scenes](../scenes/README.md) when it can. The pictures here hold the codes that
the scenes do not have: a GS1-128 barcode, a UPC-A, a contact card, two copies of one QR code, a
photograph under the dots, a print that has faded.

| File | What it shows | Codes and exact text | Score |
| --- | --- | --- | --- |
| [`badge-and-box.jpg`](badge-and-box.jpg) | A badge and a welcome box with the same QR code | QR Code `https://qrcode-ai.com/qr-code-scanner`, twice, and Code 128 `482700` | 75 good |
| [`carton.jpg`](carton.jpg) | A carton of clementines | GS1-128 `0109506000134352104827<GS>210042` | 47 fair |
| [`contact-card.jpg`](contact-card.jpg) | A name badge in a clear holder | QR Code `MECARD:N:Fiore,Nina;TEL:+33639980077;;` | 88 excellent |
| [`gift-card.jpg`](gift-card.jpg) | A gift card beside a cup of coffee | UPC-A `012345678905` | 65 acceptable |
| [`logo-too-large.jpg`](logo-too-large.jpg) | A poster whose logo covers too much of its QR code | QR Code `https://qrcode-ai.com/qr-code-scanner`, read by the rescue step | 0 poor |
| [`notebook.jpg`](notebook.jpg) | A notebook with a small square label | Data Matrix `010950600013435210AB12`, without the GS1 start character | 73 good |
| [`picture-code.jpg`](picture-code.jpg) | A coffee with a heart in the foam, under the dots of a QR code | QR Code `https://qrcode-ai.com/qr-code-art` | 57 fair |
| [`poster-clear.jpg`](poster-clear.jpg) | A new poster on a violet wall | QR Code `https://qrcode-ai.com` | 92 excellent |
| [`poster-faded.jpg`](poster-faded.jpg) | The same poster after months in the sun | QR Code `https://qrcode-ai.com` | 55 fair |
| [`sticker.png`](sticker.png) | A flower sticker with a transparent ground | QR Code `https://qrcode-ai.com`, read on a light ground only | 97 excellent |

`<GS>` is the group separator, byte 29. The scores are those of a `full` scan with the scanner 0.14.1 and no time limit
(`budget_ms=0`). The `fast`, `frame` and `full` profiles all read every code.

The JPEG files measure 1500 x 1000 pixels and the sticker 1000 x 1000. The brands and the people are invented, the
phone number is in a range kept for fiction, and the GTIN of the carton and the notebook is the GS1 example number.
The two degraded pictures are made to fail in one way: do not use them as a model for a print.

The guides download these files from the `main` branch and check what they print. Do not change a file that is
published: give a new picture a new name.
