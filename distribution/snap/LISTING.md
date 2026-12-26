# Snap Store listing

The values, the pictures and the steps for `https://snapcraft.io/qrcode-barcode-scanner`. Public since 26 December 2026, for amd64 and arm64, on `latest/stable`. The [snap page](README.md) gives the commands.

## Fields

The title, summary, icon, license and links come from [snapcraft.yaml](snapcraft.yaml) with the first upload. The description of the page is the one of that file too: change it there first, then paste it in the browser. These are set in the browser:

| Field | Value |
|---|---|
| Publisher | the Ubuntu One account `qrcode-ai-com`, the same as Launchpad. The name shows under the title and can never change |
| Category, secondary category | `Development`, `Utilities` |
| Images | the pictures below, five at most |
| Featured banner | `docs/assets/snap-store/banner.jpg`, 2160 by 720. Only a snap with a banner can be featured |
| Video | [the film of 32 seconds](https://www.youtube.com/watch?v=xjEwnzV0dQE) on the channel `@qrcodeai` |
| Contacts | `contact@qrcode-ai.com`, from the snap |
| License | `MIT AND Apache-2.0 AND ISC`, under **Custom SPDX expression** |
| Metrics | leave the three boxes clear |
| Visibility | **Public**, once the name is approved |
| Channel | `latest/stable` |

## Pictures

The five pictures are 2560 by 1440 and in this order. Each code in them is one that the scanner reads, and each command prints what the picture shows.

| Picture | File |
|---|---|
| Icon, 512 by 512 | [icon.png](icon.png), sent with the snap |
| 1. Five codes, one command | `docs/assets/snap-store/1-five-codes-one-command.jpg` |
| 2. Install in three lines | `docs/assets/snap-store/2-install-in-three-lines.jpg` |
| 3. The twenty formats | `docs/assets/snap-store/3-twenty-formats.jpg` |
| 4. Made for scripts | `docs/assets/snap-store/4-made-for-scripts.jpg` |
| 5. It works offline | `docs/assets/snap-store/5-works-offline.jpg` |
| Banner | `docs/assets/snap-store/banner.jpg` |
| Cover of the film | `docs/assets/snap-store/film.jpg` |

## Steps

1. **Owner in person.** Create an Ubuntu One account at `https://login.ubuntu.com/`: address, full name, user name `qrcode-ai-com`, password twice. It offers neither GitHub nor Google. Launchpad uses the same account.
2. Sign in at `https://snapcraft.io/`, read and accept the Snap Store terms, and give the user name `qrcode-ai-com` if the site asks for one.
3. Register the name first, because a person at Canonical reviews it and the store announces up to 30 days. At `https://snapcraft.io/register-snap`: Store **Global**, Snap name `qrcode-barcode-scanner`, **Register**. The privacy stays on private until the review ends; steps 4 to 6 do not wait for it.
4. Take the two tested files from the last green run on `main`:

   ```sh
   run=$(gh run list --repo qrcode-ai-com/qrcode-barcode-scanner-rust --workflow integration-snap.yml --branch main --status success --limit 1 --json databaseId --jq '.[0].databaseId')
   gh run download "$run" --repo qrcode-ai-com/qrcode-barcode-scanner-rust --pattern 'qrscan-snap-*' --dir qrscan-snap
   ```

   Artifacts stay 14 days. When there is none, start one first: `gh workflow run integration-snap.yml --ref main`.
5. Send them. Nothing is built here, so `snapcraft` works from Ubuntu (`sudo snap install snapcraft --classic`) or macOS (`brew install snapcraft`). It asks for the address, the password and the second factor when there is one.

   ```sh
   snapcraft login
   snapcraft upload --release=stable qrscan-snap/qrscan-snap-amd64/qrcode-barcode-scanner_0.15.0_amd64.snap
   snapcraft upload --release=stable qrscan-snap/qrscan-snap-arm64/qrcode-barcode-scanner_0.15.0_arm64.snap
   snapcraft logout
   ```

6. Open `https://snapcraft.io/qrcode-barcode-scanner/listing` and set the description, the categories, the pictures, the banner and the video.
7. When the approval mail comes, open `https://snapcraft.io/qrcode-barcode-scanner/settings`, set the visibility to **Public** and save.

For the next version, repeat steps 4 and 5.

## Check that it is public

```sh
gh workflow run integration-snap.yml --ref main -f store=true
```

It installs the snap of the store on amd64 and arm64, reads the label in the three profiles, runs the first scan of the [snap page](README.md) and removes it. It asks for the version that [snapcraft.yaml](snapcraft.yaml) names. [The run of 26 December 2026](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/52008170753) passed on both.
