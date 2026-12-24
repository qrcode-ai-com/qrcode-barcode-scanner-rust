# Chrome Web Store · QR Code & Barcode Scanner 0.1.10

How to put this version on the Chrome Web Store. No workflow in this repository uploads to the
store: the account, its agreement, the upload and the submit button are the publisher's.

## The package

| What | Value |
|---|---|
| File | `build/qrcode-barcode-scanner-chrome-0.1.10.zip` |
| SHA-256 | `f04f29c6522c107dedc503ab83fcb5ba8cc8703e8f4449a42dbc512bef690538` |
| Made by | `npm ci --ignore-scripts && npm run build` in this folder, or the `browser-extension` artifact of the `integration-browser-extension` workflow |
| Checked by | `npm run check:pins` (same bytes as [SHA256SUMS](../SHA256SUMS)), `npm run inspect`, and `node test/chromium.mjs --package` on that zip, in Playwright's Chromium and with `--channel chrome` in Google Chrome |
| Manifest | Manifest V3, version 0.1.10, 57 language catalogs, permissions `contextMenus` and `activeTab`, optional host permissions `https://*/*` and `http://*/*`, no `update_url` |

Rebuilding on any system with Node.js 22 or 24 gives the same bytes. If the hash differs, do not
upload: rebuild from a clean checkout of `main`.

## Every field, ready to paste

```sh
npm run store-forms
```

`build/store-forms/chrome/FIELDS.md` then holds each field of the form in order, beside the
package, the pictures and one description per language. The texts come from [texts.md](texts.md)
and [chromium-translations.json](chromium-translations.json).

## Why these answers

- **Category: Tools.** It is the category "for extensions that don't fit any other category".
  Art & Design covers "viewing, editing, organizing, and sharing images", which this extension
  does not do.
- **Store icon.** 128 × 128, with the artwork at 96 × 96 and 16 px of transparent margin, as the
  store asks.
- **Screenshots.** One to five, at 1280 × 800 or 640 × 400. The four here are captured from the
  real build by `npm run store-images`, on the pages of invented sites whose names end in
  `.example`. The form takes a set for each language: those of a language that has pages on
  qrcode-ai.com show the extension, the labels and the prices in that language.
- **Name and summary.** The store reads them from the catalogs of the package, in 55 languages:
  45 and 132 characters at most, which `npm test` checks. The package holds two more, `af` and `nb`:
  the store does not list them, and a browser in Afrikaans or Norwegian reads them.
- **Languages without a page.** Thirteen languages have no page on qrcode-ai.com. Their
  description gives the English page, and says in their language that it is in English.
- **Links: nine pages, each one as an answer.** The store's
  [spam FAQ](https://developer.chrome.com/docs/webstore/program-policies/spam-faq) says "Don't
  provide information that is not directly relevant to the extension", and its
  [listing rules](https://developer.chrome.com/docs/webstore/program-policies/listing-requirements)
  refuse lists of keywords "without substantial added value". Each description therefore gives an
  address only where it answers a question a user of the extension asks: scan without installing,
  scan with a phone, follow the guide, make a code to test. The nine pages are in the language of
  the text. The store shows them as plain text, so they are written in full and readable.
- **Data usage: Website content.** The store asks for local handling too: "Extensions are
  required to disclose how they handle user data, even when data is processed or stored locally
  on a user's device and is not transmitted to external servers or third parties." The extension
  reads the image the user clicks on a page, so that type is ticked, and no other.
- **Trader or non-trader.** Every account declares one. A trader's name, address, e-mail and phone
  number are shown on the listing. The publisher decides.

The store says a review takes "a few days" and can take "up to a few weeks", longer for items
that request broad host permissions; the optional host permissions here may count. After the
review, an item whose publication was deferred must be published within 30 days.

Once published, the address is `https://chromewebstore.google.com/detail/<item id>`. Add it to
the Install section of the README then, not before.

## Sources

Read again on 21 December 2026: [listing fields](https://developer.chrome.com/docs/webstore/cws-dashboard-listing),
[image sizes](https://developer.chrome.com/docs/webstore/images),
[privacy tab](https://developer.chrome.com/docs/webstore/cws-dashboard-privacy),
[upload, tabs and deferred publication](https://developer.chrome.com/docs/webstore/publish).

Read on 21 November 2026: [account and fee](https://developer.chrome.com/docs/webstore/register),
[2-Step Verification](https://developer.chrome.com/docs/webstore/program-policies/two-step-verification),
[trader declaration](https://developer.chrome.com/docs/webstore/program-policies/trader-disclosure),
[summary length](https://developer.chrome.com/docs/webstore/best-listing),
[categories](https://developer.chrome.com/docs/webstore/best-practices),
[local data disclosure](https://developer.chrome.com/docs/webstore/program-policies/user-data-faq),
[review times](https://developer.chrome.com/docs/webstore/review-process).
