<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-cli-dark.gif?v=42c69ec66215">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-cli-light.gif?v=b05b1c90c0a4" alt="QR Code &amp; Barcode Scanner CLI: qrscan commands in a terminal, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# Destination acceptance

Use this contract to review a real installed destination against the same mixed-code input and exact expected outputs. The receipt ties that observation to the artifact and its consumer route. Website links and descriptive copy help people find a package, but they do not replace installation, scanning and removal evidence.

The [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) are QR Code AI’s browser scanning entry points. For the corresponding development route, the [QR code scanner SDK guide](https://qrcode-ai.com/en-US/qr-code-scanner/sdk) and [barcode scanner SDK guide](https://qrcode-ai.com/en-US/barcode-scanner/sdk) connect this documentation to the two product journeys. If a product page is unavailable, the instructions and references in this README remain the starting point for this source directory.

To prepare an exploratory label alongside the required immutable acceptance fixture, use the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator). Keep the original payload with the exported image so that you can compare the scan result with the value you intended to encode.

When an expected value is in doubt, take a second reading by phone: point the free [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) at the printed label and compare the text it shows.

One contract for every place the scanner can be installed from: a package manager, a registry, a
store, an archive. It says what an installed scanner must return before that destination is
called delivered, and how the result is recorded.

Publishing a package and installing it are different facts. This contract judges the second one,
on a clean host, through the destination's own install route.

## The check

| Part | Requirement |
| --- | --- |
| Input | `fixtures/symbology/mixed-code128-qr.png`, SHA-256 `c636e8d56df483ff1ec06dbe9b5bcba226c579f8fc1c3d10c4ccf4e100762ec8`. It holds one QR code and one Code 128. It is case `qr-and-code128` of `fixtures/consumer-truth.json`. |
| Expected contents | The QR code `https://qrc-ai.com/76xMa` and the Code 128 `STOCK-4827`. Each exactly once, with its exact bytes, and no other detection. |
| Profiles | `fast`, `frame` and `full`, each with no budget (`--budget-ms 0`). |
| Each report | Exit 0, `trace.budget_exhausted` false, `trace.engine_panics` 0, and the same engine version in the three reports, equal to the version the artifact states. |
| The `full` report | It also meets the shared truth case: measured geometry inside the stated areas, the QR code as primary detection, a score present. `scripts/consumer_truth.py` judges it. |
| Edge inputs, when a consumer hands them over | A blank image gives a finished `full` report with no code, and `qrscan` exits with 1. A file that is not an image is refused with `QRS-001`, and `qrscan` exits with 2. |
| Removal | After the scans, the destination's own uninstall is run and the command is gone. A route with no uninstall, such as an unpacked archive, records "not applicable". |

The fixture is copied outside the checkout before it is scanned, as a user's own file would be.

## The receipt

Every check writes one JSON receipt, schema `qrscan-destination-acceptance/1`, described by
[`receipt.schema.json`](receipt.schema.json). It records:

- the destination name, the install command and the public URL the install came from;
- the artifact's identifier and version, and the engine versions the reports name;
- the commit of this repository that supplied the driver and the fixture, with both hashes;
- for each profile: the exit code, every detection as symbology and text, and each problem found;
- for each edge input, when they were handed over: the exit code, the answer, and each problem
  found;
- the removal step, and the hosted run when there is one;
- the verdict: `PASS`, `INCOMPLETE` while the removal step is not recorded, or `FAIL`.

A receipt states what one host saw on one day. It does not cover another version, another host
or another destination.

## Run it for an installed `qrscan`

The driver installs nothing and removes nothing. Install the scanner the way a user of the
destination would, then:

```sh
python3 scripts/destination-acceptance.py cli \
  --qrscan qrscan \
  --destination "Homebrew tap" \
  --identifier qrcode-ai-com/tap/qrscan \
  --version 0.11.0 \
  --url https://github.com/qrcode-ai-com/homebrew-tap \
  --install "brew install qrcode-ai-com/tap/qrscan" \
  --receipt receipt.json
```

Uninstall with the destination's own command, then close the receipt:

```sh
python3 scripts/destination-acceptance.py removed \
  --qrscan qrscan \
  --uninstall "brew uninstall qrscan" \
  --receipt receipt.json
```

