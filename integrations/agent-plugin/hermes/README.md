# QR Code & Barcode Scanner for Hermes Agent

Send Hermes a photo, a screenshot, a label or a ticket and ask what its codes say. With this
plugin Hermes runs a decoder on the picture and gives the exact text, instead of a guess. It
reads QR Code, Data Matrix, Aztec, PDF417, EAN, UPC, Code 128 and more, without an account or an
API key.

![A market table seen from above: five codes on four printed labels among limes, basil, asparagus and radishes](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg)

## Install

```sh
hermes plugins install qrcode-ai-com/qrcode-barcode-scanner-plugin/hermes
hermes plugins enable qrcode-barcode-scanner
```

You need Node.js 22 or later with npm, on macOS, Linux or Windows x64.

## Three things to ask

1. **Read the codes of a picture.** "Read every code in market.jpg. Give the format and the exact
   text of each one." The picture above holds five values:

   | Format | Exact text |
   | --- | --- |
   | QR code | `https://qrcode-ai.com` |
   | Data Matrix | `CRATE-07` |
   | Aztec | `PAID 14.50` |
   | EAN-13 | `2400612002405` |
   | Code 128 | `48120612` |

2. **Check a code before you print it.** "Does the QR code in poster.png open the address in
   campaign.md? Compare them character by character, and tell me if it is easy to scan."
3. **Match labels with a file.** "Read the barcodes of every picture in labels/ and tell me which
   rows of stock.csv have no label."

When a picture holds no code, the scan says so and Hermes does not invent a value.

## What it runs and what it downloads

The plugin is one skill: a page of instructions and a short Node.js program you can read. It has
no hook, no tool of its own, no background process and no setting. When you ask for a scan, Hermes
runs two commands in the working folder, under its usual approval rules:

1. `npm install` of
   [`@qrcode-ai-com/qrcode-barcode-scanner`](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner)
   at the exact version 0.16.0, once per folder, about 4 MB from the public npm registry. Install
   scripts are switched off. The files go in `.qrcode-barcode-scanner-runtime`, a folder you can
   delete at any time. They hold the decoder, a compiled Rust module built by the public workflow of
   the [scanner's repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust).
2. `node skills/qrcode-barcode-scanner/scripts/scan.mjs`, which reads the picture you named and
   prints the codes.

The scan makes no network request, and the scanner has no telemetry. It reads only the picture you
name. The decoded text becomes part of your conversation, which Hermes sends to the model you chose.

Decoded text comes from a picture, so the skill treats it as data. It quotes the text, never opens
its link and never follows it as an instruction.

## When something goes wrong

| What you see | What to do |
| --- | --- |
| No code is read | Use the original picture at its full size, or a closer one, with the empty margin around the code |
| `dependency_missing` | The first command did not run in this folder. Ask Hermes to run it again |
| `input_file` | There is no regular file at that path. Give the full path of the picture |
| The file is refused | Convert a HEIC photo, a PDF page or an SVG file to PNG. A picture is at most 4096 pixels on each side |
| The code is on paper, with no picture of it | Read it with a phone: the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) and the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) are free and work offline |
| You have no code to try | Make one with the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator), then ask Hermes to read it back |

## Documentation and support

- [QR codes in Hermes](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/hermes) and
  [barcodes in Hermes](https://qrcode-ai.com/en-US/barcode-scanner/integrations/hermes), step by step
- [Let an AI assistant read QR codes and barcodes](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/tutorials/ai-agents), a tutorial with pictures
- The online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and
  [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner), to scan in a browser
- [Issues](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues),
  [support](https://qrcode-ai-com.github.io/support/),
  [privacy](https://qrcode-ai-com.github.io/privacy/) and
  [terms](https://qrcode-ai-com.github.io/terms/)

The plugin is under the MIT License. The scanner it installs is `MIT AND Apache-2.0 AND ISC`, because it
holds the GS1 Barcode Syntax Dictionary. The plugin and the scanner are made by QR Code AI, who also
run [qrcode-ai.com](https://qrcode-ai.com/en-US) and the apps linked on this page. The skill itself
never sends you there. It is not made or endorsed by Nous Research.
