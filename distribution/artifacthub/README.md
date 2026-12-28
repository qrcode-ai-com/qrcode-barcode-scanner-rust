<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-container-dark.gif?v=990dcedb74b6">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-container-light.gif?v=983c3afa8c45" alt="QR Code &amp; Barcode Scanner CLI in a container: the Docker logo, the commands that pull and run the image, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# Artifact Hub listing

This folder prepares the Artifact Hub listing of the container image `ghcr.io/qrcode-ai-com/qrcode-barcode-scanner`, versions 0.11.0, 0.12.0, 0.12.1, 0.12.2, 0.12.3, 0.13.0, 0.14.0, 0.14.1, 0.14.2, 0.15.0 and 0.16.0. Artifact Hub reads a container listing from the annotations of an image index, and from a small metadata file stored in the same registry repository. Nothing here rebuilds an image: each listing names the two published platform manifests of its version by digest. The listing is live on [Artifact Hub](https://artifacthub.io/packages/container/qrcode-barcode-scanner/qrcode-barcode-scanner).

The [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and the [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) let you try the engine in a browser first. To run the image with a mounted file, read the [QR code scanner Docker guide](https://qrcode-ai.com/en-US/qr-code-scanner/docker) and the [barcode scanner Docker guide](https://qrcode-ai.com/en-US/barcode-scanner/docker).

To make a test image with a known payload, use the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator), and keep the payload you encoded to compare it with the scan.

A label on a shelf needs no cluster: read it by phone with the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app), which decode on the device.

## 0.16.0: the version tag is the listing

The index of 0.16.0 carries the listing keys itself, as every index since 0.12.0 does. [release-0.16.0.json](../docker/v0.16.0/release-0.16.0.json) holds them as `index_annotations`. Artifact Hub reads the page of a tag once, from [LISTING.md](LISTING.md) at the commit that index names, so a correction of the page reaches Artifact Hub with the next image only.

<!-- qrcode-ai-readme-actions:v2 -->

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=What%20does%20the%20Artifact%20Hub%20page%20of%20the%20scanner%20container%20show%2C%20and%20how%20do%20I%20run%20the%20image%3F%20This%20is%20about%20Artifact%20Hub%20listing%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20folder%20prepares%20the%20Artifact%20Hub%20listing%20of%20the%20container%20image%20ghcr.io%2Fqrcode-ai-com%2Fqrcode-barcode-scanner%2C%20versions%200.11.0%2C%200.12.0%2C%200.12.1%2C%200.12.2%2C%200.12.3%2C%200.13.0%2C%200.14.0%2C%200.14.1%2C%200.14.2%2C%200.15.0%20and%200.16.0.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fartifacthub%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=What%20does%20the%20Artifact%20Hub%20page%20of%20the%20scanner%20container%20show%2C%20and%20how%20do%20I%20run%20the%20image%3F%20This%20is%20about%20Artifact%20Hub%20listing%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20folder%20prepares%20the%20Artifact%20Hub%20listing%20of%20the%20container%20image%20ghcr.io%2Fqrcode-ai-com%2Fqrcode-barcode-scanner%2C%20versions%200.11.0%2C%200.12.0%2C%200.12.1%2C%200.12.2%2C%200.12.3%2C%200.13.0%2C%200.14.0%2C%200.14.1%2C%200.14.2%2C%200.15.0%20and%200.16.0.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fartifacthub%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=What%20does%20the%20Artifact%20Hub%20page%20of%20the%20scanner%20container%20show%2C%20and%20how%20do%20I%20run%20the%20image%3F%20This%20is%20about%20Artifact%20Hub%20listing%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20folder%20prepares%20the%20Artifact%20Hub%20listing%20of%20the%20container%20image%20ghcr.io%2Fqrcode-ai-com%2Fqrcode-barcode-scanner%2C%20versions%200.11.0%2C%200.12.0%2C%200.12.1%2C%200.12.2%2C%200.12.3%2C%200.13.0%2C%200.14.0%2C%200.14.1%2C%200.14.2%2C%200.15.0%20and%200.16.0.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fartifacthub%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=What%20does%20the%20Artifact%20Hub%20page%20of%20the%20scanner%20container%20show%2C%20and%20how%20do%20I%20run%20the%20image%3F%20This%20is%20about%20Artifact%20Hub%20listing%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20This%20folder%20prepares%20the%20Artifact%20Hub%20listing%20of%20the%20container%20image%20ghcr.io%2Fqrcode-ai-com%2Fqrcode-barcode-scanner%2C%20versions%200.11.0%2C%200.12.0%2C%200.12.1%2C%200.12.2%2C%200.12.3%2C%200.13.0%2C%200.14.0%2C%200.14.1%2C%200.14.2%2C%200.15.0%20and%200.16.0.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Fartifacthub%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fdocker%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
What does the Artifact Hub page of the scanner container show, and how do I run the image? This is about Artifact Hub listing, part of the open-source QR Code & Barcode Scanner by QR Code AI. Provided README context (verify against the sources): This folder prepares the Artifact Hub listing of the container image ghcr.io/qrcode-ai-com/qrcode-barcode-scanner, versions 0.11.0, 0.12.0, 0.12.1, 0.12.2, 0.12.3, 0.13.0, 0.14.0, 0.14.1, 0.14.2, 0.15.0 and 0.16.0. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/artifacthub/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/docker https://qrcode-ai.com/en-US/barcode-scanner/docker https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## 0.14.0: the version tag is the listing

The index of 0.14.0 carries the listing keys itself, as every index since 0.12.0 does. [release-0.14.0.json](../docker/v0.14.0/release-0.14.0.json) holds them as `index_annotations`. Artifact Hub reads the page of a tag once, from [LISTING.md](LISTING.md) at the commit that index names, so a correction of the page reaches Artifact Hub with the next image only.

## 0.13.0: the version tag is the listing

The index of 0.13.0 carries the listing keys itself, as the indexes of 0.12.3, 0.12.2, 0.12.1 and 0.12.0 do. [release-0.13.0.json](../docker/v0.13.0/release-0.13.0.json) holds them as `index_annotations`: the eight OCI annotations of the images, plus creation time `2026-12-10T16:02:32.911658006Z` (the build time of the later of the two images, later than `0.12.3`), license `MIT AND Apache-2.0`, vendor, keywords, logo, maintainer and the address of [LISTING.md](LISTING.md) at commit `56c0dd1a01bc8bf13e36e59c131f47fd40792842`. `oci-publish.yml` writes that index under the tag `0.13.0` after both platform images, so `0.13.0` is both the newest package version and the listing tag. Artifact Hub picks it as the latest version because it is created after `0.12.3`. The images themselves keep only their eight OCI labels.

Artifact Hub reads the page of a tag once. The page of `0.13.0` is therefore LISTING.md as that commit holds it, which names qrscan 0.13.0, the tag `0.13.0` and its license `MIT AND Apache-2.0`; the pages of `0.12.3`, `0.12.2`, `0.12.1` and `0.12.0` stay the ones their own indexes name.

Artifact Hub also scans the images of a package for known vulnerabilities and shows the count on the package page. The 0.13.0 image is built on the base index of the 0.12.3 image, seven packages, and its recipe exports an image only when the pinned scanner lists no finding in it. Artifact Hub uses its own scanner version and the database of its day, so its count is its own: the [container guide](../docker/v0.13.0/README.md) says what the recipe checked and how the published image is scanned again.

## 0.12.3: the version tag is the listing

The index of 0.12.3 carries the listing keys itself, as the indexes of 0.12.2, 0.12.1 and 0.12.0 do. [release-0.12.3.json](../docker/v0.12.3/release-0.12.3.json) holds them as `index_annotations`: the eight OCI annotations of the images, plus creation time `2026-12-03T00:04:04.465510066Z` (the build time of the later of the two images, later than `0.12.2`), license `MIT`, vendor, keywords, logo, maintainer and the address of [LISTING.md](LISTING.md) at commit `733e31d5e20d275a275d1d7da10252c1496e8f0a`. `oci-publish.yml` writes that index under the tag `0.12.3` after both platform images, so `0.12.3` is both the newest package version and the listing tag. Artifact Hub picks it as the latest version because it is created after `0.12.2`. The images themselves keep only their eight OCI labels.

Artifact Hub reads the page of a tag once. The page of `0.12.3` is therefore LISTING.md as that commit holds it, which names qrscan 0.12.3 and the tag `0.12.3`; the pages of `0.12.2`, `0.12.1` and `0.12.0` stay the ones their own indexes name.

Artifact Hub also scans the images of a package for known vulnerabilities and shows the count on the package page. The 0.12.3 image is built on a later index of the base of the 0.12.2 image, seven packages, and its recipe exports an image only when the pinned scanner lists no finding in it. Artifact Hub uses its own scanner version and the database of its day, so its count is its own: the [container guide](../docker/v0.12.3/README.md) says what the recipe checked and how the published image is scanned again.

## 0.12.2: the version tag is the listing

The index of 0.12.2 carries the listing keys itself, as the indexes of 0.12.1 and 0.12.0 do. [release-0.12.2.json](../docker/v0.12.2/release-0.12.2.json) holds them as `index_annotations`: the eight OCI annotations of the images, plus creation time `2026-11-27T19:01:10.229552395Z` (the build time of the later of the two images, later than `0.12.1`), license `MIT`, vendor, keywords, logo, maintainer and the address of [LISTING.md](LISTING.md) at commit `b2a9dc2259faaaeee8439e895ffb4fece372e621`. `oci-publish.yml` writes that index under the tag `0.12.2` after both platform images, so `0.12.2` is both the newest package version and the listing tag. Artifact Hub picks it as the latest version because it is created after `0.12.1`. The images themselves keep only their eight OCI labels.

Artifact Hub reads the page of a tag once. The page of `0.12.2` is therefore LISTING.md as that commit holds it, which names qrscan 0.12.2 and the tag `0.12.2`; the pages of `0.12.1` and `0.12.0` stay the ones their own indexes name.

Artifact Hub also scans the images of a package for known vulnerabilities and shows the count on the package page. The 0.12.2 image is built on a base of seven packages, and its recipe exports an image only when the pinned scanner lists no finding in it. Artifact Hub uses its own scanner version and the database of its day, so its count is its own: the [container guide](../docker/v0.12.2/README.md) says what the recipe checked and how the published image is scanned again.

## 0.12.1: the version tag is the listing

The index of 0.12.1 carries the listing keys itself, as the index of 0.12.0 does. [release-0.12.1.json](../docker/v0.12.1/release-0.12.1.json) holds them as `index_annotations`: the eight OCI annotations of the images, plus creation time `2026-11-26T23:55:16.711795279Z` (the build time of the later of the two images, later than `0.12.0`), license `MIT`, vendor, keywords, logo, maintainer and the address of [LISTING.md](LISTING.md) at commit `cb120cd59d59346a6204df6217ad8c45f11e9b52`. `oci-publish.yml` writes that index under the tag `0.12.1` after both platform images, so `0.12.1` is both the newest package version and the listing tag. Artifact Hub picks it as the latest version because it is created after `0.12.0`. The images themselves keep only their eight OCI labels.

Artifact Hub reads the page of a tag once. The page of `0.12.1` is therefore LISTING.md as that commit holds it, which names qrscan 0.12.1 and the tag `0.12.1`; the page of `0.12.0` stays the one its own index names.

## 0.12.0: the version tag is the listing

From 0.12.0 the published index carries the listing keys itself. [release-0.12.0.json](../docker/v0.12/release-0.12.0.json) holds them as `index_annotations`: the eight OCI annotations of the images, plus creation time `2026-11-23T13:03:14.406718446Z` (the build time of the images, later than `0.11.0-r2`), license `MIT`, vendor, keywords, logo, maintainer and the address of [LISTING.md](LISTING.md) at commit `6b03e6aca92b3186d4ecddfee3baf5c2a369fd3e`. `oci-publish.yml` writes that index under the tag `0.12.0` after both platform images, so `0.12.0` is both the newest package version and the listing tag: no `0.12.0-r1` is needed. Artifact Hub picks it as the latest version because it is created after `0.11.0-r2`. The images themselves keep only their eight OCI labels.

## Why listing tags for 0.11.0

The published index of tag `0.11.0` has eight annotations. It lacks two keys that Artifact Hub needs: `org.opencontainers.image.created` and `io.artifacthub.package.readme-url`. That index is frozen by the release record of the image, so the listing uses listing tags, `0.11.0-r1`, `0.11.0-r2` and so on. Each index names the same two manifests, amd64 `sha256:4dfcdfb66730e191176be72df398e0dadec15ed6dab25227149375fb3931f42c` and arm64 `sha256:8720bf185c698747893fbd67d33bda9f42ffa99ef86af094fbaa7e4a9298a359`. It keeps every original annotation and adds the listing keys: creation time, license `AGPL-3.0-or-later`, vendor, keywords, logo, maintainer and the address of [LISTING.md](LISTING.md) at a fixed commit.

Artifact Hub processes an immutable tag once and keeps the page it read then, so a new page needs a new listing tag. `0.11.0-r1` carried the first page. `0.11.0-r2` carries the page with the Ask AI block and the pictures. From one listing tag to the next, only the page address and the creation time change. Artifact Hub picks the latest version of a container image by its creation time, not by its name, so each tag is created after the one before it: `0.11.0-r1` at the build time of the images, `0.11.0-r2` on the date of its page.

## Files

- [artifacthub-repo.yml](artifacthub-repo.yml): the repository metadata, with the owner and a placeholder for the repository ID.
- [published-index-0.11.0.json](published-index-0.11.0.json): the exact bytes of the published index of tag `0.11.0`, digest `sha256:fd0433f29b0dabd469ce6a8fdcfc7bf6554960301b5bc57b5fca97928fd7cb96`.
- [compose-index.py](compose-index.py): writes the index of a listing tag from those bytes, compares it with the previous listing tag and checks the pushed tag. Its `TAGS` table holds each listing tag and its creation time.
- [LISTING.md](LISTING.md): the page that Artifact Hub shows for the package. Artifact Hub drops every HTML tag and comment of a page and keeps Markdown images, linked or not. So the page holds no HTML: its pictures are Markdown images in their light variant, and `scripts/build-readme-actions.py` writes its Ask AI block with linked badges and the prompt unfolded.

## How it is tested

`compose-index.py --self-test` composes `0.11.0-r1` again from its page commit and checks that it gives the pushed bytes. It composes `0.11.0-r2` and checks that only the page address and a later creation time differ. It refuses an index that is not the published one, a short commit, a tag that is not a listing tag, a change to a manifest or to another annotation, the same page, an earlier creation time and a folder that is not empty. A compose with `--fetch` reads the index, both manifests and both image configurations from the registry anonymously, and every digest, size and creation time must match the pinned values. `scripts/check-packaging-recipes.py` checks that the recorded bytes still hash to the published digest. `scripts/test-readme-actions.py` checks that LISTING.md holds no HTML outside its markers, the 9 assistants, the 5 pictures and the six links of the page.

## Publish it

From 0.12.0 on, once `oci-publish.yml` has published a version tag, `0.12.0`, `0.12.1`, `0.12.2`, `0.12.3`, `0.13.0`, `0.14.0`, `0.14.1`, `0.14.2`, `0.15.0` then `0.16.0`, and the **public-pull** dispatch on its `oci-v` tag has passed, the owner adds that version tag to the repository in the Artifact Hub control panel. Nothing is pushed by hand. The panel holds ten tags at most: on 28 December 2026 `0.16.0` took the place of `0.11.0-r2`, and the page lists the versions 0.12.0 to 0.16.0.

From the image after 0.15.0, `scripts/freeze-oci-release.py` writes two more annotations in the record of the index, which Artifact Hub [reads](https://artifacthub.io/docs/topics/repositories/container-images/): `io.artifacthub.package.alternative-locations`, with the two mirrors of the tag as one comma-separated value (`public.ecr.aws/w6p7l2o2/qrcode-barcode-scanner:VERSION,registry.gitlab.com/qrcode-ai-com/qrcode-barcode-scanner:VERSION`), so that its page names the other places of the image, and `io.artifacthub.package.contains-security-updates`, with `true` when the version repairs a vulnerability. The second one is written with `--security`, for that version alone. Copy the image to both mirrors before you add the tag here.

For 0.11.0, publication is the owner's step. It needs an account that can write to `ghcr.io/qrcode-ai-com/qrcode-barcode-scanner`, the `oras` client and the Artifact Hub account that added the repository. A new page goes under the next listing tag, here `0.11.0-r2`:

1. Merge the page, then note the full 40-character commit of `main` that holds this LISTING.md.
2. Run `python3 distribution/artifacthub/compose-index.py compose --tag 0.11.0-r2 --readme-commit COMMIT --out /tmp/artifacthub-index-r2 --fetch`.
3. Compare it with the previous listing tag: `python3 distribution/artifacthub/compose-index.py compare-pushed --tag 0.11.0-r1 --expect /tmp/artifacthub-index-r2/index.json`.
4. Push the index under the new tag: `oras manifest push --media-type application/vnd.oci.image.index.v1+json ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.11.0-r2 /tmp/artifacthub-index-r2/index.json`.
5. Check the pushed tag: `python3 distribution/artifacthub/compose-index.py verify-pushed --tag 0.11.0-r2 --expect /tmp/artifacthub-index-r2/index.json`.
6. In the Artifact Hub control panel, edit the repository and add the tag `0.11.0-r2`. Artifact Hub processes only the tags listed there, ten at most.

The first listing tag also added the repository. In the Artifact Hub control panel, the owner added a repository of kind "Container images", name `qrcode-barcode-scanner`, display name "QR Code & Barcode Scanner", URL `oci://ghcr.io/qrcode-ai-com/qrcode-barcode-scanner`, and the tag `0.11.0-r1`. Then the owner put its repository ID in artifacthub-repo.yml and pushed the file under the tag `artifacthub.io`: `oras push ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:artifacthub.io --config /dev/null:application/vnd.cncf.artifacthub.config.v1+yaml artifacthub-repo.yml:application/vnd.cncf.artifacthub.repository-metadata.layer.v1.yaml`. A new listing tag leaves that metadata as it is.

The email in artifacthub-repo.yml must be the email of the Artifact Hub account that adds the repository. Users who need the original tag can still pull `0.11.0`, which holds the same image.

## How it works

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/journey-containers-dark.gif?v=0c2e5a9944e9">
    <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/journey-containers-light.gif?v=b435767bb0c1" alt="Run the scanner in a container from GitHub Container Registry, on Linux AMD64 or ARM64, in three steps: choose the version and architecture, mount the image file, read the result on the host." width="100%">
  </picture>
</p>

The picture shows the three steps of the container route: choose the version and the architecture, mount the image file read-only, and read the report on the host.

## What it returns

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#examples">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-dark.jpg?v=c7f0a8f02ed0">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-light.jpg?v=49a6a7bb0f1f" alt="A market table seen from above and the five codes the scanner read in it: a QR code on a pesto tag, a Data Matrix on a basil card, an Aztec code and a Code 128 on a receipt, and an EAN-13 on a lime sticker" width="100%">
    </picture>
  </a>
</p>

The picture is one recorded scan of a market table. The five codes come back in the same report, each with its format, its exact text and the place where the engine measured it.

## What it reads

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-dark.gif?v=5ff78a54fe52">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-light.gif?v=e1461b6e7066" alt="The code families the engine reads: QR codes, matrix and stacked codes such as Data Matrix, retail barcodes such as EAN-13, and other linear barcodes such as Code 128" width="100%">
    </picture>
  </a>
</p>

The same engine reads every destination’s images, so codes of different formats in one image come back in one report.

- QR: QR Code, Micro QR, rectangular Micro QR (rMQR)
- Matrix and stacked: Data Matrix, Aztec, PDF417, MaxiCode
- Retail: EAN-13, EAN-8, UPC-A, UPC-E
- Other linear: Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen

The engine’s [supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats) section states the known limits.

## The same engine in other runtimes

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#get-started">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/runtimes-dark.png?v=57c63428574b">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/runtimes-light.png?v=6dbd5a8cf5ba" alt="One engine in the language you write: Rust on crates.io, Node.js and the browser on npm, Python on PyPI, Go, PHP, and the qrscan command line" width="100%">
    </picture>
  </a>
</p>

The Rust, Node.js, browser and Python packages hold the engine. The Go and PHP packages hold no decoder: each one starts `qrscan` and hands you its report. Every route is listed in the [scanner repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust).

## License

The tag `0.13.0` runs qrscan 0.13.0, licensed `MIT AND Apache-2.0`: MIT for the project-authored source, Apache-2.0 for the GS1 Barcode Syntax Dictionary material of its engine and two isolated parts of its rxing adapter. The tags `0.12.3`, `0.12.2`, `0.12.1` and `0.12.0` run qrscan 0.12.3, 0.12.2, 0.12.1 and 0.12.0, all licensed MIT. The tags `0.11.0`, `0.11.0-r1` and `0.11.0-r2` run qrscan 0.11.0, whose program and release archives are licensed AGPL-3.0-or-later. Each image keeps the license files and notices of its program. The files in this folder are project source, available under the MIT License described below. They do not change the license of the image they describe.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