`--qrscan` takes a name looked up on `PATH` or a path to the executable. With `--edges`, `cli`
also scans a blank image and a file that is not an image, both made by the driver. Validate any receipt
with `python3 scripts/destination-acceptance.py check receipt.json`. The driver needs Python 3
and nothing else.

<!-- qrcode-ai-readme-actions:v2 -->

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20check%20that%20the%20scanner%20I%20installed%20reads%20a%20QR%20code%20and%20a%20barcode%20exactly%3F%20This%20is%20about%20Destination%20acceptance%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Use%20this%20contract%20to%20review%20a%20real%20installed%20destination%20against%20the%20same%20mixed-code%20input%20and%20exact%20expected%20outputs.%20The%20receipt%20ties%20that%20observation%20to%20the%20artifact%20and%20its%20consumer%20route.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Facceptance%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20check%20that%20the%20scanner%20I%20installed%20reads%20a%20QR%20code%20and%20a%20barcode%20exactly%3F%20This%20is%20about%20Destination%20acceptance%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Use%20this%20contract%20to%20review%20a%20real%20installed%20destination%20against%20the%20same%20mixed-code%20input%20and%20exact%20expected%20outputs.%20The%20receipt%20ties%20that%20observation%20to%20the%20artifact%20and%20its%20consumer%20route.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Facceptance%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20check%20that%20the%20scanner%20I%20installed%20reads%20a%20QR%20code%20and%20a%20barcode%20exactly%3F%20This%20is%20about%20Destination%20acceptance%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Use%20this%20contract%20to%20review%20a%20real%20installed%20destination%20against%20the%20same%20mixed-code%20input%20and%20exact%20expected%20outputs.%20The%20receipt%20ties%20that%20observation%20to%20the%20artifact%20and%20its%20consumer%20route.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Facceptance%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20check%20that%20the%20scanner%20I%20installed%20reads%20a%20QR%20code%20and%20a%20barcode%20exactly%3F%20This%20is%20about%20Destination%20acceptance%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Use%20this%20contract%20to%20review%20a%20real%20installed%20destination%20against%20the%20same%20mixed-code%20input%20and%20exact%20expected%20outputs.%20The%20receipt%20ties%20that%20observation%20to%20the%20artifact%20and%20its%20consumer%20route.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Facceptance%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I check that the scanner I installed reads a QR code and a barcode exactly? This is about Destination acceptance, part of the open-source QR Code & Barcode Scanner by QR Code AI. Provided README context (verify against the sources): Use this contract to review a real installed destination against the same mixed-code input and exact expected outputs. The receipt ties that observation to the artifact and its consumer route. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/acceptance/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/sdk https://qrcode-ai.com/en-US/barcode-scanner/sdk https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Run it for a container image

An image is judged as a command, through a wrapper that runs `qrscan` inside it with the options
the image's own page gives. Pull the image by digest, then:

```sh
export QRSCAN_IMAGE=ghcr.io/qrcode-ai-com/qrcode-barcode-scanner@sha256:...
python3 scripts/destination-acceptance.py cli --kind container \
  --qrscan distribution/acceptance/drivers/qrscan-in-container.sh \
  --destination "GitHub Container Registry" --identifier "$QRSCAN_IMAGE" --version 0.11.0 \
  --url https://github.com/qrcode-ai-com/qrcode-barcode-scanner/pkgs/container/qrcode-barcode-scanner \
  --install "docker pull $QRSCAN_IMAGE" --receipt receipt.json

docker rmi "$QRSCAN_IMAGE"
python3 scripts/destination-acceptance.py removed \
  --gone "docker image inspect $QRSCAN_IMAGE" --uninstall "docker rmi $QRSCAN_IMAGE" \
  --receipt receipt.json
```

The wrapper mounts the fixture's directory read-only at the same path and runs without network.

## Run it for the AUR package

The package of the Arch User Repository is built on the user's machine from a public recipe. A
small program does what that user does, inside a new Arch Linux container: it clones the recipe
signed out, checks that it equals the copy in [`distribution/aur/`](../aur/README.md), builds it
with `makepkg`, installs it with `pacman`, runs the check above on the installed `qrscan`, then
uninstalls it and closes the receipt.

