# Cursor · official plugin marketplace (round2-3)

State on 2026-12-22: the application was sent at 23:32 UTC. The form answered "Thanks for applying,
we have received your submission." Cursor answers from `marketplace-publishing@cursor.com`.

It names plugin `v0.3.7`, commit `b0148de45360e0eb8f9841a3b36775c17bb6381a`: MCP server 0.4.0, skill
0.2.6, engine 0.14.0. For a later release, take its tag and commit from
`git ls-remote https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin`.

## How the marketplace works

Read on 2026-12-22. Cursor's documentation now lives at docs.grok.com and calls the editor Grok Build;
the marketplace is still at https://cursor.com/marketplace.

- [Every plugin is reviewed by hand](https://docs.grok.com/build/agents-window/help/security-and-privacy/marketplace-security),
  and so is every update: a new release of ours changes nothing in the marketplace until Cursor
  approves it. No review time is published.
- The marketplace holds 801 plugins. Two are close to ours: Scandit helps developers integrate a paid
  scanner SDK, and QRStuff makes QR codes. None reads the codes of a picture.
- A card shows `displayName`, `description`, `logo` and the publisher. The manifest gives
  `displayName` from plugin 0.3.8.

## Values

| Field | Value |
| --- | --- |
| Publisher | QR Code AI, handle `qrcode-ai-com` |
| Publisher website | https://qrcode-ai.com/en-US |
| Plugin name | `qrcode-barcode-scanner` |
| Display name | QR Code & Barcode Scanner |
| Repository | https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin |
| Description | QR code scanner and barcode scanner: read QR, Data Matrix, EAN, UPC, Code 128 and more in images on your computer. Works offline, without an account. |
| License | MIT for the plugin and its MCP server; the engine is `MIT AND Apache-2.0 AND ISC` |
| Support | https://qrcode-ai-com.github.io/support/ |

## What the publisher terms ask of us

From the [Marketplace Publisher Terms](https://cursor.com/marketplace-publisher-terms) of 6 May 2026:

- The plugin stays free for its users (3.1) and holds no GPL, AGPL or LGPL component (3.3).
- We keep it working and secure, and answer its users ourselves (4.1 and 4.4).
- A security problem in the plugin is reported promptly to `legal@cursor.com` (4.3).
- Our texts name the product "Cursor", with no variation such as "Cursor AI" (4.6).
- We pay for claims that arise from the plugin (8.1). Cursor's own liability stops at 100 dollars (10.2).
- Disputes go to arbitration. A publisher can refuse this by email, within the time the terms give (11.1).

## Next

1. Cursor answers by email. The owner reads it, and an agent prepares any correction.
2. After approval, check the card signed out: name, description, logo, and the commit it installs.
3. At each release, ask Cursor to review the update.
