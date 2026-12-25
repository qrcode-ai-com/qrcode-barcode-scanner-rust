# Read the Docs · publication sheet

The pages of this folder are the documentation site of the PyPI package `qrcode-barcode-scanner`.
Read the Docs builds them from `main` with `.readthedocs.yaml`. Read the Docs Community is free for
open source and shows one small advertisement on each page. The English pages are in this folder, and
each translation is in a folder of its own.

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

## The six translations

`languages.toml` lists the languages. Each one is a project of its own on Read the Docs, on the same repository
and with the same `.readthedocs.yaml`. `conf.py` reads the language of the project and builds the pages of
its folder. Attached to `qrcode-barcode-scanner`, it is served beside the English pages.

Do the steps in this order. The English pages come last because their menu, their `hreflang` links and
`sitemap.xml` lead to the translations. If the English project builds by itself on each change of `main`, do steps
1 to 3 right after the merge.

### 1. Create the six projects

For each row, press **Add project**, choose **Configure manually**, fill the form, then press **This file
exists**. The first build starts. All six have the repository URL
`https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust.git` and the default branch `main`.

| Name | Language | Served at, once attached |
| --- | --- | --- |
| `qrcode-barcode-scanner-fr` | French (`fr`) | `https://qrcode-barcode-scanner.readthedocs.io/fr/latest/` |
| `qrcode-barcode-scanner-de` | German (`de`) | `https://qrcode-barcode-scanner.readthedocs.io/de/latest/` |
| `qrcode-barcode-scanner-es` | Spanish (`es`) | `https://qrcode-barcode-scanner.readthedocs.io/es/latest/` |
| `qrcode-barcode-scanner-pt-br` | Brazilian Portuguese (`pt-br`) | `https://qrcode-barcode-scanner.readthedocs.io/pt-br/latest/` |
| `qrcode-barcode-scanner-it` | Italian (`it`) | `https://qrcode-barcode-scanner.readthedocs.io/it/latest/` |
| `qrcode-barcode-scanner-ja` | Japanese (`ja`) | `https://qrcode-barcode-scanner.readthedocs.io/ja/latest/` |

The language of the project decides which pages are built: with **English**, it would build the English ones.

Then, in the **Settings** of each project: programming language Python, default version `latest`, tags
`qr-code, barcode, scanner, python, ean, code128, datamatrix`, configuration file empty, and the words below. A
description holds 150 characters at most: a longer one is refused, and the page shows the form again.

**Français**

- Name: `Scanner de QR codes et de codes-barres pour Python` (the address does not change)
- Description: `Lisez les QR codes et les codes-barres d’une image en Python : texte, format et position de chaque code. Wheels prêts, sans bibliothèque système.`
- Project homepage: `https://qrcode-ai.com/fr-FR/scanner-qr-code/sdk/python`

**Deutsch**

- Name: `QR-Code- und Barcode-Scanner für Python` (the address does not change)
- Description: `QR-Codes und Barcodes in Python aus einem Bild lesen: Text, Format und Position jedes Codes in einem Aufruf. Fertige Wheels, keine Systembibliothek.`
- Project homepage: `https://qrcode-ai.com/de-DE/qr-code-scanner/sdk/python`

**Español**

- Name: `Lector de códigos QR y de barras para Python` (the address does not change)
- Description: `Lee códigos QR y de barras de una imagen en Python: texto, formato y posición de cada código. Wheels listos, sin bibliotecas del sistema.`
- Project homepage: `https://qrcode-ai.com/es-ES/lector-qr/sdk/python`

**Português (Brasil)**

- Name: `Leitor de QR Code e código de barras para Python` (the address does not change)
- Description: `Leia QR Codes e códigos de barras de uma imagem em Python: texto, formato e posição de cada código. Wheels prontos, sem biblioteca do sistema.`
- Project homepage: `https://qrcode-ai.com/pt-BR/leitor-qr-code/sdk/python`

**Italiano**

- Name: `Lettore di QR code e codici a barre per Python` (the address does not change)
- Description: `Leggi QR code e codici a barre da un’immagine in Python: testo, formato e posizione di ogni codice. Wheel pronti, senza librerie di sistema.`
- Project homepage: `https://qrcode-ai.com/it-IT/lettore-qr-code/sdk/python`

**日本語**

- Name: `Python用QRコード・バーコードスキャナー` (the address does not change)
- Description: `画像のQRコードとバーコードをPythonで読み取ります。1回の呼び出しで、それぞれの文字列、形式、位置を返します。ビルド済みwheelがあり、システムライブラリは不要です。`
- Project homepage: `https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/sdk/python`

Read the Docs also builds a version named `stable`, from the last tag of the engine: in **Versions**, make it
inactive. The addresses of these pages all name `latest`.

### 2. Attach them to the English project

Open `qrcode-barcode-scanner`, **Settings**, **Translations**, **Add translation**, and choose one of the six
projects. Do it six times. A translation cannot have translations of its own, so do nothing in the six.

### 3. Check them, signed out

```sh
for language in fr de es pt-br it ja; do
  for page in '' install/ read-qr-codes/ read-barcodes/ frames/ report/ scoring/ limits/; do
    curl -sS -o /dev/null -w "%{http_code} $language/$page\n" \
      "https://qrcode-barcode-scanner.readthedocs.io/$language/latest/$page"
  done
done
```

All 48 lines start with `200`. A `404` for one language means that its project is not attached or that its build
failed.

### 4. Build the English project

Press **Build version** for `latest` in `qrcode-barcode-scanner`, then run the commands of the next section. Open
the English page, follow its menu to each language and back: the menu stands above the title.

A project does not see a change of `main` by itself. Press **Build version** in the seven projects after a change
of these pages, or add the webhook described at the end of this sheet in each of them.

## Check that it is public

In a signed-out window or a terminal:

```sh
curl -sSIL https://qrcode-barcode-scanner.readthedocs.io/ | grep -i '^HTTP\|^location'
curl -sS https://qrcode-barcode-scanner.readthedocs.io/en/latest/ | grep -c 'STOCK-4827'
curl -sS https://qrcode-barcode-scanner.readthedocs.io/en/latest/ | grep -o 'https://qrcode-ai.com/en-US/[a-z0-9/-]*' | sort -u | wc -l
curl -sS https://qrcode-barcode-scanner.readthedocs.io/sitemap.xml | grep -c '<loc>'
```

The last answer is `200`, the page holds `STOCK-4827`, the third command counts 10 links, and the
sitemap lists 56 pages, eight in each of the seven languages.

## After a change of an English page

`check.py` then refuses the six translations of that page until they say the same thing. Change each one, look at
it, and record that it is up to date:

```sh
python3 docs/python-site/check.py --translated fr/limits.md de/limits.md
```

To read one language on your computer, with the packages of `requirements.txt` installed:

```sh
cd docs/python-site
READTHEDOCS_LANGUAGE=fr python3 -m sphinx -W -b dirhtml -D language=fr . /tmp/python-site/fr
```

Brazilian Portuguese is `READTHEDOCS_LANGUAGE=pt-br` with `-D language=pt_BR`.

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
