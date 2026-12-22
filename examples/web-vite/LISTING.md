# Where this page is published

One folder, three public pages. They run the same files on engine 0.14.0.

| Page | Follows | Address |
|---|---|---|
| GitHub Pages | `main` | <https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/> |
| StackBlitz | a fixed tag | the button of [README.md](README.md) |
| Hugging Face | an upload | <https://huggingface.co/spaces/ThibautMELEN/qrcode-barcode-scanner> |

## GitHub Pages

Nothing to do by hand. A merge to `main` that changes this folder starts [`pages.yml`](../../.github/workflows/pages.yml): it builds the page, publishes it, opens it at its public address and scans the sample with the three profiles.

**Check.** The last run of <https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/workflows/pages.yml> is green, and **What runs here** on the page reads `0.14.0`.

## StackBlitz

StackBlitz reads the folder from GitHub, so there is no account and no form. The link has three parts after the folder:

| Parameter | Value | Why |
|---|---|---|
| `file` | `src/main.js` | opens the code, not the source of the README |
| `view` | `preview` | a phone opens on the running scanner |
| `title` | `QR code and barcode scanner` | the name of the project |

The button opens the tag `demos-v0.14.0`. After the pull request that moves the examples is merged, create the tag once on its merge commit. A demo tag never moves.

```sh
git fetch origin main
git tag -a demos-v0.14.0 MERGE_COMMIT -m 'Examples on engine 0.14.0'
git push origin demos-v0.14.0
```

**Open it once yourself before visitors do.** The first time StackBlitz sees a tag, it copies the whole repository: on 22 December 2026 a revision nobody had opened was still at **Cloning repo from GitHub** after seven minutes, while the tag `demos-v0.13.0`, opened before, ran. Leave the tab open until the page shows.

**Check.** Open the button in a private window. When the install is done, press **Scan the sample**: `https://qrc-ai.com/76xMa` and `STOCK-4827` appear, and **Engine version** reads `0.14.0`.

## Hugging Face

The Space is under a personal account. It moves to the publisher once, then gets the new build.

1. Signed in, open <https://huggingface.co/organizations/new>. Organization username: `qrcode-ai-com`. Full name: `QR Code AI`. Website: `https://qrcode-ai.com/`. GitHub username: `qrcode-ai-com`. Organization type: company.
2. Open <https://huggingface.co/spaces/ThibautMELEN/qrcode-barcode-scanner/settings>, section **Rename or transfer this Space**. New owner: `qrcode-ai-com`. Name: `qrcode-barcode-scanner`. The former address then redirects.
3. Build the page and upload it with its card. `hf auth login` asks for a token with write access to the organization.

   ```sh
   cd examples/web-vite
   npm ci
   npm run build -- --base ./
   cp huggingface-card.md dist/README.md
   uvx --from huggingface_hub hf auth login
   uvx --from huggingface_hub hf upload qrcode-ai-com/qrcode-barcode-scanner dist . \
     --repo-type space --delete '*' --commit-message 'Engine 0.14.0'
   ```

The card, [huggingface-card.md](huggingface-card.md), holds every field of the Space: title, thumbnail, short description, licence and tags.

**Check.** In a private window, open <https://huggingface.co/spaces/qrcode-ai-com/qrcode-barcode-scanner> and press **Scan the sample**. Then, from a checkout, run the same judge as the workflow:

```sh
image=$(python3 scripts/destination-acceptance.py stage /tmp/space-input)
(cd tests/wasm-browser && npm ci && node ../../distribution/acceptance/drivers/web-page.mjs \
  https://huggingface.co/spaces/qrcode-ai-com/qrcode-barcode-scanner "$image" /tmp/space-reports --channel chrome)
python3 scripts/check-demo-page.py /tmp/space-reports/page.json --example examples/web-vite --in-frame --ten-links
```

After the move, change the Space address in this file, in [README.md](README.md) and in the README of the repository.
