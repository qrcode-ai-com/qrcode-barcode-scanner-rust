# Security Policy

`qrcode-barcode-scanner` (formerly `qrcode-ai-scanner`) decodes **untrusted
images** (uploaded files, camera frames) across native, Node and browser/WASM
targets. Input handling is part of the threat model, so security reports are
taken seriously.

## Supported versions

Security fixes go to the latest minor release and ship as a new patch release of it. The latest
release is [0.14.2](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/tag/v0.14.2).

| Version | Security fixes |
|---|---|
| The latest minor release | Yes, in its next patch release |
| Every earlier minor release | No. Update to the latest release |

## Published advisories

Each [advisory](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/security/advisories) names the versions concerned, the version that repairs them and what to do
without the update.

| Advisory | What a crafted image could do |
|---|---|
| [GHSA-rg3w-85hq-vm23](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/security/advisories/GHSA-rg3w-85hq-vm23) | Hold a scan past its time budget, and exhaust memory |
| [GHSA-p2mx-g8r3-f2x6](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/security/advisories/GHSA-p2mx-g8r3-f2x6) | Take memory past the size limits of a scan, or panic |

## Reporting a vulnerability

**Please do not open a public issue for security problems.**

- Preferred: GitHub **private vulnerability reporting**, with the *Report a
  vulnerability* button under the repository's *Security* tab.
- Or email **studio.supernovae@gmail.com** with `[security] qrcode-barcode-scanner`
  in the subject line (reports with the former `[security] qrcode-ai-scanner`
  tag remain welcome).

Please include: the affected version and surface (core / CLI / Node / WASM),
the platform or runtime, a minimal reproducer (the image or bytes if you can
share them), and the observed vs. expected behaviour. We aim to acknowledge
within 72 hours and to ship a fix or mitigation for confirmed issues as a patch
release.

## Hardening already in place

Decoding untrusted input is bounded by design:

- dimension / pixel / engine-side caps and a whole-scan wall-clock budget;
- a bound on the search for the grids of QR codes, the same on every machine;
- a decompression-bomb guard and a cap on the number of returned detections;
- per-engine panic isolation: a decoder crash never takes down the scan.

Reports that strengthen these bounds — or find a way around them — are exactly
what we want to hear about.
