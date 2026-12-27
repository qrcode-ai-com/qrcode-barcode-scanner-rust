<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-streamlit-dark.gif?v=4fe13a27d06a">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-streamlit-light.gif?v=6206958e7980" alt="QR Code &amp; Barcode Scanner in a Streamlit app: the Streamlit logo, the app's controls, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# Scan images in a Streamlit app

[![Open in Streamlit](https://static.streamlit.io/badges/streamlit_badge_black_white.svg)](https://qrcode-barcode-scanner.streamlit.app)

A small Streamlit app that reads every QR code and barcode in an image. Take the sample or upload a picture, and the app lists each code beside the image, outlines it where the engine measured it, and shows the full report. The image is read on the server that runs the app, in memory, and the app stores nothing.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="media/app-sample-scan-dark.webp">
    <img src="media/app-sample-scan-light.webp" alt="The Streamlit QR code and barcode scanner: nine sample pictures in a row, a yellow parcel with its QR code and its Code 128 barcode marked 1 and 2, and the two texts read, https://qrc-ai.com/76xMa and STOCK-4827" width="100%">
  </picture>
</p>

The [online app](https://qrcode-barcode-scanner.streamlit.app) scans nine sample pictures: a parcel, a concert poster, a drink can, a café menu card, a boarding pass, a skincare box, a museum label, a market table and a coffee without any code. Run it on your machine to scan your own images.

## In your language

| Language | Address |
| --- | --- |
| English | <https://qrcode-barcode-scanner.streamlit.app/?lang=en> |
| Français | <https://qrcode-barcode-scanner.streamlit.app/?lang=fr> |
| Deutsch | <https://qrcode-barcode-scanner.streamlit.app/?lang=de> |
| Español | <https://qrcode-barcode-scanner.streamlit.app/?lang=es> |
| Português (Brasil) | <https://qrcode-barcode-scanner.streamlit.app/?lang=pt-br> |
| Italiano | <https://qrcode-barcode-scanner.streamlit.app/?lang=it> |
| Bahasa Indonesia | <https://qrcode-barcode-scanner.streamlit.app/?lang=id> |
| 日本語 | <https://qrcode-barcode-scanner.streamlit.app/?lang=ja> |
| 한국어 | <https://qrcode-barcode-scanner.streamlit.app/?lang=ko> |
| 简体中文 | <https://qrcode-barcode-scanner.streamlit.app/?lang=zh-cn> |
| Русский | <https://qrcode-barcode-scanner.streamlit.app/?lang=ru> |
| العربية | <https://qrcode-barcode-scanner.streamlit.app/?lang=ar> |
| Afrikaans | <https://qrcode-barcode-scanner.streamlit.app/?lang=af> |
| Bahasa Melayu | <https://qrcode-barcode-scanner.streamlit.app/?lang=ms> |
| Català | <https://qrcode-barcode-scanner.streamlit.app/?lang=ca> |
| Čeština | <https://qrcode-barcode-scanner.streamlit.app/?lang=cs> |
| Dansk | <https://qrcode-barcode-scanner.streamlit.app/?lang=da> |
| Íslenska | <https://qrcode-barcode-scanner.streamlit.app/?lang=is> |
| Lietuvių | <https://qrcode-barcode-scanner.streamlit.app/?lang=lt> |
| Magyar | <https://qrcode-barcode-scanner.streamlit.app/?lang=hu> |
| Nederlands | <https://qrcode-barcode-scanner.streamlit.app/?lang=nl> |
| Norsk bokmål | <https://qrcode-barcode-scanner.streamlit.app/?lang=nb> |
| Polski | <https://qrcode-barcode-scanner.streamlit.app/?lang=pl> |
| Română | <https://qrcode-barcode-scanner.streamlit.app/?lang=ro> |
| Slovenčina | <https://qrcode-barcode-scanner.streamlit.app/?lang=sk> |
| Slovenščina | <https://qrcode-barcode-scanner.streamlit.app/?lang=sl> |
| Srpski | <https://qrcode-barcode-scanner.streamlit.app/?lang=sr> |
| Suomi | <https://qrcode-barcode-scanner.streamlit.app/?lang=fi> |
| Svenska | <https://qrcode-barcode-scanner.streamlit.app/?lang=sv> |
| Tiếng Việt | <https://qrcode-barcode-scanner.streamlit.app/?lang=vi> |
| Türkçe | <https://qrcode-barcode-scanner.streamlit.app/?lang=tr> |
| Ελληνικά | <https://qrcode-barcode-scanner.streamlit.app/?lang=el> |
| Български | <https://qrcode-barcode-scanner.streamlit.app/?lang=bg> |
| Українська | <https://qrcode-barcode-scanner.streamlit.app/?lang=uk> |
| עברית | <https://qrcode-barcode-scanner.streamlit.app/?lang=he> |
| हिन्दी | <https://qrcode-barcode-scanner.streamlit.app/?lang=hi> |
| தமிழ் | <https://qrcode-barcode-scanner.streamlit.app/?lang=ta> |
| ไทย | <https://qrcode-barcode-scanner.streamlit.app/?lang=th> |
| 繁體中文 | <https://qrcode-barcode-scanner.streamlit.app/?lang=zh-tw> |

Without `?lang=`, the page takes the language of your browser, and English when it does not speak it. The menu at the top right changes the language and writes it in the address, so the link you share opens in the same one.

Every language has its own parcel, concert poster, menu card and market table: pictures of its country, with its words, its products and its prices, and QR codes that open QR Code AI in that language. German, Spanish, French, Italian, Japanese and Portuguese also have their own museum panel. The other pictures are the same everywhere, and the page says in its language what each picture holds.

Arabic and Hebrew are mirrored: the page reads from right to left, while code, web addresses and the report keep their order from left to right.

## Run it on your machine

You need Python 3.11 or later. From the root of a clone of the repository:

```sh
python3 -m venv .venv
.venv/bin/python -m pip install -r examples/streamlit/requirements.txt
.venv/bin/streamlit run examples/streamlit/streamlit_app.py
```

Streamlit opens the app in your browser with the first picture already read: the QR code holds `https://qrc-ai.com/76xMa` and the Code 128 barcode holds `STOCK-4827`. Pick another picture, or **Upload an image** for your own.

The app uses the Python package [`qrcode-barcode-scanner`](https://pypi.org/project/qrcode-barcode-scanner/0.15.0/) 0.15.0 and Streamlit 1.67.0, pinned in [`requirements.txt`](requirements.txt).

<!-- qrcode-ai-readme-actions:v2 -->

This film scans one photo in Python, then a folder of ten photos with eleven codes, in a notebook and in 37 seconds: [watch it on YouTube](https://www.youtube.com/watch?v=-jW8lIWXmTo), with captions in 40 languages.

[![Film: three lit orange arrows, a concert poster with a QR code, and the words Scan codes in Python](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/python.jpg?v=99951e7ad783)](https://www.youtube.com/watch?v=-jW8lIWXmTo)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20run%20this%20Streamlit%20scanner%20app%20on%20my%20machine%20and%20change%20it%20for%20my%20own%20images%3F%20This%20is%20about%20Scan%20images%20in%20a%20Streamlit%20app%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20A%20small%20Streamlit%20app%20that%20reads%20every%20QR%20code%20and%20barcode%20in%20an%20image.%20Take%20the%20sample%20or%20upload%20a%20picture%2C%20and%20the%20app%20lists%20each%20code%20beside%20the%20image%2C%20outlines%20it%20where%20the%20engine%20measured%20it%2C%20and%20shows%20the%20full%20report.%20The%20image%20is%20read%20on%20the%20server%20that%20runs%20the%20app%2C%20in%20memory%2C%20and%20the%20app%20stores%20nothing.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fexamples%2Fstreamlit%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20run%20this%20Streamlit%20scanner%20app%20on%20my%20machine%20and%20change%20it%20for%20my%20own%20images%3F%20This%20is%20about%20Scan%20images%20in%20a%20Streamlit%20app%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20A%20small%20Streamlit%20app%20that%20reads%20every%20QR%20code%20and%20barcode%20in%20an%20image.%20Take%20the%20sample%20or%20upload%20a%20picture%2C%20and%20the%20app%20lists%20each%20code%20beside%20the%20image%2C%20outlines%20it%20where%20the%20engine%20measured%20it%2C%20and%20shows%20the%20full%20report.%20The%20image%20is%20read%20on%20the%20server%20that%20runs%20the%20app%2C%20in%20memory%2C%20and%20the%20app%20stores%20nothing.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fexamples%2Fstreamlit%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20run%20this%20Streamlit%20scanner%20app%20on%20my%20machine%20and%20change%20it%20for%20my%20own%20images%3F%20This%20is%20about%20Scan%20images%20in%20a%20Streamlit%20app%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20A%20small%20Streamlit%20app%20that%20reads%20every%20QR%20code%20and%20barcode%20in%20an%20image.%20Take%20the%20sample%20or%20upload%20a%20picture%2C%20and%20the%20app%20lists%20each%20code%20beside%20the%20image%2C%20outlines%20it%20where%20the%20engine%20measured%20it%2C%20and%20shows%20the%20full%20report.%20The%20image%20is%20read%20on%20the%20server%20that%20runs%20the%20app%2C%20in%20memory%2C%20and%20the%20app%20stores%20nothing.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fexamples%2Fstreamlit%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20run%20this%20Streamlit%20scanner%20app%20on%20my%20machine%20and%20change%20it%20for%20my%20own%20images%3F%20This%20is%20about%20Scan%20images%20in%20a%20Streamlit%20app%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20A%20small%20Streamlit%20app%20that%20reads%20every%20QR%20code%20and%20barcode%20in%20an%20image.%20Take%20the%20sample%20or%20upload%20a%20picture%2C%20and%20the%20app%20lists%20each%20code%20beside%20the%20image%2C%20outlines%20it%20where%20the%20engine%20measured%20it%2C%20and%20shows%20the%20full%20report.%20The%20image%20is%20read%20on%20the%20server%20that%20runs%20the%20app%2C%20in%20memory%2C%20and%20the%20app%20stores%20nothing.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fexamples%2Fstreamlit%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I run this Streamlit scanner app on my machine and change it for my own images? This is about Scan images in a Streamlit app, part of the open-source QR Code & Barcode Scanner by QR Code AI. Provided README context (verify against the sources): A small Streamlit app that reads every QR code and barcode in an image. Take the sample or upload a picture, and the app lists each code beside the image, outlines it where the engine measured it, and shows the full report. The image is read on the server that runs the app, in memory, and the app stores nothing. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/examples/streamlit/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/sdk/python https://qrcode-ai.com/en-US/barcode-scanner/sdk/python https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Scan with a camera, or make a code to test

To scan with a camera, open the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner). On a phone, take the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app).

To test with a value you know, make a [QR code for a link](https://qrcode-ai.com/en-US/qr-code-generator/link) or a [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128), upload its image and compare the text, leading zeros included. The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) also makes codes for Wi-Fi, contacts and files, and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) makes EAN and UPC.

To add this scan to your own Python program, follow the [QR code scanner Python guide](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/python) or the [barcode scanner Python guide](https://qrcode-ai.com/en-US/barcode-scanner/sdk/python).

## What it does with an image

- An uploaded image goes to the server that runs the app. The engine reads it in memory, and the
  app writes it nowhere. On your own machine, it does not leave your machine.
- It takes PNG, JPEG, WebP and GIF files up to 8 MB, 4,096 pixels per side and 16 million pixels.
  A larger image is refused with the engine's `QRS-` code.
- The scan of an uploaded image stops after 10 seconds, and the app says so when it does. **Scan
  options** changes that limit and the profile: `fast`, `frame` or `full`.
- Decoded text is shown as text. The app never opens a link found in a code.

## Change it

| File | What it holds |
| --- | --- |
| [`streamlit_app.py`](streamlit_app.py) | The page |
| [`scan_view.py`](scan_view.py) | The scan with its limits, the samples, the decoded fields and the marked image. It does not import Streamlit, so you can reuse it. |
| [`texts/`](texts/) | Every word of the page and its links, one file for each language, with the same keys |
| [`front-pages.json`](front-pages.json) | The front page of the repository in each language, its list of formats, its questions and its guide, written by `examples/build-demos.py` |
| [`page_content.py`](page_content.py) | The list of languages, the pictures under the scanner and the assistants of Ask AI |
| [`.streamlit/config.toml`](.streamlit/config.toml) | The light and dark colours, the 8 MB upload limit, and no usage statistics on your own machine |

To change a sentence, edit it in each file of `texts/`.

To add a language:

1. Copy `texts/en.json` under the name of the language, such as `da.json`, and translate it. `found` holds one sentence for each plural form of the language: `one` and `other` in English, up to five in Arabic. `plural` in `page_content.py` chooses between them.
2. In `page_content.py`, add its name to `LANGUAGES` and its banner to `BANNERS`, in the order of the names in the repository's README. [build.py](../../docs/assets/readme/heroes/build.py) draws the banner of a language, and `hero` takes the first 12 characters of the SHA-256 of its light and dark files. A language written from right to left also goes in `RIGHT_TO_LEFT`.
3. When it has its own parcel, concert poster, menu card and market table, put them in `docs/assets/scenes/da/`, add the language to `PHOTOS` in `scan_view.py` and describe them under `samples` in its texts. Until then, it shows the English ones.

The tests name each text that is missing, unused or still in English, and each link that leads to another language.

The tests drive the page as a visitor would, in every language, and share the cores of the machine:

```sh
.venv/bin/python -m pip install -r examples/streamlit/tests/requirements.txt
.venv/bin/python -m pytest examples/streamlit/tests
```

## Put your own copy online

[Streamlit Community Cloud](https://share.streamlit.io/) runs an app from a public GitHub repository. Fork this one, click **Create app**, choose your fork and give the file path `examples/streamlit/streamlit_app.py`. Under **Advanced settings**, choose Python 3.12.

There, images are read on Streamlit's servers in the United States, and Streamlit records usage statistics. Its [terms of use](https://streamlit.io/terms-of-use) limit the personal data an app may process, and codes on tickets or contact cards hold such data. For a public page, set `QRSCAN_SAMPLE_ONLY = "1"` in **Secrets**: the page then shows its samples and takes no upload.

## How it works

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/how-python-dark.gif?v=f7e56ad9535b">
    <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/how-python-light.gif?v=1d6793cb6fc4" alt="How the Python package works, in three steps: install the package, pass an image or a camera frame to the engine inside your process, and read the report" width="100%">
  </picture>
</p>

The app passes the image's bytes to the engine, which runs in the app's Python process on the server, and draws the marks from the report.

## What it returns

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#examples">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-dark.png?v=f17e7cda09dd">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-light.png?v=8f49f18f6114" alt="A QR code and Code 128 decoded from the same image, each outlined where the engine measured it" width="100%">
    </picture>
  </a>
</p>

The picture is a recorded scan of the first sample, a parcel whose label holds a QR code and a Code 128 barcode.
Both come back in one report, each with its format, its exact text and the place where the engine
measured it: `https://qrc-ai.com/76xMa` and `STOCK-4827`.

The app shows:

- one card for each code, with its number, its format, the kind of its content and its exact text. A Wi-Fi code and a GS1 code also show their decoded fields. Above eight codes, a table takes the place of the cards;
- the image with each code marked where the engine measured it, under the same number;
- the Python code of the same scan, ready to copy;
- the engine's full report, which you can download as JSON.


The report itself is described field by field in the
[report reference](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.15.0/docs/api/report.mdx).
An empty list of detections means the image holds no code the engine could read. A refused file
is an error with a `QRS-` code instead, listed in the
[error codes](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.15.0/docs/api/errors.mdx).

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

The app reads what the engine reads, from PNG, JPEG, WebP and GIF files. Codes of different formats in one image come back in one report. The engine's
[supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats)
section states the known limits.

## The same engine in other runtimes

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

The Rust, Node.js, browser and Python packages hold the engine. The Go and PHP packages hold no decoder:
each one starts `qrscan` and hands you its report.

<sub>Language and platform names and logos belong to their owners. They identify a runtime or a destination and imply no endorsement.</sub>

## Licence

Project-authored example source is MIT; see [LICENSE](LICENSE). It installs the engine wheel `qrcode-barcode-scanner` 0.15.0 from PyPI. The published engine 0.15.0 ships under the MIT License and the Apache License 2.0 (`MIT AND Apache-2.0 AND ISC`), with the GS1 NOTICE; read the license packaged with the version you install and the [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md).

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**. The license of each component is stated in its own license files.

<!-- qrscan-source-license:v1 -->

## Source license

Project-authored scanner code and documentation in this checkout are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute this source in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version. A pinned engine, adapter or bundle may therefore have different terms from this working source. Read its packaged license and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) before reuse. The source change does not replace an archive or publish a new version.

<!-- /qrscan-source-license:v1 -->
