# Codex and ChatGPT · OpenAI plugin directory (agent-codex)

State on 2026-12-22: not sent. The plugin installs today in Codex from its own marketplace:

```sh
codex plugin marketplace add qrcode-ai-com/qrcode-barcode-scanner-plugin
codex plugin add qrcode-barcode-scanner@qrcode-ai-com
```

Checked that day with Codex 0.178.0 in an empty configuration: plugin 0.3.7 installed, server `qrscan`
listed.

## The three routes, and the choice

| Route | What OpenAI asks | State |
| --- | --- | --- |
| Skills only | an identity check, a ZIP, automatic scans of the skill (up to 2 hours), a review | the ZIP is ready |
| Local MCP server | the organization allowed by an OpenAI representative, and the server and its dependencies inside the ZIP | closed: "limited to approved partners" |
| Hosted MCP server | a public HTTPS server, a domain proof, five positive and three negative cases, a video | no server exists |

OpenAI does not let a published skills-only plugin receive an MCP server later. The owner makes that
choice once.

## Live route

| Read (UTC) | URL | Finding |
| --- | --- | --- |
| 2026-12-22 | https://developers.openai.com/plugins/deploy/submission | portal steps, manifest fields and limits |
| 2026-12-22 | https://developers.openai.com/plugins/deploy/desktop-only | `requires_local_executor: true`; the listing gets the badge **Desktop only** |
| 2026-12-22 | https://developers.openai.com/plugins/deploy/submission-errors | final limits: name and subtitle 30 characters, three prompts of 128 |
| 2026-12-22 | https://developers.openai.com/plugins/plugin-guidelines | rules on names, advertising, privacy |
| 2026-12-22 | https://openai.com/policies/developer-apps-terms/ | App Developer Terms, updated 28 September 2026 |

## Submission: the skills-only package

Build it from the commit of the release:

```sh
python3 scripts/build-openai-plugin-zip.py --revision <commit> --out qrcode-barcode-scanner-openai.zip
```

1. Open https://platform.openai.com/plugins with the organization that publishes, and select
   **Upload new or existing plugin**.
2. **Developer identity**: the verified identity. The directory shows its name, whatever the ZIP says.
   The check itself is in https://platform.openai.com/settings/organization/general.
3. **Upload plugin**: the ZIP.
4. **Metadata & Skills**: wait for the checks. Every listing field comes from the ZIP: name
   `QR Code & Barcode Scanner`, subtitle `Scan photos, labels & tickets`, category `Developer Tools`,
   four links, three prompts, logo. A skills-only plugin needs no test case and no video.
5. If the portal says that `requires_local_executor` is not allowed, send the organization's ID to an
   OpenAI representative and stop.
6. **Submit for review**, then the policy boxes. The answer comes by email. After approval, select
   **Publish plugin**.

If a reviewer finds the name too generic: "QR Code & Barcode Scanner is the name of the open-source
scanner that QR Code AI publishes at https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust."

## Terms to read before the last button

- The publisher defends and pays for third-party claims about the plugin, with no stated limit, while
  OpenAI's own liability stops at 100 dollars.
- OpenAI may refuse or remove a plugin at any time for any reason, and may show the name and logo.
- No protected health data and no payment card data may be processed.
- The plugin must not look made or endorsed by OpenAI.
- The review time is not stated. A refusal is appealed by answering its email.

## The owner's next action

Say yes or no to the skills-only listing. If yes, complete the identity check, read the terms and
send the ZIP.
