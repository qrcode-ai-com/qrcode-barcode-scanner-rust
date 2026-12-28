<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-action-dark.gif?v=a8005d0e4bb8">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-action-light.gif?v=88e728abaa96" alt="QR Code &amp; Barcode Scanner for GitHub Actions: the GitHub mark, the workflow steps that check the codes on label images, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner · GitHub Action

Read the QR codes and barcodes in the images of a repository, on every push. Name the texts you expect, and the step fails when one of them is missing, so a broken code on a label, a poster or a package page stops the build. The action needs no token, no secret and no account, and your images stay on the runner.

<!-- qrcode-ai-readme-media:v1 -->
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/github-action/job-summary-dark.png?v=2acaa93c3126">
    <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/github-action/job-summary-light.png?v=9726915931f5" alt="Job summary of the QR code and barcode scanner GitHub Action, under the four pictures it checked: a table gives each file, its format and its decoded text, from the QR code https://qrc-ai.com/76xMa to the Aztec code DEMO AIR QA042 SEAT 12A, and the four expected texts are found" width="100%">
  </picture>
</p>
<!-- /qrcode-ai-readme-media:v1 -->

The action writes this summary on the page of each run, with the version of `qrscan` that read the files. The pictures above it are the files it checked; GitHub shows the text only.

## Use

Save this [sample picture of a market table](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg), which holds five codes, in your repository as `labels/market.jpg`, and add this file as `.github/workflows/codes.yml`:

```yaml
name: Codes
on: [push, pull_request]
permissions:
  contents: read
jobs:
  codes:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@v7
      - name: Check the codes on the labels
        id: codes
        uses: qrcode-ai-com/qrcode-barcode-scanner-action@v1
        with:
          files: |
            labels/**/*.jpg
            labels/**/*.png
            !labels/drafts/**
          expected: |
            https://qrcode-ai.com
            2400612002405
      - run: echo "Result ${{ steps.codes.outputs.result }}"
```

The step passes, and its log names each code:

```text
labels/market.jpg: decoded
  qr_code "https://qrcode-ai.com"
  data_matrix "CRATE-07"
  aztec "PAID 14.50"
  ean13 "2400612002405"
  code128 "48120612"
result: pass
```

Then change the image patterns and the two expected texts to your own. The job summary lists every image with the format and the exact text of each code, then each expected text as found or missing.

Pin the action to a full commit SHA rather than a tag, as GitHub advises for third-party actions. The tag `v1` names the newest 1.x release, and the [releases page](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-action/releases) lists them all.

It runs on GitHub-hosted Linux (x64 and arm64, glibc 2.28 or later), macOS (Apple silicon and Intel) and Windows x64 runners. On Linux it installs the glibc build: a job in an Alpine or other musl container stops with that reason before anything is downloaded. The download is anonymous, and the action itself asks for no permission.

### Inputs

| Input | Default | Meaning |
| --- | --- | --- |
| `files` | required | Glob patterns of the images, one per line, relative to the workspace. `**` crosses folders, `*` and `?` stay inside one, and a line that starts with `!` leaves files out. |
| `expected` | empty | Payloads that must be decoded, one per line. Each must be the exact text of a code in at least one file. |
| `profile` | `full` | `fast`, `frame` or `full`. |
| `budget-ms` | `0` | The time budget of one scan in milliseconds. `0` means no budget, the reproducible choice for CI. |
| `fail-on` | `missing` | `missing` fails when an expected payload is not found, `no-code` also fails when a file holds no code, `never` only reports. |
| `max-files` | `100` | The most files one run may scan. |
| `version` | `0.16.0` | The `qrscan` release to install. The action pins 0.16.0, 0.15.0, 0.14.2, 0.14.1, 0.14.0, 0.13.0, 0.12.3, 0.12.1, 0.12.0 and 0.11.0. |
| `sums-sha256` | empty | For a version the action does not pin, the sha256 of that release's SHA256SUMS file. |

A fault, an image `qrscan` cannot read and a pattern that matches no file always fail the step, whatever `fail-on` says.

### Three common jobs

Keep the full report of each run as a file you can download, even when the step fails:

```yaml
      - uses: actions/upload-artifact@v7
        if: always() && steps.codes.outputs.report-path
        with:
          name: codes
          path: ${{ steps.codes.outputs.report-path }}
```

Fail when any picture of a folder has lost its code, whatever the code says:

