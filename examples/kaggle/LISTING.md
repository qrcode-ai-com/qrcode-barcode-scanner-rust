# Kaggle listing kit · QR Code & Barcode Scanner demo

The values and steps to publish `qrcode-barcode-scanner-demo.ipynb` as a public Kaggle notebook
(destination `round2-15`). Nothing here has been pushed to Kaggle: the account, the terms, the
phone check, the sign-in and the push are the owner's. The engine repository's workflow
`demos.yml` runs the same notebook from top to bottom on every change, with the same package and
the same sample, and judges its three reports.

## Decisions for the owner

1. **Terms fit. Decided on 22 November 2026: (b).** Kaggle's terms limit the services to "your
   own internal, personal, non-commercial use, and not on behalf of or for the benefit of any
   third party", and allow one account per person, with no shared account. Options:
   - (a) Publish from the owner's one personal account as an open-source tutorial, the notebook
     linking only the source repository and the PyPI page, and the QR Code AI product links
     staying in this repository's README. This was the earlier recommendation.
   - **(b) Chosen.** Add the QR Code AI product links to the notebook and accept the terms risk.
     The owner chose it on 22 November 2026: the listing is worth having only with the links and
     the pictures. The notebook holds the ten QR Code AI links, six of them in its first cell with
     the Ask AI links, and `tools/check_folder.py` refuses a notebook without them. The terms risk stays:
     the notebook is published from one personal account and links a commercial product.
   - (c) Skip Kaggle. The only option with no terms risk.
2. **Licence notice.** Kaggle shows a public notebook as released under Apache 2.0. The notebook's
   own cells are project-authored MIT source in this repository; the engine 0.14.0 it installs
   from PyPI ships under the MIT License and the Apache License 2.0 (`MIT AND Apache-2.0`, with
   the GS1 NOTICE), and no engine source is pasted in a cell. Publishing means
   accepting that Kaggle shows the cells under Apache 2.0 as well.
3. **Kaggle username.** The notebook's address is `https://www.kaggle.com/code/<username>/qr-code-barcode-scanner-demo`.
   The slug follows the title (Kaggle lowercases it and turns every other character into a
   dash), so the title below gives that slug.

## Field values

| Field | Value |
| --- | --- |
| Title | `QR Code & Barcode Scanner demo` |
| Slug | `qr-code-barcode-scanner-demo` |
| Notebook file | `qrcode-barcode-scanner-demo.ipynb` |
| Language | Python |
| Type | Notebook |
| Visibility | Public (`is_private: false`) |
| Accelerator | None (`enable_gpu: false`) |
| Internet | On (`enable_internet: true`): the first code cell installs the package from PyPI and the second downloads the sample |
| Environment | Pin to original environment (`docker_image_pinning_type: original`), so a later Kaggle image does not change the recorded run |
| Data sources | None: the sample comes from the release tag by URL and its SHA-256 is checked |
| Tags | `computer vision`, `image`, `python`, `beginner` (`keywords` in `kernel-metadata.json`; check them on the Settings pane after the first push and keep the ones Kaggle offers) |

Subtitle, for the notebook's header if Kaggle asks for one:

```text
Read a QR code and a Code 128 barcode with the open-source qrcode-barcode-scanner package from PyPI.
```

Short description, for a profile post or a discussion:

```text
Read QR codes and barcodes in Python with the open-source package qrcode-barcode-scanner 0.14.0. The notebook installs it from PyPI, reads a QR code and a Code 128 barcode from one sample image, saves the reports as JSON, and scans every image you add to your copy. The decoder runs in the Kaggle session.
```

### Privacy answers

The notebook sends no image anywhere: it downloads the package from PyPI and the sample image
from the scanner's GitHub release tag, and decodes the sample inside the Kaggle session. It reads
no Kaggle dataset, no secret and no file of the reader. A reader who forks it and adds an image
runs the scan in their own Kaggle session.

Pages a form may ask for, planned on the organization's site and live after the owner's review:

- Privacy: `https://qrcode-ai-com.github.io/privacy/`
- Terms: `https://qrcode-ai-com.github.io/terms/`
- Support: `https://qrcode-ai-com.github.io/support/`

Source and issues: `https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust` and
`https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues`.

## Publish it

Only the owner can do steps 1 and 2: they accept Kaggle's terms and verify a phone number.

1. Open `https://www.kaggle.com/account/login`, sign in to the owner's one personal account or
   choose **Register**, and accept the terms.
2. Open `https://www.kaggle.com/settings` and verify the phone number. Kaggle gives a notebook
   Internet access after that, and the install cell needs it. If Kaggle asks for an identity
   check, it is the owner's too.
