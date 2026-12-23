# Store listings · QR Code & Barcode Scanner 0.1.9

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
QR code and barcode reader for images, screenshots and files. See the decoded text before you open a link.
```

### Long description

Plain text, for the Chrome Web Store and Edge, which show the addresses as written and keep the line
breaks: the titles in capitals and the short lines are what a visitor skims. Each of the nine addresses
answers a question a user of the extension asks: scan with a camera or a phone, make a code to try it on,
follow a guide, see who publishes it. The Chrome Web Store
[refuses](https://developer.chrome.com/docs/webstore/program-policies/spam-faq) what "is not directly
relevant to the extension", so no address stands alone in a list. The two guides exist in English only: the
other languages give the pages of their own guides.

```text
Scan a QR code straight from your screen, without a phone. QR Code & Barcode Scanner is a QR code reader and a barcode reader for the images, screenshots and files you open in your browser. You read the link or the number before you touch it.

HOW TO SCAN A QR CODE ON YOUR COMPUTER
1. On a web page, right-click the image and choose "Scan this image".
2. For a screenshot or a file, open the extension from the toolbar, then paste, drop or choose the image.
3. Read the format and the exact text of each code. Copy it, or open the link.

AN EXAMPLE
The first picture on this page shows a parcel label with a QR code and a Code 128 barcode. The extension gives two results: the address https://qrcode-ai.com/en-US and the number STOCK-4827.

WHAT IT IS FOR
- See where the QR code of an e-mail, a poster or a website leads before you open it.
- Copy the EAN of a product, a stock number or a tracking number from a photo.
- Read every code on a sheet of labels at once.

WHAT YOU GET
- Every code in the image, each outlined on the picture and listed with its format.
- The site of a link in bold, before you open it. A link is never opened for you.
- A mark on the characters that hide or reverse part of an address, so a fake address is easier to see.
- 20 formats: QR Code, Micro QR Code, rMQR Code, Data Matrix, Aztec, PDF417, MaxiCode, EAN-13, EAN-8, UPC-A, UPC-E, Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Expanded, GS1 DataBar Limited and Telepen.
- PNG, JPEG, WebP and GIF images, up to 32 MB.
- The language of your browser, among 55. No account, no ads and no scan history.

YOUR IMAGES STAY IN THE BROWSER
The scanner is part of the extension, so no image and no result is uploaded. For an image on a page, the extension fetches it again from its own site. If that site refuses, you can allow that one site, or save the image and drop it in.

QUESTIONS
Can it use my camera? It reads images. To use a camera, open the same scanner online: https://qrcode-ai.com/en-US/qr-code-scanner for a QR code, https://qrcode-ai.com/en-US/barcode-scanner for a barcode.
And on a phone? The scanner app reads printed codes: https://qrcode-ai.com/en-US/qr-code-scanner/app for QR codes, https://qrcode-ai.com/en-US/barcode-scanner/app for barcodes.
Can it read a code in a PDF or a video? Take a screenshot, then paste it in the extension.
It says "No code found." What can I do? Choose the "Thorough" mode, or a larger picture that shows the whole code with the light margin around it.
The site refuses to give the image? Allow that one site, or save the image and drop it in the extension.
How do I make a test code? Create a QR code at https://qrcode-ai.com/en-US/qr-code-generator or a barcode at https://qrcode-ai.com/en-US/barcode-generator, scan it, then compare the result with what you typed.
Is there a guide with pictures? Yes, one for each kind of code: https://qrcode-ai.com/en-US/qr-code-scanner/integrations/browser-extension and https://qrcode-ai.com/en-US/barcode-scanner/integrations/browser-extension.

Free and open source, published by QR Code AI, a SuperNovae Studio product: https://qrcode-ai.com/en-US. Source code: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/integrations/browser-extension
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

Languages: the menu item, the page and the listing follow the browser's language. The links to the publisher's online tools appear only when a page exists in that language. The choice is made inside the browser. A link opens only on a click and carries no scanned value.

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
QR code reader and barcode scanner for images. Right-click an image on a page, or drop a file in the toolbar popup. See the format and exact text of each code. Images are decoded in your browser, and a link is never opened for you.
```

### Description for Firefox Add-ons

Firefox Add-ons accepts Markdown: links, lists and bold text. It also turns an e-mail address into a
link to its own home page, in every field that accepts Markdown (seen on the public page on
22 December 2026): these texts give the support page instead. The listing shows the support e-mail
in its own field.

```text
Scan a QR code straight from your screen, without a phone. This add-on is a QR code reader and a barcode reader for the images, screenshots and files you open in Firefox. You read the link or the number before you touch it.

