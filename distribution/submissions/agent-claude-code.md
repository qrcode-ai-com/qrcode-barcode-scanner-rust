# Claude Code · Anthropic's plugin directory (agent-claude-code)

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
| 2026-11-21 07:21:42 | https://claude.com/docs/plugins/submit | 200 | Submit from a GitHub repository through the developer portal at claude.ai/directory/manage, as a "Plugin bundle" |
| 2026-11-21 07:21:42 | https://claude.ai/directory | 403 | The portal refuses an unauthenticated reader |
| 2026-11-21 07:55 | https://claude.com/docs/plugins/pre-submission-checklist | 200 | The directory's validation rules |

Mechanism: the developer portal, steps Source, Listing details, Data handling, Compliance, Review
and submit. Requirements stated there:

- a plan and role that can submit;
- the owner's GitHub account connected on claude.ai, with push access to the repository;
- the Anthropic Software Directory Terms and Policy, plus four acknowledgements on the Compliance
  step.

## What exists

- Plugin repository `qrcode-ai-com/qrcode-barcode-scanner-plugin`, public, with
  `.claude-plugin/plugin.json` (name `qrcode-barcode-scanner`, version 0.3.0, MIT), `.mcp.json`,
  the skill, `LICENSE` and a README of more than 40 words.
- `claude plugin validate` (Claude Code 2.1.328) passes on the staged tree. It suggests declaring
  `network.hosts`.
- Two checklist rules are expected to hold the submission for a reviewer rather than block it:
  - "Runs a pinned npx or uvx package": `.mcp.json` starts
    `npx --yes --ignore-scripts @qrcode-ai-com/qrcode-barcode-scanner-mcp@0.3.1`, an exact pin.
  - the name `qrcode-barcode-scanner` describes a function rather than a brand, so it may be held
    as generic or close to an existing listing.

## Submission: portal values

| Step | Field | Value |
| --- | --- | --- |
| Source | Repository | `qrcode-ai-com/qrcode-barcode-scanner-plugin` |
| Source | Plugin path | leave empty (root) |
| Source | Branch or tag | `main`, or the tag `v0.3.7`; a tag stays on its commit until it is moved |
| Listing details | read from `plugin.json` and the README | display name, description and author come from the manifest |
| Data handling | personal data | The plugin reads only the pictures the agent is asked to scan, in the open project or in the folders the user names, and keeps nothing. |
| Data handling | data sent elsewhere | Nothing is sent during a scan. On first start, `npx` downloads `@qrcode-ai-com/qrcode-barcode-scanner-mcp@0.4.0` from the npm registry. |
| Data handling | retention | None; npm keeps its package cache on the user's computer. |
| Data handling | intended for people under 18 | the owner decides |
| Compliance | contact email | the owner's address |

## The owner's next action

1. Confirm that the Claude organization's plan and role can submit, and connect the GitHub account
   that can push to the plugin repository.
2. Open https://claude.ai/directory/manage, select Submit new, then Plugin bundle, enter the
   values above, select Validate, and read the findings.
3. Read the Software Directory Terms and Policy, select the four acknowledgements if they hold,
   and submit for review.
