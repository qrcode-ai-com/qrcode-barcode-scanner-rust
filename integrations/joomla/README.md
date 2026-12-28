<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-joomla-dark.gif?v=2a0ca22a8b96">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-joomla-light.gif?v=8c2f38f7773c" alt="QR Code &amp; Barcode Scanner, a Joomla site module: a new site module placed in a position with its first profile, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner · Joomla module

Add a QR code and barcode scanner to a Joomla page. A visitor chooses an image or takes a photo with a phone, and the module lists the text of each code it holds, with a button to copy it. The image is read in the visitor's browser and is never uploaded.

## Install

You need Joomla 5.4 with PHP 8.1 or later, or Joomla 6 with PHP 8.3 or later.

1. [Download the package](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/joomla-v0.1.10/pkg_qrcodebarcodescanner-0.1.10.zip) and keep it zipped. It is also listed in the [Joomla Extensions Directory](https://extensions.joomla.org/extension/qr-code-barcode-scanner/).
2. In the Joomla administrator, open **System › Install › Extensions** and drop the zip under **Upload Package File**.
3. Open **Content › Site Modules** and open **QR Code & Barcode Scanner**. Choose a **Position** (for the Cassiopeia template, `main-top` is above the article), set **Status** to **Published**, choose the pages under **Menu Assignment**, then **Save & Close**.

To update later, open **System › Update › Extensions**. Your module settings are kept.

<p align="center">
  <img src="listing-assets/module-visitor.png" alt="The scanner module on the Joomla 6.2 site of an invented gallery, with the Cassiopeia template in blue and turquoise, after reading the sample picture of a placard: the picture with its QR code outlined, 1 code found, then a card with the link https://qrcode-ai.com/barcode-scanner and the Copy text and Open link buttons" width="80%">
</p>

## Try it with a known result

Before you install it, you can [try the module on its demo page](https://qrcode-ai-com.github.io/joomla-demo/).

Save [this sample picture of a market table](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg) on your device, open the page and choose it. It holds five codes: a QR code, a Data Matrix, an Aztec code, an EAN-13 and a Code 128 barcode. The module shows one card for each:

```text
https://qrcode-ai.com
CRATE-07
PAID 14.50
2400612002405
48120612
```

To test with your own value, make a [QR code from a link](https://qrcode-ai.com/en-US/qr-code-generator/link) or a [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128) and compare the text the module shows with the text you typed. The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) also makes Wi-Fi and contact codes, and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) makes retail labels such as EAN-13.

<!-- qrcode-ai-readme-actions:v2 -->

This film installs the module on a Joomla site and reads five codes in one photo, in 27 seconds: [watch it on YouTube](https://www.youtube.com/watch?v=lkBBN72l4_s), with captions in 40 languages.

[![Film: a page of a Joomla site reads the photo of a market table and lists the text of each code](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/joomla.jpg?v=e0cb5796c9ce)](https://www.youtube.com/watch?v=lkBBN72l4_s)

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20add%20a%20QR%20code%20and%20barcode%20scanner%20to%20a%20Joomla%20page%2C%20and%20where%20are%20the%20images%20decoded%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20Joomla%20module%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Add%20a%20QR%20code%20and%20barcode%20scanner%20to%20a%20Joomla%20page.%20A%20visitor%20chooses%20an%20image%20or%20takes%20a%20photo%20with%20a%20phone%2C%20and%20the%20module%20lists%20the%20text%20of%20each%20code%20it%20holds%2C%20with%20a%20button%20to%20copy%20it.%20The%20image%20is%20read%20in%20the%20visitor%27s%20browser%20and%20is%20never%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fjoomla%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fjoomla%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fjoomla%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20add%20a%20QR%20code%20and%20barcode%20scanner%20to%20a%20Joomla%20page%2C%20and%20where%20are%20the%20images%20decoded%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20Joomla%20module%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Add%20a%20QR%20code%20and%20barcode%20scanner%20to%20a%20Joomla%20page.%20A%20visitor%20chooses%20an%20image%20or%20takes%20a%20photo%20with%20a%20phone%2C%20and%20the%20module%20lists%20the%20text%20of%20each%20code%20it%20holds%2C%20with%20a%20button%20to%20copy%20it.%20The%20image%20is%20read%20in%20the%20visitor%27s%20browser%20and%20is%20never%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fjoomla%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fjoomla%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fjoomla%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20add%20a%20QR%20code%20and%20barcode%20scanner%20to%20a%20Joomla%20page%2C%20and%20where%20are%20the%20images%20decoded%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20Joomla%20module%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Add%20a%20QR%20code%20and%20barcode%20scanner%20to%20a%20Joomla%20page.%20A%20visitor%20chooses%20an%20image%20or%20takes%20a%20photo%20with%20a%20phone%2C%20and%20the%20module%20lists%20the%20text%20of%20each%20code%20it%20holds%2C%20with%20a%20button%20to%20copy%20it.%20The%20image%20is%20read%20in%20the%20visitor%27s%20browser%20and%20is%20never%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fjoomla%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fjoomla%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fjoomla%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20add%20a%20QR%20code%20and%20barcode%20scanner%20to%20a%20Joomla%20page%2C%20and%20where%20are%20the%20images%20decoded%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20Joomla%20module%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Add%20a%20QR%20code%20and%20barcode%20scanner%20to%20a%20Joomla%20page.%20A%20visitor%20chooses%20an%20image%20or%20takes%20a%20photo%20with%20a%20phone%2C%20and%20the%20module%20lists%20the%20text%20of%20each%20code%20it%20holds%2C%20with%20a%20button%20to%20copy%20it.%20The%20image%20is%20read%20in%20the%20visitor%27s%20browser%20and%20is%20never%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fjoomla%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fjoomla%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fjoomla%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I add a QR code and barcode scanner to a Joomla page, and where are the images decoded? This is about QR Code & Barcode Scanner · Joomla module, open source and published by QR Code AI. Provided README context (verify against the sources): Add a QR code and barcode scanner to a Joomla page. A visitor chooses an image or takes a photo with a phone, and the module lists the text of each code it holds, with a button to copy it. The image is read in the visitor's browser and is never uploaded. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/joomla/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/integrations/joomla https://qrcode-ai.com/en-US/barcode-scanner/integrations/joomla https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Settings

| Setting | What it does |
| --- | --- |
| **Reading mode chosen first** | **Thorough** is for difficult images, **Fast** for clear ones, **Quickest** for very clear ones. The visitor can change it under the results. |
| **Show the full report** | Adds a section with the engine's complete JSON report. |
| **Show a credit line** | Off by default. When on, it names the open-source engine and links once to the QR Code AI website. |

The module reads PNG, JPEG, WebP and GIF images. After a scan, the picture stays in view with each code marked on it, above one card per code. A decoded link is shown as text, its site in bold, with an **Open link** button, and is never opened by itself. When the text writes the site in another way than the browser, such as letters of another alphabet that look like Latin ones, the card names the site the link really opens. Hidden or direction-changing characters are shown by their code point, so a disguised address stands out, and an address that holds one, a user name or a password has no **Open link** button.

The buttons take the colour and corners of your template's main button. When its text would be hard to read, under 4.5 to 1, the module uses its own colours. It follows a light or a dark page.

## Languages

From version 0.1.8, the module speaks the language of the page, and its settings the language of the administrator:

Afrikaans, Arabic, Bulgarian, Catalan, Chinese (simplified and traditional), Czech, Danish, Dutch, English, Finnish, French (France and Canada), German, Greek, Hebrew, Hungarian, Italian, Japanese, Korean, Lithuanian, Malay, Norwegian (Bokmål), Polish, Portuguese (Portugal and Brazil), Romanian, Russian, Serbian (Cyrillic and Latin), Slovak, Slovenian, Spanish, Swedish, Thai, Turkish and Ukrainian.

There is nothing to set: the files are in the module, and Joomla reads the one of the language in use. In any other language the texts are in English. The JSON report, the names of the formats and the text of a code are the same in every language. Change any text with a Joomla language override.

## Privacy

The scanner is a file of the module, served by your own site. A visitor's page calls no other server. The module sets no cookie, stores nothing in your database and has no analytics. Joomla itself checks [updates.xml](updates.xml) when an administrator looks for updates.

## If it does not start

If your site sends a Content Security Policy, for example with Joomla's HTTP Headers plugin, add `'wasm-unsafe-eval'` to `script-src`. Without it the browser cannot start the scanner, and the module says so.

The module reads images and photos, not a live camera stream. It is tested with the Cassiopeia template in Chromium, on Joomla 6.2 and Joomla 5.4.

## Guides, and scanning without Joomla

The step by step guides cover [QR codes in Joomla](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/joomla) and [barcodes in Joomla](https://qrcode-ai.com/en-US/barcode-scanner/integrations/joomla).

To check one image without a site, open the [online QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or the [online barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner). To scan with a phone, use the free app for [QR codes](https://qrcode-ai.com/en-US/qr-code-scanner/app) and [barcodes](https://qrcode-ai.com/en-US/barcode-scanner/app).

## Codes it reads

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

- QR: QR Code, Micro QR Code, rMQR Code
- Retail: EAN-13, EAN-8, UPC-A, UPC-E
- Stock and shipping: Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen
- Matrix and stacked: Data Matrix, Aztec, PDF417, MaxiCode

The [supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats) section states the known limits.

## Remove it

Open **System › Manage › Extensions**, search for **QR Code & Barcode Scanner**, tick the line whose type is **Package**, then choose **Actions › Uninstall**. The module, its files and its settings go with it.

## What changed

- **0.1.11**: the scanner engine is 0.16.0. An EAN-13 or UPC-A barcode now reads in a picture cut at its bars, and so does a QR code with a covered corner. More small and blurred QR codes are found.
- **0.1.10**: the keyboard enters the full report in every browser, Safari included, and a screen reader says its title. Your settings are kept. The scanner engine is 0.15.0: a picture with several QR codes gives more of them, and fewer barcodes that are not there are shown.
- **0.1.9**: scanner engine 0.14.2. It is a security update: a crafted picture could hold a scan or exhaust the memory ([the two advisories](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/security/advisories)). The words of the module are corrected in eighteen languages. Your settings are kept.
- **0.1.8**: the module, its settings and its description follow the language of the site, in 33 languages and their regional varieties. The credit line, still off by default, opens the QR Code AI website in that language. Your settings are kept, and the engine is still 0.14.0.
- **0.1.7**: a new look. The picture that was read stays in view with each code marked on it, each code has its own card, and the site of a link is in bold. The buttons take the colour and corners of your template when its text is readable on them. The reading mode moves under the results, with plain names, and each message says what to do next. A link in look-alike letters names the site it really opens, and an address with an invisible character, a user name or a password is no longer a link. Your settings are kept, and the engine is still 0.14.0.
- **0.1.6**: the page shows `GS1 DataBar Limited` for that format, which had its technical name.
- **0.1.5**: engine 0.14.0.
- **0.1.4**: engine 0.13.0. The report names the ISO/IEC 15424 identifier of each symbol and checks GS1 data against the GS1 Barcode Syntax Dictionary.
- **0.1.3**: the optional credit line has a single link.

## Build from source

Use Node.js 22.22.2 or later on the 22 line, or 24.15.0 or later on the 24 line.

```sh
git clone https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust.git
cd qrcode-barcode-scanner-rust/integrations/joomla
npm ci --ignore-scripts
npm run build
npm run inspect
npm test
node node_modules/playwright/cli.js install chromium
npm run test:page
```

`npm run build` writes `build/pkg_qrcodebarcodescanner-0.1.11.zip` and its update file, which holds its SHA-256. Every site reads [updates.xml](updates.xml), so that file keeps the published version: until the next one is published, its update file is `updates-next.xml`. The same inputs give the same bytes on Linux, macOS and Windows. `npm run test:page` reads images with the built module on plain pages: keyboard, narrow and zoomed pages, right to left, light, dark and forced colours. `npm run test:joomla` needs Docker: it installs the package on a new Joomla site, publishes the module, reads both codes as a visitor, in English, French and Japanese, then uninstalls it.

To add a language, see [scripts/languages.mjs](scripts/languages.mjs). A test fails when a text has no translation, loses a placeholder or stays in English.

## Licensing

The module's own source in this folder is under the MIT License, in [LICENSE](LICENSE). In the package, the same files are distributed under the GNU General Public License version 3 or later, as the Joomla Extensions Directory asks of an extension, and stay available under the MIT License, in `LICENSE-MIT.txt`. The package also carries the engine files of `@qrcode-ai-com/qrcode-barcode-scanner-wasm` 0.16.0, unchanged, under `MIT AND Apache-2.0 AND ISC`, with their `LICENSE`, `LICENSE-APACHE-2.0`, GS1 `NOTICE` and `THIRD-PARTY.md`. `LICENSE-ENGINE.txt` lists each part.

Joomla is a trademark of Open Source Matters, Inc. This module is not affiliated with or endorsed by the Joomla! Project or Open Source Matters.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
