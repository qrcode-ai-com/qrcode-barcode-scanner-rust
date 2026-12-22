# openSUSE Build Service project

The values and the steps for a home project that serves `qrscan` to openSUSE Tumbleweed. Not published: on 22 December 2026 the project `home:qrcode-ai-com` did not exist. The [package page](README.md) tells how to build it until then.

## Fields

| Field | Value |
|---|---|
| Project | `home:OWNER`, made with the account |
| Repository | openSUSE Tumbleweed, `x86_64` |
| Package | `qrcode-barcode-scanner` |
| Title | `Offline QR code and barcode scanner for the command line` |
| Description | the first two paragraphs of the `%description` of [the spec](qrcode-barcode-scanner.spec), in **Edit package** |

Tumbleweed is the only openSUSE this package builds on: the engine needs Rust 1.95 or later.

## Steps

1. **Owner in person.** Create the account at `https://build.opensuse.org/`, **Sign Up**, and open **Your Home Project** once.
2. In the project, **Repositories**, **Add from a Distribution**, choose **openSUSE Tumbleweed**.
3. On Tumbleweed, from a checkout of `main`. `osc` asks for the user name and the password of the account the first time.

   ```sh
   sudo zypper install osc obs-service-download_files obs-service-cargo_vendor
   recipe="$PWD/distribution/obs"
   osc checkout home:OWNER && cd home:OWNER
   osc mkpac qrcode-barcode-scanner && cd qrcode-barcode-scanner
   cp "$recipe"/qrcode-barcode-scanner.spec "$recipe"/qrcode-barcode-scanner.changes "$recipe"/_service .
   osc service manualrun
   osc addremove
   osc commit -m "qrscan 0.14.1"
   osc results --watch
   ```

For the next version, copy the three files again and run the last five commands.

## Check that it is public

The download page is `https://software.opensuse.org/download/package?package=qrcode-barcode-scanner&project=home:OWNER`. In a new Tumbleweed container, add the repository it names, install `qrcode-barcode-scanner` and run the scan of the [package page](README.md): it must read both values. Then give this repository as the first way to install in that page and in the table of [distribution/README.md](../README.md).
