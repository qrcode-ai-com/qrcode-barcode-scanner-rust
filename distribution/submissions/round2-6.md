# OpenCode · ecosystem page (round2-6)

State on 2026-12-23: submitted as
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

A robot closes a pull request older than one month with fewer than two positive reactions, each day at
22:00 UTC. Ours reaches that age on 25 December. A comment does not stop it, and nobody is asked for
a reaction. When it is closed, one comment asks to reopen it, once.

The page belongs to the documentation of OpenCode 1 and answers `noindex` since at least 23 December,
so the row brings readers of that page only. Pull request 74545, from another author, moves the list
to the current documentation. When it is merged, send one row there.

[awesome-opencode](https://github.com/awesome-opencode/awesome-opencode) asks for 25 stars on the
repository. The plugin's repository had 2 on 23 December: do not send it yet.

## Tested

On 2026-12-23, OpenCode 2.4.4 with an empty home installed release v0.3.7 with the command above.
`opencode plugin list` showed the plugin, and `opencode mcp list` showed `qrscan connected`, with two
tools and the project as its folder. The first list was empty, because the plugin loads in the
background. No session with a model was run.
