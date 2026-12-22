# JSR package

The values and the steps for `https://jsr.io/@qrcode-ai-com/qrcode-barcode-scanner`. The scope and the package exist since 13 December 2026, with no version, no description and no linked repository.

## Fields

They are in the **Settings** of the package:

| Field | Value |
|---|---|
| Description, 250 characters at most | `Read QR codes and barcodes from an image in JavaScript or TypeScript: QR Code, Data Matrix, Aztec, PDF417, EAN, UPC, Code 128 and more. WebAssembly, no upload, no API key.` |
| Runtime compatibility | Deno and browsers. The other runtimes are not tested from JSR |
| Readme source | **Readme**, not **JSDoc** |
| Linked GitHub repository | `qrcode-ai-com/qrcode-barcode-scanner-rust`; the person who links it must be an administrator of the repository |
| License | taken from `jsr.json`. JSR knows single identifiers only and refuses `MIT AND Apache-2.0` ([issue 1563](https://github.com/jsr-io/jsr/issues/1563)), so the recipe names `Apache-2.0`, the stricter of the two, and the page states both |

In the settings of the scope `@qrcode-ai-com`, the description is `QR Code AI: open-source tools that read QR codes and barcodes on your own machine.`

The page is [PAGE.md](PAGE.md), staged as the README of the package.

## Steps

1. Fill in the settings above. Only the readme needs a version to show.
2. From a checkout of `main`, with Node.js:

   ```sh
   python3 distribution/jsr/stage-jsr-package.py stage --out /tmp/jsr-0.14.1
   cd /tmp/jsr-0.14.1
   npx --yes deno@2.9.9 publish --allow-dirty
   ```

3. **Owner in person.** The command prints an address on `https://jsr.io/auth`. Open it in the browser where the owner of the scope is signed in, compare the code, and approve. A published version cannot be replaced: a fix is a new version. JSR lets an administrator delete a version during its first 24 hours, below 10 downloads, and its number stays taken.

For the next version, repeat steps 2 and 3.

A version published from GitHub Actions also shows **Built and signed on GitHub Actions**, needs no approval in a browser and no secret: `deno publish` uses the `id-token` of a job in the linked repository. That job needs its own row in `scripts/check-publish-guards.py` and a protected environment, like the other registries.

## Score

JSR gives up to 17 points. This package gets 14 (82 %): the readme with its example, a description of each entry point, fast types, the package description and two runtimes. The missing points are the signature of a GitHub Actions publication (1) and the comments on exported types: 100 of 253 have one, and JSR asks for 80 %. Those comments belong in the `.d.ts` files of `crates/qrcode-ai-scanner-wasm`.

## Check that it is public

`https://jsr.io/@qrcode-ai-com/qrcode-barcode-scanner/meta.json` names the version. Run the example of [PAGE.md](PAGE.md) in an empty folder, and the three profiles with:

```sh
deno run --allow-read --allow-write=reports --allow-net=jsr.io distribution/jsr/scan-with-deno.mjs label.png reports
```

Then give the `jsr:` import as the first way to install in [the page of this folder](README.md) and in the table of [distribution/README.md](../README.md).
