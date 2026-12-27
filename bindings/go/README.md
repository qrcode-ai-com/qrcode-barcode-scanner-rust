<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-go-dark.gif?v=69e8487b309c">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-go-light.gif?v=38af587c43ae" alt="QR Code and Barcode Scanner for Go, with the Go logo, the quick start in Go, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner for Go

Read QR codes and barcodes from an image file in Go. One call returns the text and the format of each code: QR Code, Data Matrix, PDF417, EAN-13, UPC-A, Code 128 and more. The package uses the standard library only, needs no cgo, and drives the `qrscan` command on your machine, so no image leaves it.

## Install

In your module, or in a new one made with `go mod init first-scan`:

```sh
go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest
```

```go
import qrscan "github.com/qrcode-ai-com/qrcode-barcode-scanner-go"
```

The package works with `qrscan` 0.13.0 and every later 0.x release: a newer engine needs no newer
package.

## What you need

- Go 1.24 or later. `CGO_ENABLED=0` works: there is no C code.
- The `qrscan` command, version 0.13.0 or later, installed separately. The
  [distribution guide](../../distribution/README.md) lists the routes: Homebrew, Scoop, the
  Debian and RPM packages, the AUR, `cargo install`, the release archives and the container
  image. This package never downloads it.

The two shortest ways, on macOS or Linux with Homebrew and on any system with Rust:

```sh
brew install qrcode-ai-com/tap/qrscan
cargo install qrcode-barcode-scanner-cli --locked
```

On a Linux server without Homebrew or Rust, take the program from the [release](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases).
For an ARM64 server, write `aarch64` in place of `x86_64`:

```sh
V=0.15.0
T=x86_64-unknown-linux-gnu
curl -fsSL "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/v$V/qrcode-barcode-scanner-cli-$V-$T.tar.gz" | tar -xz
sudo install "qrcode-barcode-scanner-cli-$V-$T/qrscan" /usr/local/bin/
```

