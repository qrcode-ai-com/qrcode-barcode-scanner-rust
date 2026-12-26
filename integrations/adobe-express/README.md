# QR Code & Barcode Scanner add-on for Adobe Express 0.1.11

An add-on for Adobe Express that reads the QR codes and barcodes on a page of your design. Click Scan this page, Scan first 20 pages or Scan an image file: the panel lists each code with its format and its exact text, and can compare it with the text you expect. The published WebAssembly engine 0.15.0 runs inside the add-on's panel, in your browser: the page is not sent to any other service, and a decoded web address opens only when you click it.

Adobe has been reviewing version 0.1.10 since 22 December 2026. This folder holds version 0.1.11, with scanner 0.15.0, which follows it: [CHANGELOG.md](CHANGELOG.md) says what changes. The add-on is still not public, so you cannot find it among the add-ons of Adobe Express. Until Adobe lists it, you can run it from a build of this folder with a private link of your own, as shown below. Check the [guide for Adobe Express](https://qrcode-ai-com.github.io/support/#adobe-express) for panel instructions.

For exported images, try the [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner). See the Adobe Express guides for [QR codes](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/adobe-express) and [barcodes](https://qrcode-ai.com/en-US/barcode-scanner/integrations/adobe-express). Use the [URL QR example](https://qrcode-ai.com/en-US/qr-code-generator/link) or [Code 128 example](https://qrcode-ai.com/en-US/barcode-generator/code-128) to prepare a test label.

To make a test page with a known value, use the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator). Place the code on a page, keep the text you encoded, then type it in Expected text: each code shows Matches or Differs, character for character, leading zeroes included.

Once the page is printed, read it the way your public will, with a phone. The free [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) shows the address behind a poster, and the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) the number under a product barcode.

![Alta Mar concert poster and matching QR code in the scanner panel](listing/01-Alta-Mar.jpg)

![Melo beverage label and matching Code 128 value in the scanner panel](listing/02-Melo.jpg)

These captures show version 0.1.10 in Adobe Express. The QR code contains a sample URL. The label encodes `48270136`. The picture below shows the panel in its test page, beside the picture that it read: the QR code of a gallery placard, which matches the expected text.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="media/screenshot-dark.png">
    <img src="media/screenshot-light.png" alt="A blue and white gallery placard with a large QR code on a turquoise wall, beside the panel of version 0.1.10 after a scan: the Full profile, the expected text https://qrcode-ai.com/barcode-scanner, the three Scan buttons, then the QR code found, whose link matches the expected text">
  </picture>
</p>

## Use

