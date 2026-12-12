# Licence notes · Replicate model

This folder holds two kinds of material with different terms.

## The source in this folder: MIT

`run.py`, `cog.yaml`, `requirements.txt`, `.dockerignore`, the tests and the texts of this folder
are project-authored source under the [MIT License](LICENSE).

## The built image: MIT AND Apache-2.0, with the notices of its parts

`cog build` and `cog push` make a container image that installs the published engine wheel
`qrcode-barcode-scanner` 0.13.0 from PyPI. That wheel is published under **`MIT AND Apache-2.0`**:
MIT for the engine's project-authored source, Apache-2.0 for the GS1 Barcode Syntax Dictionary it
holds, the tables and checks generated or rewritten from it, and its reader parts derived from
rxing 0.9.3, both at once. The wheel ships the MIT `LICENSE`, the Apache-2.0 text
`LICENSE-APACHE-2.0` and the GS1 `NOTICE`, in `qrcode_barcode_scanner-0.13.0.dist-info/licenses/`
in the image's Python `site-packages`.

This folder carries the engine's notices too, and `THIRD-PARTY.md`, which says which parts derive
from rxing and from GS1 and which the wheel does not ship: `licenses/engine-0.13.0/THIRD-PARTY.md`
and `licenses/engine-0.13.0/LICENSE-APACHE-2.0` are copies of
`crates/qrcode-ai-scanner/THIRD-PARTY.md` and `crates/qrcode-ai-scanner/LICENSE-APACHE-2.0` at tag
`v0.13.0`, byte for byte (sha256 `131e194e4eb24521b45002b9e61d0097b05578aa07189d0d8a4547c214a7dcaf`
and `865b180617725f20be71aa305e82efaa8e56b3c6936d68089bc63cf91cb23087`), and
`licenses/engine-0.13.0/NOTICE` is a copy of the GS1 notice `crates/qrcode-ai-gs1/NOTICE` at that
tag, the `NOTICE` the wheel ships (sha256
`39e8aa37c1e1c88876437d0ac3aeb3e9b8e566f115edb73c344529242a7a6222`). `cog build` copies them into
the image with `run.py`. The model's own files stay MIT.

The image also holds Cog's own runtime (`cog` and `coglet` 0.23.1 from PyPI, Apache-2.0), the
Python 3.13 interpreter and the system packages of Cog's base image, each under its own licence.

Earlier preparations of this model pinned the MIT engine wheel 0.12.3, then the MIT engine wheel
0.12.0, and before it the engine wheel 0.11.0, which keeps the licence it shipped with,
AGPL-3.0-or-later. No version of them was pushed to Replicate.

## The source of the hosted model

On Replicate the model is a network service: people send it images and get reports back. The MIT
and Apache-2.0 licences do not require a source offer for that use, but the model page still links
the source of what runs:

- the engine 0.13.0: the tag
  [v0.13.0 of the engine repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/v0.13.0),
  commit `fd5df49c1a10168c867a337c5834b57b718274f0`, and the source distribution on
  [PyPI](https://pypi.org/project/qrcode-barcode-scanner/0.13.0/);
- the model: this folder, at the commit the version was pushed from,
  `https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/<commit>/integrations/replicate`.

[LISTING.md](LISTING.md) gives the exact text for the model page. When a new version is pushed,
its commit replaces `<commit>` in that text.

## More

The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md)
explains the boundaries between the MIT source, the published archives and third-party
components, and the
[licence history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx)
records earlier grants.
