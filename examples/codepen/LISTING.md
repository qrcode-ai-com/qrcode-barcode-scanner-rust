# CodePen listing · QR Code & Barcode Scanner

The public Pen is <https://codepen.io/editor/QR-CODE-AI/pen/01a2554d-d926-758a-bc4e-0a376ed5cd69>. It is on the Free plan, which allows public Pens. Under CodePen's
[licensing page](https://blog.codepen.io/documentation/licensing/) the code of a public Pen is
MIT, which matches this folder's license. The engine is not in the Pen: it is loaded from jsDelivr
and keeps its own license, `MIT AND Apache-2.0 AND ISC`, which the page and the description state.

## Update the Pen

A Pen does not follow this folder. After a change here is merged, first wait for the green run of
[`pages.yml`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/workflows/pages.yml)
on that merge: the Pen takes its pictures from the site this run publishes.

**With one command.** CodePen's [API](https://blog.codepen.io/docs/api/api-v2/) is open to Free
accounts. Once, sign in as the Pen's owner, open **Settings**, **API**, press **Generate API Key** and
keep the key in a password manager: it acts on the whole account. Then, from the merged commit:

```sh
read -rs CODEPEN_API_KEY && export CODEPEN_API_KEY   # paste the key: it is not shown
python3 examples/codepen/update-pen.py               # what differs, nothing is written
python3 examples/codepen/update-pen.py --try         # builds on CodePen, saves nothing
python3 examples/codepen/update-pen.py --publish     # the three files, title, description and tags
```

`--publish` stops when the site does not serve one of the pictures yet, and when somebody saved the
Pen in between. CodePen keeps the older versions.

**By hand.** Sign in as the Pen's owner and open the address above. Copy each file from the merged
commit; on a Mac, `pbcopy` puts it on the clipboard:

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

The description holds no picture on purpose: CodePen shows only the pictures of its own servers, so a
banner or an icon from GitHub appears broken there.

A Free Pen holds three files and no picture, so its thumbnail is the one CodePen takes of the page. A
paid plan would let a file named `screenshot.png` at the root replace it.

## Look at it before you leave

- The page opens on the parcel picture and scans it: `Web address` with `https://qrc-ai.com/76xMa`,
  Open and Copy, then `Text` with `STOCK-4827` and Copy. Both codes are outlined on the picture.
- Another picture of the row is scanned as soon as you press it, and the page takes its colour.
- The last picture, **No code**, is a coffee: the page answers `No code found` and offers the parcel.
- **Copy** puts the text on the clipboard and reads **Copied**. **Open** opens a new tab.
- **Compare the three searches** fills three rows. For the parcel, each one reads
  `QR Code, Code 128` with its time.
- Under **What runs here**, **Package version** and **Engine version** read `0.16.0`, and
  **WASM SHA-256** reads
  `f210687f005d8240f82f1064db82ab375effd4f8b6d0a587ea07c0dae42b0df7`.
- A photo of a QR code dropped on the page shows its text in a card, with the code outlined.
- The description shows its links, and no broken picture.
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
python3 scripts/check-demo-page.py /tmp/codepen-reports/page.json --version 0.16.0 \
  --wasm-sha256 f210687f005d8240f82f1064db82ab375effd4f8b6d0a587ea07c0dae42b0df7 \
  --page-key sdk/javascript --in-frame --ten-links
```

## Move to another engine version

Change the version and the digest of the module in `src/engine.js`, and the version and the tag in
`index.html`, `DESCRIPTION.md`, `README.md`, this file, `test/pen.mjs`, `test/prefill.mjs` and the
workflow. Run `python3 examples/build-demos.py`, then `python3 examples/codepen/build-prefill.py`, take a new `screenshot.png` from the
workflow's artifact, reduce it to 128 colours, check that the scanner still reads both codes in it,
merge, then update the Pen as above.

## Change the pictures

The Pen loads its pictures from a dated folder of the site,
`https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/scenes/DATE/`, and checks the SHA-256 of
each one it scans. jsDelivr is not used for them: it refuses files of a repository larger than 50 MB.

Put the new pictures in `docs/assets/scenes/`, then run `python3 examples/build-demos.py`. It stops
and prints the line to add to `SCENE_SETS`, at its head: today's date and the SHA-256 of the
pictures. Add it after the others, then run the two programs above. They make the new folder and
write it in both pages. The older folders stay, because saved Pens still ask for them, and the
program refuses a change in one. Merge, wait for the site, then update the Pen.
