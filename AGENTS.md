# AGENTS.md — QR Code & Barcode Scanner

Instructions for AI coding agents (Codex · Cursor · opencode · any
harness) working in this repo. Humans: start at [README.md](README.md);
releases follow [RELEASING.md](RELEASING.md) to the letter. Cursor also
loads `.cursor/rules/scanner.mdc` (condensed always-on laws).

## Scanner identity and ownership

Read [SOURCE-AND-EXTRACTION.md](SOURCE-AND-EXTRACTION.md). Maintain one multiformat
scanner engine and one package family: **QR Code & Barcode Scanner**.
QR/barcode modes and SEO pages do not authorize
separate scanner engines, product extractions or alias/wrapper packages.

The source repository is `qrcode-ai-com/qrcode-barcode-scanner-rust`. Its repository
identity, history and tags are retained from its previous names. The 0.16.0
release is public: `qrcode-barcode-scanner` and `qrcode-barcode-scanner-cli`
on crates.io (`qrscan` remains the command), `@qrcode-ai-com/qrcode-barcode-scanner`
with six automatic native platform dependencies and
`@qrcode-ai-com/qrcode-barcode-scanner-wasm` on npm, and
`qrcode-barcode-scanner` on PyPI (import `qrcode_barcode_scanner`). Use these
published coordinates in current installation instructions. The six native npm
packages are optional dependencies selected by the Node parent, not separate SDKs.
The browser package contains one portable WASM module.

Releases through 0.10.x retain the old Rust and `@supernovae-st` npm names;
PyPI's old `qrcode-ai-scanner` project stops at 0.9.0. Keep their versions,
coordinates and bytes historical; do not rename or republish them. The
[migration guide](docs/guides/migrate-to-qrcode-barcode-scanner.mdx) separates
current installs from those old packages. Source/tag, registry installation and
browser/device qualification keep distinct evidence. PyPI's exercised OIDC
publication does not establish npm provenance; the initial npm uploads were
manual. A repository rename or documentation edit does not publish a future version.

Public Flutter package `qr_barcode_scanner` is on pub.dev under verified
publisher `qrcode-ai.com`. An app build links its signed precompiled native
library by default on a machine without rustup, or when the app opts in, and
otherwise compiles the bundled Rust core. On 22 December 2026, one run
([50946765504](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/50946765504))
added the pub.dev archive 0.14.0 to a new Flutter 3.50.1 app with rustup, cargo
and rustc out of reach, linked its signed precompiled libraries in debug builds
and read the Code 128 and the QR code of the mixed fixture in the `fast`, `frame`
and `full` profiles, on an Android 14 emulator and on an iPhone 17 Pro simulator
with iOS 26.2. Physical devices, release builds, the iOS device library and the
Android 16 KB page-size check are not qualified. Follow the dated
[Flutter installation and consumer evidence](docs/api/flutter.mdx), not a claim
of general device qualification. The Android library is on JitPack as
`com.github.qrcode-ai-com:qrcode-barcode-scanner`. On 21 December 2026, one run
([50923305336](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/50923305336))
added the JitPack version 0.14.0 to a clean Android project and scanned in a debug
and an R8-minified build, on an Android 14 emulator with 4 KB pages and an Android
15 emulator with 16 KB pages. Physical devices are not qualified, and Maven
Central does not serve the library. The Swift
package `QRCodeBarcodeScanner` 0.16.0 is public: SwiftPM adds
`https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git` by URL, and its
tag `0.16.0` pins the xcframework of the release `swift-v0.16.0` by its checksum
([bindings/swift/LISTING.md](bindings/swift/LISTING.md)). A macOS SwiftPM consumer
of that tag scanned a QR code; iOS simulator or device scans are not qualified. It is
listed on the Swift Package Index (https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift). JSR, agent adapters
and containers retain their own publication and qualification gates. QR Code AI's SaaS and creation engine have separate
sources and release qualification. A mobile scanner binding is not a consumer
app. Component licenses do not determine the SaaS's license.

