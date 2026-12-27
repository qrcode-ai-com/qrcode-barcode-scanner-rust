<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-cli-dark.gif?v=42c69ec66215">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-cli-light.gif?v=b05b1c90c0a4" alt="QR Code &amp; Barcode Scanner CLI: qrscan commands in a terminal, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# QR Code & Barcode Scanner CLI

`qrscan` reads QR codes and barcodes from an image file and prints JSON. It handles QR Code, Data Matrix, PDF417, EAN-13, UPC-A, Code 128 and more, gives each code's text, format and position, and sets an exit code your script can test. It is one program that runs offline.

```sh
cargo install qrcode-barcode-scanner-cli --locked
```

Without Rust, use Homebrew on macOS and Linux, or Scoop on Windows:

```sh
brew install qrcode-ai-com/tap/qrscan
```

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

## Scan an image

```sh
curl -fsSL -o label.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg
qrscan label.jpg --plain
```

The picture shows a parcel. Its label holds a QR code and a Code 128 barcode, and both come out:

```text
qr_code	https://qrc-ai.com/76xMa
code128	STOCK-4827
```

Each line holds the format of a code, a tab and its text. `qrscan label.jpg --pretty` prints more about each code for a person
to read, and `qrscan label.jpg` prints the whole report as JSON. The image can be a PNG, JPEG, WebP or GIF file.

