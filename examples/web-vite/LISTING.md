# Where this page is published

One folder, three public pages. They run the same files on engine 0.14.2.

| Page | Follows | Address |
|---|---|---|
| GitHub Pages | `main` | <https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/>, and the same address with the folder of a language, such as `fr/` or `pt-br/`: [texts/](texts/) holds one file for each |
| StackBlitz | a fixed tag | the button of [README.md](README.md) |
| Hugging Face | an upload | <https://huggingface.co/spaces/qrcode-ai-com/qrcode-barcode-scanner> |

## GitHub Pages

Nothing to do by hand. A merge to `main` that changes this folder starts [`pages.yml`](../../.github/workflows/pages.yml): it builds the page, publishes it, opens it at its public address and scans an image with the three profiles. It opens each language there and scans its pictures. It also reads the pictures there: the CodePen demo takes them from this site, so publish here first, then [update the Pen](../codepen/LISTING.md).

**Check.** The last run of <https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/workflows/pages.yml> is green, and **What runs here** on the page reads `0.14.2`. To check the languages from a checkout:

```sh
(cd tests/wasm-browser && npm ci && node ../../examples/web-vite/test/languages.mjs \
  https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/ /tmp/page-languages)
python3 scripts/check-demo-page.py --languages /tmp/page-languages/languages.json --example examples/web-vite
```

## StackBlitz

StackBlitz reads the folder from GitHub, so there is no account and no form. The link has three parts after the folder:

| Parameter | Value | Why |
|---|---|---|
| `file` | `src/main.js` | opens the code, not the source of the README |
| `view` | `preview` | a phone opens on the running scanner |
| `title` | `QR code and barcode scanner` | the name of the project |

The button opens the tag `demos-v0.14.2-r2`. After the pull request that changes the examples is merged, create the tag once on its merge commit, at once: until it exists, the StackBlitz, Binder and Colab buttons open nothing. A demo tag never moves. When the examples change and the engine does not, the next tag ends with `-r3`, and so on: `demos-v0.14.2` stays, without the file that lets Binder open it.

```sh
git fetch origin main
git tag -a demos-v0.14.2-r2 MERGE_COMMIT -m 'Examples on engine 0.14.2, with a light Binder session'
git push origin demos-v0.14.2-r2
```

**Open it once yourself before visitors do.** The first time StackBlitz sees a tag, it copies the whole repository: on 22 December 2026 a revision nobody had opened was still at **Cloning repo from GitHub** after seven minutes, while the tag `demos-v0.13.0`, opened before, ran. Leave the tab open until the page shows. If StackBlitz still says **Cloning** after ten minutes, open the link again in a new tab.

**Check.** Open the button in a private window. When the install is done, the page scans the parcel picture by itself: `https://qrc-ai.com/76xMa` and `STOCK-4827` appear, and **Engine version** reads `0.14.2`. When the preview has been idle, StackBlitz can answer a picture with a page of its own. The scanner then says that the picture did not load: reload the page.

## Hugging Face

The Space belongs to the organization [qrcode-ai-com](https://huggingface.co/qrcode-ai-com). Its former address redirects to it.

Upload after the green run of `pages.yml`: the card takes its sharing picture from GitHub Pages.

To publish a new build, build the page and upload it with its card. `hf auth login` asks for a token with write access to the organization.

```sh
cd examples/web-vite
npm ci
npm run build -- --base ./
cp huggingface-card.md dist/README.md
uvx --from huggingface_hub hf auth login
uvx --from huggingface_hub hf upload qrcode-ai-com/qrcode-barcode-scanner dist . \
  --repo-type space --delete '*' --commit-message 'Engine 0.14.2'
```

The Space keeps the script and the styles in `assets/`, as the build writes them.

The card, [huggingface-card.md](huggingface-card.md), holds every field of the Space: title, thumbnail, short description, licence and tags.

**Check.** In a private window, open <https://huggingface.co/spaces/qrcode-ai-com/qrcode-barcode-scanner> and wait for the two codes of the parcel picture. Then, from a checkout, run the same judge as the workflow:

```sh
image=$(python3 scripts/destination-acceptance.py stage /tmp/space-input)
(cd tests/wasm-browser && npm ci && node ../../distribution/acceptance/drivers/web-page.mjs \
  https://huggingface.co/spaces/qrcode-ai-com/qrcode-barcode-scanner "$image" /tmp/space-reports --channel chrome)
python3 scripts/check-demo-page.py /tmp/space-reports/page.json --example examples/web-vite --in-frame --ten-links
```
