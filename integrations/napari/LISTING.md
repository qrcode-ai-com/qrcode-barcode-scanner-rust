# napari hub listing: napari-qrcode-barcode-scanner

What the napari hub and napari's plugin manager show for this plugin, where each value comes from,
and the owner's steps to publish a version. Version 0.1.0, on engine 0.11.0, has been on PyPI since
22 November 2026, published from the tag `napari-v0.1.0`, and the napari hub listed it on
24 November 2026. Version 0.1.1, on the MIT engine 0.12.0, has been on PyPI since 24 November
2026, published from the tag `napari-v0.1.1`, and napari's plugin index served it when it was read
on 27 November 2026. Version 0.1.2, on the MIT engine 0.12.1, has been on PyPI since 27 November
2026, published from the tag `napari-v0.1.2`, and napari's plugin index served it when it was read
on 4 December 2026. Version 0.1.3, on the MIT engine 0.12.3, has been on PyPI since 5 December
2026, published from the tag `napari-v0.1.3`, and napari's plugin index served it when it was read
on 11 December 2026. Version 0.1.4, on the engine 0.13.0, published under `MIT AND Apache-2.0`,
has been on PyPI since 11 December 2026, published from the tag `napari-v0.1.4`. Version 0.1.5, on
the engine 0.14.0, under the same `MIT AND Apache-2.0`, has been on PyPI since 22 December 2026,
published from the tag `napari-v0.1.5`. Version 0.1.6, on the engine 0.14.1, followed the same day from
the tag `napari-v0.1.6`. Version 0.1.7, on the same engine, has been on PyPI since 23 December 2026,
published from the tag `napari-v0.1.7`. Version 0.1.8, on the engine 0.14.2, has been on PyPI
since 25 December 2026, published from the tag `napari-v0.1.8`. Version 0.1.9, on the engine 0.15.0, has been on PyPI
since 26 December 2026, published from the tag `napari-v0.1.9`. Version 0.1.10, on the engine 0.16.0, has been on PyPI
since 28 December 2026, published from the tag `napari-v0.1.10`; neither listing shows a version before PyPI serves it. [CHANGELOG.md](CHANGELOG.md) says what each
version changed.

The napari hub lists a plugin that has a release on PyPI with the `Framework :: napari` classifier,
a valid npe2 manifest declared by the `napari.manifest` entry point and `visibility: public`. It
reads them from npe2api (`api.napari.org`), which rebuilds its index daily, and refreshes up to
every 4 hours. There is no submission form.

## The package

| Field | Value |
|---|---|
| PyPI project | `napari-qrcode-barcode-scanner` |
| Version | 0.1.10, tag `napari-v0.1.10` |
| Engine | `qrcode-barcode-scanner==0.16.0`, installed from PyPI as a dependency; the plugin does not bundle it |
| Licence | MIT (`License-Expression: MIT`, `LICENSE`) for the plugin; the engine wheel 0.16.0 is `MIT AND Apache-2.0 AND ISC` and ships its own `LICENSE`, `LICENSE-APACHE-2.0` and GS1 `NOTICE` |
| Wheel | `napari_qrcode_barcode_scanner-0.1.10-py3-none-any.whl` |
| sdist | `napari_qrcode_barcode_scanner-0.1.10.tar.gz` |

Version 0.1.3 installed the MIT engine wheel 0.12.3, version 0.1.2 the MIT engine wheel 0.12.1,
and version 0.1.1 the MIT engine wheel 0.12.0.
Version 0.1.0 installed the engine wheel 0.11.0, which keeps the licence it shipped with, AGPL-3.0-or-later. Before that release, the job
`napari` of `integration-python-hosts` built commit `3612ef3` of pull request #137 on CI
(run [44886529397](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/44886529397), 21 November 2026), checked both files with
`twine check --strict` and printed:

```text
e0074a12390d19b195bd29a583a5875658f9007fcbf810ed9783e473fdbe96e3  napari_qrcode_barcode_scanner-0.1.0-py3-none-any.whl
06523bc8963baa0a152b368887aa7a9baa73dab366d3afd0fa934336805a3acc  napari_qrcode_barcode_scanner-0.1.0.tar.gz
```

