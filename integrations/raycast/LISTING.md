# Raycast Store listing · QR Code & Barcode Scanner

The Raycast Store takes an extension through a pull request to
[raycast/extensions](https://github.com/raycast/extensions): the extension goes in
`extensions/qrcode-barcode-scanner/` of a fork, and Raycast publishes it when its reviewers merge
the pull request. This file holds the values of that listing, the pull request text and the
owner's steps. Nothing here is submitted.

## The folder the pull request carries

`scripts/stage-store.py` writes it from a commit of this repository. It takes the files
the Store ships (`package.json`, `package-lock.json`, `tsconfig.json`, `eslint.config.js`,
`.prettierrc`, `.gitignore`, `CHANGELOG.md`, `src/`, `assets/` and the pictures of
`metadata/`; the license is the one of raycast/extensions, MIT), puts [STORE.md](STORE.md) in place of the README, sets the author and
drops the `test` script, which needs files that stay here. It refuses any file it does not
classify, and it checks the result against the Store rules it can check offline.

```sh
python3 integrations/raycast/scripts/stage-store.py stage --out /absolute/new/folder --author <raycast-username>
python3 integrations/raycast/scripts/stage-store.py check /absolute/new/folder
```

The job `store` of [integration-raycast.yml](../../.github/workflows/integration-raycast.yml)
stages it on every pull request that touches the extension and checks it the way raycast/extensions
does:

- `npm ci`, then `ray validate` against `https://www.raycast.com/schemas/extension.json`. Every
  stage is ready except the author: `ray validate` looks `qrcode-ai-com` up in Raycast's user
  directory and gets 404, because no Raycast account has that username. The job accepts that one
  error and refuses any other. It goes away when the author is the owner's Raycast username.
- `ray build -e dist`, which needs no account.
- Raycast's screenshot checker (`scripts/check_metadata_images.py` and `check_raycast_images.py`
  of raycast/extensions at commit `1aef446889476810eebd08301d03f2ff8ae74c0b`, verified by sha256).
  It passes with no screenshot and checks every screenshot added to `metadata/`.
- The built extension, copied into a new folder, scans the mixed QR and Code 128 fixture with
  the published `qrscan`, installed with Homebrew as the page says, in the fast, frame and full
  profiles, with Time Limit at No Limit as the acceptance contract asks (an unbounded scan never
  depends on the machine). Each report must name the version that `qrscan --version` prints. The acceptance
  receipt records the exact texts, then the folder is removed and the receipt closed.

The job keeps `kit/` as the artifact `raycast-store-kit`: the staged folder as
`qrcode-barcode-scanner-raycast-store.tar.gz` with its `SHA256SUMS`, the `ray validate` log and the
acceptance receipt. The archive is reproducible: the same commit gives the same bytes in any time
zone. At the commit that added this file, its sha256 is in the run of its pull request.

## Listing values

All of them come from `package.json`; the Store reads them from there.

- Name (folder and URL): `qrcode-barcode-scanner`
- Title: `QR Code & Barcode Scanner`
- Description (151 characters):

  ```text
  Read the QR codes and barcodes in an image from Finder or the clipboard, then copy the texts or the scan report. Needs qrscan, installed with Homebrew.
  ```

- Categories: `Developer Tools`, `Productivity`
- Keywords: `qr code`, `barcode`, `scanner`, `ean`, `code 128`, `data matrix`
- Command: **Scan Image for Codes** (`scan-image`, view), no subtitle
- Preferences: **qrscan Path** (optional file), **Scan Profile** (Full, Fast, Frame),
  **Time Limit** (Profile Default, No Limit)
- License: `MIT`. Platforms: `macOS`. Icon: `assets/icon.png`, 512 × 512 PNG.
- Author: the owner's Raycast username. No `owner` field: raycast/extensions refuses
  organisation extensions unless Raycast allows them.

## Pull request text

The title raycast/extensions uses for a new extension:

