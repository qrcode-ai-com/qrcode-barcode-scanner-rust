# JSR package

The values and the steps for `https://jsr.io/@qrcode-ai-com/qrcode-barcode-scanner`. The scope and the package exist since 13 December 2026, with no version, no description and no linked repository.

## Fields

They are in the **Settings** of the package:

| Field | Value |
|---|---|
| Description, 250 characters at most | `Read QR codes and barcodes from an image in JavaScript or TypeScript: QR Code, Data Matrix, Aztec, PDF417, EAN, UPC, Code 128 and more. WebAssembly, no upload, no API key.` |
| Runtime compatibility | Deno and browsers. The other runtimes are not tested from JSR |
| README source | the README file, not the module documentation |
| Linked repository | `qrcode-ai-com/qrcode-barcode-scanner-rust` |

The page is [PAGE.md](PAGE.md), staged as the README of the package.

## Steps

1. From a checkout of `main`, with Node.js:

   ```sh
   python3 distribution/jsr/stage-jsr-package.py stage --out /tmp/jsr-0.14.1
   cd /tmp/jsr-0.14.1
   npx --yes deno@2.9.9 publish --allow-dirty
   ```

2. **Owner in person.** The command prints an address on `https://jsr.io/auth`. Open it in the browser where the owner of the scope is signed in, compare the code, and approve. A published version cannot be replaced: a fix is a new version.
3. Fill in the settings above.

For the next version, repeat steps 1 and 2.

## Check that it is public

`https://jsr.io/@qrcode-ai-com/qrcode-barcode-scanner/meta.json` names the version. Run the example of [PAGE.md](PAGE.md) in an empty folder, and the three profiles with:

```sh
deno run --allow-read --allow-write=reports --allow-net=jsr.io distribution/jsr/scan-with-deno.mjs label.png reports
```

Then give the `jsr:` import as the first way to install in [the page of this folder](README.md) and in the table of [distribution/README.md](../README.md).
