// Copy the canonical report-types contract into both npm packages, retype
// the wasm scan functions from `any` to `ScanReport` and document the types
// that wasm-bindgen writes without a comment. All paths resolve from
// the repo root (this file lives in scripts/), so it runs correctly from ANY
// cwd — including npm's prepack hook, which runs from the package directory.
//
// --require-wasm (scripts/build-wasm.sh passes it): the wasm package's
// declarations must exist, so a pkg/ without them fails before anything is
// written instead of shipping untyped scan functions. Without the flag (the
// node package's prepack, which never has a wasm build) they are skipped.
import { copyFileSync, readFileSync, writeFileSync, existsSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";

const args = process.argv.slice(2);
const unknown = args.filter((arg) => arg !== "--require-wasm");
if (unknown.length > 0) {
  console.error(`usage: sync-report-types.mjs [--require-wasm]; unknown: ${unknown.join(" ")}`);
  process.exit(2);
}
const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..");
const CANON = join(ROOT, "bindings/report-types.d.ts");
const wasmDts = join(ROOT, "crates/qrcode-ai-scanner-wasm/pkg/qrcode-barcode-scanner.d.ts");
if (args.includes("--require-wasm") && !existsSync(wasmDts)) {
  console.error(`error: --require-wasm: ${wasmDts} is missing (run scripts/build-wasm.sh)`);
  process.exit(1);
}

// node package: plain copy next to index.d.ts (which re-exports it)
copyFileSync(CANON, join(ROOT, "crates/qrcode-ai-scanner-node/report-types.d.ts"));
console.log("synced → crates/qrcode-ai-scanner-node/report-types.d.ts");

// The types wasm-bindgen adds to the declarations. No source of ours holds them, so their
// documentation is written here, above each declaration.
const GENERATED_DOCS = {
  "export type InitInput = ": `/**
 * What the default export of this module loads: the address of the \`.wasm\` file, a \`Response\`
 * for it, its bytes, or a compiled module. Without it, the file beside this module is loaded.
 * \`loadScanner()\` of the \`/auto\` entry does all of this in one call.
 */`,
  "export interface InitOutput {": `/**
 * The raw exports of the WebAssembly instance. They change from one version to the next: call
 * \`scan_image\`, \`scan_frame\`, \`capabilities\` and \`version\` of this module instead.
 */`,
  "export type SyncInitInput = ": `/**
 * What \`initSync\` starts from: the bytes of the \`.wasm\` file, or a compiled module. Nothing is
 * fetched: read the file first.
 */`,
};

// wasm package (one module): copy into pkg/ + retype the two scan functions
if (existsSync(wasmDts)) {
  copyFileSync(CANON, join(ROOT, "crates/qrcode-ai-scanner-wasm/pkg/report-types.d.ts"));
  let dts = readFileSync(wasmDts, "utf8");
  // The package is an ES module, so a relative import inside its declarations names its file
  // (`./report-types.js`, which TypeScript reads as report-types.d.ts). Without the extension
  // the import does not resolve under Node's resolution (`moduleResolution: node16` or
  // `nodenext`) and, with `skipLibCheck`, every type it names turns into `any` in silence.
  if (!dts.includes("./report-types")) {
    dts = dts.replace(
      "/* eslint-disable */",
      '/* eslint-disable */\nexport * from "./report-types.js";\nimport type { ScanReport } from "./report-types.js";'
    );
  }
  dts = dts
    .replaceAll('from "./report-types";', 'from "./report-types.js";')
    .replace(
      'import type { ScanReport } from "./report-types.js";',
      'import type { Capabilities, ScanReport } from "./report-types.js";'
    )
    .replace(
      /export function capabilities\(\): any;/,
      "export function capabilities(): Capabilities;"
    )
    .replace(
      /export function scan_frame\(([^)]*)\): any;/,
      "export function scan_frame($1): ScanReport;"
    )
    .replace(
      /export function scan_image\(([^)]*)\): any;/,
      "export function scan_image($1): ScanReport;"
    );
  for (const [declaration, comment] of Object.entries(GENERATED_DOCS)) {
    const at = dts.indexOf(`\n${declaration}`);
    if (at === -1 || dts.indexOf(`\n${declaration}`, at + 1) !== -1) {
      console.error(`error: ${wasmDts} does not declare "${declaration.trim()}" once: wasm-bindgen writes ` +
        "it another way; correct GENERATED_DOCS");
      process.exit(1);
    }
    if (!dts.slice(0, at).endsWith("*/")) dts = `${dts.slice(0, at)}\n${comment}${dts.slice(at)}`;
  }
  writeFileSync(wasmDts, dts);
  console.log(`synced + retyped → ${wasmDts}`);
}
