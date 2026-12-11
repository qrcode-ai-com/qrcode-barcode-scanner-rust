# Joomla Extensions Directory listing kit · QR Code & Barcode Scanner 0.1.4

Use this kit to prepare the [Joomla Extensions Directory](https://extensions.joomla.org/) entry. The [GitHub release](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/joomla-v0.1.4) provides the installable ZIP. Check the public ZIP and feed before submitting.

## The artifact

| | Value |
| --- | --- |
| File | `pkg_qrcodebarcodescanner-0.1.4.zip` |
| Where | [Installable ZIP](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/joomla-v0.1.4/pkg_qrcodebarcodescanner-0.1.4.zip) or a reproducible build from this folder |
| SHA-256 | `32dd416b67a51895723ee57215b5318277e31a62d6c66d1b353e7970cf5158a0`, the `<sha256>` of the committed [updates.xml](updates.xml) |
| Size | 1,129,847 bytes; it holds the package manifest, three licence files and `packages/mod_qrcodebarcodescanner.zip` (1,118,204 bytes, 23 files) |
| Engine | `@qrcode-ai-com/qrcode-barcode-scanner-wasm` 0.13.0 (`MIT AND Apache-2.0`), module SHA-256 `874e1d933e6dd4a857984f8ba8dd83311a8261160bf6fc63ba63c032ca2dd1ef` |
| Joomla | 5.4 (PHP 8.1 or later) and 6.x (PHP 8.3 or later) |

To check a downloaded package, in the folder that holds it: `shasum -a 256 pkg_qrcodebarcodescanner-0.1.4.zip` on macOS or `sha256sum pkg_qrcodebarcodescanner-0.1.4.zip` on Linux, and compare with the value above. The package is under the JED's 7 MB upload limit and PHP's default 2 MB upload limit.

## The release and the update server

The JED requires an update server for every extension submitted after 10 January 2017. The package manifest names `https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/integrations/joomla/updates.xml`, which is live on `main`. The versioned [feed](updates.xml) announces 0.1.4 with this download address and the SHA-256 above:

`https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/joomla-v0.1.4/pkg_qrcodebarcodescanner-0.1.4.zip`

Use the direct ZIP above for the JED download field once verified. Keep the release page for installation notes.

## The values

The JED form is shown only after sign-in, so its exact fields were not read for this kit. The values follow the [submission requirements](https://extensions.joomla.org/support/knowledgebase/category/submission-requirements), the [error codes](https://extensions.joomla.org/support/knowledgebase/error-codes/submission-error-codes) and the [checklists](https://extensions.joomla.org/support/knowledgebase/submission-requirements/jed-entries-checklists).

| Field | Value |
| --- | --- |
| Extension name | `QR Code & Barcode Scanner`, the package manifest's `<name>` (rule NM1). It holds neither "Joomla" nor the reserved words "module", "plugin" and "template". |
| Category | Mobile › QR Code (`https://extensions.joomla.org/category/mobile/qr-code/`) |
| Includes | Module (site), in a package |
| Version | `0.1.4` |
| Compatibility | Joomla 5 and Joomla 6 |
| Type | Free, non-commercial download |
| Licence | GPLv3 or later for the extension; the separately licensed engine files are declared in `LICENSE-ENGINE.txt` and in the manifests' `<license>` tags (see the verdict below) |
| Developer and project link | `QR Code AI`, `https://qrcode-ai.com/` (rule LK1, the developer's main site) |
| Download link | `https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/joomla-v0.1.4/pkg_qrcodebarcodescanner-0.1.4.zip` after publication and checksum verification (rule LK2) |
| Documentation link | `https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/integrations/joomla`, this folder's README (optional, rule LK4) |
| Support link | `https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues` (optional, rule LK6). |
| Demo link | none: the JED accepts only a non-production demo site, and there is none |
| Developer backlink | Declare one optional link to the developer, disabled by default and removable in the module settings. |
| Upload | the verified `pkg_qrcodebarcodescanner-0.1.4.zip` (checklist A2.5 asks for a copy in the entry) |
| Logo and images | [listing-assets/icon-256x256.png](listing-assets/icon-256x256.png), [module-visitor.png](listing-assets/module-visitor.png), [module-settings.png](listing-assets/module-settings.png) |

### Short description

> Read QR codes and barcodes from an image or a photo, in the visitor's browser. The image is never uploaded. Open source.

### Description

> QR Code & Barcode Scanner is a site module that reads the QR codes and barcodes in an image or a photo. A visitor chooses an image, or takes a photo with the phone's camera, and each code it holds is listed with its format and its exact text, with a button to copy it.
>
> The image never leaves the visitor's device. The scanner engine is a WebAssembly module packaged inside the extension, served by your own site and run in the visitor's browser. The module makes no request to any other server, sets no cookie, stores nothing in your database and collects no data.
>
> It reads QR Code, Micro QR Code, rMQR Code, Data Matrix, Aztec, PDF417, MaxiCode, EAN-13, EAN-8, UPC-A, UPC-E, Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Expanded and Telepen. Several codes in one image are read together.
>
> Place the module in any position from Content > Site Modules. Its settings choose the first profile (full, fast or frame), show the full JSON report and show an optional credit line, off by default. A decoded link is shown as text with an explicit button, and is never opened by itself. Invisible and direction-changing characters in decoded text are shown by their code point.
>
> The extension and its scanner engine are open source. The source of the extension, with the script that builds the package, and the source of the engine are public on GitHub.

### Image captions

1. `module-visitor.png`: The module on a Joomla 6.2 page with the Cassiopeia template, after reading an image with a QR code and a Code 128 barcode.
2. `module-settings.png`: The module's settings in the administrator: the first profile, the full report and the credit line.

Use the 256 px QR Code AI palm for the directory logo. This image is separate from the installable ZIP. Its 512 px source in `scripts/qr-code-ai-512.png` is the same artwork used for Firefox and Edge. Run `npm run assets -- --check` or `npm test` to verify both hashes with Node. To regenerate the approved PNG, run `npm run assets` with ImageMagick 7.1.2-29. Other PNG encoders may produce different bytes even for identical pixels.

The screenshots come from `node test/joomla.mjs --screenshots build/screenshots/joomla-6.2` on the official Joomla 6.2.0 image, the run the workflow repeats; `npm run assets -- --screenshots build/screenshots/joomla-6.2` copies them here. The settings screenshot shows the Joomla administrator as it is; no listing image adds a Joomla logo of its own.

## Privacy answers

The JED has no privacy form; reviewers install the package. If a reviewer asks:

- Personal data collected: none. Data sent to the developer or any third party: none.
- Requests to other servers from a site visitor's page: none. The engine, the script and the stylesheet are files of the module, served by the site; the Docker test checks that the page makes no request to another origin.
- Call home: none. The only outside request is Joomla's own update check of `updates.xml`, made by the administrator's site, which checklist C2.3.3 allows for version checks.
- Cookies, local storage, database tables, options: none. The package keeps nothing after it is uninstalled.
- The credit line is off by default. When enabled it shows one visible link to the publisher homepage. Declare this optional link to the editor under checklist C2.3.6.

The publisher’s [privacy](https://qrcode-ai-com.github.io/privacy/), [terms](https://qrcode-ai-com.github.io/terms/) and [support](https://qrcode-ai-com.github.io/support/) pages were reachable on 8 December 2026. For Joomla-specific documentation, use the module README. For technical support, use the repository issue tracker. Declare the optional developer credit and the bundled external library. The engine source, notices and build instructions are identified in `LICENSE-ENGINE.txt`.

## Licence and compiled code: the verdict

The JED's pages do not agree with each other on licences that are not the GPL itself, and the engine 0.13.0 is now under `MIT AND Apache-2.0`: two licences the FSF lists as compatible with version 3 of the GNU GPL, which this extension uses. Every JED source below was read live on 21 November 2026; the FSF licence list was read on 24 November 2026.

What the package declares: the module's PHP, XML, language files, script and stylesheet are under the GNU GPL version 3 or later, each PHP file says so in its header, and they stay available under the MIT License. The engine files (`auto.js`, `scan.js`, `qrcode-barcode-scanner.js`, `qrcode-barcode-scanner_bg.wasm` and their metadata) are copied unchanged from the npm package 0.13.0, licensed `MIT AND Apache-2.0`: MIT for the engine's project-authored source, Apache-2.0 for the GS1 Barcode Syntax Dictionary it holds, the tables and checks generated or rewritten from it, and the parts of its reader derived from rxing, with the engine's `LICENSE`, `LICENSE-APACHE-2.0`, GS1 `NOTICE` and `THIRD-PARTY.md` beside them. `LICENSE-ENGINE.txt` lists each part and both manifests' `<license>` tags name it.

For the listing:

- [Terms of service](https://extensions.joomla.org/community/terms-of-service), 4.1: "Entries must be licensed as GPL… images, CSS and Javascript files do not need to be licensed under the GPL, but usage cannot be limited." The extension is GPL; the engine's JavaScript and compiled module are separate files whose usage is not limited.
- [The GPL & the JED](https://extensions.joomla.org/support/knowledgebase/submission-requirements/the-gpl-the-jed), "Other File Types": "Stand-alone file (like images, compiled flash files)… can be licensed under other licenses. You must include a TXT file for license info and a statement in the extension XML file license tag." The package does both. The same page answers "Can I use a GPL compatible license? No.", and "Can I use libraries in my GPL extension that are GPL compatible? Yes."
- [Error codes](https://extensions.joomla.org/support/knowledgebase/error-codes/submission-error-codes): LC4, "Extensions are required to be GNU/GPL or AGPL licensed"; PH1, the GPL notice in each PHP file; PH2, the `_JEXEC` guard "in all of your PHP files unless they are external library files"; PH3 and XM1, the `<license>` tag. The package meets each one, and `npm run inspect` checks them.
- [Checklists](https://extensions.joomla.org/support/knowledgebase/submission-requirements/jed-entries-checklists): C2.3.1 allows non-GPL files "only for stand alone files that aren't coded (JavaScript, Flash, images, CSS, audio files, etc)"; C2.3.2 allows non-GPL libraries under a GPL-compatible licence listed by the FSF; C3.2 accepts AGPL "only if you modify the source, and provide that modified code for download", which no longer concerns this package. The FSF [license list](https://www.gnu.org/licenses/license-list.html) calls the Expat License, which "some people call" the MIT License, "compatible with the GNU GPL", and the Apache License 2.0 "compatible with version 3 of the GNU GPL": both fit an extension under GPLv3 or later.

For the compiled module:

- Item 5 of the GPL page excludes "Encrypted or encoded extensions", C2.3.8 limits encoded files and C2.3.9 forbids obfuscated code. The WebAssembly module is compiled, not encoded or obfuscated. `LICENSE-ENGINE.txt` gives its source, the public repository at tag `v0.13.0`, its build script and its SHA-256. No error code covers compiled code.

The remaining question is whether a reviewer reads MIT and Apache-2.0 engine files next to GPL extension code as permitted stand-alone files and a GPL-compatible library (4.1, Other File Types, C2.3.2, and "Can I use libraries in my GPL extension that are GPL compatible? Yes."), or as the "GPL compatible license" the FAQ refuses for the extension itself. The extension's own files stay GPLv3 or later, so the second reading does not apply to them. The options:

1. **Submit as it is.** The package follows the rules that name the case. A refusal costs one review cycle.
2. **Ask first.** Send the JED a support ticket with the question below, and submit once it is answered. This costs a wait and changes no file.

Version 0.1.0 of this kit bundled the engine 0.11.0 under AGPL-3.0-or-later and was never submitted; the owner's choice of the MIT License for the engine was published in 0.12.0. Version 0.1.1 bundled that engine 0.12.0 and was never released either. Version 0.1.2, prepared with engine 0.12.3, had no release; version 0.1.3, released on 8 December 2026 as `joomla-v0.1.3`, bundles that MIT engine 0.12.3. This version bundles engine 0.13.0, licensed `MIT AND Apache-2.0`.

The question for option 2, as a JED support ticket. The checklists link the ticket form at `https://extensions.joomla.org/about-jed/listing-support`; it answered 404 to a request without sign-in on 21 November 2026, so open it signed in, or from the support links of the JED profile.

> We would like to list a free site module, QR Code & Barcode Scanner. All of its PHP, XML, language files, JavaScript and CSS are licensed GPLv3 or later, with the GPL notice in each PHP file. It bundles, unchanged, the files of a published npm package that holds a WebAssembly module and its JavaScript loader. That package is licensed MIT AND Apache-2.0 (Apache-2.0 for the GS1 Barcode Syntax Dictionary it holds and the code derived from it or from rxing), its source is public, and the extension includes a TXT file for its licence and names it in the XML license tag, as the "Other File Types" section of "The GPL & the JED" describes. Can the extension be listed with these bundled MIT and Apache-2.0 files? This message was drafted with AI assistance.

## Trademark

The name holds no "Joomla", so it needs no licence from Open Source Matters (checklist B1.4, and the [extension name rules](https://extensions.joomla.org/support/knowledgebase/for-jed-developers/extension-names)). The README and the GitHub banner use the word Joomla only descriptively and show no Joomla logo: [Joomla! Name and Logo Use](https://tm.joomla.org/joomla-name-and-logo-use) asks for permission for other uses, and [Conditional Use Logos](https://tm.joomla.org/conditional-use-logos) requires registering with Open Source Matters before an extension shows even a conditional-use logo. The README ends with a non-affiliation statement.

## The owner's steps

1. Download the [installable package](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/joomla-v0.1.4/pkg_qrcodebarcodescanner-0.1.4.zip). Compare its SHA-256 with the value above and the public feed.
2. Confirm that the public feed names the correct version and download address.
3. Check the download: `curl -sL https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/joomla-v0.1.4/pkg_qrcodebarcodescanner-0.1.4.zip | shasum -a 256` must print the SHA-256 above. Optionally, install the package from that address on a test site in **System › Install › Extensions › Install from URL**.
4. Optional: send the support ticket above and wait for the answer.
5. Repeat [JED Checker](https://github.com/joomla-extensions/jedchecker/releases/tag/3.4.0) if the ZIP changes. The 3.4.0 CheckerApi ran all 14 rules against this ZIP with Joomla 5.4.10 and 6.2.0. Both reports had zero errors, warnings and compatibility issues. Two notices flag optional author email fields. The third looks for a package language file. The outer package uses literal English labels, while the site module includes its own English language files. The update server rule checks the declaration. Verify the live download separately.
6. Register at `https://extensions.joomla.org/register` and accept the terms of service.
7. Open the JED profile, choose **Submit extension**, fill in the form with the values above, upload the package and the three images, and **Save**. The listing goes to the review queue.
8. Answer the JED team's tickets from the same account. A requested change goes through a pull request in this repository, with a new version, a new release and the new `updates.xml`.
9. Once the listing is published, open a pull request here that changes the status paragraph of [README.md](README.md) to the listing's address, with its date.

For future releases, update the manifests, asset metadata, npm version and lockfile. Rebuild the feed and verify the package on both Joomla versions. Publish the checked ZIP under `joomla-v<version>` without marking it as the latest engine release. Verify the public download before updating the feed on main. Then update the directory entry. Joomla administrators can check **System › Update › Extensions**.

## Open points

- The JED may find the name `QR Code & Barcode Scanner` too descriptive (its name rules ask to "avoid overly descriptive names"). It is the product's public name; another name would be the owner's choice.
- The QR Code AI pages `https://qrcode-ai.com/en-US/qr-code-scanner/integrations/joomla` and `https://qrcode-ai.com/en-US/barcode-scanner/integrations/joomla` that the README links are written by the website team; until they exist, the README is the reference.
- The [candidate CI run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/48751907643) passed both Docker jobs with this ZIP. Check the jobs again on the final revision. A manual check on a hosted site and in Firefox and Safari is worth doing before the submission.
