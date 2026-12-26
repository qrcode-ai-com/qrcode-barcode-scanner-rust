# FreeBSD ports tree

**Before anything is sent: the owner decides.** FreeBSD has no rule in force yet on contributions made with AI tools. Its [report of the third quarter of 2026](https://www.freebsd.org/status/report-2026-07-2026-09/) says that a working group is writing one, with its final reports expected in the fourth quarter. In the survey of 140 developers that the report cites, 84% want the use of AI disclosed. Read the rule in force on the day. The owner then decides whether to send this port, and what to say about how it was written, in their own words. No text is prepared here for that.

The report and the steps to propose `graphics/qrcode-barcode-scanner` to the FreeBSD ports tree. Not sent: on 22 December 2026 the tree had no port with this name. The [port page](README.md) tells how to build it from this repository until then.

A new port is a report in FreeBSD Bugzilla with a patch. A committer reviews it, asks for changes there, and adds the port under the name of its maintainer, `contact@qrcode-ai.com`. FreeBSD's [contribution guide](https://github.com/freebsd/freebsd-ports/blob/main/CONTRIBUTING.md) also accepts a pull request on its GitHub mirror, as an experiment and with more delay: it needs no Bugzilla account.

## Fields

| Field | Value |
|---|---|
| Product | `Ports & Packages` |
| Component | `Individual Port(s)` |
| Summary | `[NEW PORT] graphics/qrcode-barcode-scanner: Read QR codes, Data Matrix and barcodes from images (qrscan)` |
| URL | `https://qrcode-ai.com/en-US/qr-code-scanner/cli` |
| Attachment | the patch made in step 2, marked as a patch |
| Description | the text below |

```text
qrscan reads every QR code and barcode in an image file and prints a JSON report. It works offline and needs no network access.

It is written in Rust and builds with USES=cargo from the source archive of the 0.15.0 release. Only the command line crate is built and tested. "make test" runs its tests, then scans an image that holds a QR code and a Code 128 barcode.

Tested on FreeBSD 15 amd64 in a clean ports tree: portlint -AC (0 fatal errors), make checksum, build, test, stage, check-plist, stage-qa and package, then a scan with the installed package.

License: MIT AND Apache-2.0 AND ISC
Source: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust
```

## Steps

1. **Owner in person.** Create an account at `https://bugs.freebsd.org/bugzilla/createaccount.cgi`. Reports are public and show its email address.
2. Make the patch from a current ports tree and a checkout of `main` beside it:

   ```sh
   git clone --depth 1 https://git.FreeBSD.org/ports.git
   cp -R qrcode-barcode-scanner-rust/distribution/freebsd/graphics/qrcode-barcode-scanner ports/graphics/
   cd ports
   # Add this line to graphics/Makefile, after qr-code-generator:
   #     SUBDIR += qrcode-barcode-scanner
   git add graphics/Makefile graphics/qrcode-barcode-scanner
   git commit -m "graphics/qrcode-barcode-scanner: New port: Read QR codes, Data Matrix and barcodes from images"
   git format-patch -1 --stdout >../qrcode-barcode-scanner.patch
   ```

3. **Owner in person.** Open `https://bugs.freebsd.org/bugzilla/enter_bug.cgi?product=Ports%20%26%20Packages`, fill in the fields above, attach the patch and submit.
4. Answer the committer in the report. A change goes first into this repository, whose workflow builds the port on FreeBSD 15, then into a new patch.

## Check that it is public

`https://www.freshports.org/graphics/qrcode-barcode-scanner/` shows the port after its commit. The package follows with the next build of the `latest` branch: on FreeBSD, `pkg install qrcode-barcode-scanner` and the scan of the [port page](README.md) must read both values. Then give `pkg install` as the first way to install in that page and in the table of [distribution/README.md](../README.md).
