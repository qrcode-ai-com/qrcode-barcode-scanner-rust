<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-browser-dark.gif?v=839960ad32d4">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-browser-light.gif?v=a189da0eb57d" alt="QR Code &amp; Barcode Scanner for the browser: the JavaScript and TypeScript logo, the quick start in the page, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-gallery-dark.webp?v=1a9f5228ee10">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-gallery-light.webp?v=5c8aba9f7706" alt="Twelve QR codes and barcodes on everyday objects, each outlined where the scanner measured it, with its format and value: a poster, a parcel, a can, a boarding pass, a circuit board, a train ticket and more" width="100%">
    </picture>
  </a>
</p>

# Examples

Small projects you can run as they are. Each one installs a published package of the QR Code &
Barcode Scanner, at an exact version, and scans a sample image.

| Example | What it shows | Run it online |
| --- | --- | --- |
| [`web-vite`](web-vite/) | Scan images in the browser: a Vite page that runs the WebAssembly package in a worker. | [![Open in StackBlitz](https://developer.stackblitz.com/img/open_in_stackblitz.svg)](https://stackblitz.com/fork/github/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/demos-v0.14.1-r2/examples/web-vite?file=src/main.js&view=preview&title=QR%20code%20and%20barcode%20scanner) [GitHub Pages](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/) |
| [`codepen`](codepen/) | Scan images in a Pen: three files that load the WebAssembly package from jsDelivr, check its SHA-256 and run it in a worker. | [Open the Pen](https://codepen.io/editor/QR-CODE-AI/pen/01a2554d-d926-758a-bc4e-0a376ed5cd69) |
| [`notebooks`](notebooks/) | Scan images in Python: a Jupyter notebook that installs the PyPI package and checks each result. | [![Launch on Binder](https://mybinder.org/badge_logo.svg)](https://mybinder.org/v2/gh/qrcode-ai-com/qrcode-barcode-scanner-rust/demos-v0.14.1-r2?urlpath=doc/tree/examples/notebooks/scan-images.ipynb) [![Open In Colab](https://colab.research.google.com/assets/colab-badge.svg)](https://colab.research.google.com/github/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/demos-v0.14.1-r2/examples/notebooks/scan-images.ipynb) |
| [`streamlit`](streamlit/) | Scan images in a web app written in Python: a Streamlit page that lists each code, outlines it on the image and gives the JSON report. | [![Open in Streamlit](https://static.streamlit.io/badges/streamlit_badge_black_white.svg)](https://qrcode-barcode-scanner.streamlit.app) |
| [`kaggle`](kaggle/) | Scan images in a Kaggle notebook: the PyPI package installed, checked against the published wheels, run in three profiles and removed again. | Public [on Kaggle](https://www.kaggle.com/code/qrcodeai/qr-code-barcode-scanner-demo). [`LISTING.md`](kaggle/LISTING.md) lists the steps of an update. |

The StackBlitz, Binder and Colab links open the tag `demos-v0.14.1-r2`, whose examples install 0.14.1,
so they keep running the same files while `main` changes. StackBlitz and Binder need no account;
Colab runs the notebook for a signed-in Google account. The GitHub Pages page is the Vite example as
[`pages.yml`](../.github/workflows/pages.yml) publishes it from `main`, judged at its public
address after each deployment.

## Try your own codes

- **Read one now.** Open the [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or the
  [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) in your browser, or keep the
  [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) and the
  [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) on your phone, and compare
  their answer with the one of your program.
- **Make one to test with.** The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator)
  and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) export an image. Note
  the text you put in it: it is what your program must print.
- **Go further.** The guides to the [QR code scanner SDK](https://qrcode-ai.com/en-US/qr-code-scanner/sdk)
  and the [barcode scanner SDK](https://qrcode-ai.com/en-US/barcode-scanner/sdk) help you choose a
  package, and [QR Code AI](https://qrcode-ai.com/en-US) holds the rest.

Other examples live with the package they belong to:

- [Browser pages without a bundler](../crates/qrcode-ai-scanner-wasm/examples/README.md): scan an
  image or the camera from the installed package folder.
- [Command line](../README.md#command-line): scan a file with `qrscan`.

## Try your own codes

Read one now with the [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or the
[barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) in your browser, or with the
[QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) and the
[barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) on your phone. Your program
must give the same answer.

To make one, use the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the
[barcode generator](https://qrcode-ai.com/en-US/barcode-generator) and export an image. Note the
text you put in it: it is what your program must print.

The guides to the [QR code scanner SDK](https://qrcode-ai.com/en-US/qr-code-scanner/sdk) and the
[barcode scanner SDK](https://qrcode-ai.com/en-US/barcode-scanner/sdk) help you choose a package,
and [QR Code AI](https://qrcode-ai.com/en-US) has the tools for both kinds of code.

<!-- qrcode-ai-readme-actions:v2 -->

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=Which%20of%20these%20examples%20fits%20my%20project%2C%20and%20how%20do%20I%20run%20it%3F%20This%20is%20about%20Examples%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Small%20projects%20you%20can%20run%20as%20they%20are.%20Each%20one%20installs%20a%20published%20package%20of%20the%20QR%20Code%20%26%20Barcode%20Scanner%2C%20at%20an%20exact%20version%2C%20and%20scans%20a%20sample%20image.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fexamples%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=Which%20of%20these%20examples%20fits%20my%20project%2C%20and%20how%20do%20I%20run%20it%3F%20This%20is%20about%20Examples%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Small%20projects%20you%20can%20run%20as%20they%20are.%20Each%20one%20installs%20a%20published%20package%20of%20the%20QR%20Code%20%26%20Barcode%20Scanner%2C%20at%20an%20exact%20version%2C%20and%20scans%20a%20sample%20image.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fexamples%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=Which%20of%20these%20examples%20fits%20my%20project%2C%20and%20how%20do%20I%20run%20it%3F%20This%20is%20about%20Examples%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Small%20projects%20you%20can%20run%20as%20they%20are.%20Each%20one%20installs%20a%20published%20package%20of%20the%20QR%20Code%20%26%20Barcode%20Scanner%2C%20at%20an%20exact%20version%2C%20and%20scans%20a%20sample%20image.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fexamples%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=Which%20of%20these%20examples%20fits%20my%20project%2C%20and%20how%20do%20I%20run%20it%3F%20This%20is%20about%20Examples%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Small%20projects%20you%20can%20run%20as%20they%20are.%20Each%20one%20installs%20a%20published%20package%20of%20the%20QR%20Code%20%26%20Barcode%20Scanner%2C%20at%20an%20exact%20version%2C%20and%20scans%20a%20sample%20image.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fexamples%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
Which of these examples fits my project, and how do I run it? This is about Examples, part of the open-source QR Code & Barcode Scanner by QR Code AI. Provided README context (verify against the sources): Small projects you can run as they are. Each one installs a published package of the QR Code & Barcode Scanner, at an exact version, and scans a sample image. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/examples/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/sdk https://qrcode-ai.com/en-US/barcode-scanner/sdk https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Send a scan result to a webhook

Use the [webhook example](scan_webhook.py) with Python 3 and the
[scanner CLI](../crates/qrcode-ai-scanner-cli/README.md#other-ways-to-install-it). Run these commands
from the repository root. Start by previewing the event on your own machine:

```sh
qrscan --profile frame --budget-ms 0 docs/assets/scenes/parcel.jpg > report.json
python3 examples/scan_webhook.py < report.json
```

The label of the [parcel](../docs/assets/scenes/parcel.jpg) produces one QR and one Code 128
detection. The event includes each symbology, the scanner version and whether the scan exhausted
its time budget (`null` for older reports without this field). A report can contain zero
detections. Add `--include-values` to preview the decoded text, character set and base64 payload
bytes. The event omits the image and its file path.

To deliver the event, configure `QRSCAN_WEBHOOK_URL` in your environment with your
receiver's HTTPS URL, then run:

```sh
python3 examples/scan_webhook.py --send < report.json
```

This sends one JSON `POST`. A 2xx response confirms acceptance. Redirects and
unsuccessful responses stop delivery. To share the decoded values too, pass both
`--send` and `--include-values`. A decoded URL stays in the JSON body.
For n8n, use the production URL of an enabled Webhook node configured for POST.
Self-hosted scanners can use any compatible receiver.

Set `QRSCAN_WEBHOOK_SECRET` on the sender and receiver to enable signing. Compare
the `X-QRScan-Signature` header with `sha256=` followed by the lowercase hex
HMAC-SHA256 of the exact request body, using the UTF-8 bytes of the shared secret.
Use a constant-time comparison. The signed body includes a UUID in `id` and a Unix
timestamp in `created_at`, so a receiver can reject duplicate and stale deliveries.
Each invocation creates a new event.

To test the scanner and receiver together on loopback, run
`python3 examples/test_scan_webhook.py -v` with `qrscan` on your PATH.

## Update the examples for a release

1. Change the pinned version in each example, with its lockfile or hashes. Each example's README
   lists the places. In the same change, point the buttons of this file, of each example's README,
   of the main README and of `distribution/publisher/pages/index.html` at the new tag.
2. Merge, then cut the tag `demos-vX.Y.Z` on that commit at once: until it exists, the buttons
   open nothing. When the examples change and the
   version does not, add a revision to the tag of that version: `demos-vX.Y.Z-r2`, then `-r3`.
   Never move a tag: a link that someone kept must keep opening the same files.
3. Open each online link once, before a visitor does. The first time StackBlitz opens a revision
   it clones this whole repository, which took more than four minutes on 10 November 2026; later
   visits started in about half a minute. Binder builds one image per revision on each of its
   hosts, so the first visitor on a host waits for that build. Colab runs code only for a
   signed-in Google account: open the notebook there and choose **Runtime › Run all**.
4. Judge both from the tag with the
   [destination acceptance contract](../distribution/acceptance/README.md): the web page program
   for StackBlitz, the notebook session program for Binder. Colab has no program: read the
   three profiles and the links in the run you made by hand.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**. The license of each component is stated in its own license files.

<!-- qrscan-source-license:v1 -->

## Source license

Project-authored scanner code and documentation in this checkout are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute this source in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version. A pinned engine, adapter or bundle may therefore have different terms from this working source. Read its packaged license and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) before reuse. The source change does not replace an archive or publish a new version.

<!-- /qrscan-source-license:v1 -->