These spellings are retained in 0.11 and are not install names: the repository
directories (`crates/qrcode-ai-scanner*`, `bindings/kotlin/qrcodeaiscanner`,
`bindings/swift/Sources/QrcodeAiScanner`); the never-published Cargo packages
`qrcode-ai-scanner-node` and `qrcode-ai-scanner-wasm` (root workspace members,
which `-p` still selects by these names) and `qrcode-ai-scanner-uniffi` and
`qrcode-ai-scanner-fuzz` (outside the root workspace, addressed with
`--manifest-path`); the UniFFI library `qrcode_ai_scanner_uniffi`, the Kotlin
package `uniffi.qrcode_ai_scanner_uniffi`, the Gradle module `:qrcodeaiscanner`,
the Kotlin build's root project name `qrcode-ai-scanner-kotlin`, the Swift
`QrcodeAiScanner` package with its `QrcodeAiScannerFFI` binary target, and the
Android namespaces of the Kotlin and Flutter bindings; and the platform
identifiers of the Flutter example app. Do not rename them as a side effect of
other work.

Preserve historical package names, tags, schema IDs, licenses and wire contracts.
Newly named packages need real builds and consumer qualification. A repository
rename or a documentation change does not publish or retire any artifact.

## Source license amendment · 14 November 2026

The owner chose MIT for current project-authored scanner source and future
qualified artifacts. Read [LICENSING.md](LICENSING.md). Preserve upstream
Apache/MIT/MPL notices and published archive terms: engine 0.11.0 and MCP
0.3.1 remain AGPL in their retained archives; skill/bundle 0.2.0 retain MIT-0.
Recipes wrapping those binaries must not relabel them as MIT. Tags, package
publication and catalogue admission still require their own gates. All maintained
README files carry the source/archive boundary through
`scripts/build-readme-licensing.py`; CI checks their generated section.

## Current implementation

A Rust workspace with five published runtime entry points and separate mobile
bindings off one core —
QR/barcode decoding + scannability scoring, specialty: artistic/
AI-generated codes. The Rust core and WASM run **locally** with no network
calls; the optional `./destination` module sends requests only through a
transport the caller supplies.

| Path | Artifact | Registry |
|---|---|---|
| `crates/qrcode-ai-scanner` | `qrcode-barcode-scanner`, the core library, 0.16.0 published | crates.io |
| `crates/qrcode-ai-gs1` | `qrcode-ai-gs1`, the GS1 layer the core depends on (element strings, Digital Link, offline), usable alone; its first crates.io upload comes with the next engine release, by the owner | crates.io |
| `crates/qrcode-ai-scanner-cli` | `qrcode-barcode-scanner-cli`, the `qrscan` binary, 0.16.0 published | crates.io |
| `crates/qrcode-ai-scanner-node` | `@qrcode-ai-com/qrcode-barcode-scanner` (napi) and six automatic platform dependencies, 0.16.0 published | npm |
| `crates/qrcode-ai-scanner-wasm` | `@qrcode-ai-com/qrcode-barcode-scanner-wasm`, 0.16.0 published | npm |
| `crates/qrcode-ai-scanner-py` | `qrcode-barcode-scanner` (PyO3, workspace-excluded), 0.16.0 published | PyPI |
| `bindings/flutter` | `qr_barcode_scanner`, Flutter plugin (FRB + cargokit), public with signed precompiled libraries; scans qualified on an Android emulator and an iOS simulator, not on devices | pub.dev |
| `bindings/kotlin` | `com.github.qrcode-ai-com:qrcode-barcode-scanner`, the Android AAR, built from the release tag; scans qualified on Android 14 and 15 emulators, not on devices | JitPack |
| `bindings/swift` | `QRCodeBarcodeScanner` 0.16.0 published from `qrcode-ai-com/qrcode-barcode-scanner-swift`, staged from `bindings/swift/package`, its xcframework on the release `swift-v0.16.0`; the local source package `QrcodeAiScanner` stays for development | SwiftPM by repository URL; listed on the Swift Package Index |

