# Pi · package gallery (agent-pi)

State on 2026-12-22: version 0.1.0 is public on npm since 16:49 UTC. Its page in the
gallery answered at 17:05 UTC.

## Live route

| Read (UTC) | URL | HTTP | Finding |
| --- | --- | --- | --- |
| 2026-12-22 | https://pi.dev/packages | 200 | The gallery lists npm packages |
| 2026-12-22 | https://pi.dev/packages/@qrcode-ai-com/pi-qrcode-barcode-scanner | 200 | The page of the package, with its description from npm |
| 2026-12-22 | https://www.npmjs.com/package/@qrcode-ai-com/pi-qrcode-barcode-scanner | not read | The registry API answers with version 0.1.0, licence MIT, published at 16:49:05 UTC |
| 2026-12-22 | [packages.md of Pi 1.11.0](https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/packages.md) | 200 | "The `pi-package` keyword makes an npm package eligible for discovery in the Pi package gallery. Optional `pi.image` and `pi.video` fields add gallery previews." |

No form and no pull request: publishing on npm is the submission.

## The package

`@qrcode-ai-com/pi-qrcode-barcode-scanner` 0.1.0, in `integrations/pi`. The scope is ours. It puts the host first, as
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

## The owner's next action

The steps are in `RELEASING.md`, "The Pi package on npm":

1. Add `pi-v*` to the tag ruleset and create the environment `npm-pi` (tags `pi-v*`, one reviewer,
   no secret).
2. Push the tag `pi-v0.1.0` on the merge commit and leave the approval of `npm-pi` waiting.
3. Download `npm-pi-qualified` from that run and upload its archive with
   `npm publish <file> --access public` and the one-time code of the npm account.
4. Approve `npm-pi`. The run installs the public version in Pi and scans again.
5. The package is in the gallery, so the Pi section of the plugin page can use
   `pi install npm:@qrcode-ai-com/pi-qrcode-barcode-scanner`.
