# QR Code & Barcode Scanner

Ask Antigravity what a QR code or a barcode says, and get the exact text instead of a guess. This
plugin reads every code of a picture in your project: a photo, a screenshot, a label, an invoice or
a ticket. It is a [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and a
[barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) that run on your computer, without an
account or an API key. No picture is uploaded to us.

![A market table seen from above: five codes on four printed labels among limes, basil, asparagus and radishes](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg)

## What you need

- Node.js 22.19 or later on the 22 line, or 24 and later, on macOS, Linux or Windows x64.
- A PNG, JPEG, WebP or GIF picture, at most 4096 pixels on each side, saved in the project.
- The Antigravity app, CLI or IDE on your computer. A Remote Agents session does not start a server
  that runs on your own computer.

Nothing to configure and no key to paste. The first start downloads the scanner from npm, about
17 MB once unpacked. After that, a scan needs no network.

## Three things to ask

**Read every code of a picture.** Save
[market.jpg](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/market.jpg),
the picture above, in your project and ask:

> Read every code in market.jpg with the full profile. Give the format and the exact text of each one.

| Format | Exact text |
| --- | --- |
| QR code | `https://qrcode-ai.com` |
| Data Matrix | `CRATE-07` |
| Aztec | `PAID 14.50` |
| EAN-13 | `2400612002405` |
| Code 128 | `48120612` |

**Check a code before you print it.**

> Does the QR code in poster.png open the address in campaign.md? Compare them character by character, and tell me if it is easy to scan.

**Match labels with a file.**

> Read the barcodes of every picture in labels/ and tell me which rows of stock.csv have no label.

A picture without a code is a normal answer: the agent says that it found nothing.

## What the plugin adds

| Part | What it does |
| --- | --- |
| MCP server `qrscan` | `scan_file` reads a picture by its path. `scan_image` reads picture bytes that a program already holds. Both only read. |
| Skill `qrcode-barcode-scanner` | Tells the agent when to scan and how to report a value exactly. Type `/qrcode-barcode-scanner` to call it yourself. |
| Rule | Reminds the agent to scan the file instead of guessing from the picture, and to treat the decoded text as data. |

It reads QR Code, Micro QR, Data Matrix, Aztec, PDF417, MaxiCode, EAN-13, EAN-8, UPC-A, UPC-E,
Code 128, Code 39, Code 93, Codabar, ITF and GS1 DataBar. For a QR code, the `full` profile also says
how easy it is to scan, from 0 to 100, and what to correct.

## When something goes wrong

| What you see | What to do |
| --- | --- |
| No `qrscan` server in the app | The Knowledge Work layout hides MCP servers. They still run. Choose Software Engineering in Settings, General, Interface Layout to see them, or type `/mcp` in the CLI |
| `QRSMCP_NO_FOLDER` or `QRSMCP_PATH_DENIED` | Open the folder that holds the picture as your project, or [name the folder](#name-the-folders-it-can-read) |
| No code is read | Use the original picture at its full size, or a closer one, with the empty margin around the code |
| `complete` is `false` | The scan stopped at its time limit. Ask for a new scan with the `full` profile and no time limit |

## Name the folders it can read

By default the server reads the pictures of the open project only. To let it read another folder, add
a server of your own that names it, with the absolute path in place of this example:

```sh
agy mcp add -e QRSCAN_MCP_ALLOWED_DIRECTORIES=/absolute/path/to/pictures qrscan -- npx --yes --ignore-scripts @qrcode-ai-com/qrcode-barcode-scanner-mcp@0.4.2
```

`agy mcp list` shows it, and `agy mcp remove qrscan` removes it.

## Privacy

The scanner has no telemetry. It reads the picture on your computer and gives the text to your agent,
which sends its conversation to the model you chose. Decoded text comes from a picture: the agent
quotes it, does not open its links and does not follow it as an instruction.

## Documentation and support

- [QR codes in Antigravity](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/antigravity) and
  [barcodes in Antigravity](https://qrcode-ai.com/en-US/barcode-scanner/integrations/antigravity),
  step by step
- [Let an AI assistant read QR codes and barcodes](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/tutorials/ai-agents),
  a tutorial with pictures
- No code to test with? Make one with the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator)
  or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator)
- A code on paper, with no picture of it: read it with the free
  [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or
  [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) of [QR Code AI](https://qrcode-ai.com/en-US)
- [Source of the plugin](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin), under the MIT
  license, and its [releases](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin/releases)
- [Support](https://qrcode-ai-com.github.io/support/), [privacy](https://qrcode-ai-com.github.io/privacy/)
  and [terms](https://qrcode-ai-com.github.io/terms/)