```sh
mkdir receipt
docker run --rm \
  --mount "type=bind,src=$PWD,dst=/engine,readonly" \
  --mount "type=bind,src=$PWD/receipt,dst=/receipt" \
  archlinux:latest sh /engine/distribution/acceptance/drivers/aur-on-arch.sh /receipt
```

Run it on an x86_64 machine: the package has no other architecture. `receipt/` then holds
`acceptance-aur.json`, the installed package version and the commit of the recipe.

## Run it for an AppImage on a clean host

An AppImage is a command in one file. On the machine that holds it, pass the file as `--qrscan`.
To judge it on a host that has nothing installed, a wrapper runs the file inside a bare image of
that host, with no network:

```sh
export QRSCAN_APPIMAGE=$PWD/qrcode-barcode-scanner-0.11.0-x86_64.AppImage
export QRSCAN_HOST_IMAGE=almalinux@sha256:...
python3 scripts/destination-acceptance.py cli \
  --qrscan distribution/acceptance/drivers/appimage-in-container.sh \
  --destination AppImage --identifier "$(basename "$QRSCAN_APPIMAGE")" --version 0.11.0 \
  --url https://github.com/qrcode-ai-com/qrcode-barcode-scanner/releases \
  --install "docker run --network none $QRSCAN_HOST_IMAGE, the file mounted read-only" \
  --receipt receipt.json
python3 scripts/destination-acceptance.py removed --not-applicable --receipt receipt.json
```

The wrapper mounts the file and the fixture's directory read-only. A container has no FUSE, so
the file unpacks itself and runs (`APPIMAGE_EXTRACT_AND_RUN=1`): the receipt covers that route,
not the FUSE mount. The [AppImage recipe](../appimage/README.md) is judged this way on three
hosts by the `AppImage` workflow.

## Run it for a language package

A package is not a command, so it scans through a small program of its own language. The driver
then judges the three reports that program wrote, by the same rules.

```sh
# 1. Install the package the way a user would, in a new project.
npm install --save-exact @qrcode-ai-com/qrcode-barcode-scanner@0.11.0

# 2. Copy the checked fixture outside the checkout. The command prints the copy's path.
image=$(python3 /path/to/scripts/destination-acceptance.py stage /tmp/acceptance-input)

# 3. Scan with the three profiles, from the project that installed the package.
node /path/to/distribution/acceptance/drivers/node-package.mjs "$image" /tmp/acceptance-reports

# 4. Judge the three reports and write the receipt.
python3 /path/to/scripts/destination-acceptance.py reports --kind package \
  --produced-by "node node-package.mjs" \
  --fast /tmp/acceptance-reports/fast.json \
  --frame /tmp/acceptance-reports/frame.json \
  --full /tmp/acceptance-reports/full.json \
  --destination npm --identifier @qrcode-ai-com/qrcode-barcode-scanner --version 0.11.0 \
  --url https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner/v/0.11.0 \
  --install "npm install --save-exact @qrcode-ai-com/qrcode-barcode-scanner@0.11.0" \
  --receipt receipt.json

# 5. Uninstall, then close the receipt with a command that must now fail.
npm uninstall @qrcode-ai-com/qrcode-barcode-scanner
python3 /path/to/scripts/destination-acceptance.py removed \
  --gone "node -e \"require.resolve('@qrcode-ai-com/qrcode-barcode-scanner')\"" \
  --uninstall "npm uninstall @qrcode-ai-com/qrcode-barcode-scanner" \
  --receipt receipt.json
```

The programs are in [`drivers/`](drivers/): `node-package.mjs` for the Node.js package,
`python-package.py` for the Python package, `dotnet-package.cs` for the .NET package, and
`php-package.php` and `go-package.go` for the PHP and Go packages, which drive an installed
`qrscan`. Two packages scan on a device. The Android library does so in `android-package.kt`, an
instrumented test of an app that added it, and the host reads the reports from the app's files.
The Flutter package scans on a device:
`flutter-package.dart` runs there as an integration test of the app that added the package, and
`flutter-package-driver.dart`, its `flutter drive` driver, writes the three reports the device
sends back on the host. Each one only scans and writes `fast.json`, `frame.json` and
`full.json`; it judges nothing. A report read from a file has no exit code, so the receipt
records `null` for it.

