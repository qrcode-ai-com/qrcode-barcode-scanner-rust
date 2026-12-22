# n8n template library · the label check with built-in nodes

What to submit to the [n8n template library](https://n8n.io/workflows/) for the label check that uses only n8n's own nodes. It calls the scanner's [HTTP service](../../../../distribution/http/README.md) on the same machine, so it needs no community node.

| File | sha256 |
|---|---|
| [qr-barcode-label-check.json](qr-barcode-label-check.json) | `18007a752cb6e382bdf10b50665542cf690cf2b9bebe728f92e3c1ce7bf92ae5` |

The workflow accepts a report by its content: a finished scan, no reader fault, no reached limit, and a text in every detection. It names no engine version, so a newer scanner needs no new template. A report that lacks one of these goes to **Review scan or service**.

## How it was checked

The node's test suite runs the workflow's own condition on reports of engine 0.14.0. The [n8n template job](../../../../.github/workflows/integration-n8n-template.yml) then runs the file in the n8n 2.48.7 server, against a stand-in of the HTTP service on engine 0.14.0: a match, a wrong value, an image without a code, a broken file, and a scan cut by its time budget.

## Submit it

1. Sign in to the [Creator portal](https://creators.n8n.io/login) and open the label check submitted before, which this file corrects. If the portal does not let you edit it, create a new template.
2. Upload `qr-barcode-label-check.json`, and paste the title, the description and the reviewer note below.
3. n8n answers by email. A new creator can have one template in review at a time.

## Title

Check label QR codes and barcodes against an expected value with QR Code AI

## Description

### Who this is for

Print and packaging teams can check a batch of label images before approving a print run. For example, a visitor badge may carry a QR link and a Code 128 identifier. Set the expected text to `STOCK-4827`. The workflow looks for that exact value among all decoded codes, even when the QR link appears first. It preserves leading zeros, spaces and case. A match confirms one expected value. Check any other required codes separately.

### How it works

Start the workflow manually. n8n reads the selected files, sends each image to your local QR Code AI scanner and checks the returned report. The scanner uses the Full profile. Decoded links stay closed.

- **Expected value found** returns the filename, expected text and decoded values.
- **Wrong value** returns the same fields so you can compare them.
- **No code found** identifies an image with a complete scan and no detections.
- **Unreadable image** identifies rejected input, such as a corrupt file.
- **Review scan or service** keeps incomplete scans, uncertain text, missing settings and service failures out of the other branches.

Compare the number of results with the number of input files. A missing file, an inaccessible folder or an empty pattern can leave you without a result.

### Setup

Use self-hosted n8n with access to the label directory. The workflow uses built-in nodes and requires no account, API key or community package. It depends on the [QR Code AI HTTP scanner](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/distribution/http#run-it) 0.1.6 or later, which you run yourself.

1. Start the scanner on the same host as the n8n worker. With n8n running directly on the host, you can use Docker.

```sh
docker run --rm --read-only --cap-drop ALL --security-opt no-new-privileges \
  -p 127.0.0.1:8080:8080 \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner-http@sha256:6e3496bf48b893d1a7f72796e94d2318feefb222d06fbc3c381be87922240fbd
```

2. Check `http://127.0.0.1:8080/healthz` from the worker. The image above answers with service 0.1.6 and engine 0.13.0. A later version works too. If n8n runs inside a container, run the scanner in the worker's network namespace, bind it to loopback with `HOST=127.0.0.1` and omit port publishing. Configure the worker to bypass proxies for loopback. Keep the unauthenticated service private. If local requests are restricted, consult your administrator.
3. Put your test labels in a folder the worker may read. In **Settings**, edit `imageFiles` and `expectedText`. Use a full path such as `/home/node/.n8n-files/labels/*.png`. Use PNG, JPEG, WebP or GIF images up to 8 MiB each, 4096 pixels per side and 16 million pixels in total per image.
4. Execute the workflow. Try a matching label, a deliberately wrong reference and an image without a code before checking a production batch.

### Privacy and customization

The supplied workflow posts image bytes to loopback and disables HTTP redirects. The scanner processes images in memory. n8n can expose file contents and results in its editor, temporary storage and logs. Review your installation's access and retention settings. Start with small batches and trusted files. You can connect the output branches to your own local report after checking what each branch contains.

## Note for the reviewer

The previous version required a community node outside the catalog. This revision uses only Manual Trigger, Edit Fields, Read/Write Files from Disk, HTTP Request, Switch and Sticky Note. No community package or credential is required. Self-hosted n8n and a local instance of the documented QR Code AI HTTP scanner 0.1.6 or later are required. The image goes to 127.0.0.1 only. HTTP redirects are disabled.

For a quick check, download the public sample below manually into the worker's allowed folder. Set the file pattern in Settings and try STOCK-4827, then STOCK-0001. The first run should match the Code 128 value. The second should report a mismatch. Both list two decoded values. The workflow does not visit the decoded QR link. With the local service stopped, the file should reach Review scan or service.

https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/v0.14.0/fixtures/symbology/mixed-code128-qr.png