These are the digests of that commit's build. Each build of a commit puts the same entries, with
the same dates, in its wheel: a rebuild of `3612ef3` on macOS gave the same entries and other
compressed bytes, as its zlib differs. The sdist's archive dates change with each build. So the
tag's run builds other bytes, prints the two digests it uploads and uploads those very files: they
are the ones PyPI must serve. For 0.1.0, PyPI serves the files of the tag's run:

```text
e86fe7682296b6f7b3e2cbed1a29c5de804ea3e4898f8c43b586fa18f5d70db1  napari_qrcode_barcode_scanner-0.1.0-py3-none-any.whl
38ee01ca23d85a134c3c813a40dda6a2a119d80af6eea4800c9e789b1e1eee88  napari_qrcode_barcode_scanner-0.1.0.tar.gz
```

For 0.1.1, PyPI serves the files of the run of the tag `napari-v0.1.1`:

```text
9ffc6e39fc8fe66fdced7540c50cfdd3ed11dc3eb5ca720b7b76c2620b3b61a5  napari_qrcode_barcode_scanner-0.1.1-py3-none-any.whl
b64201dace7cbb6cc301bbfdc423fa9616126c4827dbf26f19fb3e190c3db37e  napari_qrcode_barcode_scanner-0.1.1.tar.gz
```

For 0.1.2, PyPI serves the files of the run of the tag `napari-v0.1.2`:

```text
20a36ad1a91b6e17f6394a3df93a1fc031f086b3da61a42b5b5944312bbe990e  napari_qrcode_barcode_scanner-0.1.2-py3-none-any.whl
93b192f6082cf7968743d58a2eedac956a32da9c1979c7fe36207f2de6750837  napari_qrcode_barcode_scanner-0.1.2.tar.gz
```

For 0.1.3, PyPI serves the files of the run of the tag `napari-v0.1.3`:

```text
e2a696229bfa5389570e0e2a9ce417999e7edb70f4ff95760b426317f96af0ce  napari_qrcode_barcode_scanner-0.1.3-py3-none-any.whl
cf699af491e4565a57d1a094ebee8e7f169f01bb3e916079b1afbdbe91de3171  napari_qrcode_barcode_scanner-0.1.3.tar.gz
```

For 0.1.4, PyPI serves the files of the run of the tag `napari-v0.1.4`:

```text
46c9da8c7327c7174cc69b1d5fdf994ace7c000cb80551d79dd4f4ac720bb3b6  napari_qrcode_barcode_scanner-0.1.4-py3-none-any.whl
81e16de06b6331c2c47fcebfdbd04f8e96a15ee857d21362b0bd6cba70e1f19c  napari_qrcode_barcode_scanner-0.1.4.tar.gz
```

For 0.1.5, PyPI serves the files of the run of the tag `napari-v0.1.5`:

```text
38147f8e310413d35a995b4661f0d9905eebd6f77b973e132dae2ce6783b2abf  napari_qrcode_barcode_scanner-0.1.5-py3-none-any.whl
98d25b6155a97e87f0d36934a009176787db3d9e58c5d6abc8c8b284d1185fb9  napari_qrcode_barcode_scanner-0.1.5.tar.gz
```

For 0.1.6, PyPI serves the files of the run of the tag `napari-v0.1.6`:

```text
25d7419f9d17af201aa41d7be7c35b00030f5b9aaf7a0fd4242889357da7562d  napari_qrcode_barcode_scanner-0.1.6-py3-none-any.whl
8d65ed5f129361150785b98250fbcdf39f52879288ba56d9c50bdfc1437e9ede  napari_qrcode_barcode_scanner-0.1.6.tar.gz
```

For 0.1.7, PyPI serves the files of the run of the tag `napari-v0.1.7`:

```text
e6c12e1f17d5fbf02e973071337bdbc06781c6bd7f921d380f56741b1f9ff0b6  napari_qrcode_barcode_scanner-0.1.7-py3-none-any.whl
fe8102fe8d1e59d74d313d2d25b154860e412219ddcfeb914ef66cb4a2b4c166  napari_qrcode_barcode_scanner-0.1.7.tar.gz
```

For 0.1.8, PyPI serves the files of the run of the tag `napari-v0.1.8`:

```text
13743bb8bda815401de78a1a0213379f77fb95bae510af0aa46284df10689986  napari_qrcode_barcode_scanner-0.1.8-py3-none-any.whl
f4913d24195f4860989dfa7cda244efca2df074a73b934a045c4af4f461b3b42  napari_qrcode_barcode_scanner-0.1.8.tar.gz
```