```yaml
        with:
          files: print/**
          fail-on: no-code
```

List the codes of a repository without ever failing the build because of them:

```yaml
        with:
          files: |
            **/*.png
            **/*.jpg
          fail-on: never
          max-files: 1000
```

### Choose the engine version

With no `version` input, the action installs `qrscan` 0.16.0. `version: 0.15.0`, `0.14.2`, `0.14.1`, `0.14.0`, `0.13.0`, `0.12.3`, `0.12.1`, `0.12.0` or `0.11.0` installs that earlier release. The action holds the hashes of all ten. Another release can be installed without a new action version when you give its `sums-sha256`: the action then holds the SHA256SUMS file to that hash, and the archive to its line in the file.

The inputs, the outputs and the report schema, `qrcode-barcode-scanner-action/1`, have not changed since 1.0.0. The complete `qrscan` report kept in the `report-path` file grows with the engine: since 0.13.0 it gives each code's ISO/IEC 15424 symbology identifier, such as `]Q1`, in `content.symbology_identifier`. The engine's [changelog](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/CHANGELOG.md) lists what each release changed.

| Action | Default `qrscan` | License of the installed archive |
| --- | --- | --- |
| 1.5.0 | 0.16.0 | MIT AND Apache-2.0 AND ISC |
| 1.4.0 | 0.15.0 | MIT AND Apache-2.0 AND ISC |
| 1.3.2 | 0.14.2 | MIT AND Apache-2.0 |
| 1.3.1 | 0.14.1 | MIT AND Apache-2.0 |
| 1.3.0 | 0.14.0 | MIT AND Apache-2.0 |
| 1.2.0 | 0.13.0 | MIT AND Apache-2.0 |
| 1.1.2, 1.1.1, 1.1.0 | 0.12.3, 0.12.1, 0.12.0 | MIT |
| 1.0.0 | 0.11.0 | AGPL-3.0-or-later |

### Outputs

| Output | Meaning |
| --- | --- |
| `result` | `pass`, `missing`, `no-code`, `unreadable`, `no-files` or `fault`. |
| `report` | The compact JSON report: each file, its status and its decoded codes, then each expected payload and the files it was found in. |
| `report-path` | The path of the full JSON report, with each file's complete `qrscan` report. |
| `qrscan-path` | The path of the installed `qrscan`, for later steps. |

Decoded text comes from an image anyone can make. The action writes it to the log as JSON strings, with workflow commands turned off around them, and shows it in the job summary as escaped text. It never opens a link it reads.

<!-- qrcode-ai-readme-actions:v2 -->

