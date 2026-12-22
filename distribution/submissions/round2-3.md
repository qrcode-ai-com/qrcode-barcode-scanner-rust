# Cursor · official plugin marketplace (round2-3)

State on 2026-12-22: the application is ready, not sent. Sending it accepts Cursor's Publisher Terms, which the owner reads first.

The values below name plugin `v0.3.7`, commit
`b0148de45360e0eb8f9841a3b36775c17bb6381a`: MCP server 0.4.0, skill 0.2.6, engine 0.14.0.
For a later release, take its tag and commit from
`git ls-remote https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin`.

## Live route

| Read (UTC) | URL | HTTP | Finding |
| --- | --- | --- | --- |
| 2026-11-21 07:21:04 | https://cursor.com/marketplace | 200 | Official plugins only; the scanner is not listed |
| 2026-11-21 08:19:36 | https://cursor.com/marketplace/publish | 200 | "Sign in to apply. You need to be signed in to submit a plugin publisher application." |
| 2026-11-21 08:20:07 | https://cursor.com/docs/plugins.md | 200 | "Plugins are distributed as Git repositories and submitted through the Cursor team. Every plugin is manually reviewed before it's listed." |

Mechanism: a plugin publisher application, filled in after signing in to cursor.com. Cursor loads the Agent Plugins
format and its own `.cursor-plugin/plugin.json`; it does not expand `${PLUGIN_ROOT}` in `mcp.json`.

## What exists

- The plugin repository `qrcode-ai-com/qrcode-barcode-scanner-plugin` (public, MIT) has
  `.cursor-plugin/plugin.json`, `mcp.json`, `rules/qrcode-barcode-scanner.mdc`, the skill and
  `assets/logo.svg`.
- The MCP server entry uses no `${PLUGIN_ROOT}` variable, so the Cursor limitation above does not
  apply.
- The engine CI checks the manifests against their schemas and starts the MCP server from each
  client configuration on every change.

## Submission

Values to reuse in the application, all taken from the manifests:

| Field | Value |
| --- | --- |
| Publisher | QR Code AI |
| Publisher website | https://qrcode-ai.com/ |
| Plugin name | `qrcode-barcode-scanner` |
| Display name | QR Code & Barcode Scanner |
| Repository | https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin |
| Description | Read QR codes and barcodes in local images with the QR Code & Barcode Scanner skill and its pinned local MCP server. |
| License | MIT for the plugin and its MCP server; the engine is `MIT AND Apache-2.0` |
| Support | https://qrcode-ai-com.github.io/support/ |

Fields that ask for a contact person or address are the owner's to fill in.

## The owner's next action

Open https://cursor.com/marketplace/publish, check the prefilled application, read the Publisher
Terms and submit. Cursor's team reviews it by hand.