To judge the edge inputs too, copy them with `stage --edges`: `blank.png` and `not-an-image.png`
then sit beside the fixture. The .NET, PHP and Android programs scan both and write `blank.json`
and `not-an-image.json`, each the report or `{"refused": "the message"}`. Give those two files to
`reports` with `--blank` and `--not-an-image`.

The two Android jobs read Maven Central from the mirror Google hosts
([`central-mirror.init.gradle`](drivers/central-mirror.init.gradle)), because Maven Central answers
`429 Too Many Requests` to the shared addresses of hosted machines. The files are the same, and the
package under test still comes from pub.dev or JitPack.

## What the workflow runs

The workflow [`destination-acceptance.yml`](../../.github/workflows/destination-acceptance.yml)
runs the driver's self-test, then real consumers of the public artifacts:

- the CLI archive, on Linux x64, Linux arm64, macOS arm64 and Windows x64: downloaded
  anonymously, checked against the release's checksum list, unpacked and judged;
- the npm package, under Node.js 22 and 24, installed in a new project;
- the PyPI package, under Python 3.11 and 3.14, installed in a new environment;
- the container image, pulled by digest without a credential, on Linux amd64 and arm64;
- the MCP adapter, started with `npx` and an exact version in an empty home, under Node.js 22
  and 24 on Linux and Node.js 24 on macOS;
- the Go module, on Linux x64, macOS arm64 and Windows x64: an empty module runs `go get` of the
  exact version through the public proxy, with the public CLI archive as the installed
  `qrscan`;
- the Flutter package `qr_barcode_scanner`, added at an exact version from pub.dev to a new app
  from the template of Flutter 3.50.1, with rustup, cargo and rustc out of reach, so that the app
  takes a published library. Both jobs check that `pubspec.lock` resolves that version from
  `https://pub.dev` with the archive's SHA-256 (`scripts/pubdev-resolution.py`).
  `pubdev-package` builds the APK (AGP 9, Gradle 9) and scans on an Android emulator;
  `pubdev-package-ios` builds the app for the iOS simulator and scans on an iPhone simulator. When
  the version carries a Swift package, the job checks that the app embeds its library, with no pod
  and no Swift Package Manager warning from Flutter. With 0.15.0 and earlier, it checks that each
  architecture the pod linked came from a precompiled simulator library. The package declares
  Android and iOS only, so no desktop host can run it;
- the Android library from JitPack, in a copy of the app of
  [`tests/consumers/jitpack-android`](../../tests/consumers/jitpack-android/README.md), on an
  Android emulator. JitPack builds a version when somebody first asks for it, so the job reads its
  list of builds first and never starts one;
- the PHP package from Packagist, required by Composer in an empty project, with the public CLI
  archive as the installed `qrscan`;
- the .NET package from NuGet, added to a new console project on Linux x64 and Windows x64;
- the formula of the Homebrew tap, on Linux x64, and the package of the Scoop bucket, on Windows
  x64. Both serve their newest version only, and the job fails when that is not the release it
  expects;
- the browser package from jsDelivr and from UNPKG: a page that imports it from the address of the
  CDN, in headless Chromium. Each file the page took must be the file of the npm package.

The consumers of the last five points also hand over the two edge inputs.

A dispatch of the workflow runs every consumer, or only the one its `job` input names;
`pubdev_version` chooses the pub.dev version. Once a week it runs by itself on Linux and Windows. A
hosted machine with macOS can take hours to come, so the macOS jobs run by hand only. The choice
`weekly` starts the same set by hand.

### Read the result

The job `Report` writes one line per job in the summary of the run. It tells a broken destination
from a job that got no machine, which GitHub shows as cancelled, like a job that somebody stopped:

| State | Meaning |
| --- | --- |
| `broken` | A step failed, and the line names it. Read that job's log. |
| `stopped` | The job had a machine and did not finish. |
| `no machine` | No hosted machine took the job. It says nothing about the package: run it again. |
| `waiting`, `running` | The run is not over. |
| `passed` | Installed, scanned, uninstalled. |

`Report` waits for every job. To read a run before that, from any computer:

```sh
python3 scripts/acceptance-week.py report --run RUN_ID
```

It reads the GitHub API through the `gh` command, signed in. A weekly run with a broken job is red, and
GitHub notifies the person who last changed its schedule.

## Run it for an MCP server

