# Hermes: the skill and the plugin catalog

Read on 2026-12-23. Two ways bring the scanner into [Hermes Agent](https://github.com/NousResearch/hermes-agent):

| Way | State |
| --- | --- |
| `hermes skills install qrcode-ai-com/qrcode-barcode-scanner-rust/skills/qrcode-barcode-scanner` | Works today, from this repository |
| An entry in Hermes's plugin catalog, with a page on the [marketplace](https://hermesagent.com/marketplace) | Not sent. It needs the release that holds the folder `hermes` |

## The catalog

The catalog takes an entry by pull request: one file, `plugin-catalog/<name>.yaml`, that pins a
repository, a full commit and a folder. A maintainer reads the pinned files. The rules are in
[plugin-catalog/README.md](https://github.com/NousResearch/hermes-agent/blob/main/plugin-catalog/README.md).
The marketplace held 3,330 plugins on that day. Two make QR codes (`chartquery`, `qrblox`) and one
looks up a food product from a photo of its barcode (`edamam`). None is a general reader.

Hermes starts the server of a plugin in the folder of the plugin, and names no other folder to it. The
tool `scan_file` could read no picture there. The entry therefore pins the folder `hermes` of the
plugin repository: the skill alone, whose program reads any picture by its path.

| Field | Value |
| --- | --- |
| `name` | `qrcode-barcode-scanner`, free on that day |
| `repo`, `subdir` | `https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin`, `hermes` |
| `sha`, `version` | The commit of the plugin's tag, and its number |
| `tier`, `category` | `community`, `tools` |
| `docs_url` | https://qrcode-ai.com/en-US/qr-code-scanner/integrations/hermes |
| `image` | A picture on a GitHub host, twice as wide as high, by its commit |

The description states what the skill downloads and runs, as rule 13 asks.

## Checks

Hermes's own validator, at its commit of that day, accepts the folder: manifest, fields and security
scan pass (`safe`), without a warning. Its structural check accepts the entry. No Hermes session was run.

## After each release of the plugin

Send a new pull request that moves `sha` and `version`. An installed plugin stays on its old commit
until that request is merged.
