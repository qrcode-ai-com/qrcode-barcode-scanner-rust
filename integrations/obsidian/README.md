<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-obsidian-dark.gif?v=a7e802bc9629">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-obsidian-light.gif?v=3df012aa5d89" alt="QR Code &amp; Barcode Scanner for Obsidian: the Obsidian logo, the commands that scan an image of a note, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code and Barcode Scanner for Obsidian

Scan the QR codes and barcodes in an image of your vault, then insert their exact text into the note. The scan runs on your device and works offline: no account, no upload, and a decoded link is never opened.

<!-- qrcode-ai-readme-media:v1 -->
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/integrations/obsidian/media/scan-in-a-note-light.gif?v=334f61aa3028">
    <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/integrations/obsidian/media/scan-in-a-note.gif?v=7ee5955ba04d" alt="A QR code scanner in Obsidian, in four steps: a note about a concert with the picture of its poster, the command Scan an image in this note, the window that shows the text of the poster's QR code, https://qrcode-ai.com/qr-code-scanner, and the same text inserted into the note under From the poster" width="100%">
  </picture>
</p>
<!-- /qrcode-ai-readme-media:v1 -->

## Install

1. In Obsidian, open **Settings → Community plugins** and choose **Browse**.
2. Search for **QR Code and Barcode Scanner**, then choose **Install** and **Enable**.