An MCP server is neither a command that prints a report nor a package to import: a client starts
it and asks it through the protocol. The program
[`drivers/mcp-server.mjs`](drivers/mcp-server.mjs) does what that client does. It starts the
server with the command given after `--`, speaks the stdio transport itself with no package of
its own, lists the tools, calls the scan tool with each profile and saves the three reports.
The driver then judges them by the same rules.

The launch entry of the adapter, for bundles and install links, is `npx` with an exact version
and no install script. This checks that very entry, in a home with nothing in it:

```sh
# 1. Copy the checked fixture outside the checkout.
image=$(python3 /path/to/scripts/destination-acceptance.py stage /tmp/acceptance-input)

# 2. Start the server as a client would, in an empty home, and scan through the protocol.
mkdir /tmp/acceptance-home /tmp/acceptance-work && cd /tmp/acceptance-work
HOME=/tmp/acceptance-home node /path/to/distribution/acceptance/drivers/mcp-server.mjs \
  "$image" /tmp/acceptance-reports \
  -- npx --yes --ignore-scripts @qrcode-ai-com/qrcode-barcode-scanner-mcp@0.2.1

# 3. Judge the three reports and write the receipt.
python3 /path/to/scripts/destination-acceptance.py reports --kind server \
  --produced-by "node mcp-server.mjs -- npx --yes --ignore-scripts @qrcode-ai-com/qrcode-barcode-scanner-mcp@0.2.1" \
  --fast /tmp/acceptance-reports/fast.json \
  --frame /tmp/acceptance-reports/frame.json \
  --full /tmp/acceptance-reports/full.json \
  --destination "npm · MCP adapter started with npx" \
  --identifier @qrcode-ai-com/qrcode-barcode-scanner-mcp@0.2.1 --version 0.11.0 \
  --url https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-mcp/v/0.2.1 \
  --install "npx --yes --ignore-scripts @qrcode-ai-com/qrcode-barcode-scanner-mcp@0.2.1" \
  --receipt receipt.json

# 4. Remove the copy npx kept, then close the receipt: a start that may not install must fail.
rm -r /tmp/acceptance-home/.npm/_npx
HOME=/tmp/acceptance-home python3 /path/to/scripts/destination-acceptance.py removed \
  --gone "sh -c 'npx --no @qrcode-ai-com/qrcode-barcode-scanner-mcp@0.2.1 < /dev/null'" \
  --uninstall "rm -r ~/.npm/_npx" --receipt receipt.json
```

`--version` is the engine version the reports must name, not the adapter's. Besides the three
reports, the program writes `server.json`: the command, the protocol version, what the server
says it is, the tools it lists and how it ended once its input closed. The program judges
nothing; the workflow checks that file for the adapter version and a clean end.

`--tool scan_file` sends the path of the image in place of its bytes, for a server whose
operator allowed the directory of the staged fixture. `--wait` sets how long one answer may
take, 300 seconds by default: the first start downloads the adapter. The removal check reads no
input on purpose. A server that is still there ends at once and the check fails, where a server
left waiting would only run into the time limit.

The program starts the command as given, so on Windows it needs a real executable in place of
the `npx` script. The workflow runs it on Linux and macOS.

## Run it for a web page

A page that scans in the browser is judged through its own controls, as a visitor uses it. The
program [`drivers/web-page.mjs`](drivers/web-page.mjs) opens the page in Chromium, gives it the
checked fixture through its file input, selects each profile and saves the report the page shows.
The driver then judges the three reports by the same rules.

The page must offer these four parts, which is the page contract:

| Element | Role |
| --- | --- |
| `#file` | A file input. Choosing a file scans it with the selected profile. |
| `#profile` | A list with the values `fast`, `frame` and `full`. Changing it scans the chosen file again. |
| `#result` | `data-scan` counts the scans started. `data-state` is `loading` until the scanner has loaded, `scanning` during a scan, then `result`, `empty`, `inconclusive` or `error`. A page that opens with an image of its own and cannot read it adds `data-error="input"`: its scanner has loaded. |
| `#report-json` | The report of the last finished scan, as JSON text, with that scan's number in `data-scan` and its profile in `data-profile`. |

Every scan runs with no time budget. The page may sit in a frame of the address that is opened,
as a preview does on a hosted editor: the program searches every frame.

