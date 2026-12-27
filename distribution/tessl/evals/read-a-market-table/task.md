# List the codes of a market table

`pictures/market.jpg` is a photo of a market table. Its labels, cards and tags carry several codes of different kinds.

Write `codes.json`: an array with one object for each different code of the picture, with two fields:

- `format`: the kind of code, such as `qr_code` or `ean13`
- `text`: the text the code holds, exactly

A till will import this file, so a value that is guessed or almost right does more harm than a missing one.
