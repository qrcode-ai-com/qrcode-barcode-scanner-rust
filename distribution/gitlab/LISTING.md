# GitLab project and container registry

One public project serves both: `https://gitlab.com/qrcode-ai-com/qrcode-barcode-scanner` for the source and `registry.gitlab.com/qrcode-ai-com/qrcode-barcode-scanner` for the image. The canonical source stays on GitHub.

Read signed out on 26 December 2026: the group and the project are public, with every tag of GitHub, and the registry serves the image. CI/CD is off.

## Fields

| Field | Value |
|---|---|
| Group | `qrcode-ai-com`, named `QR Code AI`, public |
| Project | `qrcode-barcode-scanner`, named `QR Code and Barcode Scanner`, public |
| Group description | `QR code and barcode tools by [QR Code AI](https://qrcode-ai.com/en-US). Online: [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner), [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner), [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) and [barcode generator](https://qrcode-ai.com/en-US/barcode-generator). The source of the scanner is developed on [GitHub](https://github.com/qrcode-ai-com) and mirrored here.` |
| Project description | `Reads the QR codes and barcodes in a picture or a camera frame, on your own machine: one Rust engine for the command line, Rust, Python, Node.js and browsers, 20 formats. Without installing anything: the [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) and the [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner). On a phone: the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) and the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app). To make a code to test with: the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator). Guides for developers: [QR codes](https://qrcode-ai.com/en-US/qr-code-scanner/sdk) and [barcodes](https://qrcode-ai.com/en-US/barcode-scanner/sdk). Made by [QR Code AI](https://qrcode-ai.com/en-US). [See the command in a short film](https://www.youtube.com/watch?v=xjEwnzV0dQE). Mirror of the [GitHub repository](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust), where issues and releases live.` |
| Topics | `barcode`, `qr-code`, `rust`, `barcode-scanner`, `qr-code-scanner`, `cli`, `data-matrix`, `python`, `webassembly`, `qrcode`, `barcode-reader`, `qr-code-reader`, `nodejs`, `php`, `go`, `swift`, `gs1`, `pdf417`, `ean-13`, `mcp-server` |
| Issues, merge requests | off, in **Settings › General › Visibility, project features, permissions** |
| Container registry | on, **Everyone with access** |

The project page shows the README of the repository. The group page `https://gitlab.com/qrcode-ai-com` shows [PAGE.md](PAGE.md) once the group holds a public project named `gitlab-profile` whose `README.md` is that text: **New project › Create blank project**, name `gitlab-profile`, public, with a README, then **Edit**, paste, commit.

## Copy the image

By hand, today, on the free plan and before any identity verification of a pipeline: **Settings › Repository › Deploy tokens › Add token**, name `image-copy`, the expiry date of tomorrow, scopes `read_registry` and `write_registry` only. GitLab shows a user name and a token once. From a checkout of `main`:

```sh
oras login registry.gitlab.com --username <user name of the deploy token>
python3 scripts/mirror-release.py image --to registry.gitlab.com/qrcode-ai-com/qrcode-barcode-scanner
oras logout registry.gitlab.com
```

The script copies the index of GHCR by digest and refuses a tag that already names another image. Then revoke the deploy token on the same page.

## Update the source

Once per release, and whenever `main` should follow GitHub:

```sh
python3 scripts/mirror-release.py repository --to https://gitlab.com/qrcode-ai-com/qrcode-barcode-scanner.git
```

It pushes `main` and the tags without force. GitLab's own pull mirroring needs a paid plan.

## Let GitLab do both, without a stored token

[mirror.gitlab-ci.yml](mirror.gitlab-ci.yml) runs the two copies in a pipeline of the mirror itself, signed in with the token GitLab makes for each job. Once, after the file is on `main`:

1. **Verify my account**, in the banner GitLab shows above the project: a phone number or a card, as its risk score decides. GitLab asks it before any job on its shared runners.
2. **Settings › General › Visibility, project features, permissions**: **CI/CD** on, **Everyone with access**. Save.
3. **Settings › CI/CD › General pipelines › CI/CD configuration file**: `distribution/gitlab/mirror.gitlab-ci.yml`. Save.
4. **Settings › Repository › Mirroring repositories**: delete the pull mirror. GitLab warns against step 5 on a project that keeps one.
5. **Settings › CI/CD › Job token permissions › Additional permissions**: **Allow Git push requests to the repository**. Save.
6. **Build › Pipeline schedules › New schedule**: description `Follow GitHub`, interval pattern `17 4 * * *`, target branch `main`, activated. Then its **Run** button.

A pipeline pushed by a job token starts no other pipeline, and the file runs on a schedule or by hand only.

## Check that it is public

Neither command uses a login:

```sh
python3 scripts/mirror-release.py image --to registry.gitlab.com/qrcode-ai-com/qrcode-barcode-scanner --check
python3 scripts/mirror-release.py repository --to https://gitlab.com/qrcode-ai-com/qrcode-barcode-scanner.git --check
```

The first prints `sha256:f6e9155492fbd6f49270aeaa822ab763c56ab4469b2b00e5ffa45c744847619a`. Then run the scan of [PAGE.md](PAGE.md): it must read both values.
