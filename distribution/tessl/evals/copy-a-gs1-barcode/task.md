# Enter a carton in the stock

`pictures/carton.jpg` shows a carton of fruit with one long barcode. The stock program needs its content.

Write `carton.json` with:

- `format`: the kind of barcode
- `text`: the full text of the barcode, exactly as it was read, with any invisible separator kept as an escaped character
- `gtin`: the product number, 14 digits
- `serial`: the serial number, which follows the application identifier 21, or null if the barcode has none
