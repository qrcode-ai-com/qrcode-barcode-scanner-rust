# Maintain the GitHub Action

The action is written in the engine repository, [`qrcode-ai-com/qrcode-barcode-scanner-rust`](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust), in the folder `integrations/github-action`. This page is for the people who change it; to use the action, read the [README](README.md).

## Tests

From the root of the engine repository:

```sh
cd integrations/github-action
npm test
QRSCAN_ACTION_LIVE=1 npm test
```

`npm test` checks the archive reader, the installer and its refusals (a wrong SUMS file, archive or executable, an unsafe archive member, a download from another host), the file patterns, the verdicts and the log and summary escaping. With `QRSCAN_ACTION_LIVE=1`, it also downloads and checks the pinned `qrscan`, and scans the mixed fixture in the fast, frame and full profiles. With `QRSCAN_ARCHIVES` set to a folder of downloaded release archives, it opens each one and holds its executable to the pinned hash. The workflow `integration-github-action.yml` of the engine repository runs the action from its local path on five kinds of hosted runner, in the three profiles, with two cases that must fail: a payload that is not in the image, and a file that is not an image.

## The picture of the README

The README shows the job summary that the published action writes for four pictures of [docs/assets/scenes](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/docs/assets/scenes). GitHub shows the summary of a run only to signed-in people, so the picture is not a capture of a GitHub page. To make it again:

1. Clone `qrcode-ai-com/qrcode-barcode-scanner-action` at its latest tag, and put the pictures in an empty folder as `packaging/parcel.jpg`, `packaging/skincare.jpg`, `print/boarding-pass.jpg` and `print/concert.jpg`.
2. Run `node src/index.mjs` on Linux x64 with `GITHUB_WORKSPACE`, `RUNNER_TEMP`, `GITHUB_OUTPUT` and `GITHUB_STEP_SUMMARY` set, the two folders in `INPUT_FILES`, the texts to find in `INPUT_EXPECTED`, `INPUT_PROFILE=full` and `INPUT_BUDGET-MS=0`.
3. Take the version of `qrscan` out of the summary: a picture stays on the page of the marketplace long after a release, and a number in it is soon an old one.
4. Turn the summary into HTML with [GitHub's Markdown API](https://docs.github.com/en/rest/markdown/markdown), and show it with the `github-markdown-css` package under the four pictures, in a page 1240 pixels wide at twice the resolution, once light and once dark.

The two pictures are in `docs/assets/github-action`, outside this folder, because every file of this folder goes into the action's own repository.

## Its own repository

GitHub Marketplace lists an action from the `action.yml` at the root of a public repository. This folder is therefore staged as the repository `qrcode-ai-com/qrcode-barcode-scanner-action`, whose content is never edited by hand. From the root of the engine repository:

```sh
python3 scripts/stage-action-satellite.py stage --out /absolute/empty/folder
python3 scripts/stage-action-satellite.py verify /absolute/empty/folder
```

The stage reads one commit, checks that the hashes pinned in `src/releases.mjs` equal the release manifest of their version, and writes `SOURCE.json` with the sha256 of every file. The workflow in [mirror/](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/integrations/github-action/mirror/test.yml) becomes the repository's own test.
