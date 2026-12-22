# Canva listing kit

Everything the owner needs to create, list and submit the QR Barcode Scanner app in the
Canva Developer Portal. Canva reviewed version 0.1.5 on 21 December 2026 and asked for one change:
rounded numbers in the full report. Version 0.1.7 makes it and also names GS1 DataBar Limited in the
results. It is uploaded in the portal as version 4 and waits for the owner to submit it.
Uploading a file and submitting it are the owner's steps, in the order below.

Canva's pages behind these values, read on 21 November 2026:
[written content](https://www.canva.dev/docs/apps/app-listing-guidelines/written-content/),
[app icon](https://www.canva.dev/docs/apps/app-listing-guidelines/app-icon/),
[featured image](https://www.canva.dev/docs/apps/app-listing-guidelines/featured-image/),
[app support and links](https://www.canva.dev/docs/apps/app-listing-guidelines/app-urls/),
[submission checklist](https://www.canva.dev/docs/apps/submission-checklist/),
[submitting apps](https://www.canva.dev/docs/apps/submitting-apps/).

## The licenses in the file

`dist/app.js` combines engine 0.14.0 (`MIT AND Apache-2.0`, with its GS1 NOTICE) with Canva's packages, whose
license allows their use on the Canva Platform only. [LICENSE-NOTES.md](LICENSE-NOTES.md) lists
every part. The license decision that version 0.1.0 needed, with the AGPL engine 0.11.0, no longer
applies.

## The file to upload

| What | Value |
| --- | --- |
| File | `integrations/canva/dist/app.js`, from the `canva-app` artifact of the `integration-canva` workflow run on `main`, or from `npm ci --ignore-scripts && npm run build` in this folder |
| Size and SHA-256 | Use `app.bytes` and `app.sha256` from the same run's `build/build-receipt.json`. Maximum 5,000,000 bytes. |
| Engine inside | `@qrcode-ai-com/qrcode-barcode-scanner-wasm` 0.14.0, module SHA-256 `f8c856d828549baf05350bd4d78df53213d4495f5b149424af76b271c72642eb` |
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

> Scan QR codes and barcodes in your design

**Description**

> Check a flyer or label before you print. Select an image to see each code’s format and decoded value, then compare the link or product number with the one you expect. Scanning runs in your browser.

**Category.** The owner picks the closest one in the form's list.

## Media

Written by `npm run listing` after `npm run test:canva-csp`, into `build/listing/`, and kept in the
workflow's `canva-app` artifact.

| Field | File | Size |
| --- | --- | --- |
| App icon | `build/listing/icon-512.png` | 512 x 512, full bleed, opaque, square corners, no text |
| Featured image 1 | `build/listing/featured-1.png` | 2400 × 1800 · sample |
| Featured image 2 | `build/listing/featured-2.png` | 2400 × 1800 · selected label |
| Featured image 3 | `build/listing/featured-3.png` | 2400 × 1800 · results |

Each image pairs a capture of the current panel under the test host with the actual label.
Keep the entire panel visible. Do not add headlines or a publisher logo.

## Links

| Field | Value |
| --- | --- |
| Terms and conditions URL | `https://qrcode-ai-com.github.io/terms/` |
| Privacy policy URL | `https://qrcode-ai-com.github.io/privacy/` |
| Support URL | `https://qrcode-ai-com.github.io/support/` |
| Company website URL | `https://qrcode-ai.com/` |

Verify all four pages without signing in. The three publisher pages must identify QR Barcode Scanner by name.

## Privacy and data use answers

- **Data collected:** none. The app has no account, no analytics, no cookies and no storage.
- **Network:** the app downloads the original file of the selected image from the temporary URL
  that Canva gives it, and makes no other request. The test checks this.
- **Where the image goes:** nowhere. The engine reads it inside the app's panel, in the browser.
- **Decoded content:** readings appear as plain text. The panel has no external links.

## Testing instructions for the reviewer

Open QR Barcode Scanner in a blank design. Set Expected text to `STOCK-4827`, then scan the sample.
Code 128 matches and the QR code `https://qrc-ai.com/76xMa` differs.
Upload the [original PNG](examples/packing-label/studio-dispatch-packing-label.png) and select the image.
Test Fast, Frame and Full, show and hide the report, select a photo with no code, then deselect it.
Repeat in a Canva Doc and check both themes.

## The owner's steps, in order

1. Read [LICENSE-NOTES.md](LICENSE-NOTES.md), which lists the parts of the file and their
   licenses.
2. Publish the terms, privacy and support pages listed above.
3. Sign in to the [Canva Developer Portal](https://www.canva.com/developers/apps) with the account that
   will own the app, and read the
   [Terms of Use](https://www.canva.com/policies/terms-of-use/) and the
   [Canva Developer Terms](https://www.canva.com/policies/canva-developer-terms/).
4. In **Your apps**, open the existing QR Barcode Scanner draft.
5. Enable the design editor intent and both mandatory read permissions listed above.
6. Upload `dist/app.js` as the app's bundle, after checking its SHA-256.
7. Upload `dist/messages_en.json` where the portal takes the app's UI strings for translation.
8. Open the app in the editor from the portal’s preview. Add the [mixed test image](../../fixtures/symbology/mixed-code128-qr.png)
   to the design, select it, and click **Scan selected image** in the light and dark themes.
   The panel should show the QR code `https://qrc-ai.com/76xMa` and Code 128 `STOCK-4827`.
9. Fill **Release > App listing details** (details, media, links) with the values above.
10. Fill **Release > Testing instructions** with the text above.
11. In **Release > App status**, complete the developer verification if the portal asks for it,
    agree to the terms and conditions, and submit the app for review.