**How to scan a QR code on your computer**

1. Right-click an image on a web page and choose “Scan this image”.
2. For a screenshot or a file, open the toolbar popup, then drop, paste or choose the image.
3. Read the format and the exact text of each code. Copy it, or open the link.

**An example**

The first picture on this page shows a parcel label with a QR code and a Code 128 barcode. The add-on gives two results: the address https://qrcode-ai.com/en-US and the number STOCK-4827.

**What it is for**

- See where the QR code of an e-mail, a poster or a website leads before you open it.
- Copy the EAN of a product, a stock number or a tracking number from a photo.
- Read every code on a sheet of labels at once.

**What you get**

- Every code in the image, each outlined on the picture and listed with its format.
- The site of a link in bold, before you open it. A link is never opened for you.
- A mark on the characters that hide or reverse part of an address, so a fake address is easier to see.
- 20 formats: QR Code, Micro QR Code, rMQR Code, Data Matrix, Aztec, PDF417, MaxiCode, EAN-13, EAN-8, UPC-A, UPC-E, Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Expanded, GS1 DataBar Limited and Telepen.
- PNG, JPEG, WebP and GIF images, up to 32 MB.
- No account, no ads and no scan history.

**Your images stay in Firefox**

Files are decoded inside Firefox. For an image on a website, the extension retrieves the image from its original host. If that host restricts access, Firefox can ask for permission for that site. The scanner sends no image or result to QR Code AI.

**Go further**

To check an image or use a camera without the add-on, open the [QR code reader](https://qrcode-ai.com/en-US/qr-code-scanner) or the [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) online. To scan a printed code with a phone, see the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) and the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app).

Two guides show each step with pictures: [scan a QR code with the extension](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/browser-extension) and [scan a barcode with the extension](https://qrcode-ai.com/en-US/barcode-scanner/integrations/browser-extension).

Make a sample with the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator), then compare the scanned result with the value you entered. To recreate the parcel label in the first screenshot, make a [QR code containing a link](https://qrcode-ai.com/en-US/qr-code-generator/link) and a [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128) for the stock number.

If a code is not found, choose the “Thorough” mode, or a larger picture that shows the whole code with the light margin around it. For a code in a PDF or a video, take a screenshot and paste it in the popup.

Free and open source. Published by [QR Code AI](https://qrcode-ai.com/en-US), a SuperNovae Studio product.
```

### Developer comments

```text
Try it on a photo of a parcel label that has both a QR code and a Code 128 barcode. Check the web address before you open the QR link, then copy the stock number exactly as it appears in the barcode result. Tell us what you would like the scanner to do on the [support page](https://qrcode-ai-com.github.io/support/).
```

### Privacy policy for Firefox Add-ons

```text
QR Code & Barcode Scanner decodes files inside Firefox. The extension has no user account, analytics, advertising or server of its own. It does not collect, sell or share the images or decoded values.

Images you choose, paste or drop are read in memory and discarded when you close the scanner. When you select “Scan this image” on a web page, the extension requests that image from its original host. It requests without cookies first. If the origin refuses, it can retry with that origin’s cookies. If that also fails, the extension can ask you for access to that specific site. You can revoke this in the browser settings. No images or results are sent to QR Code AI.

Decoded text is copied only when you choose Copy text. Links are never opened automatically. The extension remembers your last scanner profile (fast, frame or full) in local storage. Removing the extension removes this preference. All code, including the scanner engine, ships with the extension.

Firefox’s language chooses the texts and the links to the online tools, inside the browser. Such a link opens only when you click it and carries no scanned value.

Contact and support: https://qrcode-ai-com.github.io/support/
```

### Release notes

```text
The scanner shows the picture it read, with each code outlined on it, and the site of a link in bold before you open it.

It speaks the language of Firefox, in 59 languages. Links to the online tools appear whenever a page exists in your language: Latin American Spanish and Australian English now have theirs.

Engine 0.14.1 also reads GS1 DataBar Limited. The toolbar shows the QR Code AI palm.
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
