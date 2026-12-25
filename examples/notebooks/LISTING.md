# Notebook listing kit · Google Colab and Binder

What to do so that `scan-images.ipynb` opens at its new version on Google Colab (destination
`round2-14`) and on Binder (destination `round2-13`). Neither host has a form to fill or an account
to create: both open the notebook from a tag of this repository.

## Publish it

1. Merge the change of the hosted examples. The buttons of the READMEs name the new tag in the
   same change.
2. Cut the tag on that commit at once: until it exists, the buttons open nothing. Only the owner creates a `demos-v*` tag.

   ```sh
   git fetch origin && git tag -a demos-v0.14.2-r2 origin/main -m 'Examples on engine 0.14.2, with a light Binder session'
   git push origin demos-v0.14.2-r2
   ```

3. Open both addresses once, before a visitor does.

| Host | Address |
| --- | --- |
| Google Colab | `https://colab.research.google.com/github/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/demos-v0.14.2-r2/examples/notebooks/scan-images.ipynb` |
| Binder | `https://mybinder.org/v2/gh/qrcode-ai-com/qrcode-barcode-scanner-rust/demos-v0.14.2-r2?urlpath=doc/tree/examples/notebooks/scan-images.ipynb` |

## Rebuild the notebook of each language

`scan-images.fr.ipynb`, `.de`, `.es`, `.pt-BR`, `.it` and `.ja` hold the code cells of `scan-images.ipynb`,
the photographs of their language and the words of `texts/<language>.md`. After a change of the English
notebook, of these words or of the photographs, write and run them again:

```sh
python3 -m venv /tmp/notebooks
/tmp/notebooks/bin/pip install -r binder/requirements.txt
/tmp/notebooks/bin/pip install nbclient==0.11.0 ipykernel==7.4.0
PATH=/tmp/notebooks/bin:$PATH python3 examples/notebooks/languages.py --run /tmp/notebooks/bin/jupyter-execute
python3 examples/notebooks/languages.py --check
```

They open on Google Colab from `main`, so a merge puts them online:
`https://colab.research.google.com/github/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/examples/notebooks/scan-images.fr.ipynb`.

## Check that Colab is public

Open the Colab address in a private window. Without an account the page must show the title
`Scan QR codes and barcodes in Python`, the parcel under step 2, and below it the two stored
lines `qr_code https://qrc-ai.com/76xMa` and `code128 STOCK-4827`. Under step 4, a market stall shows a
line around each of its five codes.

Then sign in to a Google account once and choose **Runtime › Run all**, then **Run anyway**. Every
cell must finish without an error, and step 8 must print `qrcode-barcode-scanner 0.14.2` and the
name of a `manylinux` wheel.

## Check that Binder is public

```sh
curl -s -o /dev/null -w '%{http_code}\n' 'https://mybinder.org/v2/gh/qrcode-ai-com/qrcode-barcode-scanner-rust/demos-v0.14.2-r2'
```

`200` means that the launch page opens. Then open the address in a private window, wait for
JupyterLab, choose **Run › Run All Cells** and read the same lines as on Colab.

On 22 December 2026 the tag `demos-v0.14.0` opened on `mybinder.org`. After a restart of the kernel,
every cell ran, and the notebook read `https://qrc-ai.com/76xMa` and `STOCK-4827`.

The evening before, every page of `mybinder.org` answered `403`, its home page and the projects of
other people included: https://github.com/jupyterhub/mybinder.org-deploy/issues/4048. The hosts
behind it worked: `https://2i2c.mybinder.org/v2/gh/...`, with the same path, answered `200`. If the
public address answers `403` again, do not record this destination as verified until it opens.

## What a Binder session holds

`binder/.dockerignore` leaves everything out of the session but the requirements, the notebooks and the
license: 6 MB. The notebooks fetch their pictures from this repository's address, and the package comes
from PyPI. Without that file Binder copies the whole repository and its history to its builder. That was
more than 1 GB on 25 December 2026, and the build of `demos-v0.14.2` ended there on every host, with no
message but `failed`. `scripts/check-demo-notebook.py context` refuses a session of more than 20 MB.

## How long a Binder launch takes

Measured on 25 December 2026 on `mybinder.org`, from the click to a running server:

| Launch | Time |
| --- | --- |
| A commit no host had built | 78 seconds, of which 49 for the build |
| The same commit, on another host | 35 seconds |

A session on the second one ran the notebook from top to bottom: each cell gave what the notebook stores.
