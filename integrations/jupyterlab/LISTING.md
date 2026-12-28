# JupyterLab Extension Manager listing: jupyterlab-qrcode-barcode-scanner

What JupyterLab's Extension Manager reads for this extension, where each value comes from, and
the owner's steps to publish it. PyPI has served version 0.1.0 (MIT engine 0.12.0) since
24 November 2026, version 0.1.1 (MIT engine 0.12.3) since 5 December 2026 and version 0.1.2
(engine 0.13.0, `MIT AND Apache-2.0`) since 11 December 2026, each from its own tag. Version 0.1.3
(engine 0.14.0, `MIT AND Apache-2.0`) has been there since 22 December 2026, from the tag
`jupyterlab-v0.1.3`. Version 0.1.4, bundling the engine 0.14.1 under the same licence, followed the
same day from the tag `jupyterlab-v0.1.4`. Version 0.1.5, on the same engine, is
there since 23 December 2026, from the tag `jupyterlab-v0.1.5`. Version 0.1.6, bundling the engine
0.14.2, is there since 25 December 2026, from the tag `jupyterlab-v0.1.6`.
Version 0.1.7, bundling the engine 0.15.0, is there since 26 December 2026, from the tag `jupyterlab-v0.1.7`.
Version 0.1.8, on the same engine, is there since 27 December 2026, from the tag `jupyterlab-v0.1.8`.
Version 0.1.9, bundling the engine 0.16.0, is there since 28 December 2026, from the tag `jupyterlab-v0.1.9`.
[CHANGELOG.md](CHANGELOG.md) says what each version changed.