**Downstream, this crate is "the judge"**: the generator's e2e floors,
the qrt templates layer and the 306-template factory all score through
the published version (pinned as `doctor::JUDGE_VERSION` in
qrcode-ai-templates). A release here makes those repos re-measure —
score honesty is a cross-repo contract.

## Ground truth, in priority order

1. **`spec/`** — the NORMATIVE contract (wire format, errors, score,
   payloads, hints, pipeline). If code and spec disagree, one has a bug.
2. `spec/scan-report.schema.json` + `spec/examples/*.json` — machine
   ground truth, produced by the real binary, validated in CI.
3. `docs/` — the Mintlify site (human-friendly; `docs/guides/agents.mdx`
   is written for you).
4. `bindings/report-types.d.ts` — the ONE TypeScript contract (both npm
   packages ship copies synced by `scripts/sync-report-types.mjs`).

## Commands

Use the compiler pin and locked gates in
[Local development checks](RELEASING.md#local-development-checks). The workflow
pin and the MSRV are separate contracts; an ambient Cargo compiler is not proof
of CI parity. Inspect `RUST_TOOLCHAIN` in `.github/workflows/ci.yml` when the pin
changes, and update command examples and condensed agent contexts together.

```bash
cargo +1.99.1 nextest run --workspace --locked  # count = actual executed tests
cargo +1.99.1 test --doc --workspace --locked
RUSTFLAGS="-D warnings" cargo +1.99.1 clippy --workspace --all-targets --all-features --locked
cargo +1.99.1 fmt --all --check
cargo +1.95 check -p qrcode-barcode-scanner --all-features --locked  # MSRV floor
python3 scripts/check-type-parity.py # Rust ↔ TS ↔ JSON-Schema drift gate
cargo +1.99.1 run --locked -p xtask -- corpus-report
cargo +1.99.1 run --locked -p xtask -- sync-version --check
./scripts/build-wasm.sh              # wasm pkg (NEEDS binaryen ≥130 on PATH)
node crates/qrcode-ai-scanner-node/test.mjs   # node smoke (build first: npm run build)
node crates/qrcode-ai-scanner-wasm/test.mjs   # wasm smoke (build first)
```

Regeneration commands write files: `xtask gen-fixtures`, `xtask sync-version`
without `--check`, and `cargo fmt --all`. Use them for the intended owned change.
Dependency/core changes also require the runbook's four excluded lock-root
checks; a workspace pass does not cover Python, UniFFI, Flutter Rust or fuzz.

Deep checks (weekly `deep-checks.yml`): cargo-mutants, a quarter of the mutants
each week (before a release, start the four parts by hand, one each night), each
shard in two passes (`scripts/mutants-shard.sh`: the unit tests, then every test
on what they left), judged by the
`mutants-summary` job — red on a baseline failure or on any missed / timed-out
mutant absent from `.cargo/mutants-dispositions.toml`. After an edit there, or
when code above an entry moved: `cargo mutants -p qrcode-ai-gs1 -p
qrcode-barcode-scanner --all-features --no-config --list --json > LIST.json`, then `python3
scripts/check-mutants-outcome.py --dispositions .cargo/mutants-dispositions.toml
--exclusions .cargo/mutants.toml --anchors LIST.json` (ten seconds, no build),
and `--self-test` · fuzz
×5 · rescue-stress (every emitted engine/rescue/extra QR and non-QR output is
judged against the single-symbol truth, exact output dispositions and pinned
recall/panic floors; rescue-path wrong output is forbidden in both the uncapped
and capped passes) · advisories. Judge-bump moments add the external
truth, `xtask corpus-report --external` (the `corpus-external.tsv` pins):
it runs locally with the corpus present — CI has no corpus, parses the
manifest only and reports the gate as NOT VERIFIED, never as a pass.

## Hard invariants (breaking these fails CI or review)

- **Zero `unwrap`/`expect`/`panic!` in `src/`** (tests are exempt). Clippy
  denies it.
- **No RNG anywhere** — the pipeline is deterministic by contract (known
  dependency exception: rxing's PDF417 decoder breaks confidence ties in
  randomized `HashMap` order — spec/04 § Determinism; the threaded
  determinism pin excludes the PDF417 fixtures).
- **A budget cut is flagged, never partial**: `trace.budget_exhausted` is
  `true` exactly when the deadline prevented a planned unit (spec/02 §
  Budget semantics); a judgment it interrupts is `score: null`. Bounded
  checks with no budget (the correction of the QR grids, the re-read, the
  confirmation decodes, the second lines of a linear read) never
  set it. A test that asserts a score
  runs unbounded, or asserts "absent with the flag set, or the unbounded
  value".
- **Exact content, keyed by identity**: a QR-family `content.raw` is the
  original payload (the scanner's own parse decides it wherever it can
  error-correct the grid); `unknown` is the only lossy `charset`, forever;
  reads become detections by content identity (symbology, `raw`, FNC1
  position, compatible `eci`), never by `text` (spec/01 § Content,
  07-pipeline property 6). `tests/exact_content.rs` pins the rows.
- **Refuse what the evidence contradicts**: a malformed stream is refused
  whichever decoder reads it; a QR Code content whose every measured
  correction margin is negative (past the Annex B reserve), an
  invention-prone read no independent read confirmed, and a linear read
  that needs a second scan line and whose content reads on none, are not
  published (07-pipeline § Acceptance, whose rule 3 names the symbologies:
  a longer Code 39 or Code 93 needs none). The margin rule covers measured
  reads only: Micro QR, rMQR and other QR Code reads no parse measured are
  published as read, and a correction inside the reserve can still be
  wrong — never
  document the rule as infallible. Prefer absent to wrong; a recall
  trade-off is named in the CHANGELOG, not hidden.
- **Leave out only what reads no QR-family symbol** (07-pipeline
  property 8): rxing's recursion reads no node of one value, and an
  attempt runs qr_grid first, then, when its image is one value outside the
  QR-family symbols known in it (the walk's admitted regions, this
  attempt's qr_grid grids, each grown by one of its modules: a measured grid
  over its own modules, an outline over 177), leaves out the complementary
  non-QR pass and the DataBar Expanded reader's own pass. The general pass
  always runs whole: restricting it to the QR family was measured equal
  and is not exact (its crops). Keep the questions exact (one value, no
  tolerance) and keep each reader's `*_reads_nothing_of_one_value` test:
  they are what make the skipped work provably empty.
- **Additive wire evolution only**: never rename/remove a JSON field or
  enum value. New variants are fine — consumers parse leniently.
- **Every contract change cascades** through ALL of: the Rust types →
  `bindings/report-types.d.ts` → `spec/scan-report.schema.json` → the
  relevant `spec/*.md` → `docs/`. The parity gate + `tests/spec_golden.rs`
  enforce most of it; the prose is on you.
- Wire names are **pinned by tests** (snapshot + unit). Changing serde
  casing is a breaking change.
- "No QR found" is `Ok` with empty detections — NEVER an error.
- Only the QR family carries `meta`/UEC/iso15415/rescue — other
  symbologies must never fabricate those fields.
- Decoded QR text is **attacker-controlled**: any new parser over it must
  be boundary-safe (see `crates/qrcode-ai-gs1/src/parse.rs`: cuts on char boundaries, no
  slice indexing) and fuzz-covered
  (`fuzz/fuzz_targets/fuzz_classify_text.rs`); any human-facing echo
  strips terminal controls (`sanitize_terminal` in the CLI).
- Colour only through `crates/qrcode-ai-scanner-cli/src/term.rs` (one
  seam per binary · `NO_COLOR > CLICOLOR_FORCE > TTY` · JSON and
  `--score-only` never carry an escape, nor does `--plain`).

## Gotchas that have bitten before

- `crates/qrcode-ai-scanner-wasm/pkg/` is **generated** by wasm-pack —
  never hand-edit; `scripts/patch-wasm-pkg.mjs` owns package.json fields
  (incl. the `files` allowlist — wasm-pack wipes manual edits) and adds to the
  generated JavaScript the restart after a cut call
  (`scripts/wasm-start-again.mjs`, which stops the build when a new
  wasm-bindgen writes that file differently).
- wasm-pack's own wasm-opt is off (the wasm crate's Cargo.toml): build-wasm.sh
  needs binaryen ≥130 on PATH (`brew install binaryen`). CI pins wasm-pack
  0.15.1 and binaryen version_134.a; the published bytes need those exact tools.
