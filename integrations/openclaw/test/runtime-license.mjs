// SPDX-License-Identifier: MIT
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { assertRuntimeLicense } from "../scripts/runtime-license.mjs";

const mit = readFileSync(new URL("../../../LICENSE", import.meta.url), "utf8");
const agpl = readFileSync(new URL("../../../distribution/releases/historical-agpl-3.0.txt", import.meta.url), "utf8");
const apache = readFileSync(new URL("../../../crates/qrcode-ai-scanner/LICENSE-APACHE-2.0", import.meta.url), "utf8");
const notice = readFileSync(new URL("../../../crates/qrcode-ai-scanner-node/NOTICE", import.meta.url), "utf8");
const metadata = (license) => ({ name: "@qrcode-ai-com/qrcode-barcode-scanner", version: "0.11.0", license });
assert.doesNotThrow(() => assertRuntimeLicense(metadata("AGPL-3.0-or-later"), agpl, agpl));
assert.doesNotThrow(() => assertRuntimeLicense(metadata("MIT"), mit, mit));
assert.throws(() => assertRuntimeLicense(metadata("MIT"), mit, agpl), /bundled engine notice/);
assert.throws(() => assertRuntimeLicense(metadata("AGPL-3.0-or-later"), mit, agpl), /installed engine license/);
assert.throws(() => assertRuntimeLicense(metadata("Apache-2.0"), mit, mit), /Unsupported engine license/);
assert.throws(() => assertRuntimeLicense({ ...metadata("MIT"), name: "unrelated" }, mit, mit), /Unexpected engine package/);
assert.throws(() => assertRuntimeLicense(metadata("MIT"), "MIT License", mit), /installed engine license/);
assert.throws(() => assertRuntimeLicense(metadata("MIT"), mit, mit + agpl), /bundled engine notice/);
const both = "MIT AND Apache-2.0";
assert.doesNotThrow(() => assertRuntimeLicense(metadata(both), mit, mit, { apache, notice }));
assert.throws(() => assertRuntimeLicense(metadata(both), mit, mit, { notice }), /Apache-2.0 text/);
assert.throws(() => assertRuntimeLicense(metadata(both), mit, mit, { apache: mit, notice }), /Apache-2.0 text/);
assert.throws(() => assertRuntimeLicense(metadata(both), mit, mit, { apache }), /GS1 NOTICE/);
assert.throws(() => assertRuntimeLicense(metadata(both), agpl, mit, { apache, notice }), /installed engine license/);
assert.throws(() => assertRuntimeLicense(metadata("Apache-2.0 AND MIT"), mit, mit, { apache, notice }), /Unsupported engine license/);
console.log("PASS 14 engine license checks: installed package, declaration, bundled notice, Apache-2.0 text and GS1 NOTICE agree");
