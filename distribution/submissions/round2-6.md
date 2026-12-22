# OpenCode · ecosystem page (round2-6)

State on 2026-12-22: submitted as
[anomalyco/opencode#66432](https://github.com/anomalyco/opencode/pull/66432), not reviewed yet.

## Live route

| Read (UTC) | URL | HTTP | Finding |
| --- | --- | --- | --- |
| 2026-11-21 07:21:40 | https://opencode.ai/docs/ecosystem/ (redirects to https://opencode.ai/v1/docs/ecosystem/) | 200 | "Want to add your OpenCode related project to this list? Submit a PR." |
| 2026-11-21 07:28 | https://github.com/anomalyco/opencode/blob/dev/CONTRIBUTING.md | 200 | PRs are based on `dev`, use the PR template and a conventional title; documentation PRs need no linked issue |
| 2026-11-21 08:17:32 | https://raw.githubusercontent.com/anomalyco/opencode/dev/.github/pull_request_template.md | 200 | Template below; a PR that does not follow it is rejected automatically |

Mechanism: a pull request to `anomalyco/opencode`, base `dev`, adding one row to the Plugins table
of `services/site/src/docs/v1/content/ecosystem.mdx`. The contributing guide says long
AI-generated descriptions may be ignored and asks for a short explanation in the contributor's own
words.

## What was sent

One row in the Plugins table of `services/site/src/docs/v1/content/ecosystem.mdx`. The plugin
repository ships `opencode/plugin.mjs`, and the engine CI checks that its package holds that file
and the skill. OpenCode installs it from GitHub:

```sh
opencode plugin add github:qrcode-ai-com/qrcode-barcode-scanner-plugin#v0.3.7
```

## Next

The repository closes inactive pull requests by itself. Answer the review, or reopen the request
with the current table if that happens.
