# Google Antigravity · plugin marketplace (agent-antigravity)

State on 2026-12-22: ready, not sent. Google's form ends with a commitment that only the owner can make.

The values below name plugin `v0.3.7`, commit
`b0148de45360e0eb8f9841a3b36775c17bb6381a`: MCP server 0.4.0, skill 0.2.6, engine 0.14.0.
For a later release, take its tag and commit from
`git ls-remote https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin`.

## Live route

| Read (UTC) | URL | HTTP | Finding |
| --- | --- | --- | --- |
| 2026-11-21 07:21:56 | https://antigravity.google/docs/marketplace | 200 | Curated plugins; "Get your plugin in the marketplace: fill out this interest form" |
| 2026-11-21 07:34 | https://forms.gle/2EX5RFYPoJe1UgxR9 (Google Form "Antigravity Plugin Interest Form") | 200 | Fields listed below |

Mechanism: a Google Form. Google reviews the plugin and follows up. The docs ask for a plugin
validated with `agy plugin validate`.

## What exists

- The plugin repository has `.antigravity-plugin/plugin.json` and `mcp_config.json`. The engine CI
  checks that manifest against `https://antigravity.google/schemas/v1/plugin.json`.
- On 2026-12-22, Antigravity CLI 1.5.32 accepted `v0.3.7` with `agy plugin validate`: 0 errors and
  4 warnings. One matters: a tool whose name, with its server prefix, is long may not load in some
  models. The prefix alone, `mcp_qrcode-barcode-scanner_qrscan_`, takes 34 characters.
- Installing and removing the plugin was tested on 2026-11-21 with version 0.3.0. A scan in a
  signed-in session is not recorded.

## Submission: the form, field by field

| Field | Value |
| --- | --- |
| Email | the owner's address |
| Company Name | the owner's company |
| Company Primary Website (Domain) | the owner's choice; the manifests use https://qrcode-ai.com/ |
| Primary Contact Name | the owner |
| Primary Contact Email | the owner's address |
| Public-facing support email or helpdesk URL | https://qrcode-ai-com.github.io/support/ |
| Plugin Description | Read QR codes and barcodes in local images. The plugin adds the QR Code & Barcode Scanner skill and a local MCP server pinned to version 0.4.0. Both return the engine's JSON report: the exact payload, the format of each code and, for QR codes, a scannability judgment. Scanning runs on the user's computer. Source: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin |
| Documentation URL | https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin#antigravity |

## The owner's next action

Open the form, fill in the company and contact fields, paste the values above, read the last page,
which asks for the authority to commit the company, and submit.
