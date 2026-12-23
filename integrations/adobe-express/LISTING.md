# QR Code & Barcode Scanner

Version 0.1.10 replaces 0.1.9, which Adobe reviewed on 22 December 2026 and returned with seven requests. It was submitted on 22 December 2026 and is in review; no version is public. Its exact source is commit `b4f0b7c5` of this repository: a build from it gives the submitted ZIP, byte for byte, SHA-256 `a3cbe7e1f25d02b44c0b743e045e4c8c62c9c7317b64fd97b13e1151dbd88a4e`. Do not change that ZIP or submit another one before Adobe answers. This folder holds 0.1.11, the next version, not submitted.

QR Code AI is the publisher. Adobe does not accept an ampersand in the title. Use the accepted 23-character title in the listing and keep the full name in the panel. The [manifest reference](https://developer.adobe.com/express/add-ons/docs/references/manifest/) defines the optional name as a development label. This package omits it.

| Field | Limit | Value |
| --- | --- | --- |
| Add-on name | 25 | `QR Code Barcode Scanner` |
| Summary | 50 | `Check QR codes and barcodes before you print` |
| Keywords | 100 | `QR code scanner, QR code reader, barcode scanner, barcode reader, Data Matrix, Code 128, EAN-13, UPC` |
| Publisher | | QR Code AI |
| Price | | Free |
| Panel languages | | 43 bundled dictionaries covering 51 regional settings with automatic host detection |
| Support | | contact@qrcode-ai.com |
| Help | | https://qrcode-ai-com.github.io/support/#adobe-express |
| Privacy | | https://qrcode-ai-com.github.io/privacy/#adobe-express |
| Terms | | https://qrcode-ai-com.github.io/terms/#adobe |

**Full description** (979 characters)

```text
Check what a QR code or barcode says before you print a poster, menu or label.

Scan the current page, the first 20 pages of your design, or an image file (PNG, JPG, JPEG, WebP or GIF, up to 32 MB). Each code appears with its format and decoded text.

- Paste the link or product number you expect: each code shows Matches or Differs.
- Copy a decoded value, or open a web address in a new tab.
- Choose Full to find the most codes, Fast for clear codes, or Frame for one quick pass.

It reads 20 formats, including QR Code, PDF417, Code 128 and EAN-13. Your pages and files stay in your browser, and no separate account is needed.

Scan the printed copy with a phone:
https://qrcode-ai.com/en-US/qr-code-scanner/app
https://qrcode-ai.com/en-US/barcode-scanner/app
Or with a webcam:
https://qrcode-ai.com/en-US/qr-code-scanner
https://qrcode-ai.com/en-US/barcode-scanner
Make a new code:
https://qrcode-ai.com/en-US/qr-code-generator
https://qrcode-ai.com/en-US/barcode-generator
```

**Release notes** (473 characters)

```text
- Read counts in your own grammar: 1 code found, 2 codes found, in 43 languages.
- Scroll the whole panel at once. Long results and the full report no longer scroll on their own.
- See the site that a decoded link opens when its address is written in look-alike letters.
- An address that hides a user name or an invisible character is shown as text, not as a link.
- Find the QR Code AI tools in your language in more regions, such as Argentina, Switzerland and Australia.
```

## Package

| Field | Value |
| --- | --- |
| File | `build/qrcode-barcode-scanner-adobe-express-0.1.11.zip` |
| Size | 3,623,278 bytes |
| SHA-256 | `e1dc9ceaeddcd415edd29ad826b2f30f92bef06d5762335629c4c6190b1a793f` |

See [build instructions](README.md) and [licenses](LICENSE-NOTES.md). The open-source scanner uses engine 0.14.1, reads preview renditions and requires no separate account. It uses no generative AI.

## Artwork and review

Run `npm run listing` to export both brand images and two 1360 × 800 captures from Adobe Express. The first shows the Alta Mar poster and its sample URL. The second shows the Melo citrus label and its Code 128 value. Both images are tested against the packaged worker in Full, Fast and Frame.

Both captures show version 0.1.10 in Adobe Express, taken on 22 December 2026. The results of 0.1.11 are worded otherwise, so take them again before it is submitted: Adobe asks for pictures of the interface as it is. Pictures from the test page do not go to the store.

For the new pair, put one of [the sample scenes](../../docs/assets/scenes/README.md) on each page of a 1500 × 1000 design, edge to edge: `concert.jpg`, whose QR code opens `https://qrcode-ai.com/qr-code-scanner`, then `drink.jpg`, whose EAN-13 is `2400482700159`. Type that value in Expected text, choose Scan this page, and capture 1360 × 800 without the top bar of Adobe Express. Reduced to 700 pixels wide on such a picture, both codes are read by the three profiles. Then change the names and the values in `scripts/listing-assets.mjs` and `test/unit.test.mjs`.

The public description is in US English. Adobe lists the supported panel languages separately. Add Welsh to that list: the panel has a Welsh dictionary. Every reader gets the six tool links, in the reader's language when the site has pages in it, else in English.
