<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-browser-dark.gif?v=839960ad32d4">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-browser-light.gif?v=a189da0eb57d" alt="QR Code &amp; Barcode Scanner for the browser: the JavaScript and TypeScript logos, the quick start, and a QR code and a barcode read from a camera" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner for the browser

Scan QR codes and barcodes in a web page with JavaScript or TypeScript, from an image or from the camera. The WebAssembly decoder runs in the browser: images stay on the visitor's device. It reads QR Code, Data Matrix, PDF417, EAN-13, UPC-A, Code 128 and more, and returns each code's text, format and position.

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

## Scan an image

With `<input type="file">` in the page:

```js
import { loadScanner } from '@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto';

document.querySelector('input[type=file]').addEventListener('change', async ({ target }) => {
  const scanner = await loadScanner(); // downloads the module once
  const report = scanner.scan(await target.files[0].arrayBuffer(), { budgetMs: 0 });

  for (const { symbology, content } of report.detections) {
    console.log(symbology, content.text);
  }
});
```

Choose [this sample picture of a market table](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg), and the
console shows five codes in five formats, from one scan:

```text
qr_code https://qrcode-ai.com
data_matrix CRATE-07
aztec PAID 14.50
ean13 2400612002405
code128 48120612
```

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/README.md">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-dark.jpg?v=c7f0a8f02ed0">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-light.jpg?v=49a6a7bb0f1f" alt="A market table seen from above and the five codes the scanner read in it: a QR code on a pesto tag, a Data Matrix on a basil card, an Aztec code and a Code 128 on a receipt, and an EAN-13 on a lime sticker" width="100%">
    </picture>
  </a>
</p>