1. In Adobe Express, open the add-on from **Add-ons** in the left rail.
2. Choose a profile, as described [below](#profiles). **Full** is the one to start with.
3. Optionally type the text you expect in **Expected text**.
4. Click **Scan this page** to read the page you are on, **Scan first 20 pages** to read up to 20 pages from the start of the document, or **Scan an image file** to read a PNG, JPEG, WebP or GIF file of up to 32 MB from your computer. **Cancel** or the Escape key stops a scan; the pages it already read stay in the list.
5. Each code appears under its page with its format (QR Code, Code 128 and so on), its kind (link, text, Wi-Fi network and others) and its exact text. Invisible characters are shown by their code point, such as `⟨U+200B⟩`. **Copy** puts the exact text on the clipboard. A web address is also a link, which opens in a new tab.
6. Close a message with its × button. **Clear results** empties the list.
7. **Full report** shows, to read only, the engine's JSON report for the first page or file, with where each code was measured.

A page is read as Adobe Express draws it: crops, layers and effects are applied, so a code hidden under another element is not read, and a code made of several elements is read as one picture. The page is read at the size Adobe Express renders it; a code that is very small on a large page can be too small to read, and scanning its image file reads it at full size.

Open a page before you rely on its result. For a page that you have not opened since the document was loaded, Adobe Express draws the images from reduced copies, and thin bars blur. In a test in Adobe Express, **Scan first 20 pages** found the QR code of such a page and missed its Code 128 barcode; once the page had been opened, it found both. The picture has the same size in both cases, so the panel cannot tell which pages are concerned. After each scan of several pages it says what to do: if a code is missing, open its page and choose **Scan this page**.

<!-- qrcode-ai-readme-actions:v2 -->

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20check%20the%20QR%20codes%20and%20barcodes%20of%20an%20Adobe%20Express%20design%20before%20I%20print%20it%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20add-on%20for%20Adobe%20Express%200.1.11%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20An%20add-on%20for%20Adobe%20Express%20that%20reads%20the%20QR%20codes%20and%20barcodes%20on%20a%20page%20of%20your%20design.%20Click%20Scan%20this%20page%2C%20Scan%20first%2020%20pages%20or%20Scan%20an%20image%20file%3A%20the%20panel%20lists%20each%20code%20with%20its%20format%20and%20its%20exact%20text%2C%20and%20can%20compare%20it%20with%20the%20text%20you%20expect.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fadobe-express%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fadobe-express%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fadobe-express%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20check%20the%20QR%20codes%20and%20barcodes%20of%20an%20Adobe%20Express%20design%20before%20I%20print%20it%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20add-on%20for%20Adobe%20Express%200.1.11%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20An%20add-on%20for%20Adobe%20Express%20that%20reads%20the%20QR%20codes%20and%20barcodes%20on%20a%20page%20of%20your%20design.%20Click%20Scan%20this%20page%2C%20Scan%20first%2020%20pages%20or%20Scan%20an%20image%20file%3A%20the%20panel%20lists%20each%20code%20with%20its%20format%20and%20its%20exact%20text%2C%20and%20can%20compare%20it%20with%20the%20text%20you%20expect.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fadobe-express%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fadobe-express%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fadobe-express%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20check%20the%20QR%20codes%20and%20barcodes%20of%20an%20Adobe%20Express%20design%20before%20I%20print%20it%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20add-on%20for%20Adobe%20Express%200.1.11%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20An%20add-on%20for%20Adobe%20Express%20that%20reads%20the%20QR%20codes%20and%20barcodes%20on%20a%20page%20of%20your%20design.%20Click%20Scan%20this%20page%2C%20Scan%20first%2020%20pages%20or%20Scan%20an%20image%20file%3A%20the%20panel%20lists%20each%20code%20with%20its%20format%20and%20its%20exact%20text%2C%20and%20can%20compare%20it%20with%20the%20text%20you%20expect.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fadobe-express%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fadobe-express%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fadobe-express%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20check%20the%20QR%20codes%20and%20barcodes%20of%20an%20Adobe%20Express%20design%20before%20I%20print%20it%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20add-on%20for%20Adobe%20Express%200.1.11%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20An%20add-on%20for%20Adobe%20Express%20that%20reads%20the%20QR%20codes%20and%20barcodes%20on%20a%20page%20of%20your%20design.%20Click%20Scan%20this%20page%2C%20Scan%20first%2020%20pages%20or%20Scan%20an%20image%20file%3A%20the%20panel%20lists%20each%20code%20with%20its%20format%20and%20its%20exact%20text%2C%20and%20can%20compare%20it%20with%20the%20text%20you%20expect.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fadobe-express%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fadobe-express%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fadobe-express%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I check the QR codes and barcodes of an Adobe Express design before I print it? This is about QR Code & Barcode Scanner add-on for Adobe Express 0.1.11, open source and published by QR Code AI. Provided README context (verify against the sources): An add-on for Adobe Express that reads the QR codes and barcodes on a page of your design. Click Scan this page, Scan first 20 pages or Scan an image file: the panel lists each code with its format and its exact text, and can compare it with the text you expect. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/adobe-express/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/integrations/adobe-express https://qrcode-ai.com/en-US/barcode-scanner/integrations/adobe-express https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Profiles

The three profiles read the same 20 formats. They differ in how long they look for a code that is hard to read.

| Profile | Use it for | What it does | What it can miss |
| --- | --- | --- | --- |
| **Full** | a final check, and any artistic, small or damaged code | every step: the image small and at full size, then with stronger contrast and inverted colors, then a deep search for styled QR codes. The report also scores the QR code. | the least of the three |
| **Fast** | clear codes, or many pages | the same without the deep search, with a shorter score | artistic, very small or damaged codes |
| **Frame** | large and sharp codes | one quick pass: the image as it is, small and at full size, without the contrast step and without a score | small, stylized, inverted or low-contrast codes |

Each result names the profile and the time it took, so you can scan the same image file with each one and compare. These are three images of this repository, read by the engine of the package:

| Image | Full | Fast | Frame |
| --- | --- | --- | --- |
| A clear label with a QR code and a barcode | 2 codes, 0.7 s | 2 codes, 0.6 s | 2 codes, 0.6 s |
| A styled QR code | 1 code, 0.6 s | 1 code, 0.6 s | no code, 0.1 s |
| An artistic QR code | 1 code, 1.1 s | no code, 0.7 s | no code, 0.2 s |

The times are processor time in Node.js 22 on an Apple M3 Pro, the lowest of nine runs, rounded. Yours depend on your computer and browser, and are longer for a large image or an image without a code.

A scan of one image stops at the first step that ends after 20 seconds, and the panel says so. If Fast or Frame finds nothing, the panel suggests Full.

## Permissions, and why

The [manifest](src/manifest.json) asks for:

- `renditionPreview`: the preview renditions that the panel decodes.
- `allow-popups` and `allow-popups-to-escape-sandbox`: a link that you click opens in a new tab, as an ordinary page. These links are the web addresses decoded from your page or file, six fixed QR Code AI pages and the source code of the add-on. Only `http` and `https` addresses become links, and none opens without a click.
- `clipboard-write`: the Copy button of each decoded value, the only text that the panel can copy. The add-on never reads the clipboard.

It asks for no download, camera, microphone or OAuth access.

## Privacy

The add-on loads the Adobe Express SDK and the packaged panel. Page previews and files are decoded locally, with no tracking or scan history. Selecting a QR Code AI tool opens a fixed regional URL. Neither the file nor the results are passed to that website. Clicking a decoded address opens that address, which its website sees as any other visit; the add-on tells it nothing else.

## Try it from a build

You need Node.js 22.19 or later on the 22 line, or Node.js 24 or later, and an Adobe Express account with add-on development turned on in its settings, as Adobe's [getting started guide](https://developer.adobe.com/express/add-ons/docs/guides/getting-started/hello-world) shows. From a checkout of this repository:

```sh
cd integrations/adobe-express
npm ci --ignore-scripts
npm run build
```

The build checks that the installed scanner package is version 0.15.0 under MIT AND Apache-2.0 AND ISC and that its WebAssembly module has the pinned SHA-256, then writes `dist/`, the package `build/qrcode-barcode-scanner-adobe-express-0.1.11.zip` and `build/build-receipt.json`.

From the Adobe Express home page, open **Add-ons** in the left-hand navigation, create a listing, and in its **Private link** tab upload the zip, as Adobe's [private link guide](https://developer.adobe.com/express/add-ons/docs/guides/build/distribute/private-dist) describes. Adobe checks the package and gives a link that opens the add-on for you and anyone you share it with. Read [LICENSE-NOTES.md](LICENSE-NOTES.md) before you share it.

Adobe accepts a version number once, for the private link and the public listing together. If you mean to submit a version to the public listing, never upload that zip to the **Private link** tab: upload a copy whose `manifest.json` has another `version`, such as 0.0.10, with every other file unchanged.

## Build and test

```sh
npm ci --ignore-scripts
npm run build              # dist/, the zip and build/build-receipt.json
npm test                   # Node unit tests, no browser
node node_modules/playwright/cli.js install chromium
npm run test:express       # the zip in Playwright's Chromium, in a stand-in for Adobe Express
npm run listing            # the icon and screenshots for the listing, in build/listing/
```

- `npm run build` copies the panel from `src/`, bundles `src/worker.js` with esbuild into one classic worker script with the engine inlined by [integrations/wasm-inline](../wasm-inline/README.md), adds the license files, and writes the zip with `manifest.json` at its root. It refuses a hidden file, a path that is not relative, a reference to a file outside the package, a remote import other than the SDK, and code built from text. Entries are stored with one fixed date, so the same lockfile gives the same bytes on any machine.
- `npm test` checks the result helpers, which texts become links, how a scan is stopped, the contrast of the colors, the limits that the panel states against the engine, the codes that the [Profiles](#profiles) table states for its three pictures, the 43 dictionaries, the manifest, the package checks, the zip, and that [LISTING.md](LISTING.md) names the size and SHA-256 of the zip just built and keeps Adobe's character limits, then runs the built `scanner-worker.js` in a plain JavaScript context with the real engine: it reads the mixed test image in fast, frame and full and states an image it cannot read.
- `npm run test:express` opens a page with a canvas and the panel in an iframe that has the permissions of the manifest. The files come from the zip, at an HTTPS origin of their own, as in Adobe Express, and the SDK address answers with a fake SDK that renders test pages as PNG and switches themes and languages. It reads the mixed test page in the three profiles; tries to copy, select and drag the interface onto the canvas; cancels a long scan and scans again; opens a decoded link; closes each kind of message; reads files at and above each limit; reads a page that comes blurred until it is opened; and checks the document, empty, error and offline states, the keyboard, both themes, forced colors, and that all 43 languages fit. Every request must be a file of the package or the SDK address, and nothing may be left in storage. It writes the three reports under `build/acceptance/` for `scripts/destination-acceptance.py`, and the screenshots under `build/screenshots/`. With `-- --browser firefox` or `-- --browser webkit` it runs in that browser.

Adobe Express itself is not part of these tests. The `integration-adobe-express` workflow runs them on every change to this folder; running the package in Adobe Express through a private link is the owner's step before submission.

## What Adobe Express receives

The ZIP has 21 files, with the manifest at the root. The panel loads a single worker with the WebAssembly engine embedded. The build records the checksum of each file and the revision of the engine. See [license notes](LICENSE-NOTES.md) for all components.

The engine runs in a dedicated worker, so the panel stays responsive while it reads. The engine cannot be interrupted in the middle of an image, so Cancel ends its worker and starts a new one. The listing values, the media and the owner's steps are in [LISTING.md](LISTING.md).

## Limits

- It reads PNG, JPEG, WebP and GIF files. SVG, HEIC, AVIF, TIFF, BMP and PDF files are refused with a message.
- A file can have up to 32 MB, counted as 33,554,432 bytes. An image can have up to 10,000 pixels per side and 64 megapixels in total.
- Scan first 20 pages reads the first 20 pages, one after another. It can miss a small barcode on a page that you have not opened, as explained in [Use](#use). One image lists up to 16 codes, and the panel says when there are more.
- Copies of one code in an image are one row. When an image holds several barcodes, the engine can miss some of them: scan each one, or a closer image, to be sure.
- Cancel cannot interrupt Adobe Express while it renders a page: the panel drops that page, and the next scan waits for it.
- A page is read as rendered by Adobe Express, at its rendition size.
- The language menu offers 51 regional settings across 43 dictionaries. Automatic mode follows Adobe Express. Other languages use the English panel. Nine links to qrcode-ai.com end the panel, for the scanners, the phone apps, the generators, the guides and the home page: in the reader's region for the 48 that have pages, in the same language for its other regions, and in English for the rest, Bengali, Welsh and Filipino included. Their heading names the language of the pages. A language change keeps the last result.
- The tests run in Playwright's Chromium, Firefox and WebKit with a stand-in for Adobe Express. Firefox can take much longer than the others on a busy computer. Version 0.1.10 was run in Adobe Express on 22 December 2026, in Chrome on macOS, from a copy that differs only by its version number.

## How it works

<!-- qrcode-ai-readme-media:v1 -->
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/how-browser-dark.gif?v=32206e525b2c">
    <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/how-browser-light.gif?v=248e5382e6cc" alt="How the browser package works, in three steps: install and initialize, pass an image or a camera frame to the engine in the page, and read the report" width="100%">
  </picture>
</p>
<!-- /qrcode-ai-readme-media:v1 -->

The picture shows the three steps of the browser package, and the add-on follows them. When the panel opens, it starts its scanner worker, which compiles the WebAssembly module carried in `scanner-worker.js`. When you scan, the panel asks Adobe Express for a PNG rendition of the page, or takes the file you chose, and hands its bytes to the worker with the chosen profile. The report comes back as JSON, and the panel shows each code with its text.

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

The picture is a recorded scan of a parcel that holds a QR code and a Code 128 barcode. The add-on reads a plain image with the same two codes in its tests, as a rendered page: the QR code gives `https://qrc-ai.com/76xMa` and the barcode gives `STOCK-4827`, in one report. The panel lists each code with its format and exact text; the full report also holds where the engine measured it.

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

The add-on uses the browser package. The Rust, Node.js, browser and Python packages hold the same engine. The Go and PHP packages hold no decoder: each one starts `qrscan` and hands you its report. Every route is listed in the [scanner repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust).

## For maintainers

The add-on follows Adobe's documentation as read on 22 December 2026:

- [Create renditions](https://developer.adobe.com/express/add-ons/docs/guides/learn/how-to/create-renditions) and the [document API](https://developer.adobe.com/express/add-ons/docs/references/addonsdk/app-document): `createRenditions` with a range, the PNG format and an intent.
- [Premium content](https://developer.adobe.com/express/add-ons/docs/guides/learn/how-to/premium-content): the preview intent and the `renditionPreview` requirement it needs.
- [SDK constants](https://developer.adobe.com/express/add-ons/docs/references/addonsdk/addonsdk-constants): `Range`, `RenditionFormat` and `RenditionIntent`.
- [Manifest](https://developer.adobe.com/express/add-ons/docs/references/manifest): manifest version 2, one panel entry point, the requirements, the sandbox and clipboard permissions.
- [Add-on context](https://developer.adobe.com/express/add-ons/docs/guides/learn/platform-concepts/context): the sandboxed frame and the subdomain the files are served from.
- [Theme and locale](https://developer.adobe.com/express/add-ons/docs/guides/learn/how-to/theme-locale): `app.ui.theme` and the `themechange` event.
- [Private link](https://developer.adobe.com/express/add-ons/docs/guides/build/distribute/private-dist), [public listing](https://developer.adobe.com/express/add-ons/docs/guides/build/distribute/public-dist), [listing guidelines](https://developer.adobe.com/express/add-ons/docs/guides/build/distribute/guidelines/general/listing) and [review process](https://developer.adobe.com/express/add-ons/docs/guides/build/distribute/review-process): the package rules and the values in [LISTING.md](LISTING.md).

The SDK is not pinned: Adobe serves it from one address for every add-on. The fake SDK in `test/express-panel.mjs` provides the parts the panel calls (`ready`, `app.ui.theme`, `app.ui.locale`, `app.on`, `app.document.createRenditions`, `app.document.getPagesMetadata` and `constants`); when the panel calls more of the SDK, add it there.

## License of the package

The add-on source uses the MIT License. The package incorporates the engine under MIT AND Apache-2.0 AND ISC. See the [license notes](LICENSE-NOTES.md), NOTICE and THIRD-PARTY.md.

Adobe and Adobe Express are either registered trademarks or trademarks of Adobe in the United States and/or other countries.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**.

<!-- qrscan-source-license:v1 -->

## Source license

Project-authored scanner code and documentation in this checkout are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute this source in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version. A pinned engine, adapter or bundle may therefore have different terms from this working source. Read its packaged license and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) before reuse. The source change does not replace an archive or publish a new version.

<!-- /qrscan-source-license:v1 -->
