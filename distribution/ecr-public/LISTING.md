# Amazon ECR Public

`https://gallery.ecr.aws/w6p7l2o2/qrcode-barcode-scanner` serves a copy of the image of GHCR. Its two tabs are [ABOUT.md](ABOUT.md) and [USAGE.md](USAGE.md).

Read signed out on 28 December 2026: the tags `0.16.0`, `0.15.0`, `0.14.2`, `0.14.1` and `0.13.0`, each with the digest GHCR has for it. Copy the image of a new version before the text that names it.

## Fields

| Field | Value |
|---|---|
| Registry display name | `QR Code AI` |
| Registry alias | `w6p7l2o2`, given by AWS. `qrcode-ai-com` is asked for and works beside it once AWS approves |
| Repository | `qrcode-barcode-scanner` |
| Short description, 1,024 characters at most | `QR Code AI (qrcode-ai.com) scans QR codes and barcodes in a single image. Run the Docker CLI locally on Linux AMD64 or ARM64 and get JSON with decoded text, formats and positions. Open About to try three labels or Usage to test them in CI.` |
| Operating system, architectures | Linux, `ARM 64`, `x86-64` |
| Category | CI/CD tools |
| Logo | uploaded; AWS shows it for verified accounts only |

## Copy the image and update the page

AWS CloudShell opens in the console, signed in as its user: no key is created and nothing is installed on a computer. Sign in at `https://console.aws.amazon.com`, choose the region **US East (N. Virginia)**, open **CloudShell** in the bar at the bottom, then paste:

```sh
git clone --depth 1 https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust.git
cd qrcode-barcode-scanner-rust
curl -fsSL -o /tmp/oras.tar.gz https://github.com/oras-project/oras/releases/download/v1.4.0/oras_1.4.0_linux_amd64.tar.gz
echo 'd8e1dce2fd8ce996f1d901845b688eb0cf505a6082897606f053825bb47935d1  /tmp/oras.tar.gz' | sha256sum --check
mkdir -p "$HOME/bin" && tar -xzf /tmp/oras.tar.gz -C "$HOME/bin" oras && export PATH="$HOME/bin:$PATH"
aws ecr-public get-login-password --region us-east-1 | oras login public.ecr.aws --username AWS --password-stdin
python3 scripts/mirror-release.py image --to public.ecr.aws/w6p7l2o2/qrcode-barcode-scanner
oras logout public.ecr.aws
```

Then the two tabs, which AWS replaces whole:

```sh
python3 - <<'PY' > /tmp/catalog.json
import json, pathlib
page = pathlib.Path('distribution/ecr-public')
row = next(line for line in (page / 'LISTING.md').read_text().splitlines() if line.startswith('| Short description'))
print(json.dumps({'description': row.split('`')[1], 'aboutText': (page / 'ABOUT.md').read_text(),
                  'usageText': (page / 'USAGE.md').read_text(), 'architectures': ['ARM 64', 'x86-64'],
                  'operatingSystems': ['Linux'], 'categories': ['CI_CD_TOOLS']}))
PY
aws ecr-public put-repository-catalog-data --region us-east-1 \
  --repository-name qrcode-barcode-scanner --catalog-data file:///tmp/catalog.json
```

Public storage up to 50 GB a month is free, and one version takes about 150 MB for both architectures.

## Without a person, later

GitHub Actions can sign in to AWS with its own identity: an IAM role that trusts `token.actions.githubusercontent.com` for the audience `sts.amazonaws.com` and the subject of one protected environment of this repository, with `ecr-public:GetAuthorizationToken`, `sts:GetServiceBearerToken` and the push actions on this repository only. No key is stored.

## Check that it is public

```sh
python3 scripts/mirror-release.py image --to public.ecr.aws/w6p7l2o2/qrcode-barcode-scanner --check
```
