## Unreleased

* The bundled engine is 0.17.0; the
  [engine changelog](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.17.0/CHANGELOG.md)
  lists its changes. `scan` and `scanFrame` give far fewer wrong numbers on a
  small EAN, UPC or Code 128 barcode, and the right one on a label with a hidden
  corner. Both read a barcode at every angle, and a Data Matrix that turns aside
  on a bottle.
* `scan` reads small codes in photographs larger than 2,048 pixels a side, and
  more QR Codes right beside a lamp or its reflection.
* A scan takes less time and gives the same report.
* `versions.pipeline` is 8: code that compares it with 7 has to accept 8.

## 0.16.0

* On iOS the plugin installs with Swift Package Manager from Flutter 3.44, with
  the library already built: the Mac that builds your app needs neither CocoaPods
  nor Rust for it. With an earlier Flutter it is a CocoaPods pod as before. The
  minimum stays Flutter 3.35.3.
* The bundled engine is 0.16.0; the
  [engine changelog](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/CHANGELOG.md)
  lists its changes. `scan` reads more small, blurred, bent and partly covered QR
  codes, and `scan` and `scanFrame` read an EAN or UPC barcode cropped to its bars.
* `EngineKind` gains `qrGrid`, which takes the place of `rqrr` in new results. An
  exhaustive `switch` over the enum has to handle it.
* `Occurrence.surface` says what the picture shows at a QR code: light on dark or
  dark on light, the light of its two tones, and how much of the margin on each
  side is clear. It is null where it was not measured.
* `versions.pipeline` is 7: code that compares it with 6 has to accept 7.
* The package no longer carries the macOS, Linux and Windows build files of the
  plugin template.
* pub.dev shows the example app on iOS and on Android.

## 0.15.0

* The bundled engine is 0.15.0; the
  [engine changelog](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.15.0/CHANGELOG.md)
  lists its changes. `scanFrame` reads many more artistic QR codes, and `scan`
  finds more of the codes in a picture that holds several.
* `Occurrence.redRatio` says how a code looks under a red lamp, the light of
  many barcode readers: 0 for black on white, near 1 when the dark part almost
  disappears. It is null where it was not measured.
* A file that is no picture has its own message: an empty file, a PDF, a HEIC
  photo. The error code stays `QRS-001`.
* `versions.pipeline` is 6: code that compares it with 5 has to accept 6.
* The package is `MIT AND Apache-2.0 AND ISC`: `LICENSE` adds the ISC text of
  quirc, from which parts of the QR code search derive, so pub.dev names the
  three licenses.

## 0.14.2

* The example app opens on the photo of a parcel, whose label holds a QR code
  and a barcode, and the README shows what it reads.
* The README links the online scanners, the generators, the phone apps and the
  guides of QR Code AI.
* The bundled engine is 0.14.2, which reads and scores as 0.14.1 does.

## 0.14.1

* The README opens with an example you can paste into an empty app, and lists
  the formats, the build requirements and the tested systems.
* The package description and the library documentation say what is read: QR
  codes and barcodes.

## 0.14.0

* The bundled engine is 0.14.0; the
  [engine changelog](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.14.0/CHANGELOG.md)
  lists its changes. Calls written for 0.13.0 compile as before.
* An EAN or UPC symbol whose digits are a Restricted Circulation Number says
  so, with its scope: such a number is no GTIN.
* `ScanReport.retail` types the GS1 retail block of a report made by another
  binding. `scan` and `scanFrame` do not ask for it, so it is null here.
* `LICENSE` holds the MIT text, then the Apache-2.0 text, so pub.dev names
  both licenses.

## 0.13.0

* The bundled engine is 0.13.0; the
  [engine changelog](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.13.0/CHANGELOG.md)
  lists its changes. GS1 DataBar Limited is read, as the new value
  `Symbology.dataBarLimited`: a `switch` over `Symbology` that names every
  value and has no default needs one more case. Other calls written for
  0.12.3 compile as before.
* `DecodedContent.symbologyIdentifier` holds the ISO/IEC 15424 identifier of
  the symbol (`]Q3` for a GS1 QR Code).
* GS1 payloads convert both ways: `PayloadGs1.digitalLink`, and
  `elementString` and `canonical` on a Digital Link, which also lists its
  `ignored` parameters and says when it is `compressed`. `requisites` lists
  what another symbol on the same item may carry.
* GS1 DataBar and ITF-14 symbols now give a GS1 payload, and more GS1 data
  is checked: some payloads that were `conformant` in 0.12.3 are not any
  more, each with its reason in `issues`.
* Building from source needs Rust 1.95 (1.88 before).
* The package is `MIT AND Apache-2.0` and carries `LICENSE-APACHE-2.0` and
  `NOTICE` for the Apache-2.0 parts of the engine.
* An app's `Podfile.lock` lists the iOS pod at the package's version: the
  podspec reads it from `pubspec.yaml`. Up to 0.12.3 the podspec spelled
  `0.4.0`, and CocoaPods recorded that version whatever the package's. The
  podspec is not part of the crate hash that names the precompiled
  libraries.

## 0.12.3

* The bundled engine is 0.12.3; the
  [engine changelog](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.12.3/CHANGELOG.md)
  lists its changes. Calls written for 0.12.2 compile as before.
