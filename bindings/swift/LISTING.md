# Publishing the Swift package and listing it on the Swift Package Index

Version 0.16.0 is published. On 28 December 2026 the release
[`swift-v0.16.0`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/swift-v0.16.0)
of this repository was published, not marked as the latest, with `QrcodeAiScannerFFI.xcframework.zip` (sha256
`4f254c13b30c900491fa45a6968b5ba5424de3480fe65dfcb3880c74b58d795c`), and the annotated tag
`0.16.0` of
[`qrcode-ai-com/qrcode-barcode-scanner-swift`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift)
on the commit `818f99f9`, whose `Package.swift` pins that zip and checksum. A clean SwiftPM
consumer on macOS that depends on
`.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", exact: "0.16.0")`
resolved it, built it and read both codes of the mixed fixture in the fast, full and frame
profiles, with no time budget (report `versions.scanner` 0.16.0). The package is listed at
<https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift> since 23 November 2026
([PackageList pull request 16348](https://github.com/SwiftPackageIndex/PackageList/pull/16348)),
and the index reads a new tag by itself. Versions 0.15.0, 0.14.2, 0.14.1, 0.14.0, 0.12.3, 0.12.2 and 0.12.0 stay published: the releases
[`swift-v0.15.0`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/swift-v0.15.0),
[`swift-v0.14.2`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/swift-v0.14.2),
[`swift-v0.14.1`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/swift-v0.14.1),
[`swift-v0.14.0`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/swift-v0.14.0),
[`swift-v0.12.3`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/swift-v0.12.3),
[`swift-v0.12.2`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/swift-v0.12.2)
and [`swift-v0.12.0`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/swift-v0.12.0)
hold their zips (sha256 `a1388722b41bcb4d6bbbe4de23c30265747cc371876e7698f2da1fb3f793b786`,
`ac8932b0c4fc18f67112812e24120a71ee7ec0e06871a07cef7240a6332b884b`,
`66dd8c6bca96b3d340e39333b06a63dc802688d3996fdfd20a8936775746a1a8`,
`953a015623351c86087184c4ff1d9641ed8b17e44cdda5f4fb5f9baf2b92e5de`,
`78055e935e9166cb6ff7c6be6e4f0709c0f044f67e1d15624a8b6ffa283de744`,
`2ad3b4aca44335201d06c8488620a0dd96e2ed606be3959898d36143e853e514` and
`09cc53e7d538645e544ca2b617d6db519b72358e70d1a5111a70e0544bb14029`), and the tags `0.15.0`, `0.14.2`, `0.14.1`, `0.14.0`, `0.12.3`, `0.12.2` and
`0.12.0` of the package repository are on the commits `eea900b2`, `d4889471`, `fe92bcf4`, `bc38f4b1`, `e326ba1f`, `3329d963` and `f37477c0`. Applications add
the package with
`.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")`.

Each step below that creates an environment or a tag, approves a deployment, publishes a
release or sends a submission is the owner's; no workflow performs it.

## What a release publishes

| Field | Value |
| --- | --- |
| Package URL | `https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git` |
| Package name | `QRCodeBarcodeScanner` |
| Library product and module | `QRCodeBarcodeScanner` |
| Binary target | `QrcodeAiScannerFFI`, the zip `QrcodeAiScannerFFI.xcframework.zip` of the engine's release `swift-vX.Y.Z` |
| Platforms | iOS 13 (`arm64`), iOS simulator (`arm64`, `x86_64`), macOS 11 (`arm64`, `x86_64`) |
| Engine | the tag `bindings/swift/package/satellite.json` pins, with its full commit |
| License | the pinned engine version's (`LICENSE`, `LICENSE-APACHE-2.0` and `NOTICE` of the satellite, copied from that tag); `LICENSE-NOTES.md` says which part each license covers |
| Package version | `X.Y.Z`, a tag of the satellite repository |
| Documentation | built and hosted by the Swift Package Index: `.spi.yml` names the target, `QRCodeBarcodeScanner.md` is its front page |

`satellite.json` pins the engine tag, the package version, the release tag `swift-vX.Y.Z` and the
sha256 of the zip. Engine tags from `v0.13.0` hold the GS1 Barcode Syntax Dictionary under the
Apache License 2.0, so a package built from one is distributed under `MIT AND Apache-2.0`, with the GS1 `NOTICE` ([LICENSING.md](../../LICENSING.md)). Engine
tags `v0.12.0` to `v0.12.3` were licensed MIT. Engine tags through `v0.11.0` were licensed
AGPL-3.0-or-later, and a package built from one of them would carry that license (decision 12,
which is the owner's). Moving the pin to a later engine tag is one reviewed
change of that file: a new zip, a new checksum, a new package version.

## Where the built files are

Every run of the workflow [Swift package](../../.github/workflows/swift-package.yml) uploads:

- **`swift-xcframework`**: `QrcodeAiScannerFFI.xcframework.zip`, the Swift UniFFI generated, and
  `build.json`, with the engine commit, the zip's sha256 (SwiftPM's checksum), its members and
  whether it reproduces the pinned sha256.
- **`swift-satellite`**: the staged tree of the satellite repository, with its `SOURCE.json`.
- **`swift-consumer`**: the receipt of the clean Swift package that installed the staged package
  on macOS and read both codes of `fixtures/symbology/mixed-code128-qr.png` in the fast, full and
  frame profiles, then built it for iOS devices and the iOS simulator.

## Setup, once, by the owner

1. In the engine repository, **Settings → Environments → New environment**, name it **`swift`**.
   Under **Required reviewers** add `ThibautMelen`. Under **Deployment branches and tags** choose
   **Selected branches and tags** and add one rule: type **Tag**, pattern **`swift-v*`**. Add no
   branch rule, no secret and no variable, and do not allow administrators to bypass it.
2. Add `swift-v*` to the tag ruleset that protects the distribution tags.

The job `attach` holds `contents: write` only, in that environment, on a `swift-v*` tag only.

## A release, in this order

The engine tag comes first: the package is built from a published engine tag, never from a branch.
Steps 1 to 3 are ordinary pull request work. Steps 4 to 9 publish, and are the owner's.

1. Once the engine release `vX.Y.Z` is public, move the pin on a branch and open a pull request:

   ```sh
   git fetch origin tag vX.Y.Z
   python3 scripts/stage-swift-package.py pin --engine vX.Y.Z
   ```

   The command writes the engine tag, its commit, the package version and the release tag, names
   that engine in `LICENSE-NOTES.md` when its license is the one stated there, and
   empties the checksum. The run of `Swift package` then builds the zip and stops at "Require the
   pinned zip", which prints the next command with the sha256 it built.
2. Run that command, `python3 scripts/stage-swift-package.py pin --engine vX.Y.Z --checksum SHA256`,
   and push. The second run builds everything again from nothing. It is green only when it gets the
   same zip, and its `build.json` then reads `"reproduced": true`.
3. Merge the pull request, and wait for a green run of `Swift package` on the merge commit `SHA`
   (`gh workflow run swift-package.yml --ref main` starts it). Do nothing in the package repository
   yet: the run says the version is not published and does not compare it.
4. Create the draft release of the tag, targeting `SHA`:
   `gh release create swift-vX.Y.Z --draft --latest=false --target SHA --title swift-vX.Y.Z --notes-file notes.md`.
5. Tag that commit and push the tag:
   `git tag -a swift-vX.Y.Z SHA -m 'Swift package X.Y.Z'`, then `git push origin swift-vX.Y.Z`.
6. When the run on the tag reaches `attach`, open it, **Review deployments**, select **swift**,
   then **Approve and deploy**. The job uploads the zip and `checksum.txt` into the draft, only
   when the zip is the pinned one, and reads it back.
7. Publish the draft once its readback is green, without marking it as the latest release:
   `gh release edit swift-vX.Y.Z --draft=false --latest=false --verify-tag`. GitHub marks a newly
   published release as the latest unless told otherwise, and the latest release stays the engine's.
8. Only now, replace the tree of the package repository with the `swift-satellite` artifact of the
   tag's run, in one commit, and push it. Then tag that commit:
   `git tag -a X.Y.Z -m 'QRCodeBarcodeScanner X.Y.Z'` and `git push origin X.Y.Z`. In any other
   order, someone who installs the package gets a manifest whose zip answers 404. A tag is never
   moved or reused.
9. Start `Swift package` on `main` once more. The version is published now, so the run compares the
   package repository with the stage, file by file, and the zip the release serves with the pin.
   Then, in an empty Swift package that depends on
   `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", exact: "X.Y.Z")`,
   run `swift package resolve` and `swift build`: SwiftPM must fetch the zip and accept its
   checksum. The Swift Package Index reads the new tag by itself.

If the run on the tag builds another zip than the pinned one, the runner's image changed after
step 2. Nothing was published: delete the draft, keep the tag, and start again from step 2 with the
next package version. Doing steps 2 to 6 on one day makes that unlikely.

## The Swift Package Index submission, by the owner

The index lists a public repository with a `Package.swift` at its root, at least one semantic
version tag, valid `swift package dump-package` output and a package that compiles, so it is sent
after step 8 above.

1. Open [Add Package(s)](https://github.com/SwiftPackageIndex/PackageList/issues/new?template=add_package.yml)
   on `SwiftPackageIndex/PackageList`.
2. Title: `Add qrcode-barcode-scanner-swift`.
3. **New Packages**, one line:

   ```text
   https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git
   ```

4. Click **Create** (sending it is the owner's step). The index's own automation validates the
   package and opens the change that adds it.

The satellite README carries an install section and the index's Swift version and platform
badges, given by the package page's sidebar link **Do you maintain this package?**; both are
written in `bindings/swift/package/README.md` here. The tag `0.12.0` keeps its old "Not
published yet" note, since a tag is never moved. The index shows the README of the
satellite's default branch, which takes the new text when its tree is replaced with a new
stage of the published version: only `README.md` and `SOURCE.json` change, and no tag or release follows.

Sources: [Add a Package](https://swiftpackageindex.com/add-a-package),
[GitHub environments](https://docs.github.com/en/actions/how-tos/deploy/configure-and-manage-deployments/manage-environments).
