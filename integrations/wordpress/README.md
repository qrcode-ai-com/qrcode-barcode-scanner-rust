<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-wordpress-dark.gif?v=d3a2909c3096">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-wordpress-light.gif?v=2f7126379ce8" alt="QR Code &amp; Barcode Scanner for WordPress: the WordPress logo, the scanner block of the block editor and the [qrcode_barcode_scanner] shortcode, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner · WordPress plugin

Add a QR code and barcode scanner to any WordPress page, with a block or a shortcode. A visitor takes a photo or chooses an image, and the page shows what each code says, with a button to copy the exact text. The image is read in the visitor's browser and is never uploaded.

In the WordPress Plugin Directory the plugin is called **QR Code AI – QR & Barcode Scanner**.

<p align="center">
  <img src="directory-assets/screenshot-1.png" alt="The QR code and barcode scanner block on a yellow WordPress shop page after reading the sample picture of a parcel label: the picture with both codes marked, then a card for the QR code with the link https://qrc-ai.com/76xMa and one for the Code 128 barcode with STOCK-4827, each with a blue Copy text button" width="80%">
</p>

## Install

1. In WordPress, open **Plugins › Add New Plugin** and search for **QR Code AI**.
2. Choose **Install Now**, then **Activate**.
3. Edit a page, add the **QR Code AI – QR & Barcode Scanner** block and publish.

