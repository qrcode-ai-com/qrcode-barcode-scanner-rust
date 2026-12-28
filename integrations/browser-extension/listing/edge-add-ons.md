# Microsoft Edge Add-ons · QR Code & Barcode Scanner 0.1.12

How to put this version on Microsoft Edge Add-ons. No workflow in this repository uploads to the
store: the account, its agreement, the upload and the publish button are the publisher's.

The extension is public there since 28 December 2026, at version 0.1.7:
<https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg>.
An upload of the package below updates that page.

## The package

| What | Value |
|---|---|
| File | `build/qrcode-barcode-scanner-edge-0.1.12.zip` |
| SHA-256 | `827945208c08e42ecb06b2151eace2635e4c94323570a6efd20b68e3343e2f27` |
| Made by | `npm ci --ignore-scripts && npm run build` in this folder, or the `browser-extension` artifact of the `integration-browser-extension` workflow |
| Checked by | `npm run check:pins` (same bytes as [SHA256SUMS](../SHA256SUMS)), `npm run inspect`, and `node test/chromium.mjs --package` on that zip, in Playwright's Chromium and with `--channel msedge` in Microsoft Edge |
| Manifest | Manifest V3, version 0.1.12, 57 language catalogs, permissions `contextMenus` and `activeTab`, optional host permissions `https://*/*` and `http://*/*`; no `update_url`, and no catalog names a browser (`npm run inspect` checks both) |

Rebuilding on any system with Node.js 22 or 24 gives the same bytes. If the hash differs, do not
upload: rebuild from a clean checkout of `main`. Upload the Edge zip here, not the Chrome one.

## Every field, ready to paste

```sh
npm run store-forms
```

`build/store-forms/edge/FIELDS.md` then holds each field of the form in order, beside the
package, the pictures and one description per language. The texts come from [texts.md](texts.md)
and [chromium-translations.json](chromium-translations.json).

## Why these answers

- **A description and a logo in every language.** The form requires both for each language of the
  package before **Publish** turns active. The logo, the tiles and the screenshots can be copied
  to every language with **Duplicate**. Thirteen languages have no page on qrcode-ai.com: their
  description gives the English page, and says in their language that it is in English.
- **Description length.** 250 to 10,000 characters; `npm test` checks each one, and that none
  names another browser.
- **Pictures.** Logo 300 × 300; tiles 440 × 280 and 1400 × 560; at most six screenshots, at
  1280 × 800 or 640 × 480. The screenshots show a neutral window, no browser's frame. A language
  that has pages on qrcode-ai.com has its own set, with the extension, the labels, the prices and
  the dates in that language, on pictures of the country; the others take the English set.
- **Search terms.** At most seven, each of 30 characters or fewer, 21 words in all. A language has
  its own in [edge-search-terms.json](edge-search-terms.json), written from what people there
  search; one that is not in that file takes the English ones.
- **Privacy.** The answers are those of the Chrome Web Store's privacy tab. They must agree with
  the privacy page, which says the same.
- **A higher version for each upload.** An update of a draft or of a public extension needs a
  version number above the last one uploaded.

Certification "can take up to 7 business days", after which the status reads In the store. The
address of the first version is the one above, and an update keeps it.

## Sources

Read again on 21 December 2026:
[submission pages, fields and sizes](https://learn.microsoft.com/en-us/microsoft-edge/extensions/publish/publish-extension),
[updates](https://learn.microsoft.com/en-us/microsoft-edge/extensions/update/update-extension),
[program policies](https://learn.microsoft.com/en-us/legal/microsoft-edge/extensions/developer-policies).

Read on 21 November 2026:
[developer account](https://learn.microsoft.com/en-us/microsoft-edge/extensions/publish/create-dev-account),
[porting from Chrome](https://learn.microsoft.com/en-us/microsoft-edge/extensions/developer-guide/port-chrome-extension).
