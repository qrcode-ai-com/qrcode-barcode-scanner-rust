<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-dark.jpg?v=c7f0a8f02ed0">
    <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-light.jpg?v=49a6a7bb0f1f" alt="A market table seen from above and the five codes the scanner read in it: a QR code on a pesto tag, a Data Matrix on a basil card, an Aztec code and a Code 128 on a receipt, and an EAN-13 on a lime sticker" width="100%">
  </picture>
</p>

# QR Code & Barcode Scanner HTTP service

Send an image to `POST /scan` and get back its QR codes and barcodes as JSON: the format, the exact text and the position of each code. The service is one small container that you run on your own server. Images are scanned in memory and never stored, and the service makes no outbound request.

## Start it

```sh
docker run --rm --read-only --cap-drop ALL --security-opt no-new-privileges \
  --publish 127.0.0.1:8080:8080 ghcr.io/qrcode-ai-com/qrcode-barcode-scanner-http:0.1.11
```

The image is public on the [GitHub Container Registry](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner-http) for Linux AMD64 and ARM64. It runs as an unprivileged user, writes no file and needs no database, no disk and no secret. There is no `latest` tag: name the version you deploy, or pin its exact bytes with `ghcr.io/qrcode-ai-com/qrcode-barcode-scanner-http@sha256:0756a11a610005a2a9e38d59e1c251933bdc8f338f6b625da0dfd00595efdfe5`, the index of 0.1.11.

## Scan your first image

Download the picture above, a market table with five codes on its labels, and send it:

```sh
curl -fsSL -o market.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg
curl --data-binary @market.jpg -H 'content-type: image/jpeg' 'http://localhost:8080/scan?mode=full' \
  | jq -ac '.detections[] | [.symbology, .content.text]'
```

All five come back in one answer:

```text
["qr_code","https://qrcode-ai.com"]
["data_matrix","CRATE-07"]
["aztec","PAID 14.50"]
["ean13","2400612002405"]
["code128","48120612"]
```