It needs WordPress 6.6 or later and PHP 7.4 or later. If the search does not show the plugin, [build the zip](#build-the-zip) and add it with **Upload Plugin** on the same screen.

To remove it, choose **Deactivate**, then **Delete**. It creates no option, no table and no file, so nothing stays behind.

## Use it on a page

Anywhere a shortcode works, write:

```text
[qrcode_barcode_scanner]
```

The block settings and the shortcode choose the same three things:

| Setting | Shortcode | What it does |
| --- | --- | --- |
| Reading mode | `profile="full"`, `"fast"` or `"frame"` | The mode chosen first: thorough, fast or quickest. The visitor can change it under the results. |
| Full report | `report="yes"` | Shows the engine's complete JSON report under the results. |
| Credit line | `credit="yes"` | Shows two sentences with links to the pages of QR Code AI in the language of the site. It is off unless you turn it on. |

For example, `[qrcode_barcode_scanner profile="fast" report="yes"]`.

<p align="center">
  <img src="directory-assets/screenshot-2.png" alt="The scanner block selected in the WordPress editor, beside the sample picture of a boarding pass on a blue airline page: it shows the orange Choose an image button a visitor gets, with its settings on the right: Reading mode chosen first, Show the full report and Show a credit line" width="80%">
</p>

<!-- qrcode-ai-readme-actions:v2 -->

This film adds the scanner to a WordPress page, where a visitor reads the code of an image, in 34 seconds: [watch it on YouTube](https://www.youtube.com/watch?v=v5ir2bSVHMo), with captions in 40 languages.

[![Film: a QR code between four wooden piers on turquoise water, and the words Scan it in WordPress](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/wordpress.jpg?v=e746fcf52b92)](https://www.youtube.com/watch?v=v5ir2bSVHMo)

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20add%20a%20QR%20code%20and%20barcode%20scanner%20to%20a%20WordPress%20page%2C%20and%20where%20are%20the%20images%20decoded%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20WordPress%20plugin%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Add%20a%20QR%20code%20and%20barcode%20scanner%20to%20any%20WordPress%20page%2C%20with%20a%20block%20or%20a%20shortcode.%20A%20visitor%20takes%20a%20photo%20or%20chooses%20an%20image%2C%20and%20the%20page%20shows%20what%20each%20code%20says%2C%20with%20a%20button%20to%20copy%20the%20exact%20text.%20The%20image%20is%20read%20in%20the%20visitor%27s%20browser%20and%20is%20never%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fwordpress%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fwordpress%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fwordpress%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20add%20a%20QR%20code%20and%20barcode%20scanner%20to%20a%20WordPress%20page%2C%20and%20where%20are%20the%20images%20decoded%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20WordPress%20plugin%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Add%20a%20QR%20code%20and%20barcode%20scanner%20to%20any%20WordPress%20page%2C%20with%20a%20block%20or%20a%20shortcode.%20A%20visitor%20takes%20a%20photo%20or%20chooses%20an%20image%2C%20and%20the%20page%20shows%20what%20each%20code%20says%2C%20with%20a%20button%20to%20copy%20the%20exact%20text.%20The%20image%20is%20read%20in%20the%20visitor%27s%20browser%20and%20is%20never%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fwordpress%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fwordpress%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fwordpress%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20add%20a%20QR%20code%20and%20barcode%20scanner%20to%20a%20WordPress%20page%2C%20and%20where%20are%20the%20images%20decoded%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20WordPress%20plugin%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Add%20a%20QR%20code%20and%20barcode%20scanner%20to%20any%20WordPress%20page%2C%20with%20a%20block%20or%20a%20shortcode.%20A%20visitor%20takes%20a%20photo%20or%20chooses%20an%20image%2C%20and%20the%20page%20shows%20what%20each%20code%20says%2C%20with%20a%20button%20to%20copy%20the%20exact%20text.%20The%20image%20is%20read%20in%20the%20visitor%27s%20browser%20and%20is%20never%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fwordpress%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fwordpress%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fwordpress%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20add%20a%20QR%20code%20and%20barcode%20scanner%20to%20a%20WordPress%20page%2C%20and%20where%20are%20the%20images%20decoded%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20WordPress%20plugin%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Add%20a%20QR%20code%20and%20barcode%20scanner%20to%20any%20WordPress%20page%2C%20with%20a%20block%20or%20a%20shortcode.%20A%20visitor%20takes%20a%20photo%20or%20chooses%20an%20image%2C%20and%20the%20page%20shows%20what%20each%20code%20says%2C%20with%20a%20button%20to%20copy%20the%20exact%20text.%20The%20image%20is%20read%20in%20the%20visitor%27s%20browser%20and%20is%20never%20uploaded.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fwordpress%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fwordpress%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fwordpress%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I add a QR code and barcode scanner to a WordPress page, and where are the images decoded? This is about QR Code & Barcode Scanner · WordPress plugin, open source and published by QR Code AI. Provided README context (verify against the sources): Add a QR code and barcode scanner to any WordPress page, with a block or a shortcode. A visitor takes a photo or chooses an image, and the page shows what each code says, with a button to copy the exact text. The image is read in the visitor's browser and is never uploaded. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/wordpress/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/integrations/wordpress https://qrcode-ai.com/en-US/barcode-scanner/integrations/wordpress https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## The language of your site

The scanner, its messages and the block settings follow the language of the WordPress site. They speak 38 languages: English in the code, and the others in 41 files.

| Site | Texts |
| --- | --- |
| French, of France, Canada and Belgium | French |
| German | German with du, or with Sie on a formal or a Swiss site |
| Spanish | Spanish of Spain, or of Mexico for Latin America |
| Portuguese | Portuguese of Brazil, or of Portugal for the other countries |
| Chinese | simplified, or traditional for Taiwan and Hong Kong |
| Dutch of the Netherlands and Belgium, Norwegian Bokmål and Nynorsk, Arabic and Moroccan Arabic | Dutch, Norwegian Bokmål, Arabic |
| Afrikaans, Bulgarian, Catalan, Czech, Danish, Finnish, Greek, Hebrew, Hindi, Hungarian, Icelandic, Indonesian, Italian, Japanese, Korean, Lithuanian, Malay, Polish, Romanian, Russian, Serbian, Slovak, Slovenian, Swedish, Tamil, Thai, Turkish, Ukrainian, Vietnamese | the same language |
| Another language | English, until its translation on [translate.wordpress.org](https://translate.wordpress.org/projects/wp-plugins/qr-code-ai-qr-barcode-scanner/) is complete |

A translation from translate.wordpress.org, or your own in `wp-content/languages/plugins`, always comes before the one of the plugin.

In Arabic and in Hebrew the block and the scanner read from right to left. The text of a code keeps its own direction, so an address still starts at its left.

### Add a language

1. Copy a file of [languages](languages) under the [WordPress locale](https://make.wordpress.org/polyglots/teams/) of the language, such as `et.json`, and translate its texts. A text keeps its placeholders, such as `%1$s`.
2. Write the plural rule that WordPress uses for the language in `plural`, and one form for each of its results. A form may leave its number out only when it answers for one number, as Arabic does for one code and for two.
3. Name in `serves` the other locales this file answers for.
4. Add the language to the two tables of [test/languages.test.mjs](test/languages.test.mjs): the form of 0, 1, 2, 3, 5, 11, 21 and 101 codes, and the site its links open.
5. Run `npm run build` and `npm test`. The build stops when a text is missing or has lost a placeholder. No code changes.

The addresses of [QR Code AI](https://qrcode-ai.com/en-US) in 48 languages and regions are in [site-pages.json](site-pages.json).

## Try it with two known codes

Scan [test/shelf-label.png](test/shelf-label.png) on your page. It shows two results:

| Format | Text |
| --- | --- |
| QR Code | `https://qrc-ai.com/76xMa` |
| Code 128 | `STOCK-4827` |

To make your own test, create a [QR code from a link](https://qrcode-ai.com/en-US/qr-code-generator/link) or a [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128) and compare the text on the page with the text you typed. The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) also makes Wi-Fi and contact codes, and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) makes retail labels such as EAN-13.

## What a visitor sees

- PNG, JPEG, WebP and GIF images are read. Another type is refused with a message that names the four.
- The picture stays in view with each code marked on it, and says that it was never uploaded.
- Each code has a card with its format, its kind (link, text, Wi-Fi network and others) and its exact text. The site of a link is in bold.
- A link is never opened by itself. It gets an **Open link** button, with a reminder to read the address first.
- A link whose text writes its site in another way than the browser, such as letters of another alphabet that look like Latin ones, names the site it really opens under the text.
- Invisible or direction-changing characters are shown by their code point, so a disguised address stands out. An address that holds one, or a user name such as `https://bank.example@other.example/`, has no **Open link** button. **Copy text** keeps the exact text.
- When no code is found, the page says so and suggests a sharper, closer photo, or another reading mode.
- The buttons take the colour and the corners of the theme's own buttons, on a light or a dark page. When a text on them would be under 4.5 to 1, the scanner uses its own colours.

This plugin reads images and photos, not a live camera. For a live camera, use the [online QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or the [online barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner). On a phone, the free app reads [QR codes](https://qrcode-ai.com/en-US/qr-code-scanner/app) and [barcodes](https://qrcode-ai.com/en-US/barcode-scanner/app).

The step by step guides cover [QR codes in WordPress](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/wordpress) and [barcodes in WordPress](https://qrcode-ai.com/en-US/barcode-scanner/integrations/wordpress).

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

The engine is `@qrcode-ai-com/qrcode-barcode-scanner-wasm` 0.15.0. Its known limits are in [supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats).

## Privacy and speed

The image is read by code served from your own site and is forgotten when the page closes. The plugin makes no request to another server, sets no cookie, stores nothing in your database and collects no data.

The engine, about 2.5 MB before compression, is downloaded only when a visitor reaches for the scanner. It runs in a worker, so a long scan does not freeze the page.

If your site sets a Content Security Policy, allow `'wasm-unsafe-eval'` in `script-src`. Without it, the scanner says that WebAssembly is not allowed on this site.

## Build the zip

You need Node.js 24.15 or later, or 22.22.2 or later on the 22 line.

```sh
git clone https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust.git
cd qrcode-barcode-scanner-rust/integrations/wordpress
npm ci --ignore-scripts
npm run build
```

This writes `build/qr-code-ai-qr-barcode-scanner-0.1.8.zip`. The same source gives the same bytes: the SHA-256 is in [SHA256SUMS](SHA256SUMS).

To run the tests, on a new WordPress site that starts on your computer:

```sh
npm run inspect
npm test
node node_modules/playwright/cli.js install chromium
npm run test:playground
```

With Docker, `npm run test:wordpress` does the same on WordPress with Apache and MariaDB, in Polish, Japanese, Korean, Arabic and Hebrew. `node test/wordpress.mjs --locales de_DE,es_MX` takes other languages.

[LISTING.md](LISTING.md) explains how a version reaches the WordPress Plugin Directory.

## To read images on your server

This plugin works on any host, because the browser does the reading. To read images in your own PHP code, use the Composer package [`qrcode-ai-com/qrcode-barcode-scanner`](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner). It runs the `qrscan` command, which you install on the server.

## License of the plugin

The plugin's own source is under the MIT License, in [LICENSE](LICENSE). The zip also holds the engine's npm package, copied unchanged under `MIT AND Apache-2.0 AND ISC` with its `LICENSE`, `LICENSE-APACHE-2.0`, `NOTICE` and `THIRD-PARTY.md`. `LICENSE-NOTES.txt` in the zip lists each part.

Maintained by **Thibaut Mélen & Nicolas Cella** for **QR Code AI**, a product of **SuperNovae Studio**.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