```text
Add qrcode-barcode-scanner extension
```

The body follows its template. Fill in the screencast, and tick each box only after doing it.

```markdown
## Description

QR Code & Barcode Scanner reads every QR code and barcode in an image on the Mac. Select an image in Finder, or copy an image file, and run **Scan Image for Codes**. Each code is one list item with its text and format; the actions copy or paste the text, copy every text of the image, or copy the full JSON scan report (formats, exact bytes, positions and the quality score). With the Full and Fast profiles, the first code carries a score tag that says how well it scans.

It reads 20 formats in one pass, including QR Code, Micro QR, rMQR, Data Matrix, Aztec, PDF417, EAN-13, UPC-A, Code 128 and GS1 DataBar, and several codes of different formats in one image come back together, with the scan report and the score.

**How it differs from existing extensions**

- **QR Code Scanner** and **ScreenOCR** read codes that are on the screen. **Camera Barcode Scanner** reads labels through the camera. This extension reads image files: the one selected in Finder, or copied.
- **Apfel** also reads a code from a copied image or a file, beside its Apple Intelligence tools, and shows the result as one text. This extension lists each code with its format, exact text and image score. It needs `qrscan`, not Apfel or auge.
- It reads several codes in one image, of 20 formats, and keeps the exact text of each one.
- It gives a report and a score that says how well a QR code scans, which helps to check artwork before printing.

**Notes for review**

- The scan runs `qrscan`, the command line of the open-source QR Code & Barcode Scanner engine (https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust), on the Mac. The image is sent nowhere and the extension makes no network request.
- The user installs `qrscan` once with Homebrew (`brew install qrcode-ai-com/tap/qrscan`, a formula pinned by sha256). The extension does not download or bundle a binary.
- The extension is MIT; `qrscan` is a separate program under MIT, Apache-2.0 and ISC.
- When `qrscan` is missing, the command says where it looked and offers to copy the install command.
- A decoded link is shown, copied or pasted, and never opened.

## Screencast

<!-- the screencast or the screenshots -->

## Checklist

- [ ] I read the [extension guidelines](https://developers.raycast.com/basics/prepare-an-extension-for-store)
- [ ] I read the [documentation about publishing](https://developers.raycast.com/basics/publish-an-extension)
- [ ] I ran `npm run build` and [tested this distribution build in Raycast](https://developers.raycast.com/basics/prepare-an-extension-for-store#metadata-and-configuration)
- [ ] I checked that files in the `assets` folder are used by the extension itself
- [ ] I checked that assets used in the `README` are located outside the metadata folder if they were not generated with our [metadata tool](https://developers.raycast.com/basics/prepare-an-extension-for-store#how-to-use-it)
```

raycast/extensions asks for no AI disclosure. If the owner wants to say how the code was
written, the Description is the place.

## The owner's steps

1. **Raycast account.** Raycast takes a public extension under a personal username. An
   organisation (`owner`) makes it private to that organisation, unless Raycast allows it to be
   public (OpenQR has this, with `"access": "public"`). The username is the `raycast.com/<username>` part, capitals included, and the Store page
   shows it as the author.
2. **Install `qrscan` and run the extension.** `brew install qrcode-ai-com/tap/qrscan`, then in
   `integrations/raycast`: `npm ci` and `npm run dev`.
