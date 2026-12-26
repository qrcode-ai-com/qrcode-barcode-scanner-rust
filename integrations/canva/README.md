<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-canva-dark.gif?v=12d5bef9165d">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-canva-light.gif?v=7d6f43ff92ee" alt="QR Barcode Scanner for Canva: the Canva logo, the Apps panel and the Scan selected image button of the app, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Barcode Scanner · Canva app 0.1.10

A Canva app that reads the QR codes and barcodes in an image of your design. Select an image, choose a profile and click Scan selected image: the panel lists each code with its format and its exact text, and can compare it with the text you expect. The published WebAssembly engine 0.15.0 runs inside the app's panel, in your browser: the image is not sent to any other service, and a decoded link is never opened for you.

Version 0.1.9 has been in review at Canva since 22 December 2026, and [CHANGELOG.md](CHANGELOG.md) says what changed. Until Canva lists the app, you can run it from a build of this folder in your own Canva developer app, as shown below.

Follow the [English tutorial](https://qrcode-ai-com.github.io/canva-qr-barcode-scanner/) or the [tutoriel en français](https://qrcode-ai-com.github.io/fr/scanner-qr-code-canva/) to scan the sample label and compare the product code.

The same engine runs on the web as the [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and the [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) of QR Code AI. The [QR code scanner Canva guide](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/canva) and the [barcode scanner Canva guide](https://qrcode-ai.com/en-US/barcode-scanner/integrations/canva) explain this app for each use. If a page is unavailable, this README and the listing kit in [LISTING.md](LISTING.md) remain the reference.

To make a test image with a known value, use the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator). Place it in a design, keep the text you encoded, then type it in Expected text: each code shows Matches or Differs, character for character, leading zeroes included.

A code that reads on screen can still fail on paper, where size, ink and light change. Scan the first print with the free [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) before you order the rest.

<p align="center">
  <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/integrations/canva/media/panel-results.png" alt="The app's panel beside a packing label with a Code 128 barcode and a QR code: the panel found two codes, STOCK-4827 marked Matches and https://qrc-ai.com/76xMa marked Differs from the expected text" width="100%">
</p>

The picture shows version 0.1.8 of the app, with engine 0.14.1, in its test page, which stands in for Canva's side panel. It read the [sample packing label](examples/packing-label/studio-dispatch-packing-label.png) in the full profile, with `STOCK-4827` as the expected text.

Follow the [packing label walkthrough · galerie en français et en anglais](examples/packing-label/GALLERY.md) for three views from the Canva editor and a downloadable label to scan before printing.

## Use

On a blank page, the panel shows the Studio Dispatch packing label. Click **Scan sample label** to read its QR code and Code 128 with the selected profile. To place the original in your own design, download the [sample PNG](examples/packing-label/studio-dispatch-packing-label.png) and add it through Canva’s **Uploads**.

1. In the Canva editor, open the app from the Apps panel.
2. Select an image in your design. The panel says how many images are selected; it reads the first five.
3. Choose a profile. **Full** finds the most codes and also scores QR codes, **Fast** suits clear images and **Frame** is the quickest.
4. Optionally type the text you expect in **Expected text**.
5. Click **Scan selected image**. A progress bar shows how far the scan is, and **Cancel scan** stops it. Each code then appears on its own card, with its format (QR Code, Code 128 and so on), its kind (link, text, Wi-Fi network and others) and its exact text. Invisible characters are shown by their code point, such as `⟨U+200B⟩`.
6. **Full report** opens the engine's JSON report of each image, with where each code was measured. Measurements are rounded to one decimal, and decoded values are shown as they are.

The app reads the original file of the image you placed, at full size. Cropping, filters and anything layered over the image on the page are not applied, so a code hidden by a crop is still read, and a code drawn over the image is not.

<!-- qrcode-ai-readme-actions:v2 -->

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20check%20that%20the%20QR%20codes%20and%20barcodes%20of%20a%20Canva%20design%20still%20scan%20before%20I%20print%20it%3F%20This%20is%20about%20QR%20Barcode%20Scanner%20%C2%B7%20Canva%20app%200.1.10%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20A%20Canva%20app%20that%20reads%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%20of%20your%20design.%20Select%20an%20image%2C%20choose%20a%20profile%20and%20click%20Scan%20selected%20image%3A%20the%20panel%20lists%20each%20code%20with%20its%20format%20and%20its%20exact%20text%2C%20and%20can%20compare%20it%20with%20the%20text%20you%20expect.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fcanva%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fcanva%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fcanva%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20check%20that%20the%20QR%20codes%20and%20barcodes%20of%20a%20Canva%20design%20still%20scan%20before%20I%20print%20it%3F%20This%20is%20about%20QR%20Barcode%20Scanner%20%C2%B7%20Canva%20app%200.1.10%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20A%20Canva%20app%20that%20reads%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%20of%20your%20design.%20Select%20an%20image%2C%20choose%20a%20profile%20and%20click%20Scan%20selected%20image%3A%20the%20panel%20lists%20each%20code%20with%20its%20format%20and%20its%20exact%20text%2C%20and%20can%20compare%20it%20with%20the%20text%20you%20expect.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fcanva%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fcanva%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fcanva%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20check%20that%20the%20QR%20codes%20and%20barcodes%20of%20a%20Canva%20design%20still%20scan%20before%20I%20print%20it%3F%20This%20is%20about%20QR%20Barcode%20Scanner%20%C2%B7%20Canva%20app%200.1.10%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20A%20Canva%20app%20that%20reads%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%20of%20your%20design.%20Select%20an%20image%2C%20choose%20a%20profile%20and%20click%20Scan%20selected%20image%3A%20the%20panel%20lists%20each%20code%20with%20its%20format%20and%20its%20exact%20text%2C%20and%20can%20compare%20it%20with%20the%20text%20you%20expect.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fcanva%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fcanva%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fcanva%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20check%20that%20the%20QR%20codes%20and%20barcodes%20of%20a%20Canva%20design%20still%20scan%20before%20I%20print%20it%3F%20This%20is%20about%20QR%20Barcode%20Scanner%20%C2%B7%20Canva%20app%200.1.10%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20A%20Canva%20app%20that%20reads%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%20of%20your%20design.%20Select%20an%20image%2C%20choose%20a%20profile%20and%20click%20Scan%20selected%20image%3A%20the%20panel%20lists%20each%20code%20with%20its%20format%20and%20its%20exact%20text%2C%20and%20can%20compare%20it%20with%20the%20text%20you%20expect.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fcanva%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fcanva%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fcanva%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I check that the QR codes and barcodes of a Canva design still scan before I print it? This is about QR Barcode Scanner · Canva app 0.1.10, part of the open-source QR Code & Barcode Scanner by QR Code AI. Provided README context (verify against the sources): A Canva app that reads the QR codes and barcodes in an image of your design. Select an image, choose a profile and click Scan selected image: the panel lists each code with its format and its exact text, and can compare it with the text you expect. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/canva/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/integrations/canva https://qrcode-ai.com/en-US/barcode-scanner/integrations/canva https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Permissions, and why

The app opens beside the design. It uses `canva:design:content:read` to read the image selection and `canva:asset:private:read` to get a temporary URL for the selected image’s original file. The [manifest](canva-app.json) declares both permissions as mandatory for the design editor. Scanning runs locally and requires no app login.

## Privacy

The only network request the app makes is to download the selected image from the temporary URL Canva gives it. The engine reads the image in the panel, in the browser. The app has no analytics, no cookies and no storage, and keeps nothing after you close it. Decoded URLs remain plain text. The panel offers no external navigation.

## Try it from a build

You need Node.js 22.19 or later on the 22 line, or Node.js 24 or later, and a Canva account with access to the [Canva Developer Portal](https://www.canva.com/developers/apps). From a checkout of this repository:

```sh
cd integrations/canva
npm ci --ignore-scripts
npm run build
```

The build checks that the installed scanner package is version 0.15.0 under `MIT AND Apache-2.0 AND ISC`, that it ships its `LICENSE`, `LICENSE-APACHE-2.0` and GS1 `NOTICE`, and that its WebAssembly module has the pinned SHA-256, then writes `dist/app.js`, `dist/messages_en.json` and `build/build-receipt.json`.

In the Developer Portal, create an app for yourself, enrol it in the design editor intent, enable both required read permissions listed above, upload `dist/app.js` as its bundle, then preview it in the editor. A preview app is visible to your account only. Read [LICENSE-NOTES.md](LICENSE-NOTES.md) before you pass the built file to anyone else.

## Build and test

```sh
npm ci --ignore-scripts
npm run build              # dist/app.js, dist/messages_en.json and build/build-receipt.json
npm test                   # Node unit tests, no browser
node node_modules/playwright/cli.js install chromium
npm run test:canva-csp     # dist/app.js in Playwright's Chromium under Canva's policy
npm run listing            # the icon and featured images for the listing, in build/listing/
```

- `npm run build` bundles the app into one JavaScript file with esbuild, as Canva requires, with the engine inlined by [integrations/wasm-inline](../wasm-inline/README.md). It fails if the file is larger than 5,000,000 bytes, and it extracts the panel's strings for Canva's translation with their descriptions. The same lockfile gives the same bytes.
- `npm test` drives the scanner with fake Canva functions and the real engine: it reads the mixed test image in fast, frame and full, reads at most five images, keeps going past one that fails, cancels a scan and its download, closes each message, and starts an engine again after a failure. It also checks the manifest, the size of the file, the engine module inside it, the license texts at its end and the strings, where every number of things must have its plural forms.
- `npm run test:canva-csp` serves the built file in a test page under Canva's content security policy, word for word, with a fake of the parts of Canva's SDK the app's packages read. It reads the mixed test image in the three profiles, checks the spacing between and inside sections, that one thing scrolls in a short panel, a tall one and under very long results in both themes, long values at 320 pixels, progress and cancel from the keyboard, the absence of outgoing links, the empty and error states and both themes, and that every request is the page, the app or the temporary URL. A control run without `'wasm-unsafe-eval'` must fail to start the engine, which shows the policy is enforced. It writes the three reports under `build/acceptance/` for `scripts/destination-acceptance.py`, and screenshots under `build/screenshots/`.

Canva itself is not part of these tests. The `integration-canva` workflow runs them on every change to this folder; running the file in the Canva editor is the owner's step before submission.

## What Canva receives

Canva takes one JavaScript file of at most 5 MB, with no code splitting. `dist/app.js` holds the app, React, Canva's App UI Kit and SDK packages, the engine's WebAssembly module as base64, and at its end the license text of every package in it. See the build receipt for the exact sizes and hashes.

Canva's policy for apps allows WebAssembly (`'wasm-unsafe-eval'`) but no worker (`worker-src 'none'`), so the engine runs on the panel's own thread. The engine holds the panel while it reads an image, for 20 seconds at most. **Cancel scan** stops a download at once; while the engine reads an image, it takes effect as soon as that image is done. An image that runs out of time says so, even when some of its codes were found. The listing values, the media and the owner's steps are in [LISTING.md](LISTING.md).

## Limits

- It reads PNG, JPEG, WebP and GIF images. HEIC, AVIF and TIFF images are refused with a message. A vector graphic (SVG) does not count as an image in Canva's selection, so the panel cannot scan it: export it as a PNG first.
- Images larger than 32 MB are refused. The first five selected images are read.
- It reads the original image file, not the image as cropped or edited on the page, and not a video or a whole page.
- Version 0.1.9 is tested in Playwright's Chromium under Canva's policy, and was tried in the Canva editor in both themes on 22 December 2026.

## How it works

<!-- qrcode-ai-readme-media:v1 -->
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/how-browser-dark.gif?v=32206e525b2c">
    <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/how-browser-light.gif?v=248e5382e6cc" alt="How the browser package works, in three steps: install and initialize, pass an image or a camera frame to the engine in the page, and read the report" width="100%">
  </picture>
</p>
<!-- /qrcode-ai-readme-media:v1 -->

The picture shows the three steps of the browser package, and the app follows them. When the panel opens, the app compiles the WebAssembly module carried in its file. When you scan, it asks Canva for a temporary URL of the selected image, downloads the original file, and hands its bytes to the engine with the chosen profile. The report comes back as JSON, and the panel shows each code as text.

## What it returns

<!-- qrcode-ai-readme-media:v1 -->
<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#examples">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-dark.png?v=f17e7cda09dd">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-light.png?v=8f49f18f6114" alt="A QR code and Code 128 decoded from the same image, each outlined where the engine measured it" width="100%">
    </picture>
  </a>
</p>
<!-- /qrcode-ai-readme-media:v1 -->

The picture is a recorded scan of a parcel that holds a QR code and a Code 128 barcode. The app reads a plain image with the same two codes in its tests: the QR code gives `https://qrc-ai.com/76xMa` and the barcode gives `STOCK-4827`, in one report. The panel lists each code with its format and exact text; the full report also holds where the engine measured it.

## What it reads

<!-- qrcode-ai-readme-media:v1 -->
<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-dark.gif?v=5ff78a54fe52">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-light.gif?v=e1461b6e7066" alt="The code families the engine reads: QR codes, matrix and stacked codes such as Data Matrix, retail barcodes such as EAN-13, and other linear barcodes such as Code 128" width="100%">
    </picture>
  </a>
</p>
<!-- /qrcode-ai-readme-media:v1 -->

The WebAssembly module of engine 0.15.0 reads these 20 formats, and codes of different formats in one image come back in one report.

- QR: QR Code, Micro QR Code, rectangular Micro QR Code (rMQR)
- Matrix and stacked: Data Matrix, Aztec, PDF417, MaxiCode
- Retail: EAN-13, EAN-8, UPC-A, UPC-E
- Other linear: Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen

The engine's [supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats) section states the known limits.

## The same engine in other runtimes

<!-- qrcode-ai-readme-media:v1 -->
<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#get-started">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/runtimes-dark.png?v=57c63428574b">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/runtimes-light.png?v=6dbd5a8cf5ba" alt="One engine in the language you write: Rust on crates.io, Node.js and the browser on npm, Python on PyPI, Go, PHP, and the qrscan command line" width="100%">
    </picture>
  </a>
</p>
<!-- /qrcode-ai-readme-media:v1 -->

The app uses the browser package. The Rust, Node.js, browser and Python packages hold the same engine. The Go and PHP packages hold no decoder: each one starts `qrscan` and hands you its report. Every route is listed in the [scanner repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust).

## For maintainers

The app follows Canva's documentation. The design and listing pages were read again on 22 December 2026, the others on 21 November 2026:

- [Content security policy](https://www.canva.dev/docs/apps/content-security-policy/): the policy the test serves, word for word.
- [Bundling apps](https://www.canva.dev/docs/apps/bundling-apps/): one file, 5 MB, no code splitting.
- [Selection](https://www.canva.dev/docs/apps/selection/) and [registerOnChange](https://www.canva.dev/docs/apps/api/latest/design-selection-register-on-change): the image selection and its draft.
- [Design editor intent](https://www.canva.dev/docs/apps/intents/design-editor/implementation-guide): `prepareDesignEditor` and `render`.
- [Permissions](https://www.canva.dev/docs/apps/configuring-permissions) for design content and [temporary asset URLs](https://www.canva.dev/docs/apps/api/latest/asset-get-temporary-url/).
- [App UI Kit](https://www.canva.dev/docs/apps/app-ui-kit/quickstart) with the guidelines on [layout](https://www.canva.dev/docs/apps/design-guidelines/layout/), [spacing](https://www.canva.dev/docs/apps/design-guidelines/spacing/), [loading](https://www.canva.dev/docs/apps/design-guidelines/loading/), [errors](https://www.canva.dev/docs/apps/design-guidelines/errors/) and [accessibility](https://www.canva.dev/docs/apps/design-guidelines/accessibility): the panel's components, its spacing scale, its states and both themes.
- [Localization](https://www.canva.dev/docs/apps/localization/recommended-workflow): the strings with descriptions, extracted with FormatJS, in the [ICU syntax](https://www.canva.dev/docs/apps/localization/icu-syntax/) Canva takes.
- [Testing](https://www.canva.dev/docs/apps/testing/) and the [unit test example](https://www.canva.dev/docs/apps/examples/unit-test).
- [Submission checklist](https://www.canva.dev/docs/apps/submission-checklist/), [app listing guidelines](https://www.canva.dev/docs/apps/app-listing-guidelines/written-content/), [app icon](https://www.canva.dev/docs/apps/app-listing-guidelines/app-icon/), [featured image](https://www.canva.dev/docs/apps/app-listing-guidelines/featured-image/), [app links](https://www.canva.dev/docs/apps/app-listing-guidelines/app-urls/) and [submitting apps](https://www.canva.dev/docs/apps/submitting-apps/): the values in [LISTING.md](LISTING.md).

Canva's packages are pinned to exact versions. When one changes, rebuild, run both tests, and check that the fake host in `test/canva-csp.mjs` still provides every `canva_sdk` path the new packages read: they read them when they load, so a missing one fails at once.

## License of the app file

The app's own source in this folder is under the MIT License, in [LICENSE](LICENSE). The built `dist/app.js` also holds engine 0.15.0, licensed `MIT AND Apache-2.0 AND ISC`: MIT for its project-authored source, Apache-2.0 for the GS1 Barcode Syntax Dictionary it holds, the tables and checks generated or rewritten from it, and its reader parts derived from rxing, ISC for its QR code search derived from quirc, and Canva's packages under Canva's license, which allows their use on the Canva Platform only. Versions 0.1.2 and 0.1.3 used the MIT engine 0.12.3 and version 0.1.1 the MIT engine 0.12.0; version 0.1.0 used engine 0.11.0 under AGPL-3.0-or-later. [LICENSE-NOTES.md](LICENSE-NOTES.md) lists every part.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**.

<!-- qrscan-source-license:v1 -->

## Source license

Project-authored scanner code and documentation in this checkout are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute this source in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version. A pinned engine, adapter or bundle may therefore have different terms from this working source. Read its packaged license and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) before reuse. The source change does not replace an archive or publish a new version.

<!-- /qrscan-source-license:v1 -->
