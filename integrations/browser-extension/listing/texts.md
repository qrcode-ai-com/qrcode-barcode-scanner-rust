# Store listings · QR Code & Barcode Scanner 0.1.7

The English texts every store shows. This file is the one copy of them: the build writes
`build/amo-metadata.json` for Firefox Add-ons from it, `npm run store-forms` writes the folder to
upload for each store, and `npm test` checks the lengths, the QR Code AI pages and the names of the
buttons. The other languages are in [chromium-translations.json](chromium-translations.json) (Chrome Web Store and
Edge) and [firefox-translations.json](firefox-translations.json); the name and the summary that
Chrome and Edge show come from the catalogs of [`src/_locales`](../src/_locales).

Each store's form, step by step, is in its own kit: [chrome-web-store.md](chrome-web-store.md),
[edge-add-ons.md](edge-add-ons.md), [firefox-add-ons.md](firefox-add-ons.md) and
[safari.md](safari.md).

## Shared texts

### Name

```text
QR Code & Barcode Scanner
```

### Short description

The `extensionDescription` of the English catalog. The Chrome Web Store and Edge show it as the
summary, at most 132 characters.

```text
Read QR codes and barcodes from web images or local files. Check the decoded text before opening a link.
```

### Long description

Plain text, for the Chrome Web Store and Edge, which show the addresses as written. It links only
what concerns this extension: the same scanner online, and its two guides. The Chrome Web Store
[refuses](https://developer.chrome.com/docs/webstore/program-policies/spam-faq) what "is not directly
relevant to the extension", so the generators are not named here.

```text
Check what a QR code says before you open it, or copy a barcode number without typing it again. QR Code & Barcode Scanner reads the codes in an image, inside your browser.

On a web page, right-click the image and choose "Scan this image". For a screenshot or a file, open the extension from the toolbar, then paste, drop or choose the image. One image can hold several codes: a parcel label with a QR code and a Code 128 barcode gives two results.

Each result shows the format and the exact text, with a button to copy it. A link is never opened for you. Characters that hide or reverse part of an address are marked, so a fake address is easier to see.

It reads 20 formats: QR Code, Micro QR Code, rMQR Code, Data Matrix, Aztec, PDF417, MaxiCode, EAN-13, EAN-8, UPC-A, UPC-E, Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Expanded, GS1 DataBar Limited and Telepen.

Your images stay in the browser. The scanner is part of the extension, so no image and no result is uploaded. For an image on a page, the extension fetches it again from its own site. If that site refuses, you can allow that one site, or save the image and drop it in.

This extension reads images. To use a camera, open the same scanner online, https://qrcode-ai.com/en-US/qr-code-scanner or https://qrcode-ai.com/en-US/barcode-scanner.

Two short guides show each step with this extension, with pictures: https://qrcode-ai.com/en-US/qr-code-scanner/integrations/browser-extension and https://qrcode-ai.com/en-US/barcode-scanner/integrations/browser-extension.

Free and open source, by QR Code AI, a SuperNovae Studio product. Source code: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/integrations/browser-extension
```

### Single purpose

```text
Read the QR codes and barcodes in an image the user chooses, and show their decoded text.
```

### Permission justifications

#### contextMenus

```text
Adds "Scan this image" to the right-click menu of images, so the user can scan an image on a page.
```

#### activeTab

```text
When the user chooses "Scan this image", the extension fetches that one image again from the page's own site to read its bytes. activeTab gives that access for the clicked tab only, at the moment of the click.
```

#### Optional host permissions

For `https://*/*` and `http://*/*`.

```text
No site is granted at install. When the clicked image comes from another site that does not let other sites read it, the scanner page shows an "Allow access" button for that one site. Only on that click does the extension ask the browser for that site (for example https://images.example.com/*), and it uses that access only to fetch the image the user clicked.
```

#### Remote code

```text
No remote code. The scanner engine is a WebAssembly module packaged inside the extension and compiled under the policy script-src 'self' 'wasm-unsafe-eval'. Every script is a file of the package.
```

### Notes for reviewers

```text
QR Code & Barcode Scanner reads QR codes and barcodes from images, in the browser. No account is needed.

How to test: open the toolbar popup and choose a PNG or JPEG that holds a QR code or a barcode, or right-click an image on a web page and choose "Scan this image". Each code is listed with its format and its text. A decoded link is never opened automatically.

Permissions: contextMenus for the menu item; activeTab to fetch the clicked image from the page's own site. Host access is optional and requested for one site only, when the user clicks "Allow access" for an image of another site that refuses cross-site reads.

Languages: the menu item, the page and the listing follow the browser's language. The links to the publisher's online tools appear only when a page exists in that language and region. The choice is made inside the browser. A link opens only on a click and carries no scanned value.

Code: no remote code and no minified code. The extension's own files are written by hand. vendor/qrcode-barcode-scanner-wasm/ is copied unchanged from the npm package @qrcode-ai-com/qrcode-barcode-scanner-wasm 0.14.1: a WebAssembly module built from https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust at tag v0.14.1, and its generated wasm-bindgen glue. scan.js, which auto.js imports, is plain JavaScript that imports and fetches nothing. auto.js validates two small inline WebAssembly byte arrays to check browser support; they are validated, never run. The module is compiled in a worker under script-src 'self' 'wasm-unsafe-eval'. SOURCE.md, in the source package and in integrations/browser-extension of that repository, gives the rebuild steps: npm ci --omit=dev --ignore-scripts, then npm run build-for-amo.
```

## Firefox Add-ons texts

### Permissions, for Firefox reviewers

The Firefox package does not ask for `activeTab`. This paragraph takes the place of the one that
starts with "Permissions:" in the notes above.

```text
Permissions: contextMenus for the menu item, and nothing else at install. Host access is optional and requested for one site only, when the user clicks "Allow access" for an image that its site does not let other sites read. The site of the page is no exception: the menu click alone opens no site to the extension.
```

### Summary for Firefox Add-ons

At most 250 characters.

```text
Read QR codes and barcodes from images. Right-click an image on a page, or drop a file in the toolbar popup. Each code shows its format and exact text. Decoding runs in your browser, no image is uploaded, and a link is never opened for you.
```

### Description for Firefox Add-ons

Firefox Add-ons accepts Markdown links.

```text
Check a QR code or product barcode before you open a link or use a stock number. Right-click an image on a web page and choose “Scan this image”. You can also open the toolbar popup and drop, paste or choose an image file.

To check an image outside the extension, try it in the [QR code reader](https://qrcode-ai.com/en-US/qr-code-scanner) or the [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner). To scan a printed code with a phone, see the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) and the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app).

Each result shows its format and exact text. Copy an individual value or view the full report. An image can contain several formats, including QR Code, Code 128, EAN, UPC and Data Matrix. Decoded links open only if you choose to open them.

Make a sample with the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator), then compare the scanned result with the value you entered.

Files are decoded inside Firefox. For an image on a website, the extension retrieves the image from its original host. If that host restricts access, Firefox can ask for permission for that site. The scanner sends no image or result to QR Code AI.

To recreate the parcel label in the first screenshot, make a [QR code containing a link](https://qrcode-ai.com/en-US/qr-code-generator/link) and a [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128) for the stock number.

Two guides show each step: [scan a QR code with the extension](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/browser-extension) and [scan a barcode with the extension](https://qrcode-ai.com/en-US/barcode-scanner/integrations/browser-extension).

Free and open source. Published by QR Code AI, a SuperNovae Studio product.
```

### Developer comments

```text
Try scanning a photo of a visitor badge that has both a QR code and a Code 128 barcode. Check the web address before opening the QR link, then copy the badge ID exactly as it appears in the barcode result. Send your ideas for the scanner to contact@qrcode-ai.com.
```

### Privacy policy for Firefox Add-ons

```text
QR Code & Barcode Scanner decodes files inside Firefox. The extension has no user account, analytics, advertising or server of its own. It does not collect, sell or share the images or decoded values.

Images you choose, paste or drop are read in memory and discarded when you close the scanner. When you select “Scan this image” on a web page, the extension requests that image from its original host. It requests without cookies first. If the origin refuses, it can retry with that origin’s cookies. If that also fails, the extension can ask you for access to that specific site. You can revoke this in the browser settings. No images or results are sent to QR Code AI.

Decoded text is copied only when you choose Copy text. Links are never opened automatically. The extension remembers your last scanner profile (fast, frame or full) in local storage. Removing the extension removes this preference. All code, including the scanner engine, ships with the extension.

Firefox’s language chooses the texts and the links to the online tools, inside the browser. Such a link opens only when you click it and carries no scanned value.

Contact and support: contact@qrcode-ai.com
```

### Release notes

```text
The scanner now speaks the language of Firefox, in 59 languages, and shows the QR Code AI palm in the toolbar. Links to the online tools appear only when a page exists for your language and region. Engine 0.14.1 also reads GS1 DataBar Limited.
```

## Addresses

- Website: `https://qrcode-ai.com/en-US/qr-code-scanner/integrations/browser-extension`
- Privacy policy: `https://qrcode-ai-com.github.io/privacy/`; the extension's own statement is
  [PRIVACY.md](PRIVACY.md)
- Terms: `https://qrcode-ai-com.github.io/terms/`
- Support: `https://qrcode-ai-com.github.io/support/`; issues also reach the maintainers at
  `https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues`
- Source: `https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/integrations/browser-extension`

The three publisher pages answered on 21 December 2026.

## Images

- Store icon 128 × 128, artwork 96 × 96 inside a transparent margin of 16 px:
  [assets/icon-128.png](assets/icon-128.png).
- Logo 300 × 300, for Edge: [assets/logo-300.png](assets/logo-300.png).
- Four screenshots, 1280 × 800, full bleed, and two promotional tiles, 440 × 280 and
  1400 × 560: [images/](images/). `npm run store-images` captures them again from the real build
  in Playwright's Chromium, on the pictures of `docs/assets/scenes`.
