# Quay repository

The public image will be `quay.io/qrcode-ai-com/qrcode-barcode-scanner:0.14.1`. The organization answered 404 on 21 December 2026.

## Fields

| Field | Value |
|---|---|
| Organization | `qrcode-ai-com` |
| Repository | `qrcode-barcode-scanner`, public |
| Description | the text of [PAGE.md](PAGE.md) |

## Steps

1. **Owner in person.** Sign in at `https://quay.io` with a Red Hat account and accept its terms. Public repositories are free.
2. Open `https://quay.io/organizations/new`, name `qrcode-ai-com`, the free plan.
3. Open `https://quay.io/new/`, namespace `qrcode-ai-com`, name `qrcode-barcode-scanner`, **Public**, empty repository.
4. On the repository's **Information** tab, edit the description and paste [PAGE.md](PAGE.md).
5. In the organization's **Robot Accounts**, create `mirror` with **Write** on this repository only. Its user name is `qrcode-ai-com+mirror`.
6. From a checkout of `main`:

   ```sh
   oras login quay.io --username 'qrcode-ai-com+mirror'
   python3 scripts/mirror-release.py image --to quay.io/qrcode-ai-com/qrcode-barcode-scanner
   oras logout quay.io
   ```

The script copies the index of GHCR by digest and refuses a tag that already names another image. Quay scans what it receives: read the **Security Scan** column of the tag afterwards.

## Check that it is public

```sh
python3 scripts/mirror-release.py image --to quay.io/qrcode-ai-com/qrcode-barcode-scanner --check
```

It reads Quay without a login and prints `sha256:a16119a7bbe956c4259a34dbe11ef37f39081db69d855b90a6bdfbf50588baa3`. Then run the scan of [PAGE.md](PAGE.md): it must read both values.