This film finds the one menu out of 48 whose code cannot be read, then checks labels, a slide, passes and a poster, in 37 seconds: [watch it on YouTube](https://www.youtube.com/watch?v=8rZXhtEaiGg), with captions in 40 languages.

[![Film: a sheet of blue menus with green ticks, a red cross on one, and the words One code is broken](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/action.jpg?v=cb26428d7d5a)](https://www.youtube.com/watch?v=8rZXhtEaiGg)

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20make%20a%20GitHub%20workflow%20fail%20when%20a%20QR%20code%20or%20a%20barcode%20in%20my%20images%20no%20longer%20scans%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20GitHub%20Action%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20the%20images%20of%20a%20repository%2C%20on%20every%20push.%20Name%20the%20texts%20you%20expect%2C%20and%20the%20step%20fails%20when%20one%20of%20them%20is%20missing%2C%20so%20a%20broken%20code%20on%20a%20label%2C%20a%20poster%20or%20a%20package%20page%20stops%20the%20build.%20The%20action%20needs%20no%20token%2C%20no%20secret%20and%20no%20account%2C%20and%20your%20images%20stay%20on%20the%20runner.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fgithub-action%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fgithub-actions%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fgithub-actions%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20make%20a%20GitHub%20workflow%20fail%20when%20a%20QR%20code%20or%20a%20barcode%20in%20my%20images%20no%20longer%20scans%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20GitHub%20Action%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20the%20images%20of%20a%20repository%2C%20on%20every%20push.%20Name%20the%20texts%20you%20expect%2C%20and%20the%20step%20fails%20when%20one%20of%20them%20is%20missing%2C%20so%20a%20broken%20code%20on%20a%20label%2C%20a%20poster%20or%20a%20package%20page%20stops%20the%20build.%20The%20action%20needs%20no%20token%2C%20no%20secret%20and%20no%20account%2C%20and%20your%20images%20stay%20on%20the%20runner.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fgithub-action%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fgithub-actions%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fgithub-actions%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20make%20a%20GitHub%20workflow%20fail%20when%20a%20QR%20code%20or%20a%20barcode%20in%20my%20images%20no%20longer%20scans%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20GitHub%20Action%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20the%20images%20of%20a%20repository%2C%20on%20every%20push.%20Name%20the%20texts%20you%20expect%2C%20and%20the%20step%20fails%20when%20one%20of%20them%20is%20missing%2C%20so%20a%20broken%20code%20on%20a%20label%2C%20a%20poster%20or%20a%20package%20page%20stops%20the%20build.%20The%20action%20needs%20no%20token%2C%20no%20secret%20and%20no%20account%2C%20and%20your%20images%20stay%20on%20the%20runner.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fgithub-action%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fgithub-actions%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fgithub-actions%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20make%20a%20GitHub%20workflow%20fail%20when%20a%20QR%20code%20or%20a%20barcode%20in%20my%20images%20no%20longer%20scans%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20%C2%B7%20GitHub%20Action%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20the%20QR%20codes%20and%20barcodes%20in%20the%20images%20of%20a%20repository%2C%20on%20every%20push.%20Name%20the%20texts%20you%20expect%2C%20and%20the%20step%20fails%20when%20one%20of%20them%20is%20missing%2C%20so%20a%20broken%20code%20on%20a%20label%2C%20a%20poster%20or%20a%20package%20page%20stops%20the%20build.%20The%20action%20needs%20no%20token%2C%20no%20secret%20and%20no%20account%2C%20and%20your%20images%20stay%20on%20the%20runner.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fintegrations%2Fgithub-action%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fintegrations%2Fgithub-actions%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fintegrations%2Fgithub-actions%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I make a GitHub workflow fail when a QR code or a barcode in my images no longer scans? This is about QR Code & Barcode Scanner · GitHub Action, open source and published by QR Code AI. Provided README context (verify against the sources): Read the QR codes and barcodes in the images of a repository, on every push. Name the texts you expect, and the step fails when one of them is missing, so a broken code on a label, a poster or a package page stops the build. The action needs no token, no secret and no account, and your images stay on the runner. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/github-action/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/integrations/github-actions https://qrcode-ai.com/en-US/barcode-scanner/integrations/github-actions https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## How it works

<!-- qrcode-ai-readme-media:v1 -->
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/how-cli-dark.gif?v=064f73dd0f0f">
    <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/how-cli-light.gif?v=181cc96224ae" alt="How qrscan works, in three steps: install qrscan, pass an image file, and read the JSON report" width="100%">
  </picture>
</p>
<!-- /qrcode-ai-readme-media:v1 -->

The action follows the three steps in the picture:

1. It installs `qrscan`. It downloads the release archive for the runner over HTTPS, checks the SHA256SUMS file against the hash the action pins, the archive against its line in that file, and the executable against the pinned hash. A file that differs stops the step before anything runs.
2. It passes each image to `qrscan`, one at a time, with the profile and time budget you chose.
3. It reads each JSON report and writes the result: a step output, a full report file and a job summary.

## What it returns

<!-- qrcode-ai-readme-media:v1 -->
<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#examples">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-dark.jpg?v=c7f0a8f02ed0">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-light.jpg?v=49a6a7bb0f1f" alt="A market table seen from above and the five codes the scanner read in it: a QR code on a pesto tag, a Data Matrix on a basil card, an Aztec code and a Code 128 on a receipt, and an EAN-13 on a lime sticker" width="100%">
    </picture>
  </a>
</p>
<!-- /qrcode-ai-readme-media:v1 -->

The picture is the one of the first example, with the five codes the engine found in it. One report holds them all, each with its format and its exact text. With the two expected texts of the example, the `report` output is:

```json
{
  "schema": "qrcode-barcode-scanner-action/1",
  "qrscan": { "version": "0.16.0", "target": "aarch64-apple-darwin" },
  "profile": "full",
  "budget_ms": 0,
  "fail_on": "missing",
  "result": "pass",
  "files": [
    {
      "path": "labels/market.jpg",
      "status": "decoded",
      "exit": 0,
      "budget_exhausted": false,
      "error": null,
      "detections": [
        { "symbology": "qr_code", "text": "https://qrcode-ai.com", "charset": "utf8" },
        { "symbology": "data_matrix", "text": "CRATE-07", "charset": "utf8" },
        { "symbology": "aztec", "text": "PAID 14.50", "charset": "utf8" },
        { "symbology": "ean13", "text": "2400612002405", "charset": "utf8" },
        { "symbology": "code128", "text": "48120612", "charset": "utf8" }
      ]
    }
  ],
  "expected": [
    { "text": "https://qrcode-ai.com", "found_in": ["labels/market.jpg"] },
    { "text": "2400612002405", "found_in": ["labels/market.jpg"] }
  ],
  "missing": []
}
```

The file at `report-path` holds the same fields, with each file's complete `qrscan` report and the raw bytes of each code, in base64.

## When the step fails

| The log says | What happened | What to do |
| --- | --- | --- |
| `missing: an expected payload was not decoded from any file` | One of the texts of `expected` is in no image. The job summary marks which one. | Compare it with the text in the log, character for character. A web address with and without a final `/` are two texts. |
| `no-files: the files patterns matched no file` | No image matches `files`. | Patterns start at the root of the repository, and upper and lower case count. Check that `actions/checkout` runs first. |
| `unreadable: qrscan could not read a file as an image` | A file is not a PNG, JPEG, WebP or GIF, or it is damaged. | Leave it out with a line that starts with `!`. A picture kept in Git LFS needs `lfs: true` on `actions/checkout`. |
| `version ... is not pinned in this action` | `version` names a release this action does not know. | Use a newer action, or give `sums-sha256`. |

A picture with no code is not a failure by itself: its line reads `no-code`, and the step passes when nothing you expect is missing. With `fail-on: no-code`, it fails.

A code reads on your phone but not here? The [guide](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner) shows what makes a code hard to read. If the picture is sharp, [open an issue](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues/new/choose) and attach it.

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

Codes of different formats in one image come back in one report.

- QR: QR Code, Micro QR, rectangular Micro QR (rMQR)
- Matrix and stacked: Data Matrix, Aztec, PDF417, MaxiCode
- Retail: EAN-13, EAN-8, UPC-A, UPC-E
- Other linear: Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen

`qrscan` reads PNG, JPEG, WebP and GIF files. The engine's [supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats) section states the known limits.

## Make a code to test with

Encode a text you know, commit the picture, and list the text in `expected`. The action then proves on every push that the image still says what you meant.

For a web address, use the [link QR code generator](https://qrcode-ai.com/en-US/qr-code-generator/link). The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) also covers Wi-Fi, contacts and files.

For a stock or shipping label, use the [Code 128 generator](https://qrcode-ai.com/en-US/barcode-generator/code-128). The [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) also makes EAN, UPC and other formats.

To read one picture without a workflow, open the [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or the [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) in a browser. On a phone, use the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app).

The [QR code guide for GitHub Actions](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/github-actions) and the [barcode guide for GitHub Actions](https://qrcode-ai.com/en-US/barcode-scanner/integrations/github-actions) build this workflow step by step.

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

The action runs the `qrscan` command line. The Rust, Node.js, browser and Python packages hold the same engine, for a scan inside your own program. Every route is listed in the [scanner repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#get-started).

## Licenses of what you install

The action source is MIT, in [LICENSE](LICENSE). By default it downloads `qrscan` 0.16.0, whose published archives are `MIT AND Apache-2.0 AND ISC`: MIT for the project's own source, Apache-2.0 for the GS1 Barcode Syntax Dictionary material and the reader code derived from rxing, a Rust port of ZXing, all at once. Each archive holds the MIT `LICENSE`, the Apache-2.0 text `LICENSE-APACHE-2.0`, the GS1 `NOTICE`, the notices of the rxing-derived parts, the MIT and ISC notices of rqrr and quirc, from which its search for QR Code grids derives, and the license texts of the crates and Rust standard library linked into the executable. The action runs `qrscan` as a separate program and changes none of these terms.

The 0.11.0 archives, which `version: 0.11.0` still installs, keep the license they shipped with, AGPL-3.0-or-later, in the `LICENSE` file inside each archive.

The tests of this action and the way its repository is written are in [MAINTAINING.md](MAINTAINING.md).

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**. The license of each component is stated in its own license files.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