It accepts PNG, JPEG, WebP and GIF files. `budgetMs: 0` removes the time limit, so a slow phone
finds the same codes as a fast computer. A scan blocks the thread it runs on, so in a real page
call it from a [module worker](#keep-the-page-responsive).

<!-- qrcode-ai-readme-actions:v2 -->

In this film the camera of a web page reads the QR codes of plants, the price of a tea, a pass and a small part, in 36 seconds: [watch it on YouTube](https://www.youtube.com/watch?v=pNo1yQArn6o), with captions in 40 languages.

[![Film: the orange eye of an owl, a camera view on the QR code of a plant label, and the words Your web page can see](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/web.jpg?v=b11c11a2ff28)](https://www.youtube.com/watch?v=pNo1yQArn6o)

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20scan%20QR%20codes%20and%20barcodes%20in%20a%20web%20page%2C%20from%20an%20uploaded%20image%20and%20from%20the%20camera%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20the%20browser%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Scan%20QR%20codes%20and%20barcodes%20in%20a%20web%20page%20with%20JavaScript%20or%20TypeScript%2C%20from%20an%20image%20or%20from%20the%20camera.%20The%20WebAssembly%20decoder%20runs%20in%20the%20browser%3A%20images%20stay%20on%20the%20visitor%27s%20device.%20It%20reads%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more%2C%20and%20returns%20each%20code%27s%20text%2C%20format%20and%20position.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fwasm.mdx%20https%3A%2F%2Fwww.npmjs.com%2Fpackage%2F%40qrcode-ai-com%2Fqrcode-barcode-scanner-wasm%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fjavascript%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fjavascript%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20scan%20QR%20codes%20and%20barcodes%20in%20a%20web%20page%2C%20from%20an%20uploaded%20image%20and%20from%20the%20camera%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20the%20browser%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Scan%20QR%20codes%20and%20barcodes%20in%20a%20web%20page%20with%20JavaScript%20or%20TypeScript%2C%20from%20an%20image%20or%20from%20the%20camera.%20The%20WebAssembly%20decoder%20runs%20in%20the%20browser%3A%20images%20stay%20on%20the%20visitor%27s%20device.%20It%20reads%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more%2C%20and%20returns%20each%20code%27s%20text%2C%20format%20and%20position.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fwasm.mdx%20https%3A%2F%2Fwww.npmjs.com%2Fpackage%2F%40qrcode-ai-com%2Fqrcode-barcode-scanner-wasm%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fjavascript%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fjavascript%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20scan%20QR%20codes%20and%20barcodes%20in%20a%20web%20page%2C%20from%20an%20uploaded%20image%20and%20from%20the%20camera%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20the%20browser%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Scan%20QR%20codes%20and%20barcodes%20in%20a%20web%20page%20with%20JavaScript%20or%20TypeScript%2C%20from%20an%20image%20or%20from%20the%20camera.%20The%20WebAssembly%20decoder%20runs%20in%20the%20browser%3A%20images%20stay%20on%20the%20visitor%27s%20device.%20It%20reads%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more%2C%20and%20returns%20each%20code%27s%20text%2C%20format%20and%20position.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fwasm.mdx%20https%3A%2F%2Fwww.npmjs.com%2Fpackage%2F%40qrcode-ai-com%2Fqrcode-barcode-scanner-wasm%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fjavascript%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fjavascript%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20scan%20QR%20codes%20and%20barcodes%20in%20a%20web%20page%2C%20from%20an%20uploaded%20image%20and%20from%20the%20camera%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20the%20browser%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Scan%20QR%20codes%20and%20barcodes%20in%20a%20web%20page%20with%20JavaScript%20or%20TypeScript%2C%20from%20an%20image%20or%20from%20the%20camera.%20The%20WebAssembly%20decoder%20runs%20in%20the%20browser%3A%20images%20stay%20on%20the%20visitor%27s%20device.%20It%20reads%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more%2C%20and%20returns%20each%20code%27s%20text%2C%20format%20and%20position.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fwasm.mdx%20https%3A%2F%2Fwww.npmjs.com%2Fpackage%2F%40qrcode-ai-com%2Fqrcode-barcode-scanner-wasm%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fjavascript%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fjavascript%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I scan QR codes and barcodes in a web page, from an uploaded image and from the camera? This is about QR Code & Barcode Scanner for the browser, open source and published by QR Code AI. Provided README context (verify against the sources): Scan QR codes and barcodes in a web page with JavaScript or TypeScript, from an image or from the camera. The WebAssembly decoder runs in the browser: images stay on the visitor's device. It reads QR Code, Data Matrix, PDF417, EAN-13, UPC-A, Code 128 and more, and returns each code's text, format and position. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/api/wasm.mdx https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/sdk/javascript https://qrcode-ai.com/en-US/barcode-scanner/sdk/javascript https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Use it from a CDN, without a build step

This is a whole page. Save it as `index.html`, serve the folder with any web server, for example
`npx serve` or `python3 -m http.server`, and choose an image:

```html
<input type="file" id="image" accept="image/png,image/jpeg,image/webp,image/gif">
<pre id="codes"></pre>

<script type="module">
  const image = document.querySelector('#image');
  const codes = document.querySelector('#codes');

  image.addEventListener('change', async () => {
    const [file] = image.files;
    if (!file) return;
    codes.textContent = 'Reading the image';
    try {
      const { loadScanner } = await import('https://cdn.jsdelivr.net/npm/@qrcode-ai-com/qrcode-barcode-scanner-wasm@0.16.0/auto.js');
      const scanner = await loadScanner(); // downloads the module once
      const report = scanner.scan(await file.arrayBuffer(), { budgetMs: 0 });
      codes.textContent = report.detections
        .map(({ symbology, content }) => `${symbology} ${content.text}`)
        .join('\n') || 'No code found';
    } catch (error) {
      codes.textContent = error.message; // not an image, or the scanner did not load
    }
  });
</script>
```

The same module is on [UNPKG](https://unpkg.com/@qrcode-ai-com/qrcode-barcode-scanner-wasm@0.16.0/auto.js)
and on [esm.sh](https://esm.sh/@qrcode-ai-com/qrcode-barcode-scanner-wasm@0.16.0/auto). Keep
the full version in the address: without it, a CDN can answer with the script of one release and
the `.wasm` file of another, which may not load together. Keep `type="module"` too: the package
holds ES modules only, so a classic `<script src="…">` tag stops with a syntax error.

## When the picture holds no code

<p align="center">
  <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/objects/coffee-without-code.jpg?v=3f8d2d4cf293" alt="A flat white and a croissant on a sunny cafe table, with no code in the picture" width="440">
</p>

This picture has nothing to read. `scan` throws no error: `detections` is empty, and `isFinal` says
whether the search was finished.

```js
import { loadScanner, isFinal } from '@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto';

function message(report) {
  if (report.detections.length > 0) return report.detections[0].content.text;
  if (!isFinal(report)) return 'The time limit stopped the search. Try budgetMs: 0.';
  return 'No code in this picture.';
}
```

If you can see a code in the picture, the guide shows
[why a QR code or a barcode does not scan](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/fix-a-code/code-not-scanning),
cause by cause.

## Scan with the camera

```js
import { loadScanner } from '@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto';
import { createCameraScanner } from '@qrcode-ai-com/qrcode-barcode-scanner-wasm/camera';

const scanner = await loadScanner();
const camera = createCameraScanner({
  video: document.querySelector('video'),
  scanFrame: (rgba, width, height) => scanner.scan_frame(rgba, width, height),
  onResult: (report) => showCodes(report.detections),
  onError: (error) => showMessage(error.code), // 'permission_denied', 'device_not_found'...
});

startButton.addEventListener('click', () => camera.start());
stopButton.addEventListener('click', () => camera.stop());
```

`showCodes` and `showMessage` are your own functions. Browsers open the camera on HTTPS pages and on
`localhost` only, after the visitor agrees. The controller picks the rear camera when there is one,
scans one frame at a time and releases the camera when the page is hidden.

Three more parts are in the package when you need them:

| Import | What it adds |
|---|---|
| `/camera` | `createDetectionTracker` follows each printed code from frame to frame, and `createRetailWindow` groups GS1 codes into one message per product. |
| `/camera-overlay` | `createCameraOverlay` outlines each code over the video, lets the visitor pick one and shows its exact text, with Copy and Open buttons. |
| `/destination` | Reports where a scanned link leads, only when your code asks. It never says that a link is safe. |

The [browser guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/docs/api/wasm.mdx#camera-capture-and-visual-selection) explains
each option, with labels, colors, keyboard use and server setup. An Aztec code is read only when it
covers the center of the frame, so ask people to center it.

## Keep the page responsive

Run the scanner in a module worker, with the same import:

```js
// scan.worker.js
import { loadScanner } from '@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto';

self.onmessage = async ({ data }) => {
  try {
    const scanner = await loadScanner(); // loads once, then returns the same scanner
    self.postMessage({ report: scanner.scan(data) });
  } catch (error) {
    self.postMessage({ error: error.message }); // not an image, or the scanner did not load
  }
};
```

```js
// page.js
const worker = new Worker(new URL('./scan.worker.js', import.meta.url), { type: 'module' });
worker.onmessage = ({ data }) => (data.error ? showMessage(data.error) : showCodes(data.report.detections));
input.onchange = async () => worker.postMessage(await input.files[0].arrayBuffer());
```

A bundler that builds `new Worker(new URL(…))` as a worker, as Vite does, emits the `.wasm` file by
itself. With Vite 7 or older, also keep the package out of pre-bundling, or its development server
stops with `binary_invalid`:

```js
// vite.config.js
export default {
  optimizeDeps: { exclude: ['@qrcode-ai-com/qrcode-barcode-scanner-wasm'] },
};
```

## Scan options

```js
import { loadScanner, isFinal } from '@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto';

const scanner = await loadScanner();
const report = scanner.scan(bytes, {
  formats: ['qr_code', 'ean13'], // look for these formats only
  budgetMs: 1500, // stop after this time
});

if (!isFinal(report)) {
  // the time ran out: a code can be missing
}

// raw pixels: an ImageData, or any { data, width, height }
const live = scanner.scanFrame(context.getImageData(0, 0, canvas.width, canvas.height));
```

| Option | What it sets |
|---|---|
| `profile` | `'full'`, `'fast'` or `'frame'`. Left out, `scan` uses `full` and `scanFrame` uses `frame`. |
| `formats` | The formats to look for, by the names a report uses. `scanner.capabilities().symbologies` lists them. |
| `budgetMs` | The time limit in milliseconds. `0` removes it. |
| `retryBudgetMs` | The time limit of one second scan, which runs only when the first one was cut. |
| `maxDimension`, `maxPixels` | The largest image accepted. |
| `retail` | `'mode1'`, `'mode2'` or `'mode3'` groups GS1 codes by product number, the way a checkout scanner sends them. |
| `scoreSkipAxes`, `scoreSkipChecks`, `scorePreset` | Which QR quality tests run. |
| `alphaBackground`, `alphaPalette` | The background placed under transparent images. |

A misspelled option throws a `TypeError` that lists the accepted names. A value outside its range
throws an error with the code `QRS-006`.

## Handle a load failure

`loadScanner()` rejects with a `ScannerInitError`. Its `code` says what failed and `retryable` says
whether a second try can help:

```js
retryButton.addEventListener('click', async () => {
  try {
    start(await loadScanner());
  } catch (error) {
    retryButton.hidden = !error.retryable;
    showMessage(`The scanner did not load (${error.code}).`);
  }
});
```

If your site sends a Content Security Policy, `script-src` needs `'wasm-unsafe-eval'` and
`connect-src` needs the origin that serves the `.wasm` file. The
[loader reference](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/docs/api/wasm.mdx#automatic-initialization) lists every error
code and the WebAssembly features the module uses. It does not use SIMD.

## Try the examples of the package

```sh
python3 -m http.server 8000 --bind 127.0.0.1 --directory node_modules/@qrcode-ai-com/qrcode-barcode-scanner-wasm
```

Open `http://127.0.0.1:8000/examples/headless.html` to scan an image, or
`http://127.0.0.1:8000/examples/camera.html` to scan with the camera and see the overlay. A page
opened from a `file://` address cannot start a module worker. The
[examples guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/crates/qrcode-ai-scanner-wasm/examples/README.md) explains the
worker's messages, a strict Content Security Policy and server rendering. There is also a
[live demo](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/).

## What it returns

One entry of `detections`, from the market picture and shortened:

```json
{
  "symbology": "ean13",
  "content": { "text": "2400612002405", "raw": "MjQwMDYxMjAwMjQwNQ==" },
  "payload": { "kind": "gs1", "gtin": "02400612002405" },
  "occurrences": [
    { "geometry": { "kind": "segment", "points": [{ "x": 326.5, "y": 221.5 }, { "x": 571, "y": 221.5 }] } }
  ]
}
```

`content.text` is what the code says, `content.raw` its exact bytes in base64, and `geometry` the place
where the engine measured it, in pixels of the picture. `payload` holds the parsed content: the product
number here, or the fields of a Wi-Fi code, a contact or a link.

| Field | Meaning |
|---|---|
| `detections` | One entry for each distinct content. Two printed copies are one entry with two `occurrences`. |
| `score` | How well a QR code will scan, from 0 to 100. `null` means it was not measured, never zero. |
| `hints` | What would make the QR code easier to scan. |
| `trace.budget_exhausted` | `true` when the time limit stopped the search before its end. |

The [report format](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/spec/01-report.md) describes every field, and TypeScript types
are included. The score is a software measurement for QR codes; it does not replace a hardware
barcode verifier.

## What it reads

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-dark.gif?v=5ff78a54fe52">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-light.gif?v=e1461b6e7066" alt="The code families the engine reads: QR codes, matrix and stacked codes such as Data Matrix, retail barcodes such as EAN-13, and other linear barcodes such as Code 128" width="100%">
    </picture>
  </a>
</p>

| Family | Formats |
|---|---|
| QR | QR Code, Micro QR, rectangular Micro QR (rMQR) |
| Matrix and stacked | Data Matrix, Aztec, PDF417, MaxiCode |
| Retail | EAN-13, EAN-8, UPC-A, UPC-E |
| Other linear | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

Codes of different formats in one image come back in one report. The
[supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats) section of the repository states the known limits.

## Entry points

| Import | Use |
|---|---|
| `/auto` | `loadScanner()`: checks the browser, loads the module once and gives named options. Start here. |
| `/node` | The same scanner in Node.js 18 or later, reading the `.wasm` file from disk. |
| `/scan` | `bindScanner(module)`: named options for a module you initialized yourself. |
| The package root | The WebAssembly functions as they are: `init`, `scan_image`, `scan_frame`, `capabilities`. |
| `/destination-node` | The server side of the link check, for Node.js only. |

Importing any of them during server rendering loads nothing and touches no browser API. For a
server that scans many images, the native
[Node.js package](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) is the better
choice.

## Common errors

| What you see | Why | What to do |
|---|---|---|
| `TypeError: scan(bytes): the bytes must be a Uint8Array or an ArrayBuffer, not File` | `scan` received the file itself | Pass its content: `scanner.scan(await file.arrayBuffer())` |
| `unsupported or corrupt image … [QRS-001]` | The file is a PDF, a HEIC photo or an SVG | [Draw it on a canvas](#questions) and use `scanFrame` |
| `TypeError: … unknown option "budget_ms" (did you mean budgetMs?)` | An option is misspelled | Use the names of the [options table](#scan-options) |
| ``unknown symbology `qrcode` … [QRS-006]`` | `formats` takes the names a report uses | Write `qr_code`. The message lists every name |
| `image … exceeds limit … [QRS-002]` | A side is longer than 10,000 pixels | Make the image smaller, or raise `maxDimension` |
| `RuntimeError: unreachable` during a scan | A reader failed on this image, and WebAssembly ends the call there | Go on with the next image and the same `scanner`: it starts afresh, without a reload |
| `ScannerInitError`, code `binary_invalid`, on the development server of Vite 7 or older | Vite moved the script away from its `.wasm` file and answers an HTML page in its place | Add the package to [`optimizeDeps.exclude`](#keep-the-page-responsive) |
| `LinkError` after an import from a CDN | The address has no version, so two releases were mixed | Write `@0.16.0` in the address |
| The camera does not open on a phone | The page is on `http://` with an IP address | Serve it on HTTPS: browsers give the camera to HTTPS and `localhost` only |

## Questions

**How do I scan a QR code in React?** Load the scanner in the event handler. The import is safe
during server rendering, so the same component works in Next.js, with `'use client'` on its first line:

```jsx
import { useState } from 'react';
import { loadScanner } from '@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto';

export function CodeReader() {
  const [codes, setCodes] = useState([]);
  const [message, setMessage] = useState('');

  async function read(event) {
    const [file] = event.target.files;
    if (!file) return;
    try {
      const scanner = await loadScanner(); // downloads the module once
      const { detections } = scanner.scan(await file.arrayBuffer(), { budgetMs: 0 });
      setCodes(detections);
      setMessage(detections.length > 0 ? '' : 'No code in this image');
    } catch (error) {
      setCodes([]);
      setMessage(error.message); // not an image, or the scanner did not load
    }
  }

  return (
    <>
      <input type="file" accept="image/png,image/jpeg,image/webp,image/gif" onChange={read} />
      <p role="status">{message}</p>
      <ul>
        {codes.map(({ symbology, content }) => (
          <li key={symbology + content.raw}>{symbology}: {content.text}</li>
        ))}
      </ul>
    </>
  );
}
```

In Vue or Svelte, do the same: call `loadScanner()` in the handler, not at the top of the component.

**How do I read a HEIC photo, an AVIF file or an SVG?** Let the browser decode it, then pass the
pixels. Write `accept="image/*"` in the page, so that the visitor can choose such a file. This works for every format that the browser itself can show; HEIC is one of them in Safari:

```js
async function scanWithCanvas(scanner, file) {
  const url = URL.createObjectURL(file);
  const picture = new Image();
  picture.src = url;
  await picture.decode();
  const canvas = document.createElement('canvas');
  canvas.width = picture.naturalWidth;
  canvas.height = picture.naturalHeight;
  const context = canvas.getContext('2d');
  context.drawImage(picture, 0, 0);
  URL.revokeObjectURL(url);
  const pixels = context.getImageData(0, 0, canvas.width, canvas.height);
  return scanner.scanFrame(pixels, { profile: 'full', budgetMs: 0 });
}
```

**And a PDF?** [pdf.js](https://www.npmjs.com/package/pdfjs-dist) draws a page on a canvas. Pass the
pixels of that canvas to `scanFrame` in the same way.

**How big is the download?** About 1 MB, compressed by the CDN or by your server: the `.wasm` file
holds the whole decoder, 2.7 MB once unpacked. `loadScanner()` fetches it once. After that, a scan
makes no request and works without a connection.

**Browsers have a `BarcodeDetector`. Why a package?** Firefox does not have it, Safari keeps it
behind a setting, and Chrome offers it on Android, macOS and ChromeOS only
([browser support](https://developer.mozilla.org/en-US/docs/Web/API/BarcodeDetector)). This package runs the
same decoder everywhere, and adds a score for QR codes and the fields of GS1 codes.

**When is another package a better choice?** [`html5-qrcode`](https://www.npmjs.com/package/html5-qrcode)
draws a ready-made scanner in the page, with its buttons. [`zxing-wasm`](https://www.npmjs.com/package/zxing-wasm)
also writes barcodes. This package gives you the results and the camera logic, and leaves the look
of the page to you.

**Can it create a QR code?** No, it only reads. Create one with the
[QR code generator](https://qrcode-ai.com/en-US/qr-code-generator), then check the picture with `scanner.scan`.

## See it work, then make codes for your page

QR Code AI runs a [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and a [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner)
as web pages, with camera and image import, a good reference for the interface you are building.
The [QR code guide for JavaScript](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/javascript) and the
[barcode guide for JavaScript](https://qrcode-ai.com/en-US/barcode-scanner/sdk/javascript) compare this package with other
browser scanners.

While you develop, keep a few codes on a second screen for the camera: a link made with the
[link QR code generator](https://qrcode-ai.com/en-US/qr-code-generator/link), a stock label from the
[Code 128 generator](https://qrcode-ai.com/en-US/barcode-generator/code-128), or any other type from the
[QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator).

If your visitors scan every day, a phone app may serve them better than a page. The
[QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) and the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app)
are free on iPhone and Android and work offline.

## The same engine in other languages

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#get-started">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/runtimes-dark.png?v=57c63428574b">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/runtimes-light.png?v=6dbd5a8cf5ba" alt="One engine in the language you write: Rust on crates.io, Node.js and the browser on npm, Python on PyPI, Go, PHP, and the qrscan command line" width="100%">
    </picture>
  </a>
</p>

| Runtime | Package | How it scans |
|---|---|---|
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-rust-dark.png?v=31b5deebc32e"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-rust-light.png?v=c5207721973f" alt="" width="24" height="24" align="absmiddle"></picture> Rust | [`qrcode-barcode-scanner`](https://crates.io/crates/qrcode-barcode-scanner) on crates.io | In process |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-nodejs-dark.png?v=cf2159524fc6"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-nodejs-light.png?v=6dd098480218" alt="" width="24" height="24" align="absmiddle"></picture> Node.js | [`@qrcode-ai-com/qrcode-barcode-scanner`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) on npm | In process, native |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-browser-dark.png?v=bbe2f3560a6d"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-browser-light.png?v=591e304cf9e9" alt="" width="24" height="24" align="absmiddle"></picture> Browser | [`@qrcode-ai-com/qrcode-barcode-scanner-wasm`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm) on npm | In the page, WebAssembly |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-python-dark.png?v=7469c3e0b4fb"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-python-light.png?v=308121255ab7" alt="" width="24" height="24" align="absmiddle"></picture> Python | [`qrcode-barcode-scanner`](https://pypi.org/project/qrcode-barcode-scanner/) on PyPI | In process |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-go-dark.png?v=b6dbac901176"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-go-light.png?v=1983a9eb7344" alt="" width="24" height="24" align="absmiddle"></picture> Go | [`qrcode-barcode-scanner-go`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | Through the installed `qrscan` |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-php-dark.png?v=3800932934c8"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-php-light.png?v=7bdd6884b3a4" alt="" width="24" height="24" align="absmiddle"></picture> PHP | [`qrcode-barcode-scanner-php`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-php) | Through the installed `qrscan` |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-terminal-dark.png?v=1e987f0ab278"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-terminal-light.png?v=2262d66bee6b" alt="" width="24" height="24" align="absmiddle"></picture> Command line | [`qrscan`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#command-line) | One command, one JSON report |

The Rust, Node.js, browser and Python packages hold the engine. The Go and PHP packages start the
installed `qrscan` command and hand you its report. Packages also exist for
[.NET](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner),
[Ruby](https://rubygems.org/gems/qrcode-barcode-scanner),
[Flutter](https://pub.dev/packages/qr_barcode_scanner),
[Swift](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift),
[Android](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) and
[Deno](https://jsr.io/@qrcode-ai-com/qrcode-barcode-scanner).

<sub>Language and platform names and logos belong to their owners. They identify a runtime or a destination and imply no endorsement.</sub>

## License

Releases up to 0.10.1 were published as `@supernovae-st/qrcode-ai-scanner-wasm`.

The package is `MIT AND Apache-2.0 AND ISC`. Our source is under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE);
the reader code derived from rxing and the GS1 Barcode Syntax Dictionary are under Apache-2.0, and
the QR code search derived from quirc is under ISC. The package carries the three texts and the GS1
notice, and the
[licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) lists each part. Report a problem in the
[issue tracker](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues); read what changed in the [changelog](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/CHANGELOG.md).

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**. The license of each component is stated in its own license files.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
