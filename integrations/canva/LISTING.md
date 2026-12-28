# Canva listing kit

Everything the owner needs to create, list and submit the QR Barcode Scanner app in the
Canva Developer Portal. Uploading a file and submitting it are the owner's steps, in the order below.

| In the portal | App | Canva's answer |
| --- | --- | --- |
| Version 3 | 0.1.5 | 21 December 2026: round the numbers of the full report |
| Version 4 | 0.1.7 | 22 December 2026: separate the results with more space than within them |
| Version 5 | 0.1.8 | 22 December 2026: one scroll area, plural forms for every count, light listing pictures |
| Version 6 | 0.1.9 | Sent on 22 December 2026, in review. [What changed](CHANGELOG.md) |

A version that Canva has answered cannot be changed: create a new one in the portal.

Canva's pages behind these values, read on 22 December 2026:
[written content](https://www.canva.dev/docs/apps/app-listing-guidelines/written-content/),
[app icon](https://www.canva.dev/docs/apps/app-listing-guidelines/app-icon/),
[featured image](https://www.canva.dev/docs/apps/app-listing-guidelines/featured-image/),
[app support and links](https://www.canva.dev/docs/apps/app-listing-guidelines/app-urls/),
[submission checklist](https://www.canva.dev/docs/apps/submission-checklist/),
[submitting apps](https://www.canva.dev/docs/apps/submitting-apps/).

## The licenses in the file

`dist/app.js` combines engine 0.16.0 (`MIT AND Apache-2.0 AND ISC`, with its GS1 NOTICE) with Canva's packages, whose
license allows their use on the Canva Platform only. [LICENSE-NOTES.md](LICENSE-NOTES.md) lists
every part. The license decision that version 0.1.0 needed, with the AGPL engine 0.11.0, no longer
applies.

## The file to upload

| What | Value |
| --- | --- |
| File | `integrations/canva/dist/app.js`, from the `canva-app` artifact of the `integration-canva` workflow run on `main`, or from `npm ci --ignore-scripts && npm run build` in this folder |
| Size and SHA-256 | Use `app.bytes` and `app.sha256` from the same run's `build/build-receipt.json`. Maximum 5,000,000 bytes. |
| Engine inside | `@qrcode-ai-com/qrcode-barcode-scanner-wasm` 0.16.0, module SHA-256 `f210687f005d8240f82f1064db82ab375effd4f8b6d0a587ea07c0dae42b0df7` |
| Strings for translation | `integrations/canva/dist/messages_en.json`. Compare with `messages.sha256` in the same receipt. |

The build gives the same bytes from the same lockfile; `build/build-receipt.json` of the run
records both hashes. Compare them with the file before uploading it.

## App settings

| Setting | Value | Why |
| --- | --- | --- |
| Audience | Public, for anyone on Canva | The app is for the Apps Marketplace |
| Intent | Design editor (`design_editor`), enrolled | The app opens as a panel beside the design |
| Design content | `canva:design:content:read`, mandatory | Read the user’s image selection in the design editor |
| Private assets | `canva:asset:private:read`, mandatory | Get a temporary URL for the original file of the selected image |
| Other permissions | None | The app does not change the design, upload assets or read anything else |
| Authentication | None | The app has no account, no login and no server |

The same intent and permissions are in [canva-app.json](canva-app.json) for the Canva CLI.

## Listing text

**App name** · QR Barcode Scanner

**Short description**

> Check QR codes and barcodes before you print

**Description**

> Select an image in your design to read each QR code and barcode in it. Enter the link or product number you expect, and each code shows if it matches. Images are scanned in your browser.

**Category.** The owner picks the closest one in the form's list.

## Media

Written by `npm run listing` after `npm run test:canva-csp`, into `build/listing/`, and kept in the
workflow's `canva-app` artifact.

| Field | File | Size |
| --- | --- | --- |
| App icon | Keep the blue QR Code AI icon that the portal holds | No upload |
| Featured image 1 | `build/listing/featured-1.png` | 2400 × 1800 · the panel and the QR code of a cafe card |
| Featured image 2 | `build/listing/featured-2.png` | 2400 × 1800 · the panel and the barcode of a drink can |

Canva takes two featured images at most. Remove the two images of version 5: their panel is dark, and
Canva's reviewer asks for the light theme, with a white panel. Its published page still asks for dark
gray; the review decides. Each new image pairs a capture of the panel with the picture it reads,
from [docs/assets/scenes](../../docs/assets/scenes/README.md), in colors of one family. The panel of
the script comes from the test page, which does not have Canva's typeface: for the images to upload,
capture the same two panels in the Canva editor in its light theme, 900 × 1800 pixels each, and pass
their folder with `--shots`. Do not add headlines or a publisher logo. The script also draws
`icon-512.png`, a spare icon at the size Canva asks for, which the listing does not use.

## Links

| Field | Value |
| --- | --- |
| Terms and conditions URL | `https://qrcode-ai-com.github.io/terms/` |
| Privacy policy URL | `https://qrcode-ai-com.github.io/privacy/` |
| Support URL | `https://qrcode-ai-com.github.io/support/` |
| Company website URL | `https://qrcode-ai.com/en-US`. Version 6 holds the bare address, which redirects to it: change it in the next version |

Verify all four pages without signing in. The three publisher pages must identify QR Barcode Scanner by name.

## Privacy and data use answers

- **Data collected:** none. The app has no account, no analytics, no cookies and no storage.
- **Network:** the app downloads the original file of the selected image from the temporary URL
  that Canva gives it, and makes no other request. The test checks this.
- **Where the image goes:** nowhere. The engine reads it inside the app's panel, in the browser.
- **Decoded content:** readings appear as plain text. The panel has no external links.

## Testing instructions for the reviewer

Open QR Barcode Scanner in a blank design. Set Expected text to `STOCK-4827`, then scan the sample.
Each code has its own card: Code 128 matches and the QR code `https://qrc-ai.com/76xMa` differs.
Upload the [original PNG](examples/packing-label/studio-dispatch-packing-label.png) and select the image.
Test Fast, Frame and Full, open and close Full report, select a photo with no code, then deselect it.
Select several images, start a scan and choose Cancel scan.
Vector graphics (SVG) are not selectable images for the app: the panel stays on the sample and says so.
Repeat in a Canva Doc and check both themes.

## After the approval

- Canva translates the app, its name and its description for free, from `messages_en.json` and the
  listing: [localization](https://www.canva.dev/docs/apps/localization/). Our own translations are
  not accepted. When the portal shows the translated version, try it in two languages and release it.
- The walkthrough video of version 6 shows an earlier panel. Record the 0.1.9 panel before the next
  version: the sample with `STOCK-4827`, then one picture, no sound needed.
- Replace the sentences of the README and of the publisher pages that say the app waits for Canva by
  the address of its page.

## The owner's steps, in order

1. Read [LICENSE-NOTES.md](LICENSE-NOTES.md), which lists the parts of the file and their
   licenses.
2. Publish the terms, privacy and support pages listed above.
3. Sign in to the [Canva Developer Portal](https://www.canva.com/developers/apps) with the account that
   will own the app, and read the
   [Terms of Use](https://www.canva.com/policies/terms-of-use/) and the
   [Canva Developer Terms](https://www.canva.com/policies/canva-developer-terms/).
4. In **Your apps**, open QR Barcode Scanner and create a new version.
5. Enable the design editor intent and both mandatory read permissions listed above.
6. Upload `dist/app.js` as the app's bundle, after checking its SHA-256.
7. Upload `dist/messages_en.json` where the portal takes the app's UI strings for translation.
8. Open the app in the editor from the portal’s preview. Add the [sample picture of a parcel](../../docs/assets/scenes/parcel.jpg)
   to the design, select it, and click **Scan selected image** in the light and dark themes.
   The panel should show the QR code `https://qrc-ai.com/76xMa` and Code 128 `STOCK-4827`.
9. Fill **Release > App listing details** (details, media, links) with the values above.
10. Fill **Release > Testing instructions** with the text above.
11. In **Release > App status**, complete the developer verification if the portal asks for it,
    agree to the terms and conditions, and submit the app for review.
