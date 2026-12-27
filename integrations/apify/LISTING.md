# Apify Store listing · QR Code & Barcode Scanner

[QR Code & Barcode Scanner](https://apify.com/qrcode-ai-com/qrcode-barcode-scanner)
is public. Build 0.1.5, on engine 0.15.0, is public since 26 December 2026: Apify builds it
from this folder on `main`. A new build is public only once it carries the tag `latest`, which
is added on the page of the build.
Apify marked it as listed on 22 December 2026 (`isListed` in its
[public record](https://api.apify.com/v2/acts/qrcode-ai-com~qrcode-barcode-scanner)).
On 25 December the Store's search still did not return it: search is a separate check.

## What is ready

- The Actor's definition in `.actor/`: `actor.json`, the input, dataset and output schemas.
  `actor.json` names [STORE.md](STORE.md) as the README the Store shows and
  [CHANGELOG.md](CHANGELOG.md) as its changelog.
- [STORE.md](STORE.md) follows Apify's README guidance: H2 and H3 headings only (the Store uses
  the title as H1), more than 300 words, and the sections it lists: what the Actor does, how to use
  it, its cost, input and output examples, and a FAQ. Two animations show the scan and
  the input-to-output workflow. Both test pictures use the same pinned asset revision.
  The README links to eleven QR Code AI pages, the scanner repository and the online demo. The
  address of the film stands alone on its line: Apify puts its player there.
- [LICENSE-NOTES.md](LICENSE-NOTES.md): the Actor's files are MIT, and the image runs the engine
  0.15.0, published under `MIT AND Apache-2.0 AND ISC`, whose `LICENSE-APACHE-2.0`, GS1 `NOTICE` and
  `THIRD-PARTY.md` it carries. The `Dockerfile` labels the image `MIT AND Apache-2.0 AND ISC`.

The workflow `integration-apify.yml` proves it on every pull request that touches the Actor:

- `apify validate-schema` from Apify's CLI 1.13.0, and a validation of the four definition files
  against the schemas Apify publishes at `https://apify.com/schemas/v1/`.
- `docker build` of the `Dockerfile` on `apify/actor-python:3.12`, as Apify builds it, then three
  runs of the image as the platform starts an Actor: the mixed QR and Code 128 sample in the fast,
  frame and full profiles, each with the exact texts `https://qrc-ai.com/76xMa` and `STOCK-4827`,
  plus a missing image that becomes an item with its error. The destination acceptance driver
  judges the three reports, the image is removed and the receipt closed.
- A run with the input schema's prefill, fetched from its public address, as the Store's daily
  test runs a public Actor: it must succeed with a non-empty dataset in under five minutes.

The artifact `apify-image-acceptance` keeps the receipt and the run logs.

## Listing values

- Actor name (URL): `qrcode-barcode-scanner`
- Title: `QR Code & Barcode Scanner`
- Description in Console

  Scan QR codes and barcodes in batches of image URLs or uploads. Get one dataset row per image with decoded text, formats and a JSON report. Check campaign links, inventory labels and mixed images with QR Code AI.

- SEO title in Console

  QR Code & Barcode Scanner for Images | QR Code AI

- SEO description in Console

  Scan QR codes and barcodes from image URLs or uploads. Verify campaign links and stock labels, then export decoded text and formats as JSON.

- Pricing is pay per usage. The Actor adds no fee to Apify platform costs.
- Permissions are limited. For private uploads, the user selects a key-value
  store and grants read access to all records in that store.

## Ready-made tasks

Ten tasks are public since 27 December 2026. Apify gives each one its own page, which
search engines may index, with a title, a description, an SEO title and description, the
sample input and up to ten questions. The Actor may hold ten public tasks, so a new one takes the
place of another.

| Page | Title |
| --- | --- |
| [`scan-qr-code-from-image`](https://apify.com/qrcode-ai-com/qrcode-barcode-scanner/examples/scan-qr-code-from-image) | Scan a QR code from an image or a list of image URLs |
| [`read-barcode-from-image`](https://apify.com/qrcode-ai-com/qrcode-barcode-scanner/examples/read-barcode-from-image) | Read EAN and UPC barcodes from product images |
| [`data-matrix-scanner`](https://apify.com/qrcode-ai-com/qrcode-barcode-scanner/examples/data-matrix-scanner) | Data Matrix scanner for photos of small labels |
| [`aztec-code-reader`](https://apify.com/qrcode-ai-com/qrcode-barcode-scanner/examples/aztec-code-reader) | Read Aztec codes on tickets and boarding passes |
| [`batch-barcode-scanner`](https://apify.com/qrcode-ai-com/qrcode-barcode-scanner/examples/batch-barcode-scanner) | Batch barcode scanner for carton and stock labels |
| [`scanner-qr-code-photo`](https://apify.com/qrcode-ai-com/qrcode-barcode-scanner/examples/scanner-qr-code-photo) | Scanner un QR code sur une photo ou une image |
| [`qr-code-von-bild-scannen`](https://apify.com/qrcode-ai-com/qrcode-barcode-scanner/examples/qr-code-von-bild-scannen) | QR-Code von einem Bild scannen und auslesen |
| [`leer-qr-de-imagen`](https://apify.com/qrcode-ai-com/qrcode-barcode-scanner/examples/leer-qr-de-imagen) | Leer un código QR de una imagen |
| [`ler-qr-code-de-imagem`](https://apify.com/qrcode-ai-com/qrcode-barcode-scanner/examples/ler-qr-code-de-imagem) | Ler QR Code de imagem |
| [`qr-code-image-yomitori`](https://apify.com/qrcode-ai-com/qrcode-barcode-scanner/examples/qr-code-image-yomitori) | 画像からQRコードを読み取る |

Each task was run once before it went public, and gave one row per picture with the values its page
announces. To change one, open it under **Tasks** in Console, then its **Publishing** tab. A title
holds 63 characters, a description 400, an SEO title 60, an SEO description 160, a question 120 and
an answer 250. The sample pictures come from the tag `demos-v0.15.0`: a task keeps working when `main`
moves.

## Verify an update

1. Use the existing Actor. Build a candidate without moving the production tag:
   from `integrations/apify`, `apify push --build-tag candidate`.
   Confirm the Python wheel version and license notices in the candidate.
2. Run the prefilled example. Expect exactly one complete row with two values,
   `https://qrcode-ai.com/en-US/qr-code-scanner/integrations/apify` and `STOCK-4827`.
3. Keep the Orbit URL, add the Miro URL from [STORE.md](STORE.md) and upload
   a copy of Orbit. Select its store under **Private image stores**, save the
   input and check that the JSON includes `imageStores`. Run Fast, Frame and Full.
   Expect three complete rows and five codes. Miro returns the mobile app link.
   Inspect every row for errors, including a possible HTTP 403 on a private file.
4. Restore example input, remove the test store selection and repeat step 2.
   When the release is approved, tag the tested build as `latest`.
5. Check the public README, the two integration guides, both scanners and
   both generators. Check the home page, the QR and barcode app pages, the URL generator
   and the Code 128 generator too. Open the public URL directly and from the
   changelog to catch stale copies. Confirm search eligibility separately in Console.