For 0.1.9, PyPI serves the files of the run of the tag `napari-v0.1.9`:

```text
94e97f9eff0531a98ca997be21c76725a8c831b24314df21d64a5d72f607f971  napari_qrcode_barcode_scanner-0.1.9-py3-none-any.whl
214938c93200efbd71ae6f098895235cf2c228113c3004d6e8997051fe20524d  napari_qrcode_barcode_scanner-0.1.9.tar.gz
```

For 0.1.10, PyPI serves the files of the run of the tag `napari-v0.1.10`:

```text
b920ba24707ffee3a1e8874d2d0ae8a937c04c53eea95e969dc3cc8a5bee01d6  napari_qrcode_barcode_scanner-0.1.10-py3-none-any.whl
fe4391671762d26e900ac0b3a8bd2c74c95994d18fdcf72d65f9d596bc674dac  napari_qrcode_barcode_scanner-0.1.10.tar.gz
```

The run of each tag prints the two digests of its version the same way.

## What the listing reads

| Hub field | Value | Source |
|---|---|---|
| Name | `napari-qrcode-barcode-scanner` | `pyproject.toml` `name` |
| Display name | QR Code & Barcode Scanner | `napari.yaml` `display_name` |
| Summary | Scan QR codes and barcodes in napari: outline each code of an image layer and read its exact text, on your own machine. | `pyproject.toml` `description` |
| Description | this folder's README, with every image and link by absolute URL | `pyproject.toml` `readme` |
| Visibility | public | `napari.yaml` `visibility` |
| Categories | Measurement, Utilities | `napari.yaml` `categories` |
| Contributions | the widget "Scan QR codes and barcodes" and its command; from version 0.1.7, two samples under **File**, **Open Sample** | `napari.yaml` `contributions` |
| Authors | Thibaut Mélen, Nicolas Cella | `pyproject.toml` `authors` |
| Licence | MIT | `pyproject.toml` `license` |
| Python | >= 3.11 (napari 0.10 needs 3.11) | `pyproject.toml` `requires-python` |
| Operating systems | macOS, Windows, Linux | the classifier `Operating System :: OS Independent` |
| Requirements | numpy >= 1.24, magicgui >= 0.8, qrcode-barcode-scanner == 0.16.0; napari and Qt are the user's | `pyproject.toml` `dependencies` |
| Homepage | <https://qrcode-ai.com/en-US/qr-code-scanner/integrations/napari> | `[project.urls]` |
| Documentation, from version 0.1.7 | <https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner> | `[project.urls]` |
| Changelog, from version 0.1.7 | <https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/napari/CHANGELOG.md> | `[project.urls]` |
| Source Code (the hub's GitHub link) | <https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust> | `[project.urls]` |
| Bug Tracker | <https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues> | `[project.urls]` |

The privacy, terms and support pages are live after the owner's review:
<https://qrcode-ai-com.github.io/privacy/>, <https://qrcode-ai-com.github.io/terms/> and
<https://qrcode-ai-com.github.io/support/>. The package metadata does not name them: the metadata
of a PyPI release cannot change after its upload.

## Screenshot

![A barcode scanner in napari: the sample picture of a pink cosmetic carton is open as an image layer, its Data Matrix code is outlined and labelled Data Matrix: 010950600013435210AB12 in a new shapes layer, and napari's features table lists the text beside the plugin's form](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/integrations/napari/media/napari-window.png)

`media/napari-window.png` is the window of a real napari 0.10.0 with the published version 0.1.6,
1440 by 800 points at two pixels a point, in napari's dark theme; `media/napari-window-light.png` is
the same window in the light theme, which the README shows to readers in a light page. The picture is
the scene `skincare` of `docs/assets/scenes`. To take them again, in an environment with the plugin,
napari and PyQt6, on a screen with two pixels a point:

```sh
python tests/capture_window.py --scene skincare --size 1440x800 --out media/napari-window.png
python tests/capture_window.py --scene skincare --size 1440x800 --theme light --out media/napari-window-light.png
pngquant --quality 75-96 --speed 1 --strip --force --ext .png media/napari-window*.png
```

The job `napari-window` of `integration-python-hosts` runs the same script on every pull request,
on a virtual display (xvfb, 1600 by 1000) with PyQt6 6.12.1 and with this version's wheel, installed
with engine 0.16.0 in a new environment. There it opens the mixed sample from its file, adds the
widget as the Plugins menu does, runs a `full` scan and checks both labels and the notification
before it saves the window. It then opens an image with no code, which adds no layer,
and a broken PNG, which napari refuses. Last, it presses **Run** on a stack, on a window that holds
only a points layer and on an empty window: each gives one warning that says what to do, and no
error box.

## The owner's steps

Steps 1 to 3 were done on 22 November 2026, and version 0.1.0 was published through them. The
pending publisher was added under the PyPI organization `qrcode-ai`, so the project the first upload
created belongs to that organization. When the GitHub API was read again on 24 and 27 November and
4 and 11 December 2026, the environment `pypi-napari` had the owner as its required reviewer, no
administrator bypass, no secret, no variable and the one deployment rule `napari-v*` (tag), and
`refs/tags/napari-v*` was in the ruleset `distribution-tags-maintainer-only`. A next version needs
none of them again: it starts at step 4.

### Once

1. **The PyPI pending publisher.** Sign in to <https://pypi.org> as the account that will own the
   project, open **Your account**, then **Publishing**. Under **Add a new pending publisher**,
   choose **GitHub** and enter:

   | Field | Value |
   |---|---|
   | PyPI Project Name | `napari-qrcode-barcode-scanner` |
   | Owner | `qrcode-ai-com` |
   | Repository name | `qrcode-barcode-scanner-rust` |
   | Workflow name | `python-plugins-publish.yml` |
   | Environment name | `pypi-napari` |

   Press **Add**. The first upload from that workflow and environment creates the project.

2. **The environment.** In the repository, open **Settings**, **Environments**, **New
   environment**, and name it `pypi-napari`. Under **Deployment protection rules**, tick
   **Required reviewers**, add the owner, and leave **Allow administrators to bypass** unticked.
   Under **Deployment branches and tags**, choose **Selected branches and tags**, then **Add
   deployment branch or tag rule**, ref type **Tag**, pattern `napari-v*`. Add no secret and no
   variable. Press **Save protection rules**.

3. **The tag rule.** Open **Settings**, **Rules**, **Rulesets**, then the ruleset of distribution
   tags. Under **Target tags**, **Add target**, **Include by pattern**, enter `napari-v*` and save.

### Each release

4. **The release commit.** The README is the PyPI description of the version: it cannot change once
   uploaded. Merge it to `main` with the version, the engine pin and the picture of the release, and
   wait for `integration-python-hosts` to pass on that pull request. Check that the Homepage page
   answers.

5. **The tag.** Tag the merged commit and push the tag:
   `git tag -a napari-v0.1.10 <commit> -m 'napari plugin 0.1.10'`, then
   `git push origin napari-v0.1.10`.

6. **The run.** Open **Actions**, **Publish · Python plugins**, the run of that tag. When
   `napari-build` has passed, it prints the two digests. `napari-publish` waits: press **Review
   deployments**, tick `pypi-napari` and **Approve and deploy**. It checks the tag, re-inspects the
   two files, compares them with what PyPI serves and uploads them through OIDC.

7. **Read back PyPI.** Open <https://pypi.org/project/napari-qrcode-barcode-scanner/0.1.10/>.
   **Download files** lists the wheel and the sdist with the digests the run printed, and each
   file's **Provenance** names the workflow `python-plugins-publish.yml`. Installing version 0.1.10
   from PyPI in a new environment must install the engine wheel 0.16.0 with it.

8. **Read back the napari hub.** After npe2api's next daily build and up to 4 hours more, the
   plugin's page at <https://napari-hub.org/plugins/napari-qrcode-barcode-scanner> shows the new
   version, with the display name, the summary, the README and the GitHub link of the table above.

9. **Read back napari's plugin manager.** In napari 0.10.0, open **Plugins**, **Install/Uninstall
   Plugins**, search for `qrcode`, install **QR Code & Barcode Scanner** and restart napari. Open
   the sample image, then **Plugins**, **Scan QR codes and barcodes (QR Code & Barcode
   Scanner)**, and press **Run**: both codes are outlined.

A file on PyPI is immutable. A mistake is a new plugin version and a new tag.
