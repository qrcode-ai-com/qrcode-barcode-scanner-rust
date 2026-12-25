# Quay repository

The public image will be `quay.io/qrcode-ai-com/qrcode-barcode-scanner:0.14.2`. The organization answered 404 on 21 December 2026.

## Fields

| Field | Value |
|---|---|
| Organization | `qrcode-ai-com` |
| Repository | `qrcode-barcode-scanner`, public |
| Description | the text of [PAGE.md](PAGE.md) |

## Steps

1. **Owner in person.** Sign in at `https://quay.io` with a Red Hat account and accept its terms. It is the only sign-in Quay offers: GitHub and Google were removed. Quay then proposes a user name: do not take `qrcode-ai-com`, which the organization needs. Public repositories are free.
2. In **Organizations**, **Create Organization**, name `qrcode-ai-com`, with an address that is not the one of the account, the free plan.
3. Open `https://quay.io/new/`, namespace `qrcode-ai-com`, name `qrcode-barcode-scanner`, **Public**, empty repository.
4. On the repository's **Information** tab, edit the description and paste [PAGE.md](PAGE.md).
5. In the organization's **Robot Accounts**, create `mirror` with **Write** on this repository only. Its user name is `qrcode-ai-com+mirror`. Leave its token there, or remove it once step 6 works.
6. From a checkout of `main`, with the robot's token typed at the prompt:

   ```sh
   oras login quay.io --username 'qrcode-ai-com+mirror'
   python3 scripts/mirror-release.py image --to quay.io/qrcode-ai-com/qrcode-barcode-scanner
   oras logout quay.io
   ```

A robot account of an organization can also publish without any stored token: in its menu, **Set robot federation**, issuer `https://token.actions.githubusercontent.com`, subject `repo:qrcode-ai-com/qrcode-barcode-scanner-rust:environment:quay`. A GitHub Actions job of that environment then exchanges its own identity at `https://quay.io/oauth2/federation/robot/token` for a token that lasts one hour. Read the exact prefix of the subject in the repository's **Settings › Actions › OIDC**: GitHub can add the numeric identifiers to it.

The script copies the index of GHCR by digest and refuses a tag that already names another image. Quay scans what it receives: read the **Security Scan** column of the tag afterwards.

## Check that it is public

```sh
python3 scripts/mirror-release.py image --to quay.io/qrcode-ai-com/qrcode-barcode-scanner --check
```

It reads Quay without a login and prints `sha256:aac3caf56e3e174a996b8a767da654f662a60af95b23d624427a25832d1dd682`. Then run the scan of [PAGE.md](PAGE.md): it must read both values.