Since JupyterLab 4, the Extension Manager installs with pip from PyPI; the `install.json` of the
installed extension tells it which Python package to update or uninstall. There is no submission
form and no review. On 21 December 2026, on JupyterLab 4.7.0, a search for the full project name
`jupyterlab-qrcode-barcode-scanner` returned this extension at version 0.1.2, and the searches
"qrcode", "barcode", "qr code" and "jupyterlab-qrcode" returned nothing: 4.7 lists a fixed set of
known extensions and looks up any other one by its exact name
([jupyterlab/jupyterlab#20511](https://github.com/jupyterlab/jupyterlab/pull/20511)). JupyterLab
4.0 to 4.6 ask PyPI's XML-RPC `browse` method, which PyPI has removed, so their search fails for
every extension ([jupyterlab/jupyterlab#19932](https://github.com/jupyterlab/jupyterlab/issues/19932),
open). There, pip is the install route.

## Why a prebuilt extension

The Extension Manager installs Python packages that carry a built frontend. A kernel-side widget
would be a library to import in a notebook, not something the manager lists. The extension is
therefore a prebuilt labextension: one `py3-none-any` wheel whose frontend bundles the published
browser engine `@qrcode-ai-com/qrcode-barcode-scanner-wasm@0.16.0`. It needs no rebuild of
JupyterLab, no Node.js on the user's machine, no server extension and no kernel. The scan runs in
the browser tab.

## The package

| Field | Value |
|---|---|
| PyPI project | `jupyterlab-qrcode-barcode-scanner` |
| Version | 0.1.9, tag `jupyterlab-v0.1.9` |
| Labextension | `@qrcode-ai-com/jupyterlab-qrcode-barcode-scanner`, installed to `share/jupyter/labextensions/` by the wheel; not published to npm |
| Engine | `@qrcode-ai-com/qrcode-barcode-scanner-wasm@0.16.0`, bundled; module SHA-256 `f210687f005d8240f82f1064db82ab375effd4f8b6d0a587ea07c0dae42b0df7`, the one `distribution/releases/v0.16.0.json` records |
| Licence | `MIT AND Apache-2.0 AND ISC`: MIT for the extension's code, and the bundled engine 0.16.0 is `MIT AND Apache-2.0 AND ISC`; the wheel carries the engine's `LICENSE`, `LICENSE-APACHE-2.0`, GS1 `NOTICE` and `THIRD-PARTY.md` ([LICENSE-NOTES.md](LICENSE-NOTES.md)) |
| Wheel | `jupyterlab_qrcode_barcode_scanner-0.1.9-py3-none-any.whl`, about 1 MB |
| sdist | `jupyterlab_qrcode_barcode_scanner-0.1.9.tar.gz`, with the built labextension |

With engine 0.11.0, before the move to engine 0.12.0, the workflow `integration-jupyterlab` built
pull request #143 at head `637393f9` (merge commit `c7500ff0`) in
[run 44895450468](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/44895450468),
checked both files with `twine check --strict`, uploaded them as the artifact `jupyterlab-dist`
and printed:

```text
9dbef94d36faf9307ecc1c3f2f30cc1d5d7a5ec114c1562fbb5cdf982d23cd60  jupyterlab_qrcode_barcode_scanner-0.1.0-py3-none-any.whl
9c078315351c5282f5b2ff9dfe567e532ced9a2a3e499b30adf8a408ec1bfd00  jupyterlab_qrcode_barcode_scanner-0.1.0.tar.gz
```

The same run installed that wheel with JupyterLab 4.6.6 in a new environment, scanned the mixed
fixture through the panel with the three profiles and from the file browser, and closed its
receipt with the verdict PASS after the uninstall.

These are the digests of that commit's build. The wheel takes the dates of its entries from its
commit, so the tag's run builds other bytes; the run prints the digests it uploads, and those are
the ones PyPI must serve. For 0.1.0, which bundles engine 0.12.0 (module SHA-256
`298fd9df8bc23639d00cb8effd5f1d1a742db2f53866868aec21723468f08868`), PyPI serves the files of the
run of the tag `jupyterlab-v0.1.0`:

```text
2438e703fd003fb6e9c2c8295e49b1196edc8742995a2b170f78b00d1b51b514  jupyterlab_qrcode_barcode_scanner-0.1.0-py3-none-any.whl
422b2c047ce7613f2a3d68acc0feba0306a4ac54dd30f152f6833fc1d6b4a8b5  jupyterlab_qrcode_barcode_scanner-0.1.0.tar.gz
```

For 0.1.1, which bundles engine 0.12.3 (module SHA-256
`82f5310a063f8e0ae921d58824d4cac5dbc5450ed0dac84878a2761f68061c35`), PyPI serves the files of the
run of the tag `jupyterlab-v0.1.1`:

```text
b802da25261d20a566a6cd9762174a71c8e8dbb3a4d1b8cf51b67213e4c71927  jupyterlab_qrcode_barcode_scanner-0.1.1-py3-none-any.whl
1ed9d7927fad678b3e503330e4defe9fbc2727fa81ce6042ccd0489366035b60  jupyterlab_qrcode_barcode_scanner-0.1.1.tar.gz
```

For 0.1.2, which bundles engine 0.13.0, PyPI serves the files of the run of the tag
`jupyterlab-v0.1.2`:

```text
218edf80f9dffdf795c640afa583d9f88b7e8689e7235c4440926ef269ea1478  jupyterlab_qrcode_barcode_scanner-0.1.2-py3-none-any.whl
e0397ed46c2e3a87bd546e51e1eaaee8ab913d2422fa37dcc3cdd48b1e968d14  jupyterlab_qrcode_barcode_scanner-0.1.2.tar.gz
```

For 0.1.3, which bundles engine 0.14.0 (module SHA-256
`f8c856d828549baf05350bd4d78df53213d4495f5b149424af76b271c72642eb`), PyPI serves the files of the
run of the tag `jupyterlab-v0.1.3`:

```text
5a03bf9774466aade34d995fceba879390628cbf5d935ae5d195aaa893948044  jupyterlab_qrcode_barcode_scanner-0.1.3-py3-none-any.whl
52c9402aa0b6892204efd0920f2428774e0fcfc1ad91479455572131cd80913e  jupyterlab_qrcode_barcode_scanner-0.1.3.tar.gz
```

For 0.1.4, which bundles engine 0.14.1, PyPI serves the files of the run of the tag
`jupyterlab-v0.1.4`:

```text
43a6f772b33c01795660be1b5361df42568dc80663d8d1623b575de3ad17e9f5  jupyterlab_qrcode_barcode_scanner-0.1.4-py3-none-any.whl
9f90af50012772f681f6c8a3c6609badb1fa2d426587f9bef72d7bf6741d8f3f  jupyterlab_qrcode_barcode_scanner-0.1.4.tar.gz
```

For 0.1.5, on the same engine:

```text
c51d01b55a6c44cbb47bc070c1b0f15fcafca9dcb477035c72f1c8d5f11b44c8  jupyterlab_qrcode_barcode_scanner-0.1.5-py3-none-any.whl
c568ff1415cad7b22f4023697ff3b896889234a5bf4136f70436b7a275dbbf53  jupyterlab_qrcode_barcode_scanner-0.1.5.tar.gz
```

For 0.1.6, on the engine 0.14.2:

```text
c8a4b93e009abdd1448d13bc84ca6dd6e6b061eb7bcdaabd2e160e647fe6a007  jupyterlab_qrcode_barcode_scanner-0.1.6-py3-none-any.whl
eee25fa7a12a51d9db4ea41337b3130048412c6a54c286a52c6d1216337b25c3  jupyterlab_qrcode_barcode_scanner-0.1.6.tar.gz
```

For 0.1.7, on the engine 0.15.0:

```text
c55ea3d2326bc37b64f853cb7ca13b836eaeea3861114134f3cd312bea75dab9  jupyterlab_qrcode_barcode_scanner-0.1.7-py3-none-any.whl
1ab1be6b2828bb5ae418b4afb69e430a35494b8a5cd94efe8da38105ea95030c  jupyterlab_qrcode_barcode_scanner-0.1.7.tar.gz
```

For 0.1.8, on the same engine:

```text
8b5fc673fb54d44392cbcbf668468c337b3be79f791b4830e95a7d1a8449d71d  jupyterlab_qrcode_barcode_scanner-0.1.8-py3-none-any.whl
840244507d0a58041e5729700963a6bcd21be27420f3853e80855f1dd43f0ccc  jupyterlab_qrcode_barcode_scanner-0.1.8.tar.gz
```

For 0.1.9, on the engine 0.16.0:

```text
ec0737fe86eb94d74106370e20da7a40603f4f8fb9b121c7de31e2f1364363bd  jupyterlab_qrcode_barcode_scanner-0.1.9-py3-none-any.whl
daf506239db1aaf39216dd76a7aa0285d44d46cfe43b80457a13b5397d3142eb  jupyterlab_qrcode_barcode_scanner-0.1.9.tar.gz
```

## What the listing reads

| Extension Manager or PyPI field | Value | Source |
|---|---|---|
| Name | `jupyterlab-qrcode-barcode-scanner` | `pyproject.toml` `name` |
| Summary | Scan QR codes and barcodes in JupyterLab: right-click an image in the file browser and read the exact text of each code, in your browser, with no upload. | `package.json` `description` |
| Description (PyPI) | this folder's README, with every image and link by absolute URL | `pyproject.toml` `readme` |
| Version | 0.1.9 | `package.json` `version` |
| Authors | Thibaut Mélen, Nicolas Cella | `pyproject.toml` `authors` |
| Licence | MIT AND Apache-2.0 AND ISC | `pyproject.toml` `license` |
| Classifiers | Framework :: Jupyter :: JupyterLab :: 4, Extensions :: Prebuilt and their parents | `pyproject.toml` `classifiers` |
| Python | >= 3.9; no Python dependency, JupyterLab 4 is the user's | `pyproject.toml` |
| Homepage | <https://qrcode-ai.com/en-US/qr-code-scanner/integrations/jupyterlab> | `[project.urls]` |
| Source | <https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/integrations/jupyterlab> | `[project.urls]` |
| Bug Tracker | <https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues> | `[project.urls]` |
| Documentation, from version 0.1.5 | <https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner> | `[project.urls]` |
| Changelog, from version 0.1.5 | <https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/jupyterlab/CHANGELOG.md> | `[project.urls]` |
| Package to manage | `jupyterlab-qrcode-barcode-scanner`, with pip | `install.json` |

The privacy, terms and support pages are live after the owner's review:
<https://qrcode-ai-com.github.io/privacy/>, <https://qrcode-ai-com.github.io/terms/> and
<https://qrcode-ai-com.github.io/support/>. The package metadata does not name them: the metadata
of a PyPI release cannot change after its upload.

## Screenshot

![A QR code and barcode scanner in JupyterLab: a notebook shows the sample picture of a market table, the panel beside it lists its five codes (QR code, Data Matrix, Aztec, EAN-13 and Code 128) with their texts, and a pandas table looks three of them up](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/integrations/jupyterlab/media/scanner-panel.png)

`media/scanner-panel.png` is a real JupyterLab 4.7.0 in Chrome with the published version 0.1.4,
1440 by 920 at device scale 2; `media/scanner-panel-dark.png` is the same page in JupyterLab Dark,
which the README shows to readers in a dark page. The picture is the scene `market` of
`docs/assets/scenes`. `tests/capture_notebook.py` runs the notebook, right-clicks the picture in the
file browser, chooses **Scan for QR codes and barcodes**, switches the profile to `full`, checks the
five codes and moves the panel beside the notebook. To take both again, in an environment with
JupyterLab, pandas and the extension, after `npm ci` in `tests/wasm-browser`:

```sh
python tests/capture_notebook.py out
pngquant --quality 75-96 --speed 1 --strip --force --output media/scanner-panel.png out/scanner-panel-light.png
pngquant --quality 75-96 --speed 1 --strip --force --output media/scanner-panel-dark.png out/scanner-panel-dark.png
```

The workflow `integration-jupyterlab` drives this version's wheel in the same way on every pull
request, with the mixed sample (`tests/file-browser.mjs`), and keeps its page as a receipt.

## The owner's steps

Steps 2 and 3 were in place when the GitHub API was read on 24 November and 4 and 11 December 2026: the
environment `pypi-jupyterlab` has the owner as its required reviewer, no administrator bypass, no secret, no
variable and the one deployment rule `jupyterlab-v*` (tag), and `refs/tags/jupyterlab-v*` is in
the ruleset `distribution-tags-maintainer-only`. Step 1 is on PyPI and cannot be read from the
repository; the upload of 0.1.0 through it shows that it was in place. The tag `jupyterlab-v0.1.0`
and the PyPI project have existed since 24 November 2026.

### Once

1. **The PyPI pending publisher.** Sign in to <https://pypi.org> as the account that will own the
   project, open **Your account**, then **Publishing**. Under **Add a new pending publisher**,
   choose **GitHub** and enter:

   | Field | Value |
   |---|---|
   | PyPI Project Name | `jupyterlab-qrcode-barcode-scanner` |
   | Owner | `qrcode-ai-com` |
   | Repository name | `qrcode-barcode-scanner-rust` |
   | Workflow name | `python-plugins-publish.yml` |
   | Environment name | `pypi-jupyterlab` |

   In that workflow, `jupyterlab-build` builds and judges the two files on every run, and
   `jupyterlab-publish` uploads them on a `jupyterlab-v*` tag only, in that environment
   (RELEASING.md § Python plugin packages).

   Press **Add**. The first upload from that workflow and environment creates the project.

2. **The environment.** In the repository, open **Settings**, **Environments**, **New
   environment**, and name it `pypi-jupyterlab`. Under **Deployment protection rules**, tick
   **Required reviewers**, add the owner, and leave **Allow administrators to bypass** unticked.
   Under **Deployment branches and tags**, choose **Selected branches and tags**, then **Add
   deployment branch or tag rule**, ref type **Tag**, pattern `jupyterlab-v*`. Add no secret and no
   variable. Press **Save protection rules**.

3. **The tag rule.** Open **Settings**, **Rules**, **Rulesets**, then the ruleset of distribution
   tags. Under **Target tags**, **Add target**, **Include by pattern**, enter `jupyterlab-v*` and
   save.

### Each release

4. **The release commit.** The README is the PyPI description of the version: it cannot change once
   uploaded. Merge it to `main` with the version, the engine and the picture of the release, and wait
   for `integration-jupyterlab` to pass on that pull request. Check that the Homepage page answers.

5. **The tag.** Tag the merged commit and push the tag:
   `git tag -a jupyterlab-v0.1.9 <commit> -m 'JupyterLab extension 0.1.9'`, then
   `git push origin jupyterlab-v0.1.9`.

6. **The run.** Open **Actions**, **Publish · Python plugins**, the run of that tag. When
   `jupyterlab-build` has passed, it prints the two digests. `jupyterlab-publish` waits: press
   **Review deployments**, tick `pypi-jupyterlab` and **Approve and deploy**. It checks the tag,
   re-inspects the two files, compares them with what PyPI serves and uploads them through OIDC.

7. **Read back PyPI.** Open <https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/0.1.9/>.
   **Download files** lists the wheel and the sdist with the digests the run printed, and each
   file's **Provenance** names the workflow `python-plugins-publish.yml`.

8. **Read back the install.** In a new environment with JupyterLab 4, run
   `python -m pip install jupyterlab-qrcode-barcode-scanner`, check that
   `jupyter labextension list` shows `@qrcode-ai-com/jupyterlab-qrcode-barcode-scanner`, open
   JupyterLab, open the **QR Code & Barcode Scanner** card of the launcher and scan the sample:
   both codes are listed. In JupyterLab 4.7 or later, type the full project name in the Extension
   Manager: it must offer 0.1.9.

A file on PyPI is immutable. A mistake is a new extension version and a new tag.
