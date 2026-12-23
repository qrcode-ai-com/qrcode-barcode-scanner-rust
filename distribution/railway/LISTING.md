# Railway template · owner kit

A Railway template deploys a preconfigured service into the user's own Railway project. Its
settings live in Railway's template composer, not in the repository: Railway's config as code
(`railway.json`, `railway.toml`) is deprecated, new services cannot opt into it, and Railway stops
reading those files on 1 December 2026 ([docs.railway.com/reference/config-as-code](https://docs.railway.com/reference/config-as-code),
read on 21 November 2026). Creating, publishing and maintaining the template need a signed-in
Railway workspace, so they are the owner's. This kit holds every value to type.

## What is ready

| Item | Value |
| --- | --- |
| Source repository | `https://github.com/qrcode-ai-com/qrcode-barcode-scanner-http`, branch `main`, generated from `distribution/http` by `scripts/stage-http-satellite.py`; `SOURCE.json` names the engine commit. It is staged again after each release of the service: `SOURCE.json` and `GET /healthz` name the version it holds. These values are for service 0.1.8 with the engine 0.14.1 |
| Template | `https://railway.com/deploy/iefzSa`, created on 22 December 2026 in the workspace `QR Code AI`. Anyone with the link can deploy it, signed-out visitors see its page, and the overview below is saved in it. It is not in the marketplace, by the owner's choice: **Publish to marketplace** asks for a commitment to maintain it and to support the people who deploy it. A template that is public by its link only carries `noindex`: search engines do not show it |
| First deployment | 22 December 2026, from that link into a new project: online in 27 seconds, then `consumer: all 18 checks passed` with revision `31cfa201275e104edf97aea0eb7379bdbbe7794b`. The deployment was removed after the test and its address answers 404 |
| Build | the `Dockerfile` at the root ("Railway will always build with a Dockerfile if it finds one"): Node.js 26 on Chainguard's `cgr.dev/chainguard/node` (Wolfi, glibc), its multi-platform index pinned by digest, the engine `@qrcode-ai-com/qrcode-barcode-scanner@0.14.1` from the lockfile's sha512, user `1000:1000` |
| Port | Railway injects `PORT`; the service listens on it, on every address |
| Health check | `GET /healthz`, `200 {"status":"ok","service":"0.1.8","engine":"0.14.1"}` |
| Checked in the engine | `http-service.yml`, job `hosts`, entry `railway`: the judged image run with a `PORT` that is not the default one, `QRSCAN_HTTP_MAX_CONCURRENT=1`, `QRSCAN_HTTP_BUDGET_SCALE=2`, 1 vCPU and 512 MB, judged by `test/consumer.mjs` (mixed QR code and Code 128 in fast, frame and full, exact payloads, every refusal); and no `railway.json` or `railway.toml` in the staged tree |
| Icon | `integrations/vscode/images/icon.png` in the engine repository: 512 by 512 pixels, transparent corners, sha256 `97469c90140c94dc621d3cbfc0df4d0841b35648b2fe77044fecd214a7465af1`. Railway asks for a 1:1 icon with a transparent background |
| License | the image is `MIT AND Apache-2.0`: the service is MIT, and the engine 0.14.1 is `MIT AND Apache-2.0`, its GS1 Barcode Syntax Dictionary and two reader parts derived from rxing keeping their Apache-2.0 license and notices, in `licenses/engine-0.14.1/`; Node.js and the Wolfi packages of the base keep their own licenses. Every answer names its source in `X-Source-Code`. Service 0.1.0 ran the engine 0.11.0, which keeps its AGPL-3.0-or-later license |

## Composer values

**Workspace settings, Templates, New Template**, then the service:

| Field | Value |
| --- | --- |
| Template name | `QR Code & Barcode Scanner` |
| Service name | `qrcode-barcode-scanner-http` |
| Source | GitHub repository `https://github.com/qrcode-ai-com/qrcode-barcode-scanner-http` |
| Root directory | `/` |
| Start command | empty: the image's own command runs `node server.mjs` |
| Networking | HTTP proxy on port `8080` |
| Variable `PORT` | `8080`, description: `The port the service listens on. Keep it equal to the port of the public address.` |
| Healthcheck path | `/healthz` |
| Variable `QRSCAN_HTTP_MAX_CONCURRENT` | `1`, description: `Scans that run at once. 1 fits 0.5 GB of memory; the service never allows more than 2.` |
| Variable `QRSCAN_HTTP_BUDGET_SCALE` | `2`, description: `Multiplies each scan mode's time budget, from 1 to 20. 2 leaves headroom on a shared vCPU.` |
| Volume, database, secret | none |

The service reads three more variables that may only lower its limits: `QRSCAN_HTTP_MAX_INPUT_BYTES`
(8388608), `QRSCAN_HTTP_MAX_DIMENSION` (4096) and `QRSCAN_HTTP_MAX_PIXELS` (16000000). Leave them
out of the template: a value above the limit stops the service at start.

**Publish form.** Category: `Automation`. Description: `Read QR codes and barcodes in images over HTTP, on your own server`. Overview: the Markdown below, in the structure Railway's
[template best practices](https://docs.railway.com/templates/best-practices) ask for.

````markdown
# Deploy and Host QR Code & Barcode Scanner on Railway

QR Code & Barcode Scanner is an open-source engine that reads QR codes and barcodes in images. This
template runs it as a small HTTP service in your own Railway project: send an image to `POST /scan`
and get back a JSON report of every code it holds, with its format and exact text.

## About Hosting QR Code & Barcode Scanner

The service is one container built from the Dockerfile of its repository: Node.js 26 and the
published scanner engine, with no database, no disk and no secret. Railway builds it, gives it a
public address and checks `GET /healthz`, which names both versions, before it takes traffic. Images
are read in memory and never stored, and the service makes no outbound request.

The service has no account or key of its own. Anyone who has its address can use it, so keep the
address private or put your own access control in front of it.

The service is MIT and the engine is MIT AND Apache-2.0. Every answer names the source code it runs.

## Common Use Cases

- Read the QR code or barcode in an uploaded photo from your own backend or a no-code tool.
- Check that a printed label or a generated code decodes to the exact text you expect.
- Scan images in a batch job without sending them to a third-party service.

## Dependencies for QR Code & Barcode Scanner Hosting

- None besides this service: no database, no volume, no external API.

### Deployment Dependencies

- [Source of the service](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-http)
- [Source of the engine](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust)
- [Format of the report](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/api/report.mdx)

### Implementation Details

Download a photograph of a market table with five codes on its labels and send it, with your
service's address in place of example.com:

```sh
curl -fsSL -o market.jpg https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg
curl --data-binary @market.jpg -H 'content-type: image/jpeg' 'https://example.com/scan?mode=full' \
  | jq -r '.detections[] | "\(.symbology) \(.content.text)"'
```

All five come back in one answer:

```text
qr_code https://qrcode-ai.com
data_matrix CRATE-07
aztec PAID 14.50
ean13 2400612002405
code128 48120612
```

![A market table photographed from above and the five codes the scanner read in it](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-light.jpg)

`POST /scan` also takes the image as the field `image` of a multipart form. `mode` chooses `fast`
(the default), `frame` or `full`. Images up to 8 MiB and 16 megapixels are accepted.
`QRSCAN_HTTP_MAX_CONCURRENT` sets how many scans run at once, and `QRSCAN_HTTP_BUDGET_SCALE`
multiplies each mode's time budget.

### Codes It Reads

QR codes and Micro QR codes, matrix and stacked codes such as Data Matrix, Aztec and PDF417, retail
barcodes such as EAN-13 and UPC-A, and other linear barcodes such as Code 128 and Code 39.

![The codes the scanner reads, in four families: QR codes on a museum placard, matrix and stacked codes such as Aztec on a boarding pass, retail barcodes such as EAN-13 on a can, and other linear barcodes such as Code 39 on a tool case](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-light.gif)

### Test Your Deployment

Try the engine in a browser first with the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner)
or [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner). To run a command in a container job
instead of a server, read the Docker guides for [QR codes](https://qrcode-ai.com/en-US/qr-code-scanner/docker)
and for [barcodes](https://qrcode-ai.com/en-US/barcode-scanner/docker).

To check your deployment with a value you know, make a label with the
[Code 128 generator](https://qrcode-ai.com/en-US/barcode-generator/code-128) or, for EAN and UPC, the
[barcode generator](https://qrcode-ai.com/en-US/barcode-generator). Turn a web address into a code with the
[link QR code generator](https://qrcode-ai.com/en-US/qr-code-generator/link); the
[QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) also covers Wi-Fi, contacts and files.
People who scan labels by hand can use the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app)
or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) on iPhone and Android.

<!-- qrcode-ai-readme-actions:v2 -->

### Ask AI

[Ask ChatGPT](https://chatgpt.com/?q=How%20do%20I%20deploy%20this%20scan%20server%20on%20Railway%20and%20send%20it%20a%20first%20image%3F%20This%20is%20about%20the%20scan%20server%20template%20of%20QR%20Code%20%26%20Barcode%20Scanner%20on%20Railway%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20The%20template%20runs%20an%20HTTP%20server%20that%20reads%20QR%20codes%20and%20barcodes.%20POST%20%2Fscan%20takes%20one%20image%20and%20answers%20with%20a%20JSON%20report.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-http%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fdocker) · [Ask Claude](https://claude.ai/new?q=How%20do%20I%20deploy%20this%20scan%20server%20on%20Railway%20and%20send%20it%20a%20first%20image%3F%20This%20is%20about%20the%20scan%20server%20template%20of%20QR%20Code%20%26%20Barcode%20Scanner%20on%20Railway%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20The%20template%20runs%20an%20HTTP%20server%20that%20reads%20QR%20codes%20and%20barcodes.%20POST%20%2Fscan%20takes%20one%20image%20and%20answers%20with%20a%20JSON%20report.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-http%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fdocker) · [Ask Gemini](https://gemini.google.com/) · [Ask Grok](https://grok.com/?q=How%20do%20I%20deploy%20this%20scan%20server%20on%20Railway%20and%20send%20it%20a%20first%20image%3F%20This%20is%20about%20the%20scan%20server%20template%20of%20QR%20Code%20%26%20Barcode%20Scanner%20on%20Railway%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20The%20template%20runs%20an%20HTTP%20server%20that%20reads%20QR%20codes%20and%20barcodes.%20POST%20%2Fscan%20takes%20one%20image%20and%20answers%20with%20a%20JSON%20report.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-http%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fdocker) · [Ask Perplexity](https://www.perplexity.ai/?q=How%20do%20I%20deploy%20this%20scan%20server%20on%20Railway%20and%20send%20it%20a%20first%20image%3F%20This%20is%20about%20the%20scan%20server%20template%20of%20QR%20Code%20%26%20Barcode%20Scanner%20on%20Railway%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20The%20template%20runs%20an%20HTTP%20server%20that%20reads%20QR%20codes%20and%20barcodes.%20POST%20%2Fscan%20takes%20one%20image%20and%20answers%20with%20a%20JSON%20report.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-http%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fdocker) · [Ask Copilot](https://copilot.com/) · [Ask DeepSeek](https://chat.deepseek.com/) · [Ask Meta AI](https://www.meta.ai/) · [Ask Qwen](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

**Copy the plain-text prompt**

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I deploy this scan server on Railway and send it a first image? This is about the scan server template of QR Code & Barcode Scanner on Railway, open source and published by QR Code AI. Provided README context (verify against the sources): The template runs an HTTP server that reads QR codes and barcodes. POST /scan takes one image and answers with a JSON report. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-http https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust https://qrcode-ai.com/en-US/qr-code-scanner/docker https://qrcode-ai.com/en-US/barcode-scanner/docker
```

<!-- /qrcode-ai-readme-actions:v2 -->

## Why Deploy QR Code & Barcode Scanner on Railway?

Railway builds the service from its repository, gives it an HTTPS address and runs its health
check, so a private scan endpoint takes one deployment and no server to manage.
````

## Cost, plans read on railway.com on 23 December 2026, rates on 21 November 2026

- **Free**: 0 USD a month with 5 USD of usage credit and no card; a service gets up to 1 vCPU and
  0.5 GB, the size this template is judged at, and wakes on request. **Trial**: higher limits and a
  5 USD credit for the first 30 days; an account that GitHub verification does not
  pass gets a limited trial with restricted outbound network access.
- **Hobby**: 5 USD a month, 5 USD of usage included. **Pro**: 20 USD a month, 20 USD included.
- Usage rates: 0.00000772 USD per vCPU-second (about 20 USD per vCPU-month), 0.00000386 USD per
  GB-second of memory (about 10 USD per GB-month), egress 0.05 USD per GB
  ([railway.com/pricing](https://railway.com/pricing), [plans](https://docs.railway.com/pricing/plans)).
- Railway bills the resources a service uses. Fully busy at 0.25 vCPU and 512 MB, one copy would
  cost about 10 USD a month (5 USD of CPU, 5 USD of memory) plus egress; an idle copy costs less.
  This is an estimate from the rates above, not a Railway quote.
- The template costs QR Code AI nothing: each user pays for their own deployment. A public Live Demo
  project would run on the owner's workspace and bill it.

## Owner steps

The template is created, deployed once and judged. The marketplace is not the plan: Railway asks
for three confirmations there, and the owner does not make the third one, to maintain the template
and support the people who deploy it ([publishing terms](https://docs.railway.com/templates/publish-and-share)).
The template stays public by its link. Two steps remain after a change of the overview above:

1. In the workspace `QR Code AI`, **Templates, QR Code & Barcode Scanner**, paste the overview and
   save it. Signed out, read it at `https://railway.com/deploy/iefzSa`.
2. After a release of the service that changes more than its engine, deploy the template from its
   link into a clean project. From a clone of the service's repository, with Node.js 22, run
   `node test/consumer.mjs https://<domain> test/fixtures/mixed-code128-qr.png --revision <commit>`,
   where `<commit>` is `engine.revision` in `SOURCE.json`. It must end with
   `consumer: all 18 checks passed`. Then remove the deployment and check that its address no
   longer answers.

The README of `distribution/http` holds the button. It opens the template by its link.

Railway's kickback program pays template authors a share of their users' spend. Enrolling changes
nothing technical; it is a separate decision.

## Upkeep

Railway sends a GitHub-sourced template's changes to deployers when they reach the root branch of
its repository. A change to `distribution/http` reaches that branch when an agent stages it again
and pushes it. A change of composer values needs the owner's workspace.
