# Devin · CognitionAI/devin-marketplace (agent-devin)

State on 2026-12-23: ready, not sent. Opening the pull request accepts the Cognition App Developer
Terms, which the owner reads first. This entry also covers Windsurf, which
[became Devin Desktop on 2 June 2026](https://docs.devin.ai/desktop/devin-desktop-faq): plugins
["work across Devin cloud sessions, the Devin CLI, and Devin Desktop"](https://docs.devin.ai/cli/extensibility/plugins/overview).

The entry pins plugin `v0.3.7`, commit `b0148de45360e0eb8f9841a3b36775c17bb6381a`: MCP server
0.4.0, skill 0.2.6, engine 0.14.0. For a later release, take its commit from
`git ls-remote https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin`.

## The current format

Read on 2026-12-22, and again on 2026-12-23 at `ff8f5799` without a change of rule, at commit
[`d28de688`](https://github.com/CognitionAI/devin-marketplace/tree/d28de688f0c9e429f15b6ca63982eb0ce4f78956)
of `CognitionAI/devin-marketplace`. Its
[README](https://github.com/CognitionAI/devin-marketplace/blob/d28de688f0c9e429f15b6ca63982eb0ce4f78956/README.md#contributing)
defines it:

> Every plugin is a folder under `plugins/`. A third-party plugin is added as a wrapper folder:
> `plugins/<slug>/.devin-plugin/plugin.json` holds the listing metadata and exactly one
> `requiredPlugins` entry pointing at the vendor's repository, pinned to a reviewed full
> 40-character commit `sha`. A vendor bump is a one-line `sha` change in the wrapper.

Its [guide for a new plugin](https://github.com/CognitionAI/devin-marketplace/blob/d28de688f0c9e429f15b6ca63982eb0ce4f78956/.agents/skills/adding-a-plugin/SKILL.md)
adds the line in the index and the test before the pull request:

> Add `"./plugins/<slug>"` to `optionalPlugins` in `.devin-plugin/plugin.json`.

> `validate.py` only checks the manifest's shape; before opening a PR, install the plugin from your
> checkout and have a session call one of its tools (or use one of its skills).

The older format, one pinned object in `optionalPlugins`, is now only for plugins that Cognition
maintains in its own repositories.

`keywords` holds categories there, not search words: every wrapper uses names such as `Productivity`,
`Development Tools` or `Databases`.

What the README and `scripts/validate.py` ask of the text: a `description` of 60 to 130 characters,
one sentence without a final period; a `shortDescription` of 40 characters at most; `setup` right
after it for a requirement the install form does not cover. The guide says "no other files" beside
the manifest, while the validator accepts a `logo` file and four merged wrappers have one (Neon,
Sentry, Unleash and, on 22 December, fal.ai). If the reviewer refuses it, remove `logo.svg` and the `logo` line.

## Submission

Three changes on a branch from `main` of the owner's fork.

1. `plugins/qrcode-barcode-scanner/.devin-plugin/plugin.json`:

   ```json
   {
     "name": "qrcode-barcode-scanner",
     "displayName": "QR Code & Barcode Scanner",
     "description": "Read every QR code and barcode in the images of your project and get the exact text of each one, offline and without an account",
     "shortDescription": "Read QR codes and barcodes in images",
     "setup": {
       "notice": "Needs Node.js 22.19 or later on the 22 line, or Node.js 24 or later, where Devin runs. The first scan downloads the scanner from npm; later scans work offline."
     },
     "homepage": "https://qrcode-ai.com/en-US/qr-code-scanner/mcp",
     "repository": "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin",
     "logo": "logo.svg",
     "keywords": ["Productivity", "Development Tools"],
     "requiredPlugins": [
       {
         "source": "url",
         "url": "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin.git",
         "sha": "b0148de45360e0eb8f9841a3b36775c17bb6381a"
       }
     ]
   }
   ```

2. `plugins/qrcode-barcode-scanner/logo.svg`: the file `assets/logo.svg` of the plugin repository at
   that commit.
3. `"./plugins/qrcode-barcode-scanner"` in `optionalPlugins` of `.devin-plugin/plugin.json`.
   `python3 scripts/validate.py --fix` puts it in its place, after `./plugins/pylon`.

PR title: `Add the QR Code & Barcode Scanner plugin`

PR body, in their template. Keep the sentence on the session only if that test was done:

```markdown
## Summary

Adds QR Code & Barcode Scanner as a wrapper around qrcode-ai-com/qrcode-barcode-scanner-plugin,
pinned to b0148de45360e0eb8f9841a3b36775c17bb6381a (v0.3.7, MIT). We maintain that plugin.

With it, Devin reads the QR codes and barcodes of an image in the project and gives the exact text of
each one. It brings one skill and one local stdio server, started with npx at an exact version. No
credential is needed and no image is uploaded.

`python3 scripts/validate.py --fix` and `python3 scripts/validate.py --fetch` pass. Installed from
this checkout with `devin plugins install --local ./plugins/qrcode-barcode-scanner`; a session read an
image with `scan_file`.

## Checklist

- [x] I have read and agree to the [Cognition App Developer Terms](https://cognition.com/legal/app-terms).
```

## What was checked

On 2026-12-22, in a scratch clone at `d28de688` with these three changes, `validate.py --fix` and
`validate.py --fetch` ended with `ok: 245 entries (229 authored, 15 wrappers, 1 upstream)`; the
second one fetches every pinned commit. On 2026-12-23, `validate.py --fix` accepted the entry above,
with its two corrected lines, at `ff8f5799`: `ok: 247 entries (229 authored, 17 wrappers, 1 upstream)`.
Not done: an install in Devin, because the CLI and the cloud
both need an account.

## The terms

[Cognition App Developer Terms](https://cognition.com/legal/app-terms), dated 13 November 2026, read
in full on 2026-12-23. They start when the pull request is opened (5.1), before any review.

| Article | What it asks |
| --- | --- |
| 7.1 | The publisher defends and compensates Cognition for four kinds of claims, among them "any claim by a User arising out of the User's use of your App" |
| 7.5 and 7.6 | Each side's liability stops at 50,000 dollars, but the compensation of 7.1 is excluded from that limit |
| 1.7 | An answer to security questions within ten business days |
| 2.1 | A notice within 48 hours of a confirmed breach of the publisher's API; the scanner has none |
| 3.2 | The publisher alone supports the users; no delay is set |
| 8.2 and 9.5 | Arbitration in New York, in English, under the law of New York |
| 5.2 and 5.4 | Removing the app, or 30 days of notice, ends the terms; article 7 continues for the past |

Cognition gives a compensation in return for its own material (7.2). The person who opens the pull
request accepts for himself, unless he says that he acts for a company.

The marketplace is not needed for the install: `devin plugins install` takes the repository by its
name, without these terms.

## How likely an answer is

On 2026-12-23 the repository had 272 open pull requests. Its last merges of a new plugin from a small
outside publisher that we found are Perfloop (2 December) and Menta (12 November).

## The owner's next action

1. Read and decide on the [Cognition App Developer Terms](https://cognition.com/legal/app-terms).
2. Fork `CognitionAI/devin-marketplace`, make the three changes, run both `validate.py` commands.
3. Signed in to the Devin CLI, run `devin plugins install --local ./plugins/qrcode-barcode-scanner`,
   then ask for the codes of an image. Without the CLI, use **Customize → Plugins → Add plugin → From
   repository** with the fork and the subdirectory `plugins/qrcode-barcode-scanner`.
4. Open the pull request with the title and body above.