3. **Screenshots, 3 to 6.** They can only be taken inside Raycast, with its own **Window Capture**:
   give it a hotkey in Raycast's settings, open the view, press the hotkey, tick **Save to
   Metadata** and capture. Keep one colorful wallpaper and one appearance for all of them, and show
   no private data. First set **Time Limit** to **No Limit** in the preferences of the extension, so
   that a busy Mac does not cut a scan. The command reads the image selected in Finder, so each
   picture starts there, with a picture of `docs/assets/scenes`:

   | Picture | Select in Finder | What the window must show |
   |---|---|---|
   | 1. Five codes at once | `market.jpg` | `https://qrcode-ai.com`, QR Code, with the tag **Score 72 · good**, then `CRATE-07`, Data Matrix, `PAID 14.50`, Aztec, `2400612002405`, EAN-13, and `48120612`, Code 128 |
   | 2. The actions | `parcel.jpg`, then ⌘K on the first code | **Copy Text**, **Paste Text**, **Copy All Texts**, **Copy Scan Report**, over `https://qrc-ai.com/76xMa` and `STOCK-4827` |
   | 3. A Wi-Fi poster | a picture of a guest Wi-Fi poster | `WIFI:T:WPA;S:Palm House;P:sunny-side-up;;`, QR Code, with the tag **Score 88 · excellent** |
   | 4. A sheet of shelf labels | a picture of it | `https://qrcode-ai.com`, QR Code, with the tag **Score 60 · acceptable**, then the Data Matrix and the six barcodes of the sheet |
   | 5. A flyer before printing | a proof of the flyer | `https://qrc-ai.com/JnlKm`, QR Code, with the tag **Score 65 · acceptable** |

   Window Capture writes 2000 × 1250 PNG files into `integrations/raycast/metadata/`. Commit them
   there in a pull request of this repository, whose CI runs Raycast's own checker on them.

   The five pictures were taken on 26 December 2026 in Raycast, with the scanner 0.15.0. They
   were taken with the screen capture of macOS on a plain gradient, at the size Window Capture
   writes: Window Capture asks for the right to record the screen, which was not given. Take them
   again when the window changes.
4. **Distribution build.** Run `npm run build` in `integrations/raycast` and open the extension
   in Raycast once more, as the checklist asks.

   Done on 26 December 2026, 18:44 UTC, by an agent on the owner's Mac: the built extension read
   the eight codes of the shelf labels and the five of the market picture, and **Copy Text** put
   the text on the clipboard. A picture copied alone, **Paste Text** and the message without
   `qrscan` were not tried on the screen; the tests of the command cover them.
5. **Fork and branch.** Fork raycast/extensions on GitHub and clone the fork. Then, from this
   repository:

   ```sh
   python3 integrations/raycast/scripts/stage-store.py fork --clone /path/to/the/fork --author <raycast-username>
   ```

   It checks that the clone is raycast/extensions or a fork with a clean tree and no
   `qrcode-barcode-scanner` folder yet, creates the branch `ext/qrcode-barcode-scanner`, writes the
   folder with the screenshots and commits it as `Add qrcode-barcode-scanner extension`, with the
   clone's own git identity and no trailer. It never pushes.
6. **Open the pull request.** Push the branch to the fork and open the pull request into `main`
   with the text above. The other route Raycast documents is `npm run publish` in a folder staged
   with `--author`: it asks for a GitHub sign-in and opens the pull request itself.
7. **Review.** Raycast announces up to 15 business days before the first answer. Answer each comment: a pull request is
   marked stale after 14 days without activity and closed after 21. A change asked by the
   reviewers goes first into this repository, then into the fork with `fork --update` on a new
   branch, or by hand.

## What can still block it

- **Similar extensions.** Raycast refuses an extension that gives "very similar value" to one
  already in the Store, and several QR code extensions are there. Search the Store for `qr` and
  `barcode` before opening the pull request. The Description names what this one does: image
  files, 20 formats in one pass, the scan report and the score. The closest ones do another job:
  **QR Code Scanner** reads a code shown on the screen, **Camera Barcode Scanner** reads with the
  camera, and **ScreenOCR** reads text on the screen and finds codes in it.
- **An extra install.** Raycast prefers extensions that need no separate download. `qrscan` comes
  from a Homebrew formula pinned by sha256, the route Raycast lists as acceptable. If the reviewers
  refuse it, the engine's npm package for browsers, under the same MIT, Apache-2.0 and ISC licenses, can
  run inside the extension: that is a change of this extension, to decide before the next round.
