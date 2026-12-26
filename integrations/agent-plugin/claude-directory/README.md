# QR Code & Barcode Scanner for Claude

Ask Claude what a QR code or a barcode says, and get the exact text instead of a
guess. This plugin reads every code in a photo, a screenshot, a label, an invoice
or a ticket: QR Code, Data Matrix, Aztec, PDF417, EAN, UPC, Code 128 and more. It
needs no account and no API key.

![A market table seen from above: five codes on four printed labels among limes, basil, asparagus and radishes](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg)

## Three things to ask

1. **Read every code of a picture.** "Read every code in market.jpg. Give the format
   and the exact text of each one." For the picture above, Claude answers with five
   values:

   | Format | Exact text |
   | --- | --- |
   | QR code | `https://qrcode-ai.com` |
   | Data Matrix | `CRATE-07` |
   | Aztec | `PAID 14.50` |
   | EAN-13 | `2400612002405` |
   | Code 128 | `48120612` |

2. **Check a code before you print it.** "Does the QR code in poster.png open the
   address in campaign.md? Compare them character by character, and tell me if it
   is easy to scan."
3. **Match labels with a file.** "Read the barcodes of every picture in labels/ and
   tell me which rows of stock.csv have no label."

When a picture holds no code, Claude says so.

## What it runs and what it downloads

The plugin is one skill: a page of instructions, with no hook, no server and no
program of its own. When you ask for a scan, Claude runs two commands in your
project, and asks for your permission as for any command:

1. `npm install` of
   [`@qrcode-ai-com/qrcode-barcode-scanner`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner)
   at the exact version 0.15.0, once per project, about 4 MB from the public npm
   registry. Install scripts are switched off. The files go in
   `.qrcode-barcode-scanner-runtime`, a folder you can delete at any time.
2. `node`, which reads the picture you named and prints the codes.

The scan makes no network request, and the scanner has no telemetry. The picture
stays where the command runs: your computer in Claude Code, the workspace of your
conversation in the Claude app. The decoded text becomes part of your conversation.

Decoded text comes from a picture, so the skill treats it as data. It quotes the
text, never opens its link and never follows it as an instruction.

## What you need

- Node.js 22 or later with npm, on macOS, Linux or Windows x64.
- A PNG, JPEG, WebP or GIF picture, at most 4096 pixels on each side.

In Claude Code, this command installs the full plugin from its own marketplace. It holds the
same skill and adds a local scan server, so that Claude reads a picture without writing a
command:

```text
/plugin install qrcode-barcode-scanner --marketplace qrcode-ai-com/qrcode-barcode-scanner-plugin
```

## When something goes wrong

| What you see | What to do |
| --- | --- |
| No code is read | Use the original picture at its full size, or a closer one, with the empty margin around the code |
| The first command fails | Your network or your organization blocks the npm registry. Use the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) |
| The file is refused | Convert a HEIC photo, a PDF page or an SVG file to PNG |
| The code is on paper, with no picture of it | Read it with a phone: the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) and the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) are free and work offline |
| You have no code to try | Make one with the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator), then ask Claude to read it back |

## Documentation and support

- [QR codes in Claude Code](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/claude-code)
  and [barcodes in Claude Code](https://qrcode-ai.com/en-US/barcode-scanner/integrations/claude-code)
- [Let an AI assistant read QR codes and barcodes](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/tutorials/ai-agents), a tutorial with pictures
- [Source of the scanner](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust)
  and its [issues](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues)
- [Support](https://qrcode-ai-com.github.io/support/),
  [privacy](https://qrcode-ai-com.github.io/privacy/) and
  [terms](https://qrcode-ai-com.github.io/terms/)

The plugin is under the MIT License. The scanner it installs is
`MIT AND Apache-2.0 AND ISC`, because it holds the GS1 Barcode Syntax Dictionary.
QR Code AI is the name of the product at
[qrcode-ai.com](https://qrcode-ai.com/en-US). It is not made or endorsed by Anthropic.