You can also start from its [page in the Obsidian directory](https://community.obsidian.md/plugins/qrcode-barcode-scanner).

## Scan your first image

1. Save [this sample picture of a parcel](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg) in your vault and embed it in a note. Its label holds one QR code and one Code 128 barcode.
2. Open the command palette and run **Scan an image in this note**.
3. Read the codes in the window that opens, then choose **Insert into** the note, or **Copy**. Nothing is written before you choose.

The note then holds these two lines, character for character:

```markdown
- QR Code: `https://qrc-ai.com/76xMa`
- Code 128: `STOCK-4827`
```

To try your own labels, make a code whose text you know. The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) covers Wi-Fi, contact cards and more, and the [link to QR code page](https://qrcode-ai.com/en-US/qr-code-generator/link) turns the address of a page into a code. The [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) makes retail and stock labels, and its [Code 128 page](https://qrcode-ai.com/en-US/barcode-generator/code-128) takes letters and digits such as `STOCK-4827`. The plugin must give back exactly the text you encoded, leading zeros included.

The [QR code guide for Obsidian](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/obsidian) and the [barcode guide for Obsidian](https://qrcode-ai.com/en-US/barcode-scanner/integrations/obsidian) show each step in a vault.

<!-- qrcode-ai-readme-actions:v2 -->

This film turns a wine label, four books and three finds from a pocket into lines of text in Obsidian notes, in 36 seconds: [watch it on YouTube](https://www.youtube.com/watch?v=9E3O3EegT_8), with captions in 40 languages.

[![Film: a photo of four books whose codes fly into a note as lines of text, and the words From photo to note](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/obsidian.jpg?v=a5c89e1b6f8c)](https://www.youtube.com/watch?v=9E3O3EegT_8)

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

<div>
<a href="https://chatgpt.com/?q=How%20do%20I%20turn%20the%20QR%20codes%20and%20barcodes%20of%20a%20photo%20into%20text%20in%20an%20Obsidian%20note%3F%20This%20is%20about%20QR%20Code%20and%20Barcode%20Scanner%20for%20Obsidian%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Scan%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%20of%20your%20vault%2C%20then%20insert%20their%20exact%20text%20into%20the%20note.%20The%20scan%20runs%20on%20your%20device%20and%20works%20offline%3A%20no%20account%2C%20no%20upload%2C%20and%20a%20decoded%20link%20is%20never%20opened.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fobsidian%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fobsidian%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fobsidian%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg" alt="ChatGPT" align="left" hspace="2"></a>
<a href="https://claude.ai/new?q=How%20do%20I%20turn%20the%20QR%20codes%20and%20barcodes%20of%20a%20photo%20into%20text%20in%20an%20Obsidian%20note%3F%20This%20is%20about%20QR%20Code%20and%20Barcode%20Scanner%20for%20Obsidian%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Scan%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%20of%20your%20vault%2C%20then%20insert%20their%20exact%20text%20into%20the%20note.%20The%20scan%20runs%20on%20your%20device%20and%20works%20offline%3A%20no%20account%2C%20no%20upload%2C%20and%20a%20decoded%20link%20is%20never%20opened.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fobsidian%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fobsidian%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fobsidian%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg" alt="Claude" align="left" hspace="2"></a>
<a href="https://gemini.google.com/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg" alt="Gemini" align="left" hspace="2"></a>
<a href="https://grok.com/?q=How%20do%20I%20turn%20the%20QR%20codes%20and%20barcodes%20of%20a%20photo%20into%20text%20in%20an%20Obsidian%20note%3F%20This%20is%20about%20QR%20Code%20and%20Barcode%20Scanner%20for%20Obsidian%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Scan%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%20of%20your%20vault%2C%20then%20insert%20their%20exact%20text%20into%20the%20note.%20The%20scan%20runs%20on%20your%20device%20and%20works%20offline%3A%20no%20account%2C%20no%20upload%2C%20and%20a%20decoded%20link%20is%20never%20opened.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fobsidian%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fobsidian%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fobsidian%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg" alt="Grok" align="left" hspace="2"></a>
<a href="https://www.perplexity.ai/?q=How%20do%20I%20turn%20the%20QR%20codes%20and%20barcodes%20of%20a%20photo%20into%20text%20in%20an%20Obsidian%20note%3F%20This%20is%20about%20QR%20Code%20and%20Barcode%20Scanner%20for%20Obsidian%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Scan%20the%20QR%20codes%20and%20barcodes%20in%20an%20image%20of%20your%20vault%2C%20then%20insert%20their%20exact%20text%20into%20the%20note.%20The%20scan%20runs%20on%20your%20device%20and%20works%20offline%3A%20no%20account%2C%20no%20upload%2C%20and%20a%20decoded%20link%20is%20never%20opened.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fobsidian%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fobsidian%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fobsidian%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg" alt="Perplexity" align="left" hspace="2"></a>
<a href="https://copilot.com/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg" alt="Copilot" align="left" hspace="2"></a>
<a href="https://chat.deepseek.com/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg" alt="DeepSeek" align="left" hspace="2"></a>
<a href="https://www.meta.ai/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg" alt="Meta AI" align="left" hspace="2"></a>
<a href="https://qwen.ai/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg" alt="Qwen" align="left" hspace="2"></a>
<br clear="all">
</div>
<p></p>

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I turn the QR codes and barcodes of a photo into text in an Obsidian note? This is about QR Code and Barcode Scanner for Obsidian, part of the open-source QR Code & Barcode Scanner by QR Code AI. Provided README context (verify against the sources): Scan the QR codes and barcodes in an image of your vault, then insert their exact text into the note. The scan runs on your device and works offline: no account, no upload, and a decoded link is never opened. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/obsidian/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/integrations/obsidian https://qrcode-ai.com/en-US/barcode-scanner/integrations/obsidian https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Commands

- **Scan an image in this note** reads the image the note embeds or links. When the note holds several images, a list opens; the image on the cursor line comes first.
- **Scan the open image** reads the image open in the current tab.
- **Scan for QR codes and barcodes**, in the menu of an image file, reads that file.

## Settings

**Inserted text** writes a list, as above, or a callout:

```markdown
> [!info] Codes in parcel.jpg
> - QR Code: `https://qrc-ai.com/76xMa`
> - Code 128: `STOCK-4827`
```

**Scan profile** sets how long the plugin searches. Full, the default, searches longest and reads the most damaged codes. Fast and Frame stop sooner. When they run out of time, the window says so, because an empty result is then not final.

## Languages

The plugin speaks the language of your Obsidian: Arabic, Bulgarian, Catalan, Chinese (Simplified and Traditional), Czech, Danish, Dutch, Finnish, French, German, Greek, Hebrew, Hungarian, Indonesian, Italian, Japanese, Korean, Malay, Norwegian, Polish, Portuguese (Brazil and Portugal), Romanian, Russian, Serbian, Slovak, Spanish, Swedish, Thai, Turkish, Ukrainian and Vietnamese. In any other language it speaks English.

The names of the formats and the decoded texts are the same in every language, so a list reads the same in every vault. The title of a callout, and the words that mark an empty or an incomplete text, are in the language of the app.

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

It reads PNG, JPEG, WebP and GIF files, and 20 code formats. Codes of different formats in one image come back together.

- QR codes: QR Code, Micro QR, rectangular Micro QR (rMQR)
- Matrix and stacked codes: Data Matrix, Aztec, PDF417, MaxiCode
- Retail barcodes: EAN-13, EAN-8, UPC-A, UPC-E
- Other barcodes: Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen

The engine's [supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats) section states the known limits.

## Private and safe by default

The plugin makes no network request, needs no account and collects nothing. The scanner engine travels inside `main.js`, which is why that file weighs about 3 MB.

Anyone can make an image, so the plugin does not trust the text it holds. It writes each text inside a code span, or in a fenced block when it has several lines, so a link, an embed or HTML in a code stays plain text in your note. A code whose bytes are not all text is marked, so you know to check it against the image.

Only **Copy** uses the system clipboard, to write the codes there. The plugin never reads it.

It uses no desktop-only module, so it also installs in Obsidian on a phone or a tablet. Obsidian waits while a scan runs.

## Without a vault

For a picture that is not in your vault, the [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and the [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) read a camera or an image in the browser, with no account. For a printed label, the free [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) and [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) work offline on iPhone and Android.

The same engine is a package for Rust, Node.js, the browser and Python, and a command line called `qrscan`. Every install route is in the [scanner repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust).

## For contributors

The source lives in `integrations/obsidian` of the [engine repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/integrations/obsidian); send changes there. The [plugin repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-obsidian) is written from it by `scripts/stage-obsidian-satellite.py`, and its `SOURCE.json` names the commit and the SHA-256 of every file.

In either folder, with Node.js 22 or later:

```sh
npm ci
npm run typecheck
npm test
npm run build
```

`npm test` builds `main.js`, loads it the way Obsidian does and drives its commands against a stand-in for the Obsidian API, with every network call refused. With Playwright's browsers installed (`npx playwright-core install chromium webkit`), it also runs `main.js` in Chromium and WebKit, the engines of Obsidian on desktop, Android, iPhone and iPad.

`test/pictures.mjs` takes the pictures at the top of this page in a real Obsidian, with a new vault and a new profile in a temporary folder.

To install your build, copy `main.js`, `manifest.json` and `styles.css` into `.obsidian/plugins/qrcode-barcode-scanner/` of your vault, restart Obsidian and turn the plugin on. To check a file you downloaded from a release: `gh attestation verify main.js --repo qrcode-ai-com/qrcode-barcode-scanner-obsidian`.

## Licenses of what you install

The plugin source is MIT, in [LICENSE](LICENSE). `main.js` also embeds the published engine `@qrcode-ai-com/qrcode-barcode-scanner-wasm` 0.15.0, licensed `MIT AND Apache-2.0 AND ISC`: MIT for its project-authored source, Apache-2.0 for the GS1 Barcode Syntax Dictionary it holds, the tables and checks generated or rewritten from it, and its reader parts derived from rxing, ISC for its QR code search derived from quirc. That search also derives from rqrr, under MIT: the notices of both are in `THIRD-PARTY.md`. The texts the engine package ships close `main.js` and sit beside it as [ENGINE-LICENSE](../../LICENSE), [ENGINE-LICENSE-APACHE-2.0](../../crates/qrcode-ai-scanner/LICENSE-APACHE-2.0), [ENGINE-NOTICE](../../crates/qrcode-ai-gs1/NOTICE) and [ENGINE-THIRD-PARTY.md](ENGINE-THIRD-PARTY.md). The source of that engine version is the tag [`v0.15.0`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/v0.15.0) of the engine repository. Releases up to 1.0.2 embed engine 0.11.0, which keeps its AGPL-3.0-or-later license in those releases.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**. The license of each component is stated in its own license files.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
