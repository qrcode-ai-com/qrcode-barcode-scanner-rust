# Publishing the Ruby gem on rubygems.org

The gem has its own release tag, `gem-vX.Y.Z`. Each step below that signs in, accepts terms,
configures trust or approves a deployment is the owner's; no workflow performs it.

## The published version

[Version 0.16.0](https://rubygems.org/gems/qrcode-barcode-scanner/versions) is on rubygems.org since 28 December 2026, 05:31 UTC. The five
gems come from the tag `gem-v0.16.0`, commit `71fd025f19858fcb5c64fa4ef0fce36f18ee0f90`, and
[run 52227872467](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/52227872467).

| Platform | sha256 of the gem |
| --- | --- |
| `x86_64-linux-gnu` | `6e43d1afd3d36be392343beccffc32dff08393a5c8b2ef4db2b0998c2915915a` |
| `aarch64-linux-gnu` | `1fe20f428629ea3ba5092c3cfeddc635d27239d00d6fbe0f2ea5642c77ee275a` |
| `x86_64-darwin` | `6d0b9284de17940ce1a00fe616498af4ade0915f8bc199cf4e1d55e67c5f460f` |
| `arm64-darwin` | `2adfd4080a10c4fbc729b3889cc4bea60dda14dbe9255d631f6ee6cb0710b4f3` |
| `x64-mingw-ucrt` | `69185d6bcdfac3b1aa6ec57e1d0f842173b6e14cf594d4438c050ad2eaba29c2` |

The same day, `gem install qrcode-barcode-scanner` fetched it from rubygems.org in three new
containers: Ruby 3.3.14 and 4.0.10 on Linux ARM64, Ruby 3.4.13 on Linux x64. Each read the two
codes of a parcel picture and the five codes of a market picture, then removed the gem. On macOS
and Windows, the run above installed the gem files before the push; nobody has installed them from
rubygems.org there yet.

## What a release pushes

One version of the gem `qrcode-barcode-scanner`, as five platform gems built by
`.github/workflows/ruby.yml` from the commit of the gem's tag. The gem's version is the engine's.

| Field | Value |
| --- | --- |
| Gem name | `qrcode-barcode-scanner` |
| Platforms | `x86_64-linux-gnu`, `aarch64-linux-gnu`, `x86_64-darwin`, `arm64-darwin`, `x64-mingw-ucrt` |
| Summary | Read QR codes and barcodes from an image in Ruby and Rails, offline. |
| Authors | QR Code AI |
| Licenses | MIT, Apache-2.0 and ISC, all at once (`LICENSE-NOTES.md` says why; the gem ships the three texts, `NOTICE` and `THIRD-PARTY.md`) |
| Homepage | `https://qrcode-ai.com/en-US/qr-code-scanner/sdk/ruby` |
| Documentation | `https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/bindings/ruby/README.md` |
| Changelog | `https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/CHANGELOG.md` |
| Source code | `https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust` |
| Bug tracker | `https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues` |
| Ruby | `>= 3.3`, RubyGems `>= 3.3.22` |
| Dependency | `ffi ~> 1.17` |
| MFA | `rubygems_mfa_required: true` |

There is no generic (`ruby` platform) gem: without its native library a gem could not scan, and
building the engine at install time would need its whole Rust source and toolchain. A Ruby on
another system, Alpine and other musl Linux included, gets no gem from `gem install`.

## Where the built gems are

Every run of the workflow `Ruby gem` uploads the artifact **`ruby-gems`**: `feed/` holds the five
`.gem` files and `gems.json` is the receipt of their inspection, with the sha256 of each gem, of
its one native library and of every file inside it, and the source commit. The gem's dates are
the commit's, so a gem's sha256 belongs to one commit: read it from the receipt of the run on the
tag, not from an earlier branch run. The artifacts `ruby-gem-consumer-*` hold the six clean-Ruby
receipts (`acceptance-ruby-gem-<platform>-ruby<line>.json`) and the `facts-*.json` of each scan.

## Account and trust setup, by the owner

1. Sign in to [rubygems.org](https://rubygems.org/sign_in) with the account that will own the
   gem, and [enable multi-factor authentication](https://guides.rubygems.org/setting-up-multifactor-authentication)
   for the UI and the API. The gem requires MFA for every owner action.
2. Open the [pending trusted publishers](https://rubygems.org/profile/oidc/pending_trusted_publishers)
   page and click **Create**. Enter exactly:

   | Field | Value |
   | --- | --- |
   | Gem name | `qrcode-barcode-scanner` |
   | Repository owner | `qrcode-ai-com` |
   | Repository name | `qrcode-barcode-scanner-rust` |
   | Workflow filename | `ruby.yml` |
   | Environment | `rubygems` |
   | Workflow repository owner and name | leave empty |

   Click **Create Pending trusted publisher**. The repository name is the current one: the old
   name `qrcode-barcode-scanner` only redirects, and GitHub signs its tokens with the new one.
   After the first push the pending publisher becomes the gem's trusted publisher and the owner
   becomes the gem's owner. A pending publisher lasts about 12 hours: create it just before the
   approval. Its page shows the number of the account that will own the gem; the first push must
   name it, so `owner` in `ruby.yml` holds it (`259873`, public in
   [the account's profile](https://rubygems.org/api/v1/profiles/qrcode-ai-com.json)).
3. In the engine repository on GitHub, **Settings → Environments → New environment**, name it
   **`rubygems`**. Under **Required reviewers** add `ThibautMelen` alone. Under **Deployment
   branches and tags** choose **Selected branches and tags** and add one rule: type **Tag**,
   pattern **`gem-v*`**. Add no branch rule and no secret or variable.

The job `preflight` reads that environment (one reviewer, `ThibautMelen`; one tag rule, `gem-v*`)
and the canonical repository name and immutable ID **before** the publishing job can be
scheduled. Nothing creates it: a missing or different environment fails the run of a `gem-v` tag.

## The tag and the owner's approval

The engine tag `vX.Y.Z` builds and checks the gems and publishes none. Once that version is
released, put the tag `gem-vX.Y.Z` on a commit of `main` whose workspace still has that version:

```sh
git tag -a gem-vX.Y.Z <commit> -m 'Ruby gem X.Y.Z'
git push origin gem-vX.Y.Z
```

The run compares `crates`, `Cargo.toml` and `Cargo.lock` with the tag `vX.Y.Z` and stops when one
differs, so the gem holds the released engine; the page and the fields of the gem may be newer.
The publishing job waits for the binding tests, the five native floors, the gem inspection and the
six clean-Ruby consumers. Open the run, choose **Review deployments**, select **rubygems**, then
**Approve and deploy**. This click is the owner's. A manual run, a branch or another tag family
only inspects.

Before the token is requested, and again just before the push, the job checks the receipt's
digest, each gem file by file, the five native libraries against their floors, the tag, the
protected environment and what rubygems.org already holds. It then pushes, with
`gem push --host https://rubygems.org`, only the gems of the receipt that rubygems.org does not
hold. A gem it already holds must be the very same file; another file under the same version
stops the job. A push that stopped after some platforms can therefore be run again and pushes
only the rest. A version is never replaced, and none is yanked by automation.

## After each push

On a clean Ruby 3.3 or later of each of the five systems, `gem install qrcode-barcode-scanner`
must fetch that system's gem and `ruby bindings/ruby/acceptance/scan.rb IMAGE OUT` must read both
codes of `fixtures/symbology/mixed-code128-qr.png` in the three profiles. Record the version, the
five sha256 and what was installed in the section above, and the version in
[the distribution table](../../distribution/README.md).

Sources: [trusted publishing](https://guides.rubygems.org/trusted-publishing/),
[MFA](https://guides.rubygems.org/setting-up-multifactor-authentication),
[platforms](https://guides.rubygems.org/platforms),
[GitHub environments](https://docs.github.com/en/actions/how-tos/deploy/configure-and-manage-deployments/manage-environments).
