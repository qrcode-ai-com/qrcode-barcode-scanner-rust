# Snap Store listing

The values, the pictures and the steps for `https://snapcraft.io/qrcode-barcode-scanner`. Not published: on 22 December 2026 the store did not know this name. The [snap page](README.md) tells how to build it until then.

## Fields

The title, summary, description, icon, license and links come from [snapcraft.yaml](snapcraft.yaml) with the first upload. These are set on the listing page:

| Field | Value |
|---|---|
| Categories | `Utilities`, then `Development` |
| Screenshots | the pictures below |
| Video, banner | none |
| Channel | `latest/stable` |

## Pictures

| Picture | File | State |
|---|---|---|
| Icon | [icon.png](icon.png), 512 by 512 | ready, sent with the snap |
| 1. A parcel with a QR code and a barcode | `docs/assets/scenes/parcel.jpg`, 1500 by 1000 | ready |
| 2. A market table with five codes | `docs/assets/scenes/market.jpg`, 1500 by 1000 | ready |
| 3. The command in a terminal | none | to capture on Ubuntu, with the snap installed from the store |

For picture 3, copy `parcel.jpg` to the home folder and run these two commands in a window of at least 1200 by 750 pixels:

```sh
qrcode-barcode-scanner.qrscan --pretty parcel.jpg
qrcode-barcode-scanner.qrscan parcel.jpg | jq -c '.detections[] | [.symbology, .content.text]'
```

The second one must print `["qr_code","https://qrc-ai.com/76xMa"]` and `["code128","STOCK-4827"]`. Show no user name and no computer name in the prompt. Pictures 1 and 2 are sample images that the scanner reads, not screens of the program: put picture 3 first once it exists.

## Steps

1. **Owner in person.** Create an Ubuntu One account at `https://login.ubuntu.com/`, sign in at `https://snapcraft.io/` and accept the developer terms. Launchpad uses the same account.
2. Register the name `qrcode-barcode-scanner` at `https://snapcraft.io/register-snap`, public.
3. Take the two tested files from the last green run on `main`:

   ```sh
   run=$(gh run list --workflow integration-snap.yml --branch main --status success --limit 1 --json databaseId --jq '.[0].databaseId')
   gh run download "$run" --pattern 'qrscan-snap-*' --dir /tmp/qrscan-snap
   ```

   Artifacts stay 14 days. When there is none, start one first: `gh workflow run integration-snap.yml --ref main`.
4. Send them, on a system with `snapcraft`:

   ```sh
   snapcraft login
   snapcraft upload --release=stable /tmp/qrscan-snap/qrscan-snap-amd64/qrcode-barcode-scanner_0.14.1_amd64.snap
   snapcraft upload --release=stable /tmp/qrscan-snap/qrscan-snap-arm64/qrcode-barcode-scanner_0.14.1_arm64.snap
   ```

5. Open `https://snapcraft.io/qrcode-barcode-scanner/listing` and set the categories and the pictures.

For the next version, repeat steps 3 and 4.

## Check that it is public

On Ubuntu, `sudo snap install qrcode-barcode-scanner` and the scan of the [snap page](README.md) must read both values. Then give that command as the first way to install in that page and in the table of [distribution/README.md](../README.md).