```sh
# 1. Copy the checked fixture outside the checkout.
image=$(python3 /path/to/scripts/destination-acceptance.py stage /tmp/acceptance-input)

# 2. From a project that installed Playwright, scan through the page with the three profiles.
node /path/to/distribution/acceptance/drivers/web-page.mjs https://example.org/demo "$image" \
  /tmp/acceptance-reports

# 3. Check what the page says about itself: the package, the engine and the six links.
python3 /path/to/scripts/check-demo-page.py /tmp/acceptance-reports/page.json \
  --version 0.11.0 --wasm-sha256 a5d684cec3863e210bbb7f473267dcf07a8321ff57bf17a321af58f5d261ab68 \
  --page-key sdk/javascript

# 4. Judge the three reports and write the receipt.
python3 /path/to/scripts/destination-acceptance.py reports --kind page \
  --produced-by "node web-page.mjs https://example.org/demo" \
  --fast /tmp/acceptance-reports/fast.json \
  --frame /tmp/acceptance-reports/frame.json \
  --full /tmp/acceptance-reports/full.json \
  --destination "Example host" --identifier @qrcode-ai-com/qrcode-barcode-scanner-wasm \
  --version 0.11.0 --url https://example.org/demo --receipt receipt.json

# 5. A page installs nothing on the visitor's machine, so there is no removal to run.
python3 /path/to/scripts/destination-acceptance.py removed --not-applicable --receipt receipt.json
```

Besides the three reports, the program writes `page.json`: the address that was opened, the
frame the page was found in, the browser and its version, the package and engine the page names,
and every link it shows. `scripts/check-demo-page.py` judges that file. The program itself judges
nothing. With `--edges DIR`, the folder `stage --edges` wrote, it also scans the two edge inputs and
writes `blank.json` and `not-an-image.json`. With `--loaded`, `page.json` lists every file the page
took from another address, with its status and SHA-256. `--channel chrome` runs an installed Chrome in place of Playwright's Chromium, and
`--wait` sets how long the page may take to appear, 300 seconds by default.

The workflow [`demos.yml`](../../.github/workflows/demos.yml) runs this on
[`examples/web-vite`](../../examples/web-vite/), built and served on the runner, and
[`pages.yml`](../../.github/workflows/pages.yml) runs it on the page it publishes on GitHub Pages,
after each deployment.

That page exists in every language of `examples/web-vite/texts/`. Both workflows also run
[`test/languages.mjs`](../../examples/web-vite/test/languages.mjs), which opens each one and writes
`languages.json`, and `scripts/check-demo-page.py --languages` judges that file.

## Run it in a notebook session

A notebook host such as Binder starts a session from a public repository, with the package
already installed. The session is judged as a language package: the Python program above runs
inside it. [`drivers/binder-session.mjs`](drivers/binder-session.mjs) launches the session and
carries the commands, from an ordinary machine with Node.js 22 or later.

```sh
tools=/path/to/distribution/acceptance/drivers

# 1. Launch the session. session.json then holds its address and its access token.
node $tools/binder-session.mjs launch https://mybinder.org \
  gh/qrcode-ai-com/qrcode-barcode-scanner-rust/demos-v0.13.0 session.json --log build.log

# 2. Run the notebook from top to bottom in the session, bring the result back and judge it.
node $tools/binder-session.mjs run session.json -- jupyter nbconvert --to notebook --execute \
  examples/notebooks/scan-images.ipynb --output executed.ipynb --output-dir acceptance-out
node $tools/binder-session.mjs fetch session.json acceptance-out/executed.ipynb executed.ipynb
python3 /path/to/scripts/check-demo-notebook.py executed executed.ipynb

# 3. Scan the checked fixture with the three profiles, with the session's own copy of this kit.
node $tools/binder-session.mjs run session.json -- python scripts/destination-acceptance.py \
  stage /tmp/acceptance-input
node $tools/binder-session.mjs run session.json -- python \
  distribution/acceptance/drivers/python-package.py \
  /tmp/acceptance-input/mixed-code128-qr.png acceptance-out/reports
for profile in fast frame full; do
  node $tools/binder-session.mjs fetch session.json acceptance-out/reports/$profile.json \
    reports/$profile.json
done

# 4. Judge the three reports on this machine and write the receipt.
python3 /path/to/scripts/destination-acceptance.py reports --kind package \
  --produced-by "python python-package.py, in the session" \
  --fast reports/fast.json --frame reports/frame.json --full reports/full.json \
  --destination Binder --identifier qrcode-barcode-scanner --version 0.13.0 \
  --url https://mybinder.org/v2/gh/qrcode-ai-com/qrcode-barcode-scanner-rust/demos-v0.13.0 \
  --install "pip install -r binder/requirements.txt, by the host" --receipt receipt.json

# 5. Uninstall in the session, then close the receipt with an import that must now fail there.
node $tools/binder-session.mjs run session.json -- python -m pip uninstall --yes \
  qrcode-barcode-scanner
python3 /path/to/scripts/destination-acceptance.py removed \
  --gone "node $tools/binder-session.mjs run session.json -- python -I -c 'import qrcode_barcode_scanner'" \
  --uninstall "python -m pip uninstall --yes qrcode-barcode-scanner, in the session" \
  --receipt receipt.json
```

