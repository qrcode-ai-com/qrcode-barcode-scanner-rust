# Dify Marketplace template: Uploaded Image QR and Barcode Reader

Destination `expansion-26`. This folder prepares the template. The template is not submitted yet.

The Marketplace accepts a template only when every plugin it uses is installed from the
Marketplace. The plugin of this folder's parent (destination `expansion-25`) has been on the
[Dify Marketplace](https://marketplace.dify.ai/plugins/qrcode-ai-com/qrcode-barcode-scanner) since
22 November 2026, when [pull request 3862](https://github.com/langgenius/dify-plugins/pull/3862) of
`langgenius/dify-plugins` was merged. [LISTING.md](LISTING.md) holds the listing fields and the
owner's steps.

## What the workflow holds

[`qr-and-barcode-reader.yml`](qr-and-barcode-reader.yml) is a workflow app with five nodes and no
model, so it runs without a model key:

1. **Start** takes one required image file, from an upload or a URL.
2. **Scan QR codes and barcodes** is this plugin's tool, profile `fast`, no time budget. Its
   error strategy is the fail branch, so a file the engine refuses takes its own path.
3. **Codes found?** checks that `count` is above 0.
4. **Codes** returns `texts`, `count`, the one-line `summary` and the engine's `report`.
5. **No code found** returns the summary and `complete`. **File not readable** returns the
   engine's error message, which carries its `QRS-` code.

## How it was checked

The plugin's tests (`pytest` in [integrations/dify](../README.md#develop)) check the file against
the tool it uses. The [Dify template job](../../../.github/workflows/integration-dify-template.yml)
then runs it in Dify itself, with [template_in_dify.py](../tests/template_in_dify.py):

1. It starts the `docker/` folder of the Dify 1.20.0 release (release commit
   `7bef4e1b2dc21b2c694d3243425dd3fa6288f916`; the tag, moved since to a commit that only removes
   web font assets, holds the same `docker/` tree) with Docker Compose, as that folder's README
   says, with `FORCE_VERIFYING_SIGNATURE=false` so the plugin daemon accepts a package the
   Marketplace has not signed.
2. It packages this plugin with the `dify-plugin` command line 0.6.15, pinned by sha256, and
   installs the package as **Plugins**, **Install plugin**, **Local package file** does.
3. It imports this file unchanged through the console API. Dify 1.20.0 writes DSL 0.7.0 and
   imports this file's 0.3.1 with a version warning (`completed-with-warnings`), with no missing
   dependency. Two copies set the scan profile to `frame` and `full`.
4. It runs the draft workflow on the mixed fixture with each profile: the run ends in **Codes**
   with `texts` equal to `https://qrc-ai.com/76xMa` and `STOCK-4827`, `count` 2 and the report of
   the engine version the plugin pins. A blank image ends in **No code found** with `complete` true. A file that is not
   an image ends in **File not readable** with the engine's `[QRS-001]` message, and Dify reports
   that run as `partial-succeeded`.
5. It exports the app as YAML and as an `.ifpkg` app package, deletes the apps, uninstalls the
   plugin, and judges the three reports with the
   [acceptance contract](../../../distribution/acceptance/README.md).

The job's artifact `dify-template-in-dify-1.20.0` keeps the plugin package, both exports, the
receipt and a `SHA256SUMS` file. The exports name the local package as their dependency, so they
show what Dify writes and are not the file to submit.

## Installing the plugin from the Marketplace

The job builds the plugin from the checkout, so it tests the plugin's source before a version is
listed. To run the template on the listed plugin instead, the way a Marketplace user does:

1. Replace the packaging step and the local install with
   `POST /console/api/workspaces/current/plugin/install/marketplace`, whose body
   `{"plugin_unique_identifiers": [...]}` names the identifier the Marketplace lists for the
   version under test (for 0.1.0,
   `qrcode-ai-com/qrcode-barcode-scanner:0.1.0@3b5cc2fe0a55ffc0f8f2cc8fdfa5b02f18f4fc138930856a47afac3c7c13038c`).
2. Remove `FORCE_VERIFYING_SIGNATURE=false`: a Marketplace package is signed.
3. Expect the export's dependency to read `type: marketplace`, which is what the Creator Center
   needs.

The template file itself does not change.
