<!-- qrcode-ai-brand-header:v2 -->
<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-vscode-dark.gif?v=95cdcbdf949c">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-vscode-light.gif?v=4eddfae52b52" alt="QR Code &amp; Barcode Scanner for VS Code: the VS Code logo, the Explorer command that scans a right-clicked image, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>
<!-- /qrcode-ai-brand-header:v2 -->

# QR Code & Barcode Scanner for VS Code

Scan QR codes and barcodes in the image files of your workspace. Right-click a PNG, JPEG, WebP, GIF or BMP file, choose **Scan QR codes and barcodes**, and copy the exact text of each code. The scan runs on your machine and works offline: no account, no upload, no native binary.

<!-- qrcode-ai-readme-media:v1 -->
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/integrations/vscode/images/five-codes-dark.png?v=f8233262b31d">
    <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/integrations/vscode/images/five-codes-light.png?v=a6bfffddfae6" alt="QR code scanner in VS Code: a photo of a green market table is open in the editor, and the list above it shows the texts of its five codes, the QR code https://qrcode-ai.com, the Data Matrix CRATE-07, the Aztec code PAID 14.50, the EAN-13 barcode 2400612002405 and the Code 128 barcode 48120612, with the same texts in the Output panel" width="100%">
  </picture>
</p>
<!-- /qrcode-ai-readme-media:v1 -->

## Install

Search for **QR Code & Barcode Scanner** in the Extensions view, or run one command.

```sh
# VS Code, from the Visual Studio Marketplace
code --install-extension qrcode-ai-com.qrcode-barcode-scanner

# VSCodium or Cursor, from Open VSX
codium --install-extension qrcode-ai-com.qrcode-barcode-scanner
cursor --install-extension qrcode-ai-com.qrcode-barcode-scanner
```

The extension needs VS Code 1.74 or later. It is on the [Visual Studio Marketplace](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner) and on [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner), as the same file for Windows, macOS and Linux.

## Scan your first image

1. Save [this sample picture of a parcel](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg) in your workspace. Its label holds one QR code and one Code 128 barcode.
2. Right-click it in the Explorer and choose **Scan QR codes and barcodes**.
3. A list opens with both codes. Select one to copy its text.

<!-- qrcode-ai-readme-media:v1 -->
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/integrations/vscode/images/scan-menu-dark.png?v=341c0040b2af">
    <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/integrations/vscode/images/scan-menu-light.png?v=1e7a58b07af3" alt="The right-click menu of an image file in the VS Code Explorer, on the command Scan QR codes and barcodes, beside the sample picture of a parcel whose label has a QR code and a barcode" width="100%">
  </picture>
</p>
<!-- /qrcode-ai-readme-media:v1 -->

The list must show these two texts, character for character:

```text
QR Code    https://qrc-ai.com/76xMa
Code 128   STOCK-4827
```

