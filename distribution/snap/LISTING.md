# Snap Store listing

The values, the pictures and the steps for `https://snapcraft.io/qrcode-barcode-scanner`. Public since 26 December 2026, for amd64 and arm64, on `latest/stable`. The [snap page](README.md) gives the commands.

## Fields

The title, summary, description, icon, license and links come from [snapcraft.yaml](snapcraft.yaml) with the first upload. These are set in the browser:

| Field | Value |
|---|---|
| Publisher | the Ubuntu One account `qrcode-ai-com`, the same as Launchpad. The name shows under the title and can never change |
| Category, secondary category | `Utilities`, `Development` |
| Images | the pictures below, five at most |
| Featured banner | none yet: 1920 by 640, PNG or JPEG, 2 MB at most. Only a snap with a banner can be featured |
| Video | none |
| Contacts | `contact@qrcode-ai.com`, from the snap |
| License | `MIT AND Apache-2.0 AND ISC`, under **Custom SPDX expression** |
| Metrics | leave the three boxes clear |
| Visibility | **Public**, once the name is approved |
| Channel | `latest/stable` |

## Pictures

| Picture | File | State |
|---|---|---|
| Icon | [icon.png](icon.png), 512 by 512 | ready, sent with the snap |
| 1. A parcel with a QR code and a barcode | `docs/assets/scenes/parcel.jpg`, 1500 by 1000 | ready |
| 2. A market table with five codes | `docs/assets/scenes/market.jpg`, 1500 by 1000 | ready |
| 3. A boarding pass with an Aztec code | `docs/assets/scenes/boarding.jpg`, 1500 by 1000 | ready |
| 4. A skincare box with a Data Matrix | `docs/assets/scenes/skincare.jpg`, 1500 by 1000 | ready |
| 5. The command in a terminal | none | to capture on Ubuntu, with the snap installed from the store |

For picture 5, copy `parcel.jpg` to the home folder and run these two commands in a window of at least 1200 by 750 pixels:

```sh
qrcode-barcode-scanner.qrscan --pretty parcel.jpg
qrcode-barcode-scanner.qrscan parcel.jpg | jq -c '.detections[] | [.symbology, .content.text]'
```

The second one must print `["qr_code","https://qrc-ai.com/76xMa"]` and `["code128","STOCK-4827"]`. Show no user name and no computer name in the prompt. Pictures 1 to 4 are sample images that the scanner reads, not screens of the program: put picture 5 first once it exists.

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

6. Open `https://snapcraft.io/qrcode-barcode-scanner/listing` and set the categories and the pictures.
7. When the approval mail comes, open `https://snapcraft.io/qrcode-barcode-scanner/settings`, set the visibility to **Public** and save.

For the next version, repeat steps 4 and 5.

## Check that it is public

```sh
gh workflow run integration-snap.yml --ref main -f store=true
```

It installs the snap of the store on amd64 and arm64, reads the label in the three profiles, runs the first scan of the [snap page](README.md) and removes it. It asks for the version that [snapcraft.yaml](snapcraft.yaml) names. [The run of 26 December 2026](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/actions/runs/52008170753) passed on both.
