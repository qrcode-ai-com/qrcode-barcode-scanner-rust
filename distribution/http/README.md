<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-container-dark.gif?v=5edc12041125">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-container-light.gif?v=ae09c23a53de" alt="QR Code &amp; Barcode Scanner in a container: the container mark, the command that runs it, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner HTTP service

<!-- qrcode-ai-readme-actions:v2 -->

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20HTTP%20service%20%28distribution%2Fhttp%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20is%20a%20small%2C%20self-hosted%20HTTP%20service%20for%20the%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20engine%20that%20reads%20QR%20codes%20and%20barcodes%20in%20images.%20POST%20%2Fscan%20takes%20an%20image%20and%20answers%20with%20the%20engine%27s%20JSON%20report%2C%20unchanged%3A%20every%20code%20found%2C%20its%20format%2C%20its%20exact%20text%20and%20where%20it%20sits%20in%20the%20image.%20Its%20container%20image%200.1.6%20is%20public%20on%20the%20GitHub%20Container%20Registry%20for%20Linux%20AMD64%20and%20ARM64%2C%20and%20you%20run%20it%20on%20your%20own%20server%20or%20deploy%20host.%20The%20image%20runs%20the%20published%20npm%20package%20%40qrcode-ai-c%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fhttp%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20HTTP%20service%20%28distribution%2Fhttp%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20is%20a%20small%2C%20self-hosted%20HTTP%20service%20for%20the%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20engine%20that%20reads%20QR%20codes%20and%20barcodes%20in%20images.%20POST%20%2Fscan%20takes%20an%20image%20and%20answers%20with%20the%20engine%27s%20JSON%20report%2C%20unchanged%3A%20every%20code%20found%2C%20its%20format%2C%20its%20exact%20text%20and%20where%20it%20sits%20in%20the%20image.%20Its%20container%20image%200.1.6%20is%20public%20on%20the%20GitHub%20Container%20Registry%20for%20Linux%20AMD64%20and%20ARM64%2C%20and%20you%20run%20it%20on%20your%20own%20server%20or%20deploy%20host.%20The%20image%20runs%20the%20published%20npm%20package%20%40qrcode-ai-c%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fhttp%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20HTTP%20service%20%28distribution%2Fhttp%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20is%20a%20small%2C%20self-hosted%20HTTP%20service%20for%20the%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20engine%20that%20reads%20QR%20codes%20and%20barcodes%20in%20images.%20POST%20%2Fscan%20takes%20an%20image%20and%20answers%20with%20the%20engine%27s%20JSON%20report%2C%20unchanged%3A%20every%20code%20found%2C%20its%20format%2C%20its%20exact%20text%20and%20where%20it%20sits%20in%20the%20image.%20Its%20container%20image%200.1.6%20is%20public%20on%20the%20GitHub%20Container%20Registry%20for%20Linux%20AMD64%20and%20ARM64%2C%20and%20you%20run%20it%20on%20your%20own%20server%20or%20deploy%20host.%20The%20image%20runs%20the%20published%20npm%20package%20%40qrcode-ai-c%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fhttp%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=Help%20me%20understand%20QR%20Code%20%26%20Barcode%20Scanner%20HTTP%20service%20%28distribution%2Fhttp%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20is%20a%20small%2C%20self-hosted%20HTTP%20service%20for%20the%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20engine%20that%20reads%20QR%20codes%20and%20barcodes%20in%20images.%20POST%20%2Fscan%20takes%20an%20image%20and%20answers%20with%20the%20engine%27s%20JSON%20report%2C%20unchanged%3A%20every%20code%20found%2C%20its%20format%2C%20its%20exact%20text%20and%20where%20it%20sits%20in%20the%20image.%20Its%20container%20image%200.1.6%20is%20public%20on%20the%20GitHub%20Container%20Registry%20for%20Linux%20AMD64%20and%20ARM64%2C%20and%20you%20run%20it%20on%20your%20own%20server%20or%20deploy%20host.%20The%20image%20runs%20the%20published%20npm%20package%20%40qrcode-ai-c%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fhttp%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

