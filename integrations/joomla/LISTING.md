# Joomla Extensions Directory · how to update the listing

The module is public in the [Joomla Extensions Directory](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) (the JED). This page holds the listing's texts and the steps to publish a new version.

## Order of a release

Joomla sites read [updates.xml](updates.xml) from the `main` branch. That file must never name a download that does not exist, so it keeps the published version while the next one is prepared. The build writes the update file of the next version in `updates-next.xml`, which no site reads.

The values of this page are those of 0.1.10, the published version. The steps name `X.Y.Z`, the version to release.

1. Wait for a green [integration-joomla](../../.github/workflows/integration-joomla.yml) run on the commit to release and download its package artifact. Its SHA-256 must be the one in `updates-next.xml`.
2. Create the GitHub release `joomla-vX.Y.Z` on that commit, with that ZIP as its only file. Do not mark it as the latest release: that place belongs to the engine.
3. Check the public file. This must print the SHA-256 of `updates-next.xml`:

   ```sh
   curl -sSL https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/joomla-vX.Y.Z/pkg_qrcodebarcodescanner-X.Y.Z.zip | shasum -a 256
   ```

4. In a pull request, rename `updates-next.xml` to `updates.xml`, over the old one, and put the new version, size and SHA-256 on this page and in the download link of the README. Merge it. From then on, **System › Update › Extensions** offers the new version to every site that runs an older one.
5. Edit the directory entry with the values below: change both download addresses, the version and the attached file. The listing owner signs in at `https://extensions.joomla.org`, opens the entry and chooses to edit it.

## The package

| | Value |
| --- | --- |
| File | `pkg_qrcodebarcodescanner-0.1.10.zip`, 1,291,594 bytes |
| SHA-256 | `a3bb3083420328e427dd16629a31695af5bbe2c9a04d159649faab02ee25220f` |
| Engine | `@qrcode-ai-com/qrcode-barcode-scanner-wasm` 0.15.0 (`MIT AND Apache-2.0 AND ISC`), module SHA-256 `6f25b0df95f64f842737af38de55e2db6057e6bada4d9eea2695c200cb30d33d` |
| Joomla | 5.4 with PHP 8.1 or later, and 6 with PHP 8.3 or later |

The ZIP is under the directory's 7 MB limit and PHP's default 2 MB upload limit.

## The values

| Field | Value |
| --- | --- |
| Extension name | `QR Code & Barcode Scanner` |
| Category | Mobile › QR Code |
| Includes | Module (site), in a package |
| Version | `0.1.10` |
| Compatibility | Joomla 5 and Joomla 6 |
| Type | Free download |
| Licence | GPLv3 or later, as the package's manifests and PHP files say. The form offers only `GPLv2 or later`, `AGPL` and `LGPL`, so the public card shows `GPLv2 or later` |
| Licence link | `https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/joomla/README.md#licensing` |
| Install link | `https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/joomla/README.md#install` |
| Developer and project link | `QR Code AI`, `https://qrcode-ai.com/en-US` |
| Download link | `https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/joomla-v0.1.10/pkg_qrcodebarcodescanner-0.1.10.zip` |
| Free Direct Download link | the same address: Joomla's own **Install from Web** screen uses it |
| Documentation link | `https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/integrations/joomla` |
| Support link | `https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues` |
| Demo link | none |
| Developer backlink | One optional link to the developer, off by default, removable in the module settings |
| Upload | the verified ZIP |
| Images, 16:7 | [module-visitor-16x7.png](listing-assets/module-visitor-16x7.png), [photo-16x7.jpg](listing-assets/photo-16x7.jpg), [module-settings-16x7.png](listing-assets/module-settings-16x7.png). The banner in the **Logo** field stays |

The public entry links to the `Install` and `Licensing` headings of the README. Keep both headings, or
edit the entry when one changes.

### Short description

> Add a QR code and barcode scanner to a Joomla page. Visitors choose an image or take a photo, and it is read in their browser, never uploaded.

### Description

The form holds one description per language, in Markdown: **+** adds a language. The English one is below. The others are in [listing/](listing), one file per language, each with links to the pages of its own language: paste the whole file. The entry keeps ten languages beside English and drops the eleventh without a word: it holds French, German, Spanish, Italian, Dutch, Brazilian Portuguese, Polish, Japanese, Turkish and Vietnamese, the most searched ones. The other files wait for the day the form takes more. The Joomla guides exist in English only, so the other texts link the list of guides of their language.

