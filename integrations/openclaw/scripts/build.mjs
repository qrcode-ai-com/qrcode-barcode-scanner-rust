// SPDX-License-Identifier: MIT
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { copyFileSync, cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

assert.equal(process.argv.length, 3, "Supply an output directory outside the source checkout");
const here = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const source = resolve(here, "../..");
const output = resolve(process.argv[2]);
assert.ok(output !== source && !output.startsWith(`${source}/`), "Build outputs stay outside the source checkout");
mkdirSync(output, { recursive: true });
const stage = mkdtempSync(join(output, "bundle-stage-"));
mkdirSync(join(stage, ".codex-plugin"));
for (const file of [".codex-plugin/plugin.json", ".mcp.json", "package.json", "README.md", "LICENSE"]) copyFileSync(join(here, file), join(stage, file));
mkdirSync(join(stage, "assets"));
copyFileSync(join(here, "assets/icon.png"), join(stage, "assets/icon.png"));
mkdirSync(join(stage, "scripts"));
for (const file of ["setup.mjs", "runtime-license.mjs"]) copyFileSync(join(here, "scripts", file), join(stage, "scripts", file));
// The bundle pins the published engine 0.15.0, `MIT AND Apache-2.0 AND ISC`, whose LICENSE is this
// repository's MIT license; setup compares that notice with the installed engine's LICENSE, and
// requires its LICENSE-APACHE-2.0 and GS1 NOTICE, before loading native code.
copyFileSync(join(source, "LICENSE"), join(stage, "ENGINE-LICENSE"));
// Setup installs one engine for the server and for the skill, and the skill's helper refuses another
// version than its own. A skill released between two servers therefore stays out of the bundle.
const skillEngine = /^ {2}engine: "@qrcode-ai-com\/qrcode-barcode-scanner@([\d.]+)"$/m.exec(readFileSync(join(source, "skills/qrcode-barcode-scanner/SKILL.md"), "utf8"))?.[1];
const serverEngine = JSON.parse(readFileSync(join(source, "integrations/mcp/package.json"), "utf8")).dependencies["@qrcode-ai-com/qrcode-barcode-scanner"];
assert.equal(skillEngine, serverEngine, `The skill uses engine ${skillEngine} and the server ${serverEngine}: build the bundle from the agents-v tag of the server, or release a server on ${skillEngine} first`);
cpSync(join(source, "skills/qrcode-barcode-scanner"), join(stage, "skills/qrcode-barcode-scanner"), { recursive: true });
assert.ok(!existsSync(join(stage, "openclaw.plugin.json")), "Keep the portable bundle family");
const manifest = JSON.parse(readFileSync(join(stage, ".codex-plugin/plugin.json")));
assert.equal(manifest.name, "qrcode-barcode-scanner");
const nodeRoot = dirname(realpathSync(process.execPath));
const npmCli = [join(nodeRoot, "node_modules/npm/bin/npm-cli.js"), join(nodeRoot, "../lib/node_modules/npm/bin/npm-cli.js")].find(existsSync);
assert.ok(npmCli, "Use Node with its matching npm installation");
const packed = JSON.parse(execFileSync(process.execPath, [npmCli, "pack", "--json", "--pack-destination", output], { cwd: stage, encoding: "utf8" }))[0];
assert.ok(!packed.files.some(({ path }) => path.includes("node_modules") || path.startsWith("runtime/")), "No host-specific runtime in the portable bundle archive");
console.log(JSON.stringify({ stage, archive: join(output, packed.filename), files: packed.files.map(({ path }) => path), family: "bundle-plugin", format: "codex", version: manifest.version }));
