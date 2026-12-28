# Firefox Add-ons · QR Code & Barcode Scanner 0.1.12

How to update the public add-on,
<https://addons.mozilla.org/firefox/addon/qr-code-barcode-scanner/>. Since 26 December 2026 it shows
version 0.1.11, on the scanner engine 0.15.0, in 44 languages. No workflow in this
repository uploads to Firefox Add-ons: the account, the API key, the upload and the submission are
the publisher's.

## The packages

| What | Value |
|---|---|
| Add-on | `build/qrcode-barcode-scanner-firefox-0.1.12.zip` |
| SHA-256 | `fbc1d5b4f2cc9efb7adfbababbf6033074fbb17c374e0399ef1ad6939ffcab81` |
| Source package | `build/qrcode-barcode-scanner-source-0.1.12.zip` |
| SHA-256 | `9c030a6ed74919f54789158e1a4fc549363f7d1ecf1bde38badd231962ef74c8` |
| Listing metadata | `build/amo-metadata.json`, written by the build from [texts.md](texts.md) and [firefox-translations.json](firefox-translations.json), 44 languages |
| Made by | `npm ci --ignore-scripts && npm run build` in this folder, or the `browser-extension` artifact of the `integration-browser-extension` workflow |
| Checked by | `npm run check:pins` (same bytes as [SHA256SUMS](../SHA256SUMS)), `npm run inspect`, `npm run lint:firefox` (no error, warning or notice), `npm run test:firefox-addon` (the zip installed in release Firefox), `npm run test:reproduce` (the source package rebuilds every archive) |
| Manifest | Manifest V3, version 0.1.12, 59 languages, add-on ID `qrcode-barcode-scanner@qrcode-ai.com`, `strict_min_version` 142.0, `data_collection_permissions` `{"required": ["none"]}`, permission `contextMenus` only, optional host permissions `https://*/*` and `http://*/*` |

Rebuilding on any system with Node.js 22 or 24 gives the same bytes. If a hash differs, do not
upload: rebuild from a clean checkout of `main`.

The source package holds the texts of the listing, so its hash changes with them.

**The film.** The description names it with a plain link, since the store shows no player. The public
page has that line since 27 December 2026 in 35 languages, word for word the ones of these files. The nine others
(dsb, fa, fur, fy-NL, hsb, ia, ka, kab, sq) do not have it. The words on screen are in English, and
YouTube has captions in 40 languages.

**What 0.1.12 changes.** The scanner engine is 0.16.0. It reads an EAN-13 or UPC-A barcode in a picture cut
at its bars, and a QR code with a covered corner, and it finds more small and blurred QR codes. The
long description no longer promises every code of a picture. The name and the summary do not change.

**Minimum version.** Desktop Firefox reads `data_collection_permissions` from 140 and Firefox
for Android from 142; with 142 the linter reports nothing. The current releases are Firefox 160
and ESR 153. Without a `gecko_android` key, the add-on is offered on desktop only.

## Submit

```sh
npm run store-forms
```

`build/store-forms/firefox/FIELDS.md` then holds the command, and each field of the Developer Hub
for a submission by hand, beside the two packages, the metadata, the pictures and one text file
per language. From the command line, one command sends the add-on, its source package, the
reviewer notes and the texts of the 44 languages:

```sh
node_modules/.bin/web-ext sign --source-dir build/firefox --channel listed \
  --amo-metadata build/amo-metadata.json \
  --upload-source-code build/qrcode-barcode-scanner-source-0.1.12.zip \
  --api-key "$AMO_JWT_ISSUER" --api-secret "$AMO_JWT_SECRET"
```

The API key and its secret come from the Developer Hub. They stay in the publisher's shell, never
in a file of this repository. web-ext packs `build/firefox` itself; its zip holds the same files as
the store zip above.

