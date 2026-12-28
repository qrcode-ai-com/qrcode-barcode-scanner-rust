<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-browser-extension-dark.gif?v=f1b499ff79a1">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-browser-extension-light.gif?v=92f6cbd05b45" alt="QR Code &amp; Barcode Scanner for Chrome, Edge, Firefox and Safari: the Chrome, Edge, Firefox and Safari logos, the Scan this image menu item and the toolbar popup, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner for Chrome, Edge, Firefox and Safari

Read the QR codes and barcodes in any image you see in your browser. Right-click the image and choose **Scan this image**, or drop, paste or choose a file in the toolbar popup. You get the format and the exact text of each code, with a button to copy it. The image stays in your browser, and a link is never opened for you.

![The QR Code & Barcode Scanner popup in dark mode over a web page: the violet Ondaluna concert poster with its QR code outlined, and the link it holds, https://qrcode-ai.com/qr-code-scanner, with Copy text and Open in a new tab](listing/images/screenshot-2-popup-1280x800.png)

## Install

- **Firefox.** Install [QR Code & Barcode Scanner from Firefox Add-ons](https://addons.mozilla.org/firefox/addon/qr-code-barcode-scanner/). It needs Firefox 142 or later, on a computer.
- **Microsoft Edge.** Install [QR Code & Barcode Scanner from Microsoft Edge Add-ons](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg). It needs Edge 103 or later, on a computer.
- **Chrome.** The store does not list it yet. Build it and load the folder, as below.
- **Safari.** It is not on the App Store, and no date is set: Apple asks for a paid developer membership, which this project does not have. You can build it and load it for a day at most, as below.

You need Node.js 22.19 or later on the 22 line, or Node.js 24 or later:

```sh
git clone --depth 1 https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust
cd qrcode-barcode-scanner-rust/integrations/browser-extension
npm ci --ignore-scripts
npm run build
```

- **Chrome or Edge**, version 103 or later. Open `chrome://extensions` or `edge://extensions`, turn on Developer mode, choose **Load unpacked**, then select `build/chrome` or `build/edge`.
- **Safari 26** or later, on a Mac. Tick Show features for web developers in Settings, Advanced, then Allow unsigned extensions in Settings, Developer. Choose **Add Temporary Extension…**, select `build/safari`, and turn the extension on in Settings, Extensions. Safari removes it after 24 hours or when it quits.
- **Firefox, this build.** Open `about:debugging#/runtime/this-firefox`, choose **Load Temporary Add-on**, then select `build/firefox/manifest.json`. Firefox removes it when it closes.

To remove the extension, use Remove on the browser's extensions page.

## Your first scan

1. Right-click [this sample picture of a parcel with a QR code and a Code 128 barcode](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg) and choose **Scan this image**.
2. A scanner tab opens next to the page and lists two codes:

| Format | Text |
|---|---|
| QR Code | `https://qrc-ai.com/76xMa` |
| Code 128 | `STOCK-4827` |

Then try it on a code of your own. Make one with the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator), and compare the text you typed with the text the extension shows, leading zeroes included. A [QR code for a link](https://qrcode-ai.com/en-US/qr-code-generator/link) and a [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128) give the same kinds of codes as this example.

Two guides show the steps with pictures: [scan a QR code with the browser extension](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/browser-extension) and [scan a barcode with the browser extension](https://qrcode-ai.com/en-US/barcode-scanner/integrations/browser-extension).

<!-- qrcode-ai-readme-actions:v2 -->

This film reads the codes of the pictures on a web page with a right-click in Firefox, in 32 seconds: [watch it on YouTube](https://www.youtube.com/watch?v=AQG6EoAth6g), with captions in 40 languages.

[![Film: a right-click on the QR code of a concert poster, and the command Scan this image](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/firefox.jpg?v=c718815b43d3)](https://www.youtube.com/watch?v=AQG6EoAth6g)

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20scan%20a%20QR%20code%20or%20a%20barcode%20I%20see%20on%20a%20web%20page%2C%20and%20what%20does%20the%20extension%20have%20access%20to%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Chrome%2C%20Edge%2C%20Firefox%20and%20Safari%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20any%20image%20you%20see%20in%20your%20browser.%20Right-click%20the%20image%20and%20choose%20Scan%20this%20image%2C%20or%20drop%2C%20paste%20or%20choose%20a%20file%20in%20the%20toolbar%20popup.%20You%20get%20the%20format%20and%20the%20exact%20text%20of%20each%20code%2C%20with%20a%20button%20to%20copy%20it.%20The%20image%20stays%20in%20your%20browser%2C%20and%20a%20link%20is%20never%20opened%20for%20you.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fbrowser-extension%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fbrowser-extension%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fbrowser-extension%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20scan%20a%20QR%20code%20or%20a%20barcode%20I%20see%20on%20a%20web%20page%2C%20and%20what%20does%20the%20extension%20have%20access%20to%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Chrome%2C%20Edge%2C%20Firefox%20and%20Safari%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20any%20image%20you%20see%20in%20your%20browser.%20Right-click%20the%20image%20and%20choose%20Scan%20this%20image%2C%20or%20drop%2C%20paste%20or%20choose%20a%20file%20in%20the%20toolbar%20popup.%20You%20get%20the%20format%20and%20the%20exact%20text%20of%20each%20code%2C%20with%20a%20button%20to%20copy%20it.%20The%20image%20stays%20in%20your%20browser%2C%20and%20a%20link%20is%20never%20opened%20for%20you.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fbrowser-extension%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fbrowser-extension%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fbrowser-extension%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20scan%20a%20QR%20code%20or%20a%20barcode%20I%20see%20on%20a%20web%20page%2C%20and%20what%20does%20the%20extension%20have%20access%20to%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Chrome%2C%20Edge%2C%20Firefox%20and%20Safari%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20any%20image%20you%20see%20in%20your%20browser.%20Right-click%20the%20image%20and%20choose%20Scan%20this%20image%2C%20or%20drop%2C%20paste%20or%20choose%20a%20file%20in%20the%20toolbar%20popup.%20You%20get%20the%20format%20and%20the%20exact%20text%20of%20each%20code%2C%20with%20a%20button%20to%20copy%20it.%20The%20image%20stays%20in%20your%20browser%2C%20and%20a%20link%20is%20never%20opened%20for%20you.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fbrowser-extension%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fbrowser-extension%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fbrowser-extension%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20scan%20a%20QR%20code%20or%20a%20barcode%20I%20see%20on%20a%20web%20page%2C%20and%20what%20does%20the%20extension%20have%20access%20to%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Chrome%2C%20Edge%2C%20Firefox%20and%20Safari%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20any%20image%20you%20see%20in%20your%20browser.%20Right-click%20the%20image%20and%20choose%20Scan%20this%20image%2C%20or%20drop%2C%20paste%20or%20choose%20a%20file%20in%20the%20toolbar%20popup.%20You%20get%20the%20format%20and%20the%20exact%20text%20of%20each%20code%2C%20with%20a%20button%20to%20copy%20it.%20The%20image%20stays%20in%20your%20browser%2C%20and%20a%20link%20is%20never%20opened%20for%20you.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fbrowser-extension%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fbrowser-extension%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fbrowser-extension%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I scan a QR code or a barcode I see on a web page, and what does the extension have access to? This is about QR Code & Barcode Scanner for Chrome, Edge, Firefox and Safari, open source and published by QR Code AI. Provided README context (verify against the sources): Read the QR codes and barcodes in any image you see in your browser. Right-click the image and choose Scan this image, or drop, paste or choose a file in the toolbar popup. You get the format and the exact text of each code, with a button to copy it. The image stays in your browser, and a link is never opened for you. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/browser-extension/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/integrations/browser-extension https://qrcode-ai.com/en-US/barcode-scanner/integrations/browser-extension https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Use

- **On a page.** Right-click an image and choose **Scan this image**. The scanner tab names the site the image came from.
- **From the toolbar.** Open the popup, then drop an image, paste a screenshot, or choose a PNG, JPEG, WebP or GIF file. After a result, drop or paste the next one anywhere, or press **Read another image**. In Firefox, **Choose an image** opens the scanner in a tab, because Firefox closes a popup when its file chooser opens.
- **Scan mode.** Thorough reads the most, Fast suits clear images, Quickest is the shortest. A change reads the same image again, and the choice is remembered.

The page shows the image with each code outlined on it, and marks a barcode with the line along which it was read. Point at a result to see which code it is.

Each result shows its format, its kind (link, text, Wi-Fi network and others) and its exact text. **Copy text** copies that text. Characters that are invisible or that reverse the reading order are shown by their code point, so a disguised address stands out; the copy keeps the original. When some bytes are not text, a second button copies the raw bytes in base64. A link shows the site it leads to in bold and has its own button, **Open in a new tab**. When the text writes that site in another way, in look-alike letters for example, nothing in it is bold and the site that opens is named under it. An address that holds an invisible character, a user name or a password has no such button. **Full report (JSON)** shows everything the engine found, positions included, and how long the scan took.

A new image clears the previous result. An image without a code says so. A file that is not an image is an error and shows nothing.

The extension speaks 59 languages in Firefox and Safari, and 55 in Chrome and Edge. It follows the language of the browser.

No extension on this computer? The [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and the [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) of [QR Code AI](https://qrcode-ai.com/en-US) read a camera or an image in the browser. For a printed label, use a phone with the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app).

## Permissions, and why

The extension asks for no site at install, and for two permissions at most: `contextMenus`, and `activeTab` in Chrome, Edge and Safari.

- `contextMenus` adds Scan this image to the right-click menu of images.
- `activeTab` lets the extension fetch the image you clicked from the page's own site. It holds for that tab, at the moment of the click. In Firefox it does not open the site to such a request, so the Firefox version does not ask for it.
- When a site allows other sites to read its images, no extra permission is needed. When it does not, the scanner tab shows an **Allow access** button for that one site, and the browser asks you to confirm. In Firefox, this can be the site of the page itself. You can remove that access later in the extension's settings.

It has no content script and no `tabs`, `scripting`, `downloads` or `storage` permission.

## Privacy

Your images and results stay in the browser. The only request the extension makes is to fetch the image you right-clicked, from the address the page already loaded it from: without cookies first, and with that site's own cookies if the site refuses. There is no server, no account and no analytics. Read the full [privacy statement](listing/PRIVACY.md).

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

The engine 0.16.0 inside the extension reads 20 formats. Codes of different formats in one image come back together.

- QR: QR Code, Micro QR Code, rMQR Code
- Matrix and stacked: Data Matrix, Aztec, PDF417, MaxiCode
- Retail: EAN-13, EAN-8, UPC-A, UPC-E
- Other linear: Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Expanded, GS1 DataBar Limited, Telepen

The [supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats) section of the engine gives the known limits.

## Limits

- It reads images, not the camera.
- An image that exists only inside the page, such as a `blob:` address or a canvas, cannot be fetched again. Save it, then drop it in the popup.
- **Scan this image** cannot read an image of a page opened from your disk, whose address starts with `file:`. Drop or choose the file in the popup.
- Images larger than 32 MB are refused.
- Firefox for Android is not supported.

## How it works

<!-- qrcode-ai-readme-media:v1 -->
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/how-browser-dark.gif?v=24589f93cb5a">
    <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/how-browser-light.gif?v=bcc285fa4f62" alt="How the browser package works, in three steps: install and initialize, pass an image or a camera frame to the engine in the page, and read the report" width="100%">
  </picture>
</p>
<!-- /qrcode-ai-readme-media:v1 -->

When the scanner page opens, a worker loads the WebAssembly module packaged in the extension. The page sends the image bytes to the worker, and the report comes back to the page. For an image on a page, the background fetches the image first and hands its bytes to the scanner tab.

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

The picture is a recorded scan of a parcel with the two codes of the first example. The extension lists each code with its format and exact text; the full report also holds where the engine measured it.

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

The extension uses the browser package. The Rust, Node.js, browser and Python packages hold the same engine. The Go and PHP packages hold no decoder: each one starts `qrscan` and hands you its report. Every route is listed in the [scanner repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust).

## Build, test and publish

This part is for contributors. `npm run build` writes the four store packages (`build/qrcode-barcode-scanner-chrome-0.1.12.zip`, `-edge-`, `-firefox-` and `-safari-`), the source package that Firefox Add-ons reviewers rebuild from, and the Firefox Add-ons metadata. It stops when the installed scanner package is not version 0.16.0 with the pinned WebAssembly module.

```sh
npm ci --ignore-scripts
npm run build
npm run check:pins          # the same build, which fails unless every archive is the pinned one
npm test                    # unit tests, no browser
npm run inspect             # opens each package as a store reviewer would
npm run lint:firefox        # Mozilla's add-on linter
node node_modules/playwright/cli.js install chromium firefox webkit
npm run test:chromium -- --package build/qrcode-barcode-scanner-chrome-0.1.12.zip
npm run test:firefox-addon  # the Firefox package installed in your Firefox (FIREFOX=/path/to/firefox)
npm run test:firefox-page   # the Firefox page in Playwright's Firefox
npm run test:webkit-page    # the Safari page in Playwright's WebKit
npm run test:reproduce      # rebuild from the source package and compare every archive
npm run store-images        # capture the store pictures from build/chrome
npm run store-forms         # the folder to upload for each store, with every field
npm run safari              # macOS with Xcode 26 or later: the unsigned Safari app
```

- **Browsers.** The tests read a QR code and a barcode together, each one alone, an image without a code and a file that is not an image, as a chosen file and as the image of a page. CI runs the Chrome package in Chromium and Google Chrome, the Edge package in Chromium and Microsoft Edge, both in English and the Chrome one in French too, and the Firefox package in release Firefox. The right-click itself is not simulated: the tests call the code that the menu item runs. The Safari page runs in Playwright's WebKit, and the unsigned app is built on macOS; CI cannot run it inside Safari.
- **Same bytes everywhere.** [SHA256SUMS](SHA256SUMS) pins the archives. CI rebuilds them on Linux, macOS and Windows, with Node.js 22 and 24, and rebuilds the WebAssembly module from the Rust source at tag `v0.16.0`. After an intended change, `npm run pin` rewrites the pins. [SOURCE.md](SOURCE.md) gives the same steps to a Firefox Add-ons reviewer.
- **Packages.** The packages differ in the manifest and in the languages each store accepts. The policy is `script-src 'self' 'wasm-unsafe-eval'; object-src 'self'`: the packaged module can compile, and no other code can run.
- **Stores.** The English texts are in [listing/texts.md](listing/texts.md), and the forms in [chrome-web-store.md](listing/chrome-web-store.md), [edge-add-ons.md](listing/edge-add-ons.md), [firefox-add-ons.md](listing/firefox-add-ons.md) and [safari.md](listing/safari.md).

The browser tests write their reports under `build/acceptance/`, where `scripts/check-demo-page.py` and `scripts/destination-acceptance.py` judge them.

## License of the packages

The extension's own source in this folder is under the MIT License, in [LICENSE](LICENSE). The palm logo identifies QR Code AI and remains the publisher's brand asset. Each store package also holds the files of the npm package `@qrcode-ai-com/qrcode-barcode-scanner-wasm` 0.16.0, copied unchanged into `vendor/qrcode-barcode-scanner-wasm/`. That published engine is licensed `MIT AND Apache-2.0 AND ISC`: MIT for its project-authored source, Apache-2.0 for the GS1 Barcode Syntax Dictionary it holds, the tables and checks generated or rewritten from it, and the parts of its reader derived from rxing. Its search for QR Code grids derives from rqrr and quirc, whose MIT and ISC notices are in `THIRD-PARTY.md`. Its `LICENSE`, `LICENSE-APACHE-2.0`, GS1 `NOTICE` and `THIRD-PARTY.md` sit beside it. Its source is the [`v0.16.0` tag](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/v0.16.0) of the scanner repository. `NOTICE.md` in each package states the license of both parts and names the engine's source revision. Version 0.1.2 bundled the MIT engine 0.12.3.

Maintained by **Thibaut Mélen & Nicolas Cella** for **QR Code AI**, a product of **SuperNovae Studio**.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