Choose an AI assistant to explain this destination using its public sources. Gemini opens gemini.google.com. Gemini, Copilot, DeepSeek, Meta AI and Qwen require pasting the prompt below; the other links include it in their URL. Sign-in or a manual paste may still be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
Help me understand QR Code & Barcode Scanner HTTP service (distribution/http/README.md) for QR Code & Barcode Scanner, the open-source scanner. Source documentation; publication is not implied. Provided README context (verify against the sources): This is a small, self-hosted HTTP service for the QR Code & Barcode Scanner, the open-source engine that reads QR codes and barcodes in images. POST /scan takes an image and answers with the engine's JSON report, unchanged: every code found, its format, its exact text and where it sits in the image. Its container image 0.1.6 is public on the GitHub Container Registry for Linux AMD64 and ARM64, and you run it on your own server or deploy host. The image runs the published npm package @qrcode-ai-c Read the public documentation below. Explain what this destination does, its documented installation or access steps, a minimal example if supported, prerequisites, limitations and license. Distinguish published packages from working source and preparation. Cite your sources; if a page is unavailable or a fact cannot be checked, say so. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/http/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/docker https://qrcode-ai.com/en-US/barcode-scanner/docker https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

This is a small, self-hosted HTTP service for the QR Code & Barcode Scanner, the open-source engine that reads QR codes and barcodes in images. `POST /scan` takes an image and answers with the engine's JSON report, unchanged: every code found, its format, its exact text and where it sits in the image. Its container image 0.1.6 is public on the GitHub Container Registry for Linux AMD64 and ARM64, and you run it on your own server or deploy host. The image runs the published npm package `@qrcode-ai-com/qrcode-barcode-scanner@0.13.0` on Node.js 26. Images are scanned in memory and never stored, and the service makes no outbound request. Pull the image as shown below, or build it from these files.

