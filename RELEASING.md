# Releasing

## Source identity and existing releases

The source repository is `qrcode-ai-com/qrcode-barcode-scanner-rust`. It was
transferred from `supernovae-st/qrcode-barcode-scanner` (earlier `supernovae-st/qrcode-ai-scanner`)
on 1 November 2026 and renamed from `qrcode-ai-com/qrcode-barcode-scanner` on
18 November 2026; the old addresses redirect. Release one
multiformat engine and its runtime bindings; no QR/barcode extraction is required.
Published versions keep their package names, tags, registry artifacts and OCI
image metadata; from 0.11.0 the packages are published under the
`qrcode-barcode-scanner` family names, never under a former name. See
[SOURCE-AND-EXTRACTION.md](SOURCE-AND-EXTRACTION.md).

The repository rename does not publish packages or change publisher grants.
Before a future release, verify trusted-publisher/OIDC settings and source links
against the actual repository identity. Follow the artifact-specific gates below.
The transfer changed the GitHub OIDC identity every trusted publisher matches
on: tokens now name owner `qrcode-ai-com` and repository
`qrcode-barcode-scanner`. Package metadata already names that repository (npm
provenance requires `repository.url` to match the building repository).

The rename of 18 November 2026 changed that identity again: tokens now name
repository `qrcode-barcode-scanner-rust`. No package, container image, Composer
package, Go module or JitPack coordinate was renamed, and nothing was published
by the rename. Two things are required before the next publication from a
workflow, and neither is done by this revision: every trusted publisher that
names repository `qrcode-barcode-scanner` (see the publishers below) must name
`qrcode-barcode-scanner-rust`, and the package metadata that npm provenance
compares (`repository.url`) must name it too. Until then a publishing job stops
at authentication with nothing uploaded. The publication guards of the workflows
name the new repository. Verification commands for artifacts built before the
rename keep the name those artifacts were attested under, and dated records keep
the name they were written with.

Since 19 November 2026 the links and pictures of the maintained documents name
`qrcode-barcode-scanner-rust`: the README generators
(`scripts/build-readme-actions.py`, `scripts/readme_actions.py`,
`scripts/readme_licensing.py`) write that address. A command that was run against a
published artifact (an archive download, a pinned fixture, a pinned skill tree) keeps
the address it was run with, which still resolves. The `repository` of the package
manifests (the workspace `Cargo.toml`, the Node, browser, Python and UniFFI manifests) and
the repository that `scripts/release-manifest.py` reads name `qrcode-barcode-scanner-rust`
for the next release; the CLI archives' `build-info.json` and `SOURCE.md` take it from the workspace.
The packaging recipes keep the former address until each is published again. The second
requirement, the trusted publishers, is the owner's: a publisher configured before the
rename names repository `qrcode-barcode-scanner` and no longer matches the token, so steps
2, 3, 5 and 6 below name the current repository.

