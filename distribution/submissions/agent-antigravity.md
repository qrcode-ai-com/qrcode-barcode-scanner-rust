# Google Antigravity · plugin marketplace (agent-antigravity)

State on 2026-12-22: the interest form was sent at 23:34 UTC. It answered "Your response has been
recorded." Google writes to the contact address of the form.

It names plugin `v0.3.7`, commit `b0148de45360e0eb8f9841a3b36775c17bb6381a`: MCP server 0.4.0, skill
0.2.6, engine 0.14.0. For a later release, take its tag and commit from
`git ls-remote https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin`.

## How the marketplace works

Read on 2026-12-22 in [Build plugins](https://antigravity.google/docs/build-plugins/) and
[Marketplace](https://antigravity.google/docs/marketplace/).

- Google curates the list: Google's own plugins and those of partners. The
  [interest form](https://forms.gle/2EX5RFYPoJe1UgxR9) is the only way in, and no review time is
  published. A partner plugin installs with `agy plugin install <name>@antigravity-plugins-partners`.
- The card shows `displayName`, `description` and `logo`. The page of the plugin adds the README, up
  to three `suggestedPrompts`, and one tab each for skills, MCP servers, agents and rules.
- The README is the one of `.antigravity-plugin/` or of the root. Ours is
  `integrations/agent-plugin/.antigravity-plugin/README.md`, from the release after 0.3.7.
- Google asks for a plugin that `agy plugin validate` accepts with no error and no open warning on the
  files Antigravity reads.
- Remote Agents, the cloud sessions, start no server that runs on the user's computer. A plugin that
  works there needs a hosted server, which we do not have.
- One plugin is close to ours: Scandit SDK helps developers integrate a paid scanner. None reads the
  codes of a picture.

## What was checked

On 2026-12-22, with Antigravity CLI 1.5.32 and an empty home folder:

- `agy plugin install https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin` installed
  0.3.7 with one skill and the server `qrscan`.
- `agy plugin validate` gives no error. Three of its four warnings are about files of other clients.
  The fourth says that a tool name longer than 30 characters would not load: ours have 9 and 10.
- The rule of 0.3.7 is not loaded, because Antigravity reads `.md` rules with a `trigger` only. The
  next release has it, and the same command then counts one rule.

A scan in a signed-in session is not recorded.

## Values of the form

| Field | Value |
| --- | --- |
| Public-facing support email or helpdesk URL | https://qrcode-ai-com.github.io/support/ |
| Plugin Description | Read QR codes and barcodes in local images. The plugin adds the QR Code & Barcode Scanner skill and a local MCP server pinned to version 0.4.0. Both return the engine's JSON report: the exact payload, the format of each code and, for QR codes, a scannability judgment. Scanning runs on the user's computer. Source: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin |
| Documentation URL | https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin#antigravity |

The company and contact fields are the owner's.

## Next

1. Google answers by email. The owner reads it, and an agent prepares any correction.
2. After approval, open https://antigravity.google/docs/marketplace/?plugin=qrcode-barcode-scanner#browse-marketplace-plugins
   signed out, check the card, and add this link to the Antigravity section of the plugin's page:
   `antigravity://plugin/qrcode-barcode-scanner?marketplace=antigravity-plugins-partners`.