The [archive guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/cli/README.md#download-and-verify) checks its SHA-256 first.

Windows, Debian, Arch, Fedora and containers are [below](#install-qrscan-on-your-system). `qrscan --version` shows that
the command is ready.

## Scan an image

Download this sample picture of a parcel, whose label holds a QR code and a Code 128 barcode:

```sh
curl -fsSL -o label.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg
```

Save this as `main.go`:

```go
package main

import (
	"context"
	"fmt"
	"log"

	qrscan "github.com/qrcode-ai-com/qrcode-barcode-scanner-go"
)

func main() {
	scanner := qrscan.New("") // finds qrscan on PATH

	report, err := scanner.Scan(context.Background(), "label.jpg", qrscan.Fast, qrscan.Unbounded)
	if err != nil {
		log.Fatal(err)
	}
	for _, code := range report.Detections {
		// %q: a stranger wrote this text, and it can hold terminal control sequences
		fmt.Printf("%s %q\n", code.Symbology, code.Text)
	}
}
```

`go run .` prints both values:

```text
qr_code "https://qrc-ai.com/76xMa"
code128 "STOCK-4827"
```

An image without a code is not an error: `report.Found()` is `false`, `err` is `nil`, and this program
prints nothing. Keep the text as a string: a product number can start with a zero.

<!-- qrcode-ai-readme-actions:v2 -->

This film installs `qrscan` on Linux with Snap and reads a photo with five codes, in 32 seconds: [watch it on YouTube](https://www.youtube.com/watch?v=xjEwnzV0dQE), with captions in 40 languages.

[![Film: qrscan reads the QR code, the two barcodes, the Data Matrix and the Aztec code of a market table with one command](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/qrscan.jpg?v=e34ad55f0ae9)](https://www.youtube.com/watch?v=xjEwnzV0dQE)

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20read%20QR%20codes%20and%20barcodes%20from%20a%20Go%20program%2C%20and%20why%20does%20the%20package%20need%20the%20qrscan%20command%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Go%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20an%20image%20file%20in%20Go.%20One%20call%20returns%20the%20text%20and%20the%20format%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20package%20uses%20the%20standard%20library%20only%2C%20needs%20no%20cgo%2C%20and%20drives%20the%20qrscan%20command%20on%20your%20machine%2C%20so%20no%20image%20leaves%20it.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fpkg.go.dev%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-go%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fbindings%2Fgo%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fgo%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fgo%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20read%20QR%20codes%20and%20barcodes%20from%20a%20Go%20program%2C%20and%20why%20does%20the%20package%20need%20the%20qrscan%20command%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Go%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20an%20image%20file%20in%20Go.%20One%20call%20returns%20the%20text%20and%20the%20format%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20package%20uses%20the%20standard%20library%20only%2C%20needs%20no%20cgo%2C%20and%20drives%20the%20qrscan%20command%20on%20your%20machine%2C%20so%20no%20image%20leaves%20it.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fpkg.go.dev%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-go%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fbindings%2Fgo%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fgo%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fgo%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20read%20QR%20codes%20and%20barcodes%20from%20a%20Go%20program%2C%20and%20why%20does%20the%20package%20need%20the%20qrscan%20command%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Go%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20an%20image%20file%20in%20Go.%20One%20call%20returns%20the%20text%20and%20the%20format%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20package%20uses%20the%20standard%20library%20only%2C%20needs%20no%20cgo%2C%20and%20drives%20the%20qrscan%20command%20on%20your%20machine%2C%20so%20no%20image%20leaves%20it.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fpkg.go.dev%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-go%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fbindings%2Fgo%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fgo%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fgo%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20read%20QR%20codes%20and%20barcodes%20from%20a%20Go%20program%2C%20and%20why%20does%20the%20package%20need%20the%20qrscan%20command%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20for%20Go%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Read%20QR%20codes%20and%20barcodes%20from%20an%20image%20file%20in%20Go.%20One%20call%20returns%20the%20text%20and%20the%20format%20of%20each%20code%3A%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more.%20The%20package%20uses%20the%20standard%20library%20only%2C%20needs%20no%20cgo%2C%20and%20drives%20the%20qrscan%20command%20on%20your%20machine%2C%20so%20no%20image%20leaves%20it.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fpkg.go.dev%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-go%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fbindings%2Fgo%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%2Fgo%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%2Fgo%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I read QR codes and barcodes from a Go program, and why does the package need the qrscan command? This is about QR Code & Barcode Scanner for Go, open source and published by QR Code AI. Provided README context (verify against the sources): Read QR codes and barcodes from an image file in Go. One call returns the text and the format of each code: QR Code, Data Matrix, PDF417, EAN-13, UPC-A, Code 128 and more. The package uses the standard library only, needs no cgo, and drives the qrscan command on your machine, so no image leaves it. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/bindings/go/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/sdk/go https://qrcode-ai.com/en-US/barcode-scanner/sdk/go https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Read five codes in one picture

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/README.md">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-dark.jpg?v=c7f0a8f02ed0">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-light.jpg?v=49a6a7bb0f1f" alt="A market table seen from above and the five codes the scanner read in it, with a QR code on a pesto tag, a Data Matrix on a basil card, an Aztec code and a Code 128 on a receipt, and an EAN-13 on a lime sticker" width="100%">
    </picture>
  </a>
</p>

One call reads the QR codes and barcodes of a picture, whatever their formats. Download the picture under the name
the program reads, and run it again:

```sh
curl -fsSL -o label.jpg https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg
go run .
```

```text
qr_code "https://qrcode-ai.com"
data_matrix "CRATE-07"
aztec "PAID 14.50"
ean13 "2400612002405"
code128 "48120612"
```

## When the picture holds no code

<p align="center">
  <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/objects/coffee-without-code.jpg?v=3f8d2d4cf293" alt="A flat white and a croissant on a sunny cafe table, with no code in the picture" width="440">
</p>

This picture has nothing to read, and `err` is `nil`. `Complete` tells a finished search from one that the time limit cut:

```go
switch {
case report.Found():
	fmt.Println("at least one code")
case report.Complete:
	fmt.Println("no code in this image")
default:
	fmt.Println("the time limit stopped the search: scan again with qrscan.Unbounded")
}
```

## Choose the profile and the time limit

`Scan` takes a context, the file, a profile and a time limit in milliseconds. Cancelling the context
stops the command.

| Profile | What it does |
| --- | --- |
| `qrscan.Frame` | Only reads the codes. The report has no score. |
| `qrscan.Fast` | Reads the codes, with a short quality judgment. |
| `qrscan.Full` | Reads the codes and judges how well a QR code scans. |

`qrscan.ProfileBudget` keeps the time limit of the profile, and a busy machine can then cut the scan
short. `qrscan.Unbounded` sets none, so the result does not depend on how busy the machine is.

`qrscan.New("/path/to/qrscan")` uses a command that is not on `PATH`. For the GS1 retail mode, run
the command yourself with `--retail mode1`, `mode2` or `mode3`: this package does not pass it on.

## Read the report

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#examples">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-dark.png?v=f17e7cda09dd">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-light.png?v=8f49f18f6114" alt="A QR code and Code 128 decoded from the same image, each outlined where the engine measured it" width="100%">
    </picture>
  </a>
</p>

This is a recorded scan of a parcel that holds the same two codes: each one comes back with its
format and the place where the engine measured it.

`report.JSON` is the exact text the engine printed. Nothing is renamed, rounded or recalculated,
so decode it yourself for the payload, the measured places and the trace. The other fields read
the most used parts:

| Field | Meaning |
| --- | --- |
| `Found()` | At least one code was decoded. |
| `Detections` | One entry per distinct content: `Symbology`, `Text` and `Raw`, the exact bytes. |
| `Score` | The scannability judgment, or `nil`. |
| `Complete` | `false` when the time budget cut the scan. |
| `EngineVersion` | The version of `qrscan` that wrote the report. |

Two things are easy to get wrong:

- **A missing score is not zero.** `Score` is `nil` with `qrscan.Frame`, or when the budget ran
  out before the judgment.
- **An incomplete scan proves nothing.** When `Complete` is `false`, an empty report does not
  mean the image holds no code. Scan again with a larger budget or with `qrscan.Unbounded`.

Decoded text is untrusted data: a QR code can hold any text. Do not follow its links or run it.

## What it reads

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-dark.gif?v=5ff78a54fe52">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/formats-light.gif?v=e1461b6e7066" alt="The code families the engine reads, from QR codes and other matrix or stacked codes such as Data Matrix to retail barcodes such as EAN-13 and linear barcodes such as Code 128" width="100%">
    </picture>
  </a>
</p>

| Family | Formats |
|---|---|
| QR | QR Code, Micro QR, rectangular Micro QR (rMQR) |
| Matrix and stacked | Data Matrix, Aztec, PDF417, MaxiCode |
| Retail | EAN-13, EAN-8, UPC-A, UPC-E |
| Other linear | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

Codes of different formats in one image come back in one report. The formats are those of the
`qrscan` version you installed; the [supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats) section of the engine
states the known limits.

## When something fails

| Error | When |
| --- | --- |
| `qrscan.ErrBinaryNotFound` (with `errors.Is`) | `qrscan` could not be started: not installed, not on `PATH`, not executable. It is not remembered: install the command and the same `Scanner` works. |
| `*qrscan.UnsupportedVersionError` | The installed `qrscan` is older than 0.13.0 or of another major version. The check runs before the first scan, and the message says what to install. |
| `*qrscan.ScanError` | The engine refused the file or the options, or this package cannot read its report. `EngineCode` holds its code when it gives one, such as `QRS-001` for a file that is not an image. |
| the context's error | The context was cancelled or its deadline passed; the command was stopped. |

## Install qrscan on your system

| Channel | Install | Systems |
|---|---|---|
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-homebrew-dark.png?v=d408ba800294"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-homebrew-light.png?v=bf1ed0794d75" alt="" width="24" height="24" align="absmiddle"></picture> [Homebrew](https://github.com/qrcode-ai-com/homebrew-tap) | `brew install qrcode-ai-com/tap/qrscan` | macOS and GNU/Linux |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-scoop-dark.png?v=acab24ad6857"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-scoop-light.png?v=53f0fc5cfb45" alt="" width="24" height="24" align="absmiddle"></picture> [Scoop](https://github.com/qrcode-ai-com/scoop-bucket) | `scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket`<br>`scoop install qrcode-ai/qrcode-barcode-scanner` | Windows x64 |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-rust-dark.png?v=31b5deebc32e"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-lang-rust-light.png?v=c5207721973f" alt="" width="24" height="24" align="absmiddle"></picture> [Cargo](https://crates.io/crates/qrcode-barcode-scanner-cli) | `cargo install qrcode-barcode-scanner-cli --locked` | Any Rust toolchain |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-github-dark.png?v=1beef6411e01"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-github-light.png?v=84629428944a" alt="" width="24" height="24" align="absmiddle"></picture> [Releases](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) | [Download and verify an archive](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/cli/README.md#download-and-verify) | macOS, GNU/Linux, Windows |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-debian-dark.png?v=fe0bc2eb1292"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-debian-light.png?v=b0dbf95cf37d" alt="" width="24" height="24" align="absmiddle"></picture> Debian | [Install the `.deb` package](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/README.md#cli-and-containers) | Debian 12, Ubuntu 24.04 |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-archlinux-dark.png?v=a5c779b6e553"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-archlinux-light.png?v=321428bf3921" alt="" width="24" height="24" align="absmiddle"></picture> [AUR](https://aur.archlinux.org/packages/qrcode-barcode-scanner-bin) | [Arch install guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/aur/README.md) | Arch Linux x86_64 |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-fedora-dark.png?v=cf9efdf2c0c6"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-fedora-light.png?v=6376f4214086" alt="" width="24" height="24" align="absmiddle"></picture> Fedora | [Install the RPM package](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/README.md#cli-and-containers) | Fedora 44 |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-appimage-dark.png?v=b2fb5a4f1434"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-appimage-light.png?v=f8bcfd877cc8" alt="" width="24" height="24" align="absmiddle"></picture> AppImage | [Run the AppImage](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/README.md#cli-and-containers), one file with nothing to install | GNU/Linux |
| <picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-docker-dark.png?v=111f4320e3a8"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/mark-docker-light.png?v=0e33dac05ba7" alt="" width="24" height="24" align="absmiddle"></picture> Container image | [`ghcr.io/qrcode-ai-com/qrcode-barcode-scanner`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner), run as the [container guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/README.md#cli-and-containers) shows | Linux AMD64 and ARM64 |

## Good to know

- One scan starts one process. That suits a request or a job. It is the wrong tool for
  thousands of images in a tight loop.
- It reads image files: PNG, JPEG, WebP and GIF. To scan bytes you hold in memory, write them
  to a temporary file first.
- The command is started from a list of arguments, with no shell. A file name is never
  interpreted, whatever it holds: spaces, quotes, a leading dash or shell characters.
- It writes nothing, fetches nothing and never opens what a code points to.

## Questions

**How do I scan an uploaded file or a `[]byte` in Go?** Write it to a temporary file, scan that file and remove it:

```go
func scanUpload(ctx context.Context, scanner *qrscan.Scanner, upload io.Reader) (*qrscan.Report, error) {
	file, err := os.CreateTemp("", "scan-*")
	if err != nil {
		return nil, err
	}
	defer os.Remove(file.Name())
	defer file.Close()

	if _, err := io.Copy(file, upload); err != nil {
		return nil, err
	}
	return scanner.Scan(ctx, file.Name(), qrscan.Fast, qrscan.ProfileBudget)
}
```

Limit the size of the upload before you copy it, with `http.MaxBytesReader`.

**Should I use gozxing instead?** [`gozxing`](https://pkg.go.dev/github.com/makiuchi-d/gozxing) is pure Go: nothing to install beside your
program, and it writes codes too. Choose it when you cannot ship a second program. Its own table marks PDF417, MaxiCode and GS1
DataBar Expanded as not read, and you pick a reader for each format. This package reads every format in one call and reports where each
code is.

**Can I scan several images at once?** Yes. One `Scanner` is safe for several goroutines. Each scan is one process, so allow about as many
at once as the machine has processors.

**Can it create a QR code?** No, it only reads. Create one with the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) and
keep the file as test data.

More examples, with the place of each code and the handling of each error, are on
[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go#pkg-examples).

## Labels for your tests, and the next step

A Go test needs an image whose content you know. Encode a stock reference with leading zeros in the
[Code 128 generator](https://qrcode-ai.com/en-US/barcode-generator/code-128), an article number in the
[barcode generator](https://qrcode-ai.com/en-US/barcode-generator), or a deep link in the
[link QR code generator](https://qrcode-ai.com/en-US/qr-code-generator/link), and commit the PNG as test data. The
[QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) covers Wi-Fi, contacts and files.

If your service rejects a photo, open the same file in the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner)
or [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) before you change the code. People who scan labels by hand
can use the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the
[barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) instead of your upload form. The Go guides for
[QR codes](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/go) and for [barcodes](https://qrcode-ai.com/en-US/barcode-scanner/sdk/go) explain when one
process for each scan is the right choice.

## Develop

The tests run against a real `qrscan`. Stand-ins play only the engines that do not exist yet or are
too old:

```sh
QRSCAN_BINARY=/path/to/qrscan QRSCAN_FIXTURES=/path/to/engine/fixtures go test ./...
```

They cover the three profiles on an image that holds a QR code and a Code 128, an image with no
code, files that are not images, awkward file names, a missing command, older and newer
engines, a report the package cannot read and a cancelled context. The workflow `Go adapter` of the
engine repository runs them on Linux, macOS and Windows against the released command, and against
the oldest engine the package accepts.

## The same engine in other languages

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#get-started">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/runtimes-dark.png?v=57c63428574b">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/runtimes-light.png?v=6dbd5a8cf5ba" alt="One engine in the language you write, with Rust on crates.io, Node.js and the browser on npm, Python on PyPI, Go, PHP, and the qrscan command line" width="100%">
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

The Rust, Node.js, browser and Python packages hold the engine. The Go and PHP packages start the
installed `qrscan` command and hand you its report. Packages also exist for
[.NET](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner),
[Ruby](https://rubygems.org/gems/qrcode-barcode-scanner),
[Flutter](https://pub.dev/packages/qr_barcode_scanner),
[Swift](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift),
[Android](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) and
[Deno](https://jsr.io/@qrcode-ai-com/qrcode-barcode-scanner).

<sub>Language and platform names and logos belong to their owners. They identify a runtime or a destination and imply no endorsement.</sub>

## Source and license

The package is written in the
[engine repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/bindings/go) and copied to
[its own repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-go), where Go reads it.
[One script](../../scripts/stage-go-package.py) writes every file there, the
[test workflow](mirror/) included, so send changes and
[bug reports](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) to the engine repository.

The package is under the [MIT License](../../LICENSE). The `qrscan` command you install has
the license of its own version.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**. The license of each component is stated in its own license files.

## Links

- [QR code scanner for Go, step by step](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/go)
- [Barcode scanner for Go, step by step](https://qrcode-ai.com/en-US/barcode-scanner/sdk/go)
- [Install the qrscan command](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/install)
- [Report a bug](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues)

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