A stranger may have written the text of a code, and it can hold sequences that change your terminal. `--plain`
and `--pretty` escape them and show accents as they are. [`jq`](https://jqlang.org/download/) is a separate program that reads the JSON
report: `jq -a` escapes these sequences, and accents too, as `\u00e9`. Keep `jq -r`, which prints the text as it is, for a file or
another program.

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#get-started">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/how-cli-dark.gif?v=064f73dd0f0f">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/how-cli-light.gif?v=181cc96224ae" alt="How qrscan works, in three steps: install qrscan, pass an image file, and read the JSON report" width="100%">
    </picture>
  </a>
</p>

<!-- qrcode-ai-readme-actions:v2 -->

This film installs `qrscan` on Linux with Snap and reads a photo with five codes, in 32 seconds: [watch it on YouTube](https://www.youtube.com/watch?v=xjEwnzV0dQE), with captions in 40 languages.

[![Film: qrscan reads the QR code, the two barcodes, the Data Matrix and the Aztec code of a market table with one command](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/qrscan.jpg?v=e34ad55f0ae9)](https://www.youtube.com/watch?v=xjEwnzV0dQE)

**The scanner in your language:** [Français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.fr.md) · [Deutsch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.de.md) · [Español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.es.md) · [Português (Brasil)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.pt-BR.md) · [Italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.it.md) · [Bahasa Indonesia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.id.md) · [日本語](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ja.md) · [한국어](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ko.md) · [简体中文](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.zh-CN.md) · [Русский](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ru.md) · [العربية](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/readme/README.ar.md) · [27 more](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#readme)

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20read%20every%20QR%20code%20and%20barcode%20in%20a%20folder%20of%20images%20from%20the%20command%20line%20and%20get%20JSON%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20CLI%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20qrscan%20reads%20QR%20codes%20and%20barcodes%20from%20an%20image%20file%20and%20prints%20JSON.%20It%20handles%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more%2C%20gives%20each%20code%27s%20text%2C%20format%20and%20position%2C%20and%20sets%20an%20exit%20code%20your%20script%20can%20test.%20It%20is%20one%20program%20that%20runs%20offline.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fcli.mdx%20https%3A%2F%2Fcrates.io%2Fcrates%2Fqrcode-barcode-scanner-cli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20read%20every%20QR%20code%20and%20barcode%20in%20a%20folder%20of%20images%20from%20the%20command%20line%20and%20get%20JSON%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20CLI%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20qrscan%20reads%20QR%20codes%20and%20barcodes%20from%20an%20image%20file%20and%20prints%20JSON.%20It%20handles%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more%2C%20gives%20each%20code%27s%20text%2C%20format%20and%20position%2C%20and%20sets%20an%20exit%20code%20your%20script%20can%20test.%20It%20is%20one%20program%20that%20runs%20offline.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fcli.mdx%20https%3A%2F%2Fcrates.io%2Fcrates%2Fqrcode-barcode-scanner-cli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20read%20every%20QR%20code%20and%20barcode%20in%20a%20folder%20of%20images%20from%20the%20command%20line%20and%20get%20JSON%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20CLI%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20qrscan%20reads%20QR%20codes%20and%20barcodes%20from%20an%20image%20file%20and%20prints%20JSON.%20It%20handles%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more%2C%20gives%20each%20code%27s%20text%2C%20format%20and%20position%2C%20and%20sets%20an%20exit%20code%20your%20script%20can%20test.%20It%20is%20one%20program%20that%20runs%20offline.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fcli.mdx%20https%3A%2F%2Fcrates.io%2Fcrates%2Fqrcode-barcode-scanner-cli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20read%20every%20QR%20code%20and%20barcode%20in%20a%20folder%20of%20images%20from%20the%20command%20line%20and%20get%20JSON%3F%20This%20is%20about%20QR%20Code%20%26%20Barcode%20Scanner%20CLI%2C%20open%20source%20and%20published%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20qrscan%20reads%20QR%20codes%20and%20barcodes%20from%20an%20image%20file%20and%20prints%20JSON.%20It%20handles%20QR%20Code%2C%20Data%20Matrix%2C%20PDF417%2C%20EAN-13%2C%20UPC-A%2C%20Code%20128%20and%20more%2C%20gives%20each%20code%27s%20text%2C%20format%20and%20position%2C%20and%20sets%20an%20exit%20code%20your%20script%20can%20test.%20It%20is%20one%20program%20that%20runs%20offline.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fapi%2Fcli.mdx%20https%3A%2F%2Fcrates.io%2Fcrates%2Fqrcode-barcode-scanner-cli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fcli%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I read every QR code and barcode in a folder of images from the command line and get JSON? This is about QR Code & Barcode Scanner CLI, open source and published by QR Code AI. Provided README context (verify against the sources): qrscan reads QR codes and barcodes from an image file and prints JSON. It handles QR Code, Data Matrix, PDF417, EAN-13, UPC-A, Code 128 and more, gives each code's text, format and position, and sets an exit code your script can test. It is one program that runs offline. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/api/cli.mdx https://crates.io/crates/qrcode-barcode-scanner-cli https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/cli https://qrcode-ai.com/en-US/barcode-scanner/cli https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## One line for each code

From version 0.15.0, `--plain` prints the format and the text of each code, without another program. A tab
separates the two, so `cut` can keep the texts alone:

```sh
qrscan label.jpg --plain | cut -f 2
```

```text
https://qrc-ai.com/76xMa
STOCK-4827
```

When there is no code, nothing goes to stdout, and `no code found` goes to stderr.

A code stays on its line whatever its text holds. A line break is shown as `\n`, a tab as `\t`, a terminal sequence as
`\u{1b}` and a backslash as `\\`. The JSON report holds the exact text and its bytes.

## Read five codes in one picture

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/README.md">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-dark.jpg?v=c7f0a8f02ed0">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-light.jpg?v=49a6a7bb0f1f" alt="A market table seen from above and the five codes the scanner read in it: a QR code on a pesto tag, a Data Matrix on a basil card, an Aztec code and a Code 128 on a receipt, and an EAN-13 on a lime sticker" width="100%">
    </picture>
  </a>
</p>

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

```text
qr_code	https://qrcode-ai.com
data_matrix	CRATE-07
aztec	PAID 14.50
ean13	2400612002405
code128	48120612
```

The five formats need no option: one scan looks for all of them. `--budget-ms 0` removes the time limit, so a slow
computer finds all five too.

## When the picture holds no code

<p align="center">
  <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/objects/coffee-without-code.jpg?v=3f8d2d4cf293" alt="A flat white and a croissant on a sunny cafe table, with no code in the picture" width="440">
</p>

This picture has nothing to read. `qrscan` still prints a report, with an empty list, and exits with `1`. Here `jq`
keeps two facts of it:

```sh
curl -fsSL -o coffee.jpg https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/objects/coffee-without-code.jpg
qrscan coffee.jpg --budget-ms 0 | jq -c '{found: (.detections | length), cut: .trace.budget_exhausted}'
```

```text
{"found":0,"cut":false}
```

`"cut":false` means that the search was finished, so there is no code that `qrscan` can read. With `"cut":true`, the time limit
stopped it first.

## Commands for common jobs

Scan every PNG of a folder and keep one report per image:

```sh
for file in labels/*.png; do
  qrscan "$file" > "$file.json" || echo "no code in $file"
done
```

Stop a build when a QR code became hard to scan (the score goes from 0 to 100):

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| Option | What it does |
|---|---|
| `--plain` | Prints one line for each code: its format, a tab and its text. From version 0.15.0. |
| `--pretty` | Prints every code for a person to read. The score judges the first one. |
| `--formats ean13,code128` | Looks for these formats only. The names are the ones a report uses. |
| `--profile fast` | Spends less time on each image. `full` is the default; `frame` decodes without a score. |
| `--budget-ms 0` | Removes the time limit, so that two machines give the same report. |
| `--score-only`, `-s` | Prints the QR quality score alone. |
| `--retail mode1` | Groups GS1 codes by product number, the way a checkout scanner sends them. |
| `--capabilities` | Lists the formats and readers built into this copy of `qrscan`. |

The [command reference](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.15.0/docs/api/cli.mdx) covers every option, transparent images
and GS1 modes included.

## Exit codes

| Exit | Meaning |
|---|---|
| `0` | At least one code was found, of any format. |
| `1` | No code was found. |
| `2` | The file or an option is not valid, or the answer could not be written. One line on stderr says why. |
| `3` | With `--score-only`: a code was read, but the time limit ended before its score was ready. |

When the time limit cuts a scan, `trace.budget_exhausted` is `true` in the report, and an empty
result is then not final. Run it again with a larger `--budget-ms`, or with `0`.

A program that stops reading early, as in `qrscan label.jpg | head -1`, changes nothing: the exit code is the one of the
scan.

## Common errors

| Message | Why | What to do |
|---|---|---|
| `command not found` | Cargo's `bin` folder is not on your `PATH` | Add `$HOME/.cargo/bin` to `PATH`, then open a new terminal |
| `unsupported or corrupt image … [QRS-001]` | The file is a PDF, a HEIC photo, or a web page saved as `.png` | Convert it first. For a PDF: `pdftoppm -r 200 -png file.pdf page`. For a HEIC photo on a Mac: `sips -s format jpeg photo.heic --out photo.jpg`; on Debian and Ubuntu: `heif-convert photo.heic photo.jpg`, from the packages `libheif-examples` and `libheif-plugin-libde265` |
| `cannot read label.jpg: No such file or directory` | The path is wrong, or the download failed | Check the file with `ls -l label.jpg` |
| ``unknown symbology `qrcode` … [QRS-006]`` | `--formats` takes the names a report uses | Write `qr_code`. The message lists every name |
| Exit `1` on an image where you see a code | The time limit ended first, or the code is too small, blurred or cropped | Add `--budget-ms 0`, then try a larger or closer picture |

## Questions

**How do I read a QR code from a screenshot in the terminal?** On macOS,
`screencapture -i shot.png && qrscan shot.png --pretty` lets you select the code and prints it. On Linux, save the
selection with your screenshot tool and give the file to `qrscan`.

**Can it read a QR code in a PDF?** Not directly. Turn the pages into images with `pdftoppm`, from Poppler, and scan each one:

```sh
pdftoppm -r 200 -png invoice.pdf page
for page in page-*.png; do qrscan "$page" --pretty; done
```

**Can it read an image from a pipe?** Yes, on macOS and Linux, through `/dev/stdin`:

```sh
curl -fsSL https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg | qrscan /dev/stdin --pretty
```

**How does it compare with zbarimg?** [ZBar](https://github.com/mchehab/zbar) also reads a webcam, with `zbarcam`, and
most Linux distributions package it. `qrscan` reads files only, adds Data Matrix, Aztec, PDF417 and MaxiCode, and reports positions,
parsed contents and a quality score as JSON.

**Can it create a QR code?** No, it only reads. Create one with the
[QR code generator](https://qrcode-ai.com/en-US/qr-code-generator), then check the file with `qrscan --score-only`.

**Does it open the links it reads, or send my images anywhere?** No. It reads the file you name, prints the result and makes no
network request.

## What it returns

<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#examples">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-dark.png?v=f17e7cda09dd">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/examples-mixed-light.png?v=8f49f18f6114" alt="A QR code and Code 128 decoded from the same image, each outlined where the engine measured it" width="100%">
    </picture>
  </a>
</p>

This is a recorded scan of a parcel that holds the same two codes. `detections` holds one entry for
each distinct content. Two printed copies of the same code are one entry with two `occurrences`,
each with its measured position. A linear barcode can have two end points instead of four corners. The
[report format](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.15.0/spec/01-report.md) describes every field.

The quality score is a software measurement of a QR code. It does not replace a hardware verifier.
`qrscan` never opens a link that it decodes.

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

The [supported formats](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust#supported-formats) section of the repository states the known limits.

## Make labels to scan, or scan without a terminal

The [Code 128 generator](https://qrcode-ai.com/en-US/barcode-generator/code-128) turns a stock number into a barcode PNG that
you can pass straight to `qrscan`, and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) has EAN, UPC,
ITF and Data Matrix as well. For a poster or a menu, the
[link QR code generator](https://qrcode-ai.com/en-US/qr-code-generator/link) encodes a web address, and the
[QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) covers Wi-Fi, contacts and files.

A colleague who does not use a terminal can drop the same image on the
[QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or the [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) in a browser.
In a stockroom, the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) and the
[QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) read printed codes with a phone. For more scripts, read
the [QR code guide for the command line](https://qrcode-ai.com/en-US/qr-code-scanner/cli) and the
[barcode guide for the command line](https://qrcode-ai.com/en-US/barcode-scanner/cli).

## Other ways to install it

The [prebuilt archives](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/cli/README.md) come with checksums for macOS,
Linux and Windows. There is also an
[Arch Linux package](https://aur.archlinux.org/packages/qrcode-barcode-scanner-bin) and a
[container image](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner); the
[download guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/README.md) lists them all with their current version.
`cargo install` needs Rust 1.95 or later and Cargo's `bin` folder on your `PATH`.

## The same engine in your own code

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

The Rust, Node.js, browser and Python packages hold the engine. The Go and PHP packages start this
`qrscan` and hand you its report. Packages also exist for
[.NET](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner),
[Ruby](https://rubygems.org/gems/qrcode-barcode-scanner),
[Flutter](https://pub.dev/packages/qr_barcode_scanner),
[Swift](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift),
[Android](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) and
[Deno](https://jsr.io/@qrcode-ai-com/qrcode-barcode-scanner).

<sub>Language and platform names and logos belong to their owners. They identify a runtime or a destination and imply no endorsement.</sub>

## License

Releases up to 0.10.1 were published as `qrcode-ai-scanner-cli`; both install `qrscan`.

`qrscan` is `MIT AND Apache-2.0 AND ISC`. Our source is under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE); the
reader code derived from rxing and the GS1 Barcode Syntax Dictionary are under Apache-2.0, and the QR
code search derived from quirc is under ISC. The crate carries the three texts. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) lists each part.

Questions and bugs go to [GitHub](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues).

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**. The license of each component is stated in its own license files.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
