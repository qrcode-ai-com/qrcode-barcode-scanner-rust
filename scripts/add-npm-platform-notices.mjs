// The license material of each napi platform package, which holds the engine's addon.
// `napi create-npm-dirs` writes only package.json and a README, and npm packs a LICENSE by
// itself but no other notice file. Each platform package gets the MIT text, the Apache-2.0 text
// and the GS1 notice of the main package, and lists the last two in its `files` allowlist.
// scripts/package-inspect.py holds every platform tarball to that exact set.
//
// Run from crates/qrcode-ai-scanner-node after `napi pre-publish`:
//   node ../../scripts/add-npm-platform-notices.mjs npm/*/
import { copyFileSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const NOTICES = ["LICENSE-APACHE-2.0", "NOTICE"];
const dirs = process.argv.slice(2);
if (dirs.length === 0) {
  console.error("usage: add-npm-platform-notices.mjs DIR...");
  process.exit(2);
}
for (const dir of dirs) {
  for (const file of ["LICENSE", ...NOTICES]) copyFileSync(file, join(dir, file));
  const path = join(dir, "package.json");
  const pkg = JSON.parse(readFileSync(path, "utf8"));
  if (!Array.isArray(pkg.files)) throw new Error(`${path}: no files allowlist`);
  pkg.files = [...pkg.files.filter((file) => !NOTICES.includes(file)), ...NOTICES];
  writeFileSync(path, `${JSON.stringify(pkg, null, 2)}\n`);
  console.log(`${path}: LICENSE, ${NOTICES.join(", ")}`);
}
