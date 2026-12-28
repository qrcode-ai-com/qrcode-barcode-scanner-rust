# Wasmer registry page

The fields, the artifact and the steps for `https://wasmer.io/qrcode-ai-com/qrcode-barcode-scanner`. Version 0.15.0 is public since 26 December 2026, 19:22 UTC: run from the registry with a new Wasmer home, it read the five codes of the market picture.

No workflow publishes, and this repository stores no Wasmer token. The package comes from a workflow run that built and tested it.

## Fields

All of them come from `wasmer.toml`, so there is nothing to type:

| Field | Value |
|---|---|
| Package | `qrcode-ai-com/qrcode-barcode-scanner` |
| Version | `0.16.0` |
| Description | `Read QR codes and barcodes in images from the command line. Open source, runs on your computer, prints a JSON report.` |
| License | `MIT AND Apache-2.0 AND ISC`, file `LICENSE`; the other texts and notices are in `notices/` |
| Readme | [PAGE.md](PAGE.md), packed as `README.md` |
| Homepage | `https://qrcode-ai.com/en-US/qr-code-scanner/cli` |
| Repository | `https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust` |
| Module | `qrscan.wasm`, built from tag v0.16.0, commit `5ea7888781268ca5be238836ed05b2b9926d6161` |
| Command | `qrscan`, also the entrypoint |

Do not shorten the licence to `MIT`: the engine holds Apache-2.0 and ISC parts.

## Icon

A package without an icon shows an orange letter. The icon does not come from `wasmer.toml`: in the settings of the package on `https://wasmer.io/qrcode-ai-com/qrcode-barcode-scanner`, signed in, upload `distribution/snap/icon.png` (512 by 512). It needs no new version. The registry has no field to fill for keywords or categories.

## Account

The account and the namespace are both `qrcode-ai-com`, on the free Hobby plan: `https://wasmer.io/qrcode-ai-com`. Publishing a package is free. The paid plans at `https://wasmer.io/pricing` are for hosting apps on Wasmer Edge, and this package hosts nothing.

## Publish a version, in a signed-in session

1. Install Wasmer 7.6.0. On an Apple Silicon Mac:

   ```sh
   mkdir -p ~/.local/wasmer-7.6.0 && cd ~/.local/wasmer-7.6.0
   curl -fsSLO https://github.com/wasmerio/wasmer/releases/download/v7.6.0/wasmer-darwin-arm64.tar.gz
   echo "d3f071b3c09cf0ba847d0a734ee8da50fe37d4c97d2cea36a7230cf93cbe227a  wasmer-darwin-arm64.tar.gz" | shasum -a 256 -c -
   tar -xzf wasmer-darwin-arm64.tar.gz && export PATH="$PWD/bin:$PATH" && wasmer --version
   ```

   On Linux x86-64 the archive is `wasmer-linux-amd64.tar.gz`, SHA-256 `82f7efcd2af16a79498d2edde4ea1b6588440c88e7ec82560feea92f6fd5c417`.
2. Sign in with the browser, never with a pasted token:

   ```sh
   wasmer login
   ```

   The page asks to authorize the client, then hands the session to the tool on this computer. Chrome asks once whether `wasmer.io` may reach apps on this device: the sign-in waits until someone allows it.

3. Take the package of the latest green run on `main`, from an up-to-date checkout of `main`, and check it. Do not take the run of a pull request: its record names a temporary commit. Put the module's SHA-256 in place of `MODULE_SHA256`: the summary of the run prints it twice, once for each build, on the lines that start with `qrscan.wasm from`. The two values must be the same.

   ```sh
   run=$(gh run list --workflow wasmer.yml --branch main --status success --limit 1 --json databaseId --jq '.[0].databaseId')
   gh run download "$run" --name qrscan-wasmer-package --dir /tmp/qrscan-wasmer-package
   python3 distribution/wasmer/package.py verify /tmp/qrscan-wasmer-package --module-sha256 MODULE_SHA256
   ```

   When `main` has no run yet, start one first: `gh workflow run wasmer.yml --ref main`.
4. Look, then publish. A published version cannot be replaced: a fix is a new version. The dry run of 7.6.0 ends with `Can't tag, no matching package found in the registry` for every new version, because it uploads nothing: that line is expected, any other error is not.

   ```sh
   wasmer publish --dry-run /tmp/qrscan-wasmer-package
   wasmer publish /tmp/qrscan-wasmer-package
   ```

## Check that it is public

Without a login:

```sh
curl -s https://registry.wasmer.io/graphql -H 'content-type: application/json' \
  -d '{"query":"{getPackage(name:\"qrcode-ai-com/qrcode-barcode-scanner\"){name lastVersion{version license}}}"}'
```

It must name version `0.16.0`. Then run it from the registry with a new Wasmer home, as a visitor would:

```sh
export WASMER_DIR="$(mktemp -d)"
wasmer run --volume "$PWD/fixtures/symbology:/data" qrcode-ai-com/qrcode-barcode-scanner@0.16.0 -- /data/mixed-code128-qr.png
```

The report must hold `https://qrc-ai.com/76xMa` and `STOCK-4827`. For the full test set:

```sh
QRSCAN_WASMER_ONLINE=1 QRSCAN_WASMER_PACKAGE=qrcode-ai-com/qrcode-barcode-scanner@0.16.0 \
  python3 distribution/wasmer/consume.py --qrscan "$PWD/distribution/wasmer/qrscan-in-wasmer.sh" \
  --version 0.16.0 --receipt /tmp/wasmer-registry-truth.json
```

On `https://wasmer.io/qrcode-ai-com/qrcode-barcode-scanner`, read the version, the licence, the command, the two pictures and every link of the page. Then put the new version in the registry commands of this folder's README, of the root README and of `distribution/README.md`.