[`jq`](https://jqlang.org/download/), a separate program, only shortens the answer here. A stranger may have written the text of a code, and `jq -a` keeps it from changing your terminal. The full report also gives the position of each code, a scannability score for the QR code, hints, and the time each step took. The [report reference](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/api/report.mdx) describes every field.

A web form works too: `curl -F mode=full -F image=@market.jpg http://localhost:8080/scan`. Open `http://localhost:8080` in a browser to choose an image by hand.

<p align="center">
  <img src="media/upload-page.webp" alt="The upload page of the QR code and barcode scan service, laid over the picture it is about to scan: a gig poster with a QR code. The file is chosen, the full mode is selected, and a Scan button sends it" width="100%">
</p>

Before you deploy anything, try the same engine in your browser with the [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or the [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner). If you prefer a command in a container job to a running server, read the [QR code scanner Docker guide](https://qrcode-ai.com/en-US/qr-code-scanner/docker) and the [barcode scanner Docker guide](https://qrcode-ai.com/en-US/barcode-scanner/docker).

<!-- qrcode-ai-readme-actions:v2 -->

This film starts the container with one command, fills a table with eight photos of arrivals and names six invoices by their code, in 37 seconds: [watch it on YouTube](https://www.youtube.com/watch?v=OU9zu_WBAfg), with captions in 40 languages.

[![Film: a photo of a crate of pomegranates goes into a brass slot, CRATE-0427 comes out, and the words Photo in, Text out](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/http.jpg?v=f5250a994866)](https://www.youtube.com/watch?v=OU9zu_WBAfg)

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20host%20this%20scan%20service%20myself%20and%20send%20it%20an%20image%20over%20HTTP%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20HTTP%20service%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Send%20an%20image%20to%20POST%20%2Fscan%20and%20get%20back%20its%20QR%20codes%20and%20barcodes%20as%20JSON%3A%20the%20format%2C%20the%20exact%20text%20and%20the%20position%20of%20each%20code.%20The%20service%20is%20one%20small%20container%20that%20you%20run%20on%20your%20own%20server.%20Images%20are%20scanned%20in%20memory%20and%20never%20stored%2C%20and%20the%20service%20makes%20no%20outbound%20request.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fhttp%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20host%20this%20scan%20service%20myself%20and%20send%20it%20an%20image%20over%20HTTP%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20HTTP%20service%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Send%20an%20image%20to%20POST%20%2Fscan%20and%20get%20back%20its%20QR%20codes%20and%20barcodes%20as%20JSON%3A%20the%20format%2C%20the%20exact%20text%20and%20the%20position%20of%20each%20code.%20The%20service%20is%20one%20small%20container%20that%20you%20run%20on%20your%20own%20server.%20Images%20are%20scanned%20in%20memory%20and%20never%20stored%2C%20and%20the%20service%20makes%20no%20outbound%20request.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fhttp%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20host%20this%20scan%20service%20myself%20and%20send%20it%20an%20image%20over%20HTTP%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20HTTP%20service%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Send%20an%20image%20to%20POST%20%2Fscan%20and%20get%20back%20its%20QR%20codes%20and%20barcodes%20as%20JSON%3A%20the%20format%2C%20the%20exact%20text%20and%20the%20position%20of%20each%20code.%20The%20service%20is%20one%20small%20container%20that%20you%20run%20on%20your%20own%20server.%20Images%20are%20scanned%20in%20memory%20and%20never%20stored%2C%20and%20the%20service%20makes%20no%20outbound%20request.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fhttp%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20host%20this%20scan%20service%20myself%20and%20send%20it%20an%20image%20over%20HTTP%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20HTTP%20service%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Send%20an%20image%20to%20POST%20%2Fscan%20and%20get%20back%20its%20QR%20codes%20and%20barcodes%20as%20JSON%3A%20the%20format%2C%20the%20exact%20text%20and%20the%20position%20of%20each%20code.%20The%20service%20is%20one%20small%20container%20that%20you%20run%20on%20your%20own%20server.%20Images%20are%20scanned%20in%20memory%20and%20never%20stored%2C%20and%20the%20service%20makes%20no%20outbound%20request.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fhttp%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I host this scan service myself and send it an image over HTTP? This is about QR Code & Barcode Scanner HTTP service, open source and published by QR Code AI. Provided README context (verify against the sources): Send an image to POST /scan and get back its QR codes and barcodes as JSON: the format, the exact text and the position of each code. The service is one small container that you run on your own server. Images are scanned in memory and never stored, and the service makes no outbound request. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/http/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/docker https://qrcode-ai.com/en-US/barcode-scanner/docker https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Choose a mode

| `mode` | Use it for | Time budget |
| --- | --- | --- |
| `fast` (default) | an uploaded photo, with a quick QR score | 800 ms |
| `frame` | one camera frame among many, with no score | 80 ms |
| `full` | a difficult image, or the full QR score | 4000 ms |

When a budget stops a scan early, the report says so: `trace.budget_exhausted` is `true`. A scan of the small test label in this repository takes 490 to 650 ms on a whole CPU of a CI runner, and about twice as long on half a CPU. A large photograph takes longer. On a small or busy server, set `QRSCAN_HTTP_BUDGET_SCALE` to give each mode more time.

## Routes and answers

| Request | Answer |
| --- | --- |
| `POST /scan` | `200` and the report. An image with no code is a `200` too, with an empty `detections` list |
| `GET /healthz` | `200` once the engine is loaded, with the service and engine versions |
| `GET /` | the modes, limits and source of the service as JSON, or the upload page in a browser |

Each scan answer names its mode in the `X-Scan-Mode` header. A refusal is a JSON body `{"error":{"code":…,"message":…}}`:

| Status | Code | When |
| --- | --- | --- |
| 400 | `QRSHTTP_MODE`, `QRSHTTP_NO_IMAGE`, `QRSHTTP_MULTIPART`, `QRSHTTP_TARGET` | an unknown mode, no image or an empty one, a form that cannot be read, a request target that is not a path |
| 404, 405 | `QRSHTTP_NOT_FOUND`, `QRSHTTP_METHOD` | another path, or another method than the table above |
| 413 | `QRSHTTP_INPUT_LIMIT` | an image over the size limit |
| 415 | `QRSHTTP_MEDIA_TYPE` | a body that is neither `image/*`, `application/octet-stream` nor `multipart/form-data` |
| 422 | `QRS-001`, `QRS-002`, `QRS-003` | bytes that are not an image, or an image with too many pixels |
| 503 | `QRSHTTP_BUSY` | every scan or upload slot is taken; retry after the `Retry-After` delay |

A client that sends `Expect: 100-continue` learns of a 413 or a 503 before it sends the image.

## Settings

| Variable | Default | What it sets |
| --- | --- | --- |
| `PORT` | `8080` | the TCP port; most deploy hosts set it |
| `HOST` | every address | the address to listen on |
| `QRSCAN_HTTP_MAX_INPUT_BYTES` | `8388608` (8 MiB) | the largest image |
| `QRSCAN_HTTP_MAX_DIMENSION` | `4096` | the largest width or height, in pixels |
| `QRSCAN_HTTP_MAX_PIXELS` | `16000000` | the largest image area |
| `QRSCAN_HTTP_MAX_CONCURRENT` | `2` | scans that run at once; twice as many uploads may arrive at once |
| `QRSCAN_HTTP_BUDGET_SCALE` | `1` | a whole number from 1 to 20 that multiplies each mode's time budget |

A setting can lower a limit, never raise it: a larger value stops the service at start with a message. A request must arrive within 30 seconds, and a slow upload does not hold a scan slot.

## Protect it

- **Put your own access control in front of it.** The service has no account and no key: anyone who can reach it can use it. Keep it on a private network or behind a gateway.
- **Treat decoded text as untrusted.** A QR code can hold a link to a harmful site, or instructions aimed at a program. The service never opens a link it reads.
- **Nothing is kept.** The log has one line per request, with the method, the path, the status and the duration. It holds no query, no image and no decoded text.

## Deploy it on a host

A host that builds a Dockerfile from a Git repository can run [qrcode-ai-com/qrcode-barcode-scanner-http](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-http). The Dockerfile is at its root, the service listens on the `PORT` the host sets, and `GET /healthz` is its health check.

[![Deploy on Railway](https://railway.com/button.svg)](https://railway.com/new/template/iefzSa)

This button starts your own copy on Railway in about a minute.

| Host | What to use | Smallest plan that fits |
| --- | --- | --- |
| Render | `render.yaml`, a [Blueprint](https://render.com/docs/blueprint-spec) for one web service | `0.5c-512mb`, 7 USD a month prorated to the second. The free plan's 0.1 CPU is too slow: one scan takes 12 to 17 seconds |
| DigitalOcean App Platform | `.do/deploy.template.yaml`, an [app spec](https://docs.digitalocean.com/products/app-platform/reference/app-spec/) | `apps-s-1vcpu-0.5gb`, 5 USD a month |
| Railway | the [template](https://railway.com/deploy/iefzSa), which sets the port, the health check and the two variables | 1 vCPU and 0.5 GB, the size of the free plan: 5 USD of usage a month, no card |

Prices were read on 23 December 2026; check the host's own page. After a deployment, judge your copy from outside with Node.js 22 or later. It sends the test label in every mode, then each kind of bad request, and must end with `all 18 checks passed`:

```sh
git clone https://github.com/qrcode-ai-com/qrcode-barcode-scanner-http
cd qrcode-barcode-scanner-http
node test/consumer.mjs https://example.com test/fixtures/mixed-code128-qr.png
```

Put the address of your service in place of `https://example.com`.

## Run it without Docker

With Node.js 22 or later on Linux, macOS or Windows, from the same repository:

```sh
npm ci --omit=dev --ignore-scripts
node server.mjs
```

The one dependency is the scanner engine, `@qrcode-ai-com/qrcode-barcode-scanner` 0.16.0, with a native package for each platform. The lockfile pins each package by its sha512. To build the image yourself, run `docker build --tag qrscan-http .` at the root of that repository.

## Test labels and phones

Make a label with a known value, scan it, and compare. The [Code 128 generator](https://qrcode-ai.com/en-US/barcode-generator/code-128) suits stock numbers such as `STOCK-4827`, and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) covers EAN, UPC and more. For a web address, use the [link QR code generator](https://qrcode-ai.com/en-US/qr-code-generator/link); the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) also makes codes for Wi-Fi, contacts and files.

People who read labels by hand do not need this service. The [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) and the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) decode on an iPhone or an Android phone, offline.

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
| --- | --- |
| QR | QR Code, Micro QR, rectangular Micro QR (rMQR) |
| Matrix and stacked | Data Matrix, Aztec, PDF417, MaxiCode |
| Retail | EAN-13, EAN-8, UPC-A, UPC-E |
| Other linear | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

Codes of different formats in one image come back in one report. The [supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats) section of the engine states the known limits.

To scan inside your own program instead of over HTTP, use the engine's packages for Rust, Node.js, the browser, Python, Go and PHP, listed in the [scanner repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust).

## Upgrade

Service 0.1.11 moves from the engine 0.15.0 to the scanner engine 0.16.0. An EAN-13 or UPC-A barcode now reads in a picture cut at its bars. A QR code on a bottle or a bag, or half in the shade, reads more often. The mode `full` also reads a QR code with a covered corner, and more small or blurred ones. `versions.pipeline` in the report is now 7, and `engines` says `qr_grid` where it said `rqrr`: a client that compares them has to accept the new values.

From 0.1.6 or earlier, move to 0.1.7 or later. On 21 December 2026, Trivy found three known vulnerabilities in the image 0.1.6 and none in 0.1.7: CVE-2026-143945 in Node.js 26.15.0 and CVE-2026-136270 in glibc, both high, and CVE-2026-146838 in glibc, medium. Since 0.1.7, an image with any known vulnerability is not published. The engine 0.14.0, which came with 0.1.7, changed the reports of some GS1 codes: an in-store number (a Restricted Circulation Number, such as a price-embedded EAN-13) carries `restricted_circulation` and no `digital_link`, such a number inside a GS1 element string is reported as an issue, and a GS1 Digital Link may separate its query with `;`. The engine's [changelog](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/CHANGELOG.md) lists every change.

Reports are additive. Read unknown fields and unknown formats leniently, and an engine update does not break your client.

## Source and license

The files of this folder are MIT. The image also holds the engine 0.16.0, under `MIT AND Apache-2.0 AND ISC`: its GS1 Barcode Syntax Dictionary and three reader parts derived from rxing keep their Apache-2.0 license, with their notices in `licenses/engine-0.16.0/`; its search for QR Code grids derives from rqrr and quirc, whose MIT and ISC notices are there too. Node.js and the base packages keep their own licenses. [LICENSE-NOTES.md](LICENSE-NOTES.md) lists every part and where its text is in the image.

Every answer names the source that served it, in the `X-Source-Code` header, at its exact commit. If you change the service and let others use it, point that link at your own source.

The repository [qrcode-barcode-scanner-http](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-http) is generated from the folder `distribution/http` of the [engine repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust), where issues and changes are welcome.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
