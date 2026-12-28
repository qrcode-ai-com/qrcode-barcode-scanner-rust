<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-cli-dark.gif?v=42c69ec66215">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-cli-light.gif?v=b05b1c90c0a4" alt="QR Code &amp; Barcode Scanner CLI: qrscan commands in a terminal, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/destinations-dark.png?v=4e98aec48850">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/destinations-light.png?v=48bc26cd130f" alt="Where the scanner is published and listed: crates.io, npm, PyPI, Go, Homebrew, Scoop, GitHub Releases, Debian, Arch Linux, Fedora, AppImage, a container image, MCP, OpenClaw, jsDelivr, UNPKG, esm.sh, docs.rs, deps.dev, Libraries.io, Lib.rs, the GitHub Marketplace, the Visual Studio Marketplace, the Obsidian community plugins, the Comfy Registry and Glama" width="100%">
    </picture>
  </a>
</p>

# Scanner downloads and package registries

Choose between an in-process language package, a browser module, the standalone qrscan command and an agent integration according to where the image is handled. A registry upload, a catalogue listing and a clean installation are separate facts; the route descriptions below retain those distinctions. Native optional npm dependencies are selected by their parent package rather than installed as independent SDKs.

The [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) are QR Code AI’s browser scanning entry points. For the corresponding development route, the [QR code scanner SDK guide](https://qrcode-ai.com/en-US/qr-code-scanner/sdk) and [barcode scanner SDK guide](https://qrcode-ai.com/en-US/barcode-scanner/sdk) connect this documentation to the two product journeys. If a product page is unavailable, the instructions and references in this README remain the starting point for this source directory.

To prepare a known image to validate the installation route you chose, use the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator). Keep the original payload with the exported image so that you can compare the scan result with the value you intended to encode.

To read one label by hand, you need none of these packages. The [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) and the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) are free on iPhone and Android, with no account to create.

Choose an installation route for scanner engine 0.16.0. These packages scan QR
codes and barcodes locally and return the engine's report.

