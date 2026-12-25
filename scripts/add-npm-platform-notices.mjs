// The license material of each napi platform package, which holds the engine's addon.
// `napi create-npm-dirs` writes only package.json and a README, and npm packs a LICENSE by
// itself but no other notice file. Each platform package gets the MIT text, the Apache-2.0 text,
// the GS1 notice and the notices of the reader code derived from other projects (THIRD-PARTY.md),
// all from the main package, and lists the last three in its `files` allowlist.
// It also gets a description of its own: with the main package's, npm's search shows seven
// identical entries and a reader installs the wrong one.
// scripts/package-inspect.py holds every platform tarball to that exact set and description.
//
// Run from crates/qrcode-ai-scanner-node after `napi pre-publish`:
//   node ../../scripts/add-npm-platform-notices.mjs npm/*/
import { copyFileSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const NOTICES = ["LICENSE-APACHE-2.0", "NOTICE", "THIRD-PARTY.md"];
const SYSTEMS = {
  "darwin-arm64": "macOS on Apple silicon",
  "darwin-x64": "macOS on Intel",
  "linux-arm64-gnu": "Linux on ARM64 (glibc)",
  "linux-x64-gnu": "Linux on x64 (glibc)",
  "linux-x64-musl": "Linux on x64 (musl, such as Alpine)",
  "win32-x64-msvc": "Windows on x64",
};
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
  const main = JSON.parse(readFileSync("package.json", "utf8")).name;
  const system = SYSTEMS[pkg.name.slice(main.length + 1)];
  if (!system) throw new Error(`${path}: no system is named for ${pkg.name}`);
  pkg.description = `Prebuilt addon for ${system}. Install ${main} instead: the QR code reader and barcode scanner for Node.js adds this file by itself.`;
  writeFileSync(path, `${JSON.stringify(pkg, null, 2)}\n`);
  console.log(`${path}: LICENSE, ${NOTICES.join(", ")}, description`);
}
