# CodePen listing · QR Code & Barcode Scanner

The public Pen is <https://codepen.io/editor/QR-CODE-AI/pen/01a2554d-d926-758a-bc4e-0a376ed5cd69>. It is on the Free plan, which allows public Pens. Under CodePen's
[licensing page](https://blog.codepen.io/documentation/licensing/) the code of a public Pen is
MIT, which matches this folder's license. The engine is not in the Pen: it is loaded from jsDelivr
and keeps its own license, `MIT AND Apache-2.0`, which the page and the description state.

## Update the Pen

A Pen does not follow this folder. After a change here is merged, sign in as the Pen's owner and
open the address above. Copy each file from the merged commit; on a Mac, `pbcopy` puts it on the
clipboard:

| Place in CodePen | Value | Copy it with |
| --- | --- | --- |
| Title | `QR code and barcode scanner: read an image in the browser` | |
| `index.html` | the whole file | `pbcopy < examples/codepen/index.html` |
| `style.css` | the whole file | `pbcopy < examples/codepen/style.css` |
| `script.js` | the whole file | `pbcopy < examples/codepen/script.js` |
| Description | the whole file | `pbcopy < examples/codepen/DESCRIPTION.md` |
| Tags | `qr-code`, `barcode`, `scanner`, `webassembly`, `javascript` | |
| Visibility | Public | |

For each one: click in the panel, select everything, paste, then save. The address does not change.

[`prefill.html`](prefill.html) creates a new Pen from the same files, for a copy or if the Pen is
lost: open the file in a browser and press **Create the Pen on CodePen**.

## Look at it before you leave

- The page opens on its title, one large box and two buttons, and scans nothing by itself.
- **Scan the sample** outlines both codes and gives two cards: `QR Code` with
  `https://qrc-ai.com/76xMa`, Copy and Open, and `Code 128` with `STOCK-4827` and Copy.
- **Copy** puts the text on the clipboard and reads **Copied**. **Open** opens a new tab.
- **Compare the profiles** fills three rows. Each one reads `QR Code, Code 128`, and **Complete**
  reads `yes`.
- Under **What runs here**, **Package version** and **Engine version** read `0.14.1`, and
  **WASM SHA-256** reads
  `b1cac1d54aaa8073a7cb7e69da4ac041a0bacf6602b7df95d45488451fe046a3`.
- A photo of a QR code dropped on the box shows its text in a card, with the code outlined.
- The description shows its pictures and links.
- The same is true in a private window, signed out.

## Check the public Pen

CodePen answers an automated browser with a verification page, so run this in a desktop session
where you can answer it. From the repository root, after `npm ci` in `tests/wasm-browser`:

```sh
image=$(python3 scripts/destination-acceptance.py stage /tmp/codepen-input)
cd tests/wasm-browser
node ../../distribution/acceptance/drivers/web-page.mjs \
  "https://codepen.io/editor/QR-CODE-AI/pen/01a2554d-d926-758a-bc4e-0a376ed5cd69" \
  "$image" /tmp/codepen-reports --wait 300 --channel chrome
cd ../..
python3 scripts/check-demo-page.py /tmp/codepen-reports/page.json --version 0.14.1 \
  --wasm-sha256 b1cac1d54aaa8073a7cb7e69da4ac041a0bacf6602b7df95d45488451fe046a3 \
  --page-key sdk/javascript --in-frame --ten-links
```

## Move to another engine version

Change the version, the tag and the two digests in `script.js`, and the version and the tag in
`index.html`, `DESCRIPTION.md`, `README.md`, this file, `test/pen.mjs`, `test/prefill.mjs` and the
workflow. Run `python3 examples/codepen/build-prefill.py`, take a new `screenshot.png` from the
workflow's artifact, reduce it to 128 colours, check that the scanner still reads both codes in it,
merge, then update the Pen as above.