* The package builds for Android with Gradle 9, which Flutter 3.50 requires
  (at least AGP 9.1.1 and Gradle 9.3.1). Gradle 9 removed `Project.exec()`,
  which the vendored cargokit called twice, so up to 0.12.2 the build of an
  app on Gradle 9 stopped on the task
  `cargokitCargoBuildQrcode_ai_scanner<Variant>` with
  `Could not find method exec()`. `cargokit/gradle/plugin.gradle` now runs
  both commands through Gradle's `ExecOperations` service, a local patch that
  `cargokit/README` describes. Apps on AGP 8 with Gradle 8 build as before.
  With AGP 9, the app keeps `android.newDsl=false` in
  `android/gradle.properties`, which Flutter 3.50's template sets. No Rust
  source and no Dart API changes.

## 0.12.2

* The bundled engine is 0.12.2. A scan does the same work in less time: an
  attempt that would hand the readers the bytes of an earlier attempt takes
  that attempt's result, and three loops that run once per pixel spend fewer
  cycles. Reports do not change, durations aside, and
  `versions.score_contract` stays 6.
* Calls written for 0.12.1 compile and behave as before.

## 0.12.1

* The bundled engine is 0.12.1, whose reports carry `versions.score_contract`
  6. The correction margin of a QR code (`score.uec`) is measured in the image:
  one design keeps one margin at every size, and a QR code that only one of
  the two readers decodes now has a margin and its cap. A linear barcode in a
  frame wider than 512 px is judged at its own width, so a long Code 128 no
  longer scores a few points. Scores move in both directions; the decoded
  contents do not change.
* `PipelineTrace.formats` lists the symbologies a scan was restricted to. It
  is `null` for every scan this package starts: `scan` and `scanFrame` do not
  take the engine's `formats` option yet.
* Calls written for 0.12.0 compile and behave as before.

## 0.12.0

* `QrcodeAiScanner.scan` and `scanFrame` take an optional `budgetMs`, the
  wall-clock budget in milliseconds, with the semantics of `budget_ms` in the
  other bindings: `null` keeps the profile's default, `0` is unbounded, and a
  value above 4294967295 throws `[QRS-006]` before the image is read. A
  negative value throws a `RangeError`. Calls written for 0.11.0 compile and
  behave as before.
* Debug builds of the Rust core are optimized. Simulators and emulators run
  Flutter only in debug mode, where cargokit builds the core with Cargo's dev
  profile, and 0.11.0 left that profile unoptimized: on the iOS simulator,
  scans overran their default budgets. `rust/Cargo.toml` now gives the dev
  profile opt-level 3 without debug assertions. Overflow checks stay on, and
  there is no LTO in debug builds. The README gives the CI timings on an
  Android emulator and an iPhone simulator: under the default budgets, `full`
  was final in every run and `frame` in all but one, while `fast` was cut in
  most runs.
* `flutter_rust_bridge` moves from 2.12.0 to 2.13.0: the Dart runtime, the
  Rust crate and the generated bindings together. Its Dart package requires
  Dart 3.9.2, so this package now declares Dart `>=3.9.2 <4.0.0` and Flutter
  `>=3.35.3`, the first Flutter that bundles it.
* The package metadata names the renamed repository,
  `qrcode-ai-com/qrcode-barcode-scanner-rust`: the pubspec `repository`, the
  podspec `homepage` and the Rust crate's `repository`.
* The example app bundles the mixed QR/Code 128 fixture. Its integration tests
  check that the three profiles read both codes, log each scan's time, and
  exercise `budgetMs`. The `full` default budget must not cut the scan. A cut
  `fast` or `frame` scan is recorded and must be a valid partial report, unless
  `--dart-define=QRSCAN_STRICT_BUDGETS=true` makes those budgets a test too,
  for a run on a physical device.
* The package ships `rust/cargokit.yaml`, with the public key
  `8ea82880c3705d58f169159c4bb0d665d0a421cb1a84f94ef5178459e279695f`: an app's
  build can download a signed precompiled native library and verify it with
  that key instead of compiling the Rust core. It compiles the core as before
  when no valid signed library is available (README, "Signed precompiled
  libraries"). The owner publishes the libraries of each release in
  `precompiled_<crate hash>` before its pub.dev upload.
* The example app shows the report: it scans the mixed QR/Code 128 fixture or
  a single QR code with the profile and the optional `budgetMs` you choose,
  lists every detection with its format and text, shows the QR scannability
  score and grade of the first one when the report has them, outlines each code
  on the image, and shows `trace.totalMs` and `trace.budgetExhausted`.
* The pubspec declares a pub.dev screenshot of the example,
  `doc/screenshots/example-android.png`, captured after a scan on an Android
  emulator in CI. Staging and `scripts/package-inspect.py` refuse a declared
  screenshot that pub would not publish, that breaks pub.dev's limits or is not
  the image its name says, and any undeclared file under `doc/screenshots`.

## 0.11.0

* Publish the Flutter binding under the package name `qr_barcode_scanner`.
* Bundle the Rust scanner core at 0.11.0 so Android and iOS builds use the
  same engine and can decode a QR code and a Code 128 barcode in one image.
* Expose the typed scan report, including payload details, barcode occurrences
  and QR quality diagnostics.

## 0.4.0

* Initial Flutter/Dart binding (flutter_rust_bridge v2) for `qrcode-ai-scanner`.
* `QrcodeAiScanner.scan(bytes, profile:)` + `scanFrame(rgba, w, h, profile:)` —
  the same canonical surface as the Python / Node / WASM / Kotlin / Swift bindings.
* Fully typed `ScanReport` (typed `Payload`/`Hint` sealed classes, ISO 15415 /
  UEC grade cards) that tolerates unknown enum values and payload kinds.
* Android (cargokit/NDK) + iOS (cargokit/static lib) build-at-app-time.
