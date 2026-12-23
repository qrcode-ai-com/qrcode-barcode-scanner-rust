# Read the Docs · publication sheet

The pages of this folder are the documentation site of the PyPI package `qrcode-barcode-scanner`.
Read the Docs builds them from `main` with `.readthedocs.yaml`. Read the Docs Community is free for
open source and shows one small advertisement on each page.

## Import the project, once

The first name decides the address, so type it exactly. It cannot be changed later without help from
the support team.

1. Sign in at `https://app.readthedocs.org/` with a GitHub account that has admin access to the
   repository. The account and the terms of Read the Docs are the owner's.
2. Press **Add project**, type `qrcode-barcode-scanner-rust`, choose the repository, and press
   **Continue**. If it is not in the list, install the Read the Docs GitHub App for this repository
   only, or choose **Configure manually**.
3. Fill the form with the values below and press **Next**.
4. Press **This file exists**. The first build starts.

| Field | Value |
| --- | --- |
| Name | `qrcode-barcode-scanner` |
| Repository URL | `https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust.git` |
| Default branch | `main` |
| Language | English |

Then, in **Settings**:

| Field | Value |
| --- | --- |
| Name | `QR Code & Barcode Scanner for Python` (the address does not change) |
| Description | `Read QR codes and barcodes from an image in Python. One call returns the text, format and position of each code. Prebuilt wheels, no system library.` |
| Project homepage | `https://qrcode-ai.com/en-US/qr-code-scanner/sdk/python` |
| Programming language | Python |
| Tags | `qr-code, barcode, scanner, python, ean, code128, datamatrix` |
| Default version | `latest` |
| Path to the configuration file | empty: `.readthedocs.yaml` is at the root |

Leave the versions of the Git tags inactive: a tag before this folder existed cannot be built.

## Check that it is public

In a signed-out window or a terminal:

```sh
curl -sSIL https://qrcode-barcode-scanner.readthedocs.io/ | grep -i '^HTTP\|^location'
curl -sS https://qrcode-barcode-scanner.readthedocs.io/en/latest/ | grep -c 'STOCK-4827'
curl -sS https://qrcode-barcode-scanner.readthedocs.io/en/latest/ | grep -o 'https://qrcode-ai.com/en-US/[a-z0-9/-]*' | sort -u | wc -l
curl -sS https://qrcode-barcode-scanner.readthedocs.io/sitemap.xml | grep -c '<loc>'
```

The last answer is `200`, the page holds `STOCK-4827`, the third command counts 10 links, and the
sitemap lists the 8 pages.

## After a release of the package

The pages name the version of the package. `.github/workflows/python-site.yml` installs that version
from PyPI and runs every example, so a page that no longer tells the truth fails there.

The project was configured by hand, so Read the Docs does not see a change of `main` by itself. Open
<https://app.readthedocs.org/projects/qrcode-barcode-scanner/>, sign in and press **Build version** for
`latest`. To have each change of `main` built without a click, the owner adds a webhook once:

1. Read the Docs, **Settings**, **Integrations**, **Add integration**, **GitHub incoming webhook**. The page
   shows an address and a secret.
2. GitHub, **Settings** of the repository, **Webhooks**, **Add webhook**. Paste the address in
   **Payload URL** and the secret in **Secret**. Choose **Let me select individual events** and mark
   **Branch or tag creation**, **Branch or tag deletion** and **Pushes**. Then **Add webhook**.
