# Publishing the Swift package and listing it on the Swift Package Index

Version 0.12.3 is published. On 3 December 2026 the release
[`swift-v0.12.3`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/swift-v0.12.3)
of this repository was published, not marked as the latest, with `QrcodeAiScannerFFI.xcframework.zip` (sha256
`78055e935e9166cb6ff7c6be6e4f0709c0f044f67e1d15624a8b6ffa283de744`), and the annotated tag
`0.12.3` of
[`qrcode-ai-com/qrcode-barcode-scanner-swift`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift)
on the commit `e326ba1f`, whose `Package.swift` pins that zip and checksum. A clean SwiftPM
consumer on macOS that depends on
`.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", exact: "0.12.3")`
resolved it, built it and read both codes of the mixed fixture in the fast, full and frame
profiles (report `versions.scanner` 0.12.3). The package is listed at
<https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift> since 23 November 2026
([PackageList pull request 16348](https://github.com/SwiftPackageIndex/PackageList/pull/16348)),
and the index reads a new tag by itself. Versions 0.12.2 and 0.12.0 stay published: the releases
[`swift-v0.12.2`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/swift-v0.12.2)
and [`swift-v0.12.0`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/swift-v0.12.0)
hold their zips (sha256 `2ad3b4aca44335201d06c8488620a0dd96e2ed606be3959898d36143e853e514` and
`09cc53e7d538645e544ca2b617d6db519b72358e70d1a5111a70e0544bb14029`), and the tags `0.12.2` and
`0.12.0` of the package repository are on the commits `3329d963` and `f37477c0`. Applications add
the package with
`.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.12.3")`.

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

`satellite.json` pins the engine tag, the package version, the release tag `swift-vX.Y.Z` and the
sha256 of the zip. The pinned engine today is the published engine tag `v0.13.0`, which holds the
GS1 Barcode Syntax Dictionary under the Apache License 2.0, so the package 0.13.0 is distributed
under `MIT AND Apache-2.0`, with the GS1 `NOTICE` ([LICENSING.md](../../LICENSING.md)). Engine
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

## A release, by the owner

1. Check that `main` holds the change, that `satellite.json` pins the checksum, and that the run
   of `Swift package` on that commit is green with `build.json` reading `"reproduced": true`.
2. Check that the satellite repository equals the stage of that commit: the job `satellite`
   compares it; to refresh it, replace its tree with the `swift-satellite` artifact of the run
   on `main`, in one commit. After a change of the pinned engine, that run fails its comparison
   until then: re-run its failed jobs once the satellite holds the stage.
3. Create the draft release of the tag, targeting that commit `SHA`:
   `gh release create swift-vX.Y.Z --draft --latest=false --target SHA --title swift-vX.Y.Z --notes-file notes.md`.
4. Tag that commit and push the tag:
   `git tag -a swift-vX.Y.Z SHA -m 'Swift package X.Y.Z'`, then `git push origin swift-vX.Y.Z`.
5. When the run on the tag reaches `attach`, open it, **Review deployments**, select **swift**,
   then **Approve and deploy**. The job uploads the zip and `checksum.txt` into the draft, only
   when the zip is the pinned one, and reads it back.
6. Publish the draft once its readback is green, without marking it as the latest release:
   `gh release edit swift-vX.Y.Z --draft=false --latest=false --verify-tag`. GitHub marks a newly
   published release as the latest unless told otherwise, and the latest release stays the engine's.
7. In the satellite repository, tag the commit whose `Package.swift` pins that release:
   `git tag -a X.Y.Z <commit> -m 'QRCodeBarcodeScanner X.Y.Z'`, then `git push origin X.Y.Z`. A tag
   is never moved or reused.
8. In an empty Swift package that depends on
   `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", exact: "X.Y.Z")`,
   run `swift package resolve` and `swift build`: SwiftPM must fetch the zip and accept its
   checksum.

## The Swift Package Index submission, by the owner

The index lists a public repository with a `Package.swift` at its root, at least one semantic
version tag, valid `swift package dump-package` output and a package that compiles, so it is sent
after step 7 above.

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
stage (step 2 above): only `README.md` and `SOURCE.json` change, and no tag or release follows.

Sources: [Add a Package](https://swiftpackageindex.com/add-a-package),
[GitHub environments](https://docs.github.com/en/actions/how-tos/deploy/configure-and-manage-deployments/manage-environments).
