# GitHub Copilot · awesome-copilot marketplace (agent-copilot)

Prepared on 2026-11-21 for the owner to review and send. Nothing has been submitted.

Updated on 2026-11-24: the plugin's next release, `v0.3.1`, starts the MCP server 0.3.2 on the
MIT engine 0.12.0 and carries skill 0.2.1. The values to send below name it. Send them once
`v0.3.1` is on the plugin repository, and replace any commit named below with the one that tag
and `main` then carry (`git ls-remote https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin`).
The checks under "What exists" are dated and ran on `v0.3.0`.

Updated on 2026-11-25: `v0.3.1` has been on the plugin repository since 24 November 2026. The
next release, `v0.3.2`, starts the MCP server 0.3.3, whose `scan_image` and `scan_file` default to
the `fast` profile, and keeps skill 0.2.1 and engine 0.12.0. The values to send below now name
`v0.3.2` and MCP 0.3.3: send them once `v0.3.2` is on the plugin repository, with the commit that
tag then carries.

Updated on 2026-11-27: `v0.3.2` has been on the plugin repository since 25 November 2026. The
next release, `v0.3.3`, starts the MCP server 0.3.4 and carries skill 0.2.2, both on the MIT
engine 0.12.1, whose reports carry score contract 6. The values to send below now name `v0.3.3`
and MCP 0.3.4: send them once `v0.3.3` is on the plugin repository, with the commit that tag then
carries.

Updated on 2026-12-01: `v0.3.3` has been on the plugin repository since 27 November 2026. The
next release, `v0.3.4`, starts the MCP server 0.3.5 and carries skill 0.2.3, both on the MIT
engine 0.12.2, whose reports keep score contract 6. The values to send below now name `v0.3.4`
and MCP 0.3.5: send them once `v0.3.4` is on the plugin repository, with the commit that tag then
carries.

Updated on 2026-12-03: `v0.3.4` has been on the plugin repository since 1 December 2026. The
next release, `v0.3.5`, starts the MCP server 0.3.6 and carries skill 0.2.4, both on the MIT
engine 0.12.3, whose reports keep score contract 6. The values to send below now name `v0.3.5`
and MCP 0.3.6: send them once `v0.3.5` is on the plugin repository, with the commit that tag then
carries.

Updated on 2026-12-11: `v0.3.5` has been on the plugin repository since 3 December 2026. The
next release, `v0.3.6`, starts the MCP server 0.3.7 and carries skill 0.2.5, both MIT, on engine
0.13.0 (`MIT AND Apache-2.0`), whose reports keep score contract 6. The values to send below now
name `v0.3.6` and MCP 0.3.7: send them once `v0.3.6` is on the plugin repository, with the commit
that tag then carries.

Updated on 2026-12-22: `v0.3.7` has been on the plugin repository since that day, at commit
`b0148de`. It starts the MCP server 0.4.0 and carries skill 0.2.6, both MIT, on engine 0.14.0
(`MIT AND Apache-2.0`). The values to send below now name `v0.3.7` and MCP 0.4.0.

## Live route

| Read (UTC) | URL | HTTP | Finding |
| --- | --- | --- | --- |
| 2026-11-21 07:21:52 | https://github.com/github/awesome-copilot/blob/main/CONTRIBUTING.md | 200 | External plugins go through an issue form; a PR that edits `plugins/external.json` is refused |
| 2026-11-21 07:30 | `.github/ISSUE_TEMPLATE` form "External plugin submission" in github/awesome-copilot | 200 | Fields listed below; labels `external-plugin`, `awaiting-review` |

Mechanism: one issue opened with the form. Automation then runs `vally lint` on the plugin at the
submitted SHA, an install smoke test through Copilot CLI and a version check against the source
manifest. When both a ref and a SHA are given, they must point to the same commit. A maintainer
approves with `/approve` and automation opens the PR. Requirements: a public GitHub repository and an
immutable ref or SHA.

## What exists

- Plugin repository `qrcode-ai-com/qrcode-barcode-scanner-plugin`, public, root `plugin.json`
  version 0.3.0, MIT.
- `main` is at `f37ab720795a7a15f27d5a00c302afdb321b9b3d`. The tag `v0.3.0` points to
  `dbfb75f0c7c45b2018edd613afcf24c629ac0a69`, the commit before the two README commits. The
  manifests are identical at both commits.
- vally 0.20.0 passes on the staged tree. The engine workflow `integration-agent-plugin.yml` runs it
  on every change (PR #129).

## Submission: the issue form, field by field

Submit the SHA only. When `main` and the tag name different commits, giving both fails the
consistency check.

| Field | Value |
| --- | --- |
| Plugin name | `qrcode-barcode-scanner` |
| Short description | Read QR codes and barcodes in local images with the QR Code & Barcode Scanner skill and its pinned local MCP server. |
| GitHub repository | `qrcode-ai-com/qrcode-barcode-scanner-plugin` |
| Plugin path inside the repository | leave empty (root) |
| Ref to review | leave empty |
| Commit SHA to review | the commit of tag `v0.3.7` (see the note above) |
| Version | `0.3.7` |
| License identifier | `MIT` |
| Author name | `QR Code AI` |
| Author URL | `https://qrcode-ai.com/` |
| Homepage URL | `https://qrcode-ai.com/` |
| Keywords | `qr-code`, `barcode`, `qr-scanner`, `barcode-scanner`, `mcp`, `agent-skill` (one per line) |
| Additional notes for reviewers | Scanning runs on the user's computer. The MCP server is started with `npx --yes --ignore-scripts @qrcode-ai-com/qrcode-barcode-scanner-mcp@0.4.0`, pinned to an exact version. The plugin source is MIT, and so are the published MCP server 0.4.0 and engine 0.14.0 it starts. |

The keywords are lowercase and hyphenated because the form asks for lowercase tags. The manifest
keeps its own spaced keywords.

## The owner's next action

1. Open https://github.com/github/awesome-copilot/issues/new/choose and pick "External plugin
   submission".
2. Fill in the fields above, tick the four checkboxes only if they hold (public repository,
   immutable SHA, the repository's contribution, security and responsible AI policies, not already
   listed), and submit.
3. Follow the intake bot's comments on the issue. A later plugin release needs an update PR, which
   the same automation checks.
