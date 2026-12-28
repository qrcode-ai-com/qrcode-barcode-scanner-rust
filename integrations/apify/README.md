<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-apify-dark.gif?v=e70e89077a88">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-apify-light.gif?v=94d98dea3ba5" alt="QR Code &amp; Barcode Scanner for Apify: the Apify logo, the input form of the Actor, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner for Apify

An Apify Actor that reads the QR codes and barcodes in a batch of images. Give it image URLs or upload the files, and each image becomes one dataset item with its decoded texts, or with the reason it could not be read. The open-source engine runs inside the Actor's container: the images go to no other service.

The [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and the [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) are QR Code AI's scanning pages in the browser. This Actor follows the same route as the [QR code scanner Apify guide](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/apify) and the [barcode scanner Apify guide](https://qrcode-ai.com/en-US/barcode-scanner/integrations/apify). If a page is not online yet, this README is the reference.

To make test images with known values, use the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator). Keep each encoded text beside its image, then compare it with the `texts` of the matching dataset item.

For a handful of labels in front of you, a phone is enough: the free [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) and [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) read them without a run.

## Status

[Run QR Code & Barcode Scanner on Apify](https://apify.com/qrcode-ai-com/qrcode-barcode-scanner).
Build 0.1.5, public since 26 December 2026, runs engine 0.15.0. Build 0.1.2, on engine 0.14.0,
was tested on 21 December 2026: Fast, Frame and Full each returned three rows and five codes on Apify. The Orbit URL and its private upload each returned a QR link and
a Code 128 value. The Miro URL returned the mobile app link. See [STORE.md](STORE.md)
for examples and [LISTING.md](LISTING.md) for the release checklist.

## Run it

[![Orbit pass and parcel read on Apify](https://cdn.jsdelivr.net/gh/qrcode-ai-com/.github@9c2c45c33c02a488ea424c4e434103e9e777a344/profile/assets/apify-qr-barcode-scan.gif)](https://cdn.jsdelivr.net/gh/qrcode-ai-com/.github@9c2c45c33c02a488ea424c4e434103e9e777a344/profile/assets/orbit-labels.jpg)

Scan the badge for the [QR workflow](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/apify) and the parcel for `STOCK-4827`.
Add the [café picture](https://cdn.jsdelivr.net/gh/qrcode-ai-com/.github@9c2c45c33c02a488ea424c4e434103e9e777a344/profile/assets/apify-miro-mobile.jpg) to check the [QR Code AI mobile scanner](https://qrcode-ai.com/en-US/qr-code-scanner/app).

Open the Actor, keep the example or add your own images, and start the run.
For an API call, pass a JSON object like this one.

```json
{
  "imageUrls": ["https://cdn.jsdelivr.net/gh/qrcode-ai-com/.github@9c2c45c33c02a488ea424c4e434103e9e777a344/profile/assets/orbit-labels.jpg"],
  "profile": "fast",
  "budgetMs": 0
}
```

- `imageUrls`: public http or https addresses of PNG, JPEG, WebP or GIF images.
- `imageFiles`: images you upload in the input form. Console keeps each one in a key-value store
  of your account and passes its address.
- `imageStores`: select the stores containing private uploads in **Private image stores**. A run can read every record in each selected store. Use a dedicated store. Inspect each output row for access errors even when the run succeeds.
- `profile`: `fast` (the default) suits uploads and gives a reduced quality score. `frame` gives
  no score. `full` searches deepest and gives the full score; artistic QR codes from a generator
  need it.
- `budgetMs`: a time limit per image, from 0 to 60,000 milliseconds. `0`, the default, means no
  limit.

The run fails only when its input cannot be used, for instance with no image at all. An image
that cannot be fetched or read becomes an item with `ok: false` and its error, and the run goes
on. The run's status message counts the images, the codes found and the images not read.

To run it on your machine, you need Python 3.12:

```sh
cd integrations/apify
python3 -m venv .venv
.venv/bin/python -m pip install -r requirements.txt
mkdir -p storage/key_value_stores/default
echo '{"imageUrls": ["https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg"]}' > storage/key_value_stores/default/INPUT.json
.venv/bin/python -m qrscan_actor
```

The items land in `storage/datasets/default/`. With the Apify command line installed, `apify run`
does the same and `apify push` builds the Actor on the platform.

<!-- qrcode-ai-readme-actions:v2 -->

The Actor runs the same engine as the `qrscan` command. This film shows that command on Linux, reading a photo with five codes. It lasts 32 seconds: [watch it on YouTube](https://www.youtube.com/watch?v=xjEwnzV0dQE), with captions in 40 languages.

[![Film: qrscan reads the QR code, the two barcodes, the Data Matrix and the Aztec code of a market table with one command](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/qrscan.jpg?v=e34ad55f0ae9)](https://www.youtube.com/watch?v=xjEwnzV0dQE)

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20scan%20a%20batch%20of%20image%20URLs%20for%20QR%20codes%20and%20barcodes%20on%20Apify%20and%20export%20the%20results%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Apify%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20An%20Apify%20Actor%20that%20reads%20the%20QR%20codes%20and%20barcodes%20in%20a%20batch%20of%20images.%20Give%20it%20image%20URLs%20or%20upload%20the%20files%2C%20and%20each%20image%20becomes%20one%20dataset%20item%20with%20its%20decoded%20texts%2C%20or%20with%20the%20reason%20it%20could%20not%20be%20read.%20The%20open-source%20engine%20runs%20inside%20the%20Actor%27s%20container%3A%20the%20images%20go%20to%20no%20other%20service.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fapify%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fapify%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fapify%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20scan%20a%20batch%20of%20image%20URLs%20for%20QR%20codes%20and%20barcodes%20on%20Apify%20and%20export%20the%20results%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Apify%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20An%20Apify%20Actor%20that%20reads%20the%20QR%20codes%20and%20barcodes%20in%20a%20batch%20of%20images.%20Give%20it%20image%20URLs%20or%20upload%20the%20files%2C%20and%20each%20image%20becomes%20one%20dataset%20item%20with%20its%20decoded%20texts%2C%20or%20with%20the%20reason%20it%20could%20not%20be%20read.%20The%20open-source%20engine%20runs%20inside%20the%20Actor%27s%20container%3A%20the%20images%20go%20to%20no%20other%20service.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fapify%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fapify%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fapify%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20scan%20a%20batch%20of%20image%20URLs%20for%20QR%20codes%20and%20barcodes%20on%20Apify%20and%20export%20the%20results%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Apify%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20An%20Apify%20Actor%20that%20reads%20the%20QR%20codes%20and%20barcodes%20in%20a%20batch%20of%20images.%20Give%20it%20image%20URLs%20or%20upload%20the%20files%2C%20and%20each%20image%20becomes%20one%20dataset%20item%20with%20its%20decoded%20texts%2C%20or%20with%20the%20reason%20it%20could%20not%20be%20read.%20The%20open-source%20engine%20runs%20inside%20the%20Actor%27s%20container%3A%20the%20images%20go%20to%20no%20other%20service.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fapify%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fapify%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fapify%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20scan%20a%20batch%20of%20image%20URLs%20for%20QR%20codes%20and%20barcodes%20on%20Apify%20and%20export%20the%20results%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Apify%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20An%20Apify%20Actor%20that%20reads%20the%20QR%20codes%20and%20barcodes%20in%20a%20batch%20of%20images.%20Give%20it%20image%20URLs%20or%20upload%20the%20files%2C%20and%20each%20image%20becomes%20one%20dataset%20item%20with%20its%20decoded%20texts%2C%20or%20with%20the%20reason%20it%20could%20not%20be%20read.%20The%20open-source%20engine%20runs%20inside%20the%20Actor%27s%20container%3A%20the%20images%20go%20to%20no%20other%20service.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fapify%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fapify%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fapify%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I scan a batch of image URLs for QR codes and barcodes on Apify and export the results? This is about QR Code & Barcode Scanner for Apify, open source and published by QR Code AI. Provided README context (verify against the sources): An Apify Actor that reads the QR codes and barcodes in a batch of images. Give it image URLs or upload the files, and each image becomes one dataset item with its decoded texts, or with the reason it could not be read. The open-source engine runs inside the Actor's container: the images go to no other service. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/apify/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/integrations/apify https://qrcode-ai.com/en-US/barcode-scanner/integrations/apify https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Start from a ready-made task

Each task holds its sample pictures and its settings. Open one, run it as it is, then put your own images in it.

| Task | Sample |
| --- | --- |
| [Scan a QR code from an image or a list of image URLs](https://apify.com/qrcode-ai-com/qrcode-barcode-scanner/examples/scan-qr-code-from-image) | QR codes of a café card, a concert poster and a museum sign |
| [Read EAN and UPC barcodes from product images](https://apify.com/qrcode-ai-com/qrcode-barcode-scanner/examples/read-barcode-from-image) | EAN-13 of a drink and UPC-A of a gift card |
| [Data Matrix scanner for photos of small labels](https://apify.com/qrcode-ai-com/qrcode-barcode-scanner/examples/data-matrix-scanner) | Data Matrix of a skincare box and a notebook label |
| [Read Aztec codes on tickets and boarding passes](https://apify.com/qrcode-ai-com/qrcode-barcode-scanner/examples/aztec-code-reader) | Aztec code of a boarding pass, and a market receipt |
| [Batch barcode scanner for carton and stock labels](https://apify.com/qrcode-ai-com/qrcode-barcode-scanner/examples/batch-barcode-scanner) | GS1-128 of a carton, and a box with two codes |

In your language: [Scanner un QR code sur une photo ou une image](https://apify.com/qrcode-ai-com/qrcode-barcode-scanner/examples/scanner-qr-code-photo) · [QR-Code von einem Bild scannen und auslesen](https://apify.com/qrcode-ai-com/qrcode-barcode-scanner/examples/qr-code-von-bild-scannen) · [Leer un código QR de una imagen](https://apify.com/qrcode-ai-com/qrcode-barcode-scanner/examples/leer-qr-de-imagen) · [Ler QR Code de imagem](https://apify.com/qrcode-ai-com/qrcode-barcode-scanner/examples/ler-qr-code-de-imagem) · [画像からQRコードを読み取る](https://apify.com/qrcode-ai-com/qrcode-barcode-scanner/examples/qr-code-image-yomitori)

## Limits

- Up to 8 MiB per image, refused before the whole file is downloaded. A download has 30 seconds
  and follows at most five redirects. Only http and https addresses are fetched.
- Up to 4,096 pixels per side and 16 million pixels per image. A larger image becomes an item with
  the engine's `QRS-` code.
- Images are read one after the other. The Actor asks for 512 MB of memory by default.
- It stores the images nowhere: only the dataset items are kept, under your account's storage
  retention. It never opens what a code points to.

## Develop

The tests run the Actor as its image does, `python -m qrscan_actor`, against a fresh local storage
and a local web server. One test calls `main()` in the test process:

```sh
python -m venv .venv
.venv/bin/python -m pip install -r requirements.txt -r tests/requirements.txt
.venv/bin/python -m pytest
```

They scan the sample by URL and from an uploaded file in the three profiles. One batch mixes a
good image, a missing one, a file that is not an image, a refused address, two oversized files, an
oversized image, a blank image and a second code: each gets its own item, in order. They also
check that unusable input fails the run, that the input and dataset schemas match the code, that
the Store page follows Apify's README guidance, and that the engine notices are the copies of
v0.16.0. The workflow `integration-python-hosts` of the engine repository runs them.

The workflow `integration-apify` builds the image from the `Dockerfile` and runs it as the platform
starts an Actor, with a local storage holding the run's input:

```sh
docker build -t qrscan-apify integrations/apify
python3 integrations/apify/tests/image_consumer.py --image qrscan-apify \
  --fixture fixtures/symbology/mixed-code128-qr.png --reports /tmp/apify-reports --work /tmp/apify-runs \
  --prefill integrations/apify/.actor/input_schema.json
```

It reads the sample, served from the runner, in the three profiles, then runs the input schema's
prefill the way the Store's daily test does: the run must succeed with a non-empty dataset in
under five minutes. On a Mac with Docker Desktop, add `--network bridge --url-host
host.docker.internal`. The workflow also validates the definition files with Apify's CLI
(`apify validate-schema`) and against the schemas Apify publishes. The Orbit and Miro pictures also ran together on Apify. The output held three readings in two rows.

## How it works

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/how-python-dark.gif?v=f7e56ad9535b">
    <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/how-python-light.gif?v=1d6793cb6fc4" alt="How the Python package works, in three steps: install the package, pass an image or a camera frame to the engine inside your process, and read the report" width="100%">
  </picture>
</p>

The Actor fetches each image, from its URL or from the key-value store that holds the upload, and passes its bytes to the engine inside the Actor's Python process. Each image gives one report and one dataset item.

## What it returns

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#examples">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-dark.png?v=f17e7cda09dd">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-light.png?v=8f49f18f6114" alt="A QR code and Code 128 decoded from the same image, each outlined where the engine measured it" width="100%">
    </picture>
  </a>
</p>

The picture is a recorded scan of a parcel that holds the same two codes as the original test fixture, a QR code and a Code 128 barcode.
Both come back in one report, each with its format, its exact text and the place where the engine
measured it: `https://qrc-ai.com/76xMa` and `STOCK-4827`.

Each dataset item holds `source`, `input` (the field it came from), `ok`, `count`, `texts`, `codes` (each code's format and text), `complete`, `error` and `report`, the engine's full report. `complete` is false when the time budget cut the scan or the image was not read. The dataset's overview table shows the image, the texts and the error.

The report itself is described field by field in the
[report reference](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/docs/api/report.mdx).
An empty list of detections means the image holds no code the engine could read. A refused file
is an error with a `QRS-` code instead, listed in the
[error codes](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/docs/api/errors.mdx).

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

The Actor reads what the engine reads, from PNG, JPEG, WebP and GIF files. Codes of different formats in one image come back in one report. The engine's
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

Project-authored Actor source is MIT; see [LICENSE](LICENSE). The Actor's image installs the engine wheel `qrcode-barcode-scanner` 0.16.0 from PyPI. Engine 0.16.0 is published under `MIT AND Apache-2.0 AND ISC`: MIT for its project-authored source, Apache-2.0 for the GS1 Barcode Syntax Dictionary it holds, the code generated or rewritten from it and its reader parts derived from rxing. Its search for QR Code grids derives from rqrr and quirc, whose MIT and ISC notices are in `THIRD-PARTY.md`. Its wheel ships the MIT `LICENSE`, the Apache-2.0 text `LICENSE-APACHE-2.0` and the GS1 `NOTICE`; the image carries them again, with `THIRD-PARTY.md`, in `licenses/engine-0.16.0/`, and its label is `MIT AND Apache-2.0 AND ISC`. Earlier preparations of this Actor installed the MIT engine 0.12.3, then the MIT engine 0.12.0, and before it engine 0.11.0, which keeps the license it shipped with, AGPL-3.0-or-later. Read the license packaged with the version you install and the [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md); [LICENSE-NOTES.md](LICENSE-NOTES.md) lists each part of the image, its license and its source.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**. The license of each component is stated in its own license files.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