**Fields left as they are.** The metadata holds no name and no summary until 7 March 2027. When either
changes in any language, the store keeps an add-on younger than 90 days out of the search engines for
7 more days (`maybe_mark_as_noindexed` in <https://github.com/mozilla/addons-server>), and this one was
created on 5 December 2026. `is_noindexed` in the address at the end of this page says whether the page is
out. The metadata holds no homepage and no support site either: the public listing already gives each
language its own, and a field that is left out keeps its value. The add-on ID and
the address of the page stay too. The metadata carries no picture:
with the same key, `node listing/firefox-pictures.mjs --send` puts the four new ones in place of the
public ones, with the captions of [firefox-captions.json](firefox-captions.json) in 44 languages.
Without `--send` it only says what it would do. By hand, use the listing's edit page: each form holds
one field per language, `summary_pt-br` for example, so one save sends the 44 languages. Do it once
the new version is public: the texts describe it, and the description names the parcel label of the
first picture.

**License.** The extension's own files are MIT, and the bundled engine 0.16.0 is `MIT AND
Apache-2.0 AND ISC`: Apache-2.0 covers the GS1 Barcode Syntax Dictionary it holds, the tables and checks
generated or rewritten from it, and its reader parts derived from rxing. Its search for
QR Code grids derives from rqrr and quirc, under MIT and ISC notices. No preset of the store
states the three, so the license is custom: the MIT text, with a paragraph on the engine and its
Apache-2.0 and ISC parts.

## Review

Signing "can take up to 24 hours", and a human review can follow "at any time after
submission". The reviewer reads [SOURCE.md](../SOURCE.md) in the source package: it rebuilds
every archive with `npm ci --omit=dev --ignore-scripts` and `npm run build-for-amo`, and gives
the steps to rebuild the WebAssembly module from its Rust source at tag v0.16.0. The repository's
CI runs those steps on every change (job `wasm-rebuild`) and requires the module's pinned
SHA-256.

**Known risk.** The policy refuses "build tools or environments that no longer appear to be
supported by their maintainers", and a reviewer rejected another add-on in September 2026 over
its wasm-pack and Rust versions. The module was built with Rust 1.99.1, wasm-pack 0.15.1 (its
latest release on crates.io, read on 11 December 2026) and Binaryen version_134.a. The add-on
itself takes the module
unchanged from the official npm package, through npm, as the policy allows for dependencies. If
a reviewer asks for newer tools, that is an engine release, not a change to this folder.

**Policy update of 1 December 2026.** The preview keeps the source code rules above. For an
add-on that needs Firefox 140 or later and uses Firefox's built-in consent, the manifest "must
accurately state the data collection practices ... including when it does not collect data":
`required: ["none"]` does so. The extension fetches only the image the user clicked, from the
address the page already used, and sends nothing to the publisher or anyone else.

The proof that the update is public: the version on the add-on's page, or
`current_version.version` in <https://addons.mozilla.org/api/v5/addons/addon/qr-code-barcode-scanner/>.

## Sources

All read on 21 November 2026.

- Built-in data collection consent, `data_collection_permissions`, versions 140 and 142:
  <https://extensionworkshop.com/documentation/develop/firefox-builtin-data-consent/>,
  <https://developer.mozilla.org/en-US/docs/Mozilla/Add-ons/WebExtensions/manifest.json/browser_specific_settings>
- Current releases: <https://product-details.mozilla.org/1.0/firefox_versions.json>
- Add-on policies, source code (section 3.1):
  <https://extensionworkshop.com/documentation/publish/add-on-policies/>
- Policy update of 1 December 2026:
  <https://extensionworkshop.com/documentation/publish/add-on-policies-preview-2026-12/>
- Source code submission:
  <https://extensionworkshop.com/documentation/publish/source-code-submission/>
- Rejection over wasm-pack and Rust versions:
  <https://discourse.mozilla.org/t/i-have-no-understanding-of-what-is-going-on/149581>
- Submission and privacy policy:
  <https://extensionworkshop.com/documentation/publish/submitting-an-add-on/>
- Listing fields and two categories:
  <https://extensionworkshop.com/documentation/develop/create-an-appealing-listing/>
- Categories: <https://addons.mozilla.org/api/v5/addons/categories/>
- Licenses and custom license:
  <https://mozilla.github.io/addons-server/topics/api/licenses.html>,
  <https://mozilla.github.io/addons-server/topics/api/addons.html>
- Signing times: <https://extensionworkshop.com/documentation/publish/signing-and-distribution-overview/>
- Two-factor authentication:
  <https://blog.mozilla.org/addons/2021/03/11/two-factor-authentication-required-for-extension-developers/>
- New Developer Hub:
  <https://blog.mozilla.org/addons/2026/11/20/unveiling-the-all-new-firefox-add-on-developer-hub/>
- `web-ext sign` options:
  <https://extensionworkshop.com/documentation/develop/web-ext-command-reference/>
- wasm-pack releases: <https://github.com/wasm-bindgen/wasm-pack/releases>
