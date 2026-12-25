# JSR package

The values and the steps for `https://jsr.io/@qrcode-ai-com/qrcode-barcode-scanner`. The scope and the package exist since 13 December 2026, linked to this repository. The first version came out on 22 December 2026, published by hand.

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

## Publish a version

`.github/workflows/jsr-publish.yml` publishes from the tag `jsr-vX.Y.Z`, once npm serves the browser package X.Y.Z and the pull request that moves the pins to X.Y.Z is merged: [the JSR package](../../RELEASING.md#the-jsr-package) in `RELEASING.md` gives the order and the commands. JSR knows this repository, so no token is stored, and the version shows **Built and signed on GitHub Actions**.

A published version cannot be replaced: a fix is a new version. JSR lets an administrator delete a version during its first 24 hours, below 10 downloads, and its number stays taken.

### Settings, once

The owner makes them:

1. **The environment.** In the repository, open **Settings**, **Environments**, **New environment**, and name it `jsr`. Under **Deployment protection rules**, tick **Required reviewers**, add `ThibautMelen` alone, and leave **Allow administrators to bypass** unticked. Under **Deployment branches and tags**, choose **Selected branches and tags**, then **Add deployment branch or tag rule**, ref type **Tag**, pattern `jsr-v*`. Add no secret and no variable. Press **Save protection rules**.
2. **The tag rule.** Open **Settings**, **Rules**, **Rulesets**, then the ruleset of distribution tags. Under **Target tags**, **Add target**, **Include by pattern**, enter `jsr-v*` and save.
3. **The scope.** On `https://jsr.io/@qrcode-ai-com/~/settings`, under **GitHub Actions security**, choose **Restrict publishing to members**: whoever pushes the tag must then be a member of the scope. **Require Publishing from CI** closes the way by hand below. Turn it on after the first signed version, if you want it.

JSR checks the repository and, with setting 3, the person. It does not check the branch, the workflow or the environment. Settings 1 and 2 hold our own workflow to a reviewed tag, and `scripts/check-publish-guards.py` refuses `deno publish` and `jsr publish` in any other job.

### By hand

A version published this way has no signature. From a checkout of `main`, with Node.js:

```sh
python3 distribution/jsr/stage-jsr-package.py stage --out /tmp/jsr-package
cd /tmp/jsr-package
npx --yes deno@2.9.9 publish --allow-dirty
```

The command prints an address on `https://jsr.io/auth`. The owner opens it in the browser where the owner of the scope is signed in, compares the code, and approves.

## Score

JSR gives up to 17 points. The versions published by hand have 14 (82 %). The other three are the signature of a GitHub Actions publication (1) and the comments on the exported types (2): JSR asks for a comment on 80 % of them, and those versions have one on 100 of 253.

The comments belong in `crates/qrcode-ai-scanner-wasm/*.d.ts`, in `bindings/report-types.d.ts` and, for the declarations that wasm-bindgen generates, in `scripts/sync-report-types.mjs`. All 253 symbols have one in this checkout, so the first npm version built from it carries them to JSR. The publishing workflow prints the count and warns below 80 %.

## Check that it is public

The last job of the workflow compares each public file with the checked one, then reads two codes with the public version. To do it by hand on the day of a release, name the version in full:

```sh
deno run --minimum-dependency-age=0 --allow-read --allow-write=reports --allow-net=jsr.io \
  distribution/jsr/scan-with-deno.mjs label.png reports jsr:@qrcode-ai-com/qrcode-barcode-scanner@X.Y.Z
```

The next day, without the last argument and `--minimum-dependency-age`, it reads the newest version of the 0 line. The page of a signed version shows **Built and signed on GitHub Actions** and its score.
