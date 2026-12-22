# Codex and ChatGPT · OpenAI plugin directory (agent-codex)

Prepared on 2026-11-21 for the owner. Nothing has been submitted, and the route needs decisions
before a package can be prepared.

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
| 2026-11-21 07:21:43 | https://developers.openai.com/plugins/deploy/submission.md | 200 | Upload a plugin ZIP in the portal under a verified developer identity, pass the automated checks, submit for review |
| 2026-11-21 07:21:48 | https://platform.openai.com/plugins | 200 | The submission portal, behind sign-in |
| 2026-11-21 07:29 | https://developers.openai.com/plugins/deploy/desktop-only.md | 200 | "Local MCP submissions are limited to approved partners." |

Mechanism: a ZIP uploaded in the OpenAI Platform portal. Requirements stated there:

- individual or business identity verification in the organization settings;
- for a local (stdio) MCP server, the organization is allowlisted by an OpenAI representative
  first, and the ZIP includes the server and its dependencies;
- a skills-only plugin that runs locally sets `requires_local_executor: true` under
  `extensions.com.openai` in the root `plugin.json`;
- the review details include privacy and terms URLs and policy attestations.

## What exists

- The root `plugin.json` of the plugin repository carries `extensions.com.openai.interface`
  (display name, short and long descriptions, developer name QR Code AI, category, website
  https://qrcode-ai.com/, default prompt, logo). The engine CI checks it.
- `mcp.json` starts the MCP server with `npx … @qrcode-ai-com/qrcode-barcode-scanner-mcp@0.3.1`.
  The server is downloaded at first start, so it is not inside the plugin.

## What blocks a ready submission

1. Identity verification of the OpenAI organization, by the owner.
2. For the plugin as it is (local MCP server): the allowlist, which only an OpenAI representative
   grants, and a package that bundles the server rather than downloading it with `npx`.
3. For a skills-only plugin without the MCP server: the owner chooses that route; then the Codex
   manifest drops `mcpServers` and sets `requires_local_executor: true`. OpenAI states that an MCP
   server cannot be added later to a skills-only plugin.
4. A privacy policy URL and a terms URL. None exists among the plugin's links; the owner supplies
   them.

## The owner's next action

Decide between the local MCP route (ask an OpenAI representative to allowlist the organization ID
from https://platform.openai.com/settings/organization/general) and the skills-only route. Then
complete identity verification and provide the privacy and terms URLs. The ZIP and manifest change
can be prepared in the engine after that decision.
