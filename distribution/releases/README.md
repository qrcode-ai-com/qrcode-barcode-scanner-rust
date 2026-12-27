<p align="center">
  <a href="https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-archives-dark.gif?v=ff311a7f4e1b">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/banner-archives-light.gif?v=5cfa7f3d7831" alt="Prebuilt qrscan for Linux, macOS and Windows: the GitHub mark, the commands that download, check and run an archive, and a QR code and a barcode being read" width="100%">
    </picture>
  </a>
</p>

# Release manifests

These manifests support reproducible release maintenance: they connect public artifacts to exact commits, sizes and checksums, and identify the source files that pin those values. They are metadata and update tooling, not an installation channel. A prepared manifest or a successful update rehearsal neither creates a tag nor publishes a package.

The [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner) are QR Code AI’s browser scanning entry points. For the corresponding development route, the [QR code scanner SDK guide](https://qrcode-ai.com/en-US/qr-code-scanner/sdk) and [barcode scanner SDK guide](https://qrcode-ai.com/en-US/barcode-scanner/sdk) connect this documentation to the two product journeys. If a product page is unavailable, the instructions and references in this README remain the starting point for this source directory.

To prepare a sample for later consumer checks, without replacing frozen release evidence, use the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator). Keep the original payload with the exported image so that you can compare the scan result with the value you intended to encode.

These files describe packages for developers. People who only scan can take the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app), free on iPhone and Android.

One file per public engine release: `vX.Y.Z.json`. It holds the tag, its commit and the hash of
every public file of that release, read from the public addresses.

Recipes, demos, integrations and consumer checks pin some of these values: the checksum list of
the release, an archive, the executable inside it, a wheel, the browser module. The manifest is
where such a value comes from, so a new release is one file to read, not a search through the
repository.

## What a manifest holds

| Key | What it is | Read from |
| --- | --- | --- |
| `tag`, `version`, `tag_object`, `commit` | The release tag and the commit it points to. | The repository, with `git ls-remote`. |
| `source_date_epoch` | The commit time that every prebuilt archive records. | `build-info.json` in each archive. |
| `release.checksums` | The checksum list of the GitHub release. | The release download address. |
| `release.assets` | Each file the list names: hash and size. A prebuilt archive also gives its target and the hash of the executable it contains. | The same address; the archive is opened in memory. |
| `crates` | The two crates: hash and size of each `.crate` file. | `static.crates.io`, checked against the cksum of the crates.io index. |
| `npm` | The Node package, the platform packages it depends on and the browser package: integrity, shasum and size of each tarball. The browser package also gives the hash of its WebAssembly module. | `registry.npmjs.org`. |
| `pypi` | Every file of the Python package: hash, size and address. | `pypi.org`. |

Every hash is computed from the downloaded bytes, then compared with what the place declares. A
yanked crate or file, an archive built from another commit and a tarball on a foreign address
are refused.

A manifest has no date and no machine detail: the same release always gives the same bytes.

## Use it

```sh
# After a release is public: write its manifest, once.
python3 scripts/release-manifest.py build --tag vX.Y.Z --out distribution/releases/vX.Y.Z.json

# At any time: read the public release again and compare.
python3 scripts/release-manifest.py verify distribution/releases/vX.Y.Z.json
```

Both read the public addresses anonymously and download about 70 MB. Nothing is built, installed
or published. `verify` names each value that differs. A difference means a public file or a
registry answer changed after the manifest was written: find out why before changing the file.

A manifest is written once and never edited by hand. The workflow
[`release-manifest.yml`](../../.github/workflows/release-manifest.yml) runs the program's
self-test and `verify` on every pull request that touches this folder or the program.

The container image, the Linux packages, the AppImage and the hosted examples have their own
tags and are not in this file. The image keeps its own record,
[`docker/v0.11/release-0.11.0.json`](../docker/v0.11/release-0.11.0.json).

