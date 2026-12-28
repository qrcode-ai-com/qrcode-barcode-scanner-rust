# Creative Cloud Marketplace listing kit

Everything the owner needs to test, list and submit the plugin for Photoshop. No version has been
submitted. Adobe's Developer Distribution portal gave the plugin the ID `23049618`, and a draft
listing exists under it. Running the plugin in Photoshop, packaging the `.ccx`, uploading it and
submitting it are the owner's steps, in the order below.

Adobe's pages behind these values, read on 21 November 2026:
[Developer Distribution](https://developer.adobe.com/developer-distribution/creative-cloud/docs/guides/getting-started),
[listing](https://developer.adobe.com/uxp/guides/how-to/distribution/listing/),
[packaging](https://developer.adobe.com/uxp/guides/how-to/distribution/package/),
[review guidelines](https://developer.adobe.com/uxp/guides/how-to/distribution/review-guidelines/).

## First, run it in Photoshop

No test has run this plugin in Photoshop: Adobe does not officially support WebAssembly in UXP,
and the plugin's route is the one of Adobe's own sample (see the README's
[WebAssembly in Photoshop](README.md#webassembly-in-photoshop)). Before anything is packaged, load
`dist/` with the UXP Developer Tool in the current Photoshop on macOS arm64, open the photo of a
parcel (`docs/assets/scenes/parcel.jpg` of this repository) as a document, and check that:

- Scan the document finds `https://qrc-ai.com/76xMa` and `STOCK-4827` in Fast, Frame and Full,
  Scan the selection and Scan an image file work, and the panel stays usable afterwards;
- the panel opens in Photoshop's language, and the name in the Plugins menu is the translated one;
- **Language** changes every sentence and keeps the scan, and Arabic and Hebrew read from right to
  left, with the labels, the title and the buttons against the right side;
- a link at the end of the panel opens the page in the browser after Photoshop asks, a refusal
  shows its address in the panel, and no decoded link opens anything.

Record the Photoshop build and the operating system. If the panel says the scanner could not start,
stop: the next route is a WebView panel, not a listing.

## The plugin to package

| What | Value |
| --- | --- |
| Folder | `integrations/photoshop-uxp/dist/`, from the `photoshop-uxp-plugin` artifact of the `integration-photoshop-uxp` workflow run on `main`, or from `npm ci --ignore-scripts && npm run build` in this folder |
| Zip of the folder | `build/qrcode-barcode-scanner-photoshop-0.1.6.zip`, to compare a build with the workflow's; Adobe takes the `.ccx`, not this zip |
| Size | 3,811,951 bytes |
| SHA-256 | `94d79ba100d4f2ee2132d8da50597c5622c2783f780adb510ad3a6608a639e80` |
| Contents | 15 files, `manifest.json` first, the palm of the panel's title and four panel icons in `icons/`; no hidden file |
| Engine inside | `@qrcode-ai-com/qrcode-barcode-scanner-wasm` 0.16.0, module SHA-256 `f210687f005d8240f82f1064db82ab375effd4f8b6d0a587ea07c0dae42b0df7` |
| Permissions | `localFileSystem: "request"` for the file dialog, and `launchProcess` for `https` addresses only, for the QR Code AI links |
| Host | Photoshop 25.0 or later, manifest version 5 |
| License | `MIT AND Apache-2.0 AND ISC` as a whole: MIT for the code, Apache-2.0 for the engine's GS1 Barcode Syntax Dictionary material and rxing-derived parts, MIT and ISC notices for its QR Code grid search, see [LICENSE-NOTES.md](LICENSE-NOTES.md) |

The Marketplace takes the plugin only under the ID `23049618` of `src/manifest.json`, so keep it
from one version to the next. The UXP Developer Tool's **Package** action makes the `.ccx` from
`dist/`.

## Listing details

The portal refused both `&` and `+` in the public name, with the message
`"Public plugin name" must not contain any special characters`. So the plugin is
`QR Code Barcode Scanner` in the form, in its manifest and in its panel. The translated names of
the panel are the titles of the translated listings. The publisher is QR Code AI.

| Field | Limit | Value |
| --- | --- | --- |
| Public plugin name | 45, required | `QR Code Barcode Scanner` (23 characters, ASCII). Adobe's review guidelines forbid Adobe trademarks such as Photoshop in the name. |
| Subtitle | 30, required | `Check codes before printing` |
| Description | 5000, required | the text below |
| Categories | required | `Tools & Automation` and `Publish & Handoff` |
| Tags | 300 | `QR code, barcode, scanner, QR code reader, barcode reader, Code 128, EAN-13, Data Matrix, packaging, print` |
| Support email | required | `contact@qrcode-ai.com`, the maintainer address of the repository's package recipes, if the owner confirms it |
| Help URL | | `https://qrcode-ai-com.github.io/support/#photoshop` |
| Privacy Policy URL | | `https://qrcode-ai-com.github.io/privacy/#photoshop` |
| Terms of Service URL | | `https://qrcode-ai-com.github.io/terms/#adobe` |
| Purchase method | | Free |
| Version details | 1000, required | the text below |
| Supported languages | required | the panel's: Arabic, Czech, Danish, Dutch, English, Finnish, French, German, Hebrew, Hungarian, Italian, Japanese, Korean, Norwegian, Polish, Portuguese (Brazil), Russian, Simplified Chinese, Spanish, Swedish, Traditional Chinese, Turkish, Ukrainian |
| Translated listings | | the title, subtitle and description of each of the 20 locales of the form, in [listings.json](listings.json) |
| Note to Adobe reviewers | 1000, required | the text below |

The three pages on `qrcode-ai-com.github.io` answered 200 on 22 December 2026. Adobe's review
guidelines ask for privacy and terms URLs that open, and website and support links that open and
hold valid contact details. The guidelines also ask that the
listing and its materials name no competing product: keep the support page, and any page it links
to for this plugin, free of other design tools' names. Adobe's Developer Terms of Use ask for an
end-user license agreement, which the terms page is.

**Description** (1,667 characters)

> Before sending a label to print, check where its QR code leads and whether the barcode matches the stock number. Scan the visible artwork or select one label to isolate it. The panel reads the rectangle around your selection and shows each format and its exact text.
>
> Enter the expected value to catch a missing leading zero or a hidden character. For areas above 16,777,216 pixels, Photoshop supplies a smaller preview. If a code is tiny, select it more closely.
>
> It reads 20 code formats, including QR Code, Data Matrix, PDF417, Code 128, EAN-13 and UPC-A.
>
> You can also open a PNG, JPEG, WebP or GIF up to 32 MiB. This open-source plugin from QR Code AI reads images locally, leaves the document unchanged and never opens decoded links. No separate account is needed. Requires Photoshop 25.0 or later.
>
> QR code reader
> https://qrcode-ai.com/en-US/qr-code-scanner
>
> Barcode reader
> https://qrcode-ai.com/en-US/barcode-scanner
>
> QR code generator
> https://qrcode-ai.com/en-US/qr-code-generator
>
> Barcode generator
> https://qrcode-ai.com/en-US/barcode-generator
>
> QR code for a URL
> https://qrcode-ai.com/en-US/qr-code-generator/link
>
> Code 128
> https://qrcode-ai.com/en-US/barcode-generator/code-128
>
> Read the printed proof with a phone too. The free app works offline on iPhone and Android.
>
> QR Code Scanner App
> https://qrcode-ai.com/en-US/qr-code-scanner/app
>
> Barcode Scanner App
> https://qrcode-ai.com/en-US/barcode-scanner/app
>
> QR codes in Photoshop, step by step
> https://qrcode-ai.com/en-US/qr-code-scanner/integrations/photoshop
>
> Barcodes in Photoshop, step by step
> https://qrcode-ai.com/en-US/barcode-scanner/integrations/photoshop
>
> QR Code AI
> https://qrcode-ai.com/en-US

**Version details** (version 0.1.6)

> First version. Scan the document, a selection or an image file, and compare the exact text of each code with the text you expect. The panel follows Photoshop's language and themes, and offers 23 languages, Arabic and Hebrew included. The scanner uses engine 0.16.0 and reads 20 formats.

## Media

`npm run listing -- --icons-only` copies the three icons to `build/listing/`. `npm run listing`,
after `npm run test:uxp`, also writes the two previews, which the workflow keeps in its
`photoshop-uxp-plugin` artifact.

| Field | File | Size |
| --- | --- | --- |
| 48 x 48 icon, required | `build/listing/icon-48.png` | 48 x 48, the QR Code AI palm in white on its gradient, transparent corners, no text |
| 96 x 96 icon, required | `build/listing/icon-96.png` | 96 x 96, the same art |
| 192 x 192 icon, required | `build/listing/icon-192.png` | 192 x 192, the same art |
| Screenshot, required | the owner's capture of Photoshop | 1360 x 800: a selected label and the matching result |
| Additional screenshot | the owner's capture of Photoshop | 1360 x 800: the whole document and both codes, in the other theme |
| Publisher logo, first submission only | the owner's QR Code AI logo | 250 x 250 |

`build/listing/screenshot-1.png` and `screenshot-2.png` show the built plugin in the test page that
stands in for Photoshop. Adobe asks for screenshots that represent the plugin accurately, so they
are previews, not files to submit. The [artwork notes](media/icons/ARTWORK.md) say where the icons
come from.

## Notes to Adobe reviewers

Paste into **Note to Adobe reviewers** (858 characters):

> No separate account or API key is required. Download this public JPEG and open it in Photoshop.
> https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg
>
> Open QR Code Barcode Scanner from Plugins and select English. Choose Scan the document. Expect a QR code with https://qrc-ai.com/76xMa and a Code 128 with STOCK-4827. Select only the barcode at the bottom of the label, with its white margin, and choose Scan the selection. Only STOCK-4827 should appear. Enter STOCK-4827, then STOCK-0001, in Expected text to see Matches and Differs. Scan an image file reads the same photo. The document stays unchanged and no decoded link opens. The links at the end of the panel open qrcode-ai.com pages in the browser after Photoshop asks; that is the only use of launchProcess. The plugin makes no network request.

## The owner's steps, in order

1. Accept Adobe's [Developer Terms of Use](https://www.adobe.com/go/developer-terms) with the
   Adobe ID that owns the plugin, and install the UXP Developer Tool from the Creative Cloud
   desktop app.
2. Run the plugin in Photoshop as described in [First, run it in Photoshop](#first-run-it-in-photoshop),
   and take the 1360 x 800 screenshots there.
3. Open the help, privacy and terms pages listed above once more, and confirm the support address.
4. In the [Developer Distribution](https://developer.adobe.com/developer-distribution/creative-cloud/docs/guides/getting-started)
   portal, check the publisher profile: the name QR Code AI, the 250 x 250 logo, the website
   `https://qrcode-ai.com/en-US`, and, to be listed in the European Union, the trader information Adobe
   asks for.
5. Open the draft listing of the plugin ID `23049618`, named as above. Do not create a second one.
   The `integration-photoshop-uxp` workflow must have passed on `main` for the version you package.
6. Download `dist/` from that run's `photoshop-uxp-plugin` artifact, check its zip against the
   run's `build/build-receipt.json`, add the folder in the UXP Developer Tool, load it once in
   Photoshop, then choose **Package** to write the `.ccx`. Install that `.ccx`, repeat the checks,
   and remove it.
7. In the listing, upload the `.ccx`, fill the listing details and media above, paste the note to
   reviewers, and submit for review.