3. From a clean checkout of the engine repository at the commit to publish, install the Kaggle CLI
   in a new environment and sign in through the browser. No token is copied.

   ```sh
   python3 -m venv /tmp/kaggle-cli
   /tmp/kaggle-cli/bin/python -m pip install kaggle==2.2.5
   /tmp/kaggle-cli/bin/kaggle auth login
   ```

4. Copy the folder, put the account's username in the copy's metadata, and push it. The edited copy
   is never committed.

   ```sh
   cp -R examples/kaggle /tmp/kaggle-push
   sed -i.bak "s/KAGGLE_USERNAME/<username>/" /tmp/kaggle-push/kernel-metadata.json
   /tmp/kaggle-cli/bin/kaggle kernels push -p /tmp/kaggle-push
   ```

   The first push creates the notebook and runs it from a clean state on Kaggle's CPU machine.
   Kaggle uploads only the notebook named by `code_file` and the metadata; the README and this
   file stay here.
5. Poll the run until it reads `complete`, then fetch what it wrote:

   ```sh
   /tmp/kaggle-cli/bin/kaggle kernels status <username>/qr-code-barcode-scanner-demo
   /tmp/kaggle-cli/bin/kaggle kernels output <username>/qr-code-barcode-scanner-demo -p /tmp/kaggle-output
   ```

   `/tmp/kaggle-output` then holds the log and `scan-reports/fast.json`, `frame.json` and
   `full.json`. Judge them with the engine's driver from the same checkout:

   ```sh
   python3 scripts/destination-acceptance.py reports --kind package \
     --produced-by "kaggle kernels push, the notebook's own cells" \
     --fast /tmp/kaggle-output/scan-reports/fast.json \
     --frame /tmp/kaggle-output/scan-reports/frame.json \
     --full /tmp/kaggle-output/scan-reports/full.json \
     --destination "Kaggle Notebooks" --identifier qrcode-barcode-scanner --version 0.14.0 \
     --url https://www.kaggle.com/code/<username>/qr-code-barcode-scanner-demo \
     --install "%pip install qrcode-barcode-scanner==0.14.0, in the notebook" \
     --receipt /tmp/kaggle-receipt.json
   python3 scripts/destination-acceptance.py removed --not-applicable --receipt /tmp/kaggle-receipt.json
   ```

   The removal happens in the Kaggle session, in the notebook's last cell; its output is the
   proof, so the receipt records it as not applicable on this machine.
6. Sign out, or open a private window, and read the public page back: the version number, the
   rendered outputs of every cell (`qr_code https://qrc-ai.com/76xMa` and `code128 STOCK-4827`
   under the sample, the three profiles with `budget_exhausted: False`, the empty result, the
   `QRS-001` error, the wheel name and SHA-256, the removal lines), the ten QR Code AI links with
   their `href`, the Apache 2.0 notice, and the environment image
   under **Logs**.
7. Keep the receipt with the notebook URL, the version number, the Kaggle image, the engine
   commit, the wheel identity and the link decision in the scanner workspace, outside this
   repository.

## Upkeep per release

Bump the pin in the install cell, the sample's tag, `VERSION` and the module table, then store the
outputs of a new run, as for `examples/notebooks/` (the checker holds the pin to
`binder/requirements.txt`). Then push again
from the owner's shell. A workflow of this repository cannot push: it would need the token in
the secrets context, which `scripts/check-publish-guards.py` forbids. Kaggle refreshes its image
about every two weeks; the pinned original environment keeps the recorded run, and a monthly run
of the latest environment shows a break early.

## Sources

Read on 21 November 2026.

- Kaggle CLI 2.2.5, `kernels push` and `kernels status`: https://github.com/Kaggle/kaggle-cli/blob/main/docs/kernels.md
- Kernel metadata fields: https://github.com/Kaggle/kaggle-cli/blob/main/docs/kernels_metadata.md
  (the push code warns when the title does not give the id's slug, and accepts
  `docker_image_pinning_type` `original` or `latest`)
- Notebooks documentation (Internet setting, `/kaggle/working`, image updates and pinning): https://www.kaggle.com/docs/notebooks
- The Python image, Python 3.13 on a Colab base: https://github.com/Kaggle/docker-python/blob/main/Dockerfile.tmpl
- Terms: https://www.kaggle.com/terms
- Sign-in of the CLI, read on 21 December 2026: https://github.com/Kaggle/kaggle-cli/blob/main/docs/README.md
- Phone verification and the Internet switch, a forum thread: https://www.kaggle.com/discussions/product-feedback/255038
