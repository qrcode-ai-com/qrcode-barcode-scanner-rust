# FreeBSD ports tree

The report and the steps to propose `graphics/qrcode-barcode-scanner` to the FreeBSD ports tree. Not sent: on 22 December 2026 the tree had no port with this name. The [port page](README.md) tells how to build it from this repository until then.

A new port is a report in FreeBSD Bugzilla with a patch. A committer reviews it, asks for changes there, and adds the port under the name of its maintainer, `contact@qrcode-ai.com`.

## Fields

| Field | Value |
|---|---|
| Product | `Ports & Packages` |
| Component | `Individual Port(s)` |
| Summary | `[NEW PORT] graphics/qrcode-barcode-scanner: Offline QR code and barcode scanner for the command line` |
| URL | `https://qrcode-ai.com/en-US/qr-code-scanner/cli` |
| Attachment | the patch made in step 2, marked as a patch |
| Description | the text below |

```text
qrscan reads every QR code and barcode in an image file and prints a JSON report. It works offline and needs no network access.

It is written in Rust and builds with USES=cargo from the source archive of the 0.14.1 release. Only the command line crate is built and tested. "make test" runs its tests, then scans an image that holds a QR code and a Code 128 barcode.

Tested on FreeBSD 15 amd64 in a clean ports tree: portlint -AC (0 fatal errors), make checksum, build, test, stage, check-plist, stage-qa and package, then a scan with the installed package.

License: MIT AND Apache-2.0
Source: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust
```

The FreeBSD Project was still writing its rules on contributions made with AI tools in its report of the third quarter of 2026. Read the current rule before sending, and say in the report how the port was written.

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
   git diff --cached >../qrcode-barcode-scanner.patch
   ```

3. **Owner in person.** Open `https://bugs.freebsd.org/bugzilla/enter_bug.cgi?product=Ports%20%26%20Packages`, fill in the fields above, attach the patch and submit.
4. Answer the committer in the report. A change goes first into this repository, whose workflow builds the port on FreeBSD 15, then into a new patch.

## Check that it is public

`https://www.freshports.org/graphics/qrcode-barcode-scanner/` shows the port after its commit. The package follows with the next build of the `latest` branch: on FreeBSD, `pkg install qrcode-barcode-scanner` and the scan of the [port page](README.md) must read both values. Then give `pkg install` as the first way to install in that page and in the table of [distribution/README.md](../README.md).