To check your own artwork, make a code whose text you know. The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) covers Wi-Fi, contact cards and more, and the [link to QR code page](https://qrcode-ai.com/en-US/qr-code-generator/link) turns one address into a code. The [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) makes retail and stock labels, and its [Code 128 page](https://qrcode-ai.com/en-US/barcode-generator/code-128) takes letters and digits such as `STOCK-4827`. Save the picture next to your code, scan it, and compare the text, leading zeros included.

The [QR code guide for VS Code](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/vscode) and the [barcode guide for VS Code](https://qrcode-ai.com/en-US/barcode-scanner/integrations/vscode) show the same steps for each kind of code.

<!-- qrcode-ai-readme-actions:v2 -->

This film copies the barcode number of a drink from its photo into a line of code, in 36 seconds: [watch it on YouTube](https://www.youtube.com/watch?v=4WcCA1qpAgY), with captions in 40 languages.

[![Film: the bars of the barcode leave a can of soda and become the number 2400482700159 in a line of code](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/vscode.jpg?v=8eec68cd0f2e)](https://www.youtube.com/watch?v=4WcCA1qpAgY)

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20scan%20an%20image%20of%20my%20workspace%20for%20QR%20codes%20and%20barcodes%20in%20VS%20Code%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20VS%20Code%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Scan%20QR%20codes%20and%20barcodes%20in%20the%20image%20files%20of%20your%20workspace.%20Right-click%20a%20PNG%2C%20JPEG%2C%20WebP%2C%20GIF%20or%20BMP%20file%2C%20choose%20Scan%20QR%20codes%20and%20barcodes%2C%20and%20copy%20the%20exact%20text%20of%20each%20code.%20The%20scan%20runs%20on%20your%20machine%20and%20works%20offline%3A%20no%20account%2C%20no%20upload%2C%20no%20native%20binary.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fvscode%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fvscode%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fvscode%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20scan%20an%20image%20of%20my%20workspace%20for%20QR%20codes%20and%20barcodes%20in%20VS%20Code%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20VS%20Code%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Scan%20QR%20codes%20and%20barcodes%20in%20the%20image%20files%20of%20your%20workspace.%20Right-click%20a%20PNG%2C%20JPEG%2C%20WebP%2C%20GIF%20or%20BMP%20file%2C%20choose%20Scan%20QR%20codes%20and%20barcodes%2C%20and%20copy%20the%20exact%20text%20of%20each%20code.%20The%20scan%20runs%20on%20your%20machine%20and%20works%20offline%3A%20no%20account%2C%20no%20upload%2C%20no%20native%20binary.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fvscode%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fvscode%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fvscode%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20scan%20an%20image%20of%20my%20workspace%20for%20QR%20codes%20and%20barcodes%20in%20VS%20Code%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20VS%20Code%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Scan%20QR%20codes%20and%20barcodes%20in%20the%20image%20files%20of%20your%20workspace.%20Right-click%20a%20PNG%2C%20JPEG%2C%20WebP%2C%20GIF%20or%20BMP%20file%2C%20choose%20Scan%20QR%20codes%20and%20barcodes%2C%20and%20copy%20the%20exact%20text%20of%20each%20code.%20The%20scan%20runs%20on%20your%20machine%20and%20works%20offline%3A%20no%20account%2C%20no%20upload%2C%20no%20native%20binary.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fvscode%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fvscode%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fvscode%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20scan%20an%20image%20of%20my%20workspace%20for%20QR%20codes%20and%20barcodes%20in%20VS%20Code%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20VS%20Code%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Scan%20QR%20codes%20and%20barcodes%20in%20the%20image%20files%20of%20your%20workspace.%20Right-click%20a%20PNG%2C%20JPEG%2C%20WebP%2C%20GIF%20or%20BMP%20file%2C%20choose%20Scan%20QR%20codes%20and%20barcodes%2C%20and%20copy%20the%20exact%20text%20of%20each%20code.%20The%20scan%20runs%20on%20your%20machine%20and%20works%20offline%3A%20no%20account%2C%20no%20upload%2C%20no%20native%20binary.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fvscode%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fvscode%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fvscode%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I scan an image of my workspace for QR codes and barcodes in VS Code? This is about QR Code & Barcode Scanner for VS Code, open source and published by QR Code AI. Provided README context (verify against the sources): Scan QR codes and barcodes in the image files of your workspace. Right-click a PNG, JPEG, WebP, GIF or BMP file, choose Scan QR codes and barcodes, and copy the exact text of each code. The scan runs on your machine and works offline: no account, no upload, no native binary. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/vscode/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/integrations/vscode https://qrcode-ai.com/en-US/barcode-scanner/integrations/vscode https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## More ways to start a scan

- Select several images in the Explorer, right-click one and scan them in turn.
- With an image open in a tab, use the command in the editor title bar or in the tab's menu.
- In the Command Palette, run **QR Code & Barcode Scanner: Scan QR codes and barcodes** and choose one or more files.

**Cancel** in the progress notification stops a scan at once. The list also has two last items: copy the engine report as JSON, or show the output.

The extension never opens a decoded link and never runs what it reads. The list and the output show hidden control and direction characters as `\u{...}` escapes. The copied text stays exactly what the code holds.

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

The extension is a QR code reader and a barcode reader in one. It reads 20 formats. Codes of different formats in one image come back in one scan.

- QR codes: QR Code, Micro QR, rectangular Micro QR (rMQR)
- Matrix and stacked codes: Data Matrix, Aztec, PDF417, MaxiCode
- Retail barcodes: EAN-13, EAN-8, UPC-A, UPC-E
- Other barcodes: Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen

The engine's [supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats) section states the known limits.

## The report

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

The output channel named **QR Code & Barcode Scanner** gives the answer for each image: how many codes it holds, their exact texts, the scan quality score and the settings of the scan. For the sample picture of the parcel it shows:

```text
2 codes found in parcel.jpg
  1. QR Code: https://qrc-ai.com/76xMa
  2. Code 128: STOCK-4827
  Scan quality score: 76 (good)
  Profile full · budget profile default · scanner 0.16.0
```

To get the full report, choose **Copy the engine report as JSON** in the list, or in the message for an image without a code. For each code, the report keeps its format, its exact text and bytes, how often it was seen and where it was measured. The scan quality score goes from 0 to 100. It says how much shrinking, blur, tilt, low contrast and poor light one code of the image still survives, be it a QR code or a barcode. An image without a code gives an empty list, which is different from a file the engine cannot read.

## Settings

- `qrcodeBarcodeScanner.profile`: `full` (the default), `fast` or `frame`.
- `qrcodeBarcodeScanner.budgetMs`: empty (the default), or a number of milliseconds from 0 to 60000.

The `full` profile searches longest and gives the full score. The `fast` profile takes fewer steps and gives a reduced score. The `frame` profile only decodes and gives no score. An empty budget keeps the profile's own: 4000 ms for `full`, 800 ms for `fast` and 80 ms for `frame`. A budget of 0 removes the limit. When the budget stops a scan, the output says so, because the result may then be incomplete.

## Languages

The extension follows the display language of the editor: Czech, French, German, Italian, Japanese, Korean, Polish, Portuguese (Brazil), Russian, Simplified and Traditional Chinese, Spanish and Turkish, the languages of Microsoft's own language packs. In any other language it speaks English. The report, the names of the formats, the settings keys and the decoded texts are the same in every language.

## Limits

- BMP files may use 1, 4, 8, 16, 24 or 32 bits per pixel, uncompressed or with bit fields. A compressed BMP (RLE) is refused with a message: save it as PNG.
- A file may weigh up to 64 MiB, and an image may measure up to 10,000 pixels on a side and 64 million pixels.
- The extension works in local, remote and virtual workspaces. It has no web build, so vscode.dev and github.dev cannot run it.

## Without an editor

For a picture outside your workspace, the [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and the [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) read a camera or an image in the browser, with no account. For a printed label, the free [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) and [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) work offline on iPhone and Android.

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

The same engine is a package for Rust, Node.js, the browser and Python, and a command line called `qrscan`. Every install route is in the [scanner repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust).

## Build it from source

You need Node.js 22 or later, npm and Git.

```sh
git clone https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust.git
cd qrcode-barcode-scanner-rust/integrations/vscode
npm ci
npm test
npm run package
npm run test:vsix
code --install-extension out/qrcode-barcode-scanner-0.1.11.vsix
```

`npm test` scans the test images with the bundled engine and drives every command against a stand-in for the editor. `npm run package` refuses an engine whose WebAssembly module does not match its published SHA-256, then writes the VSIX and `out/package-receipt.json`. The same sources, engine and Node.js version give the same bytes. `npm run test:vsix` checks the VSIX and runs the extension tests on its unpacked copy. `npm run test:editor -- --code <path to a VS Code binary>` installs that VSIX in a new profile of a real VS Code, right-clicks the test image and reads the list, the copied text and the output. `npm run test:languages -- --code <binary> --pack fr=<language pack VSIX>` does it in another display language.

## Licensing

The extension's own code is MIT. The engine it bundles is the npm package [`@qrcode-ai-com/qrcode-barcode-scanner-wasm`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm/v/0.16.0) 0.16.0, licensed `MIT AND Apache-2.0 AND ISC`: MIT for its project-authored source, Apache-2.0 for the GS1 Barcode Syntax Dictionary it holds, the tables and checks generated or rewritten from it, and its reader parts derived from rxing, ISC for its QR code search derived from quirc. That search also derives from rqrr, under MIT: the notices of both are in `THIRD-PARTY.md`. Its source is the [`v0.16.0` tag](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/v0.16.0) of the scanner repository. The manifest therefore declares `MIT AND Apache-2.0 AND ISC`. `LICENSE.md` holds the MIT text and names the others, and `dist/engine/` keeps the engine's license files, GS1 `NOTICE`, `THIRD-PARTY.md` and build record.

Older versions keep the license they shipped with: versions 0.1.1 to 0.1.3 are MIT, and version 0.1.0 bundled engine 0.11.0 under AGPL-3.0-or-later. The [changelog](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/vscode/CHANGELOG.md) names the engine of each version.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