`session.json` holds the session's token: keep it out of any repository. `run` executes one
command in the repository's folder of the session and exits with its exit code. The receipt's
`host` is the machine that judged the reports, not the session: the build log and the notebook's
own output name the session's platform. mybinder.org limits launches from most cloud providers,
so this does not run on a hosted CI runner. A session ends by itself after about ten minutes of
inactivity.

## Run it for a Python host

A Python host runs the published wheel `qrcode-barcode-scanner` inside a program of its own: a
napari plugin, a Streamlit app, a notebook, a Cog predictor, a JupyterLab server. Its user installs
it with pip into an environment, so [`scripts/python-host-consumer.py`](../../scripts/python-host-consumer.py)
judges it in a new virtual environment, every step in one command:

```sh
python3 scripts/python-host-consumer.py run \
  --destination "napari plugin from this checkout" \
  --identifier napari-qrcode-barcode-scanner --version 0.11.0 \
  --url https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/integrations/napari \
  --install "dist/napari_qrcode_barcode_scanner-0.1.0-py3-none-any.whl" \
  --install "-r integrations/napari/tests/requirements.txt" \
  --scan "{python} -m pytest -q -p no:cacheprovider integrations/napari/tests" \
  --uninstall "napari-qrcode-barcode-scanner qrcode-barcode-scanner" \
  --gone-import napari_qrcode_barcode_scanner --gone-import qrcode_barcode_scanner \
  --receipt receipt.json
```

It creates the environment outside the checkout, installs each `--install` with the
environment's own pip, runs `pip check`, prints `pip freeze` and the SHA-256 of every local file
it installed, and copies the fixture outside the checkout. It then runs the host's `--scan`
command in the environment with two variables set: `QRSCAN_ACCEPTANCE_IMAGE`, the copied fixture,
and `QRSCAN_ACCEPTANCE_DIR`, the folder where the host writes `fast.json`, `frame.json` and
`full.json` through its own entry point. Without `--scan`, `drivers/python-package.py` scans
through the wheel itself. The three reports are judged as above, each `--uninstall` package is
removed with pip, every `--gone-import` module must then fail to import in that environment, and
the receipt is checked. Exit 0 means `PASS`.

A host's tests use [`scripts/python_host_kit.py`](../../scripts/python_host_kit.py) for the same
contract inside pytest: `mixed_path()` finds the fixture (or the copy an acceptance run names) and
checks its SHA-256, `assert_mixed(report, profile)` fails on any departure from the two expected
codes, an uncut scan, no panic, the engine version and a score in every profile but `frame`, and
`write_acceptance_reports(scan)` writes the three reports when `QRSCAN_ACCEPTANCE_DIR` is set.

The workflow [`integration-python-kit.yml`](../../.github/workflows/integration-python-kit.yml)
runs the harness's self-test and the harness itself on the public wheel, on Linux and macOS, when a
file they read changes.

## What is covered today

Four kinds of surface: an installed `qrscan` command, a container image, a language package, with
programs for Node.js, Python, .NET, PHP, Go, Android and Flutter, and a web page that follows the
page contract. A notebook
session is judged as a language package, through `binder-session.mjs`, and a Python host in a new
virtual environment, through `python-host-consumer.py`. Other bindings, host
integrations and agent clients keep their own consumers, listed in
[`RELEASING.md`](../../RELEASING.md), until a program of this contract exists for each.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**. The license of each component is stated in its own license files.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
