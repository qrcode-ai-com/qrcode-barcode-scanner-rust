# Joomla Extensions Directory · how to update the listing

The module is public in the [Joomla Extensions Directory](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) (the JED). This page holds the listing's texts and the steps to publish a new version.

## Order of a release

Joomla sites read [updates.xml](updates.xml) from the `main` branch. That file must never name a download that does not exist, so it keeps the published version while the next one is prepared. The build writes the update file of the next version in `updates-next.xml`, which no site reads.

The values of this page are those of 0.1.11, the published version. The steps name `X.Y.Z`, the version to release.

1. Wait for a green [integration-joomla](../../.github/workflows/integration-joomla.yml) run on the commit to release and download its package artifact. Its SHA-256 must be the one in `updates-next.xml`.
2. Create the GitHub release `joomla-vX.Y.Z` on that commit, with that ZIP as its only file. Do not mark it as the latest release: that place belongs to the engine.
3. Check the public file. This must print the SHA-256 of `updates-next.xml`:

   ```sh
   curl -sSL https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/joomla-vX.Y.Z/pkg_qrcodebarcodescanner-X.Y.Z.zip | shasum -a 256
   ```

4. In a pull request, rename `updates-next.xml` to `updates.xml`, over the old one, and put the new version, size and SHA-256 on this page and in the download link of the README. Merge it. From then on, **System › Update › Extensions** offers the new version to every site that runs an older one.
5. Edit the directory entry with the values below: change both download addresses, the version and the attached file. The listing owner signs in at `https://extensions.joomla.org`, opens the entry and chooses to edit it.
6. Make the demo page again with the new version: stage the publisher site from the merged commit, as [its page](../../distribution/publisher/REPOSITORY.md#nothing-here-is-edited-by-hand) says, and open a pull request there with the result.

## The package

| | Value |
| --- | --- |
| File | `pkg_qrcodebarcodescanner-0.1.11.zip`, 1,313,143 bytes |
| SHA-256 | `bfb4f4679bad0cc85c335fead3ec670b5468baa23db541da8cd2ecc898c28ad8` |
| Engine | `@qrcode-ai-com/qrcode-barcode-scanner-wasm` 0.16.0 (`MIT AND Apache-2.0 AND ISC`), module SHA-256 `f210687f005d8240f82f1064db82ab375effd4f8b6d0a587ea07c0dae42b0df7` |
| Joomla | 5.4 with PHP 8.1 or later, and 6 with PHP 8.3 or later |

The ZIP is under the directory's 7 MB limit and PHP's default 2 MB upload limit.

## The values

| Field | Value |
| --- | --- |
| Extension name | `QR Code & Barcode Scanner` |
| Category | Mobile › QR Code |
| Includes | Module (site), in a package |
| Version | `0.1.11` |
| Compatibility | Joomla 5 and Joomla 6 |
| Type | Free download |
| Licence | GPLv3 or later, as the package's manifests and PHP files say. The form offers only `GPLv2 or later`, `AGPL` and `LGPL`, so the public card shows `GPLv2 or later` |
| Licence link | `https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/joomla/README.md#licensing` |
| Install link | `https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/joomla/README.md#install` |
| Developer and project link | `QR Code AI`, `https://qrcode-ai.com/en-US` |
| Download link | `https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/joomla-v0.1.11/pkg_qrcodebarcodescanner-0.1.11.zip` |
| Free Direct Download link | the same address: Joomla's own **Install from Web** screen uses it |
| Documentation link | `https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/integrations/joomla` |
| Support link | `https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues` |
| Demo link | `https://qrcode-ai-com.github.io/joomla-demo/` |
| Developer backlink | One optional link to the developer, off by default, removable in the module settings |
| Upload | the verified ZIP |
| Images, 16:7 | the five pictures of [docs/assets/joomla-directory](../../docs/assets/joomla-directory): the first is the banner in the **Logo** field, the others follow in order |

The public entry links to the `Install` and `Licensing` headings of the README. Keep both headings, or
edit the entry when one changes.

### Short description

> Add a QR code and barcode scanner to a Joomla page. Visitors choose an image or take a photo, and it is read in their browser, never uploaded.

### Description

The form holds one description per language, in Markdown: **+** adds a language. The English one is below. The others are in [listing/](listing), one file per language, each with links to the pages of its own language: paste the whole file. The entry keeps ten languages beside English and drops the eleventh without a word: it holds French, German, Spanish, Italian, Dutch, Brazilian Portuguese, Polish, Japanese, Turkish and Vietnamese, the most searched ones. The other files wait for the day the form takes more. The Joomla guides exist in English only, so the other texts link the list of guides of their language. The ten texts of the entry lead to the film of the three steps, whose words on screen are in English and whose captions are in their language.

A text says what the published package does. When a version changes that, change every file of the folder with it.

> Add a QR code and barcode scanner to any page of your Joomla site. A visitor chooses an image or takes a photo with a phone. The module shows the picture with each code marked on it, then one card per code: its format, its exact text and a button to copy it.
>
> The image never leaves the visitor's device. The scanner is a file of the module, served by your own site and run in the visitor's browser. The module calls no other server, sets no cookie, stores nothing in your database and collects no data.
>
> **Install it in three steps**
>
> 1. Download the package and keep it zipped. In the Joomla administrator, open System > Install > Extensions and drop the ZIP under Upload Package File.
> 2. Open Content > Site Modules, then open QR Code & Barcode Scanner. Choose a position. With the Cassiopeia template, main-top is just above the article.
> 3. Set the status to Published, choose the pages under Menu Assignment, then Save & Close.
>
> The scanner is on your page. Joomla offers the updates itself, under System > Update > Extensions, and your settings are kept. You can also [watch the three steps in a short film](https://www.youtube.com/watch?v=lkBBN72l4_s).
>
> **Try it with a known result**
>
> Save this [sample picture of a market stall](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/v0.16.0/docs/assets/scenes/market.jpg), then choose it in the module. It holds five codes, so you should see five cards:
>
> - QR Code: https://qrcode-ai.com
> - Data Matrix: CRATE-07
> - Aztec: PAID 14.50
> - EAN-13: 2400612002405
> - Code 128: 48120612
>
> **What you can do with it**
>
> - Shop or club: read the reference on a label from a phone, on a page of your own site.
> - Print shop: check that a label or a flyer says the right thing before it goes to print.
> - School or library: let people read a code from a screenshot, without an app.
> - Support desk: see where a QR code leads before anyone opens it.
>
> A decoded link is shown as text, with its site in bold and a button. It is never opened by itself. Zeros at the start of a reference are kept.
>
> **Codes it reads**
>
> - QR codes: QR Code, Micro QR Code, rMQR Code
> - 2D codes: Data Matrix, Aztec, PDF417, MaxiCode
> - Shop barcodes: EAN-13, EAN-8, UPC-A, UPC-E, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded
> - Shipping and stock barcodes: Code 128, Code 39, Code 93, Codabar, ITF, Telepen
>
> It opens PNG, JPEG, WebP and GIF images, and reads several codes in one image together. It reads images and photos, not a live camera stream.
>
> **Settings**
>
> - Reading mode chosen first: Thorough for difficult images, Fast for clear ones, Quickest for very clear ones. Visitors can change it under the results.
> - Show the full report: adds the complete JSON report of the last scan.
> - Show a credit line: off by default.
>
> The buttons take the colour and corners of your template. The module follows the language of the page, in 33 languages, and each text can be changed with a Joomla language override. It needs Joomla 5.4 with PHP 8.1 or later, or Joomla 6 with PHP 8.3 or later. If your site sends a Content Security Policy, add 'wasm-unsafe-eval' to script-src.
>
> **Scan without Joomla, and make your own codes**
>
> To check one image without a site, open the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or the online [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner). On a phone, use the free [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app).
>
> To make a label and test it in the module, use the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator), then compare the text you typed with the text on the card.
>
> Two guides go further, step by step: [QR codes in Joomla](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/joomla) and [barcodes in Joomla](https://qrcode-ai.com/en-US/barcode-scanner/integrations/joomla). The module is made by [QR Code AI](https://qrcode-ai.com/en-US).
>
> The source is public on GitHub: GPLv3 or later for the module, MIT AND Apache-2.0 AND ISC for the engine. The products and shops in the pictures are samples made for the demo.

### Image captions

The directory asks for 16:7 pictures, so each one stands on a wider background. The form has no caption field; these are the descriptions:

1. `1-your-joomla-site-can-read-codes.jpg`: "Your Joomla site can read codes", beside a market's site where the module found the five codes of a picture.
2. `2-one-card-for-each-code.jpg`: "5 codes. 5 cards.", one card for each code, with its format, its exact text and a button to copy it.
3. `3-live-in-three-steps.jpg`: "Live in 3 steps", beside the position and the status of the module in the Joomla administrator.
4. `4-thirty-three-languages.jpg`: "33 languages", with the button that chooses a picture in many of them.
5. `5-read-on-the-device.jpg`: "Read on the device. Never uploaded.", beside a phone where the module found two codes.

The [film of the three steps](https://www.youtube.com/watch?v=lkBBN72l4_s) is on our channel. The three pictures the entry showed before are the `*-16x7.*` files of [listing-assets/](listing-assets).

The logo is the QR Code AI palm. `npm run assets -- --check` verifies it. The screenshots come from `node test/joomla.mjs --screenshots build/screenshots/joomla-6.2`, and `npm run assets -- --screenshots build/screenshots/joomla-6.2` copies them here.

## If a reviewer asks

- **Personal data**: none is collected or sent.
- **Requests to other servers from a visitor's page**: none. The installation test checks it.
- **Call home**: only Joomla's own check of `updates.xml`, made by the administrator's site. The directory's [checklist](https://extensions.joomla.org/support/knowledgebase/submission-requirements/jed-entries-checklists) allows version checks.
- **Compiled file**: `qrcode-barcode-scanner_bg.wasm` is compiled from the public source, not encoded or obfuscated. `LICENSE-ENGINE.txt` gives its source, its build script and its SHA-256.
- **Licences**: the module is under GPLv3 or later. The engine files are separate and unchanged, under `MIT AND Apache-2.0 AND ISC`, three licences the FSF [license list](https://www.gnu.org/licenses/license-list.html) calls compatible with version 3 of the GNU GPL. `LICENSE-ENGINE.txt` and both manifests' `<license>` tags name them, as [The GPL & the JED](https://extensions.joomla.org/support/knowledgebase/submission-requirements/the-gpl-the-jed) asks.
- **Name**: it holds no "Joomla", and no image adds a Joomla logo ([name and logo rules](https://tm.joomla.org/joomla-name-and-logo-use)).
