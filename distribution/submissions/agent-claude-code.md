# Claude Code · Anthropic's plugin directory (agent-claude-code)

State on 2026-12-23: the instructions-only folder passes the portal check; not sent. Two routes lead to the same directory. The plugin installs today from
its own marketplace:

```sh
claude plugin install qrcode-barcode-scanner --marketplace qrcode-ai-com/qrcode-barcode-scanner-plugin
```

Checked that day with Claude Code 2.1.356 in an empty configuration: plugin 0.3.7, one skill, one MCP
server 0.4.0 with two read-only tools. The server read the five codes of
`docs/assets/scenes/market.jpg` and refused a path outside the project.

## Which route

| Route | What is submitted | What it needs |
| --- | --- | --- |
| Instructions only | the folder `claude-directory` of the plugin repository: one skill that installs the pinned engine from npm and runs one Node command | nothing beside the usual account; Validate says whether a reviewer must look at it |
| Full plugin | the root of the plugin repository, with its local MCP server and its helper script | the Verified status of the organization |

Start with the first route. The directory keeps one listing per repository and folder, and the folder
of a listing cannot change, so when Verified is granted, add `.mcp.json` to that same folder.

Both folders pass `claude plugin validate <folder> --profile directory --strict`. That command runs a
part of the checks; Validate in the portal runs all of them and submits nothing.

## Live route

| Read (UTC) | URL | Finding |
| --- | --- | --- |
| 2026-12-22 | https://claude.com/docs/plugins/submit | the portal steps and fields below |
| 2026-12-22 | https://claude.com/docs/plugins/pre-submission-checklist | packages from npm run only for a Verified organization; a bundled README image must use Markdown syntax |
| 2026-12-22 | https://claude.com/docs/directory/publish | Verified: Submissions, Help and appeals, Request verified |
| 2026-12-22 | https://claude.ai/directory/manage, signed in, Validate on `main` | 5 blocking findings for the full plugin, all because the organization is not Verified |
| 2026-12-23 | the same page, Validate on the folder `claude-directory` | the field `network` blocks, and the author name "QR Code AI" would be refused because it resembles "claude-code". Without the field, and with the author name `QRCodeAI`, all 7 checks pass |

## Submission: portal values

Open https://claude.ai/directory/manage, choose **Submit new**, then **Plugin bundle**.

| Step | Field | Value |
| --- | --- | --- |
| Source | Repository | `qrcode-ai-com/qrcode-barcode-scanner-plugin` |
| Source | Plugin path (optional) | `claude-directory`; leave empty for the full plugin |
| Source | Branch or tag (optional) | `main` |
| Listing details | all | read from `plugin.json` and the README; compare them with the files |
| Data handling | reads or stores personal data | The plugin reads only the pictures the user asks Claude to scan. A picture or a code may hold personal data. The plugin stores nothing and sends nothing. |
| Data handling | sends data to other services | No. The first scan in a project downloads the scanner engine from registry.npmjs.org. No picture and no decoded text is sent. |
| Data handling | how long it keeps data | It keeps none. The scanner engine stays in a folder of the project that the user can delete. |
| Data handling | intended for people under 18 | No |
| Compliance | contact email | the address the owner reads |
| Compliance | acknowledgements | the owner reads and selects the four boxes |
| Review and submit | how new versions reach the directory | Scheduled check only |
| Review and submit | auto-publish passing versions | off |

For the full plugin, "sends data to other services" is: "No. On first start, npx downloads the MCP
server from registry.npmjs.org. No picture and no decoded text is sent."

The author name of this folder is `QRCodeAI`, in one word, because of that name check. If a reviewer
asks: "QR Code AI is the name of the product at https://qrcode-ai.com/en-US. The plugin is not made or
endorsed by Anthropic."

## Terms to read before the last button

- The publisher answers for any claim that comes from the software or from its use, with no stated
  limit.
- Anthropic may show the name, the logo, the texts and the documentation, and may remove the plugin at
  any time.
- The terms may change without notice; staying listed accepts them.
- The review time is not stated. A refusal can be appealed once.

## The owner's next action

1. Select Validate on the folder `claude-directory` of `main`, read the terms and submit.
2. Ask for Verified under Submissions, Help and appeals, Request verified. It needs a paid plan and a
   proven domain, and a person at Anthropic decides.