- The browser module links its own `memcmp` and `bcmp`
  (`crates/qrcode-ai-scanner-wasm/src/mem.rs`): rxing 0.9.3 compares 16 KiB
  of Reed-Solomon tables on every polynomial operation, and the byte loop
  `wasm32-unknown-unknown` links for it made the `direct` and `enhance`
  stages about three times slower. `test.mjs` reads both linked symbols;
  drop the file only with an rxing that no longer compares the tables, and
  measure the stages when the rxing pin moves.
- The browser module also links its own `round`
  (`crates/qrcode-ai-scanner-wasm/src/round.rs`): wasm has no instruction
  that rounds half away from zero, so `f64::round` is a library call there,
  and `Perspective::map` (`engine::qr_grids`) makes two per sampled module.
  The module's version is built from `trunc`, `abs` and `copysign` and gives
  the same bits for every input; `test.mjs` reads it. Drop the file once no
  hot `f64::round` remains.
- `corpus.toml` is TOML: control bytes (e.g. GS 0x1D) must be written
  as `\u001D` escapes, never as literal bytes.
- The score probes decode ONLY the scored symbology
  (`engine::FormatFilter::Only`) — calling `decode_all` in a stress cell
  reintroduces a ~5× cost regression AND false cross-symbology survivals.
- `engine::qr_grid_engine` finds, samples and reads the QR grids itself,
  `qr_grid` in a report. `EngineKind::Rqrr`, its name up to 0.15, is read
  from old reports and never written (`no_report_names_rqrr`). The rqrr
  crate, which read these grids before, is a dependency of nothing, the
  tests included (`no_lockfile_names_rqrr`): they hold the reader to its
  answers, kept as text in `tests/data/qr-grid` (`engine::qr_record`). Those
  files are not written again: written by our reader, they would compare it
  with itself.