To try the engine locally in a browser, use the [WASM image example](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/crates/qrcode-ai-scanner-wasm/examples/README.md#scan-an-image-headlesshtml).

[Runtime packages](#published-runtime-packages) · [Packages that drive the CLI](#packages-that-drive-the-installed-cli)
· [CLI and containers](#cli-and-containers)
· [Browser CDNs and indexes](#browser-cdns-and-package-indexes) · [Agent integrations](#published-agent-integrations)

## Published runtime packages

| Runtime | Package | Version |
| --- | --- | --- |
| Rust | [`qrcode-barcode-scanner`](https://crates.io/crates/qrcode-barcode-scanner/0.16.0) | 0.16.0 |
| CLI | [`qrcode-barcode-scanner-cli`](https://crates.io/crates/qrcode-barcode-scanner-cli/0.16.0) | 0.16.0 |
| Node.js | [`@qrcode-ai-com/qrcode-barcode-scanner`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner/v/0.16.0) | 0.16.0 |
| Browser WASM | [`@qrcode-ai-com/qrcode-barcode-scanner-wasm`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm/v/0.16.0) | 0.16.0 |
| Python | [`qrcode-barcode-scanner`](https://pypi.org/project/qrcode-barcode-scanner/0.16.0/) | 0.16.0 |
| Ruby | [`qrcode-barcode-scanner`](https://rubygems.org/gems/qrcode-barcode-scanner/versions/0.16.0-x86_64-linux-gnu) | 0.16.0 |

See the [runtime quick starts](../README.md#get-started) for install commands
and examples. The Node.js package selects the matching native dependency
automatically from these six packages, all at **0.16.0**.

- macOS · [`darwin-arm64`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-darwin-arm64/v/0.16.0) · [`darwin-x64`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-darwin-x64/v/0.16.0)
- Linux · [`linux-arm64-gnu`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-linux-arm64-gnu/v/0.16.0) · [`linux-x64-gnu`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-linux-x64-gnu/v/0.16.0) · [`linux-x64-musl`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-linux-x64-musl/v/0.16.0)
- Windows · [`win32-x64-msvc`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-win32-x64-msvc/v/0.16.0)

## Packages that drive the installed CLI

These packages hold no decoder. Each one starts the `qrscan` command you installed
([CLI and containers](#cli-and-containers)) and returns its JSON report unchanged. One scan is
one process.

| Language | Package | Version | Works with |
| --- | --- | --- | --- |
| Go | [`github.com/qrcode-ai-com/qrcode-barcode-scanner-go`](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go@v0.16.0) | 0.16.0 | `qrscan` 0.13.0 and every later 0.x release |
| PHP | [`qrcode-ai-com/qrcode-barcode-scanner`](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner#v0.16.0) | 0.16.0 | `qrscan` 0.13.0 and every later 0.x release |

```sh
go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest
```

The Go package needs Go 1.24 or later, uses the standard library only and has no C code. Its
guide is [`bindings/go`](../bindings/go/README.md). It is served from its own repository,
[`qrcode-ai-com/qrcode-barcode-scanner-go`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-go),
which is generated from this one and never edited by hand. Version 0.11.0 was installed through
the public Go proxy in an empty module, on Linux, macOS and Windows, and read the mixed fixture
in the three profiles.

```sh
composer require qrcode-ai-com/qrcode-barcode-scanner
```

The PHP package needs PHP 8.2 or later with `proc_open` enabled and the JSON extension, which
PHP 8 always includes; it depends on no other Composer package. Its guide is [`bindings/php`](../bindings/php/README.md). Packagist reads it from its own repository,
[`qrcode-ai-com/qrcode-barcode-scanner-php`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-php),
which is generated from this one and never edited by hand. Version 0.11.0 was installed from
Packagist with Composer 2 in an empty project, then, with PHP 8.4 and the 0.11.0 `qrscan` release
archive for Linux ARM64, it read the mixed fixture in the three profiles.

<!-- qrcode-ai-readme-actions:v2 -->

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=Where%20do%20I%20download%20this%20scanner%20for%20my%20language%20or%20my%20system%2C%20and%20which%20command%20installs%20it%3F%20This%20is%20about%20Scanner%20downloads%20and%20package%20registries%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Choose%20between%20an%20in-process%20language%20package%2C%20a%20browser%20module%2C%20the%20standalone%20qrscan%20command%20and%20an%20agent%20integration%20according%20to%20where%20the%20image%20is%20handled.%20A%20registry%20upload%2C%20a%20catalogue%20listing%20and%20a%20clean%20installation%20are%20separate%20facts%3B%20the%20route%20descriptions%20below%20retain%20those%20distinctions.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=Where%20do%20I%20download%20this%20scanner%20for%20my%20language%20or%20my%20system%2C%20and%20which%20command%20installs%20it%3F%20This%20is%20about%20Scanner%20downloads%20and%20package%20registries%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Choose%20between%20an%20in-process%20language%20package%2C%20a%20browser%20module%2C%20the%20standalone%20qrscan%20command%20and%20an%20agent%20integration%20according%20to%20where%20the%20image%20is%20handled.%20A%20registry%20upload%2C%20a%20catalogue%20listing%20and%20a%20clean%20installation%20are%20separate%20facts%3B%20the%20route%20descriptions%20below%20retain%20those%20distinctions.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=Where%20do%20I%20download%20this%20scanner%20for%20my%20language%20or%20my%20system%2C%20and%20which%20command%20installs%20it%3F%20This%20is%20about%20Scanner%20downloads%20and%20package%20registries%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Choose%20between%20an%20in-process%20language%20package%2C%20a%20browser%20module%2C%20the%20standalone%20qrscan%20command%20and%20an%20agent%20integration%20according%20to%20where%20the%20image%20is%20handled.%20A%20registry%20upload%2C%20a%20catalogue%20listing%20and%20a%20clean%20installation%20are%20separate%20facts%3B%20the%20route%20descriptions%20below%20retain%20those%20distinctions.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=Where%20do%20I%20download%20this%20scanner%20for%20my%20language%20or%20my%20system%2C%20and%20which%20command%20installs%20it%3F%20This%20is%20about%20Scanner%20downloads%20and%20package%20registries%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Choose%20between%20an%20in-process%20language%20package%2C%20a%20browser%20module%2C%20the%20standalone%20qrscan%20command%20and%20an%20agent%20integration%20according%20to%20where%20the%20image%20is%20handled.%20A%20registry%20upload%2C%20a%20catalogue%20listing%20and%20a%20clean%20installation%20are%20separate%20facts%3B%20the%20route%20descriptions%20below%20retain%20those%20distinctions.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
Where do I download this scanner for my language or my system, and which command installs it? This is about Scanner downloads and package registries, part of the open-source QR Code & Barcode Scanner by QR Code AI. Provided README context (verify against the sources): Choose between an in-process language package, a browser module, the standalone qrscan command and an agent integration according to where the image is handled. A registry upload, a catalogue listing and a clean installation are separate facts; the route descriptions below retain those distinctions. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/sdk https://qrcode-ai.com/en-US/barcode-scanner/sdk https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Browser CDNs and package indexes

- Browser WASM **0.16.0** from npm · [jsDelivr](https://cdn.jsdelivr.net/npm/@qrcode-ai-com/qrcode-barcode-scanner-wasm@0.16.0/auto.js) · [UNPKG](https://unpkg.com/@qrcode-ai-com/qrcode-barcode-scanner-wasm@0.16.0/auto.js) · [esm.sh](https://esm.sh/@qrcode-ai-com/qrcode-barcode-scanner-wasm@0.16.0/auto).
- API documentation and package metadata for **0.16.0** · [docs.rs](https://docs.rs/qrcode-barcode-scanner/0.16.0/qrcode_barcode_scanner/) · [deps.dev](https://deps.dev/npm/%40qrcode-ai-com%2Fqrcode-barcode-scanner/0.16.0) · [Libraries.io](https://libraries.io/npm/@qrcode-ai-com%2Fqrcode-barcode-scanner) · [Lib.rs](https://lib.rs/crates/qrcode-barcode-scanner).

The CDNs serve the npm browser package. The indexes describe the packages
published to npm or crates.io.

## Published agent integrations

These independently versioned integrations reuse a published native engine:
the MCP adapter 0.4.4 runs `@qrcode-ai-com/qrcode-barcode-scanner@0.16.0`, licensed
`MIT AND Apache-2.0 AND ISC`. ClawHub serves the skill 0.2.12 and the bundle 0.2.12,
which sets up MCP 0.4.4, both on engine 0.16.0. Choose the interface your application or agent already
supports:

| Integration | Public package | Install |
| --- | --- | --- |
| MCP stdio adapter | [`@qrcode-ai-com/qrcode-barcode-scanner-mcp@0.4.4`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-mcp/v/0.4.4) | `npm install --save-exact --ignore-scripts @qrcode-ai-com/qrcode-barcode-scanner-mcp@0.4.4` |
| Portable skill | [`qrcode-barcode-scanner@0.2.12`](https://clawhub.ai/qrcode-ai-com/skills/qrcode-barcode-scanner) | `clawhub install qrcode-barcode-scanner --version 0.2.12` |
| OpenClaw plugin bundle | [`@qrcode-ai-com/qrcode-barcode-scanner@0.2.12`](https://clawhub.ai/qrcode-ai-com/plugins/qrcode-barcode-scanner) | `openclaw plugins install clawhub:@qrcode-ai-com/qrcode-barcode-scanner@0.2.12` |
| Pi package, with the MCP adapter and the skill | [`@qrcode-ai-com/pi-qrcode-barcode-scanner@0.1.4`](https://www.npmjs.com/package/@qrcode-ai-com/pi-qrcode-barcode-scanner) | `pi install npm:@qrcode-ai-com/pi-qrcode-barcode-scanner` |

MCP adapter 0.4.4 passed fresh public npm installations on **Linux x64 with
Node.js 22 and 24** in its [release run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/52205000530) on 28 December 2026,
published through GitHub Trusted Publishing from its tag `agents-v0.4.4` with npm
provenance. On the same day the public archive, installed in an empty folder on macOS ARM64,
read the five codes of [`market.jpg`](../docs/assets/scenes/README.md) with `scan_file` and the profile `full`.
Its `scan_file` reads the project open in the client without a setting, and each answer
lists the codes first and says when codes may be missing.

The adapters 0.3.2 to 0.4.4, the skills 0.2.1 to 0.2.12 and engines 0.12.0 to 0.12.3 are MIT; adapter 0.3.1 with engine 0.11.0
keeps AGPL-3.0-or-later, and skill and bundle 0.2.0 keep MIT-0. Engine 0.16.0 is
`MIT AND Apache-2.0 AND ISC`. ClawHub labels every skill
MIT-0, so its page shows skills 0.2.1 to 0.2.12 as MIT-0; their files carry the MIT License.
The npx acceptance workflow also checks Linux and macOS from an empty home.

Bundle 0.2.12 and skill 0.2.12 were published on ClawHub on 28 December 2026, from the commit of
`agents-v0.4.4`. ClawHub gives the SHA-256 of the archive built from that commit for the
bundle, and an install of the skill in an empty folder gave its five files byte for byte. The bundle has not been run in OpenClaw here yet.

Bundle 0.2.8, published on ClawHub on 22 December 2026, holds the skill 0.2.6 and
sets up MCP 0.4.0 on engine 0.14.0. Its archive, downloaded without an account, equals the
published file (SHA-256 `9f5cb2dcc55cca6584647018c2aecf02b128b0b26774d3c0a0c487a04ccdb065`), and its
14 files equal the commit of `agents-v0.4.0`; it has not been run in OpenClaw here yet.
ClawHub published the skill 0.2.6 and then the skill 0.2.7 on the same day; an anonymous
`clawhub install` of 0.2.7 gave the five files of `skill-v0.2.7` byte for byte.
Other clients and native engine targets need their own installed-consumer checks.

Read the [MCP installation and stdio configuration](../integrations/mcp/),
[portable skill instructions](../skills/qrcode-barcode-scanner/) or
[bundle setup](../integrations/openclaw/) before activation. Bundle 0.2.8 installs
its exact adapter dependency (MCP 0.4.0) through explicit setup. The adapter, skill and
bundle are versioned separately from the engine; adapter patch releases need
not change the other integration versions.

The [Official MCP Registry lists adapter 0.4.4](https://registry.modelcontextprotocol.io/?q=qrcode-barcode-scanner)
under `io.github.qrcode-ai-com/qrcode-barcode-scanner`, as its latest version. Its entry points to the
npm package and to the MCP Bundle, both at 0.4.4. Its separate publication completed in
[run 52226057249](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/52226057249) on 28 December 2026, and on that day its exact-version and
latest records both named the two packages over stdio and matched the `server.json` of `agents-v0.4.4`. Each additional client or catalogue has its own acceptance checks.

<details>
<summary><strong>Earlier versions and the checks each one passed</strong></summary>

**MCP adapter.**

MCP adapter 0.4.0 passed fresh public npm installations on **Linux x64 with
Node.js 22 and 24** in its [release run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/50945103400) on 22 December 2026,
published through GitHub Trusted Publishing from its tag `agents-v0.4.0` with npm
provenance. It runs engine 0.14.0. Its `scan_file` reads the project open in the client
without a setting, and each answer lists the codes first and says when codes may be missing.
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
engine, tools and report contract are unchanged.

**Skill and OpenClaw bundle.**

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
ClawHub served the skill 0.2.4 from that day; an anonymous `clawhub install` of it
gave the five files of `agents-v0.3.6` byte for byte.
Bundle 0.2.7, published on ClawHub on 11 December 2026, holds the skill 0.2.5 and
sets up MCP 0.3.7 on engine 0.13.0. ClawHub served the skill 0.2.5 from that day; on
22 December 2026 an anonymous `clawhub install` of it gave the five files of `agents-v0.3.7`
byte for byte, beside ClawHub's own records.

Bundle 0.2.7 installs MCP 0.3.7,
bundle 0.2.6 installs MCP 0.3.6,
bundle 0.2.5 installs MCP 0.3.5,
bundle 0.2.4 installs MCP 0.3.4, bundles 0.2.3 and 0.2.2 install MCP 0.3.3,
bundle 0.2.1 installs MCP 0.3.2 and bundle 0.2.0 installs MCP 0.2.0.

**Official MCP Registry.**

The entry for 0.4.1 was published in [run 51273827498](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/51273827498) on 23 December 2026.
The entry for 0.3.7 was published in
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

**Release files.**

The earlier files stay where they were published:
adapter 0.4.0 and skill 0.2.6 on the
[agents-v0.4.0 release](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/agents-v0.4.0),
adapter 0.3.7 and skill 0.2.5 on the
[agents-v0.3.7 release](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/agents-v0.3.7),
adapter 0.3.6 and skill 0.2.4 on the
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

</details>

### Connect the published MCP adapter to OpenCode

From your working directory, install the pinned adapter and register it as a
[local OpenCode MCP server](https://opencode.ai/docs/mcp-servers/#local). Keep
the install directory in place because OpenCode stores its absolute path.

```sh
npm install --prefix ./.qrscan-mcp --save-exact --ignore-scripts \
  @qrcode-ai-com/qrcode-barcode-scanner-mcp@0.4.4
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

From the project directory, install skill 0.2.12 from the tag `v0.3.12` of the
[plugin repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin), which holds the
skill files of `agents-v0.4.4` and downloads in seconds. The
[skill README at that tag](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin/blob/v0.3.12/skills/qrcode-barcode-scanner/README.md)
shows how to install its engine, `@qrcode-ai-com/qrcode-barcode-scanner@0.16.0`,
and run the helper.

```sh
DISABLE_TELEMETRY=1 npx --yes skills@1.12.2 add \
  https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin/tree/v0.3.12/skills/qrcode-barcode-scanner \
  --skill qrcode-barcode-scanner --agent codex --copy --yes
```

To remove the skill from the project, run:

```sh
DISABLE_TELEMETRY=1 npx --yes skills@1.12.2 remove qrcode-barcode-scanner --agent codex --yes
```

On 28 December 2026, Skills CLI 1.12.2 installed skill 0.2.12 this way in an empty project on macOS
ARM64 with Node.js 22.22.2, in a few seconds. All five files matched `agents-v0.4.4` byte for byte,
and `skills-lock.json` recorded the commit of the tag. The helper read the QR payload and Code 128
`STOCK-4827` of one picture together in `fast`, `frame` and `full` with engine 0.16.0. Removal left an
empty `.agents/skills` and a `skills-lock.json` listing no skills. This repository holds the same
skill, but a clone of it is much larger: the same day, the CLI gave up on it after five minutes.

On 26 December 2026, Skills CLI 1.10.1 installed skill 0.2.11 from this repository in an empty project on macOS ARM64
with Node.js 24.19.0. The CLI cloned the pinned tree from GitHub over HTTPS at the release commit.
All five files in `.agents/skills/qrcode-barcode-scanner` matched the tag byte for byte, and
`skills-lock.json` recorded that commit. Skill 0.2.9 installed the same way on 23 December 2026: its
helper read the QR payload and Code 128 `STOCK-4827` of one picture together in `fast`, `frame` and
`full` with engine 0.14.1, and removal deleted the directory and left an empty `.agents/skills` and a
`skills-lock.json` listing no skills. Skill 0.2.7 installed the same way
on 22 December 2026 from the commit of `skill-v0.2.7`. On 4 December 2026, the
same CLI installed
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

### Install the portable skill with the Skills CLI

The plugin repository serves the current skill to any agent that the Skills CLI knows:

```sh
npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner
```

On 28 December 2026, Skills CLI 1.12.2 installed skill 0.2.12 from it into an empty folder on macOS
ARM64, in four seconds. All five files equal the `agents-v0.4.4` release.

The [publisher site](https://qrcode-ai-com.github.io/) serves the same skill, for agents that look
for one on a site: `npx skills add https://qrcode-ai-com.github.io --skill qrcode-barcode-scanner`.
On 23 December 2026, Skills CLI 1.10.1 installed skill 0.2.9 from it into an empty folder on macOS
ARM64, for Claude Code. All five files equal the `agents-v0.4.1` release, and the helper read the
five codes of the [market picture](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/docs/assets/scenes)
in `full` with engine 0.14.1.

### Install the portable skill in Hermes

Hermes Agent installs the skill from its GitHub path. No account is needed:

```sh
hermes skills install qrcode-ai-com/qrcode-barcode-scanner-rust/skills/qrcode-barcode-scanner
```

Hermes follows the default branch: this form has no way to pin a commit. It
copies `SKILL.md`, `README.md`, `LICENSE`, `references/report.md` and
`scripts/scan.mjs` into `<HERMES_HOME>/skills/qrcode-barcode-scanner`. The
skill does not install the engine: follow its `SKILL.md` to install the
engine it pins into a project-local runtime directory. The default branch holds
skill 0.2.12, which pins `@qrcode-ai-com/qrcode-barcode-scanner@0.16.0`.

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

The [agents-v0.4.4 release](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/agents-v0.4.4)
carries the MCP adapter 0.4.4 archive and the skill 0.2.12, both MIT, on engine
0.16.0 (`MIT AND Apache-2.0 AND ISC`). These files are copies for installation from a release page instead of a registry:

| File | What it is | SHA-256 |
| --- | --- | --- |
| [`qrcode-barcode-scanner-mcp-0.4.4.tgz`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/agents-v0.4.4/qrcode-barcode-scanner-mcp-0.4.4.tgz) | The npm archive of adapter 0.4.4, byte for byte | `4402f31fb2d021bb753940058459500e5c87b98eff9f06435ac8224a0e57a459` |
| [`qrcode-barcode-scanner-skill-0.2.12.zip`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/agents-v0.4.4/qrcode-barcode-scanner-skill-0.2.12.zip) | The files of the skill at `fd965d1b`, the commit of the tag, in one folder | `575c1b8070a8e7c648862eb6313107f7e27cba1caf7d339048e8eaf766573ef5` |
| [`qrcode-barcode-scanner-skill-0.2.12.tar.gz`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/agents-v0.4.4/qrcode-barcode-scanner-skill-0.2.12.tar.gz) | The same files, without a folder | `7c3c40a47dfd72692cd0e683792fda1a5db3a0326a57662de09395afe01e0775` |

Each release lists its own checksums, one file per family. They share that
release's trust and detect damaged downloads; they do not independently
authenticate a release. The npm registry serves the provenance of the adapter.

Install the adapter from its file:

```sh
npm install --prefix ./.qrscan-mcp --save-exact --ignore-scripts \
  https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/agents-v0.4.4/qrcode-barcode-scanner-mcp-0.4.4.tgz
```

The file holds the adapter only. npm still fetches its dependencies from the
npm registry, among them engine 0.16.0. The integrity npm writes in your lock
file is the one the registry publishes for 0.4.4.

The tarball has no top-level folder. Extract it into a folder named
`qrcode-barcode-scanner` inside the skill directory of your host:

```sh
curl -fsSLO https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/agents-v0.4.4/qrcode-barcode-scanner-skill-0.2.12.tar.gz
mkdir -p skills/qrcode-barcode-scanner
tar -xzf qrcode-barcode-scanner-skill-0.2.12.tar.gz -C skills/qrcode-barcode-scanner
```

The skill does not install the engine: follow its `SKILL.md`, which pins
engine 0.16.0. To remove either install, delete its folder: `./.qrscan-mcp`
for the adapter, `skills/qrcode-barcode-scanner` for the skill.

On 22 December 2026, on macOS ARM64, the five files of `agents-v0.4.0` were fetched signed out
and matched both checksum files; the adapter file equals the npm archive byte
for byte. The adapter installed from its public address in empty projects with
Node.js 22.22.2 and 24.22.1. The tag's `workspace-consumer.mjs` passed beside each
install: it read pictures of the open project and refused the folders that stay
closed. So did the tag's `protocol-consumer.mjs`, with the modern and legacy MCP SDK
clients. Each skill archive matched the five source files at `cf39ad4`, and the
extracted helper passed its own test on engine 0.14.0.

## CLI and containers

| Destination | Version | Platforms |
| --- | --- | --- |
| [GitHub Releases](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/v0.16.0) | 0.16.0 | macOS ARM64/x64, GNU/Linux ARM64/x64, [Windows x64](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/v0.16.0/qrcode-barcode-scanner-cli-0.16.0-x86_64-pc-windows-msvc.zip), and source |
| [Homebrew tap](https://github.com/qrcode-ai-com/homebrew-tap) | 0.16.0 | macOS and GNU/Linux on ARM64/x64 |
| [Scoop bucket](https://github.com/qrcode-ai-com/scoop-bucket) | 0.16.0 | Windows x64 |
| [GitHub Debian packages](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/linux-packages-v0.16.0) | 0.16.0-1 | Debian 12 and Ubuntu 24.04, amd64 and arm64 |
| [AUR · qrcode-barcode-scanner-bin](https://aur.archlinux.org/packages/qrcode-barcode-scanner-bin) | 0.16.0-1 | Arch Linux x86_64 and Arch Linux ARM aarch64 |
| [Fedora COPR](https://copr.fedorainfracloud.org/coprs/thibautmelen/qrcode-barcode-scanner/) | 0.16.0-1 | Fedora 43, 44, 45 and Rawhide, Enterprise Linux 9 and 10 with EPEL, x86_64 and aarch64 |
| [openSUSE Build Service](https://build.opensuse.org/package/show/home:qrcode-ai-com/qrcode-barcode-scanner) | 0.16.0-1.1 | openSUSE Tumbleweed, x86_64 and aarch64 |
| [Ubuntu PPA](https://launchpad.net/~qrcode-ai-com/+archive/ubuntu/qrcode-barcode-scanner) | 0.15.0-1~ppa1 | Ubuntu 24.04 and 26.04, amd64 and arm64 |
| [Snap Store](https://snapcraft.io/qrcode-barcode-scanner) | `latest/stable` | Ubuntu and any Linux system with snapd, amd64 and arm64 |
| [GitHub Fedora RPMs](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/rpm-packages-v0.16.0) | 0.16.0-1.fc44 | Fedora 44, x86_64 and aarch64 |
| [GitHub AppImage](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/appimage-v0.16.0) | 0.16.0 | Linux x86_64 and aarch64, with any C library or none |
| [Wasmer registry](https://wasmer.io/qrcode-ai-com/qrcode-barcode-scanner) | 0.16.0 | Any machine that runs Wasmer, as a WebAssembly module |
| [GitHub Container Registry](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) | 0.16.0 | Linux AMD64 and ARM64 |

Install `qrscan` through Homebrew.

```sh
brew install qrcode-ai-com/tap/qrscan
```

On Windows, install through Scoop.

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

For direct downloads, follow the [CLI archive and checksum guide](cli/README.md#download-and-verify).

On Debian and Ubuntu, download the `.deb` for your architecture from the
[Linux package release](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/linux-packages-v0.16.0),
check its SHA-256 and install it with `sudo apt install ./FILE.deb`. The
[Debian and Ubuntu page](debian/README.md) gives the exact commands.

On Arch Linux, clone the
[`qrcode-barcode-scanner-bin` AUR recipe](https://aur.archlinux.org/packages/qrcode-barcode-scanner-bin)
and run `makepkg -si`. The [Arch install guide](aur/README.md) covers the
existing `qrscan` command conflict. In the [destination acceptance run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/51005521262)
of 22 December 2026, a clean Arch Linux container on an x86_64 runner cloned the
public 0.14.1 recipe signed out at AUR commit `0005948`, built and installed the
package it describes, read both codes in all three profiles, and removed it.
The same recipe built and read both codes in an Arch Linux ARM aarch64 container.

On Fedora, install it from the [COPR project](https://copr.fedorainfracloud.org/coprs/thibautmelen/qrcode-barcode-scanner/):

```sh
sudo dnf copr enable thibautmelen/qrcode-barcode-scanner
sudo dnf install qrcode-barcode-scanner
```

The [Fedora page](rpm/README.md) also gives the RPM files of the
[release](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/rpm-packages-v0.16.0)
and says how to rebuild them.

On Ubuntu 24.04 or 26.04, install it from its [archive on Launchpad](https://launchpad.net/~qrcode-ai-com/+archive/ubuntu/qrcode-barcode-scanner):

```sh
sudo add-apt-repository ppa:qrcode-ai-com/qrcode-barcode-scanner
sudo apt install qrcode-barcode-scanner
```

On openSUSE Tumbleweed, install it from its [Build Service project](https://build.opensuse.org/package/show/home:qrcode-ai-com/qrcode-barcode-scanner):

```sh
sudo zypper addrepo https://download.opensuse.org/repositories/home:/qrcode-ai-com/openSUSE_Tumbleweed/home:qrcode-ai-com.repo
sudo zypper install qrcode-barcode-scanner
```

On an ARM computer, write `openSUSE_Factory_ARM` instead of `openSUSE_Tumbleweed` in the address. The [openSUSE page](obs/README.md) shows a first scan and says what to use on Leap.

On any other Linux system, the
[AppImage](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/appimage-v0.16.0)
is one file that runs `qrscan` with nothing to install. The [AppImage page](appimage/README.md)
gives the commands, for hosts without FUSE too. The
[AppImage catalogue](https://appimage.github.io/qrcode-barcode-scanner/) lists it.

With Wasmer, run `qrscan` from the registry on an image of the current folder. The module sees only
the folder you map. The [Wasmer page](wasmer/README.md) gives its limits.

```sh
wasmer run --volume "$PWD:/data" qrcode-ai-com/qrcode-barcode-scanner@0.16.0 -- /data/image.png
```

For containers, use the [public GHCR image 0.16.0](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner)
on Linux AMD64 or ARM64, under `MIT AND Apache-2.0 AND ISC`. The [container guide](docker/v0.16.0/README.md#run-the-public-image)
shows how to scan an image locally using the verified index digest. Both
[native public consumers](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/52216460824)
pulled anonymously and ran the exact-content regression checks. The earlier images
[0.15.0](docker/v0.15.0/README.md#run-the-public-image),
[0.14.2](docker/v0.14.2/README.md#run-the-public-image),
[0.14.1](docker/v0.14.1/README.md#run-the-public-image),
[0.14.0](docker/v0.14.0/README.md#run-the-public-image) and
[0.13.0](docker/v0.13.0/README.md#run-the-public-image) stay available, the last with an
older C library. The earlier MIT
images stay available; see the [0.12.3](docker/v0.12.3/README.md#run-the-public-image), [0.12.2](docker/v0.12.2/README.md#run-the-public-image), [0.12.1](docker/v0.12.1/README.md#run-the-public-image) and [0.12 container guides](docker/v0.12/README.md#run-the-public-image). The earlier AGPL
image stays available; see the [0.11 container guide](docker/v0.11/README.md#run-the-public-image). The public
0.10 GHCR and Docker Hub images and 0.1 agent archives remain available below.

To scan over HTTP, the [HTTP service](http/README.md) runs the engine's npm package 0.16.0 behind
`POST /scan` and answers with its report, unchanged. Its image 0.1.11 is public on GHCR for Linux
AMD64 and ARM64, `MIT AND Apache-2.0 AND ISC`:
`docker pull ghcr.io/qrcode-ai-com/qrcode-barcode-scanner-http:0.1.11`, index
`sha256:0756a11a610005a2a9e38d59e1c251933bdc8f338f6b625da0dfd00595efdfe5`; a request that names
no mode scans with `fast`. Its
[tag run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/52223789583)
built the image on both architectures, judged each one fresh, read-only and with no route out, on
the mixed sample in the three profiles and with no mode, scanned both for known vulnerabilities,
then pushed the judged images. The images 0.1.10, 0.1.9, 0.1.8, 0.1.7 and 0.1.6 and the MIT images 0.1.5, 0.1.4, 0.1.3, 0.1.2 and
0.1.1 stay published on the engines they were released with; 0.1.1 scans a request that names no
mode with `frame`. The [Railway template](https://railway.com/deploy/iefzSa) is
public; the Render Blueprint and the DigitalOcean routes are prepared, not submitted.

## Recipes prepared for other package managers

These recipes package the 0.16.0 command line program, or the WebAssembly engine for JSR, for other
systems. Each one pins the files of the public release by SHA-256 and moves with it, and this
repository builds and tests it. JSR and the Termux User Repository serve their package. The others are
not in their registry yet; each recipe page says how to install the scanner on that system today.

The Glama container and the MCP Bundle hold the published MCP server instead, with the engine it was
released on, each package pinned by its npm integrity. Both are public: Glama lists the MCP server
since 20 November 2026, and each version of the MCP Bundle is one file on its own release,
[`mcpb-v` and the version of the server it holds](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases?q=mcpb-v).

| Destination | Recipe | State | Checked here |
| --- | --- | --- | --- |
| Snap Store | [snap](snap/README.md) | [public for amd64 and arm64](https://snapcraft.io/qrcode-barcode-scanner) | [packed, installed and judged](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/workflows/integration-snap.yml) on amd64 and arm64, then installed from the store |
| Artifact Hub | [artifacthub](artifacthub/README.md) | prepared | index composed against the pinned GHCR digests |
| JSR | [jsr](jsr/README.md) | [public](https://jsr.io/@qrcode-ai-com/qrcode-barcode-scanner) | [staged](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/workflows/jsr-publish.yml), dry-run and scanned with Deno |
| Glama | [glama](glama/README.md) | [listed](https://glama.ai/mcp/servers/qrcode-ai-com/qrcode-barcode-scanner-mcp) | MCP container built and judged offline on amd64 and arm64 |
| MCP Bundle for Claude for macOS and Windows | [mcpb](mcpb/README.md) | [released](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases?q=mcpb-v) | `mcpb.yml` builds the MCP Bundle twice to the same bytes, runs `mcpb validate` and drives its server over MCP stdio on Linux, macOS and Windows runners and offline in glibc and musl containers |
| conda-forge | [conda-forge](conda-forge/README.md) | under review: [CLI](https://github.com/conda-forge/staged-recipes/pull/35745), [Python](https://github.com/conda-forge/staged-recipes/pull/35746) | both recipes built and tested with `rattler-build` on Linux |
| Nix | [nix](nix/README.md) | a flake of this repository | [built](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/workflows/integration-packaging-build.yml), tested, installed and scanned on Linux, x86_64 and aarch64 |
| openSUSE | [obs](obs/README.md) | [public: 0.16.0 for Tumbleweed](https://build.opensuse.org/package/show/home:qrcode-ai-com/qrcode-barcode-scanner) | [built](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/workflows/integration-packaging-build.yml), tested, installed and scanned on Tumbleweed, `rpmlint` |
| Ubuntu PPA | [ppa](ppa/README.md) | [public: 0.15.0 for 24.04 and 26.04](https://launchpad.net/~qrcode-ai-com/+archive/ubuntu/qrcode-barcode-scanner) | [built](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/workflows/integration-packaging-build.yml), tested, installed and scanned on Ubuntu 24.04 without network, `lintian` |
| Alpine Linux | [alpine](alpine/README.md) | under review: [merge request](https://gitlab.alpinelinux.org/alpine/aports/-/merge_requests/114396) | [built](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/workflows/integration-packaging-build.yml), tested, installed and scanned on edge, x86_64 and aarch64 |
| Termux User Repository | [termux](termux/README.md) | [public: 0.16.0 in TUR](https://github.com/termux-user-repository/tur/commits/master/tur/qrcode-barcode-scanner) | the termux-packages linter; installed on 28 December 2026 in a clean Termux container (aarch64), where it read the five codes of the market picture and was removed without a trace |
| MacPorts | [macports](macports/README.md) | a port to install from this repository | [built](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/workflows/integration-packaging-build.yml), tested, installed and scanned on macOS 15 |
| FreeBSD | [freebsd](freebsd/README.md) | a port to install from this repository | [built](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/workflows/integration-packaging-build.yml), tested, installed and scanned on FreeBSD 15 |
| MSYS2 | [msys2](msys2/README.md) | a package to build from this repository | [built](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/workflows/integration-packaging-build.yml), tested, installed and scanned in UCRT64 |

### Package it for your system

Your distribution does not have the scanner yet? You may package it without asking us: the licenses
are MIT, Apache-2.0 and ISC. Void Linux and Nixpkgs prefer a package that comes from a user, not from the
author of the program. This is what a packager needs:

| Question | Answer |
| --- | --- |
| Source | The [release source archive](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/v0.16.0/qrcode-barcode-scanner-cli-0.16.0-source.tar.gz), with its `Cargo.lock`, and the [SHA-256 list](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/v0.16.0/qrcode-barcode-scanner-cli-0.16.0-SHA256SUMS) |
| Build | `cargo build --release --locked -p qrcode-barcode-scanner-cli`, with Rust 1.95 or later |
| Result | One program, `qrscan`. It needs no image or barcode library of the system, and no network |
| Do not change | The release profile: the scanner catches reader panics, so never set `panic=abort` |
| Test | `qrscan --budget-ms 0 fixtures/symbology/mixed-code128-qr.png` reads a QR code and a Code 128, and exits with 0 |
| License files | `LICENSE`, `crates/qrcode-ai-scanner/LICENSE-APACHE-2.0`, `crates/qrcode-ai-scanner/THIRD-PARTY.md` and `crates/qrcode-ai-gs1/NOTICE` |
| New versions | Tags of the form `v0.16.0`. A tag with a word before the number belongs to another package of this repository |

Tell us in an [issue](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) when it is
public: we answer packaging questions there, and we link your package from this page.

The [Wasmer package](wasmer/README.md) is compiled here too: `wasmer.yml` builds qrscan for
WASI (`wasm32-wasip1`) from the source of tag v0.16.0, twice to the same module, and runs it under
Wasmer on the shared truth set beside the native 0.16.0 command: the same exit code and detections
on every image. Like that source, it is licensed `MIT AND Apache-2.0 AND ISC`. Version 0.16.0 is on the
[Wasmer registry](https://wasmer.io/qrcode-ai-com/qrcode-barcode-scanner) since 28 December 2026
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

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**. The license of each component is stated in its own license files.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