The [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and the [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) let you try the same engine in a browser before you deploy anything. For the container routes, read the [QR code scanner Docker guide](https://qrcode-ai.com/en-US/qr-code-scanner/docker) and the [barcode scanner Docker guide](https://qrcode-ai.com/en-US/barcode-scanner/docker).

To make a test image with a known payload, use the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator), and keep the payload you encoded to compare it with the report.

<p align="center">
  <img src="media/upload-page.png" alt="The service's own page in a browser: an image file chosen, the full mode selected and the Scan button" width="70%">
</p>

The picture is the page the service shows at its root address in a browser, with the mixed QR code and Code 128 sample chosen. Scripts and other programs call `POST /scan` directly.

## Files

- `server.mjs`: the whole service, on Node.js's own HTTP server and the engine package. No framework and no other dependency.
- `package.json` and `package-lock.json`: the one dependency, the engine 0.13.0, and its six native packages, each with its npm registry address and sha512.
- `Dockerfile` and `.dockerignore`: the image, from Chainguard's Node.js image `cgr.dev/chainguard/node` (Node.js 26 on Wolfi, with glibc), its multi-platform index pinned by digest. It runs `npm ci --omit=dev --ignore-scripts`, compiles nothing and runs the service as user `1000:1000`.
- `test/consumer.mjs`: a client that judges any running copy of the service from outside, in eighteen checks. `test/server.test.mjs`: the service's tests in one process.
- `LICENSE` (MIT, for these files), `LICENSE-NOTES.md` (what the image holds and under which license) and `licenses/engine-0.13.0/` (the engine's Apache-2.0 text, its GS1 notice and its third-party notices at tag `v0.13.0`).
- `render.yaml` and `.do/deploy.template.yaml`: the Render Blueprint and the DigitalOcean App Platform app spec, described in [Deploy it on a host](#deploy-it-on-a-host).
- `mirror/test.yml`: the workflow of the service's own repository. It checks that every file comes from the engine, builds the image from the root as a host does and judges it with the consumer.
- `media/`: the two pictures of this page, taken from the real service.

Deploy hosts read their files at the root of a repository. `scripts/stage-http-satellite.py` in the [engine repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust) therefore writes this folder as the tree of a repository of its own, [qrcode-ai-com/qrcode-barcode-scanner-http](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-http), with the test fixture and a `SOURCE.json` that names the engine commit it comes from. That repository is generated and never edited by hand: change the service in the engine repository, in `distribution/http`.

## Run it

The [image 0.1.6](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner-http) is public on the GitHub Container Registry, under `MIT AND Apache-2.0` ([License](#license)), for Linux AMD64 and ARM64. Docker picks the architecture of your machine:

```sh
docker pull ghcr.io/qrcode-ai-com/qrcode-barcode-scanner-http:0.1.6
docker run --rm --read-only --cap-drop ALL --security-opt no-new-privileges \
  --publish 127.0.0.1:8080:8080 ghcr.io/qrcode-ai-com/qrcode-barcode-scanner-http:0.1.6
```

The index `0.1.6` is `sha256:6e3496bf48b893d1a7f72796e94d2318feefb222d06fbc3c381be87922240fbd`. It names the AMD64 manifest `sha256:9f086be438f27de2a34bfbfc9c31ceff16f25fc0039ebc0ac1f26ab6a160df80` and the ARM64 manifest `sha256:5ddccb3d83855d0ad6dd16aa1d285e9cde6ae1e78eb75c25bda3d3462db7a213`. To run exactly these bytes, pull `ghcr.io/qrcode-ai-com/qrcode-barcode-scanner-http@sha256:6e3496bf48b893d1a7f72796e94d2318feefb222d06fbc3c381be87922240fbd`. The [tag run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/48728038667) judged both images, then pushed them as `0.1.6-amd64` and `0.1.6-arm64` and the index as `0.1.6`. No `latest` tag is published: name the version. On 11 December 2026, an anonymous read of the index returned that digest and both manifests, and an image pulled without credentials passed the consumer. The image 0.1.6 runs the engine 0.13.0 on Node.js 26 and Wolfi, from Chainguard's `cgr.dev/chainguard/node`, pinned by digest.

The image 0.1.5 stays published, on the engine 0.12.3 and Node.js 26.14.0, under the MIT License: its index is `sha256:ccc32a0fe768a3cf8a6c466acec4b9073db72788e87426e6049c89905450cade` from its [tag run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/47010071737). The image 0.1.4 stays published, on the engine 0.12.2 and Node.js 26.13.1: its index is `sha256:3312c3e16a044cac2bfedbb3b57d0b7548ae48aad1294a2325c8bf90c5c6a58e` from its [tag run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/46627045342). The image 0.1.3 stays published, on the engine 0.12.1, Node.js 22 and Debian 12: its index is `sha256:036dbd55937ca747b53c2dceade8f07e40f156ecb902656d2bf4d2370ce1fe29` from its [tag run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/46008898519). The images 0.1.2 and 0.1.1 stay published, on the engine 0.12.0: the index `0.1.2` is `sha256:66b6d22ce7c25b59ba6a9e5223d0e95498a506ca22e6a9621d7e01b3ef277cdb` from its [tag run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/45816473510), and the index `0.1.1` is `sha256:548a51fd038b0bbe1f77d0728c8a2d541ab6f8761f2f11cac77ad9450362932a` from its [tag run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/45421056528). The image 0.1.1 scans a request that names no mode with `frame` ([From 0.1.1](#from-011)).

To build the image yourself, start from a staged tree. From the root of the engine repository, with Python 3 and Docker:

```sh
python3 scripts/stage-http-satellite.py stage --out /tmp/qrscan-http
docker build --tag qrscan-http /tmp/qrscan-http
docker run --rm --read-only --cap-drop ALL --security-opt no-new-privileges \
  --publish 127.0.0.1:8080:8080 qrscan-http
```

In the service's own repository, the tree is already staged: run `docker build --tag qrscan-http .` at its root. The service listens on port 8080, or on the port in `PORT`, which most deploy hosts set. It writes no file, so a read-only root filesystem is fine.

Without Docker, with Node.js 22 or later on Linux, macOS or Windows:

```sh
cd distribution/http
npm ci --omit=dev --ignore-scripts
node server.mjs
```

## Deploy it on a host

A host that builds a Dockerfile from a Git repository can run the service from [its own repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-http): the Dockerfile is at the root, the service listens on the `PORT` the host sets, and `GET /healthz` is its health check. It needs no database, no disk and no secret.

`render.yaml` is a [Render Blueprint](https://render.com/docs/blueprint-spec) for one web service built from that Dockerfile on Render's `0.5c-512mb` plan, half a CPU and 512 MB, with `/healthz` as its health check, automatic deploys off, one scan at a time and four times the engine's time budgets. A Blueprint created from the repository in your own Render account deploys it there; Render bills that plan $7 a month, prorated to the second. The free plan is not used: in a container limited to its 0.1 CPU, a scan of the mixed sample took 12 to 17 seconds and the engine cut every profile short at its budgets. The workflow below checks the file against the schema Render publishes and runs the image as the file asks Render to run it. No deployment on Render itself has been recorded yet.

Railway reads no file of the repository for this service: its [config as code](https://docs.railway.com/reference/config-as-code) is deprecated, so a Railway template keeps its settings in Railway's template composer. The template for this service, from this repository, with public HTTP networking, `/healthz` as its health check and `QRSCAN_HTTP_MAX_CONCURRENT=1`, is not published yet; [its settings](../railway/LISTING.md) are ready. Railway injects `PORT`, and the service listens on it.

`.do/deploy.template.yaml` is the [app spec](https://docs.digitalocean.com/products/app-platform/reference/app-spec/) that DigitalOcean's Deploy to DigitalOcean button reads: one App Platform service built from the Dockerfile on its smallest size, `apps-s-1vcpu-0.5gb` (1 shared vCPU and 512 MiB; App Platform's free tier covers static sites only), with `/healthz` as its health check and one scan at a time. No deployment on App Platform has been recorded yet. A 1-Click Droplet image for the DigitalOcean Marketplace, Ubuntu 24.04 with the service on port 80 behind a firewall, is [prepared](../digitalocean/LISTING.md) and not listed.

## Scan an image

Send the image as the request body, or as the field `image` of a multipart form. `mode` chooses the engine profile: `fast` (the default) decodes and gives a reduced QR score within 800 ms, `frame` decodes without scoring within the 80 ms of a camera frame, and `full` gives the full QR score within 4000 ms, for a difficult image. Up to 0.1.1 the default was `frame` ([why it changed](#from-011)).

```sh
curl --data-binary @label.png -H 'content-type: image/png' http://localhost:8080/scan
curl -F mode=full -F image=@label.png http://localhost:8080/scan
```

The answer is the engine's report, as `application/json`, and its `X-Scan-Mode` header names the mode the scan ran in. Below is an excerpt of the report the service gave for the mixed sample in the `full` mode: the two codes, the engine version and the trace summary. The full report also has where each code was found, the scannability score and hints.

<p align="center">
  <img src="media/scan-report.png" alt="An excerpt of the JSON report for the mixed sample: a QR code with the text https://qrc-ai.com/76xMa and a Code 128 with the text STOCK-4827, scanner version 0.12.0, budget not exhausted and no engine panic" width="60%">
</p>

| Request | Answer |
| --- | --- |
| `GET /healthz` | `200 {"status":"ok","service":"0.1.6","engine":"0.13.0"}` once the engine is loaded |
| `GET /` | the service, its modes and `defaultMode`, its limits, its privacy rule and its source, as JSON; the upload page for a browser |
| `POST /scan` | `200` and the report. An empty report (no code found) is a `200` too |

A refusal is a JSON body `{"error":{"code":…,"message":…}}`:

| Status | Code | When |
| --- | --- | --- |
| 400 | `QRSHTTP_MODE`, `QRSHTTP_NO_IMAGE`, `QRSHTTP_MULTIPART`, `QRSHTTP_TARGET` | an unknown mode, no image or an empty one, a form that cannot be read, a request target that is not a path |
| 404, 405 | `QRSHTTP_NOT_FOUND`, `QRSHTTP_METHOD` | another path, or another method than the table above |
| 413 | `QRSHTTP_INPUT_LIMIT` | a body over the input limit; a client that sends `Expect: 100-continue` is told before it sends the body |
| 415 | `QRSHTTP_MEDIA_TYPE` | a body that is neither `image/*`, `application/octet-stream` nor `multipart/form-data` |
| 422 | `QRS-001`, `QRS-002`, `QRS-003` | the engine refused the image: bytes that are not an image, or an image over the size or pixel limit |
| 503 | `QRSHTTP_BUSY` | every scan slot, or every upload slot, is taken; retry after the `Retry-After` delay. A client that sends `Expect: 100-continue` is told before it sends the body |

## Limits and settings

| Variable | Default | What it sets |
| --- | --- | --- |
| `PORT` | `8080` | the TCP port |
| `HOST` | every address | the address to listen on |
| `QRSCAN_HTTP_MAX_INPUT_BYTES` | `8388608` (8 MiB) | the largest image; a multipart body may add 64 KiB of form around it |
| `QRSCAN_HTTP_MAX_DIMENSION` | `4096` | the largest width or height, in pixels |
| `QRSCAN_HTTP_MAX_PIXELS` | `16000000` | the largest image area |
| `QRSCAN_HTTP_MAX_CONCURRENT` | `2` | scans that run at once; twice as many uploads may be received at once. More get a 503 |
| `QRSCAN_HTTP_BUDGET_SCALE` | `1` | a whole number from 1 to 20 that multiplies each profile's time budget, for a host that gives the container a fraction of a CPU |

The limits are the ones of the [MCP server](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/mcp/README.md). A setting can lower a limit, never raise it: a larger value stops the service at start with a message. A request must arrive within 30 seconds. A scan slot is held only while the engine scans, so a slow upload does not hold one. A scan is bounded by its profile's time budget, 800 ms for `fast`, 80 ms for `frame` and 4000 ms for `full`, and the report says in `trace.budget_exhausted` when the budget cut it short; it is not a hard timeout. On a whole CPU of the CI runners, a scan of the mixed sample takes 490 to 650 ms in the engine, close to `fast`'s budget, and on half a CPU about twice as long. The host files in this folder therefore set `QRSCAN_HTTP_BUDGET_SCALE` to at least twice one over their plan's share of a CPU. `GET /` gives the budgets in use as `budgetsMs`.

## Upgrading

### From 0.1.5

Service 0.1.6 runs the engine 0.13.0 instead of 0.12.3, and its image is built on a newer digest of the same Chainguard Node.js image, with Node.js 26.15.0 instead of 26.14.0. A report's `versions` now read `"scanner": "0.13.0"`; `versions.pipeline` stays 5 and `versions.score_contract` 6. The engine 0.13.0 reads a twentieth symbology, GS1 DataBar Limited (`data_bar_limited`). Each detection can carry a new optional key, `content.symbology_identifier`, the ISO/IEC 15424 identifier of the symbol as read: on the mixed sample, the QR code is `]Q1` and the Code 128 `]C0`. GS1 element strings and GS1 Digital Link URIs are checked against the GS1 Barcode Syntax Dictionary: `gs1` and `gs1_digital_link` payloads can carry new keys, GS1 DataBar and ITF-14 payloads are now `gs1`, and issue wordings name the AI, the value and the rule. A client that reads unknown keys and symbologies leniently, as the report contract asks, keeps working. On the mixed sample, the service reads the same two codes in each mode. `GET /healthz` answers `"engine":"0.13.0"`. The engine is `MIT AND Apache-2.0`: it holds the GS1 Barcode Syntax Dictionary, under Apache-2.0, so the image's `org.opencontainers.image.licenses` label is `MIT AND Apache-2.0` instead of `MIT`, and the image carries the engine's GS1 `NOTICE` in `licenses/engine-0.13.0/`, beside its Apache-2.0 text and `THIRD-PARTY.md` ([License](#license)); the `license` field of `GET /` and the upload page say so. The routes, the modes and the `fast` default, the refusals, the limits, the port, the user `1000:1000` and the command `node /opt/qrscan-http/server.mjs` do not change. On 11 December 2026, Trivy 0.76.2 found 28 known vulnerabilities in the published image 0.1.5 on each architecture, all of them in the packages of its base (node-gyp 13.1.0 and npm 12.2.3), and none in the newer base, which holds node-gyp 13.2.0, nor in the Linux ARM64 image built from these files. The image 0.1.5 stays published and runs the engine 0.12.3 on Node.js 26.14.0. The engine's [0.13.0 changelog](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.13.0/CHANGELOG.md) lists every change.

### From 0.1.4

Service 0.1.5 runs the engine 0.12.3 instead of 0.12.2, and its image is built on a newer digest of the same Chainguard Node.js image, with Node.js 26.14.0 instead of 26.13.1. The engine 0.12.3 changes no report field, and `versions.pipeline` stays 5 and `versions.score_contract` 6. It reads with rxing 0.9.4 instead of 0.9.3, and it no longer reports a UPC-E, EAN-8, EAN-13 or UPC-A whose digits read on one scan line only: such a read out of the modules of a QR code is gone, and so is a symbol whose bars are only a few modules tall (the [changelog](../../CHANGELOG.md) gives the measured limits). On the mixed sample, the service reads the same two codes in each mode. `GET /healthz` answers `"engine":"0.12.3"`. The routes, the modes and the `fast` default, the refusals, the limits, the port, the user `1000:1000` and the command `node /opt/qrscan-http/server.mjs` do not change. On 3 December 2026, Trivy 0.76.2 found 31 known vulnerabilities in the published image 0.1.4 on each architecture, all of them in the packages of its base (OpenSSL 4.0.3, glibc 2.44 and npm 12.2.3), and none in the newer base, which holds OpenSSL 4.0.4, nor in the Linux ARM64 image built from these files. The image 0.1.4 stays published and runs the engine 0.12.2 on Node.js 26.13.1.

### From 0.1.3

Service 0.1.4 runs the engine 0.12.2 instead of 0.12.1, and its image is built on Chainguard's Node.js image instead of `node:22.22.2-bookworm-slim`. The engine 0.12.2 changes no report field: a scan no longer reads the same image twice and spends fewer cycles in three pixel loops, so only the durations move, and `versions.score_contract` stays 6. `GET /healthz` answers `"engine":"0.12.2"`. The routes, the modes and the `fast` default, the refusals, the limits, the port, the user `1000:1000` and the command `node /opt/qrscan-http/server.mjs` do not change. The image itself does: it runs Node.js 26 instead of 22, on Wolfi instead of Debian 12, with a busybox shell and no package manager, so a Dockerfile that builds `FROM` it cannot run `apt-get`, and user 1000 has no name in its `/etc/passwd`. On 27 November 2026, Trivy 0.76.2 found 344 known vulnerabilities in the published Linux ARM64 image 0.1.3, 315 of them in Debian packages, and none in the Linux ARM64 image built from these files. The image 0.1.3 stays published and runs the engine 0.12.1 on Node.js 22.

### From 0.1.2

Service 0.1.3 runs the engine 0.12.1 instead of 0.12.0. The routes, the modes and the `fast` default, the refusals and the limits do not change, and the answer is still the engine's report, field for field. In that report, `versions.score_contract` is 6 instead of 5: the engine now measures the correction margin of a QR code in the image and judges a linear barcode at its own width, so some scores move, and a client that pins the contract number must accept 6. The service passes no `formats` to the engine, so every symbology is read, as before, and its reports carry no `trace.formats`. `GET /healthz` answers `"engine":"0.12.1"`.

### From 0.1.1

Service 0.1.2 changes the mode of a scan that names none from `frame` to `fast`; `GET /` reports `"defaultMode": "fast"` and the upload page starts on `fast`. A request that names its mode is unchanged. A request that names none can now reach the enhance stage that `frame` skips, returns a reduced QR score where the engine measured one instead of `score: null`, and is bounded by the fast profile's 800 ms budget instead of 80 ms, times `QRSCAN_HTTP_BUDGET_SCALE`. The `frame` budget is sized for one camera frame among many: on a busy server, its deadline can stop the scan of an image before its full-resolution stage, and a barcode only that stage reads is then missing from a report marked `trace.budget_exhausted: true`. Every scan answer now names its mode in the `X-Scan-Mode` header. The engine 0.12.0, the routes, the report, the refusals and the limits do not change. To keep the former behavior, send `mode=frame`. The image 0.1.1 keeps `frame` as its default: send `mode=fast` to it for this behavior, or pull the image 0.1.2 in [Run it](#run-it).

## Privacy and security

- The image stays in the service's memory for the time of the scan. Nothing is written to disk, and the image is not logged.
- The service makes no outbound request and never opens a link it decodes. The CI runs it on a network with no route out.
- The log has one line per request: method, path, status (or `aborted` when the client left first) and duration. No query, no image and no decoded text.
- Decoded text is untrusted data: a QR code can hold any text, including a link to a harmful site or instructions aimed at a program. Treat the report as data.
- Anyone who can reach the service can use it. It has no account or key. Put it behind your own access control, or keep it on a private network, if it should not be public.
- Answers carry `Cache-Control: no-store`, `X-Content-Type-Options: nosniff` and `Referrer-Policy: no-referrer`; the upload page has a Content-Security-Policy that loads nothing from elsewhere.

## Source offer

The service tells every user where its source is: the `X-Source-Code` header of each answer names the source of the service at its exact commit, and `GET /` names it together with the engine's source at tag [`v0.13.0`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/v0.13.0). The engine 0.13.0 is `MIT AND Apache-2.0`, and neither license requires this offer, but a user of a running service can read the exact code that served them. The commit comes from `SOURCE.json`, which the staged tree carries. If you change the service and let others use it, point these links at your own source.

## How it is tested

The workflow `.github/workflows/http-service.yml` of the [engine repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust) runs on GitHub-hosted runners:

- `unit` runs `test/server.test.mjs` on the published engine: the consumer below, a report compared field for field with a direct call of the engine, the limits, the source record, the busy and failure answers, and the log.
- `image` stages the tree of the service's repository, checks it against the commit, builds the image on Linux x64 and on Linux arm64 runners, and saves it with its sha256 and its config digest.
- `consume` loads each saved image on its own architecture and checks its user, labels and health check. It runs it with a read-only root filesystem, no Linux capability, and on a Docker network that has no route out, with `QRSCAN_HTTP_BUDGET_SCALE=4` as the service tests use, so that the speed of the runner is not what is judged. `test/consumer.mjs` then judges it from a second container: health, the JSON and the browser page of `GET /`, the source links, the mixed QR code and Code 128 sample in `fast`, `frame` and `full` as a raw body and as a form, and with no mode, which must run `fast`, each answer naming its mode in `X-Scan-Mode`, with exactly `https://qrc-ai.com/76xMa` and `STOCK-4827` and engine 0.13.0, then each refusal. The job checks that the service cannot reach the network and that its log holds no query or decoded text, then removes the container, the network and the image and checks that they are gone.
- `hosts` checks `render.yaml` in the staged tree against the schema Render publishes on the day of the run, `.do/deploy.template.yaml` with `doctl apps spec validate`, and that no file configures Railway, then runs the judged Linux x64 image as each host would. For Render: `PORT=10000`, the variables of the file, half a CPU and 512 MB. For Railway: an injected `PORT` that is not the default one, the template's variables, 1 vCPU and 512 MB. For App Platform: port 8080, the variables of the app spec, 1 vCPU and 512 MB. It refuses a host file whose budget scale is below twice one over its plan's share of a CPU. The consumer judges each run as above, and the job removes it.
- `droplet` validates the Packer template of the 1-Click Droplet, runs its `install.sh` on a fresh Ubuntu 24.04 runner, checks the firewall and the unprivileged service user, judges the service on port 80 with the consumer, then removes it and checks that nothing answers.
- `rehearse` pushes both judged images and their multi-architecture index to a local registry, exactly as the release does, reads the index back and pulls it.

The same consumer judges a deployed copy: `node test/consumer.mjs https://example.com test/fixtures/mixed-code128-qr.png`, with your service's address in place of `https://example.com`.

## Release it

[RELEASING.md](../../RELEASING.md#http-service-image) has the steps. On a tag `http-v0.1.6`, the job `publish`, in the protected environment `container-http`, checks the tag against the service version, re-checks that the downloaded images are the ones the consumers judged, and pushes them to `ghcr.io/qrcode-ai-com/qrcode-barcode-scanner-http` as `0.1.6-amd64`, `0.1.6-arm64` and the index `0.1.6`. Version 0.1.6 is published: the tag `http-v0.1.6` is on commit `76a79c77287f3eb622ad6d2f17ec8b1562b2d26e`, its [run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/48728038667) passed `unit`, `image`, `consume`, `hosts` and `rehearse` before `publish` pushed the images, and the artifact `http-published` of that run records the digests in [Run it](#run-it). The 1-Click Droplet job (`droplet`), which `publish` does not wait for, passed on the second attempt of that run; the first stopped while Packer fetched its pinned plugin, on the rate limit of Packer's plugin getter, before it installed anything. Version 0.1.5 is published too: the tag `http-v0.1.5` is on commit `2d16a6f8d6cd430ac0699e95666e3bbd7077d835`, and its [run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/47010071737) pushed its images. Version 0.1.4 is published too: the tag `http-v0.1.4` is on commit `a5da05bcc6d9ac4693b01798319942b80d2c3a0a`, and its [run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/46627045342) pushed its images. Version 0.1.3 is published too: the tag `http-v0.1.3` is on commit `a7b38fc2d89ac68d0a9ec13417833991c4d52847`, and its [run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/46008898519) pushed its images. Version 0.1.2 is published too: the tag `http-v0.1.2` is on commit `9160d3afe409bab1c00b867567f53bcedf1baa50`, and its [run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/45816473510) pushed its images. Version 0.1.1 is published too: the tag `http-v0.1.1` is on commit `383aa3d6448678af30e78440b86df7ee623f76de`, and its [run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/45421056528) pushed the first images. The owner then made the package public and linked it to this repository.

## What it returns

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#examples">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-dark.png?v=385593c1c18d">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-light.png?v=7f958679adcc" alt="A QR code and Code 128 decoded from the same image, each outlined where the engine measured it" width="100%">
    </picture>
  </a>
</p>

The picture is a recorded scan of one image that holds a QR code and a Code 128 barcode. Both come back in the same report, each with its format, its exact text and the place where the engine measured it.

## What it reads

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-dark.gif?v=92fa0e8084df">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-light.gif?v=bdfe5fc5f9b3" alt="The code families the engine reads: QR codes, matrix and stacked codes such as Data Matrix, retail barcodes such as EAN-13, and other linear barcodes such as Code 128" width="100%">
    </picture>
  </a>
</p>

The same engine reads every destination's images, so codes of different formats in one image come back in one report.

- QR: QR Code, Micro QR, rectangular Micro QR (rMQR)
- Matrix and stacked: Data Matrix, Aztec, PDF417, MaxiCode
- Retail: EAN-13, EAN-8, UPC-A, UPC-E
- Other linear: Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Expanded, Telepen

The engine's [supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats) section states the known limits.

## The same engine in other runtimes

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#get-started">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/runtimes-dark.png?v=57c63428574b">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/runtimes-light.png?v=6dbd5a8cf5ba" alt="One engine in the language you write: Rust on crates.io, Node.js and the browser on npm, Python on PyPI, Go, PHP, and the qrscan command line" width="100%">
    </picture>
  </a>
</p>

To scan inside your own program instead of over HTTP, use a package that holds the engine: Rust, Node.js, the browser and Python. The Go and PHP packages start `qrscan` and hand you its report. Every route is listed in the [scanner repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust).

## License

The image of service 0.1.6 holds the scanner engine 0.13.0 and its native package, published under `MIT AND Apache-2.0`: MIT for the engine's project-authored source, Apache-2.0 for the GS1 Barcode Syntax Dictionary it holds, the tables and checks generated or rewritten from it, and two reader parts derived from rxing. Its `org.opencontainers.image.licenses` label is therefore `MIT AND Apache-2.0`. The engine's npm packages ship its `LICENSE`, `LICENSE-APACHE-2.0` and GS1 `NOTICE`, and the image also carries `LICENSE-APACHE-2.0`, `NOTICE` and the engine's `THIRD-PARTY.md` in `licenses/engine-0.13.0/`. The image 0.1.5 holds the engine 0.12.3, the image 0.1.4 the engine 0.12.2, the image 0.1.3 the engine 0.12.1 and the images 0.1.1 and 0.1.2 the engine 0.12.0, all MIT with two reader parts that keep their Apache-2.0 notice, so the label of those images is `MIT`. Node.js and the packages of the Chainguard base keep their own licenses. [LICENSE-NOTES.md](LICENSE-NOTES.md) lists every part and where its license text is in the image. The files of this folder are project source, available under the MIT License described below. Version 0.1.0 of the service ran the engine 0.11.0, which keeps the license it was published with, AGPL-3.0-or-later.

Maintained by **Thibaut Mélen & Nicolas Cella** for **QR Code AI**, a product of **SuperNovae Studio**.

<!-- qrscan-source-license:v1 -->

## Source license

Project-authored scanner code and documentation in this checkout are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute this source in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version. A pinned engine, adapter or bundle may therefore have different terms from this working source. Read its packaged license and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) before reuse. The source change does not replace an archive or publish a new version.

<!-- /qrscan-source-license:v1 -->