- The goldens (`spec/examples/`) carry this build's `versions`, and
  `spec_golden` compares each with a fresh scan of its fixture: a behavior
  change regenerates the goldens it moves (`golden_equals_a_fresh_scan::<name>`
  names each one), and a marker or version bump regenerates the whole set,
  from the committed fixtures (`qrscan <fixture> --profile full
  --budget-ms 0`, the table in `spec/README.md` § Examples); review every
  diff.
- `cargo test --workspace --lib` style commands: prefer
  `cargo nextest run`; doc tests via `cargo test --doc`.

## Style

Edition 2024, MSRV 1.95. Comments explain WHY/constraints, not what the
next line does. Doc comments on every public item (`missing_docs` warns).
Conventional commits, lowercase descriptions.

## Consumers — don't break them

- qrcode-ai.com landing (Nuxt): verify flow + import flow consume the
  wasm package — integration pattern in `docs/guides/nuxt-verify.mdx`.
- Future: Nika vision workflows consume the core crate.

## QR Code AI

| | QR codes | Barcodes |
| --- | --- | --- |
| **Try the scanner live** | [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) | [Barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) |
| **SDK guides** | [QR code scanner SDKs](https://qrcode-ai.com/en-US/qr-code-scanner/sdk) | [Barcode scanner SDKs](https://qrcode-ai.com/en-US/barcode-scanner/sdk) |
| **Create a code** | [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) | [Barcode generator](https://qrcode-ai.com/en-US/barcode-generator) |
