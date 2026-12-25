# Pi · package gallery (agent-pi)

State on 2026-12-22: published. [`@qrcode-ai-com/pi-qrcode-barcode-scanner`](https://www.npmjs.com/package/@qrcode-ai-com/pi-qrcode-barcode-scanner)
0.1.0 is on npm since 16:49 UTC, and Pi's gallery has [its page](https://pi.dev/packages/@qrcode-ai-com/pi-qrcode-barcode-scanner).

## Live route

| Read (UTC) | URL | HTTP | Finding |
| --- | --- | --- | --- |
| 2026-12-22, after publication | https://pi.dev/packages/@qrcode-ai-com/pi-qrcode-barcode-scanner | 200 | The page shows the README and `pi install npm:@qrcode-ai-com/pi-qrcode-barcode-scanner` |
| 2026-12-22 | [packages.md of Pi 1.11.0](https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/packages.md) | 200 | "The `pi-package` keyword makes an npm package eligible for discovery in the Pi package gallery. Optional `pi.image` and `pi.video` fields add gallery previews." |

No form and no pull request: publishing on npm is the submission.

## The package

`@qrcode-ai-com/pi-qrcode-barcode-scanner` 0.1.0, in `integrations/pi`. The name puts the host first, as
`n8n-nodes-qrcode-barcode-scanner` and `node-red-qrcode-barcode-scanner` do, and holds the words
people search for.

- The extension registers the MCP server 0.4.0, installed with the package: a session starts
  without `npx` and without a download.
- `scan_file` is declared to the model. Pi keeps MCP tools behind its script tool by default.
- The skill 0.2.7 is added when the package is packed, so it is not kept twice.
- `pi.image` shows the two codes of the example, read in one picture.

It is a separate package because the plugin repository serves many clients and its npm page would
be about all of them; Pi shows the README of the npm package.

## What was checked

On 2026-12-22, with Pi 1.11.0 on Node 22: `npm pack`, `pi install npm:…@0.1.0` from a registry on
the same machine, then one Pi session. Pi declared `mcp__qrscan__scan_file`, listed the skill, read
`https://qrc-ai.com/76xMa` and `STOCK-4827` from one picture, and refused a picture outside the
project. The model was a stand-in that plays a fixed script, so this says nothing of how a real
model chooses the tool; the skill itself was tried with real agents.

## The next version

`RELEASING.md`, "The Pi package on npm", has the steps: the tag `pi-vX.Y.Z`, and a trusted publisher added on
npmjs.com on the day of the tag, so that the workflow uploads the archive with npm provenance.

The page of a version never changes after its publication, so 0.1.0 keeps its first README. The next one
shows a picture with five codes and the scan of each, a picture without a code, and five questions. Its
entry in `CHANGELOG.md`, which Pi shows after an update:

```markdown
- The page shows sample pictures to scan, with the exact text of each code, and answers five questions.
```

The gallery searches the names, the texts and the keywords that npm search holds. On 2026-12-22 npm
search did not hold the new package yet, so `barcode` found nothing at https://pi.dev/packages.
