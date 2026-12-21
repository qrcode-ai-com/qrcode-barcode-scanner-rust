<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-cli-dark.gif?v=e84805b8f980">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-cli-light.gif?v=1dc243096583" alt="QR Code &amp; Barcode Scanner CLI: qrscan commands in a terminal, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/destinations-dark.png?v=e096a59ccab2">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/destinations-light.png?v=bafc7cc21030" alt="Where the scanner is published and listed: crates.io, npm, PyPI, Go, Homebrew, Scoop, GitHub Releases, Debian, Arch Linux, Fedora, AppImage, a container image, MCP, OpenClaw, jsDelivr, UNPKG, esm.sh, docs.rs, deps.dev, Libraries.io, Lib.rs, the GitHub Marketplace, the Visual Studio Marketplace, the Obsidian community plugins, the Comfy Registry and Glama" width="100%">
    </picture>
  </a>
</p>

# Scanner downloads and package registries

<!-- qrcode-ai-readme-actions:v2 -->

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=Help%20me%20understand%20Scanner%20downloads%20and%20package%20registries%20%28distribution%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Choose%20between%20an%20in-process%20language%20package%2C%20a%20browser%20module%2C%20the%20standalone%20qrscan%20command%20and%20an%20agent%20integration%20according%20to%20where%20the%20image%20is%20handled.%20A%20registry%20upload%2C%20a%20catalogue%20listing%20and%20a%20clean%20installation%20are%20separate%20facts%3B%20the%20route%20descriptions%20below%20retain%20those%20distinctions.%20Native%20optional%20npm%20dependencies%20are%20selected%20by%20their%20parent%20package%20rather%20than%20installed%20as%20independent%20SDKs.%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=Help%20me%20understand%20Scanner%20downloads%20and%20package%20registries%20%28distribution%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Choose%20between%20an%20in-process%20language%20package%2C%20a%20browser%20module%2C%20the%20standalone%20qrscan%20command%20and%20an%20agent%20integration%20according%20to%20where%20the%20image%20is%20handled.%20A%20registry%20upload%2C%20a%20catalogue%20listing%20and%20a%20clean%20installation%20are%20separate%20facts%3B%20the%20route%20descriptions%20below%20retain%20those%20distinctions.%20Native%20optional%20npm%20dependencies%20are%20selected%20by%20their%20parent%20package%20rather%20than%20installed%20as%20independent%20SDKs.%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=Help%20me%20understand%20Scanner%20downloads%20and%20package%20registries%20%28distribution%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Choose%20between%20an%20in-process%20language%20package%2C%20a%20browser%20module%2C%20the%20standalone%20qrscan%20command%20and%20an%20agent%20integration%20according%20to%20where%20the%20image%20is%20handled.%20A%20registry%20upload%2C%20a%20catalogue%20listing%20and%20a%20clean%20installation%20are%20separate%20facts%3B%20the%20route%20descriptions%20below%20retain%20those%20distinctions.%20Native%20optional%20npm%20dependencies%20are%20selected%20by%20their%20parent%20package%20rather%20than%20installed%20as%20independent%20SDKs.%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=Help%20me%20understand%20Scanner%20downloads%20and%20package%20registries%20%28distribution%2FREADME.md%29%20for%20QR%20Code%20%26%20Barcode%20Scanner%2C%20the%20open-source%20scanner.%20Source%20documentation%3B%20publication%20is%20not%20implied.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Choose%20between%20an%20in-process%20language%20package%2C%20a%20browser%20module%2C%20the%20standalone%20qrscan%20command%20and%20an%20agent%20integration%20according%20to%20where%20the%20image%20is%20handled.%20A%20registry%20upload%2C%20a%20catalogue%20listing%20and%20a%20clean%20installation%20are%20separate%20facts%3B%20the%20route%20descriptions%20below%20retain%20those%20distinctions.%20Native%20optional%20npm%20dependencies%20are%20selected%20by%20their%20parent%20package%20rather%20than%20installed%20as%20independent%20SDKs.%20Read%20the%20public%20documentation%20below.%20Explain%20what%20this%20destination%20does%2C%20its%20documented%20installation%20or%20access%20steps%2C%20a%20minimal%20example%20if%20supported%2C%20prerequisites%2C%20limitations%20and%20license.%20Distinguish%20published%20packages%20from%20working%20source%20and%20preparation.%20Cite%20your%20sources%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

Choose an AI assistant to explain this destination using its public sources. Gemini opens gemini.google.com. Gemini, Copilot, DeepSeek, Meta AI and Qwen require pasting the prompt below; the other links include it in their URL. Sign-in or a manual paste may still be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
Help me understand Scanner downloads and package registries (distribution/README.md) for QR Code & Barcode Scanner, the open-source scanner. Source documentation; publication is not implied. Provided README context (verify against the sources): Choose between an in-process language package, a browser module, the standalone qrscan command and an agent integration according to where the image is handled. A registry upload, a catalogue listing and a clean installation are separate facts; the route descriptions below retain those distinctions. Native optional npm dependencies are selected by their parent package rather than installed as independent SDKs. Read the public documentation below. Explain what this destination does, its documented installation or access steps, a minimal example if supported, prerequisites, limitations and license. Distinguish published packages from working source and preparation. Cite your sources; if a page is unavailable or a fact cannot be checked, say so. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/sdk https://qrcode-ai.com/en-US/barcode-scanner/sdk https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

Choose between an in-process language package, a browser module, the standalone qrscan command and an agent integration according to where the image is handled. A registry upload, a catalogue listing and a clean installation are separate facts; the route descriptions below retain those distinctions. Native optional npm dependencies are selected by their parent package rather than installed as independent SDKs.

The [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) are QR Code AI’s browser scanning entry points. For the corresponding development route, the [QR code scanner SDK guide](https://qrcode-ai.com/en-US/qr-code-scanner/sdk) and [barcode scanner SDK guide](https://qrcode-ai.com/en-US/barcode-scanner/sdk) connect this documentation to the two product journeys. If a product page is unavailable, the instructions and references in this README remain the starting point for this source directory.

To prepare a known image to validate the installation route you chose, use the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator). Keep the original payload with the exported image so that you can compare the scan result with the value you intended to encode.

Choose an installation route for scanner engine 0.14.0. These packages scan QR
codes and barcodes locally and return the engine's report.