A text says what the published package does. When a version changes that, change every file of the folder with it.

> Add a QR code and barcode scanner to any page of your Joomla site. A visitor chooses an image or takes a photo with a phone, and the module shows the picture with each code marked on it, then one card per code: its format, its exact text and a button to copy it.
>
> The image never leaves the visitor's device. The scanner is a file of the module, served by your own site and run in the visitor's browser. The module calls no other server, sets no cookie, stores nothing in your database and collects no data.
>
> It reads QR Code, Micro QR Code, rMQR Code, Data Matrix, Aztec, PDF417, MaxiCode, EAN-13, EAN-8, UPC-A, UPC-E, Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded and Telepen. Several codes in one image are read together.
>
> Place the module in any position from Content > Site Modules. Its buttons take the colour and corners of your template. Its settings choose the first reading mode, show the full JSON report and show an optional credit line, off by default. A decoded link is shown as text with its site in bold and a button, and is never opened by itself. The interface follows the language of the site, in 33 languages, and each text can be changed with a Joomla language override. Joomla 5.4 and Joomla 6 are supported, and Joomla offers the updates itself.
>
> To make a test label, use the online [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) and [barcode generator](https://qrcode-ai.com/en-US/barcode-generator). Put the product page in a [QR code for a link](https://qrcode-ai.com/en-US/qr-code-generator/link) and the stock number 004827 in a [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128). Scan the label in Joomla, then compare with the [online QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and the [online barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner).
>
> Step by step guides: [QR codes in Joomla](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/joomla) and [barcodes in Joomla](https://qrcode-ai.com/en-US/barcode-scanner/integrations/joomla). To scan with a phone, use the free app for [QR codes](https://qrcode-ai.com/en-US/qr-code-scanner/app) and [barcodes](https://qrcode-ai.com/en-US/barcode-scanner/app). Every tool to scan and to make codes is on [QR Code AI](https://qrcode-ai.com/en-US). The source of the module and of its engine is public on GitHub, under GPLv3 or later for the module and MIT AND Apache-2.0 AND ISC for the engine.

### Image captions

The directory asks for 16:7 pictures, so each one stands on a wider background. The form has no caption field; these are the descriptions:

1. `module-visitor-16x7.png`: The module on a gallery's Joomla 6.2 site, after reading the sample picture of a placard: the picture with its QR code outlined, then the link with a button to copy it.
2. `photo-16x7.jpg`: A market table with five codes on its labels. The scanner reads all five in this file.
3. `module-settings-16x7.png`: The module's settings: the reading mode chosen first, the full report and the credit line.

The logo is the QR Code AI palm. `npm run assets -- --check` verifies it. The screenshots come from `node test/joomla.mjs --screenshots build/screenshots/joomla-6.2`, and `npm run assets -- --screenshots build/screenshots/joomla-6.2` copies them here.

## If a reviewer asks

- **Personal data**: none is collected or sent.
- **Requests to other servers from a visitor's page**: none. The installation test checks it.
- **Call home**: only Joomla's own check of `updates.xml`, made by the administrator's site. The directory's [checklist](https://extensions.joomla.org/support/knowledgebase/submission-requirements/jed-entries-checklists) allows version checks.
- **Compiled file**: `qrcode-barcode-scanner_bg.wasm` is compiled from the public source, not encoded or obfuscated. `LICENSE-ENGINE.txt` gives its source, its build script and its SHA-256.
- **Licences**: the module is under GPLv3 or later. The engine files are separate and unchanged, under `MIT AND Apache-2.0 AND ISC`, three licences the FSF [license list](https://www.gnu.org/licenses/license-list.html) calls compatible with version 3 of the GNU GPL. `LICENSE-ENGINE.txt` and both manifests' `<license>` tags name them, as [The GPL & the JED](https://extensions.joomla.org/support/knowledgebase/submission-requirements/the-gpl-the-jed) asks.
- **Name**: it holds no "Joomla", and no image adds a Joomla logo ([name and logo rules](https://tm.joomla.org/joomla-name-and-logo-use)).
