# GitHub Copilot · awesome-copilot marketplace (agent-copilot)

State on 2026-12-22: submitted as
[github/awesome-copilot#7408](https://github.com/github/awesome-copilot/issues/7408). The automated
intake passed and the request is labelled `ready-for-review`.

The values below name plugin `v0.3.7`, commit
`b0148de45360e0eb8f9841a3b36775c17bb6381a`: MCP server 0.4.0, skill 0.2.6, engine 0.14.0.
For a later release, take its tag and commit from
`git ls-remote https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin`.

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

## What was sent

| Field | Value |
| --- | --- |
| Plugin name | `qrcode-barcode-scanner` |
| GitHub repository | `qrcode-ai-com/qrcode-barcode-scanner-plugin` |
| Ref to review | `v0.3.7` |
| Commit SHA to review | `b0148de45360e0eb8f9841a3b36775c17bb6381a` |
| Version | `0.3.7` |
| License identifier | `MIT` |
| Author | `QR Code AI`, https://qrcode-ai.com/ |

The keywords are lowercase and hyphenated because the form asks for lowercase tags. A ref and a SHA
that are both given must name the same commit.

## What the maintainers decide on

Read on 2026-12-22 in the public issues with the label `external-plugin`:

- The last 60 approved requests waited 4.4 days (median), 20 at most.
- Most requests are refused, and a refused issue cannot be opened again. The usual reasons: Copilot
  already does it with standard tools, the plugin only connects a server, or the skill repeats the
  descriptions of the tools.
- [qrdx](https://github.com/github/awesome-copilot/issues/6420), which makes QR codes, was refused
  because Copilot can make one with code.
  [scandit-sdk](https://github.com/github/awesome-copilot/issues/2501) was refused as a paid service.

The notes for the reviewer answer these points with facts that can be checked: what `zbarimg` and
OpenCV return on `docs/assets/scenes/market.jpg`, what the skill adds to the tools, and what is free.
From plugin 0.3.8 the command `check-codes` in `com.github.copilot/commands/` is a workflow of its
own. An edit of the open issue starts the automatic checks again.

## Next

1. Edit the open issue: better notes now, then the ref, SHA and version of 0.3.8 once it is out.
2. A maintainer comments `/approve`, and automation opens the pull request that lists the plugin.
3. Each later release needs a pull request that updates `plugins/external.json`, with the same checks.
   A listed plugin is reviewed again after six months.