To try the engine locally in a browser, use the [WASM image example](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.14.0/crates/qrcode-ai-scanner-wasm/examples/README.md#scan-an-image-headlesshtml).

[Runtime packages](#published-runtime-packages) · [Packages that drive the CLI](#packages-that-drive-the-installed-cli)
· [CLI and containers](#cli-and-containers)
· [Browser CDNs and indexes](#browser-cdns-and-package-indexes) · [Agent integrations](#published-agent-integrations)

## Published runtime packages

| Runtime | Package | Version |
| --- | --- | --- |
| Rust | [`qrcode-barcode-scanner`](https://crates.io/crates/qrcode-barcode-scanner/0.14.0) | 0.14.0 |
| CLI | [`qrcode-barcode-scanner-cli`](https://crates.io/crates/qrcode-barcode-scanner-cli/0.14.0) | 0.14.0 |
| Node.js | [`@qrcode-ai-com/qrcode-barcode-scanner`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner/v/0.14.0) | 0.14.0 |
| Browser WASM | [`@qrcode-ai-com/qrcode-barcode-scanner-wasm`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm/v/0.14.0) | 0.14.0 |
| Python | [`qrcode-barcode-scanner`](https://pypi.org/project/qrcode-barcode-scanner/0.14.0/) | 0.14.0 |

See the [runtime quick starts](../README.md#get-started) for install commands
and examples. The Node.js package selects the matching native dependency
automatically from these six packages, all at **0.14.0**.

- macOS · [`darwin-arm64`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-darwin-arm64/v/0.14.0) · [`darwin-x64`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-darwin-x64/v/0.14.0)
- Linux · [`linux-arm64-gnu`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-linux-arm64-gnu/v/0.14.0) · [`linux-x64-gnu`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-linux-x64-gnu/v/0.14.0) · [`linux-x64-musl`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-linux-x64-musl/v/0.14.0)
- Windows · [`win32-x64-msvc`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-win32-x64-msvc/v/0.14.0)

## Packages that drive the installed CLI

These packages hold no decoder. Each one starts the `qrscan` command you installed
([CLI and containers](#cli-and-containers)) and returns its JSON report unchanged. One scan is
one process.

| Language | Package | Version | Works with |
| --- | --- | --- | --- |
| Go | [`github.com/qrcode-ai-com/qrcode-barcode-scanner-go`](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go@v0.13.0) | 0.13.0 | `qrscan` 0.13.x |
| PHP | [`qrcode-ai-com/qrcode-barcode-scanner`](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner#v0.13.0) | 0.13.0 | `qrscan` 0.13.x |

```sh
go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@v0.13.0
```

The Go package needs Go 1.24 or later, uses the standard library only and has no C code. Its
guide is [`bindings/go`](../bindings/go/README.md). It is served from its own repository,
[`qrcode-ai-com/qrcode-barcode-scanner-go`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-go),
which is generated from this one and never edited by hand. Version 0.11.0 was installed through
the public Go proxy in an empty module, on Linux, macOS and Windows, and read the mixed fixture
in the three profiles.

```sh
composer require qrcode-ai-com/qrcode-barcode-scanner:^0.13
```

The PHP package needs PHP 8.2 or later with `proc_open` enabled and the JSON extension, which
PHP 8 always includes; it depends on no other Composer package. Its guide is [`bindings/php`](../bindings/php/README.md). Packagist reads it from its own repository,
[`qrcode-ai-com/qrcode-barcode-scanner-php`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-php),
which is generated from this one and never edited by hand. Version 0.11.0 was installed from
Packagist with Composer 2 in an empty project, then, with PHP 8.4 and the 0.11.0 `qrscan` release
archive for Linux ARM64, it read the mixed fixture in the three profiles.

## Browser CDNs and package indexes

- Browser WASM **0.14.0** from npm · [jsDelivr](https://cdn.jsdelivr.net/npm/@qrcode-ai-com/qrcode-barcode-scanner-wasm@0.14.0/auto.js) · [UNPKG](https://unpkg.com/@qrcode-ai-com/qrcode-barcode-scanner-wasm@0.14.0/auto.js) · [esm.sh](https://esm.sh/@qrcode-ai-com/qrcode-barcode-scanner-wasm@0.14.0/auto).
- API documentation and package metadata for **0.14.0** · [docs.rs](https://docs.rs/qrcode-barcode-scanner/0.14.0/qrcode_barcode_scanner/) · [deps.dev](https://deps.dev/npm/%40qrcode-ai-com%2Fqrcode-barcode-scanner/0.14.0) · [Libraries.io](https://libraries.io/npm/@qrcode-ai-com%2Fqrcode-barcode-scanner) · [Lib.rs](https://lib.rs/crates/qrcode-barcode-scanner).

The CDNs serve the npm browser package. The indexes describe the packages
published to npm or crates.io.

## Published agent integrations

These independently versioned integrations reuse a published native engine:
the MCP adapter 0.3.7 runs `@qrcode-ai-com/qrcode-barcode-scanner@0.13.0`, licensed
`MIT AND Apache-2.0`. The skill 0.2.4 and the bundle 0.2.6 that ClawHub serves
run the MIT engine 0.12.3; the skill 0.2.5 and the bundle 0.2.7, on engine 0.13.0, are
prepared for ClawHub. Choose the interface your application or agent already supports:

| Integration | Public package | Install |
| --- | --- | --- |
| MCP stdio adapter | [`@qrcode-ai-com/qrcode-barcode-scanner-mcp@0.3.7`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-mcp/v/0.3.7) | `npm install --save-exact --ignore-scripts @qrcode-ai-com/qrcode-barcode-scanner-mcp@0.3.7` |
| Portable skill | [`qrcode-barcode-scanner@0.2.4`](https://clawhub.ai/qrcode-ai-com/skills/qrcode-barcode-scanner) | `clawhub install qrcode-barcode-scanner --version 0.2.4` |
| OpenClaw plugin bundle | [`@qrcode-ai-com/qrcode-barcode-scanner@0.2.6`](https://clawhub.ai/qrcode-ai-com/plugins/qrcode-barcode-scanner) | `openclaw plugins install clawhub:@qrcode-ai-com/qrcode-barcode-scanner@0.2.6` |

MCP adapter 0.3.7 passed fresh public npm installations on **Linux x64 with
Node.js 22 and 24** in its [release run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/48690844470) on 11 December 2026,
published through GitHub Trusted Publishing from its tag `agents-v0.3.7` with npm
provenance; it runs engine 0.13.0, whose reports carry score contract 6, with the tools
and the `fast` default of 0.3.6.
MCP adapter 0.3.6 passed the same installations in its
[release run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/47007253191)
on 3 December 2026, published the same way from its tag `agents-v0.3.6`,
with engine 0.12.3 and the tools and the `fast` default of 0.3.5.
MCP adapter 0.3.5 passed the same installations in its
[release run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/46627040313)
on 1 December 2026, published the same way from its tag `agents-v0.3.5`,
with engine 0.12.2 and the tools and the `fast` default of 0.3.4.
MCP adapter 0.3.4 passed the same installations in its
[release run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/46008889466)
on 27 November 2026, published the same way from its tag `agents-v0.3.4`,
with engine 0.12.1 and the tools and the `fast` default of 0.3.3.
MCP adapter 0.3.3 passed fresh public npm installations on **Linux x64 with
Node.js 22 and 24** in its
[release run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/45601914357)
on 25 November 2026. It was published through GitHub Trusted Publishing from
its tag `agents-v0.3.3`; the public bytes match the qualified archive, and npm
serves provenance metadata. It changes one default of 0.3.2: a `scan_image` or
`scan_file` call that names no profile runs `fast` instead of `frame`; its
engine, tools and report contract are unchanged. The adapters 0.3.2 to 0.3.7,
the skills 0.2.1 to 0.2.5 and engines 0.12.0 to 0.12.3 are MIT; adapter 0.3.1 with engine 0.11.0
keeps AGPL-3.0-or-later, and skill and bundle 0.2.0 keep MIT-0. Engine 0.14.0 is
`MIT AND Apache-2.0`. ClawHub labels every skill
MIT-0, so its page shows skills 0.2.1 to 0.2.4 as MIT-0; their files carry the MIT License.
The npx acceptance
workflow also checks Linux and macOS from an empty home.
The skill and bundle 0.2.0 passed registry installation and real
**OpenClaw 2026.11.1** runtime calls on macOS ARM64; their 0.2.1 versions, published on
ClawHub on 24 November 2026, have not been run in OpenClaw here yet. Bundle 0.2.2, published
on ClawHub on 25 November 2026 as a ZIP archive, was downloaded with its digest checked and
installed from ClawHub by **OpenClaw 2026.11.10** on macOS ARM64, which reads it as a bundle
with the MCP server `qrscan`. After its setup, the MCP server of that installation, MCP 0.3.3,
read both payloads of the mixed sample in the three profiles and in the default `fast`; no
agent model called it. Bundle 0.2.3, published on ClawHub on 26 November 2026 as an npm-pack
archive with its OpenClaw compatibility (plugin API `>=2026.11.1`, built with OpenClaw
2026.11.10), passed the same checks after its installation from ClawHub by OpenClaw 2026.11.10;
before its upload, the same archive passed them from a local file on OpenClaw 2026.11.1 and
2026.11.10. Bundle 0.2.4, published on ClawHub on 27 November 2026 with the same
compatibility, holds the skill 0.2.2 and sets up MCP 0.3.4 with engine 0.12.1; it passed the
same checks after its installation from ClawHub by OpenClaw 2026.11.10, and from a local file
on OpenClaw 2026.11.10 before its upload. ClawHub served the skill 0.2.2 from that day;
an anonymous `clawhub install` of it gave the five files of `agents-v0.3.4` byte for byte.
Bundle 0.2.5, published on ClawHub on 1 December 2026 with the same compatibility,
holds the skill 0.2.3 and sets up MCP 0.3.5 on engine 0.12.2; it passed the same checks
after its installation from ClawHub by OpenClaw 2026.11.10, and from a local file on
OpenClaw 2026.11.10 before its upload. ClawHub served the skill 0.2.3 from that day;
an anonymous `clawhub install` of it gave the five files of `agents-v0.3.5` byte for byte.
Bundle 0.2.6, published on ClawHub on 3 December 2026 with the same compatibility,
holds the skill 0.2.4 and sets up MCP 0.3.6 on engine 0.12.3; it passed the same checks
after its installation from ClawHub by OpenClaw 2026.11.10, and before its upload its
archive passed its setup, the skill's own test and the same scans outside OpenClaw.
ClawHub has served the skill 0.2.4 since that day; an anonymous `clawhub install` of it
gave the five files of `agents-v0.3.6` byte for byte.
Bundle 0.2.7, which holds the skill 0.2.5 and sets up MCP 0.3.7 on engine 0.13.0, and the
skill 0.2.5 are prepared for ClawHub; until ClawHub lists them, it serves bundle 0.2.6 and
skill 0.2.4.
Other clients and native engine targets need their own installed-consumer checks.

Read the [MCP installation and stdio configuration](../integrations/mcp/),
[portable skill instructions](../skills/qrcode-barcode-scanner/) or
[bundle setup](../integrations/openclaw/) before activation. Bundle 0.2.6 installs
its exact adapter dependency (MCP 0.3.6) through explicit setup; bundle 0.2.5 installs MCP 0.3.5,
bundle 0.2.4 installs MCP 0.3.4, bundles 0.2.3 and 0.2.2 install MCP 0.3.3,
bundle 0.2.1 installs MCP 0.3.2 and bundle 0.2.0 installs MCP 0.2.0. The adapter, skill and
bundle are versioned separately from the engine; adapter patch releases need
not change the other integration versions.

The [Official MCP Registry lists adapter 0.3.7](https://registry.modelcontextprotocol.io/v0.1/servers/io.github.qrcode-ai-com%2Fqrcode-barcode-scanner/versions/0.3.7)
under `io.github.qrcode-ai-com/qrcode-barcode-scanner`, as its latest version. Its entry points to the
npm package at 0.3.7. Its separate publication completed in
[run 48722715838](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/48722715838) on 11 December 2026, and on that day its exact-version and
latest records both named npm 0.3.7 over stdio and matched the `server.json` of `agents-v0.3.7`. The
entries for 0.3.6, from the second attempt of [run 47016829307](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/47016829307),
0.3.5, from [run 46632755920](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/46632755920),
0.3.4, from [run 46017178012](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/46017178012),
0.3.3, from [run 45617423494](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/45617423494), 0.3.2, from
[run 45433268310](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/45433268310), and 0.3.1, from
[run 43267825878](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/43267825878), stay listed.
On 25 November 2026 its exact-version and latest records both named npm 0.3.3
over stdio and matched the `server.json` of `agents-v0.3.3`. Installed from that
npm version in empty projects on macOS ARM64 with Node.js 22.22.2 and 24.22.1,
the tag's `protocol-consumer.mjs` passed with both MCP SDK clients.
Each additional client or catalogue has its own acceptance checks.

### Connect the published MCP adapter to OpenCode

From your working directory, install the pinned adapter and register it as a
[local OpenCode MCP server](https://opencode.ai/docs/mcp-servers/#local). Keep
the install directory in place because OpenCode stores its absolute path.

```sh
npm install --prefix ./.qrscan-mcp --save-exact --ignore-scripts \
  @qrcode-ai-com/qrcode-barcode-scanner-mcp@0.3.3
opencode mcp add qrscan -- "$(command -v node)" \
  "$PWD/.qrscan-mcp/node_modules/@qrcode-ai-com/qrcode-barcode-scanner-mcp/src/cli.mjs"
opencode mcp list
```

The earlier 0.2.1 adapter on OpenCode 1.18.15 with Node.js 22.22.2 on macOS ARM64 reported
`connected` and the client discovered `scan_image`. A separate direct MCP
call on the same adapter version returned the QR payload and Code 128
`STOCK-4827` in `fast`, `frame`, and `full` with engine 0.11.0. To remove
the connection, delete `qrscan` from your OpenCode configuration.

### Install the portable skill from Git in a Codex project

From the project directory, install skill 0.2.5 from the commit tagged
`agents-v0.3.7`. The [skill README at that commit](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/956e2553e1c04d2150035ce99e1e4efe791df7cf/skills/qrcode-barcode-scanner/README.md)
shows how to install its engine, `@qrcode-ai-com/qrcode-barcode-scanner@0.13.0`,
and run the helper.

```sh
DISABLE_TELEMETRY=1 npx --yes skills@1.10.1 add \
  https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/956e2553e1c04d2150035ce99e1e4efe791df7cf/skills/qrcode-barcode-scanner \
  --skill qrcode-barcode-scanner --agent codex --copy --yes
```

To remove the skill from the project, run:

```sh
DISABLE_TELEMETRY=1 npx --yes skills@1.10.1 remove qrcode-barcode-scanner --agent codex --yes
```

On 11 December 2026, Skills CLI 1.10.1 ran in an empty project on macOS ARM64
with Node.js 22.22.2, an empty npm cache and an empty npm configuration. npm
fetched the CLI from its registry, and the CLI cloned the pinned tree from
GitHub over HTTPS at the release commit. All five files installed in
`.agents/skills/qrcode-barcode-scanner` matched the tag byte for byte, and
`skills-lock.json` recorded that commit. Removal deleted that directory and
left an empty `.agents/skills` and a `skills-lock.json` listing no skills. On
4 December 2026, the same CLI installed
[skill 0.2.4](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/077157a44332fd708e0ce53df17e8ceed911932b/skills/qrcode-barcode-scanner)
from a local repository at the commit of `agents-v0.3.6`, with the same result.

On 24 November 2026, Skills CLI 1.7.6 installed
[skill 0.2.1 from GitHub](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/3c5e211a6fb31151b13d0801c98ab118f48dcceb/skills/qrcode-barcode-scanner)
on macOS ARM64 with Node.js 22.22.2. All five files matched the tag and
removal cleared the project installation. Its helper passed 26 checks with
engine 0.12.0 and returned both the QR payload and Code 128 `STOCK-4827`
in `fast`, `frame`, and `full`. The earlier
[0.2.0 skill](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/610879c31302337a2b409b21bd18324e2fece178/skills/qrcode-barcode-scanner)
remains available at its original commit.

### Install the portable skill in Hermes

Hermes Agent installs the skill from its GitHub path. No account is needed:

```sh
hermes skills install qrcode-ai-com/qrcode-barcode-scanner-rust/skills/qrcode-barcode-scanner
```

Hermes follows the default branch: this form has no way to pin a commit. It
copies `SKILL.md`, `README.md`, `LICENSE`, `scripts/scan.mjs` and
`scripts/test.mjs` into `<HERMES_HOME>/skills/qrcode-barcode-scanner`. The
skill does not install the engine: follow its `SKILL.md` to install the
engine it pins into a project-local runtime directory. Skill 0.2.5 pins
`@qrcode-ai-com/qrcode-barcode-scanner@0.13.0`.

After installing the engine, use the [Hermes QR code guide](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/hermes)
to check a link in a screenshot or the [Hermes barcode guide](https://qrcode-ai.com/en-US/barcode-scanner/integrations/hermes)
to compare a product identifier with its printed value.

On 10 November 2026, Hermes 0.18.2 installed skill 0.2.0 with engine 0.11.0.
In a new, empty `HERMES_HOME` on macOS ARM64 and Node.js 22.22.2,
the install passed Hermes' security scan without `--force`, the five
files matched this repository at [`a91ad8f`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/a91ad8f2cc325d76c62d0ecc22f6bcee0dbda834/skills/qrcode-barcode-scanner), and the installed helper returned
the QR payload and Code 128 `STOCK-4827` together in `fast`, `frame`, and
`full`. `hermes skills uninstall qrcode-barcode-scanner` removed the
directory. `hermes skills search qrcode-barcode-scanner` also finds the
ClawHub listing of the same skill.

### Install the adapter or the skill from the release files

The [agents-v0.3.7 release](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/agents-v0.3.7)
carries the MCP adapter 0.3.7 archive and the skill 0.2.5, both MIT, on engine
0.13.0 (`MIT AND Apache-2.0`), whose reports carry score contract 6. The earlier
files stay where they were published: adapter 0.3.6 and skill 0.2.4 on the
[agents-v0.3.6 release](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/agents-v0.3.6),
adapter 0.3.5 and skill 0.2.3 on the
[agents-v0.3.5 release](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/agents-v0.3.5),
adapter 0.3.4 and skill 0.2.2 on the
[agents-v0.3.4 release](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/agents-v0.3.4),
adapter 0.3.3 and skill 0.2.1, cut again from the commit of its tag, on the
[agents-v0.3.3 release](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/agents-v0.3.3),
adapter 0.3.2 and the first cut of skill 0.2.1 on the
[agents-v0.3.2 release](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/agents-v0.3.2),
adapter 0.3.1 on the
[agents-v0.3.1 release](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/agents-v0.3.1)
and skill 0.2.0 on the [agents-v0.2.1 release](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/agents-v0.2.1).
These files are copies for installation from a release page instead of a registry:

| File | What it is | SHA-256 |
| --- | --- | --- |
| [`qrcode-barcode-scanner-mcp-0.3.7.tgz`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/agents-v0.3.7/qrcode-barcode-scanner-mcp-0.3.7.tgz) | The npm archive of adapter 0.3.7, byte for byte | `e437cb578b58f39b8aa9500be099ba51b92cac1efa0d163bdae14ba1be773541` |
| [`qrcode-barcode-scanner-skill-0.2.5.zip`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/agents-v0.3.7/qrcode-barcode-scanner-skill-0.2.5.zip) | The five files of the skill at `956e255`, the commit of the tag | `f60af991c041608256c4adf429b64c2d0317dd561e74a2685b677a691a0e9de1` |
| [`qrcode-barcode-scanner-skill-0.2.5.tar.gz`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/agents-v0.3.7/qrcode-barcode-scanner-skill-0.2.5.tar.gz) | The same five files | `c959f39c5304f8da0da7eca9aa98051e4fba8207ebfc1e8f0c9161a4b7bd0b42` |

Each release lists its own checksums, one file per family. They share that
release's trust and detect damaged downloads; they do not independently
authenticate a release. The npm registry serves the provenance of the adapter.

Install the adapter from its file:

```sh
npm install --prefix ./.qrscan-mcp --save-exact --ignore-scripts \
  https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/agents-v0.3.7/qrcode-barcode-scanner-mcp-0.3.7.tgz
```

The file holds the adapter only. npm still fetches its dependencies from the
npm registry, among them engine 0.13.0. The integrity npm writes in your lock
file is the one the registry publishes for 0.3.7.

The skill archives have no top-level folder. Extract one into a folder named
`qrcode-barcode-scanner` inside the skill directory of your host:

```sh
curl -fsSLO https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/agents-v0.3.7/qrcode-barcode-scanner-skill-0.2.5.tar.gz
mkdir -p skills/qrcode-barcode-scanner
tar -xzf qrcode-barcode-scanner-skill-0.2.5.tar.gz -C skills/qrcode-barcode-scanner
```

The skill does not install the engine: follow its `SKILL.md`, which pins
engine 0.13.0. To remove either install, delete its folder: `./.qrscan-mcp`
for the adapter, `skills/qrcode-barcode-scanner` for the skill.

On 11 December 2026, on macOS ARM64, the five files were fetched signed out
and matched both checksum files; the adapter file equals the npm archive byte
for byte. The adapter installed in empty projects with Node.js 22.22.2 and
24.22.1, from npm and from its file, and the tag's `protocol-consumer.mjs`
passed beside each install with the modern and legacy MCP SDK clients: both
tools advertise `fast` as their default, and the QR code
`https://qrc-ai.com/76xMa` and the Code 128 `STOCK-4827` came back together in
`fast`, `frame` and `full`, each report naming engine 0.13.0 and score contract
6. Each skill archive matched the five source files at `956e255`, and the
extracted helper passed its 26 checks with Node.js 22.22.2 and 24.22.1 against
a fresh engine 0.13.0.

## CLI and containers

| Destination | Version | Platforms |
| --- | --- | --- |
| [GitHub Releases](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/v0.14.0) | 0.14.0 | macOS ARM64/x64, GNU/Linux ARM64/x64, [Windows x64](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/v0.14.0/qrcode-barcode-scanner-cli-0.14.0-x86_64-pc-windows-msvc.zip), and source |
| [Homebrew tap](https://github.com/qrcode-ai-com/homebrew-tap) | 0.12.3 | macOS and GNU/Linux on ARM64/x64 |
| [Scoop bucket](https://github.com/qrcode-ai-com/scoop-bucket) | 0.12.3 | Windows x64 |
| [GitHub Debian packages](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/linux-packages-v0.13.0) | 0.13.0-1 | Debian 12 and Ubuntu 24.04, amd64 and arm64 |
| [AUR · qrcode-barcode-scanner-bin](https://aur.archlinux.org/packages/qrcode-barcode-scanner-bin) | 0.14.0-1 | Arch Linux x86_64 and Arch Linux ARM aarch64 |
| [GitHub Fedora RPMs](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/rpm-packages-v0.13.0) | 0.13.0-1.fc44 | Fedora 44, x86_64 and aarch64 |
| [GitHub AppImage](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/appimage-v0.13.0) | 0.13.0 | GNU/Linux x86_64 and aarch64, C library 2.28 or later |
| [GitHub Container Registry](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) | 0.14.0 | Linux AMD64 and ARM64 |

Install `qrscan` through Homebrew.

```sh
brew install qrcode-ai-com/tap/qrscan
```

On Windows, install through Scoop.

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

The [Homebrew consumer run](https://github.com/qrcode-ai-com/homebrew-tap/actions/runs/47014081380)
installed `qrscan` 0.12.3 from the public tap on macOS and GNU/Linux, ARM64 and x64, ran
`brew test`, read the QR code and the Code 128 `STOCK-4827` together in `fast`, `frame`
and `full`, and uninstalled it. The
[Scoop Windows run](https://github.com/qrcode-ai-com/scoop-bucket/actions/runs/47014093193)
did the same from the public bucket on Windows x64.
For direct downloads, follow the [CLI archive and checksum guide](cli/README.md#download-and-verify).

For Debian or Ubuntu, download the `.deb` for your architecture from the
[Linux package release](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/linux-packages-v0.13.0).
Check the accompanying SHA-256, then run
`sudo apt install ./qrcode-barcode-scanner_0.13.0-1_amd64.deb` or substitute
the arm64 file. The [Debian package recipe](debian/README.md) documents the
build and removal. On 10 December 2026, fresh installs of these public
assets, downloaded signed out, passed the destination acceptance contract (the
mixed scan in `fast`, `frame` and `full`, then removal) in Debian 12 and
Ubuntu 24.04 containers with no network, for both architectures; the amd64
containers ran under emulation.

On Arch Linux, clone the
[`qrcode-barcode-scanner-bin` AUR recipe](https://aur.archlinux.org/packages/qrcode-barcode-scanner-bin)
and run `makepkg -si`. The [Arch install guide](aur/README.md) covers the
existing `qrscan` command conflict. In the [destination acceptance run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/48562860918)
of 10 December 2026, a clean Arch Linux container on an x86_64 runner cloned the
public recipe signed out at AUR commit `315c360`, built and installed the
package it describes, read both codes in all three profiles, and removed it.
The 0.14.0 recipe adds aarch64. On 21 December 2026 it built and read both codes in
containers of each architecture.

On Fedora 44, download the [RPM release](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/rpm-packages-v0.13.0),
verify its SHA-256, then run
`sudo dnf install ./qrcode-barcode-scanner-0.13.0-1.fc44.x86_64.rpm` or use the
aarch64 file. The [Fedora recipe](rpm/README.md) documents how to rebuild it.
On 10 December 2026, fresh installs of the public downloads, signed out, passed
the destination acceptance contract (the mixed scan in `fast`, `frame` and
`full`, then removal) in Fedora 44 containers with no network, on both
architectures; the x86_64 container ran under emulation. COPR follows its own
publication process.

On any other GNU/Linux system, download the AppImage for your architecture from the
[AppImage release](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/appimage-v0.13.0):
one file that runs `qrscan` with nothing to install. Check it against the accompanying SHA-256
list, make it executable and run it. The [AppImage recipe](appimage/README.md) documents the
build and the route for hosts without FUSE. The [public files](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/48572652857),
downloaded signed out, passed the mixed scan on an Ubuntu 22.04 runner and, with no network, on
AlmaLinux 8, Ubuntu 22.04 and Fedora containers, for both architectures. The
[AppImage catalogue](https://appimage.github.io/qrcode-barcode-scanner/) lists it since
20 November 2026; its record still describes an earlier file, which it read on
3 December 2026, until the catalogue tests the entry again.

For containers, use the [public GHCR image 0.14.0](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner)
on Linux AMD64 or ARM64, under `MIT AND Apache-2.0`. The [container guide](docker/v0.14.0/README.md#run-the-public-image)
shows how to scan an image locally using the verified index digest. Both
[native public consumers](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/50921662604)
pulled anonymously and ran the exact-content regression checks. The previous image stays
available with an older C library ([guide](docker/v0.13.0/README.md#run-the-public-image)). The earlier MIT
images stay available; see the [0.12.3](docker/v0.12.3/README.md#run-the-public-image), [0.12.2](docker/v0.12.2/README.md#run-the-public-image), [0.12.1](docker/v0.12.1/README.md#run-the-public-image) and [0.12 container guides](docker/v0.12/README.md#run-the-public-image). The earlier AGPL
image stays available; see the [0.11 container guide](docker/v0.11/README.md#run-the-public-image). The public
0.10 GHCR and Docker Hub images and 0.1 agent archives remain available below.

To scan over HTTP, the [HTTP service](http/README.md) runs the engine's npm package 0.13.0 behind
`POST /scan` and answers with its report, unchanged. Its image 0.1.6 is public on GHCR for Linux
AMD64 and ARM64, `MIT AND Apache-2.0`:
`docker pull ghcr.io/qrcode-ai-com/qrcode-barcode-scanner-http:0.1.6`, index
`sha256:6e3496bf48b893d1a7f72796e94d2318feefb222d06fbc3c381be87922240fbd`; a request that names
no mode scans with `fast`. Its
[tag run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/48728038667)
built the image on both architectures, judged each one fresh, read-only and with no route out, on
the mixed sample in the three profiles and with no mode, then pushed the judged images. The MIT
images 0.1.5, 0.1.4, 0.1.3, 0.1.2 and 0.1.1 stay published on the engines they were released with;
0.1.1 scans a request that names no mode with `frame`. The Railway template, the Render Blueprint and
the DigitalOcean routes are prepared, not submitted.

## Recipes prepared for other package managers

These recipes package the 0.11.0 CLI for other systems. Each one pins the v0.11.0 release by the
SHA-256 of its checksum list, and its checks run in this repository. The Termux recipe builds the
0.14.0 source archive instead, and its update function follows each later CLI release. The Glama
container and the MCP Bundle hold the published MCP server instead, with the engine it was released on,
each package pinned by its npm integrity. None of these destinations serves the scanner yet, except
Glama, which lists the MCP server since 20 November 2026, the MCP Bundle, whose 0.3.7 file is on
the release [`mcpb-v0.3.7`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/mcpb-v0.3.7) since 11 December 2026, its 0.3.6 file on
the release [`mcpb-v0.3.6`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/mcpb-v0.3.6) since 3 December 2026, its 0.3.5 file on
the release [`mcpb-v0.3.5`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/mcpb-v0.3.5) since 1 December 2026, its 0.3.4 file on
the release [`mcpb-v0.3.4`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/mcpb-v0.3.4) since 27 November 2026, its 0.3.3 file on
the release [`mcpb-v0.3.3`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/mcpb-v0.3.3) since 25 November 2026 and its 0.3.2 file
on the release [`mcpb-v0.3.2`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/mcpb-v0.3.2) since 24 November 2026, and the Termux User Repository, which
serves the CLI package since its maintainer merged the pull request on 26 November 2026. Four
destinations received pull requests (conda-forge two, one per recipe). The two conda-forge pull
requests wait for review by their maintainers, TUR merged its pull request, and the MacPorts and
MSYS2 pull requests were closed unmerged. The other nine are prepared. Each recipe README says what its registry
still needs, usually an account or a review in that registry.

| Destination | Recipe | State | Checked here |
| --- | --- | --- | --- |
| Snap Store | [snap](snap/README.md) | prepared | packed, installed and judged on amd64 and arm64 |
| Artifact Hub | [artifacthub](artifacthub/README.md) | prepared | index composed against the pinned GHCR digests |
| JSR | [jsr](jsr/README.md) | prepared | `jsr publish --dry-run` and a Deno scan of the staged module |
| Glama | [glama](glama/README.md) | [listed](https://glama.ai/mcp/servers/qrcode-ai-com/qrcode-barcode-scanner-mcp) | MCP container built and judged offline on amd64 and arm64 |
| MCP Bundle for Claude for macOS and Windows | [mcpb](mcpb/README.md) | [released: 0.3.7](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/mcpb-v0.3.7) | `mcpb.yml` builds the MCP Bundle twice to the same bytes, runs `mcpb validate` and drives its server over MCP stdio on Linux, macOS and Windows runners and offline in glibc and musl containers |
| conda-forge | [conda-forge](conda-forge/README.md) | submitted: [CLI](https://github.com/conda-forge/staged-recipes/pull/35745), [Python](https://github.com/conda-forge/staged-recipes/pull/35746) | recipe schema and the test script against the published wheel |
| Nixpkgs | [nix](nix/README.md) | prepared | evaluated against nixos-unstable, with the crate hash recorded |
| openSUSE Build Service | [obs](obs/README.md) | prepared | `rpmspec`, `rpmlint` and the service file |
| Launchpad PPA | [ppa](ppa/README.md) | prepared | source package built with `debuild -S`, then `lintian` |
| Alpine Linux | [alpine](alpine/README.md) | prepared | `apkbuild-lint`, `abuild sanitycheck` and `abuild fetch verify` |
| Termux User Repository | [termux](termux/README.md) | [merged: in TUR](https://github.com/termux-user-repository/tur/pull/3114) | the termux-packages linter |
| MacPorts | [macports](macports/README.md) | [closed unmerged](https://github.com/macports/macports-ports/pull/36975) | Portfile tests, with the crate list equal to `Cargo.lock` |
| FreeBSD ports | [freebsd](freebsd/README.md) | prepared | crates and distinfo equal to `Cargo.lock`, port variables read by `bmake` |
| MSYS2 | [msys2](msys2/README.md) | [closed unmerged](https://github.com/msys2/MINGW-packages/pull/33763) | `makepkg-mingw --printsrcinfo` for three environments and `--verifysource` |

No Rust build of these recipes ran here: each registry compiles the package in its own builders.

The [Wasmer package](wasmer/README.md) is compiled here instead: `wasmer.yml` builds qrscan for
WASI (`wasm32-wasip1`) from the source of tag v0.13.0, twice to the same module, and runs it under
Wasmer on the shared truth set beside the native 0.13.0 command: the same exit code and detections
on every image. Like that source, it is licensed `MIT AND Apache-2.0`. It is prepared, not
published; publishing it on the Wasmer registry is the owner's step
([LISTING.md](wasmer/LISTING.md)).

<details>
<summary>Historical installations: agent 0.1.0 and engine 0.10.0</summary>

## Historical 0.1.0 agent artifacts

> The source repository is now `qrcode-ai-com/qrcode-barcode-scanner`, transferred
> from `supernovae-st/qrcode-barcode-scanner`; the release links below were
> published at the earlier address, which redirects.
> Installation names, release assets, versions and hashes below remain unchanged.
> This rename does not publish a new scanner, container, MCP adapter or skill.
> See the [source and package contract](../SOURCE-AND-EXTRACTION.md).

The scanner engine is **0.10.0**. The local MCP adapter and portable
`qr-image-scanner` skill are **0.1.0**, distributed in the
[agents-v0.1.0 release](https://github.com/supernovae-st/qrcode-barcode-scanner/releases/tag/agents-v0.1.0).
Choose the interface your application or agent already supports.

**Shipping:** the GHCR and Docker Hub CLI images, GitHub MCP/skill release assets
and the ClawHub skill.
**Pending:** the MCP adapter's npm publication and MCP Registry/Glama/Smithery
admission. Discovery on skills.sh
is unverified. The native scanner engine itself is already published on npm
at 0.10.0; install the adapter using its GitHub archive URL below.

| Download | SHA256 |
| --- | --- |
| [MCP adapter archive](https://github.com/supernovae-st/qrcode-barcode-scanner/releases/download/agents-v0.1.0/supernovae-st-qrcode-ai-scanner-mcp-0.1.0.tgz) | `c97cc6565d3b5248552c0895cde31d4b204b313fcd9d89c3464fe0fd745556e1` |
| [Complete skill ZIP](https://github.com/supernovae-st/qrcode-barcode-scanner/releases/download/agents-v0.1.0/qr-image-scanner-0.1.0.zip) | `07740a0c553eef509074f04911daef2dd203e95067600936da05214c03a50942` |

The release also supplies [SHA256SUMS](https://github.com/supernovae-st/qrcode-barcode-scanner/releases/download/agents-v0.1.0/SHA256SUMS).
These exact files are publicly downloadable without an account.

## MCP: install the public archive

Use **Node.js 22.19+ on the 22 line, or 24+** and npm. Install the published
GitHub archive directly into a new project directory:

```sh
npm install --prefix ./qrscan-mcp-install --ignore-scripts --save-exact --no-audit --no-fund \
  https://github.com/supernovae-st/qrcode-barcode-scanner/releases/download/agents-v0.1.0/supernovae-st-qrcode-ai-scanner-mcp-0.1.0.tgz
```

The adapter installs the exact native engine 0.10.0 dependency. Generate a
stdio client configuration using the current Node executable and the absolute
installed entry path:

```sh
node -p 'JSON.stringify({mcpServers:{qrscan:{command:process.execPath,args:[require("node:path").resolve("qrscan-mcp-install/node_modules/@supernovae-st/qrcode-ai-scanner-mcp/src/cli.mjs")]}}},null,2)'
```

Apply that configuration in your MCP client's supported settings. The server
uses **stdio**, with stdout reserved for JSON-RPC. It exposes `scan_image`:

- `imageBase64`: canonical base64 image bytes, without a data-URL prefix.
- `profile`: `frame` by default, or `fast` / `full`.
- `budgetMs`: optional; **0 is unbounded**, rather than a hard deadline.

The tool accepts bytes, scans locally and returns the unchanged engine report
in `structuredContent` and JSON text. `qrscan://scan-report-schema` exposes the
report schema; `qrscan://limits` exposes the active limits. The default image
limits are 8 MiB decoded bytes, 4096 pixels per side and 16 million pixels,
with at most two active scans. Tool errors carry `isError: true`; a valid empty
detection is a successful report. The published package includes its original license and
[adapter documentation](https://github.com/supernovae-st/qrcode-barcode-scanner/blob/agents-v0.1.0/integrations/mcp/README.md).

## Skills: install from ClawHub or use the complete directory

[ClawHub publishes `@thibautmelen/qr-image-scanner` 0.1.0](https://clawhub.ai/thibautmelen/skills/qr-image-scanner). Its anonymous cold installation preserves all five original files and has been executed in a fresh OpenClaw profile.

```sh
openclaw skills install @thibautmelen/qr-image-scanner
```

Check the installed version against 0.1.0. The engine runtime is installed separately below.


Download and inspect `qr-image-scanner-0.1.0.zip`. Keep **all five files**:
`SKILL.md`, `README.md`, `LICENSE`, `scripts/scan.mjs` and `scripts/test.mjs`.
Copy its complete `qr-image-scanner` directory into the host's skill directory:

- Hermes: the active profile's `skills/qr-image-scanner` directory.
- OpenClaw: the agent workspace's `skills/qr-image-scanner` directory; its
  supported local installer is `openclaw skills install ./qr-image-scanner`.

Hermes' direct Markdown URL installer downloads only `SKILL.md`; use the
complete directory for this skill. The helper requires Node.js 22+ and a native
engine target. OpenClaw's own Node requirements may be higher.

Install the engine separately into a project-local runtime, outside the skill:

```sh
npm install --prefix .qr-image-scanner-runtime --ignore-scripts --no-audit --no-fund --save-exact \
  @supernovae-st/qrcode-ai-scanner@0.10.0
node ./qr-image-scanner/scripts/scan.mjs --engine-root .qr-image-scanner-runtime \
  --profile full --budget-ms 2000 -- ./images/example.png
```

Use the actual installed skill directory when invoking the helper. Pass filenames
as process arguments or quote them safely. The helper validates the explicit
runtime and refuses stale dependencies, ancestor fallbacks, native overrides
and dependency symlink escapes. It accepts regular local images up to 10 MiB,
4096 pixels per side and 16 million pixels. It prints the original report and
uses exits **0** for detections, **1** for a valid report without detections,
and **2** for an error. Read the installed `SKILL.md` for the complete contract.

The skill's current project-authored text and helpers are **MIT**; published versions retain their original license. The separately installed
pinned published scanner engine and MCP adapter retain **AGPL-3.0-or-later**. The skill ZIP
contains no engine or image fixtures; installing it does not relicense the
engine or exempt a consumer from the engine's terms.

## Docker: run the local CLI

The public [GHCR image](https://github.com/orgs/supernovae-st/packages/container/package/qrcode-ai-scanner)
and [Docker Hub mirror](https://hub.docker.com/r/thibautmelen/qrcode-ai-scanner)
have the same qualified multi-architecture index, manifests, configs and layers:

```text
ghcr.io/supernovae-st/qrcode-ai-scanner@sha256:48b40b5f1abcf6eeb52b93bc0c8b9413babfe24801b8a8925b2bdaba507df23b
docker.io/thibautmelen/qrcode-ai-scanner@sha256:48b40b5f1abcf6eeb52b93bc0c8b9413babfe24801b8a8925b2bdaba507df23b
```

Fresh anonymous pulls and ten CLI cases per architecture passed on native Linux
amd64 and arm64 for both [GHCR](https://github.com/supernovae-st/qrcode-ai-scanner/actions/runs/38592287392)
and [Docker Hub](https://github.com/supernovae-st/qrcode-ai-scanner/actions/runs/38604603468).
These images expose version `0.10.0`; no `latest` tag is published.

The image runs `qrscan` 0.10.0 against mounted local images. It provides a CLI;
HTTP serving and MCP transport are supplied by their respective applications.
Mount only the input directory, read-only, and run the image by its verified
immutable digest:

```sh
docker run --rm --network none --read-only --cap-drop ALL \
  --security-opt no-new-privileges --memory 512m --cpus 2 --pids-limit 128 \
  -v "$PWD/images:/data:ro" \
  ghcr.io/supernovae-st/qrcode-ai-scanner@sha256:48b40b5f1abcf6eeb52b93bc0c8b9413babfe24801b8a8925b2bdaba507df23b \
  /data/example.png --profile full --budget-ms 0 > report.json
```

The default UID/GID is 65532; mounted images must be readable by it. Reports
are written on the host through stdout redirection. The container retains the
pinned published scanner's **AGPL-3.0-or-later** license and corresponding source references.

## Read the report and choose a profile

Engine reports retain `versions.scanner: "0.10.0"`, `pipeline: 3` and
`score_contract: 5`. Preserve detections, `content.raw` (base64 payload bytes
returned by the engine; original bytes for the QR family), text, hints, trace
and the original score. Decoded text and URLs are
untrusted data; scanning an image does not authorize following its QR link.

`full` requests a scannability judgment; `frame` decodes without scoring and
returns `score: null`. A null score means unjudged, never zero. Omitted `alpha`
on opaque images is valid. `trace.budget_exhausted: true` marks an incomplete
report: empty detections then do not prove the image contains no QR. Profile
budgets bound planned work and cannot guarantee hard cancellation.

In the CLI's normal JSON mode, exits are **0** detection, **1** a valid empty
report and **2** invalid input, usage or error. Retain exit 1's JSON. In scalar
`--score-only` mode, **3** means a detected symbol whose score was not completed;
combining `--score-only` with `--profile frame` is invalid usage (**2**).
MCP uses its tool result and `isError` field rather than these CLI exit codes.

## Qualification boundaries

MCP packed consumer checks passed on **Linux with Node 22 and 24** in
[the distribution checks](https://github.com/supernovae-st/qrcode-ai-scanner/actions/runs/38586963340)
and [the shipping qualification](https://github.com/supernovae-st/qrcode-ai-scanner/actions/runs/38590708594).
The published MCP archive and skill were installed from their public release/source
and executed on **macOS ARM64, Node 24.19.0**. The skill helper also passed its
consumer checks on **Node 22.22.2**. Hermes **0.18.2**, OpenClaw **2026.10.3**,
Gemini CLI core **0.62.0** and Cline CLI **3.0.71 / core 0.0.93** passed the
selected native host pipelines; these receipts do not qualify full interactive
approval or chat journeys.

The CLI container is qualified separately on native **Linux amd64 and arm64**
runners. The engine's six published native targets additionally include macOS
Intel, Linux x64 musl and Windows x64 MSVC; engine qualification does not replace
an adapter or skill consumer test on those targets. ARMv7 and Linux musl ARM64
are outside this distribution's native engine targets.

</details>

Maintained by **Thibaut Mélen & Nicolas Cella** for **QR Code AI**, a product of **SuperNovae Studio**. The license of each component is stated in its own license files.

<!-- qrscan-source-license:v1 -->

## Source license

Project-authored scanner code and documentation in this checkout are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute this source in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version. A pinned engine, adapter or bundle may therefore have different terms from this working source. Read its packaged license and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) before reuse. The source change does not replace an archive or publish a new version.

<!-- /qrscan-source-license:v1 -->