<!-- qrcode-ai-readme-actions:v2 -->

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=How%20do%20I%20check%20that%20a%20file%20I%20downloaded%20belongs%20to%20a%20release%20of%20this%20scanner%3F%20This%20is%20about%20Release%20manifests%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20These%20manifests%20support%20reproducible%20release%20maintenance%3A%20they%20connect%20public%20artifacts%20to%20exact%20commits%2C%20sizes%20and%20checksums%2C%20and%20identify%20the%20source%20files%20that%20pin%20those%20values.%20They%20are%20metadata%20and%20update%20tooling%2C%20not%20an%20installation%20channel.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Freleases%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=How%20do%20I%20check%20that%20a%20file%20I%20downloaded%20belongs%20to%20a%20release%20of%20this%20scanner%3F%20This%20is%20about%20Release%20manifests%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20These%20manifests%20support%20reproducible%20release%20maintenance%3A%20they%20connect%20public%20artifacts%20to%20exact%20commits%2C%20sizes%20and%20checksums%2C%20and%20identify%20the%20source%20files%20that%20pin%20those%20values.%20They%20are%20metadata%20and%20update%20tooling%2C%20not%20an%20installation%20channel.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Freleases%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=How%20do%20I%20check%20that%20a%20file%20I%20downloaded%20belongs%20to%20a%20release%20of%20this%20scanner%3F%20This%20is%20about%20Release%20manifests%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20These%20manifests%20support%20reproducible%20release%20maintenance%3A%20they%20connect%20public%20artifacts%20to%20exact%20commits%2C%20sizes%20and%20checksums%2C%20and%20identify%20the%20source%20files%20that%20pin%20those%20values.%20They%20are%20metadata%20and%20update%20tooling%2C%20not%20an%20installation%20channel.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Freleases%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=How%20do%20I%20check%20that%20a%20file%20I%20downloaded%20belongs%20to%20a%20release%20of%20this%20scanner%3F%20This%20is%20about%20Release%20manifests%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20These%20manifests%20support%20reproducible%20release%20maintenance%3A%20they%20connect%20public%20artifacts%20to%20exact%20commits%2C%20sizes%20and%20checksums%2C%20and%20identify%20the%20source%20files%20that%20pin%20those%20values.%20They%20are%20metadata%20and%20update%20tooling%2C%20not%20an%20installation%20channel.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdistribution%2Freleases%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
How do I check that a file I downloaded belongs to a release of this scanner? This is about Release manifests, part of the open-source QR Code & Barcode Scanner by QR Code AI. Provided README context (verify against the sources): These manifests support reproducible release maintenance: they connect public artifacts to exact commits, sizes and checksums, and identify the source files that pin those values. They are metadata and update tooling, not an installation channel. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/distribution/releases/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/sdk https://qrcode-ai.com/en-US/barcode-scanner/sdk https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Who pins a release value: `pins.toml`

About 150 files of this repository name the engine version or a hash of the public release.
[`pins.toml`](pins.toml) says what each of them follows, and
`scripts/release-fanout.py` keeps them true.

| Kind | What the mention follows | When it moves |
| --- | --- | --- |
| `tree` | The version of this source: the workspace version of `Cargo.toml`. What a package says of itself, such as the links of a package README to its own tag. | In the release commit, before the tag. |
| `engine` | The public engine release: the manifest that `pins.toml` names. Install lines, links to the release, recipes and the consumer checks of the release. | Once the release is public and has its manifest. |
| `held` | A destination with its own publication: a package repository, the container image, the hosted examples, the agent integrations. | By hand, when that destination is published again. |
| `keep` | A statement that never moves: what a version brought, or the version of another product. | Never. |
| frozen | A whole file that is a dated record or is written by another tool. | Never by this program. |

```sh
python3 scripts/release-fanout.py check                  # every mention equals what it follows
python3 scripts/release-fanout.py check --list held      # the mentions of one kind, to review
python3 scripts/release-fanout.py render                 # rewrite the tree and engine mentions
python3 scripts/release-fanout.py render --engine vX.Y.Z.json   # after a release is public
```

`check` runs in ci on every pull request. It fails when:

- a file names a release version and no rule classifies it: classify it in `pins.toml`;
- a mention differs from what it follows, or runs ahead of the public release: run `render`;
- a hash of a manifest appears where no `[[value]]` rule pins it: add the rule;
- a file of a `[[commit]]` rule names a release and a commit that is not the one of its manifest: a `held` destination moves
  its version and its commit together;
- a rule matches nothing any more: correct or remove it.

With `--engine`, `render` also runs `scripts/sync-packaging-recipes.py write`. That program
writes what a manifest does not hold: the crate lists of the MacPorts and FreeBSD ports, and
the dated changelog entries and release dates of the Debian, Ubuntu, Fedora, openSUSE and
AppImage packages. It reads `Cargo.lock` from the commit of the release, so fetch its tag first.

`render` writes only the `tree` and `engine` mentions and the pinned values. It cannot write:

- a `held` mention. Each destination moves with its own publication, one at a time;
- a line that names a release line without its last number, such as "the 0.11
  changelog". `check --list lines` prints them: read them at each release;
- a lock file. Regenerate it with its package manager.

The program's self-test rehearses the next release of this repository in memory: it moves the
workspace version and a stand-in manifest, renders, and checks that every `tree` and `engine`
mention moved and that no `held`, `keep` or frozen one did.

Maintained by **Thibaut Mélen & Nicolas Cella** for [QR Code AI](https://qrcode-ai.com/en-US), a product of **SuperNovae Studio**. The license of each component is stated in its own license files.

<!-- qrscan-source-license:v1 -->

## Source license

The code and documentation written for this project are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute them in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version, and the engine a package installs or contains can have other terms than the package itself. Read the license files of the version you install; the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) covers the older ones.

<!-- /qrscan-source-license:v1 -->
