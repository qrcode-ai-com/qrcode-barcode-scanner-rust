# n8n template library · submission kit

What is submitted to the [n8n template library](https://n8n.io/workflows/), and the steps up to the
submit button. n8n reviews one template of a new creator at a time, and its
library does not accept this community node. The
[packed order check, with built-in nodes](built-in-nodes/LISTING.md), is
[in the library](https://n8n.io/workflows/26220-check-packed-orders-from-qr-and-barcodes-with-a-self-hosted-scanner-and-email/).
Keep this one for the day n8n accepts the node. The rules are n8n's
[template submission guidelines](https://docs.n8n.io/contribute/create-templates/submission-guidelines),
[sticky note guidelines](https://docs.n8n.io/contribute/create-templates/sticky-note-guidelines) and
[submission steps](https://docs.n8n.io/contribute/create-templates#submit-a-template).

## The files

| File | What it is | sha256 |
|---|---|---|
| [qr-barcode-label-check.json](qr-barcode-label-check.json) | The workflow to submit, exactly as committed | `bc68fbbd568c024a9af0b8665cd0663ce7c10d4bfa15eca2fbef525826dcc942` |
| `n8n-canvas.png` in the CI artifact | The image of the workflow, from the n8n 2.48.7 editor | in the `SHA256SUMS` file of the artifact |

The workflow's name is `Check QR codes and barcodes in label images against an expected value`.
The Creator portal writes the library title and description itself, so no other text is needed.
The yellow overview note holds `How it works`, `Setup` and `Customization` (207 words), and three
white section notes label the steps, as the sticky note guidelines ask.

The [n8n template job](../../../.github/workflows/integration-n8n-template.yml) imports this exact
file into n8n 2.48.7 and runs it, as the guidelines ask before submitting (see
[How it was checked](README.md#how-it-was-checked)). Each run uploads the artifact
`n8n-template-in-n8n-2.48.7`: the canvas screenshot `n8n-canvas.png`, the executions, the acceptance
receipt and a `SHA256SUMS` file covering them.

## What the template depends on

- The community node `@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` 0.1.10, on the engine
  `@qrcode-ai-com/qrcode-barcode-scanner-wasm` 0.16.0 (`MIT AND Apache-2.0 AND ISC`). npm must serve it
  before the template is submitted (owner step 1). The overview note names the package and its
  version, links n8n's
  [community node installation](https://docs.n8n.io/integrations/community-nodes/installation-and-management)
  page, and says the template was tested on n8n 2.48.7.
- Self-hosted n8n. The node is not verified by n8n, and the guidelines say that unverified
  community nodes require self-hosting; the overview note says n8n Cloud cannot install it.
- No credential, no webhook, no pinned data and no account of the owner. The only values to set
  are `expectedText` and `imageFiles` in the **Settings** node.

## Owner steps

1. Check that npm still serves the version the overview note names:
   `npm view @qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner version` must print `0.1.10`. If a
   later version is out, update the note, this file and the template README first.
2. In a clean self-hosted n8n 2.48.7, open **Settings**, **Community nodes**, select **Install**,
   enter `@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner`, accept the risk notice and install.
3. Open **Workflows**, choose **Import from File** and select `qr-barcode-label-check.json`. Put the
   [sample picture of a parcel](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/parcel.jpg),
   an image without a code and a file that is not an image in `~/.n8n-files/labels`, set
   `imageFiles` to `/home/node/.n8n-files/labels/*` and `expectedText` to `STOCK-4827`, then select
   **Execute workflow**. The picture must reach **Expected value found**, the blank image
   **No code found** and the corrupt file **Unreadable image**. The CI run takes the same three
   branches with its own images and the node packed from the checkout; here the package comes from npm.
4. Download the artifact `n8n-template-in-n8n-2.48.7` of the latest green run of the n8n template
   job on `main`, and check `n8n-canvas.png` against its `SHA256SUMS`. That
   is the image of the workflow n8n asks for when a template uses a community node.
5. Create a creator account at [creators.n8n.io/register](https://creators.n8n.io/register).
6. Sign in to the [Creator portal](https://creators.n8n.io/login) and submit
   `qr-barcode-label-check.json`. Where the portal accepts an image, add `n8n-canvas.png`.
7. Wait for n8n's email. A new creator can have one template in review at a time.

## Notes for the review

The workflow, its notes and these steps were written with AI assistance. The n8n guidelines accept
AI-assisted work that the submitter has reviewed and tested; the submitter is responsible for the
result, so read the workflow and its notes before submitting. If the portal asks for a note to the
reviewer, this text states the dependency:

```text
The scan step is the community node @qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner 0.1.10 (unverified, self-hosted n8n only). It decodes QR codes and barcodes on the n8n instance with an open-source engine; no image is uploaded and no credential is needed. Tested on self-hosted n8n 2.48.7 with an image holding a QR code and a Code 128, an image without a code and a corrupt file.
```
