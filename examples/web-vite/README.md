<p align="center">
  <a href="https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-browser-dark.gif?v=839960ad32d4">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-browser-light.gif?v=a189da0eb57d" alt="QR Code &amp; Barcode Scanner for the browser: the JavaScript and TypeScript logo, the quick start in the page, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# Scan QR codes and barcodes in the browser with Vite

A small web page that reads the QR codes and barcodes in an image, in the browser. The image stays on the device. Copy this folder to start your own scanner page: it runs the published npm package [`@qrcode-ai-com/qrcode-barcode-scanner-wasm`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm/v/0.16.0) 0.16.0 in a worker.

**[Open the page](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/)**: it scans its first picture at once. Press another picture, choose your own, paste one or drop it on the page. It is also in 38 other languages, each at [its own address](#the-languages) and in its own words.

To see the code and the page side by side:

[![Open in StackBlitz](https://developer.stackblitz.com/img/open_in_stackblitz.svg)](https://stackblitz.com/fork/github/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/demos-v0.16.0/examples/web-vite?file=src/main.js&view=preview&title=QR%20code%20and%20barcode%20scanner)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="preview-dark.png">
  <img src="public/preview.png" alt="The page after a scan: a yellow parcel whose QR code and Code 128 barcode are outlined, a card for each value read, https://qrc-ai.com/76xMa and STOCK-4827, and a row of other pictures to scan" width="960">
</picture>

StackBlitz needs no account. The same page also runs as a [Hugging Face Space](https://huggingface.co/spaces/qrcode-ai-com/qrcode-barcode-scanner).

## Run it on your machine

You need Node.js 20.19 or later, or 22.12 or later.

```sh
git clone --depth 1 https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust.git
cd qrcode-barcode-scanner-rust/examples/web-vite
npm ci
npm run dev
```

Open the address Vite prints. `npm run build` writes the static page to `dist/`, and `npm run preview` serves that folder.

<!-- qrcode-ai-readme-actions:v2 -->

In this film the camera of a web page reads the QR codes of plants, the price of a tea, a pass and a small part, in 36 seconds: [watch it on YouTube](https://www.youtube.com/watch?v=pNo1yQArn6o), with captions in 40 languages.

[![Film: the orange eye of an owl, a camera view on the QR code of a plant label, and the words Your web page can see](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/web.jpg?v=b11c11a2ff28)](https://www.youtube.com/watch?v=pNo1yQArn6o)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20add%20an%20image%20scanner%20to%20a%20Vite%20project%20and%20keep%20the%20page%20responsive%3F%20This%20is%20about%20Scan%20QR%20codes%20and%20barcodes%20in%20the%20browser%20with%20Vite%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20A%20small%20web%20page%20that%20reads%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%2C%20in%20the%20browser.%20The%20image%20stays%20on%20the%20device.%20Copy%20this%20folder%20to%20start%20your%20own%20scanner%20page%3A%20it%20runs%20the%20published%20npm%20package%20%40qrcode-ai-com%2Fqrcode-barcode-scanner-wasm%200.16.0%20in%20a%20worker.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fexamples%2Fweb-vite%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fjavascript%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fjavascript%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20add%20an%20image%20scanner%20to%20a%20Vite%20project%20and%20keep%20the%20page%20responsive%3F%20This%20is%20about%20Scan%20QR%20codes%20and%20barcodes%20in%20the%20browser%20with%20Vite%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20A%20small%20web%20page%20that%20reads%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%2C%20in%20the%20browser.%20The%20image%20stays%20on%20the%20device.%20Copy%20this%20folder%20to%20start%20your%20own%20scanner%20page%3A%20it%20runs%20the%20published%20npm%20package%20%40qrcode-ai-com%2Fqrcode-barcode-scanner-wasm%200.16.0%20in%20a%20worker.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fexamples%2Fweb-vite%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fjavascript%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fjavascript%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20add%20an%20image%20scanner%20to%20a%20Vite%20project%20and%20keep%20the%20page%20responsive%3F%20This%20is%20about%20Scan%20QR%20codes%20and%20barcodes%20in%20the%20browser%20with%20Vite%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20A%20small%20web%20page%20that%20reads%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%2C%20in%20the%20browser.%20The%20image%20stays%20on%20the%20device.%20Copy%20this%20folder%20to%20start%20your%20own%20scanner%20page%3A%20it%20runs%20the%20published%20npm%20package%20%40qrcode-ai-com%2Fqrcode-barcode-scanner-wasm%200.16.0%20in%20a%20worker.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fexamples%2Fweb-vite%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fjavascript%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fjavascript%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20add%20an%20image%20scanner%20to%20a%20Vite%20project%20and%20keep%20the%20page%20responsive%3F%20This%20is%20about%20Scan%20QR%20codes%20and%20barcodes%20in%20the%20browser%20with%20Vite%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20A%20small%20web%20page%20that%20reads%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%2C%20in%20the%20browser.%20The%20image%20stays%20on%20the%20device.%20Copy%20this%20folder%20to%20start%20your%20own%20scanner%20page%3A%20it%20runs%20the%20published%20npm%20package%20%40qrcode-ai-com%2Fqrcode-barcode-scanner-wasm%200.16.0%20in%20a%20worker.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fexamples%2Fweb-vite%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fjavascript%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fjavascript%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I add an image scanner to a Vite project and keep the page responsive? This is about Scan QR codes and barcodes in the browser with Vite, part of the open-source QR Code & Barcode Scanner by QR Code AI. Provided README context (verify against the sources): A small web page that reads the QR codes and barcodes in an image, in the browser. The image stays on the device. Copy this folder to start your own scanner page: it runs the published npm package @qrcode-ai-com/qrcode-barcode-scanner-wasm 0.16.0 in a worker. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/examples/web-vite/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/sdk/javascript https://qrcode-ai.com/en-US/barcode-scanner/sdk/javascript https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## What you see

| Input | Outcome |
| --- | --- |
| The parcel picture | Two codes: the QR code `https://qrc-ai.com/76xMa` and the Code 128 barcode `STOCK-4827`, each outlined on the image. |
| An image without a code | "No code found", with what to try next. This is a valid result, not an error. |
| A file that is not an image | An input error, `QRS-001`. |

Each code gets a card with its format, its exact text and **Copy**. The card says what the text is when that is certain, such as a web address or a Wi-Fi network. A web address opens only when you press its button, which names the site. The QR Code AI logo stands beside the button when the address is a page of `https://qrcode-ai.com`. **Search** scans the image again with less or more effort: Quick, Normal and Thorough are the `frame`, `fast` and `full` profiles of the package. **Full report (JSON)** shows everything the scanner returned; the [report reference](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/docs/api/report.mdx) explains each field, and the [error codes](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/docs/api/errors.mdx) explain each `QRS-` number.

The page asks nothing of another site while you scan. Its film is a picture until you press it: YouTube's player loads then, in the language of the page.

## Scan without code, or make a code to test

No code to write? Open your image in the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner), or scan by hand with the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app).

To test the page with a value you know, make a [QR code for a link](https://qrcode-ai.com/en-US/qr-code-generator/link) or a [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128), and compare the result with the value you encoded. The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) also makes codes for Wi-Fi, contacts and files, and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) makes EAN and UPC.

## How it works

| File | Role |
| --- | --- |
| `src/scanner.worker.js` | A module worker. It loads the scanner once with `createScannerLoader()` and calls `scan_image`, so the page stays responsive during a scan. |
| `src/main.js` | Starts the worker, sends it the bytes of an image and starts the page. It also loads the player of the film, after a press. |
| `src/page.js` | The page: the pictures, the cards, Copy, paste and drop. Every decoded text is written as text, never as HTML. |
| `src/outlines.js` | Draws where each code was measured. For a barcode the report gives the line it was read along, and this file measures the height of the bars around it. |
| `src/colour.js` | Takes the colour of the page from the picture. |
| `index.html` | The page without its words: each `{{name}}` is a text, an address or a picture of the language being built. |
| `texts/` | One file per language: its words, and the pages of QR Code AI it opens. |
| `addresses.json` | The other links, the same in every language. |
| `front-pages.json` | The front page of the repository in each language, its list of formats, its questions and its guide. `build-demos.py` writes it. |
| `pictures.json` | The pictures of each language and the codes they hold. `build-demos.py` writes it. |
| `pages.js` | Writes one page per language when the site is built, so that each one arrives whole. A text that is missing or not used stops the build. |
| `vite.config.js` | Two settings the package needs, below. |

The two Vite settings:

- `optimizeDeps.exclude` names the package. Its modules find the `.wasm` file next to themselves, and the dev server would otherwise move them away from it.
- `worker.format: 'es'` builds the worker as a module, which the loader needs.

Every scan runs to its end (`budget_ms` 0), so a slow phone takes longer but misses nothing. The [QR code scanner JavaScript guide](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/javascript) and the [barcode scanner JavaScript guide](https://qrcode-ai.com/en-US/barcode-scanner/sdk/javascript) cover the camera, other bundlers and Node.js.

## The languages

[English](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/) · [Français](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/fr/) · [Deutsch](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/de/) · [Español](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/es/) · [Português (Brasil)](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/pt-br/) · [Italiano](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/it/) · [Bahasa Indonesia](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/id/) · [日本語](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/ja/) · [한국어](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/ko/) · [简体中文](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/zh-cn/) · [Русский](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/ru/) · [العربية](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/ar/) · [Afrikaans](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/af/) · [Bahasa Melayu](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/ms/) · [Català](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/ca/) · [Čeština](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/cs/) · [Dansk](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/da/) · [Íslenska](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/is/) · [Lietuvių](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/lt/) · [Magyar](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/hu/) · [Nederlands](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/nl/) · [Norsk bokmål](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/nb/) · [Polski](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/pl/) · [Română](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/ro/) · [Slovenčina](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/sk/) · [Slovenščina](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/sl/) · [Srpski](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/sr/) · [Suomi](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/fi/) · [Svenska](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/sv/) · [Tiếng Việt](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/vi/) · [Türkçe](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/tr/) · [Ελληνικά](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/el/) · [Български](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/bg/) · [Українська](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/uk/) · [עברית](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/he/) · [हिन्दी](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/hi/) · [தமிழ்](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/ta/) · [ไทย](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/th/) · [繁體中文](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/zh-tw/)

English keeps the address of the site. Each other language has a folder with its tag in small letters, such as `fr/` or `pt-br/`. The pages name one another in `hreflang`, the button at the top opens the others, and nobody is sent to another language without asking. The menu shows twelve languages, the first ones of the repository's README, and folds the others. A page opens one set of pictures: its own, or the English one. Arabic and Hebrew are read from right to left, and their pages are mirrored.

To keep fewer languages in your copy, delete their files in `texts/` and take their tags out of `SHOWN` and `FOLDED` in `pages.js`. English stays: it holds the list of texts that the others must have.

To add a language:

1. Copy `texts/en.json` under the tag of the language, such as `cs.json`. Write its name and its folder under `language`, the pages it opens under `links`, and every text. A number takes one text for each plural form of the language: the build names the forms it expects.
2. Add its tag to `FOLDED` in `pages.js`, in the order of the names in the repository's README.
3. Build the site, then make its sharing picture: `node test/languages.mjs ADDRESS OUT_DIR --social` writes one for each language.

A language without pictures of its own shows the English ones. The day `docs/assets/scenes/` holds a folder with its name, `python3 examples/build-demos.py` gives these pictures to its page, and its texts then describe them.

## What it reads

| Family | Formats |
|---|---|
| QR | QR Code, Micro QR, rectangular Micro QR (rMQR) |
| Matrix and stacked | Data Matrix, Aztec, PDF417, MaxiCode |
| Retail | EAN-13, EAN-8, UPC-A, UPC-E |
| Other linear | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

It takes PNG, JPEG, WebP and GIF images. The [supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats) section states the known limits.

## The same engine in other runtimes

| Runtime | Package | How it scans |
|---|---|---|
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-rust-dark.png?v=31b5deebc32e"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-rust-light.png?v=c5207721973f" alt="" width="24" height="24" align="absmiddle"></picture> Rust | [`qrcode-barcode-scanner`](https://crates.io/crates/qrcode-barcode-scanner) on crates.io | In process |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-nodejs-dark.png?v=cf2159524fc6"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-nodejs-light.png?v=6dd098480218" alt="" width="24" height="24" align="absmiddle"></picture> Node.js | [`@qrcode-ai-com/qrcode-barcode-scanner`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) on npm | In process, native |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-browser-dark.png?v=bbe2f3560a6d"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-browser-light.png?v=591e304cf9e9" alt="" width="24" height="24" align="absmiddle"></picture> Browser | [`@qrcode-ai-com/qrcode-barcode-scanner-wasm`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm) on npm | In the page, WebAssembly |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-python-dark.png?v=7469c3e0b4fb"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-python-light.png?v=308121255ab7" alt="" width="24" height="24" align="absmiddle"></picture> Python | [`qrcode-barcode-scanner`](https://pypi.org/project/qrcode-barcode-scanner/) on PyPI | In process |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-go-dark.png?v=b6dbac901176"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-go-light.png?v=1983a9eb7344" alt="" width="24" height="24" align="absmiddle"></picture> Go | [`qrcode-barcode-scanner-go`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | Through the installed `qrscan` |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-php-dark.png?v=3800932934c8"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-php-light.png?v=7bdd6884b3a4" alt="" width="24" height="24" align="absmiddle"></picture> PHP | [`qrcode-barcode-scanner-php`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-php) | Through the installed `qrscan` |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-terminal-dark.png?v=1e987f0ab278"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-terminal-light.png?v=2262d66bee6b" alt="" width="24" height="24" align="absmiddle"></picture> Command line | [`qrscan`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#command-line) | One command, one JSON report |

The Rust, Node.js, browser and Python packages hold the engine. The Go and PHP packages hold no decoder:
each one starts `qrscan` and hands you its report.

<sub>Language and platform names and logos belong to their owners. They identify a runtime or a destination and imply no endorsement.</sub>

## Tests

[`demos.yml`](../../.github/workflows/demos.yml) installs this folder from its lockfile, builds it and scans an image through the page with the `fast`, `frame` and `full` profiles. [`test/page.mjs`](test/page.mjs) then uses the page as a visitor does and reads it as a search engine does. [`test/languages.mjs`](test/languages.mjs) opens each language, scans its nine pictures there and writes down what the page says, names and loads; [`check-demo-page.py --languages`](../../scripts/check-demo-page.py) refuses a page whose words, links or codes are not those of its language. [`pages.yml`](../../.github/workflows/pages.yml) publishes the page from `main`, repeats the three scans at its public address and reads there each picture that the CodePen demo takes from it. [LISTING.md](LISTING.md) has the steps for each public copy.

The page shares its script, its styles and its pictures with the [CodePen demo](../codepen/README.md). After a change here, run `python3 examples/build-demos.py` from the repository root: it copies the pictures of `docs/assets/scenes/` and writes the shared parts of both pages. The public Pen loads its pictures from this site, in `public/scenes/` under the date they were published. A folder stays there and its files never change; [new pictures](../codepen/LISTING.md#change-the-pictures) go in a new one.

## Licence

The files of this example are MIT. The engine they install, version 0.16.0, is licensed MIT AND Apache-2.0 AND ISC and carries a GS1 notice. The built page contains the engine, so `vite.config.js` puts the three licence files next to it and the page links them. Keep them when you publish your own copy. See [Licensing](../../LICENSING.md).

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**.

<!-- qrscan-source-license:v1 -->

## Source license

Project-authored scanner code and documentation in this checkout are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute this source in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version. A pinned engine, adapter or bundle may therefore have different terms from this working source. Read its packaged license and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) before reuse. The source change does not replace an archive or publish a new version.

<!-- /qrscan-source-license:v1 -->
