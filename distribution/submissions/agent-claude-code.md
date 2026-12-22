# Claude Code · Anthropic's plugin directory (agent-claude-code)

State on 2026-12-22: not sent. The directory's validation refuses the plugin until the publishing
organization is Verified. The plugin installs today from its own marketplace:

```sh
claude plugin install qrcode-barcode-scanner --marketplace qrcode-ai-com/qrcode-barcode-scanner-plugin
```

The values below name plugin `v0.3.7`, commit
`b0148de45360e0eb8f9841a3b36775c17bb6381a`: MCP server 0.4.0, skill 0.2.6, engine 0.14.0.
For a later release, take its tag and commit from
`git ls-remote https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin`.

## Live route

| Read (UTC) | URL | HTTP | Finding |
| --- | --- | --- | --- |
| 2026-11-21 07:21:42 | https://claude.com/docs/plugins/submit | 200 | Submit from a GitHub repository through the developer portal at claude.ai/directory/manage, as a "Plugin bundle" |
| 2026-11-21 07:21:42 | https://claude.ai/directory | 403 | The portal refuses an unauthenticated reader |
| 2026-11-21 07:55 | https://claude.com/docs/plugins/pre-submission-checklist | 200 | The directory's validation rules |
| 2026-12-22 | https://claude.ai/directory/manage, signed in, Validate on `main` | n/a | 5 blocking findings and 2 that a reviewer refuses, listed below |

Mechanism: the developer portal, steps Source, Listing details, Data handling, Compliance, Review
and submit. Requirements stated there:

- a plan and role that can submit;
- the owner's GitHub account connected on claude.ai, with push access to the repository;
- the Anthropic Software Directory Terms and Policy, plus four acknowledgements on the Compliance
  step.

## What the validation asks

- **Verified organization.** A local MCP server, scripts and extra files are accepted only from an
  organization with the Verified status. It needs a paid plan, a DNS TXT record on the
  organization's domain and a review by Anthropic.
- **Credential wording.** The plugin asks for no credential, but its text mentions some.
- **Author name.** "QR Code AI" is judged close to "claude-code". The reviewer needs the reason:
  it is the name of the product at https://qrcode-ai.com/.

`claude plugin validate` accepts the plugin.

## Submission: portal values

| Step | Field | Value |
| --- | --- | --- |
| Source | Repository | `qrcode-ai-com/qrcode-barcode-scanner-plugin` |
| Source | Plugin path | leave empty (root) |
| Source | Branch or tag | `main`, or the tag `v0.3.7` |
| Listing details | read from `plugin.json` and the README | display name, description and author come from the manifest |
| Data handling | personal data | The plugin reads only the pictures the agent is asked to scan, in the open project or in the folders the user names, and keeps nothing. |
| Data handling | data sent elsewhere | Nothing is sent during a scan. On first start, `npx` downloads `@qrcode-ai-com/qrcode-barcode-scanner-mcp@0.4.0` from the npm registry. |
| Data handling | retention | None; npm keeps its package cache on the user's computer. |
| Data handling | intended for people under 18 | the owner decides |
| Compliance | contact email | the owner's address |

## The owner's next action

1. Choose the Claude organization that publishes, prove its domain with the TXT record and ask for
   the Verified status.
2. Once it is granted, select Validate again, read the terms, and submit.
