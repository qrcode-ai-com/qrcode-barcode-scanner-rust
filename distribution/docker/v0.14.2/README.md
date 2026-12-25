# QR Code & Barcode Scanner · OCI 0.14.2

The 0.14.2 recipe packages the **unchanged public Linux CLI** from `v0.14.2`,
under `MIT AND Apache-2.0`. It runs locally and reads QR codes, linear
barcodes and matrix codes. There is no scanner HTTP service and no runtime
download. What the release changes in the scanner itself is in the
[changelog](../../../CHANGELOG.md).

This folder is separate from the [0.14.1 recipe](../v0.14.1/README.md) because
the release BOM of the published 0.14.1 image pins that folder's files by hash.
Nothing there changes for 0.14.2.

## What changes in the image

The scanner is the 0.14.2 CLI. The command that runs it is the one of 0.14.1,
and the image is made the way the 0.14.1 image is: on Chainguard's
`glibc-dynamic`, from the Wolfi distribution, with seven packages, no shell
and no package manager, run by user 65532, which owns nothing the recipe adds.

- **A smaller image.** `/usr/share/doc/qrscan/source/` holds the source of the program, its
  three crates as crates.io publishes them, 0.8 MB in all. The 0.14.1 image also holds the archive
  of the whole repository, 68.6 MB of documents and pictures for the most part. That archive stays on the [release page](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/v0.14.2).
- **The same base.** `inputs.json` pins the multi-platform index of the base of the 0.14.1 image,
  which is still the current one on 24 December 2026.
