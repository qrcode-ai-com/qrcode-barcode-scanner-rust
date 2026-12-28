# What changed

## 0.1.4

- The MCP server 0.4.4 and the skill 0.2.12 come with the package, on scanner engine 0.16.0. An EAN-13 or UPC-A barcode now reads in a picture cut at its bars. The `full` profile reads more QR codes that are small, blurred or covered at a corner.
- Scans that Pi sends together wait their turn. Before, some of them failed with `QRSMCP_BUSY`.

## 0.1.3

- The MCP server 0.4.3 and the skill 0.2.11 come with the package, on scanner engine 0.15.0. A picture with several QR codes gives more of them, and fewer barcodes that are not there are reported.

## 0.1.2

- The MCP server 0.4.2 and the skill 0.2.10 come with the package, on scanner engine 0.14.2. It is a security update: a crafted picture could hold a scan or exhaust the memory ([the two advisories](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/security/advisories)).

## 0.1.1

- The page opens on a photo with five codes and the answer the agent gives, and shows a picture without a code.
- The skill 0.2.9 compares each engine file with its published digest before it loads it.
- The MCP server 0.4.1 comes with the package, on scanner engine 0.14.1. The tool and its answers do not change.

## 0.1.0

- First version. The tool `scan_file` reads the QR codes and barcodes of a PNG, JPEG, WebP or GIF picture in the project folder.
- The skill `qrcode-barcode-scanner` 0.2.7 tells Pi when to scan a picture and how to answer.
- The MCP server 0.4.0 comes with the package, so Pi downloads nothing when a session starts.