From 0.11.0 the packages carry new names, and each new name needs a trusted
publisher of its own: crates.io and npm can bind one only after the package's
first version exists, while PyPI accepts a pending publisher before it. The
owner uploads each first version from the tag run's inspected artifacts (see
[First publication of a new name](#first-publication-of-a-new-name)), then
configures that name's publisher: owner `qrcode-ai-com`, repository
`qrcode-barcode-scanner`, the existing workflow file and environment. The
publishers on crates.io, npm and PyPI recorded below as of 0.10.1 belong to the
former names and name the pre-transfer `supernovae-st/qrcode-ai-scanner`; they
are never re-bound to this repository, because a re-bound publisher would open
a CI path that uploads under a former name. Each new publisher is recorded in
three states: configured (read back in the registry's settings), exchanged (an
OIDC token exchange succeeded) and exercised (an upload through it succeeded).
Only an exercised publisher proves the binding. Until a name's publisher is
configured, a publishing job that would upload under it stops at
authentication with nothing uploaded; pub.dev follows owner step 6.

### Website address in package metadata

Since 10 November 2026 the `homepage` field of each package manifest is that package's guide on
the QR Code AI site, on the QR journey: `https://qrcode-ai.com/en-US/qr-code-scanner/<guide>`.

| Package | Guide | Where it is set |
| --- | --- | --- |
| Rust core crate | `sdk/rust` | `crates/qrcode-ai-scanner/Cargo.toml` |
| `qrscan` crate | `cli` | `crates/qrcode-ai-scanner-cli/Cargo.toml` |
| Node package and its platform packages | `sdk/nodejs` | `crates/qrcode-ai-scanner-node/package.json` |
| Python package | `sdk/python` | `crates/qrcode-ai-scanner-py/pyproject.toml` |
| Browser package | `sdk/javascript` | `scripts/patch-wasm-pkg.mjs` |
| Flutter package | `sdk/flutter` | `bindings/flutter/pubspec.yaml` |
| MCP adapter, with its `websiteUrl` | `mcp` | `integrations/mcp/`, pinned by `scripts/mcp-release.py` |
| OpenClaw bundle | `integrations/openclaw` | `integrations/openclaw/` |

The workspace default in `Cargo.toml` is the SDK hub, `sdk`. The packaging recipes of a published
version keep their text. Before a release, open each address: a registry shows it as the
package's website, so a page that does not answer is what its visitors get.

The proven runbook — three releases shipped with it on 2026-07-08 alone
(0.6.0 · 0.7.0 · 0.7.1). Every step exists because skipping it bit us once;
the dates in parentheses point at the incident.

## 0 · Pick the version

- **Patch (0.x.Y)** — additive-only: new options, new tests, docs.
- **Minor (0.X.0)** — anything 0.x-breaking: a public type loses a trait
  (`Copy` on `ScanConfig`, 0.7.0), a signature changes, wire semantics move.
- The wire report itself is additive-only forever; semantic score changes
  bump `score_contract` inside the report, not just the crate version.
- **Major (1.0.0)**: publish the Go and PHP packages first. They accept every
  engine from their oldest line to the end of its major version
  (`spec/01-report.md` promises the report's keys within a major), so users of
  a 1.0 engine need a package that knows it. Their workflows read
  `spec/examples` and fail on the release commit until then.

## 1 · Bump — one command, one commit

Bump the workspace `Cargo.toml` version, then:

```bash
cargo run -p xtask -- sync-version    # mirrors every publish surface + doc pins
```

Then `python3 scripts/release-fanout.py render` moves what the source says of
itself beyond those surfaces: the links of each package README to its own tag,
the report example of the spec and one self-test value
(`distribution/releases/pins.toml`, the mentions of kind `tree`).
`scripts/prepare-release.py` runs both. `release-fanout.py check` runs in ci and
fails while a mention differs from what it follows.

`sync-version` rewrites the hand-spelled version surfaces (`bindings/flutter/rust/Cargo.toml`
· py · uniffi · the cli core pin · the core's exact GS1 pin (`=X.Y.Z`) · `pubspec.yaml` ·
`build.gradle.kts` · `package.json`), the Flutter example lockfile's entry for the plugin, **and**
the version-pinned doc coordinate (the JitPack coordinate line in
`bindings/kotlin/README.md`), then prints the five-lockfile regeneration loop
(workspace, py, uniffi, flutter/rust, fuzz). `--check` verifies without
writing (exit 1 on drift) — the local twin of the mobile.yml version gate,
which stays the CI enforcement. A required surface whose file spells no line
to sync fails both modes, and nothing is written. The Flutter iOS podspec
spells no version: it reads the pubspec's when CocoaPods evaluates it, and
`flutter.yml` › build-ios checks the version the example's `Podfile.lock`
records.

**Version-pinned docs ride the same commit**: the JitPack coordinate line in
`bindings/kotlin/README.md` is the one left. Such a coordinate once lagged
(left at v0.6.0 through two releases, 2026-07-08 — greppable:
`grep -rn "qrcode-ai-scanner:v0" README.md bindings/`).
The coordinate now spells the new artifact name, so the live check covers both
spellings and must print only that line, at the new version:
`grep -rnE 'qrcode-ai-scanner:v0|qrcode-barcode-scanner:v0' README.md bindings/`.

**So do the goldens.** `spec_golden` pins every `spec/examples/*.json` to
the build's `versions` (the crate version included): rebuild the CLI after
the bump and regenerate the whole set from its committed fixtures, one
command per row of `spec/README.md` § Examples (`qrscan <fixture>
--profile full --budget-ms 0`), then review the diff — it must be the
version line and timings only, unless the release changes behavior.

## 2 · Cut the changelog

When local compilation is unavailable, dispatch `toolchain-probe.yml` with
`probe=release-prepare` and `version=X.Y.Z` on the clean release branch. Its
unprivileged job runs `scripts/prepare-release.py`: the actual `sync-version`
binary, Cargo regeneration of all five locks without dependency drift, a rebuilt
CLI producing every golden, and the dated changelog. It uploads a patch and a
receipt pinning the input source, tools and generated hashes. Inspect the official
artifact, review/apply its patch to the same source, commit it and qualify that
new revision normally. Preparation itself does not commit, tag or publish.

`## Unreleased` → `## X.Y.Z — YYYY-MM-DD`. The tag-time gates REQUIRE a
dated section matching the workspace version: mobile.yml's version gate
(shipped after 0.5.0 stale-notes) and, since crates, npm and PyPI used to
publish in parallel regardless of it, every publishing job itself —
`scripts/package-inspect.py versions --tag` checks the tag against every
publish surface and the CHANGELOG before the job touches a registry. A tag
without the section publishes nowhere.

## 3 · Pre-tag gates, locally first

Browser-loading changes also require the packed Vite/module-worker consumer:
`scripts/packed-wasm-browser.mjs ARCHIVE.tgz RECEIPT.json`. It installs the actual
tarball outside the source tree, checks SSR imports and declarations, builds its
worker/assets, and compares every non-timing report field between the automatic
loader and its `compatible` alias, which must load the same module. It requires
exactly one installed WASM whose bytes match `build-info.json`.
Supply `QRSCAN_NO_SIMD_BROWSER` for a verified runtime retaining V8's real disable
switch; the test asserts that SIMD is actually unavailable. `QRSCAN_TEST_FIREFOX=1`
adds Firefox coverage. `QRSCAN_INSTALL_BROWSERS=1` installs the lock-pinned test
browsers. The reusable `wasm-browser.yml` runs these checks on Windows and Linux
and is required before WASM publication. This is distinct from the reported
browser/OS metadata of any customer incident and from physical-device acceptance.

The build compiles one portable module with SIMD disabled and validates it with
SIMD forbidden after optimization, then writes `build-info.json` from those
bytes. `scripts/package-inspect.py wasm` refuses a second module, bytes or
compiled inputs that differ from that record, and code features outside the
loader baseline. Retain the module's byte hash, sizes, tool versions, feature
requirements and representative measured timings.
Do not replace a published archive at an existing version. Loader-only corrections
follow the same patch-version, lockfile, golden and publication policy above.

### Local development checks

Read `RUST_TOOLCHAIN` in `.github/workflows/ci.yml` and the manifest's
`rust-version` before selecting tools. The exact development/CI compiler and
the MSRV floor are separate checks. Inspect installed checker versions too:
the workflow's cargo-deny version and syntax are authoritative for CI parity.
An installed older checker result must retain that difference in its receipt.

The commands below select the current pin explicitly and keep lockfiles fixed.
They apply to the recorded source input; identify owned local changes as well
as HEAD when the candidate is not committed yet.

```bash
cargo +1.99.1 fmt --all --check
RUSTFLAGS="-D warnings" cargo +1.99.1 clippy --workspace --all-targets --all-features --locked
cargo +1.99.1 nextest run --workspace --locked && cargo +1.99.1 test --doc --workspace --locked
# the core with one engine, as a dependency without default features builds it
RUSTFLAGS="-D warnings" cargo +1.99.1 clippy -p qrcode-barcode-scanner --locked --no-default-features \
  --features engine-qr-grid,serde --lib
RUSTFLAGS="-D warnings" cargo +1.99.1 clippy -p qrcode-barcode-scanner --locked --no-default-features \
  --features engine-rxing,serde --lib
cargo +1.99.1 nextest run -p qrcode-barcode-scanner --locked --no-default-features \
  --features engine-qr-grid,serde --lib --test capabilities \
  -E 'binary(capabilities) | test(/^capabilities::/)'
cargo +1.99.1 nextest run -p qrcode-barcode-scanner --locked --no-default-features \
  --features engine-rxing,serde --test capabilities
python3 scripts/check-type-parity.py
cargo +1.95 check -p qrcode-barcode-scanner --all-features --locked   # MSRV
python3 scripts/check-publish-guards.py --self-test   # both workflow policies' own scenarios
python3 scripts/check-publish-guards.py               # the publishing-job policy (§ Publishing)
python3 scripts/check-publish-guards.py --toolchains  # one Rust toolchain (§ Toolchain)
python3 scripts/package-inspect.py selftest           # the archive inspector's own scenarios
python3 scripts/native-floor.py --self-test           # the native platform floor's own scenarios
python3 scripts/cli-release.py --self-test            # the CLI release commands' own scenarios
python3 scripts/packed-cli-consumer.py --self-test    # the CLI archive consumer's own scenarios
python3 scripts/wasm_provenance.py --self-test        # the WASM build record's own scenarios
```

Core/dependency changes can invalidate four graphs outside the workspace, even
when wrapper code is unchanged. Check every affected locked root before its
selected native/platform tests:

```bash
for manifest in \
  crates/qrcode-ai-scanner-py/Cargo.toml \
  crates/qrcode-ai-scanner-uniffi/Cargo.toml \
  bindings/flutter/rust/Cargo.toml \
  fuzz/Cargo.toml; do
  cargo +1.99.1 metadata --locked --format-version 1 --manifest-path "$manifest" || exit "$?"
done

cargo +1.99.1 test --locked --manifest-path crates/qrcode-ai-scanner-py/Cargo.toml
cargo +1.99.1 test --locked --manifest-path crates/qrcode-ai-scanner-uniffi/Cargo.toml
```

Use one manifest path per Cargo invocation. Locked metadata checks dependency
closure; it does not build or test a binding. Flutter needs its portable staged
package/FRB/platform gates. Fuzzing uses the separately pinned nightly and its
own bounded workflow. Missing relocated fixtures or skipped selected tests do
not establish binding acceptance.

For consumers created outside the checkout, pass the exact compiler through
`RUSTUP_TOOLCHAIN` (or wrap the complete consumer in `rustup run`). A checkout-local
override does not apply after the consumer changes into a temporary project.
Read each script's temporary-target behavior, reserve disk and retain logs/receipts;
the lane's `CARGO_TARGET_DIR` need not control the consumer's separate build.

## 4 · Push, then gate CI **per-workflow-latest** before tagging

Push the release commit and wait for CI. **Judge each workflow by its most
recent run on the commit, never by grepping the full run list**: pushes can
spawn duplicate runs, and an infra-flake first attempt reads as red beside
its green retry (the sccache flake nearly blocked — and then mis-gated —
0.7.0, 2026-07-08):

```bash
for wf in ci python flutter mobile; do
  gh run list --commit "$(git rev-parse HEAD)" --workflow=$wf --limit 1 \
    --json conclusion --jq '.[0].conclusion'
done   # four lines of "success", or no tag
```

The two publishing workflows, `crates-publish.yml` and `npm-publish.yml`,
run on no branch push and no pull request, so the loop above never sees
them: their own jobs — crates-publish's packaging, each `.crate` built from
its archive and read back; npm-publish's platform builds, tarball
inspections, the platform floor of every packed addon and `operand-proof`
(npm must read every `npm publish` operand as a file; both in § Publishing) —
first run on the tag, unless the owner dispatches them on the release
branch. A dispatch from a branch builds and inspects every archive, then
stops before the registry: it publishes nothing. Recommended, as the
owner's step before the tag (not part of the gate above): one successful
dispatch of each on the release branch.

```bash
gh workflow run crates-publish.yml --ref "$(git branch --show-current)"
gh workflow run npm-publish.yml --ref "$(git branch --show-current)"
```

`cli-archives.yml` (§ CLI archives) runs on pull requests and on pushes to
main that touch its inputs, never on a push to a release branch. On the
tag it attaches only what a run of that tag built and qualified, and a tag
never moves: a defect of the tagged commit that first shows on the tag keeps
the CLI archives off this version (§ 6). So, for the CLI, the owner's step
before the tag is two green runs on the exact commit to be tagged. Mode
`build`, which a push to main also runs, is every job but attach: the seven
builds, the set assembled and inspected, run from its archives in seven native
target rows, four glibc containers and two Alpine containers, then qualified. Mode
`fetch-rehearsal`, a dispatch only, takes the anonymous download path of the
public check (§ 7) on the seven target rows, against an asset this repository
already publishes.

```bash
gh workflow run cli-archives.yml --ref "$(git branch --show-current)" -f mode=build
gh workflow run cli-archives.yml --ref "$(git branch --show-current)" -f mode=fetch-rehearsal
gh run list --commit "$(git rev-parse HEAD)" --workflow=cli-archives \
  --json databaseId,event,status,conclusion   # build and rehearsal: completed, success
```

## 5 · Create the draft release, then tag + push the tag

The owner creates the version's one GitHub release, as an empty draft that
targets the full commit the tag will name, before pushing the tag. No
workflow creates, edits, publishes or deletes a release:
`scripts/check-publish-guards.py` refuses that in every publishing job
(§ Publishing). On the tag, `cli-archives › attach` and `mobile › ios-release`
only upload their own assets into this draft. Each refuses, uploading
nothing, when no release carries the tag, when more than one does, when the
release targets another commit, or when a published release lacks its assets
(§ 6). A draft does not create its tag: the tag push below starts the tag
runs, and the owner publishes once, at the end (§ 7).

```bash
SHA="$(git rev-parse 'HEAD^{commit}')"     # the full commit the tag will name
git ls-remote --tags origin 'refs/tags/vX.Y.Z*'                 # prints nothing
gh release list --limit 1000 --json tagName,isDraft \
  --jq '.[] | select(.tagName == "vX.Y.Z")'                     # prints nothing
python3 scripts/cli-release.py notes --version X.Y.Z > notes.md &&
  gh release create vX.Y.Z --draft --target "$SHA" --title vX.Y.Z --notes-file notes.md
gh release view vX.Y.Z --json isDraft,targetCommitish           # true, and $SHA
git tag -a vX.Y.Z "$SHA"          # annotated: headline + expected-red note
git push origin vX.Y.Z
git ls-remote origin 'refs/tags/vX.Y.Z' 'refs/tags/vX.Y.Z^{}'   # the ^{} line is $SHA
```

Before the draft is published, put the text a user needs above the generated notes and give the release a
title in plain words: [`distribution/releases/notes-template.md`](distribution/releases/notes-template.md).
`gh release edit vX.Y.Z --title "X.Y.Z: ..." --notes-file notes.md` changes both, before or after the
publication; no program reads them.

`--target "$SHA"` is required: without it GitHub records the default branch as
the release's target, and both lanes refuse a release that does not target the
tagged commit. `cli-release.py notes` prints the version's dated CHANGELOG
section (§ 2), then the statement on the prebuilt archives: their targets, what
SHA256SUMS proves, and that the binaries are not code-signed or notarized. When
the iOS lane ships on this version, `bindings/swift/release.sh` (run as
§ Toolchain says) prints these same steps, with its own uploads into the draft
before the tag push. Its pin commit is the commit the tag names, so it comes
before the gates of § 4.

The CLI assets carry the corresponding source,
`qrcode-barcode-scanner-cli-X.Y.Z-source.tar.gz`, a `git archive` of the tagged
commit without the pictures of the documentation and of the store listings
(`SOURCE_ASSET` and `SOURCE_PATHS` in `scripts/cli-release.py`): with them it weighed
322 MB in December 2026, and every package that builds from source downloads it. A published
release takes no later asset, so that choice, and the `LICENSING.md` wording that describes
it, are settled before the tag, never after.

## 6 · What fires, and what to expect (state: 2026-11-02)

Every publish leg is **idempotent** (skips versions already on the
registry) and **tag-only** (§ Publishing): a run on anything but a
`refs/tags/v*` ref builds and inspects, never publishes. If a leg dies on a
transient failure, re-run its failed jobs (`gh run rerun <run-id> --failed`)
or dispatch the workflow ON THE TAG (`gh workflow run <name> --ref vX.Y.Z`):
the tag's own commit and workflow file run again, nothing double-publishes,
and a publishing job waits for one of the same workflow and tag still
running (one concurrency group per workflow and tag). pub.dev is the
exception: it accepts only a pushed tag, so flutter › publish re-runs as
failed jobs only. npm-publish › publish-native uploads each platform package
missing at this version and the main package only once every one it pins
resolves on the registry: a re-run uploads exactly what is still missing,
and a version npm calls "previously published" (a probe that still answered
404 after an earlier upload) counts as live. npm can take several minutes to
serve a version it accepted (staged processing: 3.5 minutes for one platform
package on 22 November 2026), so every npm publish job reads each upload
back for up to 15 minutes, and publish-native uploads the other platform
packages meanwhile; a re-run skips the packages already served.
crates-publish compares each
upload with the archive it inspected; a difference stops the job before the
next crate, with that crate live (yank it if it must not stay). python ›
release stops before uploading anything when a file PyPI already serves
differs from the inspected one, so a partial PyPI upload is completed by
re-running the failed jobs, which reuse the inspected wheels; a dispatch
rebuilds them, and completes it only if every rebuilt file is byte-identical.
A defect in the workflow itself can no longer be fixed on main and
re-dispatched from main (that is how 0.9.0's Node packages came to be built
from post-tag commit 9f8bbcf, 2026-07-20): fix it on main and cut the next
patch tag. And the release tooling itself is **pinned exact** (§ Toolchain):
the v0.9.0 train lost its first two npm-publish runs to an unpinned caret
resolving a new CLI whose host validation rejected `--use-napi-cross`
outside Linux-gnu (2026-07-20) — a toolchain must never move under a tag.

The two GitHub release lanes upload into the owner's draft (§ 5), each only
its own assets, and never replace one: `cli-archives › attach` the CLI assets
still missing from the draft (the archives, then the source archive, then
SHA256SUMS), read back afterwards; `mobile › ios-release` the xcframework zip
and `checksum.txt`. A re-run of the failed jobs reuses the run's artifacts, so
it completes a draft that holds part of that run's own CLI assets. GitHub
re-runs a run only within 30 days of its start; the artifacts are kept 90
days, or less under a lower repository retention limit. A refusal uploads
nothing and names the state; the owner's step depends on it:

- **No release carries the tag** (the draft was not created first): create it
  as § 5 says, `--target "$SHA"` included, then re-run the failed jobs.
- **More than one release carries it:** delete the extra drafts until one
  release remains, then re-run. A published release is never deleted (last
  case below).
- **The draft targets another commit:** set its target to the commit the tag
  names (`gh release edit vX.Y.Z --target "$SHA"`, or delete the draft and
  create it again as § 5 says), then re-run.
- **The draft holds CLI assets that are not this run's set** (a half-done
  upload, other bytes from another run, an unexpected
  `qrcode-barcode-scanner-cli-*` name, or SHA256SUMS ahead of a missing asset):
  delete the draft's `qrcode-barcode-scanner-cli-*` assets (`gh release
  delete-asset vX.Y.Z <name>`: a draft stays modifiable, and no workflow
  deletes), then dispatch mode `build` on the tag (`gh workflow run
  cli-archives.yml --ref vX.Y.Z -f mode=build`). That run builds, judges and
  attaches a new set. After the 30 days, this is also the way to complete a
  draft.
- **The iOS draft states** that ios-release names (`checksum.txt` without the
  zip, a zip that is not the archive `Package.swift` pins): correct the draft
  as its message says, then re-run.
- **A published release without its full set:** a published release is never
  completed in place. Ship the next patch version, whose draft takes its
  assets before its publication; the defective release's notes point to it.

| Leg | Expectation |
|---|---|
| crates-publish · npm-publish · python | green; registries live in ~10-15 min — once the one-time setup is done (§ Publishing). Before it, crates-publish and npm-publish stop at authentication; with only some npm trusted publishers configured, the configured platform packages go up and the main package does not, until a re-run after the rest are configured. On the first version under a new name (0.11.0), crates-publish and npm-publish upload nothing: the owner uploads that run's inspected artifacts (§ Publishing, First publication of a new name), and the jobs, approved or re-run, compare the live versions; python publishes through the pending publisher of owner step 5 |
| cli-archives › build to qualified | green, judging the tag's own bytes (§ CLI archives) |
| cli-archives › attach | green once the owner's draft exists: the missing CLI assets uploaded, SHA256SUMS last, then read back; its summary gives the SHA256SUMS sha256 and this run's id, the `qualified_run` of the public check (§ 7). Red, with nothing uploaded, in the states above |
| mobile › test + android | green (JitPack chain proven since v0.6.0) |
| mobile › ios | **expected red** at the dev-mode guard until the one-time Xcode leg (`bindings/swift/release.sh`) runs; `ios-release` is then skipped. After that leg, `ios-release` finds the zip release.sh uploaded to the owner's draft, leaves it and checks it against the `Package.swift` pin; it never creates or publishes a release |
| flutter › publish to pub.dev | **expected red** until the one-time manual first publish and owner step 6; the staged package must first pass real pub validation and native Android/iOS consumer builds |
| flutter-precompiled › release + collect | green: the seven unsigned binaries in `flutter-precompiled-unsigned`, for the owner's `publish` (§ Flutter precompiled binaries). Skipped, with a notice, when the tag ships no `rust/cargokit.yaml` |
| JitPack | builds on demand — trigger with a GET on the artifact URL |

## 7 · The steps no pipeline does

- **Publish the draft of § 5, once**, when attach's readback is green, the
  iOS lane's check too if it ships on this version, and no run of the tagged
  commit is queued or in progress:

  ```bash
  gh run list --commit "$SHA" --limit 100 --json name,status,conclusion   # $SHA of § 5: all completed
  gh release edit vX.Y.Z --draft=false --verify-tag
  ```

  `--verify-tag` stops when the remote tag is missing, so publication never
  creates a tag. A published release takes no further asset (§ 6): what is
  not on the draft by then stays off this version.
- **Then the public check of the CLI archives**, with the run id and the
  SHA256SUMS sha256 that attach's summary gives, while that run's artifacts
  are kept (§ 6):

  ```bash
  gh workflow run cli-archives.yml --ref main -f mode=public-download \
    -f tag=vX.Y.Z -f qualified_run=<attach run id> -f sums_sha256=<SHA256SUMS sha256>
  ```

  It anchors on that run's `cli-qualification` artifact, read by run id
  (release notes stay editable and are never an input; `sums_sha256` is an
  optional cross-check), downloads every CLI asset anonymously and runs the
  consumer again on the five hosts and in the four containers. It builds and
  uploads nothing, so it can run from main (`--ref vX.Y.Z` works too), which
  is the way around a defect in the tag's own download code. Claim the
  archives publicly available only once it passes: attach's authenticated
  readback and this anonymous check are separate receipts, as for OCI
  (§ Docker publishing). Record both run ids, the tag, the commit, the
  SHA256SUMS sha256 and the asset URLs in the owner's publication checklist;
  `README.md` and `distribution/README.md` list the archives only after that
  record.
- **Immutable releases stay off** (owner step 8): run the public check
  without `expect_immutable`, and claim no release attestation.
- Verify registries: `npm view @qrcode-ai-com/qrcode-barcode-scanner-wasm
  version` from 0.11.0 on (`npm view @supernovae-st/qrcode-ai-scanner-wasm
  version` for 0.10.x; this is the builder's bump signal) + crates.io
  (`qrcode-barcode-scanner`) + PyPI (`qrcode-barcode-scanner`).
- **Then write the release manifest, once** (§ Release manifest): the tag,
  its commit and the hash of every public file, read from the public
  addresses. It needs the published release and the three registries live.
- Downstream: the landing/app pins a caret 0.x range — **the caret freezes
  the minor** (`^0.7.0` never takes 0.8.0); minor bumps need a manual edit
  in the consumer. A consumer of a former name never reaches 0.11.0 through
  any range: it switches to the new package name by hand.

## Publishing — tag-only, trusted, one environment per registry

Engine and language packages publish only from a `refs/tags/v*` ref. Every other run — a `workflow_dispatch`
from a branch included — stops before the registry: crates-publish,
npm-publish and python build their artifacts and read them back
(`scripts/package-inspect.py`), mobile and flutter build theirs, and
cli-archives builds, inspects, runs and qualifies its archives
(§ CLI archives). The engine's GitHub release has two upload lanes,
cli-archives › attach and mobile › ios-release: each uploads with the
workflow's own token into the draft the owner created (§ 5), and no job
creates, edits, publishes or deletes a release. Each
publishing job is its own job, guarded by `if: startsWith(github.ref,
'refs/tags/v')`, needing the job that inspects what it uploads, holding the
only write-capable permission in its workflow, naming a GitHub environment
and running the versions gate first.

`scripts/check-publish-guards.py` (ci › lint) holds the workflows to these
rules, and to the ones below. It is a static lint over the files in
.github/workflows of the revision under test: it reads their YAML and
matches the commands of every `run:` script, so it fails a change that drops
a rule in a form it can read. It does not see what a script or a tool a step
calls goes on to do, the workflows of another branch or tag, or a repository
setting. The environments' deployment rules and the tag ruleset (owner
steps 0 and 1) backstop what it misses.

**What that guarantees, and what it does not.** The `if:` guards prevent
accidental publishing by this revision of the workflows; they are not the
security boundary. A workflow file is code on a ref: `workflow_dispatch` runs
the file of the ref it is given, and anyone who can push a branch can push a
copy without the guard. The crates.io, npm and PyPI trusted publishers match
the repository, the workflow file name and the environment, not the ref
(pub.dev alone also checks the pushed tag). The security boundary is the
environments' deployment policy (`v*` tags only) together with the tag
ruleset (who may create a `v*` tag): owner steps 0 and 1 below. And "no
branch dispatch can publish" holds only for revisions that contain this
change: every branch and tag cut before it (v0.1.0 to v0.9.0 included) still
carries the old jobs, which publish on any dispatch with the long-lived
repository tokens — hence step 0, at merge.

| Workflow › job | Environment | Credential | What it uploads |
|---|---|---|---|
| crates-publish › publish | `crates-io` | crates.io trusted publishing: `rust-lang/crates-io-auth-action` trades the OIDC token for a 30-minute crates.io token | the three crates in dependency order (`qrcode-ai-gs1`, `qrcode-barcode-scanner`, `qrcode-barcode-scanner-cli`), packed (`cargo package --locked --no-verify`) and inspected in the job before the token is minted; each upload compared with its inspected archive, byte for byte |
| npm-publish › publish-native · publish-wasm | `npm` | npm trusted publishing (npm CLI ≥ 11.5.1 on Node 24), provenance attested automatically; a version the owner uploads by hand (the first under a new name) carries no npm provenance | the very tarballs pack-native and build-wasm packed and inspected, read back again in the job and uploaded unchanged with `npm publish <tarball> --ignore-scripts`; each `npm publish` first checks that its operand is an absolute path to a regular `.tgz` file whose path and sha256 the in-job re-inspection recorded, and stops the job otherwise; after every upload, and for a version already live, the registry's `dist.integrity` must be that tarball's sha512 |
| python › release | `release` | PyPI trusted publishing: a pending publisher on the new project `qrcode-barcode-scanner` (owner step 5); the 0.9.0 files of the former project `qrcode-ai-scanner` carry PEP 740 attestations | `dist/`, read back in the job: exactly one wheel per row of the wheels matrix and the sdist; before the upload, every file PyPI already serves at the version must be the one read back (sha256), and PyPI may serve no other file there, so `skip-existing` (which goes by file name) skips only proven copies |
| flutter › publish | `pub` | pub.dev automated publishing; a pushed tag only (pub.dev accepts no other trigger) | the portable archive created once by the unprivileged stage job and consumed by host/native checks; extracted outside the checkout, re-inspected with `package-inspect.py flutter --package-root … --strict --release-set --record …`, with file hashes checked immediately before publishing (dormant pending owner step 6) |
| ruby › publish | `rubygems` | RubyGems trusted publishing: `rubygems/configure-rubygems-credentials` trades the OIDC token for a short-lived token scoped to the gem; a pending publisher creates the gem on its first push ([bindings/ruby/LISTING.md](bindings/ruby/LISTING.md)) | the five platform gems the pack job built and inspected (`ruby-gems`), checked again against that receipt in the job; only those rubygems.org does not hold are pushed with `gem push`, and one it holds must be the same file |
| mobile › ios-release | `release` | the workflow's own `GITHUB_TOKEN`, `contents: write` | the CI-built xcframework zip and its `checksum.txt`, only into the owner's draft (the one release of the tag, targeting the tagged commit), only where no zip is, and only when its sha256 is the one Package.swift pins, compared before any upload; an attached zip is verified against that pin, never replaced; it never creates, edits or publishes a release |
| cli-archives › attach | `release` | the workflow's own `GITHUB_TOKEN`, `contents: write`, held by four fixed `gh` steps only | the CLI assets assemble wrote once (`cli-release-set`), re-inspected in the job against the SHA256SUMS sha256 every consumer judged, only into the owner's draft targeting the tagged commit: the missing ones, archives, then source, then SHA256SUMS, each file found in the re-inspection record before its upload, then read back; a draft holding other CLI bytes, or a published release lacking any, is refused with nothing uploaded |

No registry token is read by any workflow. A token (or a person) is still
required only where a registry has no OIDC path: the first version of a NEW
crate on crates.io, the first version of a NEW npm package (a new napi
target, say — or `npm stage publish`), and pub.dev's first upload, which
must be a user's. 0.11.0 is the first version under every package's new
name, and the GS1 crate `qrcode-ai-gs1` has its own first version:
[First publication of a new name](#first-publication-of-a-new-name),
after the owner steps, says how those first versions go up.

**Lanes that need a stored token do not live here.** The owner decided on
11 November 2026 where they run. A destination that can only be updated with a
long-lived token, such as an image mirror or a store with no OIDC path, gets
its publishing job in the satellite repository
`qrcode-ai-com/qrcode-barcode-scanner-distribution`, never in this one. That
repository is created with its first lane. Each registry gets its own
protected environment there, holding only that registry's token, and its
deployment rule and tag rule are set before the token is added. A lane whose
registry supports OIDC stays in this repository, under the rules above. The
first version under a new name remains the owner's upload.

**Packaging releases.** Extras that repack a published version without
changing its source are attached to releases of their own:
`linux-packages-vX.Y.Z` (Debian packages), `rpm-packages-vX.Y.Z` (Fedora
RPMs) and `appimage-vX.Y.Z` (the AppImage). The `vX.Y.Z` release, its tag and
its files stay as published. No workflow creates these releases: the owner
creates each one, or gives an explicit go for it, from files a workflow built
and judged, and it is never marked as the latest release. Since 11 November
2026 the tag ruleset of distribution tags covers these three patterns and
`demos-v*`, the tags the hosted examples open, next to `oci-v*` and
`agents-v*`: only the owner creates, moves or deletes such a tag.
`mcpb-vX.Y.Z` (the MCP Bundle, numbered after the MCP server it holds) follows
the same rule; adding `mcpb-v*` to that ruleset is an owner step of
[MCP Bundle](#mcp-bundle). So do `napari-vX.Y.Z` and `jupyterlab-vX.Y.Z`, the
PyPI releases of the napari plugin and the JupyterLab extension: adding
`napari-v*` and `jupyterlab-v*` is an owner step of
[Python plugin packages](#python-plugin-packages). The ruleset also covers
`automation-v*`, the tag that publishes the n8n, Node-RED and Activepieces
packages ([Automation packages on npm](#automation-packages-on-npm)), `jsr-v*`, the tag that
publishes [the JSR package](#the-jsr-package), and `gem-v*`, the tag that publishes
[the Ruby gem](#ruby--rubygems).

**What npm reads as the operand.** npm reads a relative path with one slash
(`npm-wasm/<file>.tgz`) as the GitHub repository of that name, not as a
file: npm-package-arg looks for a hosted-git shorthand before a file. So the
npm jobs spell every tarball path from `"$PWD"`, the same way in the
re-inspection record and in the operand, and `npm-publish › operand-proof`,
which both publishing jobs need, lays the files out as they do, expands every
operand exactly as they spell it and parses each with the npm-package-arg of
the npm they publish with (the same setup-node pin, Node 24): each must be a
file. It only parses (no registry call, no token, no cache). npm-publish.yml
runs on no pull request, so the proof runs on every branch dispatch and on
the tag, where its failure stops the run before a publishing job can ask for
an OIDC token; a dispatch of npm-publish.yml on the release branch before
tagging builds, inspects and parses everything without publishing, and is the
owner's call. On a pull request, ci › lint holds the spellings themselves
(absolute and identical in the operand, the record and the proof).

**What a native addon may need.** The main package admits Node 18
(`engines.node >= 18`), so no addon may need more from the system than Node
18 does on its platform (nodejs/node v18.x BUILDING.md): glibc 2.28 on
linux-x64-gnu and linux-arm64-gnu, musl on linux-x64-musl, macOS 10.15 on
x64 and 11 on arm64, and on Windows no Visual C++ runtime DLL, which node.exe
does not import (the addon links the C runtime statically:
`crates/qrcode-ai-scanner-node/.cargo/config.toml`). Every library it loads
must belong to the operating system.
`scripts/native-floor.py --policy node --complete` reads each packed addon's
own bytes (ELF needed libraries and symbol versions, Mach-O load commands
and minimum OS, PE imports and delay imports) and requires each of the six
release targets exactly once: pack-native runs it on every run, a branch
dispatch included, and publish-native again before its first upload. A
refusal names the addon and what it needs. The consumer jobs cannot stand in
for it: GitHub's Windows runners carry the Visual C++ Redistributable.
ci › packaging runs its self-test on every pull request.

**What a publishing job may run.** A job holding `id-token: write` exposes
the OIDC token request to every one of its steps, and ios-release and
cli-archives › attach hold `contents: write`. In these privileged jobs (the policy
check reads each point):
- every action by commit SHA, first-party actions included, and no local
  action; container and service images by digest; the checkout keeps no
  credential (`persist-credentials: false`); scripts run in bash and
  interpolate no `${{ }}` expression;
- Rust through rustup at `RUST_TOOLCHAIN`, an exact x.y.z resolved step >
  job > workflow and never set in a script; pnpm, Flutter, Dart and every
  other setup action or installer tool at an exact version;
- nothing installed or fetched on demand: no npm/pnpm/yarn install, exec or
  dlx, no pip, uv tool, cargo install or binstall, pub global or dart run;
  the crates go up with `cargo publish --locked --no-verify` (no build
  script runs), and the npm packages with `npm publish <absolute tarball
  path> --ignore-scripts` (no lifecycle script runs, nothing is repacked);
- `actions/setup-node` and `actions/setup-python` are the one relaxation:
  pinned by SHA, on a release line (Node 24) or an exact version, never
  `lts/*`, `latest`, `current` or a range. Security point releases of the line
  arrive without a repository change, and the action and its version manifest
  are first-party; a step after the setup prints the resolved versions before
  anything is uploaded, and for npm asserts npm ≥ 11.5.1;
- no cache, on a tag or not: what comes back from a cache was written by another
  run. A setup action that caches by default is told not to, as
  `dart-lang/setup-dart` is in flutter › publish (`cache: false`: since 1.9.0 it
  restores the Dart SDK unless told not to);
- no secret: no workflow references the `secrets` context at all;
- one publish per workflow and tag at a time (the concurrency group
  `publish-<workflow>-<ref>`, never cancelling);
- no release created, edited, published or deleted, and no asset replaced:
  no `gh release create`, `edit`, `delete` or `delete-asset`, no `gh release
  upload --clobber`, no `gh api` call naming a release, nothing naming the
  GitHub API, no release action. The owner creates the one draft before the
  tag and publishes it once (§ 5, § 7);
- no exception. flutter › publish names exact Flutter and Dart SDKs and
  resolves only the tracked lockfiles of the staged candidate (`flutter pub
  get --enforce-lockfile`): `bindings/flutter/pubspec.lock` and the example
  app's, which the same command resolves. pub does not publish the package's
  lockfile, and the inspection fails if it is rewritten or listed. To move
  to another Flutter SDK, change it in every job of flutter.yml and in
  flutter-qualification.yml, set the publish job's Dart SDK to the one it
  bundles, then run `flutter pub get` in `bindings/flutter` with that SDK
  and commit both reviewed lockfiles. One leg keeps its own SDK:
  flutter.yml › build-android (flutter-3.50) builds a new app from the
  template of Flutter 3.50.1, the first stable line that requires AGP 9 and
  Gradle 9, beside the example's AGP 8 build. It publishes nothing and
  resolves no tracked lockfile. Moving the pinned SDK to 3.50 or later also
  moves the example to AGP 9, because Flutter 3.50 refuses AGP 8: keep one
  Android leg on an older Flutter and AGP 8 for as long as the pubspec's
  Flutter floor admits apps on AGP 8.

The jobs whose outputs the publishing jobs upload (build-native,
pack-native, build-wasm, wheels, sdist, ios, and cli-archives' build and
assemble) pin their third-party actions by commit and restore no cache on a
tag: rust-cache and sccache run on other refs only, setup-node caches nothing
(`package-manager-cache: false`), and build-native's musl row and the CLI's
two GNU builds install Zig 0.14.1 from ziglang.org in a run step,
checked against the sha256 its download index publishes, with an empty global
cache under `RUNNER_TEMP` (mlugg/setup-zig restored its Zig tarball from the
Actions cache under a fixed key on every ref, a hit skipping the signature
check). `scripts/check-publish-guards.py` holds every job whose artifacts a
publishing job downloads, then theirs, to this. They are not privileged. The
inspections read file sets, texts and what the compiled binaries require:
each native addon's and each `qrscan` executable's libraries, symbol versions
and minimum OS (`scripts/native-floor.py`, above; `--policy cli` for the
executables) and the WASM module's code features
(`scripts/wasm_provenance.py`). None of them can tell a tampered binary from
a sound one (accepted residuals, below).

The iOS xcframework zip carries the root `LICENSE` and `LICENSING.md`, and the
engine's `LICENSE-APACHE-2.0`, `THIRD-PARTY.md` and GS1 `NOTICE`, inside
`QrcodeAiScannerFFI.xcframework/`, preserving the single binary artifact at
the archive root (the engine is `MIT AND Apache-2.0 AND ISC`). Inspect these files in the
actual archive before distribution; this packaging step does not establish
remote SwiftPM consumer readiness.

**Named exception** to "only a tag publishes":
- JitPack builds the Android AAR from any ref on demand, a branch snapshot
  included, outside Actions (jitpack.yml: Rust 1.95.0, locked Cargo builds): neither
  the tag guard nor the inspection applies to it.
- `pages.yml › deploy` publishes the browser example `examples/web-vite` on
  GitHub Pages from `main`: no registry, no release. It holds `pages: write`
  and `id-token: write` in one pinned `actions/deploy-pages` step, with no
  checkout, in the `github-pages` environment (keep its deployment rule at
  `main`); `verify` then scans through the page at its public address.
  `scripts/check-publish-guards.py` holds the workflow to that shape.

**Accepted residuals**, each with its reason:
- `pypa/gh-action-pypi-publish` is pinned by commit, but at run time it pulls
  its container image `ghcr.io/pypa/gh-action-pypi-publish:<ref>` by tag, not
  by digest (create-docker-action.py at the pinned commit), inside the job
  holding the OIDC token. pypa controls both the commit and the image; the
  alternative, a hash-locked twine after an explicit OIDC exchange, would
  replace the action PyPI documents.
- The Node build (build-native, pack-native, ci › node-smoke) runs `pnpm
  install` without a lockfile: `@napi-rs/cli` is pinned exact, its own
  dependencies float. Committing a pnpm lockfile needs an install to
  generate it; it is the next step for the package's owner, after which
  these installs take `--frozen-lockfile`.
- The packed binaries (.node, .so, .pyd, .a, .wasm and the `qrscan`
  executables) are built by those non-privileged jobs from the tag's
  checkout; no inspection can tell a tampered binary from a sound one, so
  their pinned actions and tools (Zig and binaryen by sha256) and the absence
  of caches on a tag are what holds there.
- Three of the six wheels build in containers that PyO3/maturin-action, at
  its pinned commit, pulls by a mutable tag at run time (its default image
  for the row): x86_64 manylinux `quay.io/pypa/manylinux2014_x86_64:latest`,
  aarch64 manylinux `ghcr.io/rust-cross/manylinux2014-cross:aarch64` and
  x86_64 musllinux `ghcr.io/rust-cross/rust-musl-cross:x86_64-musl`, the last
  two from the rust-cross organization, a third party. Their toolchains and
  libc go into the shipped `.so`, which no inspection can judge. The action
  supports a digest: its `container` input takes a full image reference and
  hands it unchanged to `docker pull` and `docker run`, so each row can name
  `image@sha256:…`. That is a python.yml change, with digests to resolve and
  to refresh, left to its owner; until then these jobs, which hold no token,
  build on whatever the tags point to.
- The CLI build jobs run on the fixed runner labels `ubuntu-24.04`,
  `macos-15` and `windows-2025` (npm's build-native takes the floating
  `macos-latest` and `windows-latest`). GitHub updates these images weekly,
  so the image, Xcode, SDK and MSVC versions are recorded in each archive's
  `build-info.json`, not pinned.
- A job that only tries a finished file on an Apple Silicon Mac asks for
  `macos-latest`, and a job that builds a published file keeps the label it
  names. GitHub refuses many macOS jobs for want of a machine: on 23 and 24
  December 2026, 32 % of the jobs that asked for `macos-latest`, 42 % for
  `macos-15` and 55 % for `macos-26`. Rerun the failed jobs of the same run.
  Intel Macs are `macos-15-intel`, 2 jobs of 81.
- The `qrscan` binaries are not code-signed or notarized: there is no Apple
  Developer ID or Windows code-signing certificate to sign with. The macOS
  arm64 binary carries only the linker's ad-hoc signature, which names no
  developer. SHA256SUMS is an asset of the same release, so it detects a
  damaged download, not a substituted release. No workflow attestation is
  produced, since a `gh release` job holds `contents: write` alone, never
  `attestations: write` or `id-token: write`; nor is a GPG or minisign
  signature (no signing key is held for it) or an SBOM. The release notes and
  each archive's README say what applies to the user.
- The release lanes upload with the job token, which no trusted publisher
  binds to an environment: a repository writer can author a workflow, on any
  branch, that holds `contents: write` and writes releases. The `release`
  environment and the tag ruleset bind this revision's jobs; repository write
  access stays part of the release boundary, as for GHCR (§ Docker publishing).

**Owner steps, in this order** (repository and registry settings; no workflow
performs them):

0. **At merge, at once, all of it.**
   - Revoke `CARGO_REGISTRY_TOKEN` at crates.io (Account Settings › API
     Tokens) and `NPM_TOKEN` at npmjs.com (Access Tokens), then delete both
     repository secrets (Settings › Secrets and variables › Actions): nothing
     at this revision reads them, while every older ref's crates and npm jobs
     publish with them on any dispatch.
   - Look for the same two names at the organization that owns the
     repository and in every environment (`gh secret list --org qrcode-ai-com`,
     `gh secret list --env <name>` for each environment): once the repository
     secret is gone, an older workflow's `secrets.NPM_TOKEN` resolves to an
     organization or environment secret of that name. Revoke and delete any
     found. Since the transfer, no `supernovae-st` organization secret
     reaches this repository; revoke any copy of the two tokens kept there
     all the same.
   - Add the tag rule `v*` to the existing `release` environment (Settings ›
     Environments › release › Deployment branches and tags › Selected
     branches and tags): it also gates the pre-change python.yml, which
     publishes to PyPI on any dispatch from an older ref.
   - **Tag ruleset.** Settings › Rules › Rulesets › New tag ruleset: target
     `refs/tags/v*`, restrict creations, updates and deletions, with the
     release maintainers alone on the bypass list. Until it exists, anyone
     with write access can create a `v*` tag on any commit, a modified
     python.yml included, and the `release` environment admits it.
   - Retire the stale remote branches: every branch cut before this change
     carries the old publishing jobs (python › release on any dispatch, the
     crates and npm jobs reading the tokens, mobile › ios with `contents:
     write` on any dispatch). List them (`git ls-remote --heads origin`, then
     `git show origin/<branch>:.github/workflows/npm-publish.yml`) and delete
     or archive each one not needed. The tags v0.1.0 to v0.9.0 stay: their
     versions are live. Once the tokens are gone, their crates and npm jobs
     fail at authentication, but two of their jobs need no token: python ›
     release (v0.5.0 to v0.9.0) publishes to PyPI through OIDC in the
     `release` environment on any dispatch of the tag, and the `v*` rule
     admits those tags (PyPI matches the workflow file and the environment,
     not the ref); mobile › ios (v0.5.0 to v0.9.0) creates the tag's GitHub
     release with the workflow's own token when it is missing, and attaches
     its zip when no asset is there. For PyPI the owner's option is step 4:
     required reviewers on `release`, so that every run on it, an old tag's
     included, waits for an approval.
1. **Environments, before steps 2 and 3.** `crates-io`, `npm`, `release` and
   `pub`, each limited to the tag rule `v*` (`release` has it since step 0;
   create the other three). Mandatory before any trusted publisher is
   registered: a referenced environment that does not exist is created on
   first use WITHOUT protection rules, and a publisher bound to an
   unprotected environment accepts a run from any branch. The old `pub.dev`
   environment is no longer referenced and has no protection: it is not to be
   used, so delete it.
2. crates.io, for the new crates `qrcode-barcode-scanner`,
   `qrcode-barcode-scanner-cli` and `qrcode-ai-gs1`, each once
   its first version is uploaded
   ([First publication of a new name](#first-publication-of-a-new-name)):
   Settings › Trusted Publishing › add GitHub: owner `qrcode-ai-com`,
   repository `qrcode-barcode-scanner-rust`, workflow `crates-publish.yml`,
   environment `crates-io`; then restrict the crate to trusted publishing,
   revoke the API token that made the first upload, and read all three back
   in the crate's settings. The 0.10.x crates `qrcode-ai-scanner` and
   `qrcode-ai-scanner-cli` keep the binding recorded for them (`supernovae-st`
   / `qrcode-ai-scanner`) and are never re-bound.
3. npmjs.com, for each of the eight new packages —
   `@qrcode-ai-com/qrcode-barcode-scanner`, `-darwin-arm64`, `-darwin-x64`,
   `-linux-x64-gnu`, `-linux-arm64-gnu`, `-linux-x64-musl`,
   `-win32-x64-msvc` and `-wasm` — once its first version exists
   ([First publication of a new name](#first-publication-of-a-new-name)):
   Settings › Publishing access › *Require two-factor authentication and
   disallow tokens* (it does not block trusted publishing); then Settings ›
   Trusted Publisher › GitHub Actions: organization or user `qrcode-ai-com`,
   repository `qrcode-barcode-scanner-rust`, workflow `npm-publish.yml`,
   environment `npm`, with `npm publish` allowed and not only staged
   publishing. Create each publisher at most two days before the tag run that
   first publishes through it: npm drops a new configuration that has not
   completed a publish within two days. The packages released up to 0.10.1
   under `@supernovae-st` keep the binding recorded for them (0.10.x:
   `supernovae-st` / `qrcode-ai-scanner`) and are never re-bound.
4. **Recommended: required reviewers** on `crates-io`, `npm` and `release`
   (Settings › Environments › each one › Required reviewers: up to six people
   or teams, one approval lets the job run; with *Prevent self-review* where
   staffing allows), so every publish waits for a second person. On `release`
   it also holds the pre-change python.yml of the tags v0.5.0 to v0.9.0,
   which no token revocation stops (step 0), and the two release lanes
   (mobile › ios-release, cli-archives › attach), whose uploads into the draft
   then wait for that approval too.
5. PyPI: add a pending trusted publisher for the new project
   `qrcode-barcode-scanner` in the account's Publishing settings: owner
   `qrcode-ai-com`, repository `qrcode-barcode-scanner-rust`, workflow
   `python.yml`, environment `release`. The project is created by the first
   upload through it, and a pending publisher reserves nothing: check that the
   name is still free just before the tag. The publisher of the former
   project `qrcode-ai-scanner` (0.9.0: owner `supernovae-st`, repository
   `qrcode-ai-scanner`) stays as recorded and is never re-bound.
6. pub.dev, only if the Flutter package ships in the release, under the name
   `qr_barcode_scanner`. Its first upload is a user's, made only from the
   `flutter-stage` artifact of an owner-authorized `flutter.yml` run on the
   tag whose `test`, `build-android`, `swift-package` and `build-ios` jobs
   passed, with the Swift package of that run added to it (§ Flutter package,
   The Swift package for iOS) and re-inspected first with
   `scripts/package-inspect.py flutter --package-root … --strict --release-set
   --swift-package`. The package then moves to the verified publisher
   `qrcode-ai.com`; that transfer cannot be undone. The publish job is ready
   for its trusted publisher: its Flutter and Dart SDKs are exact versions,
   its `flutter pub get` enforces the tracked pubspec.lock, and
   scripts/check-publish-guards.py excepts no job. Then Admin › Automated
   publishing › enable GitHub Actions: repository
   `qrcode-ai-com/qrcode-barcode-scanner-rust`, tag pattern `v{{version}}`,
   require environment `pub`. GitHub's OIDC token names the repository by its
   current name, so check before the next tag that the setting no longer
   names the former `qrcode-ai-com/qrcode-barcode-scanner`.
   The `flutter-stage` artifact is the archive `scripts/stage-flutter-package.py`
   builds from the tagged commit; never publish `bindings/flutter` directly.
   The stage vendors that candidate's normalized Cargo archive, verifies its
   source/version/LICENSE identity, preserves the binding lockfile, and adds
   the bundled-core digest to the staged manifest to invalidate cargokit's
   cache on core-only edits. Its receipt records source, content and archive
   hashes. Inspect that same root and run the native example builds before
   claiming readiness; source-only checks are insufficient. The
   staging and inspection commands are under § Flutter package — from a
   candidate checkout.
   When the package ships `rust/cargokit.yaml`, sign and publish its
   precompiled binaries before this upload, from the same tag
   (§ Flutter precompiled binaries).

   One recorded exception, decided by the owner on 10 November 2026: the
   first upload of `qr_barcode_scanner` 0.11.0 may use the `flutter-stage`
   artifact of the `Flutter candidate qualification` workflow,
   [run 43268594217](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/43268594217),
   on revision `02ecb7bd0e893d3de3a41de58f6e09f6b32a30a4`. Its four jobs
   passed: stage, Dart host and pub.dev dry run, Android APK build, unsigned
   iOS build. The archive SHA-256 is
   `84ffd8706647443a6c41bcb94cb86675f21490c4870b197734bededddcde9741`. Check
   that hash and re-inspect the extracted root as above before the upload.
   The exception covers that one archive. Every later version follows the
   rule of this step. The first upload still needs the owner's explicit
   publication authorization and his personal pub.dev sign-in.

   The 12 November metadata renewal supersedes the previously qualified
   `1fa0813c1465f7b180ca883cb266bbc45e1fe1c6` archive (run 42717410740,
   SHA-256 `0649680ff62cf27c1a072a61b11a8fcf726a6e097a15391e5ee8a70d82ab5eba`).
   Only `bindings/flutter/README.md` and `bindings/flutter/pubspec.yaml`
   changed: six destination links, the dedicated Flutter homepage, and
   factual package copy. The core, bridge, dependencies and support floors
   are unchanged. Do not upload the superseded metadata archive.

   This replaces the stage of revision `1695072` named here first. A device
   check of those sources
   ([run 42715677751](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/42715677751))
   passed the example's integration test on an Android emulator with NDK 28.2
   and found both 64-bit libraries aligned for 16 KB memory pages, but
   aligned to 4 KB when built with NDK 27.0. The package README of `1695072`
   stated r27 as its floor. Revision `1fa0813` changes that statement to r28
   and nothing else in the package.
7. Branch protection: the matrix check `ci / test (ubuntu-latest)` is now
   `test (ubuntu-24.04)`; if it is a required check, update the rule (and
   add `node-smoke`, `wasm-smoke` and `packaging` if they should be).
8. **Immutable releases stay off for now.** The repository's release
   immutability setting locks each release's assets and tag at publication
   and has GitHub attest them; drafts stay modifiable. It applies to every
   later release of the repository, `agents-v*` included. Enable it only after
   the draft-first procedure (§ 5 to § 7) has been qualified for both release
   lanes, and after checking that every other release of the repository gets
   its assets before publication. Until then the public check (§ 7) runs
   without `expect_immutable` and no release attestation is claimed. Once it
   is on, the public check takes `-f expect_immutable=true`, which runs `gh
   release verify` and `gh release verify-asset` on every CLI asset, and
   `gh release view vX.Y.Z --json isImmutable` reports the state.

### First publication of a new name

0.11.0 is the first version under every package's new name, the GS1 crate
`qrcode-ai-gs1` has a first version of its own, and crates.io and npm bind a
trusted publisher only to a package that exists. The first version under a new
crates.io or npm name is therefore uploaded by the owner, from the bytes the
tag run built and inspected, never from a new build:

- **Which run.** Only the artifacts of the `vX.Y.Z` tag run in which every job
  the publishing job needs passed. For npm, publish-native needs pack-native,
  operand-proof, consume-native and consume-native-musl, and publish-wasm needs
  build-wasm, operand-proof, consume-wasm and consume-wasm-browser: a tarball
  from a run with a red or skipped consumer job is never uploaded. The upload
  happens within 30 days of that run and before its artifacts expire;
  otherwise a new tag run is made.
- **Order.** crates.io: the GS1 crate, then the core crate, whose packaged
  lockfile pins the GS1 crate by checksum, then the CLI, whose packaged
  lockfile pins the core by checksum. In the first release that ships the GS1
  crate, only that crate is new: crates-publish stops at it with nothing
  uploaded, the owner uploads it as
  below and binds its publisher (owner step 2), and the job, re-run, finds it
  live, compares it with its inspected archive and publishes the core and the
  CLI itself. npm: the six platform packages, then the main
  package, then the `-wasm` package. PyPI needs no manual upload: python ›
  release publishes through the pending publisher of owner step 5. pub.dev
  only if the Flutter package ships (owner step 6).
- **crates.io.** Download the run's `rust-packed-consumer-<os>` artifacts:
  each holds the `.crate` files the consumers judged. In a clean clone of
  the tag, with the CI compiler and an isolated `CARGO_HOME` and
  `CARGO_TARGET_DIR`, package the crates again, in one command so that each
  archive's lockfile resolves the crate packed before it:

  ```bash
  cargo package --locked -p qrcode-ai-gs1 -p qrcode-barcode-scanner -p qrcode-barcode-scanner-cli --no-verify
  ```

  Each sha256 must equal the artifacts' own. Only then publish the first new
  crate in the order above from that clone (`cargo publish -p <crate> --locked
  --no-verify`) with an API token scoped to publishing new crates, set in that
  command's environment only, and read the version's index entry back: its
  `cksum` must be that sha256. Then do the same for each next new crate.
- **npm.** Download the run's `npm-native-tarballs` and `npm-wasm-tarball`
  artifacts, check them against the artifact digests the run lists and record
  each tarball's sha256. From a clean clone of the tag, re-inspect them with
  the publishing jobs' own commands: `scripts/package-inspect.py archive`
  with `--release-set --strict` and `scripts/native-floor.py --policy node
  --complete` on the native set, `scripts/package-inspect.py archive` with
  `--strict` on the Wasm tarball. Upload each file unchanged, with the owner's
  two-factor code:

  ```bash
  npm publish <absolute path>.tgz --access public --ignore-scripts
  ```

  Then read `npm view <name>@X.Y.Z dist.integrity` back: it must be the
  tarball's sha512. A version uploaded this way carries no npm provenance.
- **Then the publishers.** Owner step 2 configures each new crate's publisher
  and hardens the crate; owner step 3 hardens each new npm package and
  configures its publisher within the two days before the tag run that first
  publishes through it. With required reviewers on the environment (owner
  step 4), the tag run's publishing jobs wait for the approval; without them
  they stopped at authentication with nothing uploaded, and their failed jobs
  are re-run. Either way they find each version live and compare it with the
  archive they inspected: crates-publish after an OIDC token exchange, which
  shows the crate's publisher configured and exchanged, npm-publish by
  `dist.integrity` alone, with no token exchange. A publisher is exercised,
  and its binding proven, only by a later version uploaded through it.

Record, for each artifact, its name, version, sha256, source run and artifact
digest, the comparison result, the upload time, the read-back and the
publisher's state.

## CLI archives — prebuilt qrscan in the owner's draft release

`.github/workflows/cli-archives.yml` attaches prebuilt `qrscan` archives to
the engine's `vX.Y.Z` GitHub release. For version X.Y.Z it makes nine
assets, all named `qrcode-barcode-scanner-cli-X.Y.Z-…`:

- one archive per target: `x86_64-unknown-linux-gnu` and
  `aarch64-unknown-linux-gnu` (glibc 2.28 or later), `x86_64-apple-darwin`
  (macOS 10.15 or later), `aarch64-apple-darwin` (11.0 or later),
  `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl` (static; PIE on x86_64, ET_EXEC on arm64) as
  `.tar.gz`, and `x86_64-pc-windows-msvc` as `.zip`. Each holds one top
  directory named like the archive, with `qrscan` (`qrscan.exe`), its license
  material, `SOURCE.md` and `build-info.json`;
- `…-source.tar.gz`, the corresponding source: a `git archive` of the tagged
  commit without the pictures of the pages, which holds the workflow and the script
  that build the archives;
- `…-SHA256SUMS`, one line for each of the eight other assets.

The musl archives first ship with engine 0.12. They keep the current allocator
configuration, use Rust's self-contained musl libraries and a native C linker
driver, and need no ELF interpreter, dynamic library or symbol-version import.
The floor judge refuses any such dependency, an executable stack, wrong architecture,
search path or build-host path. Windows arm64 and universal macOS archives are not built.
For historical releases with five targets, dispatch the workflow at that release's
immutable tag rather than the current main.
`distribution/cli/README.md`, identical in every archive, is the user's page:
download and verify, what the checksum proves, the unsigned binaries,
extraction, exit codes, license and updates.

**Every run** (pull requests that touch its inputs, pushes to main,
dispatches and the tag) judges the set from its bytes before any upload:

- build, on each target's runner (`scripts/cli-release.py build`): the GNU
  rows through cargo-zigbuild against glibc 2.28, with Zig's libunwind, macOS
  at its deployment target, the Windows C runtime linked statically, and the
  musl rows natively on their Linux architecture with a static runtime. It
  refuses an inherited compiler setting or a Cargo config before cargo
  starts, and a binary holding a build-host path after;
- assemble, on one host: the seven builds must agree with each other and with
  the checkout; every linked crate's license text is collected (a license
  that `deny.toml` does not allow, or a crate without a text and without a
  reviewed override under `distribution/cli/license-texts/`, stops it); each
  archive is written twice and compared; then the source archive and
  SHA256SUMS. Its `cli-release-set` artifact, uploaded once, is what every
  later job judges and what attach uploads;
- inspect: names, members, modes and license copies, `build-info.json`
  against the checkout and Cargo.lock, the source archive against the
  commit's tree, SHA256SUMS, the license material re-read
  (`package-inspect.py archive`, `cli-release.py licenses`), and each
  executable against its platform floor (`native-floor.py --policy cli`);
- consume, from the archive as a user would (`scripts/packed-cli-consumer.py`):
  in seven native target rows, and in AlmaLinux 8.10 (glibc 2.28), Debian 12
  and Alpine 3.22 (musl 1.2.5) containers pinned by digest on both Linux
  architectures, with no network, a
  read-only root and every capability dropped. SHA256SUMS is checked by two
  hash implementations, the OS tool extracts, every case runs in a scrubbed
  environment, every report of the shared truth set must carry
  `trace.engine_panics` 0, and a panic must unwind (an answer that cannot be
  written unwinds to exit 2, never an abort);
- qualified (`cli-release.py qualify`): the thirteen receipts agree on one set and
  one identities digest, and the job exports the SHA256SUMS sha256 every
  consumer judged.

**On a `v*` tag**, attach runs once all of these passed, in the `release`
environment with `contents: write`:

- it re-inspects `cli-release-set` against the qualified SHA256SUMS sha256,
  before any release call;
- four fixed `gh` steps alone hold the token: list the releases, view the
  tag's release (downloading any CLI asset already on it), upload, read back.
  The plan and the readback verdict (`cli-release.py attach-plan` and
  `readback`) read the files those steps wrote, without the token;
- into the owner's draft, when it targets the tagged commit, the plan
  uploads only the CLI assets the draft lacks: the archives, then the source
  archive, then SHA256SUMS, each one found in the re-inspection record first.
  Another lane's assets are left alone. A published release passes only when
  it already holds the whole set, identical, and then takes nothing. Every
  other state is refused with nothing uploaded (§ 6 gives the owner's step
  for each);
- the readback requires exactly the seven assets, each one the inspected
  bytes. Its summary gives the SHA256SUMS sha256 and the run id.

`scripts/check-publish-guards.py` holds attach to this: no action but
checkout and download-artifact, one download of `cli-release-set` with
`digest-mismatch: error`, the re-inspection against the output that
qualified exports, the four token steps verbatim, one upload of
`cli-release-set` in the workflow (assemble's), and no release created,
edited, published or deleted (§ Publishing).

**After publication** (§ 7), the public-download dispatch is the anonymous
check. It takes the tag and the attach run's id. public-anchor reads that
run's `cli-qualification` artifact by run id, and the run itself through
`gh run view`: cli-archives, completed with success, on the tag, at the
recorded commit. Each target's archive and SHA256SUMS are then downloaded
without a token, over HTTPS from github.com and a `*.githubusercontent.com`
host (a draft answers 404, so a download also proves publication), checked
against the anchor and run in seven native rows and six containers, the
consumer from the dispatch ref and its contract data from the anchor commit.
public-verify downloads every CLI asset, the source archive included, and
public-qualified requires every receipt to agree with the anchor. Before the
tag, mode `fetch-rehearsal` (§ 4) runs that download path on the seven target rows
against an asset of the `agents-v0.1.0` release, which the repository
already publishes.

**Updates.** A fix ships as a new version with new asset names. A published
asset is never replaced or deleted and a tag never moves; a defective
release's notes point to its successor. No asset name is free of a version:
`releases/latest` may lead to another component's release (`agents-v*`).

**Not provided** (accepted residuals, § Publishing): code signing, that is no
Apple Developer ID signature, notarization or Authenticode signature, as the
release notes and README say; GPG or minisign signatures and workflow
attestations, as README says; an SBOM, `build-info.json` listing the linked
crates instead; and a release attestation, until owner step 8. Nor is binary
reproducibility claimed: assemble's double write proves its writer
deterministic for one set of inputs and one Python and zlib, which its
receipt records, while archives from two runs differ, since `build-info.json`
carries the run and the runner image. Systems older than the runners are
judged from the binaries, not run: macOS 10.15 to 14, Windows 10, 11 and
Server 2016 to 2022, and older Linux kernels (glibc 2.28 itself runs, in the
AlmaLinux 8 containers). Every consumer receipt lists the cases it leaves
out, among them exit 3, which depends on the budget and the machine, and a
panic inside the engine, which no fixture triggers deterministically.

## Flutter package — from a candidate checkout

The development binding uses the workspace core by relative path. A pub.dev
package instead bundles the **same candidate's sources**, from Cargo's normalized
package archive, under `rust/vendor/qrcode-barcode-scanner`. No published registry
version is substituted. From a clean, committed checkout, with Python 3.11+:

```bash
set -o pipefail
python3 scripts/stage-flutter-package.py --output /tmp/scanner-flutter-validation/bindings/flutter \
  --archive /tmp/scanner-flutter.tar.gz --receipt /tmp/scanner-flutter.json
git archive HEAD spec/examples | tar -x -C /tmp/scanner-flutter-validation
cd /tmp/scanner-flutter-validation/bindings/flutter
cargo check --locked --manifest-path rust/Cargo.toml --lib
flutter pub get
flutter analyze
test -f ../../spec/examples/clean-url.json
flutter test
```

Run the inspector from the candidate checkout, pointing it at that same root:

```bash
python3 scripts/package-inspect.py flutter --package-root /tmp/scanner-flutter-validation/bindings/flutter \
  --strict --release-set --record /tmp/scanner-flutter-inspected.sha256
```

The output directory must not exist. The staging command runs
`cargo package --locked --no-verify` (packing only); `--core-archive FILE`
accepts an already packed candidate and `--cargo-wrapper PATH` supports isolated
Cargo runners. It verifies the revision, source bytes, versions and LICENSE,
rejects archive links and escaping paths, and preserves the binding lockfile.
Only the staged binding manifest's core path and bundle metadata change.
The metadata includes a deterministic core content digest: cargokit hashes the
binding manifest but does not recursively hash path dependency sources, so a
core-only change must update that manifest. A staged `.pubignore` preserves the
core's Cargo provenance file in pub's published file set.

CI creates one staged archive, then uses it outside the checkout for the host
checks, the Swift package, the Android and iOS builds and the guarded publishing
job. Host contract
tests receive the candidate's canonical JSON goldens outside the package, at
their expected `../../spec/examples` path; no adjacent Rust checkout is copied.
Without these fixtures, seven golden tests skip rather than qualify the contract.
The fixtures do not change the staged archive or pub's file set. The inspector
requires pub's parsed file tree and completed validation, checks the bundled
sources recursively, and records the published files' hashes for a final
same-byte check. Validation warnings remain visible; validation errors and an
unparsed listing fail. A missing Flutter/Dart SDK is **UNAVAILABLE**, not a pass.
Portable source inspection alone does not establish pub.dev readiness: the
real validator and native consumer builds must also pass, and the first upload
and trusted-publisher setup are the operator steps above
(§ First publication of a new name).

### The Swift package for iOS

Since 3.44, Flutter takes an iOS plugin through Swift Package Manager when the
plugin has a `Package.swift`. Swift Package Manager cannot run cargokit, so the
published package carries the library already built: `ios/qr_barcode_scanner`
holds a `Package.swift` and `qrcode_ai_scanner.xcframework`, one dynamic library
for devices and one for simulators. An app that uses CocoaPods still takes the
podspec and cargokit.

`scripts/flutter-swift-package.py` writes that folder, and `flutter.yml` runs it
on the tag:

1. `swift-package` builds the xcframework from the staged candidate, keeps it as
   the artifact `flutter-swift-package`, and gives its SHA-256 as a job output.
2. `build-ios` adds it to the candidate and builds two apps: a new one through
   Swift Package Manager, with no Rust tool in reach, and the example with Swift
   Package Manager off, through the pod.
3. `publish`, once `pub` is approved, adds the same file to the same candidate
   and inspects the result with `--swift-package`.

Both jobs compare the file with that output, never with a digest from the
artifact, which would change with it. The staged candidate travels the same way
in `flutter.yml`, `flutter-precompiled.yml` and `flutter-qualification.yml`: the
job `stage` gives its SHA-256 as an output, and every job that unpacks it passes
that output to `scripts/stage-flutter-package.py`, which refuses another archive
before it writes a file. `flutter-stage.sha256` stays in the artifact for the
owner's `publish` below.

The order of a release does not change, and the owner has nothing more to sign.
The library travels inside the pub.dev archive, so there is no address and no
checksum to write in `Package.swift` before the tag. The checksum that protects
an app is the one pub.dev publishes for the archive, which the app's
`pubspec.lock` records. The precompiled binaries below stay necessary before the
approval of `pub`: Android and CocoaPods download them.

The library and the sources of one archive are always the same version: when the
program builds the library, it writes two digests of the package in its
`Info.plist`, and `add` and the inspection refuse any other. The first is
cargokit's crate hash, which does not read `rust/vendor`. The second is the
SHA-256 of every file pub publishes under `rust/`, the engine included. They
also refuse a missing or unknown file, other architectures or another minimum
iOS version than the podspec's, a library that needs one iOS does not have, and
one that calls an Apple required reason API its privacy manifest does not
declare.

The repository and the staged archive hold no `ios/qr_barcode_scanner`: they have
no built library, and Flutter must then take the pod. The program's self-test
keeps that folder out of the repository. To make by hand what `publish` uploads,
on a Mac, from the staged package above:

```bash
python3 scripts/flutter-swift-package.py build --toolchain 1.99.1 \
  --package /tmp/scanner-flutter-validation/bindings/flutter --archive /tmp/flutter-swift-package.tar.gz
python3 scripts/flutter-swift-package.py add \
  --package /tmp/scanner-flutter-validation/bindings/flutter --archive /tmp/flutter-swift-package.tar.gz
python3 scripts/flutter-swift-package.py consume \
  --package /tmp/scanner-flutter-validation/bindings/flutter --app /tmp/flutter-swift-consumer
```

The last command does what a developer does: a new app, the package, a release
build for a phone. It fails if Flutter names the package among the plugins
without Swift Package Manager, or if the app does not hold the package's
library.

## Flutter precompiled binaries — signed on the owner's machine

cargokit can download a precompiled native library instead of building the
Flutter package's Rust crate inside the consuming app
(`docs/api/flutter.mdx` § Precompiled or built native library). It fetches
`<url_prefix><crate hash>/<target>_libqrcode_ai_scanner.{so,a}` and the `.sig`
beside it. It uses the file only if the Ed25519 signature verifies against the
`public_key` in the package's `rust/cargokit.yaml`. No workflow holds the key
or creates the release (`scripts/check-publish-guards.py`).
`flutter-precompiled.yml` builds the binaries unsigned. The owner signs them
and creates the release `precompiled_<crate hash>` from their own machine with
`scripts/flutter-precompiled.py`, which needs OpenSSL 3 and gh.

A tag whose package ships no `rust/cargokit.yaml` gets no precompiled
binaries, and its run stays green. The stage job gives the notice "no
rust/cargokit.yaml: this release ships no precompiled binaries". The tag push
then skips the release and collect jobs, and a dispatch skips the verify jobs.
cargokit builds from source, as for 0.11.0. Once the file is committed,
`check-config` must accept it on every tag.

Once, before the first release that ships them:

1. Run `python3 scripts/flutter-precompiled.py keygen` on the owner's Mac. It
   stores a new Ed25519 seed in the login Keychain item
   `qrcode-barcode-scanner.flutter-precompiled`. The seed goes to
   `security -i` on stdin and is never printed or written to disk. The command
   also writes `bindings/flutter/rust/cargokit.yaml`, with this repository's
   release URL prefix and the public key. It refuses to replace an existing
   item or file.
2. Commit `bindings/flutter/rust/cargokit.yaml` through a pull request. The
   file is part of the crate hash and ships in the pub archive.

For each release whose Flutter package ships, before the pub.dev upload
(owner step 6):

3. The tag's `Flutter precompiled binaries` run builds the seven targets (four
   Android, three iOS) unsigned, and gives the SHA-256 of each as a job
   output. Its collect job compares the binaries it downloads with those
   outputs, prints the seven digests, and uploads
   `flutter-precompiled-unsigned`: the staged archive, its receipt, and the
   binaries with their manifest.
4. Run `python3 scripts/flutter-precompiled.py publish --run <run id> --dry-run`,
   then the same command without `--dry-run`. It checks:
   - that the run is this workflow, on a v* tag push, and succeeded;
   - the staged archive's digest and commit;
   - every binary against the manifest;
   - the crate hash, recomputed from the staged package;
   - that the Keychain key matches the staged `public_key`.

   It then signs with that key and creates `precompiled_<crate hash>` on the
   tagged commit, never marked latest, with the fourteen files. Last, it
   downloads each file from its public URL and verifies it as cargokit does.
   An existing release is verified, never replaced.
5. Run `gh workflow run flutter-precompiled.yml --ref v<version>`. Its verify
   jobs re-stage the tag and verify every published binary. They then build
   the Android and iOS examples with rustup and cargo out of reach.
6. The archive uploaded to pub.dev must have the same crate hash.
   `python3 scripts/flutter-precompiled.py hash --manifest-dir <extracted flutter-stage>/rust`
   prints it: the release name without its `precompiled_` prefix.

The key source and the release location are pluggable. `sign` and `publish`
read the seed from the Keychain by default, or from `--key-file` or
`--key-stdin`. The release repository and the tag prefix come from
`url_prefix` in `rust/cargokit.yaml`. A later lane in
`qrcode-ai-com/qrcode-barcode-scanner-distribution`, with the seed in a
protected environment (the owner's decision 1 of 11 November 2026), can
therefore run the same `publish` with no code change. No such lane exists
yet.

The ruleset `distribution-tags-maintainer-only` covers the tags
`precompiled_*`: only the owner creates, moves or deletes one.

## Release manifest — every public hash in one file

`distribution/releases/vX.Y.Z.json` records a public engine release: the tag
and its commit, the checksum list and each file of the GitHub release with the
executable inside each prebuilt archive, the two crates, the Node package with
its platform packages, the browser package with its WebAssembly module, and
every file of the Python package. Recipes, demos, integrations and consumer
checks take their pinned values from it
([`distribution/releases/README.md`](distribution/releases/README.md)).

Write it once, after the release is published (§ 7) and crates.io, npm and
PyPI serve the version:

```bash
python3 scripts/release-manifest.py build --tag vX.Y.Z --out distribution/releases/vX.Y.Z.json
```

The program reads the public addresses anonymously, hashes the bytes itself and
compares them with what each place declares. It refuses a yanked crate or
file, an archive built from another commit and a tarball on a foreign address.
The file has no date, so the same release gives the same bytes. Open a pull
request with that one file: `release-manifest.yml` reads the public release
again from a hosted runner and compares. Never edit a manifest by hand. When
`verify` reports a difference later, a public file or a registry answer
changed: find out why before touching the file.

The container image, the Linux packages, the AppImage and the hosted examples
have their own tags and are not in this file.

Once the manifest is merged, move what follows the public release, in a second
pull request:

```bash
python3 scripts/release-fanout.py render --engine vX.Y.Z.json
python3 scripts/release-fanout.py check --list lines
```

`render` makes that manifest the one `distribution/releases/pins.toml` names,
then rewrites the install lines, the links to the release, the recipes with
their hashes and the consumer checks of the release. It also writes the crate
lists, changelog entries and dates of the package recipes, from the `Cargo.lock`
of the release commit: fetch the tag first (`git fetch origin tag vX.Y.Z`). It leaves what a
destination holds until its own publication, and every statement of history.
`--list lines` prints the lines no program can rewrite, such as a statement
about a release line without its last number: read each one. Then read the diff. The
workflows of the recipes and of the consumers run on that pull request against
the public release, which qualifies each recipe before its own tag is cut
([`distribution/releases/README.md`](distribution/releases/README.md) lists what
stays by hand).

`destination-acceptance.yml` is one of them. It installs that version from npm,
PyPI, NuGet, JitPack, jsDelivr, UNPKG, the Homebrew tap and the Scoop bucket, so
open the pull request once they serve it: the NuGet package is published, the
JitPack build is `ok`, and the tap and the bucket have merged theirs. The same
workflow runs each Tuesday on Linux and Windows. The macOS jobs run only when it
is started by hand with `job=all`. Its job `Report` says which jobs got no machine:
run those again, and read nothing into them.

## Package manager recipes

The recipes of `distribution/` follow the public release: `render --engine`
moves them (see [the release
manifest](#release-manifest--every-public-hash-in-one-file)), and that pull
request builds each one with its own package manager
(`integration-packaging-build.yml`, `integration-snap.yml`, `appimage.yml` and
`chocolatey-consumer.yml`). After the merge, start each workflow on `main`, and
publish only what its green run built. Each step below is the owner's, with the
owner's account. The first publication on COPR, FreeBSD, Launchpad, the
openSUSE Build Service and the Snap Store follows the `LISTING.md` of its folder
in `distribution/`: the account, the values to type and the check.

| Destination | Publication of version X.Y.Z |
| --- | --- |
| Debian, Fedora | A release `linux-packages-vX.Y.Z` and a release `rpm-packages-vX.Y.Z`, not marked latest, with the `debian-package-*` and `fedora-package-*` artifacts of the build run and their SHA-256 list. |
| AppImage | See below. |
| Chocolatey | `choco push qrcode-barcode-scanner.X.Y.Z.nupkg --source https://push.chocolatey.org/`, then wait for moderation. |
| Homebrew, Scoop | A pull request in `homebrew-tap` and in `scoop-bucket` with the version and the hashes of the manifest. |
| Fedora COPR | In the project, **New Build**, **From URLs**, with the raw address of `distribution/rpm/qrcode-barcode-scanner.spec` at a commit of `main`. |
| FreeBSD | A report in FreeBSD Bugzilla with the patch of the port, in the owner's own words. |
| JSR | The tag `jsr-vX.Y.Z` on the merge commit: see [the JSR package](#the-jsr-package). |
| Snap Store | `snapcraft login`, once `snapcraft register qrcode-barcode-scanner`, then `snapcraft upload --release=stable FILE.snap` for each architecture of the run's artifacts. |
| openSUSE Build Service | In a home project: `osc mkpac qrcode-barcode-scanner`, copy the three files of `distribution/obs`, `osc service manualrun`, `osc addremove`, `osc commit`. |
| Launchpad PPA | `prepare-source.sh noble DIR`, `debsign` on the `_source.changes` file, `dput ppa:OWNER/qrcode-barcode-scanner` on it, then the same for `resolute`. |
| conda-forge | A commit on the branch of each open pull request; after the merge, the bot of the feedstock proposes each version. |
| Termux | Nothing: the update job of TUR follows each `vX.Y.Z` release. A change of the build steps is a pull request to TUR. |
| Nix | Nothing: the flake is public once the pull request is merged. |
| Alpine | The owner updates the merge request or the aport, in their own words, then copies its file to `distribution/alpine/APKBUILD`. |

Alpine closes a request that relays an AI tool. Gentoo refuses content made
with one. Nixpkgs asks for a responsible person, a disclosure, and texts that
hold no model output. No agent writes to these projects.

**AppImage.** Its update information names the tag `appimage-latest`, because
the latest release of this repository is the engine, which holds no AppImage.

1. Take the two `.AppImage` files and their `.zsync` files from a green run of
   `appimage.yml` on `main`, and write the SHA-256 list of the four.
2. Create the release `appimage-vX.Y.Z` with the five files, not marked latest.
3. Put the same files on the release `appimage-latest`, not marked latest, and
   delete the files of the version before. The first time, create that release.
4. Start `appimage.yml` with `release_tag=appimage-vX.Y.Z`: it judges the public
   files. Then move the download command of `distribution/appimage/README.md`.

### The JSR package

`@qrcode-ai-com/qrcode-barcode-scanner` on [JSR](https://jsr.io/@qrcode-ai-com/qrcode-barcode-scanner)
is the npm browser package of the same version, repacked by `distribution/jsr/stage-jsr-package.py`:
nothing is compiled. `jsr-publish.yml` publishes it from its own tag, `jsr-vX.Y.Z`. The tag `vX.Y.Z`
cannot serve: at that commit the staging script still pins the previous npm version, whose tarball
and hashes are known only once npm serves the new one. So the order is:

1. The release `vX.Y.Z` is published, and npm serves `@qrcode-ai-com/qrcode-barcode-scanner-wasm`
   X.Y.Z.
2. The pull request of `release-fanout.py render --engine vX.Y.Z.json` moves the pins of
   `distribution/jsr`. `jsr-publish.yml` runs on it, without publishing.
3. After its merge, tag the commit of `main` that holds those pins:

   ```bash
   python3 scripts/test-jsr-release.py
   python3 scripts/check-publish-guards.py
   git tag -a jsr-vX.Y.Z <commit> -m 'jsr package X.Y.Z'
   git push origin jsr-vX.Y.Z
   ```

4. When the job `stage` is green, approve the job `publish`. A tag pushed by mistake publishes nothing
   without that approval.

`stage` holds no permission to publish. It compares the tag with the pinned version, requires the
protected environment, makes the package folder once from the public npm tarball, runs JSR's dry run,
prints the share of documented symbols, and reads both codes of
`fixtures/symbology/mixed-code128-qr.png` with Deno from the staged files, then from the example of the
page. `publish` runs in the environment `jsr` with `contents: read` and `id-token: write` only. It
checks the tag and the environment again, takes one Deno pinned by its SHA-256, downloads the folder,
makes it a second time from npm and compares every byte, then reads JSR: a version already there with the
same files uploads nothing, one with other files stops the job, and a missing one goes up with
`deno publish`, through OIDC. The job then reads the version back until JSR lists the same files, hash by
hash, and shows a signature, for five minutes at most. `consume` downloads each public file, compares
it, and reads both codes with the exact public version.

JSR takes a version once. When the upload succeeds and its signature does not, the job fails, and a rerun
finds the files there and uploads nothing: that version stays without a signature, and the next one gets
its own. A dispatch in its default `inspect` mode runs `stage` alone. On the tag, `mode: publish` starts
the publication again.

**Owner steps, once.** The environment `jsr` allows the tag pattern `jsr-v*` only, with `ThibautMelen` as
its sole required reviewer, no administrator bypass and no secret, and `jsr-v*` is in the ruleset
`distribution-tags-maintainer-only`. Both are in place since 25 December 2026. One setting is left, on
jsr.io: [`distribution/jsr/LISTING.md`](distribution/jsr/LISTING.md#settings-once) names the page and
the choice.

## Independent MCP npm releases

The MCP adapter has its own SemVer in `integrations/mcp/package.json`, its lock
and `server.json`. Adapters 0.3.2 and 0.3.3 use the published scanner `0.12.0`;
adapter 0.3.4 and skill 0.2.2 use the published scanner `0.12.1`;
adapter 0.3.5 and skill 0.2.3 use the published scanner `0.12.2`;
adapter 0.3.6 and skill 0.2.4 use the published scanner `0.12.3`;
adapter 0.3.7 and skill 0.2.5 use the published scanner `0.13.0`;
adapter 0.4.0 and skill 0.2.6 use the published scanner `0.14.0`;
skill 0.2.7, released alone, uses the published scanner `0.14.1`;
adapter 0.4.1 and skill 0.2.9 use the published scanner `0.14.1`;
adapter 0.4.2 and skill 0.2.10 use the published scanner `0.14.2`;
adapter 0.4.3 and skill 0.2.11 use the published scanner `0.15.0`;
adapter 0.4.4 and skill 0.2.12 use the published scanner `0.16.0`. There is no
skill 0.2.8: Tessl holds that number for a package with the text of 0.2.7.
`python3 scripts/agents-release.py check` prints the engine of the adapter and the
engine of the skill in this source: the skill can move alone, as
[A skill between two adapters](#a-skill-between-two-adapters) says. Publishing an
adapter version does not rebuild or republish the Rust, Node, Python or WASM
engine.
Published versions and tags are immutable.

Before the tag of an adapter, one command moves the engine under the adapter,
the skill, the plugin's page and the OpenClaw bundle, once that engine is public
on npm:

```bash
git fetch origin tag vX.Y.Z
python3 scripts/agents-release.py engine X.Y.Z
python3 scripts/build-readme-actions.py
```

It rewrites every pin, copies the report schema of the tag with its digest and
locks the integrity npm serves. It refuses an engine with one of its seven npm
packages missing. Read the diff, then run the checks below.

The adapter source on `main` may be ahead of the published version. A new
adapter version is one commit that changes all of these together:

- `version` in `integrations/mcp/package.json`, and the two root versions of
  its `package-lock.json`;
- `version` and `packages[0].version` in `integrations/mcp/server.json`;
- `ADAPTER_VERSION` in `integrations/mcp/src/server.mjs`;
- the two version checks of `integrations/mcp/test/protocol-consumer.mjs`;
- the version table, the npm and npx install examples and the release paragraph of
  `integrations/mcp/README.md`;
- the install buttons of that page, which `python3 scripts/build-readme-actions.py`
  writes from `package.json`. `scripts/mcp-release.py` refuses an archive whose
  buttons install another version. The buttons of the root `README.md` follow
  `distribution/readme-actions.json`, once the version is on npm.

The README is frozen inside the npm archive. Its install examples name the
candidate before packing, with an explicit availability check for readers of
unpublished source. Keep dated qualification statements at the version actually
tested; changing an example does not prove a public npx installation.

Before freezing the README, read its introduction as natural English prose
with the six destination-specific product links in meaningful sentences.
Keep the license attribution to Thibaut Mélen & Nicolas Cella, QR Code AI and
SuperNovae Studio. Check linked pages separately from link placement and retain
an explicit unavailable-page qualification where needed. Do not add accuracy,
speed or competitor claims without measurements or primary sources.

The packed consumer extracts `scan.mjs` from the installed README's
`executable-example:scan.mjs` block and executes that exact code outside the
checkout. Its `readme-example-receipt.json` records the example hash, Node
runtime and host, both mixed QR/Code 128 payloads, valid empty results and the
invalid-image error. Retain it with the packed artifact's evidence before
publication. This establishes the tested package and host, not every product
client or an unpublished engine upgrade.

`distribution/README.md` and the pins of `scripts/mcp-registry-publish.py`
change after publication only, because they name what is public. So do the
launch entries of bundles and install links, and the job that proves them:

- The launch entry of bundles and install links is `npx --yes
  --ignore-scripts @qrcode-ai-com/qrcode-barcode-scanner-mcp@<version>`, with
  an exact version (owner decision of 11 November 2026). The README's
  client configurations document that form for its own candidate version.
- The job `mcp-npx` of `destination-acceptance.yml` starts that entry in an
  empty home and scans through the protocol. After a publication, move its
  `ADAPTER_VERSION`, then read the job's receipts before any bundle or install
  link names the new version. Update the README's dated public qualification
  statement only after that proof exists.
- One command writes all of these pins from the tag and from what npm serves,
  with the pins of the MCP Bundle and of the Glama package. It refuses a server
  that npm does not serve:

  ```bash
  git fetch origin tag agents-vX.Y.Z
  python3 scripts/agents-release.py launch X.Y.Z
  python3 scripts/build-readme-actions.py
  ```

`npm-mcp-publish.yml` runs on a pull request affecting its inputs, a manual
dispatch, or an `agents-v*` tag. Pull requests and the default manual `inspect`
mode pack and consume only: no environment, OIDC permission or upload. Rehearse
the reviewed branch before integrating it:

```bash
python3 scripts/test-mcp-release.py
python3 scripts/check-publish-guards.py --self-test
actionlint .github/workflows/npm-mcp-publish.yml
gh workflow run npm-mcp-publish.yml --ref <reviewed-branch> -f mode=inspect
```

A new workflow must first reach the default branch for manual dispatch. Its
pull-request jobs provide the pre-merge rehearsal. Neither rehearsal establishes
an npm trusted-publisher configuration or an exercised upload.

Before the first automated upload, an owner must create and verify the protected
GitHub environment **`npm-agents`**. Require `ThibautMelen` as the sole release
reviewer and allow exactly the custom **tag** pattern `agents-v*`, with no branch
pattern. This is separate from the engine's existing `npm` environment. The
workflow checks this real configuration through GitHub's public metadata API
before scheduling the privileged job, then checks it again as that job's first
gate. Both gates and the upload condition require the canonical repository name
and immutable repository ID `1126991539`, so a copied workflow in a fork cannot
use the canonical repository's environment as proof of its own protection.
A missing, unprotected or differently scoped environment fails closed;
declaring `environment: npm-agents` in YAML alone is insufficient because GitHub
can create an unknown environment without protection.

For the already-existing npm package, the owner registers this exact trusted
publisher:

| Field | Required value |
| --- | --- |
| Package | `@qrcode-ai-com/qrcode-barcode-scanner-mcp` |
| GitHub organization | `qrcode-ai-com` |
| Repository | `qrcode-barcode-scanner-rust` |
| Workflow | `npm-mcp-publish.yml` |
| Environment | `npm-agents` |
| Allowed operation | `npm publish` |

The repository was named `qrcode-barcode-scanner` until 18 November 2026, and
adapter 0.3.1 was published under that name. npm cannot edit a trusted-publisher
connection: add a new one with the values above, publish the release, then
delete the connection that names the old repository. `scripts/mcp-release.py`
and the `publish` job both require the current name.

New npm names still need the owner's initial archive upload before a trust
relationship can be configured. Configure new trust near an actual qualified
release: npm expires a configuration that has not published successfully within
two days. Do not mint a meaningless version or alter a public archive to validate
authentication. Keep the account passkey for administration; routine releases
use OIDC rather than a permanent publishing token. See
[npm's trusted-publisher documentation](https://docs.npmjs.com/trusted-publishers/).

On the reviewed independent tag `agents-v<adapter-version>`, the workflow:

1. Checks package, lock and Registry metadata identities, the exact engine pin
   and its schema; rejects an engine tag or a mismatched adapter tag.
2. Packs once without lifecycle scripts, checks the eight allowed files and
   their modes against source, and records the tarball and producer receipt
   digests. No scanner compilation or second decoder is involved.
3. Installs that artifact outside the checkout with an empty npm cache and no
   inherited npm configuration. Actual modern and legacy MCP clients run on
   Node22 and24. A separate check proves npm interprets the upload operand as a
   file, with the same exact Node/npm as the publisher.
4. Waits on the protected environment, rechecks its protection, downloads the
   same artifact with digest mismatches refused, then rechecks all source bytes
   and the producer receipt before uploading. The OIDC job installs nothing,
   reads no persistent registry credential and runs no package lifecycle script.
5. Compares both registry integrity and public tarball bytes. An existing equal
   version records **`EXISTING_MATCH_NO_UPLOAD`**; different bytes or a failed
   registry probe stop the job. After npm accepts an upload, only an HTTP 404
   on that version's manifest triggers another read. The job polls for up to
   15 minutes without sending another upload. If the deadline expires,
   verify the public version and its archive before rerunning the immutable
   tag. A new successful upload requires provenance metadata and records
   **`PUBLISHED_OIDC_AND_PUBLIC_BYTES`**. The receipt checks that npm serves
   the provenance metadata. Cryptographic attestation verification is separate.
6. Installs the public npm spec in fresh Node22/24 consumers and compares the
   installed adapter bytes with the qualified artifact before exercising the
   MCP protocols. A green skip-only job does not establish an OIDC exchange.

This workflow publishes only the npm MCP adapter. ClawHub skills/plugins,
Official MCP Registry admission and product-client acceptance retain their own
publication and qualification steps.

### Order of an agents release

Each step reads what the step before it made public, so none can move up. Two
commits of `main` take part: the one the tag names, and the one that pins what
npm then serves.

1. **npm.** With the engine moved and the pull request merged, tag the merge
   commit and push the tag. Approve the job in the environment `npm-agents`:

   ```bash
   git fetch origin main
   git tag -a agents-v<adapter> <merge-commit> -m 'MCP adapter <adapter>'
   git push origin agents-v<adapter>
   ```

2. **Release page.** Attach the five files to `agents-v<adapter>`, as "Files
   attached to an agents release" says.
3. **Launch pins.** On a new branch from `main`, run the `launch` command above
   and commit. Start the acceptance job on that branch and read its receipts
   before the merge:

   ```bash
   gh workflow run destination-acceptance.yml --ref <branch> -f job=mcp-npx
   ```

4. **Official MCP Registry**, from `main` after that merge.
5. **MCP Bundle**, on a tag of that same merge commit.
6. **Agent plugin repository**, staged from `main`.
7. **ClawHub**, the skill and then the bundle, from the tag of step 1.
8. **Glama**, staged from `main`.
9. **Records.** `distribution/README.md`, the agent integrations of `README.md`
   and the dated paragraphs of this file name what is public. Write them last,
   from what each destination serves. In the same pull request, move the skill
   of `distribution/publisher/site.json` (version, release, archive, sha256 and
   revision) and the pages of that folder that name it.
10. **Publisher site**, staged from `main` after that merge, as
    `distribution/publisher/REPOSITORY.md` says. Its index serves the skill to
    `npx skills add https://qrcode-ai-com.github.io`, and nothing else moves it.
    Once the site is public, `python3 scripts/index-now.py --send` tells the search
    engines that use IndexNow which pages to read again.

### Files attached to an agents release

The page of an `agents-v*` release also carries the adapter and the skill as
files, for people who install from a release page. No workflow attaches them.
The owner attaches them, or gives an explicit go for it, once per release.
They are copies of what the tag already published or holds, never a new
build, and a file that is public is never replaced.

| File | Source | How it is cut |
| --- | --- | --- |
| `qrcode-barcode-scanner-mcp-<adapter>.tgz` | The public npm archive of that adapter version | `npm pack @qrcode-ai-com/qrcode-barcode-scanner-mcp@<adapter>` in an empty directory |
| `qrcode-barcode-scanner-skill-<skill>.zip` | `skills/qrcode-barcode-scanner` at the commit of the tag | `git archive --format=zip` of that tree |
| `qrcode-barcode-scanner-skill-<skill>.tar.gz` | The same tree | `git archive --format=tar.gz` of that tree |
| `qrcode-barcode-scanner-mcp-<adapter>-SHA256SUMS`, `qrcode-barcode-scanner-skill-<skill>-SHA256SUMS` | The files above | `shasum -a 256`, one file per family |

Before attaching, compare the adapter file with the registry: its sha512 must
equal `dist.integrity` of that version (`npm view <spec> dist.integrity`).
Do not pack the adapter from the checkout: only the registry's bytes carry the
provenance the release notes point to.

Cut the skill archives from the commit, never from a working tree, and give
every entry the date of that commit:

```bash
commit=$(git rev-parse 'agents-v<adapter>^{commit}')
when=$(git show -s --format=%cI "$commit")
TZ=UTC git archive --format=zip --mtime="$when" \
  --prefix=qrcode-barcode-scanner/ \
  -o qrcode-barcode-scanner-skill-<skill>.zip "${commit}:skills/qrcode-barcode-scanner"
TZ=UTC git archive --format=tar.gz --mtime="$when" \
  -o qrcode-barcode-scanner-skill-<skill>.tar.gz "${commit}:skills/qrcode-barcode-scanner"
```

`TZ` matters: Git stores the date of a ZIP entry in local time, so the same
command gives other bytes in another time zone. The tarball does not depend on
it. Since skill 0.2.6, the ZIP holds one folder, `qrcode-barcode-scanner`, because
Claude takes an uploaded skill in that form. The tarball keeps its files at the
root: the install lines extract it into a folder of that name, and
`scripts/stage-publisher-site.py` reads `SKILL.md` there.

Then, in this order: extract each archive and compare it with the tag file by
file, run `node tests/skill/check.mjs --skill <folder>` against a fresh engine (up to
skill 0.2.6 the test is the skill's own `scripts/test.mjs`), attach the five files
in one `gh release upload` without `--clobber`, download them signed out and
compare the digests, install the adapter from its public address in empty
Node 22 and 24 projects and run `integrations/mcp/test/protocol-consumer.mjs`
and `workspace-consumer.mjs` of the tag beside it. Last, list the files and their digests in the release
notes and in `distribution/README.md`.

A visitor of the release page came for the archive, so the notes open with how to
install it and how to check it, before any other text:

```bash
base=https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/agents-v<adapter>
curl -fLO "$base/qrcode-barcode-scanner-mcp-<adapter>.tgz"
curl -fLO "$base/qrcode-barcode-scanner-mcp-<adapter>-SHA256SUMS"
shasum -a 256 -c qrcode-barcode-scanner-mcp-<adapter>-SHA256SUMS
npm install --ignore-scripts ./qrcode-barcode-scanner-mcp-<adapter>.tgz
npx --no-install qrscan-mcp --version
```

Then come the client configuration, what changed, the links and, last, Ask AI.

The files of `agents-v0.2.1` were attached this way on 11 November 2026,
with Git 2.54.0. Its ZIP was cut on a machine at UTC+4, before this section
fixed `TZ`: `TZ=Etc/GMT-4` rebuilds it byte for byte
(`ef84d7a2e4d1c949371fc2d1aa242e101c0e79e85de88027f6a9f9656fe2884c`), while
`TZ=UTC` gives the same five files under other entry dates.

### A skill between two adapters

The skill can use a newer engine than the adapter, and can be released without one.
`python3 scripts/agents-release.py skill X.Y.Z` moves its files alone to a public
engine. The page of the agent plugin names the version of the skill it carries, so
its row changes in the same pull request; the plugin's own version does not.

1. Merge the pull request. Hermes and a client that follows the default branch serve
   the new skill from that moment.
2. Tag the merge commit `skill-v<skill>` and create its release, not marked latest.
   No workflow starts on that tag. Adding `skill-v*` to the tag ruleset of
   distribution tags is an owner step.
3. Attach three files, cut and checked as above from `skill-v<skill>` in place of the
   adapter's tag: the ZIP, the tarball and their `SHA256SUMS`.
4. Publish the skill on ClawHub with `--source-ref skill-v<skill>`. Do not publish a
   bundle: its setup installs one engine for the adapter and the skill, and
   `integrations/openclaw/scripts/build.mjs` refuses to build it from two.
5. Move the skill of `distribution/publisher/site.json` and the records, then stage
   the publisher site.

The next agents release starts with `agents-release.py engine`, which brings the
adapter and the skill back to one engine.

### Tessl plugin and its scenarios

The folder `distribution/tessl` holds the manifest and five scenarios. A scenario is a task that
Tessl gives twice to an agent, with and without the skill, and a list of criteria that judges the
two results. The registry shows them on the page of the plugin.

1. Give the manifest the version of the skill, `distribution/tessl/.tessl-plugin/plugin.json`.
2. Prepare the folder. The script copies the skill, the scenarios and their pictures of
   `docs/assets`, and refuses criteria that do not add up to 100.

   ```bash
   python3 distribution/tessl/stage.py /tmp/tessl-plugin
   ```

3. Try the scenarios before the publication with `tessl eval run`, from a clone of this repository:
   Tessl files a run under the project of a repository, and refuses a folder without one. Read each
   lost point. It says that the skill is not clear, or that the task is not.
4. `tessl plugin publish --dry-run`, then without `--dry-run`. The publication runs the scenarios
   again. A published version does not change.

### Official MCP Registry listing

`mcp-registry-publish.yml` lists the already published npm adapter 0.4.4 as
`io.github.qrcode-ai-com/qrcode-barcode-scanner`. It runs only by manual
dispatch from canonical `main`. It checks the exact npm archive and the
`server.json` from `agents-v0.4.4` (commit `fd965d1b`), whose commit and
digests are pinned in the helper with the repository's current name,
`qrcode-ai-com/qrcode-barcode-scanner-rust`. A matching active version is a
successful read-only result. A conflicting or inactive version stops the
workflow for review. From 0.4.4, the listing also names the MCP
Bundle, for the apps that install a server without Node.js: push the `mcpb-v` tag
first, because the helper downloads the published bundle, checks its signed build
provenance (`mcpb.yml` at that tag) and that it holds the files of the npm
package, and adds its address and SHA-256. Run 52226057249 listed 0.4.4 with both packages on
28 December 2026 as the latest version. Run 51992812165 listed 0.4.3 on 26 December 2026. Run 51795904177 listed 0.4.2 on 25 December 2026. Run 51273827498 listed 0.4.1 on 23 December 2026, in its second
attempt: the first met GitHub's anonymous quota. Run 50963785305 listed 0.4.0 on
22 December 2026 and run 48722715838 listed 0.3.7 on 11 December 2026. The Registry keeps them, and 0.3.1 to 0.3.6, as published
beside it.

Before dispatch, confirm that the reviewed `mcp-registry` environment admits
only the `main` branch, requires `ThibautMelen` as its sole reviewer and
disables administrator bypass. The verifier proves those settings before
the protected job can start. That job rechecks the inputs, listing and
environment, verifies the pinned upstream publisher archive, uses GitHub
OIDC, clears the short-lived publisher token file, then reads back the
public Registry record.

```bash
gh workflow run mcp-registry-publish.yml --ref main --repo qrcode-ai-com/qrcode-barcode-scanner-rust
```

Review the protected deployment and verify the active public record in the
run summary. Future adapter versions need their own reviewed pins.

### Agent plugin repository

`qrcode-ai-com/qrcode-barcode-scanner-plugin` is staged from a commit of `main`
by `scripts/stage-agent-plugin-satellite.py`. Its launches name one adapter
version, so the plugin is released after that adapter is on npm. With `--public`
the launch check refuses an adapter that npm does not serve, instead of
rehearsing it from the source:

```bash
python3 scripts/stage-agent-plugin-satellite.py stage --out <empty-directory>
python3 scripts/stage-agent-plugin-satellite.py verify <empty-directory>
node integrations/agent-plugin/test/check-launch.mjs <empty-directory> <receipts> --public
```

Replace the tree of a clean checkout with the stage, so a file the stage no
longer holds goes away too, then push one commit, the tag and the release:

```bash
rsync -a --delete --exclude .git <empty-directory>/ <plugin-checkout>/
git -C <plugin-checkout> add -A
git -C <plugin-checkout> commit -m 'feat: move the plugin to mcp <adapter>, skill <skill> and engine <engine>'
git -C <plugin-checkout> push origin main
git -C <plugin-checkout> tag -a v<plugin> -m 'Agent plugin <plugin>'
git -C <plugin-checkout> push origin v<plugin>
gh release create v<plugin> --repo qrcode-ai-com/qrcode-barcode-scanner-plugin --verify-tag \
  --title v<plugin> --notes-file <notes>
```

### ClawHub skill and bundle

ClawHub serves the portable skill and the OpenClaw bundle under the publisher
`qrcode-ai-com`. No workflow publishes them: the publisher signs in with
`clawhub login`. The bundle's setup installs the adapter from npm, so both come
after it. Work in a clean checkout of the tag, because the commands read files,
not commits:

```bash
git worktree add --detach <tag-checkout> agents-v<adapter>
cd <tag-checkout>
commit=$(git rev-parse HEAD)
node integrations/openclaw/scripts/build.mjs <empty-directory>
```

Add `--dry-run` first: it needs no sign-in and prints the name, the version, the
commit and the files. Then run the same two commands without it:

```bash
clawhub skill publish skills/qrcode-barcode-scanner --owner qrcode-ai-com \
  --slug qrcode-barcode-scanner --name 'QR Code & Barcode Scanner' --version <skill> \
  --changelog '<one sentence>' --source-repo qrcode-ai-com/qrcode-barcode-scanner-rust \
  --source-commit "$commit" --source-ref agents-v<adapter> \
  --source-path skills/qrcode-barcode-scanner
clawhub package publish <empty-directory>/qrcode-ai-com-qrcode-barcode-scanner-<bundle>.tgz \
  --family bundle-plugin --owner qrcode-ai-com --changelog '<one sentence>' \
  --source-repo qrcode-ai-com/qrcode-barcode-scanner-rust --source-commit "$commit" \
  --source-ref agents-v<adapter> --source-path integrations/openclaw --wait
```

Read both back signed out, and compare the digest of the bundle with the archive:

```bash
clawhub inspect qrcode-barcode-scanner --versions
clawhub package inspect @qrcode-ai-com/qrcode-barcode-scanner --versions
```

ClawHub shows every skill under MIT-0, whatever license its files name.

### Glama listing

Glama builds the Dockerfile at the root of `qrcode-ai-com/qrcode-barcode-scanner-mcp`
and shows the README of that repository. Both come from `distribution/glama`,
which names an adapter that is already on npm:

1. Run `python3 scripts/stage-glama-package.py stage --out <empty-directory>`,
   then `python3 scripts/stage-glama-package.py verify <empty-directory>`.
2. Copy the stage over a clean checkout of that repository and push it to `main`.
3. Signed in to Glama as `ThibautMelen`, open the
   [admin page](https://glama.ai/mcp/servers/qrcode-ai-com/qrcode-barcode-scanner-mcp/admin)
   and pin the commit you pushed. The build specification holds two build steps,
   `npm ci --omit=dev --ignore-scripts` and `cp -r samples /samples`, and this
   command, which lets the server read the samples only:

   ```json
   ["mcp-proxy", "--", "env", "QRSCAN_MCP_ALLOWED_DIRECTORIES=/samples", "node", "/app/node_modules/@qrcode-ai-com/qrcode-barcode-scanner-mcp/src/cli.mjs"]
   ```

   Run Build & Release and give the release the version of the npm adapter. Then
   call `scan_file` in the inspector with `/samples/market.jpg`: it returns
   `https://qrcode-ai.com`, `CRATE-07`, `PAID 14.50`, `2400612002405` and
   `48120612`. With `/etc/passwd` it returns the error `QRSMCP_PATH_DENIED`.

Glama removes HTML and the link around an image, so that README holds plain
Markdown only; `scripts/test-readme-actions.py` checks it.

### MCP Bundle

`distribution/mcpb` holds the MCP Bundle of the published adapter that
`scripts/build-mcpb-bundle.py` names in `VERSION`: one `.mcpb` file with the
adapter, its engine and the six native packages of that engine, taken from their
npm archives by that script and pinned by the lockfile's sha512. It is a packaging
release: it rebuilds nothing, and the `agents-v` release and the npm packages stay
as published. Each earlier bundle keeps the adapter, the engine and the licence it
was released with, on its own release. A bundle's tag is
`mcpb-v<adapter>`; a new bundle follows a new adapter version, with its pins,
its lockfile and the constants of the builder changed in one commit.
The adapter reads the open project by default since 0.4.0. The bundle does not:
its launcher turns file access off until the user chooses a folder.

`.github/workflows/mcpb.yml` builds the bundle twice, once in another time
zone without the download cache, and requires the same bytes. Its consumers
(`distribution/mcpb/check/consumer.mjs`) install the bundle with the official
MCPB tool 2.1.2, run `mcpb validate`, start the server from the manifest as a
host does and drive it over MCP stdio on Linux, macOS and Windows runners and
in glibc and musl containers with no network. On a pull request or a
dispatch, nothing more runs. On a tag `mcpb-v*`, `attest` runs in the
protected environment `mcpb`. It runs the gate first
(`build-mcpb-bundle.py gate`: the tag must be `mcpb-v` and the version of the
manifest and the builder), downloads the bundle the consumers judged,
requires its sha256 to be the one the build job wrote, builds the tagged
commit again and requires the same bytes, then records their build
provenance with `actions/attest-build-provenance`. It holds `contents: read`,
`id-token: write` and `attestations: write` only, and no job creates or edits
a release. `scripts/check-publish-guards.py` holds that job to this contract.

The bytes depend on the commit: `SOURCE.md` in the bundle names it, and every
entry carries its date in UTC. The same commit gives the same file in any time
zone. Python's zlib compresses the entries: builds with zlib 1.2.12 and 1.3
gave the same bytes, and `build-receipt.json` records the versions of each
build in case another zlib does not.

**Owner steps, once.** Create the environment `mcpb`: deployment tags
`mcpb-v*` only, `ThibautMelen` as its required reviewer, no administrator
bypass. Add `mcpb-v*` to the tag ruleset of distribution tags.

**Each bundle.**

1. Merge the change to `main`, with `mcpb.yml` green on its pull request.
2. Tag the merged commit and push the tag:
   `git tag -a mcpb-vX.Y.Z <commit> -m 'MCP Bundle X.Y.Z'`, then
   `git push origin mcpb-vX.Y.Z`.
3. Approve `attest` in the environment once the consumers are green, and wait
   for the attestation.
4. Download the artifact `mcpb-bundle` of that run into an empty directory.
   Check it there: `shasum -a 256 -c ./*-SHA256SUMS`, then
   `gh attestation verify qrcode-barcode-scanner-X.Y.Z.mcpb --repo
   qrcode-ai-com/qrcode-barcode-scanner-rust`, then
   `python3 scripts/build-mcpb-bundle.py verify <file> --revision mcpb-vX.Y.Z`
   from a checkout.
5. Create the release `mcpb-vX.Y.Z` on that tag, not marked as the latest,
   with the `.mcpb` file and its `SHA256SUMS` file only, and its digest in the
   notes. A published release is immutable: a mistake is a new adapter
   version and a new tag, never a replaced file.
6. Download both files signed out and compare their digests.

**Smithery.** Smithery takes no new server. It shut down its accounts, API,
CLI and connection services on 31 October 2026 and stays a public directory
of servers it verifies itself ([smithery.ai/future](https://www.smithery.ai/future)),
with no submission form: `smithery.ai/new` answered 404 on 21 November 2026.
The bundle is not listed there. Users install it from the release file in
Claude for macOS and Windows or another MCPB host. The manifest's tools carry
a name and a description only, as the MCPB schema requires (`mcpb validate`
refuses `inputSchema`, which the consumer checks).

### Automation packages on npm

The n8n node, the Node-RED node and the Activepieces piece share one version of
their own, one tag, `automation-vX.Y.Z`, and one workflow,
`npm-automation-publish.yml`. They install the published WebAssembly engine at
the exact version they pin. A release of theirs builds and publishes no engine.

| Host | npm package | Folder |
| --- | --- | --- |
| n8n | `@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` | `integrations/n8n` |
| Node-RED | `@qrcode-ai-com/node-red-qrcode-barcode-scanner` | `integrations/node-red` |
| Activepieces | `@qrcode-ai-com/piece-qrcode-barcode-scanner` | `integrations/activepieces` |

They are published from GitHub Actions, never from a person's npm session, so
that each version carries npm provenance. n8n asks for it: since 1 May 2026 a
node submitted for verification must be
[published by a GitHub Actions workflow with a provenance statement](https://docs.n8n.io/connect/create-nodes/deploy-your-node/submit-community-nodes).
The same page allows a verified node no run-time dependency, and this node has
one, the engine: provenance alone does not make it eligible.

A pull request that touches one of the packages, and a manual run in its default
`inspect` mode, build, inspect and install the archives, then stop: no
environment, no OIDC token, no upload. On the tag, the workflow:

1. Checks the three manifests: one version, the one of the tag, one exact
   engine, this repository, no script that runs at installation. It also checks
   that the environment `npm-automation` exists with its protection.
2. Builds, lints and tests each package from its lockfile
   (`scripts/automation-release.py pack`, the command
   `integration-automation-js.yml` runs on every change), packs it once, checks
   each file of the archive and records the three SHA-256 values in a receipt.
3. Installs each archive in an empty project on Node 22 and 24 and reads both
   codes of `fixtures/symbology/mixed-code128-qr.png` through the host's own
   entry point. A separate check proves that npm reads each path as a file.
4. Waits for the approval of `npm-automation`, then checks the same three files
   against the receipt again. Before the first upload it compares every version
   npm already serves: the same bytes are skipped, other bytes stop the job.
5. Uploads what is missing with trusted publishing and `--provenance`, and
   reads each version back: integrity, public archive and provenance metadata.
   A version npm does not serve yet is read again for up to 15 minutes.
6. Installs each public version by name in an empty project on Node 22 and 24,
   checks that npm served the recorded bytes and scans both codes again.

A failed run can be started again on the same tag: a version already live with
the recorded bytes is skipped. Within the 14 days its archives are kept, re-run
the failed jobs only; later, re-run every job. A version on npm is immutable: a
mistake is a new version and a new tag.

**Owner steps, once.** The environment `npm-automation` allows the tag pattern
`automation-v*` only, with `ThibautMelen` as its sole required reviewer and no
secret. The workflow reads these settings before it publishes. Then, on
npmjs.com, open each of the three packages: Settings › Trusted publishing ›
Add trusted publisher › GitHub Actions, with these exact values:

| Field | Value, the same for the three packages |
| --- | --- |
| Organization or user | `qrcode-ai-com` |
| Repository | `qrcode-barcode-scanner-rust` |
| Workflow filename | `npm-automation-publish.yml` |
| Environment name | `npm-automation` |
| Allowed actions | `npm publish`, ticked |

npm does not check these values when they are saved, and it drops a publisher
that has published nothing within two days: add the three on the day of the tag,
before the publishing job is approved. After the first release through them, set
Settings › Publishing access to *Require two-factor authentication and disallow
tokens* on each package; trusted publishing keeps working. See
[npm's trusted-publisher documentation](https://docs.npmjs.com/trusted-publishers/).

**Each release.** One commit moves the version in the three `package.json` files
and in the lockfiles of the n8n and Node-RED packages. The checks:

```bash
python3 scripts/test-automation-release.py
python3 scripts/check-publish-guards.py
actionlint .github/workflows/npm-automation-publish.yml
```

Once that commit is on `main` with its checks green, tag it and push the tag:

```bash
git tag -a automation-vX.Y.Z <commit> -m 'automation packages X.Y.Z'
git push origin automation-vX.Y.Z
```

Approve the publishing job when the jobs before it are green, then keep the
three publication receipts of the run.

**Node-RED, after each release.** The palette of every Node-RED editor installs the
version of the [flow library](https://flows.nodered.org), and the library
[no longer takes a new version of npm by itself](https://nodered.org/docs/creating-nodes/packaging#adding-to-flowsnoderedorg).
Sign in with GitHub on the
[page of the node](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner)
and choose **Actions › request refresh**. Then read the list the editors use until it
names the new version:

```bash
curl -fsS https://catalogue.nodered.org/catalogue.json |
  python3 -c "import json, sys; print([m['version'] for m in json.load(sys.stdin)['modules'] if m['id'] == '@qrcode-ai-com/node-red-qrcode-barcode-scanner'])"
```

### The Pi package on npm

`@qrcode-ai-com/pi-qrcode-barcode-scanner` puts the MCP server and the agent skill in
[Pi](https://pi.dev). Pi's gallery lists it from npm, by its `pi-package` keyword. It
has its own version, its tag `pi-vX.Y.Z` and its workflow, `npm-pi-publish.yml`. Its
files are in `integrations/pi`; `scripts/pi-release.py` adds the skill of this
repository and pins the published MCP server, so a release of it builds nothing else.

A pull request that touches the package or the skill, and a manual run in its default
`inspect` mode, pack the archive once, compare each file with its reviewed source, and
install it in a real Pi on Node 22 and 24. `integrations/pi/test/pi-host.mjs` runs
`pi install npm:…` against a registry on the same machine, then one session with a
stand-in model, without an account: the tool is declared, the skill is listed, both
codes of `fixtures/symbology/mixed-code128-qr.png` are read and a picture outside the
project stays unread. The run on the tag then follows the steps of the automation
packages above, with one archive.

**Owner steps, once.** The tag ruleset of distribution tags gets `pi-v*`. The
environment `npm-pi` allows the tag pattern `pi-v*` only, with `ThibautMelen` as its
sole required reviewer and no secret.

**The first version** is uploaded by the owner, because npm binds a trusted publisher
only to a package that exists. Push the tag and leave the approval of `npm-pi` waiting.
When the jobs before it are green, download that run's `npm-pi-qualified`, compare the
archive with `archiveSha256` of its `receipt.json`, and upload that file:

```bash
npm publish "$PWD/qrcode-ai-com-pi-qrcode-barcode-scanner-X.Y.Z.tgz" --access public
```

Then approve `npm-pi`: the job finds the same bytes on npm, uploads nothing, and the
last job installs the public version in Pi. This version carries no npm provenance.

**Each later version.** On the day of the tag, add the trusted publisher on the
package's page on npmjs.com, Settings › Trusted publishing: organization
`qrcode-ai-com`, repository `qrcode-barcode-scanner-rust`, workflow
`npm-pi-publish.yml`, environment `npm-pi`, action `npm publish`. npm drops a publisher
that has published nothing within two days. One commit moves the version of
`integrations/pi/package.json`, the first entry of its `CHANGELOG.md` and, when a new
MCP server is public, the pinned dependency and the versions its README names:

```bash
python3 scripts/test-pi-release.py
python3 scripts/check-publish-guards.py
python3 scripts/pi-release.py pack --out /tmp/npm-pi
git tag -a pi-vX.Y.Z <commit> -m 'pi package X.Y.Z'
git push origin pi-vX.Y.Z
```

### Python plugin packages

A Python plugin package lives under `integrations/` and is numbered after
itself, under its own tag; the engine's releases stay as published. It carries
the published engine one of two ways. The napari plugin
`napari-qrcode-barcode-scanner` installs the engine wheel
`qrcode-barcode-scanner` at the exact version it pins and ships no engine of
its own; its tag is `napari-vX.Y.Z`. The JupyterLab extension
`jupyterlab-qrcode-barcode-scanner` is a prebuilt labextension: one wheel that
holds the built frontend, which bundles the published WebAssembly module of
`@qrcode-ai-com/qrcode-barcode-scanner-wasm` at the exact version its
`package.json` pins, so it installs no engine wheel; with engine 0.14.0 it is
distributed under `MIT AND Apache-2.0` and carries the engine's
`LICENSE-APACHE-2.0` and GS1 `NOTICE` beside its `LICENSE` (with engines 0.12.x
it was `MIT`). Its version is the one of its `package.json` and
its tag is `jupyterlab-vX.Y.Z`. Each folder's `LISTING.md` lists what its
listing reads (the napari hub, JupyterLab's Extension Manager) and the steps
below with every value filled in.

`.github/workflows/python-plugins-publish.yml` runs on those tags or a
dispatch, with one build job and one publishing job per plugin. The build job
(`napari-build`, `jupyterlab-build`) reads only: it runs the gate in dry-run
form, builds the sdist and the wheel with
`scripts/python-plugin-release.py build`, which prints each file's sha256 and
records the digest of that list as its output, runs `twine check --strict`,
then the Python host kit's clean consumer
(`scripts/python-host-consumer.py run`) on the wheel in a new environment and
the mixed sample in the three profiles: for napari the plugin's tests with
napari, for JupyterLab the wheel with JupyterLab, started headless, scanned
through the panel and the file browser in Chrome. Then the uninstall, the
imports that must fail and, for JupyterLab, a JupyterLab that no longer lists
the extension. `jupyterlab-build` first builds the labextension from the
lockfile (`npm ci`, `npm test`, `npm run build:prod`, which refuses a bundle
whose WebAssembly module is not the published one), and its inspection holds
the wheel to that module: the served `package.json` at this version, the
`install.json` that names the project, one `.wasm` file whose SHA-256 is the
one `licenses/ENGINE.json` records, the same record in the wheel's license
files, and no engine wheel in its requirements. The build job uploads
`napari-dist` or `jupyterlab-dist`. On its own tag only, the publishing job
(`napari-publish` in the protected environment `pypi-napari`,
`jupyterlab-publish` in `pypi-jupyterlab`) runs with `contents: read` and
`id-token: write` only. It runs the gate first (the tag must name the version
the plugin states), downloads its artifact once with `digest-mismatch:
error`, re-inspects those two files against the build job's digest, compares
them with what PyPI already serves at that version (`pypi-live`), and uploads
them with the same pinned `pypa/gh-action-pypi-publish` as `python.yml`,
through OIDC: no token is stored. A dispatch builds and judges, and stops
before PyPI. `scripts/check-publish-guards.py` holds every publishing job of
that workflow to its row of `PYPI_PLUGINS`: a next plugin is one row there,
one in `PLUGINS` of `scripts/python-plugin-release.py` and its two jobs.

**Owner steps, once per plugin.** On PyPI, add a pending trusted publisher
for the project: owner `qrcode-ai-com`, repository
`qrcode-barcode-scanner-rust`, workflow `python-plugins-publish.yml`, and

| Project | Environment | Tags |
|---|---|---|
| `napari-qrcode-barcode-scanner` | `pypi-napari` | `napari-v*` |
| `jupyterlab-qrcode-barcode-scanner` | `pypi-jupyterlab` | `jupyterlab-v*` |

Create the environment: deployment tags of its pattern only, the owner as
its required reviewer, no administrator bypass, no secret. Add the pattern to
the tag ruleset of distribution tags.

**Each release.** Merge the change to `main`, with the plugin's integration
workflow green on its pull request (`integration-python-hosts` for napari,
`integration-jupyterlab` for JupyterLab) and the README's status saying it is
on PyPI. Tag the merged commit and push the tag
(`git tag -a napari-v0.1.0 <commit> -m 'napari plugin 0.1.0'`, then
`git push origin napari-v0.1.0`; `jupyterlab-v0.1.0` with
`'JupyterLab extension 0.1.0'` the same way), approve the publishing job once
its build job is green, then read back the project page on PyPI and the
listing as `LISTING.md` says (the napari hub and napari's plugin manager;
for JupyterLab, a pip install, then the Extension Manager of JupyterLab 4.7 or later, which
finds the extension by its full name, `jupyterlab-qrcode-barcode-scanner`). A file on PyPI is
immutable: a mistake is a new plugin version and a new tag.

## PHP package — its own repository

The PHP package of `bindings/php` is published on Packagist as
`qrcode-ai-com/qrcode-barcode-scanner` since 20 November 2026: version 0.11.0,
the mirror's tag `v0.11.0` at commit `7cad46f`. Packagist reads
`composer.json` at the root of a repository and Composer downloads that whole
repository, so the package is served from
`qrcode-ai-com/qrcode-barcode-scanner-php`. That repository holds nothing
written by hand:

```bash
python3 scripts/stage-php-package.py stage --revision <commit> --out <empty directory>
python3 scripts/stage-php-package.py verify <directory>
```

`stage` reads the package from git at that commit, never from the working
tree, and writes the whole tree: the package, the workflow of
`bindings/php/mirror/`, the two images its tests scan, the licence, a
`.gitattributes` that keeps the tests out of the archive Composer downloads,
and `SOURCE.json`, which names the commit and the sha256 of every file. This
repository's own tree may carry no `export-ignore` entry, which is why that
file is written by the stage. `verify` stages the commit `SOURCE.json` names
and compares: same files, same bytes, nothing else. The mirror runs it on
every push.

To change the package, change `bindings/php` here, merge, stage the merged
commit and replace the mirror's tree with the result in one commit. A version
of the package is a tag `vX.Y.Z` in the mirror. Only the owner creates it.
The package was listed from the owner's packagist.org sign-in. The mirror has a
GitHub hook to Packagist since 22 November 2026, which reads each push. If a new
tag is not on the package page a few minutes later, the owner presses Update
there.

The owner decided on 11 November 2026 that the package is numbered after the
engine it drives: its first version is 0.11.0, and its minimum PHP is 8.2. A
package accepts more than that engine: `Scanner::SUPPORTED_ENGINE` is the
oldest line it accepts, and it accepts every later release of the same major
version. An engine release therefore needs no package release, in either
order; cut one when the package itself or its README changed. The versions
published before this rule accept their own engine line only, so their users
update the package once. Raise `SUPPORTED_ENGINE` only when the package starts
to read a key that line does not print, together with `OLDEST_VERSION` and
`OLDEST_CHECKSUMS` in `.github/workflows/php-adapter.yml` and
`bindings/php/mirror/tests.yml`. A package version is cut from a mirror commit
whose `SOURCE.json` names a merged commit of this repository, after that mirror
commit's workflow is green. `distribution/README.md` lists the package only once
Packagist serves it and a consumer installed from Packagist has passed.

## Go package — its own repository

The Go package of `bindings/go` starts the installed
`qrscan` command and holds no decoder: the owner chose that route on
11 November 2026, after a WebAssembly build of the engine run inside the Go
process gave the same reports about twenty times slower. A Go module is
fetched from the root of a repository at a tag, so the package is served from
`qrcode-ai-com/qrcode-barcode-scanner-go`, and its module path is
`github.com/qrcode-ai-com/qrcode-barcode-scanner-go`. That repository holds
nothing written by hand:

```bash
python3 scripts/stage-go-package.py stage --revision <commit> --out <empty directory>
python3 scripts/stage-go-package.py verify <directory>
```

`stage` reads the package from git at that commit, never from the working
tree, and writes the whole tree: the package, the workflow of
`bindings/go/mirror/`, the two images its tests scan under `testdata/`, a
directory the Go tools skip, the licence, which pkg.go.dev reads at the root,
and `SOURCE.json`, which names the commit and the sha256 of every file.
`verify` stages the commit `SOURCE.json` names and compares: same files, same
bytes, nothing else. The mirror runs it on every push.

To change the package, change `bindings/go` here, merge, stage the merged
commit and replace the mirror's tree with the result in one commit. A version
of the package is a tag `vX.Y.Z` in the mirror, and only the owner creates
it. No account and no upload exist for Go: the public module proxy fetches
the tag the first time someone asks for it, and pkg.go.dev lists the package
from the proxy. A version the proxy has served cannot be replaced, so a tag
is never moved or reused.

The owner decided on 11 November 2026 that the package is numbered after the
engine it drives, like the PHP package: its first version is 0.11.0. It accepts
the same engines by the same rule: `SupportedEngine` is the oldest line, and it
moves only with `OLDEST_VERSION` and `OLDEST_CHECKSUMS` in
`.github/workflows/go-adapter.yml` and `bindings/go/mirror/tests.yml`. A
package version is cut from a mirror commit whose `SOURCE.json` names a merged
commit of this repository, after that mirror commit's workflow is green.
`distribution/README.md` lists the package only once the proxy serves the tag
and a consumer that ran `go get` from an empty module has passed.

Version 0.11.0 was tagged on 11 November 2026, on the mirror commit staged from
`e0d5b12`. The install lines of `bindings/go/README.md` and
`bindings/php/README.md` name no version, so a README frozen at a tag never
installs an older package than its own. After each new tag, move the rest in
one pull request here: `MODULE_VERSION` of the `go-module` job of
`.github/workflows/destination-acceptance.yml` together with
`MODULE_ENGINE_TAG` and `MODULE_ENGINE_SUMS`, an engine release that version
accepts, and the row of `distribution/README.md`. The job then proves the new
version from the proxy on three systems. After a tag of the PHP package, move
`PACKAGIST_VERSION` of the `packagist-package` job in the same way.

## OCI container image — unchanged public CLI inputs

The image `ghcr.io/qrcode-ai-com/qrcode-barcode-scanner` repackages the public
Linux CLI archives of an engine release without recompilation, under its own
`oci-v` tag. No Docker Hub upload and no `latest` tag are part of it.

### Publish an image, step by step

1. Prepare the recipe folder `distribution/docker/vX.Y.Z` on a pull request.
   `distribution-checks` builds and judges it on both architectures. The labels of the
   Dockerfile are the texts of the package page and of Artifact Hub, and the checks of
   `verify.py` name them. The current image keeps the base's vendor and author, and a home
   address that redirects; the folder of the next version starts from these four:

   ```dockerfile
   org.opencontainers.image.description="Read QR codes and barcodes in image files with Docker. Offline, JSON output, for Linux AMD64 and ARM64."
   org.opencontainers.image.url="https://qrcode-ai.com/en-US/qr-code-scanner/docker"
   org.opencontainers.image.vendor="QR Code AI"
   org.opencontainers.image.authors="QR Code AI <contact@qrcode-ai.com>"
   ```
2. After the merge, dispatch `distribution-checks` on `main`. Its two artifacts are kept
   14 days, and an expired artifact is never replaced by a rebuild of another commit.
3. Freeze that run:
   `python3 scripts/freeze-oci-release.py --version X.Y.Z --previous A.B.C --run RUN`.
   It writes the record (`release-X.Y.Z.json`), its publisher, and points
   `oci-publish.yml` and its guard at them. With `--compare` it rebuilds an existing
   record from its run and must find the same file. The texts come from the labels of the
   built images; the Artifact Hub category and keywords are `LISTING_VALUES` in the script,
   which also names the two mirrors of the image. Add `--security` when the version repairs a
   vulnerability: Artifact Hub then marks it as a security update.
4. Merge that record, then tag the merge commit `oci-vX.Y.Z` before the next version bump:
   the publisher compares the workspace version and ten pinned files with the record. The
   tag run waits for the `container` environment, then pushes `X.Y.Z-amd64`,
   `X.Y.Z-arm64` and the index `X.Y.Z` last.
   When a tag run stops before it pushes anything, the tag stays where it is: repair the
   record, freeze it with `--attempt 2`, and tag that merge commit `oci-vX.Y.Z-r2`.
5. Dispatch **public-pull** on the tag. The image is public once both anonymous
   consumers pass.
6. Write the digest of the index in `published.json`, point the weekly
   `image-advisories` job and `destination-acceptance.yml` at the new image, and add the
   tag to the repository in the Artifact Hub control panel.

### OCI 0.16.0 — the current image

The [0.16.0 recipe](distribution/docker/v0.16.0/README.md) repackages the public
`v0.16.0` Linux CLI archives, `MIT AND Apache-2.0 AND ISC`, on the base index of 21 December 2026.
It is made as the image before it is. The build on `main` at `2ff9fd21` found no known
vulnerability: run `52208504174`, AMD64 artifact `18015471351`, ARM64 artifact `18014982075`. The
[record](distribution/docker/v0.16.0/release-0.16.0.json) names them.

Published on 28 December 2026: the `oci-v0.16.0`
[tag run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/52214732281)
pushed index `sha256:f6e9155492fbd6f49270aeaa822ab763c56ab4469b2b00e5ffa45c744847619a`
(AMD64 manifest `sha256:a5c3b9a0c8f7fb0b081db24c33277755438e2c188f39eee6c9b5f6b718f68411`, ARM64 manifest
`sha256:7e060647755c77970d1b9ff06f3a89c1dcee6b98a0179eba0251b6a389fbe226`) under the tag `0.16.0`.
The **public-pull** [dispatch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/52216460824) passed on both
native architectures. `published.json` records the index, and the weekly `image-advisories` job
scans this image through this recipe folder.

### OCI 0.15.0 — the previous image, retained

The [0.15.0 recipe](distribution/docker/v0.15.0/README.md) repackages the public
`v0.15.0` Linux CLI archives, `MIT AND Apache-2.0 AND ISC`, on the base index of 21 December 2026.
It is made as the image before it is, with the three published crates as its source. The build on
`main` at `a4676470` found no known vulnerability: run `51966611463`, AMD64 artifact
`17919051817`, ARM64 artifact `17919580358`. The
[record](distribution/docker/v0.15.0/release-0.15.0.json) names them.

The tag `oci-v0.15.0` stopped before it pushed anything: its publisher did not know the third
license of the image. Published on 26 December 2026 from the second tag: the `oci-v0.15.0-r2`
[tag run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/51975921990)
pushed index `sha256:96c00eb8fa9b5f36741eee3870be6297183867af056d995db42738f802dfc45c`
(AMD64 manifest `sha256:90637bf834769460e907d6803da5b28755595c70d2d17aa85b087a83251ce3cb`, ARM64 manifest
`sha256:98468b6fc459f48f408c6d91947af583fc989bd976a08aa7508a74cda6893b5b`) under the tag `0.15.0`.
The **public-pull** [dispatch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/51976160835) passed on both
native architectures.

### OCI 0.14.2 — the previous image, retained

The [0.14.2 recipe](distribution/docker/v0.14.2/README.md) repackages the public
`v0.14.2` Linux CLI archives, `MIT AND Apache-2.0`, on the base index of 21 December 2026.
Its C library packages are `glibc` 2.44-r39. It carries the three published crates as its source,
and no archive of the repository. The build on `main` at
`1fcdcabd` ran 52 commands and 40 profile runs per
architecture and found no known vulnerability: run `51685879212`, AMD64 artifact
`17808699834`, ARM64 artifact `17809121285`. The
[record](distribution/docker/v0.14.2/release-0.14.2.json) names them.

Published on 25 December 2026: the `oci-v0.14.2` [tag run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/51699491047)
pushed index `sha256:aac3caf56e3e174a996b8a767da654f662a60af95b23d624427a25832d1dd682`
(AMD64 manifest `sha256:6dffd5410b7a3b95be101e6591aea2bbe39ef9941a290e5252c315530f36ebfd`, ARM64 manifest
`sha256:b22b88a6e88fa0711dc0ea52bbf41520a795116d46225380285192792cbec595`) under the tag `0.14.2`.
The **public-pull** [dispatch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/51700052216) passed on both
native architectures.

### OCI 0.14.1 — the previous MIT AND Apache-2.0 image, retained

The [0.14.1 recipe](distribution/docker/v0.14.1/README.md) repackages the public
`v0.14.1` Linux CLI archives, `MIT AND Apache-2.0`, on the base index of 21 December 2026.
Its C library packages are `glibc` 2.44-r39. The build on `main` at
`89b0f021fefa68b82800b62011ffc4eac76312cf` ran 52 commands and 40 profile runs per
architecture and found no known vulnerability: run `51018343314`, AMD64 artifact
`17530271817`, ARM64 artifact `17528039330`. The
[record](distribution/docker/v0.14.1/release-0.14.1.json) names them.

Published on 22 December 2026: the `oci-v0.14.1` [tag run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/51034629361)
pushed index `sha256:a16119a7bbe956c4259a34dbe11ef37f39081db69d855b90a6bdfbf50588baa3`
(AMD64 manifest `sha256:4d73e78187523a7d576ebb0fc39350085d1974b2dd6733ad9b8e71db75b0669f`, ARM64 manifest
`sha256:8fdf7c07eb1a18979fa52e34f80b25d7c8661306b008f43b51c2d55e283c0b71`) under the tag `0.14.1`.
The **public-pull** [dispatch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/51036877633) passed on both
native architectures. `published.json` records the index. The weekly `image-advisories` job
scanned this image until 25 December 2026, and scans the image above since.

### OCI 0.14.0 — the previous MIT AND Apache-2.0 image, retained

The [0.14.0 recipe](distribution/docker/v0.14.0/README.md) repackages the public
`v0.14.0` Linux CLI archives, `MIT AND Apache-2.0`, on the base index of 19 December 2026.
Its C library packages are `glibc` 2.44-r38, which fix the two advisories found in the
previous image. The build on `main` at `0ed7558bcb7d27fa5812d8504e08a03e0cf6074b` ran
52 commands and 40 profile runs per architecture and found no known vulnerability:
run `50913585607`, AMD64 artifact `17487575239`, ARM64 artifact
`17484979936`. The [record](distribution/docker/v0.14.0/release-0.14.0.json) names
them.

Published on 21 December 2026: the `oci-v0.14.0` [tag run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/50918915229)
pushed index `sha256:0fc631bf9cd73b3867538fad3a3a4370d794e91f6c7a663574a85a1b71e0762a`
(AMD64 manifest `sha256:517c573d4e36ba0f2b60b967c0d4b927ad7271c208b7fa73877ed27cb9239635`, ARM64 manifest
`sha256:fc555952333cc26ef69671b97a0e944767414c0ba5748c15779d9f238a3620cc`) under the tag `0.14.0`. Its first attempt failed on the
ARM64 upload with `unknown blob`, an answer of the registry; the failed job alone was run again and
completed the set. Run a stopped publication again the same way: it verifies what is already there
and never replaces it. The **public-pull** [dispatch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/50921662604) passed on both
native architectures. `published.json` records the index. The weekly `image-advisories` job
scanned this image until 22 December 2026, and scans the image above since.

### OCI 0.13.0 — the previous MIT AND Apache-2.0 image, retained

The [0.13.0 recipe](distribution/docker/v0.13.0/README.md) repackages the public
`v0.13.0` Linux CLI archives, `MIT AND Apache-2.0`, on the base index of the
previous image: the C library and neither a shell nor a package manager, its
three C library packages at `glibc` 2.44-r31. The GS1 `NOTICE` of the release
archives is installed beside `LICENSE`, `LICENSE-APACHE-2.0` and
`THIRD-PARTY.md`. Its input manifest pins both binaries, the public SHA256SUMS,
the source archive, both crates, the index of the base image with its seven
packages, and the scanner image.
The native `distribution-checks` AMD64/ARM64 matrix, dispatched on `main` at
`56c0dd1a01bc8bf13e36e59c131f47fd40792842`, prepared the context, executed the shared truth and the mixed
QR/Code 128 profiles (35 truth inputs, 39 profile runs and 51 CLI commands per
architecture, two of them on the `--formats` option), read the file system of
each image from the host, refused any known vulnerability in it (the pinned
Trivy listed none on either platform that day), and exported each tested
image once as `qrscan-oci0130-<architecture>`: run `48587626407`, AMD64 artifact
`16426475350`, ARM64 artifact `16424476821`.

The frozen [0.13.0 BOM](distribution/docker/v0.13.0/release-0.13.0.json) names
that run, its packaging revision, both artifacts with their ZIP digests, config
IDs, raw layers and binary hashes, and the hashes of the recipe, verifier, scan
gate, workflow and consumer truth (the recipe README is left out: it records the
publication). Each artifact holds the scan receipt of its image beside the
consumer receipt; the publisher refuses an artifact whose scan receipt is not a
pass with zero findings for that image.
Engine source is the commit of the `v0.13.0` tag; the image label
`org.opencontainers.image.licenses` is `MIT AND Apache-2.0`.

The index of this image carries the Artifact Hub listing keys
(`index_annotations`), as the index of the previous image does: creation time
`2026-12-10T16:02:32.911658006Z`, the build time of the later of the two images,
`MIT AND Apache-2.0`, vendor, keywords, logo, maintainer and
`distribution/artifacthub/LISTING.md` at `56c0dd1a01bc8bf13e36e59c131f47fd40792842`. The
version tag `0.13.0` is therefore its own listing tag; the images keep only the
eight OCI labels. `oci-publish.yml` consumes this BOM through
`distribution/docker/v0.13.0/publish.py`: default dispatch **inspect** runs only
the read-only native inspectors; the publisher
needs the exact `oci-v0.13.0` tag, the `container` environment and a fresh
in-job reinspection before ephemeral `github.token` authentication. It pushes
`0.13.0-amd64`, `0.13.0-arm64`, then the index `0.13.0` last, so the newest
package version is the version tag. After upload, dispatch **public-pull** on the
same tag; both native anonymous consumers must pass before public delivery is
claimed. Then add the tag `0.13.0` to the repository in the Artifact Hub control
panel, record the digest of the published index in `published.json` of the
recipe folder, and point the weekly `image-advisories` job of `deep-checks` at
this recipe folder: from then on it scans this image again, because a scan is of
its day. Producer artifacts have 14-day retention; expiry is not authority to
substitute a rebuild.

The publisher compares the tagged tree with the BOM: the workspace version must
equal the BOM version, and the ten pinned files must hash to their recorded
values. The `oci-v` tag therefore goes on a commit of `main` that holds this BOM
and leaves those files unchanged, before the next version bump.

Published on 10 December 2026: the `oci-v0.13.0` [tag run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/48615406264)
pushed index `sha256:4fad14ab9968fef23603a167a80fc327b0fac30140a973744734a3185bc23a8a`
(AMD64 manifest `sha256:cf0f537c2e021d5771e851ec034baf32ffa3056b834611f75d6764a8cf62f3c4`, ARM64 manifest
`sha256:e6df3ef80afaf067e4922073e04e458ce948ce10a50c5a6c26de88934bdeb6d6`) under the tag `0.13.0`, after
`0.13.0-amd64` and `0.13.0-arm64`. Its receipt is the `qrscan-oci-published`
artifact of that run. The **public-pull** [dispatch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/48615973796) passed
on both native architectures; its receipts are `qrscan-oci-public-<architecture>`.
`published.json` records the index, and the weekly `image-advisories` job of
`deep-checks` scans this image again through this recipe folder. When this
publication was recorded, the tag `0.13.0` was not yet added to the repository
in the Artifact Hub control panel, so Artifact Hub still listed the previous
image as its latest version.

### OCI 0.12.3 — the last image under MIT alone, retained

The [0.12.3 recipe](distribution/docker/v0.12.3/README.md) repackages the public
`v0.12.3` Linux CLI archives, MIT, on the base of the 0.12.2 image at a later
index: the C library and neither a shell nor a package manager, its three
C library packages at `glibc` 2.44-r31. Its input manifest pins both binaries,
the public SHA256SUMS, the source archive, both crates, the index of the base
image with its seven packages, and the scanner image.
The native `distribution-checks` AMD64/ARM64 matrix, dispatched on `main` at
`733e31d5e20d275a275d1d7da10252c1496e8f0a`, prepared the context, executed the shared truth and the mixed
QR/Code 128 profiles (35 truth inputs, 39 profile runs and 51 CLI commands per
architecture, two of them on the `--formats` option), read the file system of
each image from the host, refused any known vulnerability in it (the pinned
Trivy listed none on either platform that day), and exported each tested
image once as `qrscan-oci0123-<architecture>`: run `47000081494`, AMD64 artifact
`15670050678`, ARM64 artifact `15669266544`.

The frozen [0.12.3 BOM](distribution/docker/v0.12.3/release-0.12.3.json) names
that run, its packaging revision, both artifacts with their ZIP digests, config
IDs, raw layers and binary hashes, and the hashes of the recipe, verifier, scan
gate, workflow and consumer truth (the recipe README is left out: it records the
publication). Each artifact holds the scan receipt of its image beside the
consumer receipt; the publisher refuses an artifact whose scan receipt is not a
pass with zero findings for that image.
Engine source is the commit of the `v0.12.3` tag; the image label
`org.opencontainers.image.licenses` is `MIT`.

The index of this image carries the Artifact Hub listing keys
(`index_annotations`), as the index of the previous image does: creation time
`2026-12-03T00:04:04.465510066Z`, the build time of the later of the two images,
MIT, vendor, keywords, logo, maintainer and
`distribution/artifacthub/LISTING.md` at `733e31d5e20d275a275d1d7da10252c1496e8f0a`. The
version tag `0.12.3` is therefore its own listing tag; the images keep only the
eight OCI labels.
Until the 0.13.0 retarget, `oci-publish.yml` consumed this BOM through
`distribution/docker/v0.12.3/publish.py`: default dispatch **inspect** runs only
the read-only native inspectors; the publisher
needs the exact `oci-v0.12.3` tag, the `container` environment and a fresh
in-job reinspection before ephemeral `github.token` authentication. It pushes
`0.12.3-amd64`, `0.12.3-arm64`, then the index `0.12.3` last, so the newest
package version is the version tag. After upload, dispatch **public-pull** on the
same tag; both native anonymous consumers must pass before public delivery is
claimed. Then add the tag `0.12.3` to the repository in the Artifact Hub control
panel, record the digest of the published index in `published.json` of the
recipe folder, and point the weekly `image-advisories` job of `deep-checks` at
this recipe folder: from then on it scans this image again, because a scan is of
its day. Producer artifacts have 14-day retention; expiry is not authority to
substitute a rebuild.

The publisher compares the tagged tree with the BOM: the workspace version must
equal the BOM version, and the ten pinned files must hash to their recorded
values. The `oci-v` tag therefore goes on a commit of `main` that holds this BOM
and leaves those files unchanged, before the next version bump.

Published on 3 December 2026: the `oci-v0.12.3` [tag run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/47004404418)
pushed index `sha256:1fe763719807406b94eb3abd0fd419e99a1ef4e0c50fec7b4f625fb86e99bcab`
(AMD64 manifest `sha256:6a16caa8e6bc9025752f0d9f3408486ed7a092b00441e7f06e81d63fc5d3f081`, ARM64 manifest
`sha256:bfe6215c441b1b2213d3ef1e4e6250ef795706f6905e3425e4bfe7a38f09664f`) under the tag `0.12.3`, after
`0.12.3-amd64` and `0.12.3-arm64`. Its receipt is the `qrscan-oci-published`
artifact of that run. The **public-pull** [dispatch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/47004815404) passed
on both native architectures; its receipts are `qrscan-oci-public-<architecture>`.
`published.json` records the index, and the weekly `image-advisories` job of
`deep-checks` scans this image again through this recipe folder. The tag `0.12.3`
was added to the repository in the Artifact Hub control panel the same day, at
about 11:44 UTC, as an immutable tag like the earlier version tags; the next tracker
pass listed 0.12.3 as the latest version of the package, read from the public API
at 12:03 UTC. From 10 December 2026 that job scans the 0.13.0 image instead,
which is built on the same base index with the same seven packages; on that
date the same scanner listed no finding on this image.

### OCI 0.12.2 — the first image with no shell, retained

The [0.12.2 recipe](distribution/docker/v0.12.2/README.md) repackages the public
`v0.12.2` Linux CLI archives, MIT, on a base that holds the C library and neither
a shell nor a package manager. Its input manifest pins both binaries, the
public SHA256SUMS, the source archive, both crates, the index of the base image
with its seven packages, and the scanner image.
The native `distribution-checks` AMD64/ARM64 matrix, dispatched on `main` at
`b2a9dc2259faaaeee8439e895ffb4fece372e621`, prepared the context, executed the shared truth and the mixed
QR/Code 128 profiles (35 truth inputs, 39 profile runs and 51 CLI commands per
architecture, two of them on the `--formats` option), read the file system of
each image from the host, refused any known vulnerability in it (the pinned
Trivy listed none on either platform that day), and exported each tested
image once as `qrscan-oci0122-<architecture>`: run `46053605099`, AMD64 artifact
`15226060024`, ARM64 artifact `15225691453`.

The frozen [0.12.2 BOM](distribution/docker/v0.12.2/release-0.12.2.json) names
that run, its packaging revision, both artifacts with their ZIP digests, config
IDs, raw layers and binary hashes, and the hashes of the recipe, verifier, scan
gate, workflow and consumer truth (the recipe README is left out: it records the
publication). Each artifact holds the scan receipt of its image beside the
consumer receipt; the publisher refuses an artifact whose scan receipt is not a
pass with zero findings for that image.
Engine source is the commit of the `v0.12.2` tag; the image label
`org.opencontainers.image.licenses` is `MIT`.

The index of this image carries the Artifact Hub listing keys
(`index_annotations`), as the index of the previous image does: creation time
`2026-11-27T19:01:10.229552395Z`, the build time of the later of the two images,
MIT, vendor, keywords, logo, maintainer and
`distribution/artifacthub/LISTING.md` at `b2a9dc2259faaaeee8439e895ffb4fece372e621`. The
version tag `0.12.2` is therefore its own listing tag; the images keep only the
eight OCI labels.
Until the 0.12.3 retarget, `oci-publish.yml` consumed this BOM through
`distribution/docker/v0.12.2/publish.py`: default dispatch **inspect** runs only
the read-only native inspectors; the publisher
needs the exact `oci-v0.12.2` tag, the `container` environment and a fresh
in-job reinspection before ephemeral `github.token` authentication. It pushes
`0.12.2-amd64`, `0.12.2-arm64`, then the index `0.12.2` last, so the newest
package version is the version tag. After upload, dispatch **public-pull** on the
same tag; both native anonymous consumers must pass before public delivery is
claimed. Then add the tag `0.12.2` to the repository in the Artifact Hub control
panel, and record the digest of the published index in `published.json` of the
recipe folder: from then on the weekly `image-advisories` job of `deep-checks`
scans the published image again, because a scan is of its day. Producer
artifacts have 14-day retention; expiry is not authority to substitute a
rebuild.

The publisher compares the tagged tree with the BOM: the workspace version must
equal the BOM version, and the ten pinned files must hash to their recorded
values. The `oci-v` tag therefore goes on a commit of `main` that holds this BOM
and leaves those files unchanged, before the next version bump.

Published on 28 November 2026: the `oci-v0.12.2` [tag run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/46152621680)
pushed index `sha256:fbf5c619343241a7e5273225178dbc8a10447c5dce313f3a67bb2bfe59ac1479`
(AMD64 manifest `sha256:47123b2da3d0de07ac479b784f6a1330ac08259b302b7e0347f2f3f7ae9d90ed`, ARM64 manifest
`sha256:9a904855232fa0484fd271bcd544678393908ad58517ce8c7ff6eea8cad6a975`) under the tag `0.12.2`, after
`0.12.2-amd64` and `0.12.2-arm64`. Its receipt is the `qrscan-oci-published`
artifact of that run. The **public-pull** [dispatch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/46152851945) passed
on both native architectures; its receipts are `qrscan-oci-public-<architecture>`.
`published.json` records the index, so the weekly `image-advisories` job scans
this image again. On that date the tag `0.12.2` was not yet added to the
repository in the Artifact Hub control panel, so Artifact Hub still listed the
previous image as its latest version. From 3 December 2026 that job scans the
0.12.3 image instead: on 2 December the same scanner listed `CVE-2026-124024` on
the three `glibc` 2.44-r29 packages of this image, on both platforms.

### OCI 0.12.1 — the last image on a Debian base, retained

The [0.12.1 recipe](distribution/docker/v0.12.1/README.md) repackages the public
`v0.12.1` Linux CLI archives, MIT. Its input manifest pins both binaries, the
public SHA256SUMS, the source archive, both crates and the Debian runtime index.
The native `distribution-checks` AMD64/ARM64 matrix, dispatched on `main` at
`cb120cd59d59346a6204df6217ad8c45f11e9b52`, prepared the context, executed the shared truth and the mixed
QR/Code 128 profiles (35 truth inputs, 39 profile runs and 51 CLI commands per
architecture, two of them on the `--formats` option), and exported each tested
image once as `qrscan-oci0121-<architecture>`: run `45913692147`, AMD64 artifact
`15160828462`, ARM64 artifact `15161600741`.

The frozen [0.12.1 BOM](distribution/docker/v0.12.1/release-0.12.1.json) names
that run, its packaging revision, both artifacts with their ZIP digests, config
IDs, raw layers and binary hashes, and the hashes of the recipe, verifier,
workflow and consumer truth (the recipe README is left out: it records the
publication).
Engine source is the commit of the `v0.12.1` tag; the image label
`org.opencontainers.image.licenses` is `MIT`.

The index of this image carries the Artifact Hub listing keys
(`index_annotations`), as the index of the previous image does: creation time
`2026-11-26T23:55:16.711795279Z`, the build time of the later of the two images,
MIT, vendor, keywords, logo, maintainer and
`distribution/artifacthub/LISTING.md` at `cb120cd59d59346a6204df6217ad8c45f11e9b52`. The
version tag `0.12.1` is therefore its own listing tag; the images keep only the
eight OCI labels.
Until the 0.12.2 retarget, `oci-publish.yml` consumed this BOM through
`distribution/docker/v0.12.1/publish.py`: default dispatch **inspect** runs only
the read-only native inspectors; the publisher
needs the exact `oci-v0.12.1` tag, the `container` environment and a fresh
in-job reinspection before ephemeral `github.token` authentication. It pushes
`0.12.1-amd64`, `0.12.1-arm64`, then the index `0.12.1` last, so the newest
package version is the version tag. After upload, dispatch **public-pull** on the
same tag; both native anonymous consumers must pass before public delivery is
claimed. Then add the tag `0.12.1` to the repository in the Artifact Hub control
panel. Producer artifacts have 14-day retention; expiry is not authority to
substitute a rebuild.

The publisher compares the tagged tree with the BOM: the workspace version must
equal the BOM version, and the nine pinned files must hash to their recorded
values. The `oci-v` tag therefore goes on a commit of `main` that holds this BOM
and leaves those files unchanged, before the next version bump.

Published on 27 November 2026: the `oci-v0.12.1` [tag run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/45918280379)
pushed index `sha256:1d9f3a3985b7198a8a2f3437289f2190735c550d9ef46baebc494e7e13142558`
(AMD64 manifest `sha256:d697bef525e7de81b17e77cc8a3cadb907f0f8083d9541cd40880d07a99b37e4`, ARM64 manifest
`sha256:7307b11160317d32b95abb5a93bea12a5b55408e993a5b8c4302fb4982f942df`) under the tag `0.12.1`, after
`0.12.1-amd64` and `0.12.1-arm64`. Its receipt is the `qrscan-oci-published`
artifact of that run. The **public-pull** [dispatch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/45918697977) passed
on both native architectures; its receipts are `qrscan-oci-public-<architecture>`.
On that date the owner had not yet added this tag to the repository in the
Artifact Hub control panel, so Artifact Hub still listed the previous image as
its latest version.

### OCI 0.12 — the first MIT image, retained

The [0.12 recipe](distribution/docker/v0.12/README.md) repackages the public
`v0.12.0` Linux CLI archives, MIT. Its input manifest pins both binaries, the
public SHA256SUMS, the source archive, both crates and the Debian runtime index.
The native `distribution-checks` AMD64/ARM64 matrix, dispatched on `main` at
`6b03e6aca92b3186d4ecddfee3baf5c2a369fd3e`, prepared the context, executed the shared truth and the mixed
QR/Code 128 profiles (35 truth inputs, 39 profile runs and 49 CLI commands per
architecture), and exported each tested image once as
`qrscan-oci012-<architecture>`: run `45180020718`, AMD64 artifact `14820846459`, ARM64
artifact `14821475784`.

The frozen [0.12 BOM](distribution/docker/v0.12/release-0.12.0.json) names that
run, its packaging revision, both artifacts with their ZIP digests, config IDs,
raw layers and binary hashes, and the hashes of the recipe, verifier, workflow
and consumer truth (the recipe README is left out: it records the publication).
Engine source is the commit of the `v0.12.0` tag; the image label
`org.opencontainers.image.licenses` is `MIT`.

Unlike 0.11, the published index also carries the Artifact Hub listing keys
(`index_annotations`): creation time `2026-11-23T13:03:14.406718446Z`, MIT, vendor, keywords, logo,
maintainer and `distribution/artifacthub/LISTING.md` at `6b03e6aca92b3186d4ecddfee3baf5c2a369fd3e`. The
version tag `0.12.0` is therefore its own listing tag; the images keep only the
eight OCI labels.
Until the 0.12.1 retarget, `oci-publish.yml` consumed this BOM through
`distribution/docker/v0.12/publish.py` with the same gates as 0.11: default
dispatch **inspect** runs only the read-only native inspectors; the publisher
needs the exact `oci-v0.12.0` tag, the `container` environment and a fresh
in-job reinspection before ephemeral `github.token` authentication. It pushes
`0.12.0-amd64`, `0.12.0-arm64`, then the index `0.12.0` last, so the newest
package version is the version tag. After upload, dispatch **public-pull** on the
same tag; both native anonymous consumers must pass before public delivery is
claimed. Then add the tag `0.12.0` to the repository in the Artifact Hub control
panel. Producer artifacts have 14-day retention; expiry is not authority to
substitute a rebuild.

Published on 23 November 2026: the `oci-v0.12.0` [tag run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/45192905591)
pushed index `sha256:2fecdb3eb42c436c8e6cbecf6d74a53412821563808dae9cd4e4e62af24388fc`
(AMD64 manifest `sha256:e3bd1cec865b1cc9cdb2b94507860c91cfd234174b0e46d7db617af76a91a3d4`, ARM64 manifest
`sha256:d9549d1aef921e6b915a06d1b009783f5a5d35a630923b26473c697f2fd2124a`) under the tag `0.12.0`, after
`0.12.0-amd64` and `0.12.0-arm64`. Its receipt is the `qrscan-oci-published`
artifact of that run. The **public-pull** [dispatch](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/45229648921) passed
on both native architectures; its receipts are `qrscan-oci-public-<architecture>`.

### OCI 0.11 — the AGPL image, retained

The separate [0.11 recipe](distribution/docker/v0.11/README.md) repackages the
public `v0.11.0` Linux CLI archives without recompilation. Its input manifest pins
both binaries, the public SHA256SUMS, corresponding source and official Debian
runtime index. The unprivileged `distribution-checks` native AMD64/ARM64 matrix
prepares a minimal context, executes the exact shared truth and mixed QR/Code 128
profiles, then exports the tested image once as `qrscan-oci011-<architecture>`.
A local emulated run is recorded as such and cannot qualify the native matrix.

The image target is `ghcr.io/qrcode-ai-com/qrcode-barcode-scanner`; no Docker Hub
upload is selected. A candidate export is not a frozen publication BOM. Record
the successful native producer run, official artifact IDs and digests first;
review a new 0.11 frozen BOM and publisher contract before creating its independent
OCI tag. The engine `v0.11.0` tag and release assets remain immutable. The 0.10
recipe/BOM/publisher and historical Docker Hub consumer below stay unchanged.

The frozen [0.11 BOM](distribution/docker/v0.11/release-0.11.0.json) names native
producer run `42063666939`, checked-out packaging revision
`1c015523547226f14cc7abc1931bb074786c32dc`, official AMD64 artifact `13432955505`
and ARM64 artifact `13430944709`, their verified ZIP digests, config IDs, raw
layers and binary hashes. Its two native consumers execute 35 truth inputs,
39 profile runs and 49 CLI commands each, including the mixed regressions in
fast/frame/full. Engine source remains `176ac96ef16ee330dbfc6ada10327d0b4e23a8b2`.

Until the 0.12 retarget, `oci-publish.yml` consumed that exact 0.11 BOM through
`distribution/docker/v0.11/publish.py`. Its default branch dispatch **inspect**
runs only read-only native inspectors. The publisher is still gated by the
independent exact `oci-v0.11.0` tag, `container` environment and a fresh in-job
reinspection before ephemeral `github.token` authentication. It never rebuilds
or installs the scanner and needs no permanent registry secret or new OIDC grant.
The registry index and architecture aliases must be absent or match the frozen
config and raw layers; a mismatch refuses all known writes. The publisher does
not update `latest`, Docker Hub, engine tags or CLI release assets. After actual
upload, make this named GHCR package public and dispatch **public-pull** on the
same OCI tag; both native anonymous consumers must succeed before public delivery
is claimed. Retain those receipts separately from producer and inspector results.
Producer artifacts have 14-day retention: complete this activation while those
exact artifacts are available; expiry is not authority to substitute a rebuild.

## HTTP service image

`distribution/http` is a small HTTP service around the published npm package
`@qrcode-ai-com/qrcode-barcode-scanner@0.16.0`: `POST /scan` answers with the
engine's report, unchanged. Its image runs Node.js 26 on Chainguard's
`cgr.dev/chainguard/node` (Wolfi, glibc), whose multi-platform index is pinned
by digest, and installs the engine and its six native packages from the
lockfile's sha512, so it compiles nothing. It is a packaging release with its
own version (`SERVICE_VERSION` in `server.mjs`, the same in `package.json` and
the `Dockerfile` label) and its own tag `http-v<version>`. The engine tag `v0.16.0`
and its packages stay as published.
Service 0.1.11 runs the engine 0.16.0, under
`MIT AND Apache-2.0 AND ISC`, which is also its image's license label.
Service 0.1.10 runs the engine 0.15.0, under
the same license.
Service 0.1.9 runs the engine 0.14.2, under
`MIT AND Apache-2.0`.
Service 0.1.8 runs the engine 0.14.1, under
the same license.
Service 0.1.7 runs the engine 0.14.0, under
the same license.
Service 0.1.6 runs the engine 0.13.0, under
the same license.
Service 0.1.5 runs the MIT engine 0.12.3.
Service 0.1.4 runs the MIT engine 0.12.2.
Service 0.1.3 runs the MIT engine 0.12.1.
Services 0.1.1 and 0.1.2 run the MIT
engine 0.12.0, and the image's license label is `MIT`; 0.1.2 scans a request
that names no mode with `fast` instead of `frame`. Service 0.1.0 ran the engine
0.11.0, which keeps its AGPL-3.0-or-later license, and no image of it was
published. A new engine needs its pins, its lockfile, its notices and the
constants of `scripts/stage-http-satellite.py` changed in one commit, and a new
engine license the label in the `Dockerfile` and `LABELS` in
`scripts/http-service-release.py` with them.
Chainguard's public image carries no Node.js version tag, only `latest` and
`latest-dev`, so the base is pinned as a digest of `latest`: a new base is a
new digest, whose Node.js version is read before it moves the `Dockerfile`,
`BASE` in `scripts/stage-http-satellite.py` and `NODE_IMAGE` in
`scripts/http-service-release.py` together. The recipe names the index
`sha256:707831aeb4f176a0acc04436a846375386fed235be646d51828ba1cce53afa52`,
`latest` on 25 December 2026, with Node.js 26.15.1 and npm 12.2.3-r6, which repairs
CVE-2026-144684: services 0.1.11 and 0.1.10 are built on it. Services 0.1.9 and 0.1.8 are built on
`sha256:002595199e4edacc1e5d4a8d5cdd926308e54194714b2675bd5ca542de6441fe`,
`latest` on 23 December 2026, with Node.js 26.15.1 and the npm before that repair, which
the running service never starts; the image 0.1.7 was built on
`sha256:cea8f53ea13b69521f845cf988e06b21c7b29ec7873e4d130706b6541c18b094`,
`latest` on 21 December 2026, with Node.js 26.15.1; the image 0.1.6 was built on
`sha256:f8c19753a1819a5bc20ba1a41ae7ff16f32b9f0a4ece8cce1f14529a4b20a100`,
`latest` on 11 December 2026, with Node.js 26.15.0; the image 0.1.5
was built on `sha256:d33f3c8d96a230358551e4fe707ea41aad4869cee6d139315e888daa455cda05`,
with Node.js 26.14.0, and the image 0.1.4 on
`sha256:74b28494d25c04046835cf2ebb354c992129f9c73a633f051090889d14e0b6f6`,
with Node.js 26.13.1. The published images 0.1.1, 0.1.2 and 0.1.3 run Node.js 22
on `node:22.22.2-bookworm-slim`, pinned by digest.

`scripts/stage-http-satellite.py` writes the folder as the tree of its own
repository, `qrcode-ai-com/qrcode-barcode-scanner-http`, with the test fixture
and a `SOURCE.json` that names the engine commit. Deploy hosts build that tree.
`.github/workflows/http-service.yml` builds the image from the same staged
tree, on Linux x64 and arm64 runners, and saves it with its sha256 and config
digest. Its consumers (`scripts/http-service-release.py consume`) run each
image fresh with a read-only root filesystem, no capability and no route out,
and with four times the engine's time budgets (`QRSCAN_HTTP_BUDGET_SCALE=4`,
recorded as `budget_scale` in the receipt) so that a slow runner does not cut
a scan, judge it from a second container with `distribution/http/test/consumer.mjs`
(the mixed QR code and Code 128 sample in fast, frame and full, raw and
multipart, and with no mode, which must run fast, exact payloads, every
refusal), check that it cannot reach the
network, then remove it. The same job then scans that saved image with Trivy,
pinned by digest (`http-service-release.py scan`): one known vulnerability of
any severity, a scan that did not see Node.js, glibc and the engine, or a
database older than 72 hours refuses the image, and `publish` refuses an image
without a clean scan receipt. When a base ages, the fix is a new digest of
`latest` and a new service version. `rehearse` pushes both judged images and their index
to a local registry and pulls them back, as the release does.

On a pull request or a dispatch, nothing more runs. On a tag `http-v*`,
`publish` runs in the protected environment `container-http`. It runs the gate
first (`http-service-release.py gate`: the tag must be `http-v` and the service
version, and the engine pin 0.14.2), downloads the images the consumers judged,
requires their sha256 and config digest to be the ones the consumers recorded,
then pushes them as `0.1.9-amd64` and `0.1.9-arm64` and their index as `0.1.9`
to `ghcr.io/qrcode-ai-com/qrcode-barcode-scanner-http` with the job's own
`github.token`, and reads each back. The index carries the images' own OCI labels
as its annotations: GitHub shows the description of a multi-platform image from
its index, never from its labels, so the package page of 0.1.7 and earlier has no
description. `publish` refuses two images with different labels, or with no
description of 1 to 512 characters. It never rebuilds, never moves `latest`
and holds `contents: read` and `packages: write` only.
`scripts/check-publish-guards.py` holds that job to this contract.

**Owner steps, once.** Create the environment `container-http`: deployment tags
`http-v*` only, no branch rule, `ThibautMelen` as its required reviewer, no
administrator bypass. Add `http-v*` to the tag ruleset of distribution tags.
Both are in place: the environment `container-http` holds these rules, and
`http-v*` is in the ruleset `distribution-tags-maintainer-only`.

**Each image.**

1. Merge the change to `main`, with `http-service.yml` green on its pull
   request.
2. Tag the merged commit and push the tag:
   `git tag -a http-v0.1.9 <commit> -m 'HTTP service 0.1.9'`, then
   `git push origin http-v0.1.9`.
3. Approve `publish` in the environment once the consumers are green. Its
   artifact `http-published` records the digests it pushed.
4. A new GitHub package starts private: in the package settings of
   `qrcode-barcode-scanner-http`, link it to this repository and make it
   public.
5. Signed out, pull `ghcr.io/qrcode-ai-com/qrcode-barcode-scanner-http:0.1.9`
   and compare its index digest with the receipt, and read the description on the
   package page. Only then may a README name the image as published.
6. Merge the change that names it: the version and the index digest in
   `distribution/http/README.md` and `distribution/README.md`, the version in the
   Make app's `LISTING.md` and `README.md`, and the publication record below. Then
   stage the satellite again from that commit of `main`
   (`python3 scripts/stage-http-satellite.py stage`): the deploy hosts build it.

**Published: 0.1.1, 24 November 2026.** The annotated tag `http-v0.1.1` is on
`383aa3d6448678af30e78440b86df7ee623f76de`, the merge of pull request #232. Its
[run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/45421056528)
passed the service tests, both images, both clean consumers, the three deploy
host profiles, the 1-Click Droplet on a fresh Ubuntu 24.04 and the local
registry rehearsal, then `publish`, approved in `container-http`, pushed
`ghcr.io/qrcode-ai-com/qrcode-barcode-scanner-http`. Its receipt
`http-published` records the index `0.1.1`,
`sha256:548a51fd038b0bbe1f77d0728c8a2d541ab6f8761f2f11cac77ad9450362932a`,
with the AMD64 manifest
`sha256:a580cfc0e364e941c31f345c2a03397fdc66e6084d42475bd056f7fee726be2e`
(config `sha256:8a8ea8769f5c06057b288ab5b0b0c0d4c9bee5414b33bbfaeac222c019a6f99d`)
and the ARM64 manifest
`sha256:b2d083897b8684a4c4339f0d608e455bbfa895b9f80edc82fdc71dafd39ab7df`
(config `sha256:c46923453f0a9525bad37e914c19ff549211816f977843caaff1c098903303f9`),
engine 0.12.0. The package is public and linked to this repository, and a
signed-out pull of `0.1.1` returned that index digest with those two
manifests. The satellite `qrcode-ai-com/qrcode-barcode-scanner-http` was
staged from that commit the same day; its `SOURCE.json` names the commit of
its latest stage. The Railway template, the Render
Blueprint, the App Platform button and the 1-Click Droplet listing are owner
steps of their kits and are not submitted.

**Published: 0.1.2, 26 November 2026.** The annotated tag `http-v0.1.2` is on
`9160d3afe409bab1c00b867567f53bcedf1baa50`, the merge of pull request #263,
which scans a request that names no mode with `fast`. Its
[run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/45816473510)
passed the service tests, both images, both clean consumers, the three deploy
host profiles, the 1-Click Droplet on a fresh Ubuntu 24.04 and the local
registry rehearsal, then `publish`, approved in `container-http`, pushed
`ghcr.io/qrcode-ai-com/qrcode-barcode-scanner-http`. Its receipt
`http-published` records the index `0.1.2`,
`sha256:66b6d22ce7c25b59ba6a9e5223d0e95498a506ca22e6a9621d7e01b3ef277cdb`,
with the AMD64 manifest
`sha256:54e25d410be265862173fdbb2226c772cff96b49411baae9fa4844f716401699`
(config `sha256:3596f3aca86877649aa55b3783ce5502c5d9e25b807eecb64c1af0b3edb1eef2`)
and the ARM64 manifest
`sha256:ce9360f97545a715c4a9277333d6b8def5edf278b19917f9c38ec7e5239276f7`
(config `sha256:4cbef688cb94a5cce48eeae4325481d1e1a6bc481e4ab7bff6433f6d090256d9`),
version label 0.1.2, revision `9160d3af`, user `1000:1000`, engine 0.12.0. A
signed-out pull of `0.1.2` returned that index digest with those two
manifests. The package was already public, so step 4 did not apply. The
satellite `qrcode-ai-com/qrcode-barcode-scanner-http` was staged from that
commit the same day; its `SOURCE.json` names the commit of its latest stage.
The deploy kits' owner steps are unchanged and not submitted.

**Published: 0.1.3, 27 November 2026.** The annotated tag `http-v0.1.3` is on
`a7b38fc2d89ac68d0a9ec13417833991c4d52847`, the merge of pull request #273. Its
[run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/46008898519)
passed the service tests, both images, both clean consumers, the three deploy
host profiles, the 1-Click Droplet on a fresh Ubuntu 24.04 and the local
registry rehearsal, then `publish`, approved in `container-http`, pushed
`ghcr.io/qrcode-ai-com/qrcode-barcode-scanner-http`. Its receipt
`http-published` records the index `0.1.3`,
`sha256:036dbd55937ca747b53c2dceade8f07e40f156ecb902656d2bf4d2370ce1fe29`,
with the AMD64 manifest
`sha256:bc5f69f9d6718387d6440eb627eb2e5d9be0a37910d3a708691957b195beeb64`
(config `sha256:a0d1bfdc4ae069f74de9b018d463ea482a6e320ee5657b45247959d83237899d`)
and the ARM64 manifest
`sha256:22cf4ed608e06d194de50a6d612cc30be3044246fa6dd67971e15153e75f8d6b`
(config `sha256:77ca99b1318848132e19d2c16adb59d27cc25c07f723b178429df282f980b444`),
version label 0.1.3, revision `a7b38fc2`, user `1000:1000`, engine 0.12.1. A
signed-out pull of `0.1.3` returned that index digest with those two
manifests, and their signed-out configs are the two above. The package was
already public, so step 4 did not apply. The satellite
`qrcode-ai-com/qrcode-barcode-scanner-http` was not staged again: it holds
service 0.1.2. The deploy kits' owner steps are unchanged and not submitted.

**Published: 0.1.4, 1 December 2026.** The annotated tag `http-v0.1.4` is on
`a5da05bcc6d9ac4693b01798319942b80d2c3a0a`, the merge of pull request #297. Its
[run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/46627045342)
passed the service tests, both images, both clean consumers, the three deploy
host profiles and the local registry rehearsal, then `publish`, approved in
`container-http`, pushed `ghcr.io/qrcode-ai-com/qrcode-barcode-scanner-http`.
The 1-Click Droplet job (`droplet`), which `publish` does not wait for, passed
on the second attempt of that run; the first stopped at `packer init`, on the
rate limit of the plugin getter of Packer, before it installed anything.
Its receipt `http-published` records the index `0.1.4`,
`sha256:3312c3e16a044cac2bfedbb3b57d0b7548ae48aad1294a2325c8bf90c5c6a58e`,
with the AMD64 manifest
`sha256:5d046ddb21faaee7a978f8dcb29786da00201f85d261121ef01c29125df02229`
(config `sha256:dc338050e4a2f24c27072a6645f6b6666e4b1464c08f4177d7520cf9cc7a3811`)
and the ARM64 manifest
`sha256:04c929cb308110879863c259a6d3816a578d7246504010c803adb254d35c9067`
(config `sha256:642a8f214029da923a1836276c5baef83e748585324f31362916ce993f03ef91`),
version label 0.1.4, revision `a5da05bc`, user `1000:1000`, engine 0.12.2. A
signed-out read of `0.1.4` returned that index digest with those two
manifests, and their signed-out configs are the two above. An image pulled
without credentials, run read-only and without capabilities, passed the 18
checks of the consumer. The package was already public, so step 4 did not
apply. The satellite `qrcode-ai-com/qrcode-barcode-scanner-http` was staged
from that commit the same day and holds service 0.1.4; its `SOURCE.json`
names the commit of its latest stage. The deploy kits' owner steps are
unchanged and not submitted.

**Published: 0.1.5, 3 December 2026.** The annotated tag `http-v0.1.5` is on
`2d16a6f8d6cd430ac0699e95666e3bbd7077d835`, the merge of pull request #331. Its
[run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/47010071737)
passed the service tests, both images, both clean consumers, the three deploy
host profiles, the 1-Click Droplet on a fresh Ubuntu 24.04 and the local
registry rehearsal on its first attempt, then `publish`, approved in
`container-http`, pushed `ghcr.io/qrcode-ai-com/qrcode-barcode-scanner-http`.
Its receipt `http-published` records the index `0.1.5`,
`sha256:ccc32a0fe768a3cf8a6c466acec4b9073db72788e87426e6049c89905450cade`,
with the AMD64 manifest
`sha256:9005ff1f2b9d9e71c8250574ecaa859c7edc536ac91ddc69f2e6d8e513ce2d74`
(config `sha256:1c03360db9abedd675d9de522a55c421911d03792772f57105041a1cce37df1c`)
and the ARM64 manifest
`sha256:cf6f44e49591a031b57f9866d93c021aaf19275daa6bd5df43266ed3d338797a`
(config `sha256:47e39078dfd900afd16da58026354407a35f6748ea6d534fbd8a626963c909b8`),
version label 0.1.5, revision `2d16a6f8`, user `1000:1000`, engine 0.12.3. A
signed-out read of `0.1.5` returned that index digest with those two
manifests, and their signed-out configs are the two above. An ARM64 image
pulled without credentials, run read-only and without capabilities, passed the
18 checks of the consumer. The package was already public, so step 4 did not
apply. The satellite `qrcode-ai-com/qrcode-barcode-scanner-http` is staged
again from the merge of the change that records this publication, the same
day, and then holds service 0.1.5; its `SOURCE.json` names the commit of its
latest stage. The deploy kits' owner steps are unchanged and not submitted.

**Published: 0.1.6, 11 December 2026.** The annotated tag `http-v0.1.6` is on
`76a79c77287f3eb622ad6d2f17ec8b1562b2d26e`, the merge of pull request #401. Its
[run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/48728038667)
passed the service tests, both images, both clean consumers, the three deploy
host profiles and the local registry rehearsal on its first attempt, then
`publish`, approved in `container-http`, pushed
`ghcr.io/qrcode-ai-com/qrcode-barcode-scanner-http`. The 1-Click Droplet on a
fresh Ubuntu 24.04, which `publish` does not wait for, passed on the second
attempt; the first stopped while Packer fetched its pinned plugin, on the rate
limit of Packer's plugin getter, before it installed anything. Its receipt
`http-published` records the index `0.1.6`,
`sha256:6e3496bf48b893d1a7f72796e94d2318feefb222d06fbc3c381be87922240fbd`,
with the AMD64 manifest
`sha256:9f086be438f27de2a34bfbfc9c31ceff16f25fc0039ebc0ac1f26ab6a160df80`
(config `sha256:2ae13d0c2104fc7fdc9bf224dcbba5425591fe91b03a99e11de86b08a042967b`)
and the ARM64 manifest
`sha256:5ddccb3d83855d0ad6dd16aa1d285e9cde6ae1e78eb75c25bda3d3462db7a213`
(config `sha256:db539d569d0e761b080e68e6bcfa9e078192ec119c95e080a9421de39cdc8cce`),
version label 0.1.6, revision `76a79c77`, license label `MIT AND Apache-2.0`,
user `1000:1000`, engine 0.13.0. A signed-out read of `0.1.6` returned that
index digest with those two manifests, and their signed-out configs are the two
above. An ARM64 image pulled without credentials, run read-only and without
capabilities, passed the 18 checks of the consumer. The package was already
public, so step 4 did not apply. The satellite
`qrcode-ai-com/qrcode-barcode-scanner-http` is staged again from the merge of
the change that records this publication, the same day, and then holds service
0.1.6; its `SOURCE.json` names the commit of its latest stage. The deploy kits'
owner steps are unchanged and not submitted.

**Published: 0.1.7, 22 December 2026.** The annotated tag `http-v0.1.7` is on
`a9560e675941e9790765967e74ccb6c211544dc3`, the merge of pull request #473. Its
[run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/50930995565)
passed, then `publish`, approved in `container-http`, pushed
`ghcr.io/qrcode-ai-com/qrcode-barcode-scanner-http`. Its receipt
`http-published` records the index `0.1.7`,
`sha256:1208c5f523559258c9b5377b7345032966d3e7bd79cc6199b58fe201c37dde57`,
with the AMD64 manifest
`sha256:3244c2a27f71a4a51822c709b7fb1c6d1f4c04dc5f264871e3577544c684ebb5`
(config `sha256:45e61ffa95b64276eebabbef2cce42b9c42a5f471156e65843a637f3261ef471`)
and the ARM64 manifest
`sha256:fdf9592a2b0440a94ec0fc1cbbdc8528963d09da12f6551ece66c79311d8307c`
(config `sha256:cc8f744e367773c5a47f536afe6443d007e46def19039aeebca871d961ef8525`),
version label 0.1.7, revision `a9560e67`, license label `MIT AND Apache-2.0`,
user `1000:1000`, engine 0.14.0. A signed-out read of `0.1.7` returned that
index digest with those two manifests, and their signed-out configs are the two
above. It is the first image whose run refuses any known vulnerability. The
satellite `qrcode-ai-com/qrcode-barcode-scanner-http` is staged again from
`main` after the change that records this publication; its `SOURCE.json` names
the commit of its latest stage.

**Published: 0.1.8, 23 December 2026.** The annotated tag `http-v0.1.8` is on
`512f6bd27aadf30a32eea1ec3e1f4d78ac7cc717`, the merge of pull request #533. Its
[run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/51252942265)
passed, then `publish`, approved in `container-http`, pushed
`ghcr.io/qrcode-ai-com/qrcode-barcode-scanner-http`. Its receipt
`http-published` records the index `0.1.8`,
`sha256:b80f08d016109bb1e975034e85c441824d342752eface6d2f1e9d0f3c0764228`,
with the AMD64 manifest
`sha256:b2adab67746ff75daf161ae5c768cc67a6760371d6222697220768b798ef29f8`
(config `sha256:192c186cb31d945196cc5f1830c7fe67193db5926563eb7e687c83c269a75344`)
and the ARM64 manifest
`sha256:dae46a70cab33e58522206a47b6b003cff5bc8d062d2efd532c085dbe2ed33a5`
(config `sha256:1eb955fbb068447268e9619b9c13c579784853481a1231286be80befad8ec320`),
version label 0.1.8, revision `512f6bd2`, license label `MIT AND Apache-2.0`,
engine 0.14.1. A signed-out read of `0.1.8` returned that index digest. Its
index carries the description, so the package page on GitHub shows one.

**Published: 0.1.9, 25 December 2026.** The annotated tag `http-v0.1.9` is on
`f6750d522215f7bbf7edd9cc2cea2da7bc3f14e7`, the merge of pull request #575. Its
[run](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/51703376227)
passed, then `publish`, approved in `container-http`, pushed
`ghcr.io/qrcode-ai-com/qrcode-barcode-scanner-http`. Its receipt
`http-published` records the index `0.1.9`,
`sha256:43138f35672c016399a22dcdba1b6ce80a9a7019984658bcf1810b29c3dbbff1`,
with the AMD64 manifest
`sha256:06924a092852cd416b81973218dd61cdd5844364b0dd2b80b5549ba3aaf05461`
(config `sha256:2d4e29cf4f086d963b15eb7bda1dea99a37d53c133738e1bb75378b79daba723`)
and the ARM64 manifest
`sha256:7bfbcc26ef525cff94cd086b69de0a0fbd51d97fdb917f2e404d93c34a790e6d`
(config `sha256:0ecaba76c5ea5d182590eb4bb28134259a9441c012cfc6ccaf6cfc8b351c46e2`),
version label 0.1.9, revision `f6750d52`, license label `MIT AND Apache-2.0`,
engine 0.14.2. A signed-out read of `0.1.9` returned that index digest.

## UniFFI library — the generator stays with the bins

`crates/qrcode-ai-scanner-uniffi` builds the library that the Swift, Kotlin,
.NET and Ruby packages ship, and holds the two generators that write their
bindings, `uniffi-bindgen` and `uniffi-bindgen-swift`, as bins. The code those
bins need (UniFFI's `cli` feature: uniffi_bindgen, clap, askama, goblin,
uniffi_udl...) comes with the crate's default feature `bindgen`, which both bins
require, so every `cargo run --bin uniffi-bindgen…` works unchanged. A library
that ships is built with `--no-default-features --lib`: mobile.yml,
swift-package.yml, kotlin-publication.yml, maven-central.yml, dotnet.yml,
ruby.yml, jitpack.yml and `bindings/swift/release.sh` all do. A bin built in
the same target directory afterwards does not rebuild the library, which has no
Rust crate type a bin links.

Linked into the static library, the generator took a third of each `.a` (49.5
MiB fell to 32.5 MiB for `aarch64-apple-ios`) with code nothing calls, and the
library did not build to the same bytes twice: UniFFI 0.32.2's `#[derive(Node)]`
collects field types into a `HashSet` and emits code in its iteration order, so
every cold build of uniffi_bindgen gave other objects (UniFFI 0.33.0 emits them
in declaration order). Without it, two cold builds in separate target
directories give the same `.a` byte for byte. The shared libraries keep their
size: their linker already dropped the unused code. mobile.yml's `test` job and
swift-package.yml refuse a library that holds a member of the generator. An
engine whose crate has no feature `bindgen` (v0.13.0 and earlier) accepts the
flags and still links the generator; swift-package.yml only notes it.

UniFFI stays on 0.32 while one of the repository's generators lacks 0.33:
uniffi-bindgen-cs, which dotnet.yml installs at `BINDGEN_TAG`, has no release
built on UniFFI 0.33.0, which raises the contract version to 31. C# written by
a 0.32 generator expects 30 and refuses the library when it loads.

## Swift package — its own repository

SwiftPM and the Swift Package Index read a package from the root of a
repository at a tag, with the compiled engine as a binary target pinned by its
sha256. The package is therefore served from
`qrcode-ai-com/qrcode-barcode-scanner-swift`, which holds nothing written by
hand, and its zip is an asset of this repository's release `swift-vX.Y.Z`, a
tag family of its own that no `v*` publisher reads.

`bindings/swift/package/satellite.json` pins the engine tag and commit the
package is built from, the package version, the release tag and the zip's
sha256. `.github/workflows/swift-package.yml` checks the pinned engine out,
builds its static library for five Apple targets, generates the Swift with
UniFFI, assembles the xcframework (iOS, iOS simulator, macOS) with the engine's
license and notices inside, and packs it with
`scripts/stage-swift-package.py pack`: sorted entries, the engine commit's
date, fixed permissions. `stage` writes the satellite's tree from one commit of
this repository; `verify` compares a tree with the stage of the commit its
`SOURCE.json` names. The job `satellite` first requires that the zip this run
built is the pinned one, and prints the command that pins it when it is not. It
compares the published repository only when the pinned version is published:
before that, there is nothing to compare, and after it, any difference fails the
run. `consumer` installs the staged package in
`tests/consumers/swift-package` on macOS and builds it for iOS.

On a tag `swift-v*`, `attach` runs in the protected environment `swift` with
`contents: write` only. It runs the gate `stage-swift-package.py gate` first,
re-inspects the downloaded zip (the sha256 the build recorded and the one
`satellite.json` pins), uploads it with `checksum.txt` into the owner's draft
only where no zip is, and reads it back. It never creates, edits or publishes a
release. `scripts/check-publish-guards.py` holds that job to this contract.

The order of a release is fixed, and nothing in it is a race:

1. the engine release `vX.Y.Z` is public;
2. `python3 scripts/stage-swift-package.py pin --engine vX.Y.Z` on a branch: the
   first run prints the sha256 of the zip, `pin --checksum` records it, and the
   second run must build the same zip;
3. merge, and a green run on `main`;
4. the draft release `swift-vX.Y.Z`, then its tag, then the approval of `attach`,
   then the draft is published;
5. the package repository takes the `swift-satellite` artifact of the tag's run
   in one commit, and its tag `X.Y.Z`;
6. a run on `main` compares both published places.

Every build in that workflow is cold. Until 21 December 2026 it kept a Rust
cache, which hid that a library with uniffi's generator inside never builds twice
to the same bytes: the pinned sha256 came from cached objects, and no later run
could build it again. Pin only an engine whose UniFFI crate has the feature
`bindgen` (see above). The exact commands, the owner's setup, release, satellite tag and Swift Package Index submission are in
[bindings/swift/LISTING.md](bindings/swift/LISTING.md).

## Docker publishing — historical 0.10 distribution

The historical 0.10 publisher (`distribution/docker/publish.py`, retained for
its frozen release and Docker Hub consumer) publishes the already-tested 0.10.0 CLI images to
`ghcr.io/supernovae-st/qrcode-ai-scanner` without rebuilding them. Its separate
`oci-v0.10.0` tag does not trigger the engine's `v*` publishers or move the
immutable engine tag. The public frozen BOM in
`distribution/docker/release-0.10.0.json` records producer run `38583785567`,
head `f6b61605c8c204a0f8005fc05181683546cd0479`, actual checked-out PR merge
`3c8c7b1d796c729b597a02de75b2fc93101c355a`, official artifact IDs/digests,
archive and sidecar hashes, config IDs and all raw layers. The image contains
and labels the exact crates.io 0.10.0 source from engine revision
`2d3b577582979f0dc603b5cb0d96d1be02b459f5`. Producer and engine identities
remain distinct.

Before enabling publication, the repository owner configures the **container**
environment for **custom tag deployment rules `oci-v*` only** (no branch rule)
and a tag ruleset limiting creation/update of `oci-v*` to the same authorized
maintainers as the engine release tags. The existing `crates-io`, `npm`,
`release` and `pub` policies remain unchanged. This is a separate channel
contract; widening the old registry environments or reusing an engine tag is
not the recovery path.

The unprivileged inspector downloads the two frozen artifacts by ID and runs
on native Linux AMD64 and ARM64. It verifies archive/config/raw-layer bytes,
reloads the exact images and executes `verify.py`'s mounted input, Full/Frame,
score, empty/error exits, non-root and read-only/no-network assertions. The
publisher needs both native rows, gates the exact OCI tag/workspace/BOM,
re-inspects both downloaded archives before authentication and grants only
`contents: read`, `actions: read`, `packages: write` to its ephemeral
`github.token`. No OIDC, permanent token, rebuild, package installation or
cache enters this publisher.

GHCR accepts the job token rather than an external trusted-publisher match to
the environment. These environment/tag policies constrain the reviewed
workflow; repository writers who can author another workflow with
`packages: write` retain package authority. Treat repository/workflow write
access as part of the GHCR publication boundary.

Each architecture tag (`0.10.0-amd64`, `0.10.0-arm64`) is uploaded only if
absent. A live tag must have the qualified config and all six raw layers,
verified by downloading and hashing its compressed and decompressed blobs;
any mismatch stops the run rather than overwriting it. The `0.10.0` OCI
index has both immutable child manifest digests plus source, license and
description annotations. An existing different index also stops the run.
The publisher preflights both architecture aliases before its first upload.
An already-qualified version index is terminal success and performs no tag
writes, even when architecture aliases are absent. The publisher saves all
immutable digests in its `qrscan-oci-published` artifact; on failure the same
artifact records attempted and verified uploads separately. Uploads already
accepted by GHCR remain there. Outside writers can race registry reads and
writes, so publication is not claimed to be atomic or rollback-capable.
It does not update `latest` or Docker Hub.

A branch dispatch in the default **inspect** mode is read-only and qualifies
this publisher's consumers. The owner then creates `oci-v0.10.0` on the
reviewed publisher revision; a pushed OCI tag publishes, or a dispatch on
that exact tag with `mode=publish` retries the frozen bytes. Failed jobs can
be re-run without changing image sources or version tags.

GHCR initially creates a private package. Once the owner makes this named
package public, dispatch the same OCI tag with **mode=public-pull**. This
separate read-only native matrix uses an empty Docker credential directory,
checks the anonymous registry index/config/raw layers, pulls by immutable
index digest and repeats the owning CLI assertions on AMD64 and ARM64.
Authenticated publisher success and anonymous consumer success are separate
receipts; claim public distribution only after both pass. A public-pull
failure does not republish images. Docker Hub needs its own qualified mirror
and account/namespace access, and is not implied by GHCR success.

References: [GitHub Container registry](https://docs.github.com/en/packages/working-with-a-github-packages-registry/working-with-the-container-registry)
(`GITHUB_TOKEN`, initial private visibility and multi-platform annotations),
[OCI image index](https://github.com/opencontainers/image-spec/blob/main/image-index.md).

## Toolchain — one compiler, pinned

Every leg that builds, tests or publishes runs **Rust 1.99.1**:
`RUST_TOOLCHAIN` at the top of each workflow (ci · deep-checks ·
debt-mutations · crates-publish · npm-publish · python · mobile · flutter ·
cli-archives · registry-consumers-0101 · toolchain-probe).
`scripts/cli-release.py build` reads that pin from cli-archives.yml, refuses a
`RUSTUP_TOOLCHAIN` or a rustc release other than it, and assigns neither
variable.
`ci › lint` runs `scripts/check-publish-guards.py --toolchains`, which reads
the parsed YAML of every *.yml and *.yaml workflow and fails when a
RUST_TOOLCHAIN assignment, at any level (workflow, job or step env), holds
another value or anything but an exact x.y.z; when a script assigns a
toolchain (`RUST_TOOLCHAIN=…`, a `$GITHUB_ENV` write, RUSTUP_TOOLCHAIN); when
FUZZ_TOOLCHAIN is not a dated nightly-YYYY-MM-DD; when a leg names its
toolchain other than through those variables (an action's toolchain or
rust-toolchain input, flow mappings included, a rustup, `cargo +` or
--toolchain argument, a moving channel); or when a rust-toolchain(.toml)
file exists anywhere in the tree, where it would outrank `rustup default`.
The one literal is the MSRV leg, at the `rust-version` the root manifest
declares (pinned by SHA, it says so in its toolchain input).

Why 1.99.1: the deliberate 1 November 2026 update selects the stable point
release that fixes x86_64 FFI `bool` return-value miscompilation and macOS
`rust-lld` loading, among other fixes ([official release notes](https://blog.rust-lang.org/2026/10/15/Rust-1.99.1/)).
All workflow pins, the registry Rust consumer and these commands move together;
the declared MSRV is 1.95 (raised from 1.88 with the qrcode-ai-rxing 0.10
decoder, which declares 1.95). The earlier 1.97.0 receipts do not qualify this
compiler. Local checks and fresh three-OS CI/packed-consumer results are separate
evidence. Run the local checks before integrating the compiler update; the pin
change alone does not qualify a release.

Every compiler bump reruns the applicable gates, rescue-stress included (f32
warp sampling may move in the last ulp across compilers, and its gate is
same-machine determinism). Keep the exact compiler in the resulting receipts.

Named exceptions, each documented where it lives:
- **MSRV** — `ci › msrv` checks the 1.95 floor that every `rust-version`
  declares; jitpack.yml builds the JitPack AAR with 1.95.0, outside Actions.
- **Fuzzing** — one dated nightly (`FUZZ_TOOLCHAIN` in deep-checks.yml):
  cargo-fuzz needs nightly sanitizers.
- **cargokit** — Flutter device builds (and every consuming app's build) can
  only name the stable / beta / nightly channels; pub.dev ships sources. The
  signed precompiled binaries are not in this exception:
  `scripts/flutter-precompiled-build.dart` builds them with `$RUST_TOOLCHAIN`
  and `--locked` (§ Flutter precompiled binaries).
- **bindings/swift/release.sh** — builds with the caller's toolchain: run it
  as `RUSTUP_TOOLCHAIN=1.99.1 bindings/swift/release.sh vX.Y.Z`.

`--locked` wherever a lockfile exists: every cargo build, test, run and
publish in the workflows, `napi build -- --locked`, `wasm-pack build --
--locked` (scripts/build-wasm.sh), `maturin build --locked`, the wheel python
› inspect builds from the sdist (`MATURIN_PEP517_ARGS=--locked`, against the
Cargo.lock the sdist ships), and cargo-mutants `--cargo-arg=--locked`. A
stale lockfile fails the leg instead of being silently re-resolved. Not
covered: cargo-fuzz (no such flag; it reads the committed fuzz/Cargo.lock),
the cargokit builds, and the Node package's pnpm install in the build and
pack jobs (no pnpm lockfile is committed, so `@napi-rs/cli` is pinned exact
and its own dependencies float: § Publishing, residuals); no publishing job
installs anything.

Pinned build tools: maturin v1.15.0 (`MATURIN_VERSION`, python.yml), also
for the wheel built from the sdist, through a build constraint
(`maturin==1.15.0` in PIP_BUILD_CONSTRAINT and, for pip older than 25.3,
PIP_CONSTRAINT; the wheel's `Generator:` line must name it). The sdist's own
build requirement is `maturin>=1.9.3,<2.0` (the first maturin that puts PEP
639 license files into source distributions); that floor itself is not
exercised in CI. wasm-pack 0.15.1 and cargo-zigbuild 0.23.4
(taiki-e/install-action, SHA-verified), wasm-pack installing the wasm-bindgen
CLI of the version Cargo.lock holds; binaryen version_134.a, checked against
the sha256 binaryen publishes with the release (scripts/build-wasm.sh refuses
a wasm-opt older than 130, and the browser extension's rebuild of a past
release's module keeps that release's wasm-pack and binaryen); Zig 0.14.1 for
the musl build and the CLI's GNU builds (cli-archives.yml, with
cargo-zigbuild), downloaded from ziglang.org in a run step and checked
against the sha256 its download index publishes, with ZIG_GLOBAL_CACHE_DIR a
fresh directory under RUNNER_TEMP (no setup action: § Publishing); pnpm
10.34.6 through pnpm/action-setup pinned by commit (v6.0.10); `@napi-rs/cli`
3.7.3 (package.json). The jobs whose outputs are published take every third-party
action by commit (dtolnay/rust-toolchain, Swatinem/rust-cache,
taiki-e/install-action, PyO3/maturin-action), with the release tag (for
dtolnay/rust-toolchain, the branch and the date) in a comment.

## .NET / NuGet

The `QRCodeAI.QRCodeBarcodeScanner` package has been on nuget.org since 22 November 2026, uploaded
by the run of an engine tag. Its archive pipeline and engine-tag publisher live in
`.github/workflows/dotnet.yml`. Branch and manual runs
inspect only. Tags require the existing protected `nuget` environment, an actual individual
`NUGET_USER`, five native floors, archive inspection and all five clean installed consumers.
The owner approves the environment; `NuGet/login` then uses OIDC without a persistent API key.

The job rechecks the archive against the producer receipt before authentication and immediately
before the exact upload. Existing versions are refused. Public verification accounts for
nuget.org's repository signature, validates it with `dotnet nuget verify --all`, compares all
other members with the qualified archive, and installs/scans/removes from five fresh projects.
See [account setup, tag approval and receipts](bindings/dotnet/PUBLISHING.md). No account setup,
environment approval, tag or publication is performed by a branch rehearsal.

## Ruby / RubyGems

The gem `qrcode-barcode-scanner` is published from its own tag, `gem-vX.Y.Z`, on a commit of `main`
whose engine is the one of the tag `vX.Y.Z`. Its build and its publisher live in
`.github/workflows/ruby.yml`: the Ruby that the UniFFI crate's own `uniffi-bindgen` generates
from the Linux host's library, the tests of `bindings/ruby` on Ruby 3.3, the five native floors of
the .NET package (`scripts/dotnet-package.py`, the same five libraries), one platform gem per
system built twice to the same bytes and inspected file by file (`scripts/ruby-gem.py`), RubyGems
asked which gem each platform gets (none for musl), then six clean Rubies (five systems on 3.3,
Linux x64 on 4.0) that install their gem from the file, scan and uninstall it. Branch, manual and
engine-tag runs inspect only.

The gem's tag requires the existing protected `rubygems` environment (reviewer `ThibautMelen`, tags
`gem-v*`) and the trusted publisher on rubygems.org for `ruby.yml` and that environment. The first
push also names the account that owns the gem, by its public number.
The job checks the engine, the receipt, gems, natives, tag and environment before the token is
requested and again before the push, and pushes only the gems rubygems.org does not hold; a gem it holds must
be the same file. See [the account setup and the listing fields](bindings/ruby/LISTING.md). No
account, trusted publisher, environment, tag or publication is created by a branch rehearsal.

## Maven Central

The Android binding is not on Maven Central. `.github/workflows/maven-central.yml` builds its
bundle under the group `io.github.qrcode-ai-com` on every engine tag `vX.Y.Z`, on a manual run
and on a pull request that touches it: the AAR with four ABIs and its license files, the POM,
the sources and javadoc jars and their md5, sha1, sha256 and sha512, in the Maven layout of the
Central Portal's upload. `scripts/maven-central-bundle.py inspect` judges it and a clean Android
project installs it from the unpacked bundle alone and scans on an emulator with 16 KB pages.
Maven Central has no trusted publishing and the workflow holds no key or token, so the bundle
stays unsigned and no job uploads it. The bundle of a release is the artifact
`maven-central-bundle` of the run on that tag; a branch run is a rehearsal. Signing, the
namespace verification and the upload are the owner's, in
[the listing kit](bindings/kotlin/LISTING.md). JitPack's `com.github.qrcode-ai-com` publication
is unchanged.

## README actions

Run `python3 scripts/build-readme-actions.py` after changing a maintained README,
then `python3 scripts/test-readme-actions.py` and
`python3 scripts/build-readme-actions.py --check`. Release preparation also renders
these blocks. The generator preserves the text outside its exact marked block;
frozen evidence and vendored documentation are excluded. Native npm package
READMEs inherit the maintained distribution template. A pull request that adds or
removes a maintained README adds or removes its path in
`scripts/maintained-readmes.txt` (sorted); both README tests compare that list with
what the generator finds, so two pull requests adding two READMEs change two lines
instead of racing on one shared count.

## Links to QR Code AI

Every page that a visitor of a store, a registry or a site reads links nine pages of
QR Code AI, in the language of its text: the home page, the two scanners, the two phone
app pages, the two generators, and one guide for QR codes and one for barcodes.
`python3 scripts/check-site-links.py` refuses a missing one, an address without a
language, an address that is not in `scripts/site-pages.json`, and a link to a page of
another language. A page that holds fewer links, because of a platform's limit, has its
entry and its reason in the lists at the top of that program.

Before freezing any package or archive, review each maintained README separately.
Its introduction must explain that directory's actual role, prerequisites and
publication boundaries in natural English paragraphs. Integrate all six canonical
scanner links in meaningful sentences: both browser scanner entry points, the
destination's two guide pages, and both generators. A package README also links
the link QR code generator, the Code 128 generator and both app pages. A table or badge row may be
additional navigation, but cannot substitute for that prose. Keep installation
commands, compatibility and measurements grounded in the exact artifact; do not
claim ranking gains. An unavailable product page does not establish a working
web scanner, and the README must remain usable without it.

`scripts/readme_prose.py` maps source documents to their guide family. The action
suite checks every maintained README and rejects link-only rows, tables and
fenced prompts as prose. The prompt generator uses the canonical six addresses
rather than the first six incidental URLs it encounters. Preserve frozen evidence,
vendored documents and published archives; improvements travel with the next
qualified release. These editorial checks do not replace clean consumer tests
or a rendered read-back of the packaged README.

The generator places the Ask AI block after the description, the installation and
the first example of a page, never above them and never inside its source-license
section. Each block offers nine assistants and a plain-text prompt with public
source links. The prompt opens with a question a reader of that page would ask,
kept in `readers` of `distribution/readme-actions.json`: a new maintained README
needs its own. Gemini opens `https://gemini.google.com/`, not
Google AI Studio. Gemini, Copilot, DeepSeek, Meta AI and Qwen have homepage links;
copy the complete prompt from the code block and paste it there. The other links
include the prompt in their URL, although sign-in or pasting may still be needed.
The generator makes no provider request. Following a prompt-bearing link shares
that public text; an assistant's reply is not qualification evidence. The v2
generator safely replaces one previous v1 block without changing its README body.
See [provider selection and link behavior](docs/ask-ai-providers.md).

Only the root and MCP README expose editor add buttons. Their reviewed public
launch configuration is held independently in `distribution/readme-actions.json`.
Update that pin only after the corresponding npm publication is verified; never
substitute the engine version or `latest`. Cursor and VS Code open an installation
review. The configuration retains `--ignore-scripts` and grants no file access.
The HTTPS bridges follow [Cursor's install-link documentation](https://prod.cursor.com/docs/mcp/install-links)
and [VS Code's MCP integration documentation](https://code.visualstudio.com/api/extension-guides/ai/mcp).
The original text-only SVG badges contain no third-party logo geometry.