- **Labels that say what the image is for.** The description, the vendor and the authors are those
  of this scanner, and the home address opens the
  [Docker guide](https://qrcode-ai.com/en-US/qr-code-scanner/docker).
- **The same licenses and notices.** The image is labelled `MIT AND Apache-2.0`, and the release
  archive's GS1 `NOTICE` is installed beside `LICENSE`, `LICENSE-APACHE-2.0` and
  `THIRD-PARTY.md` in `/usr/share/doc/qrscan/`.
- **No known vulnerability on the day it is built.** The producer scans each
  image it has just tested with [Trivy](https://trivy.dev/) 0.76.2, pinned by
  digest, and stops on any finding: any severity, fixable or not.

A scan is of its day. A package of the base can receive a finding after the
image is published, and another scanner, or the same one with a later
database, can then report it. The published image is never edited: the answer
to a finding is a new image. See [Scan again later](#scan-again-later).

## Run the public image

The [GHCR image 0.14.2](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner)
supports Linux AMD64 and ARM64, under `MIT AND Apache-2.0`. The digest below
names the verified multi-platform index. The first command downloads a
sample picture of a market table with five codes on it.

```sh
curl -fsSL -o market.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg
image=ghcr.io/qrcode-ai-com/qrcode-barcode-scanner@sha256:aac3caf56e3e174a996b8a767da654f662a60af95b23d624427a25832d1dd682
docker pull "$image"
docker run --rm --network none --read-only --cap-drop ALL \
  --mount type=bind,src="$PWD",dst=/input,readonly "$image" /input/market.jpg |
  jq -r '.detections[] | "\(.symbology) \(.content.text)"'
```

```text
qr_code https://qrcode-ai.com
data_matrix CRATE-07
aztec PAID 14.50
ean13 2400612002405
code128 48120612
```

The command prints a JSON report that lists every code it found; `jq`, on your
machine, picks two fields of each. The option `--pretty` prints a summary of
each code instead. Folders, exit codes, your own Dockerfile and the common
errors are in the [Docker page](../README.md).

The index names the AMD64 manifest `sha256:6dffd5410b7a3b95be101e6591aea2bbe39ef9941a290e5252c315530f36ebfd`
and the ARM64 manifest `sha256:b22b88a6e88fa0711dc0ea52bbf41520a795116d46225380285192792cbec595`.
The [tag run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/51699491047) pushed `0.14.2-amd64`, `0.14.2-arm64` and then
the index `0.14.2`, so the newest package version is the version tag.
[Anonymous public pulls](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/51700052216) and exact scans passed on both
native architectures. The earlier images and their tags stay published; see the
[0.14.1 recipe](../v0.14.1/README.md#run-the-public-image).

### Read a file of the image

Without a shell, create a container that never starts and copy the file out
of it. This reads the source notice, which names the base and where the
sources of its packages are:

```sh
container=$(docker create "$image")
docker cp "$container":/usr/share/doc/qrscan/SOURCE.md .
docker rm "$container"
```

### Read a file of the image

Without a shell, create a container that never starts and copy the file out
of it. This reads the source notice, which names the base and where the
sources of its packages are:

```sh
container=$(docker create "$image")
docker cp "$container":/usr/share/doc/qrscan/SOURCE.md .
docker rm "$container"
```

## Build and verify

Run input preparation without a GitHub token. `inputs.json` pins the published
SHA256SUMS, both Linux archives, the three published crates, the base index
with its packages, and the scanner image. Every source and binary hash is
checked before packaging. Only this generated context enters Docker; no source checkout or host secrets are copied. The binary's original
build metadata and licenses ship with the image. No Cargo build or installer
is needed.

```bash
env -u GH_TOKEN -u GITHUB_TOKEN python3 distribution/docker/v0.14.2/prepare.py \
  --assets /tmp/qrscan-assets --out /tmp/qrscan-context \
  --receipt /tmp/qrscan-preparation.json
```

On a **native Linux** AMD64 or ARM64 producer, set `ARCHITECTURE` accordingly
and `PACKAGING_REVISION` to the reviewed packaging commit (separate from the
engine commit). The owning `distribution-checks` workflow runs:

```bash
docker build --no-cache --network none \
  -f distribution/docker/v0.14.2/Dockerfile \
  --platform "linux/$ARCHITECTURE" --build-arg "PACKAGING_REVISION=$PACKAGING_REVISION" \
  -t qrscan:qualified /tmp/qrscan-context
python3 distribution/docker/v0.14.2/verify.py qrscan:qualified fixtures/clean/gen_v5_q.png \
  --expected-platform "linux/$ARCHITECTURE" --packaging-revision "$PACKAGING_REVISION" \
  --native --receipt /tmp/qrscan-consumer.json
python3 distribution/docker/v0.14.2/scan.py qrscan:qualified --receipt /tmp/qrscan-scan.json
python3 distribution/docker/v0.14.2/record.py qrscan:qualified \
  --consumer /tmp/qrscan-consumer.json --scan /tmp/qrscan-scan.json --out /tmp/qrscan-export
```

### What the verifier checks

`verify.py` runs the shared exact-content truth set, mixed Code 128 + QR cases
in fast/frame/full, versions, scores, empty/error exits and mounted paths. It
checks the `MIT AND Apache-2.0` license label and the version and engine
revision that `inputs.json` pins. It also reads the mixed QR + Code 128 input
with `--formats qr_code`: only the QR code comes back, `trace.formats` names
what was looked for, and an unknown name exits 2 with `QRS-006`. Every scan
uses a read-only filesystem and input mount, non-root user 65532, no
capabilities and `--network none`. The native guard refuses emulation as
native producer evidence.

The image has no shell, so nothing but `qrscan` runs in it. The rest is read
from the host: the verifier creates a container that never starts, exports its
filesystem as one tar stream and reads it in memory. From that stream it
checks:

- the SHA-256 of the binary and of the three crates against
  `inputs.json`, that `build-info.json` describes that binary and that the
  installed `SOURCE.md` is this folder's, and that the archive's notices, the
  GS1 `NOTICE` among them, are installed beside it;
- that no path is named like a shell or a package manager (`sh`, `bash`,
  `busybox`, `apk`, `apt`, `dpkg` and their kin), as a file or as a link, and
  that asking the runtime for `sh` fails;
- that the only files that can be executed are `qrscan` and three files of
  the base (`ld.so`, `ldconfig` and a hook script whose interpreter is not in
  the image), and that none is setuid or setgid;
- that the image's user can change nothing but three directories of the base
  (`/home/nonroot`, `/tmp`, `/var/tmp`), which a read-only root filesystem
  closes, and that everything the recipe adds belongs to root with fixed modes;
- that the system is Wolfi and its installed packages are exactly the seven
  that `inputs.json` lists, each with its SPDX file.

`verify.py --self-test` runs the judge of that list on a described image and
on images that each differ from it by one fault.

### What the scan checks

`scan.py` saves the tested image to a file and gives it to the pinned scanner.
The scanner gets neither the Docker socket nor a credential. It first fetches
its database with nothing mounted but an empty cache, then reads the image
with no network. The scan passes when the scanner saw the seven pinned
packages, built for the image's platform, its database is less than three days
old and it lists no finding. A report with no package in it fails: it would
prove nothing. The receipt names the scanner, the date of its database and
what it saw; `record.py` refuses an export whose scan is of another image and
puts the receipt in the export.

`record.py` pins every file that makes or judges the image. This README and
`published.json` are left out because they record the publication.

## Scan again later

`published.json` in this folder records the index digest of the published
image. The weekly `deep-checks` workflow runs `scan.py --published` from this
folder: the same pinned scanner, with the database of that day, reads both
platforms of the published image from the registry by that digest. A finding
makes the run fail and its receipt lists it. Until 25 December 2026 that job
scanned the published 0.14.1 image through the
[0.14.1 recipe](../v0.14.1/README.md#scan-again-later).

## Release boundary

Run the native two-architecture producer on `main` first, record its official
artifact IDs and ZIP digests, then freeze those exact exports into a reviewed
0.14.2 release BOM. The independent `oci-v0.14.2` tag and the `container`
environment gate the GHCR upload. No `latest` tag or Docker Hub upload is part
of this delivery. Publication is complete only after anonymous pulls by
immutable index digest pass on both native architectures; `published.json`
then records that digest. Do not alter `v0.14.2`, its public CLI assets, or the
published 0.14.1, 0.14.0, 0.13.0, 0.12.3, 0.12.2, 0.12.1, 0.12.0 and 0.11.0 images and their tags.

## Without Docker

[QR Code AI](https://qrcode-ai.com/en-US) also reads codes in the browser, with its
[QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and
[barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner), and on a phone, with the
[QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) and the
[barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app).
The guides explain the container step by step
[for QR codes](https://qrcode-ai.com/en-US/qr-code-scanner/docker) and
[for barcodes](https://qrcode-ai.com/en-US/barcode-scanner/docker).
To check the image against a text you chose, make a label with the
[QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the
[barcode generator](https://qrcode-ai.com/en-US/barcode-generator).

[Source and release](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/v0.14.2)
