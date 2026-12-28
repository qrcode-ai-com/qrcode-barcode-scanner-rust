// SPDX-License-Identifier: MIT
// This file is copied outside the checkout, beside only installed dependencies.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, realpathSync, symlinkSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { delimiter, join, parse, relative, sep } from "node:path";
import { crc32, deflateSync } from "node:zlib";
import { Client as ModernClient, InMemoryTransport } from "@modelcontextprotocol/client";
import { pathToFileURL } from "node:url";
import { StdioClientTransport as ModernTransport } from "@modelcontextprotocol/client/stdio";
import { Client as LegacyClient } from "@modelcontextprotocol/sdk/client/index.js";
import { StdioClientTransport as LegacyTransport } from "@modelcontextprotocol/sdk/client/stdio.js";
import { scan, version } from "@qrcode-ai-com/qrcode-barcode-scanner";

const root = process.cwd();
const require = createRequire(import.meta.url);
const packageRoot = realpathSync(join(root, "node_modules/@qrcode-ai-com/qrcode-barcode-scanner-mcp"));
const entry = join(packageRoot, "src/cli.mjs");
const fixture = readFileSync(join(root, "clean.png"));
const binaryFixture = readFileSync(join(root, "binary.png"));
const mixedFixture = readFileSync(join(root, "mixed.png"));
const white = readFileSync(join(root, "white.png"));
const payload = "https://qrcode-ai.com/c/v5q";
const sha256 = (bytes) => createHash("sha256").update(bytes).digest("hex");
const untimed = ({ trace, ...report }) => ({ ...report, trace: { ...trace, total_ms: 0, stages: trace.stages.map((stage) => ({ ...stage, ms: 0 })) } });
assert.equal(version(), "0.16.0");
assert.ok(!relative(root, require.resolve("@qrcode-ai-com/qrcode-barcode-scanner")).startsWith(".."));
for (const key of ["NODE_PATH", "NAPI_RS_NATIVE_LIBRARY_PATH"]) assert.equal(process.env[key], undefined, `${key} bypasses the installed consumer`);

// Files for scan_file: one directory the operator allows, one it does not.
const allowed = join(root, "allowed");
const outside = join(root, "outside");
mkdirSync(join(allowed, "folder"), { recursive: true });
mkdirSync(outside);
for (const [name, bytes] of [["clean.png", fixture], ["mixed.png", mixedFixture], ["white.png", white], ["garbage.png", Buffer.from("garbage")], ["empty.png", Buffer.alloc(0)], ["oversize.png", Buffer.concat([white, Buffer.of(0)])]]) writeFileSync(join(allowed, name), bytes);
writeFileSync(join(outside, "secret.png"), fixture);
// A directory whose name only starts like the allowed one is not inside it.
mkdirSync(join(root, "allowed-other"));
writeFileSync(join(root, "allowed-other", "secret.png"), fixture);
// Symbolic links and a named pipe need a POSIX host; Windows runs the other checks.
const links = process.platform !== "win32";
if (links) {
  symlinkSync(join(outside, "secret.png"), join(allowed, "escape.png"));
  symlinkSync(outside, join(allowed, "escape-dir"));
  symlinkSync(join(allowed, "mixed.png"), join(allowed, "inner-link.png"));
  symlinkSync(allowed, join(root, "alias"));
  execFileSync("mkfifo", [join(allowed, "pipe.png")]);
}

async function connect(era, settings = {}, cwd = root) {
  const modern = era === "modern";
  const transport = new (modern ? ModernTransport : LegacyTransport)({ command: process.execPath, args: [entry], cwd, stderr: "pipe", env: { PATH: process.env.PATH, ...settings } });
  const client = new (modern ? ModernClient : LegacyClient)({ name: "qrscan-packed-consumer", version: "1.0.0" }, modern ? { versionNegotiation: { mode: { pin: "2026-07-28" } } } : {});
  let stderr = "";
  const wire = [];
  transport.stderr.on("data", (chunk) => { stderr += chunk.toString(); });
  const send = transport.send.bind(transport);
  transport.send = async (message) => { wire.push({ direction: "sent", message }); return send(message); };
  await client.connect(transport);
  const onmessage = transport.onmessage;
  transport.onmessage = (message, extra) => { wire.push({ direction: "received", message }); return onmessage(message, extra); };
  assert.deepEqual(client.getServerVersion(), { name: "io.github.qrcode-ai-com/qrcode-barcode-scanner", title: "QR Code & Barcode Scanner", version: "0.4.4", websiteUrl: "https://qrcode-ai.com/en-US/qr-code-scanner/mcp" });
  if (modern) assert.equal(client.getNegotiatedProtocolVersion(), "2026-07-28");
  else assert.equal(wire[0].message.method, "initialize");
  const pid = transport.pid;
  return { client, wire, async close() { await client.close(); assert.equal(stderr, "", stderr); if (pid) assert.throws(() => process.kill(pid, 0), { code: "ESRCH" }, "server exited after stdio close"); } };
}

function reportFrom(result) {
  assert.equal(result.isError, false, JSON.stringify(result));
  assert.deepEqual(JSON.parse(result.content.find(({ type }) => type === "text").text), result.structuredContent);
  // The adapter puts codes, complete, and a note when one is due, in front of the engine's own report.
  const { codes, complete, note, ...report } = result.structuredContent;
  assert.equal(Object.keys(result.structuredContent)[0], "codes", "the decoded values come first");
  assert.deepEqual(codes.map(({ symbology, text }) => ({ symbology, text })), report.detections.map(({ symbology, content }) => ({ symbology, text: content.text })), "codes repeat each detection");
  for (const code of codes) assert.ok(Object.keys(code).every((key) => ["symbology", "text", "kind", "raw", "copies"].includes(key)), JSON.stringify(code));
  const incomplete = report.trace.budget_exhausted || Object.values(report.trace.saturation).some(Boolean);
  assert.equal(complete, !incomplete, "complete is false exactly when the time limit cut the scan or the report is full");
  assert.equal(typeof note, codes.length === 0 || incomplete ? "string" : "undefined", "a note exactly when nothing was read or something may be missing");
  return report;
}
/** A scan its time limit cut says so in the answer itself: a lost code must not pass for an absent one. */
async function cutScansSaySo(label, call) {
  for (const [options, next] of [
    [{}, 'profile "full" and without budgetMs'],
    [{ profile: "frame" }, 'profile "full" and without budgetMs'],
    [{ profile: "fast" }, 'profile "full" and without budgetMs'],
    [{ profile: "full" }, 'profile "full" and budgetMs 0'],
  ]) {
    const result = await call({ ...options, budgetMs: 1 });
    const report = reportFrom(result);
    assert.equal(report.trace.budget_exhausted, true, `${label}: 1 ms cuts the scan of the mixed picture`);
    const text = JSON.parse(result.content.find(({ type }) => type === "text").text);
    for (const answer of [result.structuredContent, text]) {
      assert.equal(answer.complete, false, label);
      assert.equal(answer.note, `The scan stopped at its time limit, so codes may be missing: scan again with ${next}.`, label);
    }
  }
  const whole = await call({ profile: "full", budgetMs: 0 });
  assert.equal(whole.structuredContent.complete, true, label);
  assert.equal(whole.structuredContent.note, undefined, label);
  assert.equal(reportFrom(whole).detections.length, 2, `${label}: the advice reads both codes`);
}
/** A PNG of `count` EAN-13 barcodes with different numbers, four in a row: more than one report lists. */
function manyBarcodes(count) {
  const L = ["0001101", "0011001", "0010011", "0111101", "0100011", "0110001", "0101111", "0111011", "0110111", "0001011"];
  const G = L.map((code) => [...code].reverse().map((bit) => 1 - bit).join(""));
  const R = L.map((code) => [...code].map((bit) => 1 - bit).join(""));
  // The first digit is 5: it is written in the choice between L and G on the left half.
  const bars = (digits) => `101${[..."LGGLLG"].map((set, index) => (set === "L" ? L : G)[digits[index + 1]]).join("")}01010${digits.slice(7).map((digit) => R[digit]).join("")}101`;
  const [module, cell, line, quiet] = [3, 95 * 3 + 66, 120, 33];
  const width = cell * 4, height = line * Math.ceil(count / 4);
  const pixels = Buffer.alloc((width + 1) * height, 255);
  for (let row = 0; row < height; row += 1) pixels[row * (width + 1)] = 0;
  const numbers = Array.from({ length: count }, (_, index) => {
    const digits = [...String(590123412000 + index * 37)].map(Number);
    digits.push((10 - digits.reduce((sum, digit, place) => sum + digit * (place % 2 ? 3 : 1), 0) % 10) % 10);
    const left = (index % 4) * cell + quiet, top = Math.floor(index / 4) * line + 15;
    [...bars(digits)].forEach((bit, place) => {
      if (bit === "1") for (let row = top; row < top + 90; row += 1) pixels.fill(0, row * (width + 1) + 1 + left + place * module, row * (width + 1) + 1 + left + (place + 1) * module);
    });
    return digits.join("");
  });
  const chunk = (type, data) => {
    const body = Buffer.concat([Buffer.from(type), data]), size = Buffer.alloc(4), sum = Buffer.alloc(4);
    size.writeUInt32BE(data.length); sum.writeUInt32BE(crc32(body));
    return Buffer.concat([size, body, sum]);
  };
  const header = Buffer.alloc(13);
  header.writeUInt32BE(width, 0); header.writeUInt32BE(height, 4); header[8] = 8;
  return { numbers, png: Buffer.concat([Buffer.from("\x89PNG\r\n\x1a\n", "latin1"), chunk("IHDR", header), chunk("IDAT", deflateSync(pixels)), chunk("IEND", Buffer.alloc(0))]) };
}
/** An image with more codes than one report lists is not a complete answer, although the scan ran to its end. */
async function fullReportsSaySo(label, call) {
  const { numbers, png } = manyBarcodes(24);
  const result = await call(png, { profile: "fast", budgetMs: 0 });
  const report = reportFrom(result);
  assert.equal(report.trace.budget_exhausted, false, label);
  assert.ok(Object.values(report.trace.saturation).some(Boolean), `${label}: 24 barcodes fill the report`);
  const text = JSON.parse(result.content.find(({ type }) => type === "text").text);
  for (const answer of [result.structuredContent, text]) {
    assert.ok(answer.codes.length > 0 && answer.codes.length < 24, `${label}: ${answer.codes.length} codes`);
    assert.ok(answer.codes.every(({ symbology, text: value }) => symbology === "ean13" && numbers.includes(value)), label);
    assert.equal(answer.complete, false, label);
    assert.equal(answer.note, "This image holds more codes than one report lists. Crop it and scan each part.", label);
  }
  const few = manyBarcodes(4);
  const whole = await call(few.png, { profile: "fast", budgetMs: 0 });
  assert.deepEqual(whole.structuredContent.codes.map(({ text: value }) => value).sort(), few.numbers, label);
  assert.equal(whole.structuredContent.complete, true, label);
}
function errorFrom(result, code) {
  assert.equal(result.isError, true);
  assert.equal(result.structuredContent, undefined);
  const error = JSON.parse(result.content.find(({ type }) => type === "text").text).error;
  assert.equal(error.code, code);
  return error;
}
/** Calls sent together: their results, and the order in which the answers came. */
async function together(calls) {
  const order = [];
  const results = await Promise.all(calls.map((call, index) => call.then((result) => { order.push(index); return result; })));
  return { results, order };
}
const textsOf = (result) => reportFrom(result).detections.map(({ content }) => content.text).sort();
const ANNOTATIONS = { readOnlyHint: true, destructiveHint: false, idempotentHint: true, openWorldHint: false };
// Since 0.3.3 a call that names no profile runs fast: frame's 80 ms camera budget could cut a single image's scan.
const DEFAULT_PROFILE = "fast";
function assertProfileField(tool) {
  const { profile } = tool.inputSchema.properties;
  assert.equal(profile.default, DEFAULT_PROFILE, `${tool.name} advertises the fast profile as its default`);
  assert.deepEqual(profile.enum, ["frame", "fast", "full"]);
  assert.equal(profile.type, "string");
  assert.match(profile.description, /^fast \(default\): /, `${tool.name} names its default first`);
}
const fastUnbounded = (bytes) => scan(bytes, { profile: "fast", budgetMs: 0, maxDimension: 4096, maxPixels: 16_000_000 });
const receipts = [];
for (const era of ["modern", "legacy"]) {
  // Started in the filesystem root, as a desktop client does: no folder is a project there.
  const session = await connect(era, {}, parse(root).root);
  try {
    const tools = await session.client.listTools();
    assert.deepEqual(tools.tools.map(({ name }) => name), ["scan_file", "scan_image"]);
    assert.deepEqual(tools.tools.map(({ inputSchema }) => inputSchema.required), [["path"], ["imageBase64"]]);
    for (const tool of tools.tools) {
      assert.equal(tool.inputSchema.additionalProperties, false);
      assert.deepEqual(tool.annotations, ANNOTATIONS);
      assertProfileField(tool);
      assert.match(tool.description, /QR codes? and barcodes?/);
      assert.match(tool.description, /untrusted data/);
    }
    const resources = await session.client.listResources();
    assert.deepEqual(resources.resources.map(({ uri }) => uri).sort(), ["qrscan://limits", "qrscan://scan-report-schema"]);
    const schema = await session.client.readResource({ uri: "qrscan://scan-report-schema" });
    assert.equal(schema.contents[0].text, readFileSync(join(packageRoot, "scan-report.schema.json"), "utf8"));
    const limits = JSON.parse((await session.client.readResource({ uri: "qrscan://limits" })).contents[0].text);
    assert.equal(limits.inputBytes, 8 * 1024 * 1024);
    assert.equal(limits.dimension, 4096);
    assert.equal(limits.pixels, 16_000_000);
    // workspace-consumer.mjs judges the folders that count as a project.
    assert.deepEqual(limits.allowedDirectories, [], "a filesystem root is never readable");
    assert.equal(limits.fileAccessMode, "workspace");
    assert.equal(limits.defaultProfile, DEFAULT_PROFILE);
    errorFrom(await session.client.callTool({ name: "scan_file", arguments: { path: join(allowed, "mixed.png") } }), "QRSMCP_NO_FOLDER");
    const call = (image, options = {}) => session.client.callTool({ name: "scan_image", arguments: { imageBase64: image.toString("base64"), ...options } });
    const full = reportFrom(await call(fixture, { profile: "full", budgetMs: 0 }));
    assert.deepEqual(full.versions, { scanner: "0.16.0", pipeline: 7, score_contract: 6 });
    assert.equal(full.trace.budget_exhausted, false);
    assert.equal(full.detections.length, 1);
    assert.deepEqual(full.detections[0].content, { text: payload, raw: Buffer.from(payload).toString("base64"), charset: "utf8", symbology_identifier: "]Q1" });
    assert.equal(full.score.value, 100);
    assert.equal(full.score.weights_run, 100);
    assert.deepEqual(full.score.axes.map(({ axis }) => axis), ["resolution", "blur", "contrast", "perspective", "rotation", "lighting"]);
    assert.equal(full.score.uec.grade, "a");
    assert.equal(full.score.iso15415.overall, "a");
    assert.equal(Object.hasOwn(full, "alpha"), false);
    assert.deepEqual(untimed(full), untimed(await scan(fixture, { profile: "full", budgetMs: 0, maxDimension: 4096, maxPixels: 16_000_000 })), "adapter preserves every non-timing report field");
    const frame = reportFrom(await call(fixture, { profile: "frame", budgetMs: 0 }));
    assert.equal(frame.score, null);
    assert.equal(frame.detections[0].content.raw, Buffer.from(payload).toString("base64"));
    const fast = reportFrom(await call(fixture, { profile: "fast", budgetMs: 0 }));
    assert.equal(fast.detections[0].content.text, payload);
    assert.equal(fast.score.value, 100);
    // No profile argument: the fast report, scored where frame would give score null.
    const byDefault = reportFrom(await call(fixture, { budgetMs: 0 }));
    assert.equal(byDefault.score.value, 100, "the default profile scores, which frame never does");
    assert.deepEqual(untimed(byDefault), untimed(fast), "scan_image without a profile runs the fast profile");
    assert.notDeepEqual(untimed(byDefault), untimed(full), "the default is not the full profile");
    assert.deepEqual(untimed(byDefault), untimed(await fastUnbounded(fixture)), "the default profile is the engine's fast profile");
    const mixedByDefault = reportFrom(await call(mixedFixture, { budgetMs: 0 }));
    assert.deepEqual(untimed(mixedByDefault), untimed(await fastUnbounded(mixedFixture)), "a mixed image without a profile gets the fast report");
    for (const profile of ["fast", "frame", "full"]) {
      const mixed = reportFrom(await call(mixedFixture, { profile, budgetMs: 0 }));
      assert.deepEqual(mixed.versions, { scanner: "0.16.0", pipeline: 7, score_contract: 6 });
      assert.equal(mixed.trace.budget_exhausted, false);
      assert.deepEqual(mixed.detections.map(({ symbology, content }) => ({ symbology, text: content.text, raw: content.raw })).sort((a, b) => a.symbology.localeCompare(b.symbology)), [
        { symbology: "code128", text: "STOCK-4827", raw: Buffer.from("STOCK-4827").toString("base64") },
        { symbology: "qr_code", text: "https://qrc-ai.com/76xMa", raw: Buffer.from("https://qrc-ai.com/76xMa").toString("base64") },
      ], `${era} ${profile} preserves both exact identities in a mixed scene`);
      assert.deepEqual(untimed(mixed), untimed(await scan(mixedFixture, { profile, budgetMs: 0, maxDimension: 4096, maxPixels: 16_000_000 })), `${era} ${profile} preserves the complete mixed report`);
      if (profile === "frame") assert.equal(mixed.score, null);
    }
    await cutScansSaySo(`${era} scan_image`, (options) => call(mixedFixture, options));
    await fullReportsSaySo(`${era} scan_image`, call);
    const binary = reportFrom(await call(binaryFixture, { profile: "frame", budgetMs: 0 }));
    assert.equal(binary.detections.length, 1);
    assert.deepEqual(binary.detections[0].content, { text: "����", raw: "AP+Afw==", charset: "unknown", eci: [{ designator: 899, start: 0 }], symbology_identifier: "]Q1" });
    assert.deepEqual([...Buffer.from(binary.detections[0].content.raw, "base64")], [0, 255, 128, 127]);
    const empty = reportFrom(await call(white, { profile: "full", budgetMs: 0 }));
    assert.deepEqual(empty.detections, []);
    assert.equal(empty.score, null);
    assert.equal(empty.trace.budget_exhausted, false);
    errorFrom(await call(Buffer.from("garbage")), "QRS-001");
    // The first bytes of a PNG and nothing more: the engine itself refuses it.
    errorFrom(await call(white.subarray(0, 40)), "QRS-001");
    for (const encoded of ["%%invalid", "Zg==\n", "Zh==", "data:image/png;base64,AAAA"]) errorFrom(await session.client.callTool({ name: "scan_image", arguments: { imageBase64: encoded } }), "QRSMCP_BASE64");
    for (const options of [{ path: "/private/secret" }, { url: "https://example.com/image.png" }, { scorePreset: "design" }, { profile: "typo" }, { budgetMs: -1 }, { budgetMs: 60_001 }]) {
      const result = await call(fixture, options);
      assert.equal(result.isError, true, `unsupported input must reject: ${JSON.stringify(options)}`);
    }
    const wireFile = join(root, `${era}-wire.json`);
    writeFileSync(wireFile, JSON.stringify(session.wire, null, 2));
    receipts.push({ era, sdk: era === "modern" ? "@modelcontextprotocol/client@2.3.1" : "@modelcontextprotocol/sdk@1.32.1", protocol: era === "modern" ? "2026-07-28" : session.wire[0].message.params.protocolVersion, fullScore: 100, frameScore: null, defaultProfile: DEFAULT_PROFILE, defaultScore: 100, binaryRaw: "AP+Afw==", emptySuccess: true, mixedProfiles: ["fast", "frame", "full"], mixedExactPayloads: ["STOCK-4827", "https://qrc-ai.com/76xMa"], wireSha256: sha256(readFileSync(wireFile)) });
  } finally { await session.close(); }
}

// scan_file reads a local file by path, only inside the directories the operator allows.
const mixedIdentities = [
  { symbology: "code128", text: "STOCK-4827", raw: Buffer.from("STOCK-4827").toString("base64") },
  { symbology: "qr_code", text: "https://qrc-ai.com/76xMa", raw: Buffer.from("https://qrc-ai.com/76xMa").toString("base64") },
];
const refusals = { QRSMCP_PATH_DENIED: 0, QRSMCP_FILE: 0, QRSMCP_PATH: 0 };
for (const era of ["modern", "legacy"]) {
  const session = await connect(era, { QRSCAN_MCP_ALLOWED_DIRECTORIES: allowed });
  try {
    const tools = await session.client.listTools();
    assert.deepEqual(tools.tools.map(({ name }) => name), ["scan_file", "scan_image"]);
    assert.deepEqual(tools.tools[0].inputSchema.required, ["path"]);
    assert.match(tools.tools[0].inputSchema.properties.path.description, /absolute/);
    for (const tool of tools.tools) assertProfileField(tool);
    assert.deepEqual(tools.tools[1].inputSchema.properties.profile, tools.tools[0].inputSchema.properties.profile, "both tools share one profile field");
    const limits = JSON.parse((await session.client.readResource({ uri: "qrscan://limits" })).contents[0].text);
    assert.deepEqual(limits.allowedDirectories, [realpathSync(allowed)]);
    assert.match(limits.fileAccess, /scan_file/);
    assert.equal(limits.fileAccessMode, "operator");
    assert.equal(limits.defaultProfile, DEFAULT_PROFILE);
    const file = (path, options = {}) => session.client.callTool({ name: "scan_file", arguments: { path, ...options } });
    const refused = async (path, code) => { const error = errorFrom(await file(path), code); refusals[code] += 1; return JSON.stringify(error); };
    for (const profile of ["fast", "frame", "full"]) {
      const mixed = reportFrom(await file(join(allowed, "mixed.png"), { profile, budgetMs: 0 }));
      assert.deepEqual(mixed.detections.map(({ symbology, content }) => ({ symbology, text: content.text, raw: content.raw })).sort((a, b) => a.symbology.localeCompare(b.symbology)), mixedIdentities, `${era} ${profile} reads both exact identities from a file`);
      assert.deepEqual(untimed(mixed), untimed(await scan(mixedFixture, { profile, budgetMs: 0, maxDimension: 4096, maxPixels: 16_000_000 })), `${era} ${profile} returns the complete report of the file's bytes`);
      if (profile === "frame") assert.equal(mixed.score, null);
    }
    await cutScansSaySo(`${era} scan_file`, (options) => file(join(allowed, "mixed.png"), options));
    const fileByDefault = reportFrom(await file(join(allowed, "clean.png"), { budgetMs: 0 }));
    assert.equal(fileByDefault.score.value, 100, "scan_file without a profile scores, which frame never does");
    assert.deepEqual(untimed(fileByDefault), untimed(await fastUnbounded(fixture)), "scan_file without a profile runs the fast profile");
    assert.deepEqual(untimed(reportFrom(await file(join(allowed, "mixed.png"), { budgetMs: 0 }))), untimed(await fastUnbounded(mixedFixture)), "a mixed file without a profile gets the fast report");
    assert.equal(reportFrom(await file(join(allowed, "clean.png"), { profile: "full", budgetMs: 0 })).score.value, 100);
    assert.deepEqual(reportFrom(await file(join(allowed, "white.png"), { profile: "full", budgetMs: 0 })).detections, []);
    errorFrom(await file(join(allowed, "garbage.png")), "QRS-001");
    // Outside the allowed directory: one answer, whether the file exists or not.
    const denied = [];
    for (const path of [join(outside, "secret.png"), join(outside, "missing.png"), `${allowed}${sep}..${sep}outside${sep}secret.png`, join(root, "allowed-other", "secret.png"), allowed, root, join(root, "clean.png")]) denied.push(await refused(path, "QRSMCP_PATH_DENIED"));
    if (links) {
      // A link that stays inside is read; a link that leaves is refused like any outside path.
      assert.deepEqual(reportFrom(await file(join(allowed, "inner-link.png"))).detections.map(({ symbology }) => symbology).sort(), ["code128", "qr_code"]);
      assert.deepEqual(reportFrom(await file(join(root, "alias", "mixed.png"))).detections.map(({ symbology }) => symbology).sort(), ["code128", "qr_code"], "another spelling of an allowed directory is the same directory");
      for (const path of [join(allowed, "escape.png"), join(allowed, "escape-dir", "secret.png"), join(allowed, "escape-dir", "missing.png")]) denied.push(await refused(path, "QRSMCP_PATH_DENIED"));
      // A named pipe would block a plain read forever.
      await refused(join(allowed, "pipe.png"), "QRSMCP_FILE");
    }
    assert.equal(new Set(denied).size, 1, "a refused path does not tell whether it exists");
    for (const path of [join(allowed, "missing.png"), join(allowed, "folder"), join(allowed, "empty.png")]) await refused(path, "QRSMCP_FILE");
    for (const path of ["allowed/mixed.png", "mixed.png", `${join(allowed, "mixed.png")}\0`]) await refused(path, "QRSMCP_PATH");
    for (const args of [{}, { path: "" }, { path: "x".repeat(4097) }, { path: join(allowed, "mixed.png"), imageBase64: "AAAA" }, { path: join(allowed, "mixed.png"), url: "https://example.com/image.png" }, { path: join(allowed, "mixed.png"), profile: "typo" }]) {
      const result = await session.client.callTool({ name: "scan_file", arguments: args });
      assert.equal(result.isError, true, `unsupported scan_file input must reject: ${JSON.stringify(args).slice(0, 80)}`);
    }
  } finally { await session.close(); }
}

const fileBoundary = await connect("modern", { QRSCAN_MCP_ALLOWED_DIRECTORIES: [allowed, outside].join(delimiter), QRSCAN_MCP_MAX_INPUT_BYTES: String(white.length) });
try {
  const limits = JSON.parse((await fileBoundary.client.readResource({ uri: "qrscan://limits" })).contents[0].text);
  assert.deepEqual(limits.allowedDirectories, [realpathSync(allowed), realpathSync(outside)], "several directories are separated like PATH");
  const file = (path) => fileBoundary.client.callTool({ name: "scan_file", arguments: { path } });
  assert.deepEqual(reportFrom(await file(join(allowed, "white.png"))).detections, [], "a file at the exact byte ceiling is read");
  errorFrom(await file(join(allowed, "oversize.png")), "QRSMCP_INPUT_LIMIT");
  errorFrom(await file(join(outside, "secret.png")), "QRSMCP_INPUT_LIMIT");
} finally { await fileBoundary.close(); }

// Agents send their scans together. Two run, the others wait their turn, and every call gets its own answer.
const MAX_WAITING = 32;
const MIXED_TEXTS = ["STOCK-4827", "https://qrc-ai.com/76xMa"];
// Pictures whose scan lasts while other calls are sent, and while a full queue is judged.
writeFileSync(join(allowed, "slow.png"), manyBarcodes(24).png);
writeFileSync(join(allowed, "slowest.png"), manyBarcodes(96).png);
writeFileSync(join(allowed, "cut.png"), white.subarray(0, 40));
const slow = { path: join(allowed, "slow.png"), profile: "full", budgetMs: 0 };
const slowest = { ...slow, path: join(allowed, "slowest.png") };
const quick = (name) => ({ path: join(allowed, name), profile: "frame", budgetMs: 0 });
const scanFile = (session, args, options) => session.client.callTool({ name: "scan_file", arguments: args }, ...(session.legacy ? [undefined, options] : [options]));

for (const era of ["modern", "legacy"]) {
  const session = Object.assign(await connect(era, { QRSCAN_MCP_ALLOWED_DIRECTORIES: allowed }), { legacy: era === "legacy" });
  try {
    const limits = JSON.parse((await session.client.readResource({ uri: "qrscan://limits" })).contents[0].text);
    assert.equal(limits.concurrent, 2);
    assert.equal(limits.waiting, MAX_WAITING);
    const { results, order } = await together([slow, slow, quick("mixed.png"), quick("clean.png"), quick("white.png"), quick("clean.png")].map((args) => scanFile(session, args)));
    assert.deepEqual(results.slice(2).map(textsOf), [MIXED_TEXTS, [payload], [], [payload]], `${era}: six files sent together give six answers`);
    for (const result of results.slice(0, 2)) assert.ok(textsOf(result).length > 0, era);
    assert.ok(order[0] < 2, `${era}: a third scan starts only once one of the first two has ended: ${order}`);
  } finally { await session.close(); }
}

const oneByOne = await connect("modern", { QRSCAN_MCP_ALLOWED_DIRECTORIES: allowed, QRSCAN_MCP_MAX_CONCURRENT: "1" });
try {
  const names = ["mixed.png", "clean.png", "white.png", "mixed.png", "clean.png"];
  const inOrder = await together([slow, ...names.map(quick)].map((args) => scanFile(oneByOne, args)));
  assert.deepEqual(inOrder.order, [0, 1, 2, 3, 4, 5], "scans run in the order they came");
  assert.deepEqual(inOrder.results.slice(1).map(textsOf), [MIXED_TEXTS, [payload], [], MIXED_TEXTS, [payload]]);

  // A refused file gives its place back like a finished scan, and a refusal after a wait tells no more than before.
  const refusedFiles = [[join(allowed, "garbage.png"), "QRS-001"], [join(allowed, "cut.png"), "QRS-001"], [join(allowed, "missing.png"), "QRSMCP_FILE"], [join(outside, "secret.png"), "QRSMCP_PATH_DENIED"], [join(outside, "missing.png"), "QRSMCP_PATH_DENIED"]];
  const [first, ...rest] = (await together([slow, ...refusedFiles.map(([path]) => ({ path })), quick("clean.png")].map((args) => scanFile(oneByOne, args)))).results;
  assert.ok(textsOf(first).length > 0);
  assert.deepEqual(textsOf(rest.pop()), [payload], "a place comes back after every refusal");
  const answers = rest.map((result, index) => JSON.stringify(errorFrom(result, refusedFiles[index][1])));
  assert.equal(answers[3], answers[4], "a refused path that waited does not tell whether it exists");

  // A file is read when its turn comes, not when the call arrives: a call that waits holds no picture.
  const beforeLate = [scanFile(oneByOne, slow), scanFile(oneByOne, slow)];
  const late = scanFile(oneByOne, quick("late.png"));
  for (let round = 0; round < 3; round += 1) await oneByOne.client.listTools();
  writeFileSync(join(allowed, "late.png"), fixture);
  assert.deepEqual(textsOf(await late), [payload], "a file written while its call waits is read");
  await Promise.all(beforeLate);

  // The two tools share the queue.
  const both = await together([
    oneByOne.client.callTool({ name: "scan_image", arguments: { imageBase64: readFileSync(slow.path).toString("base64"), profile: "full", budgetMs: 0 } }),
    scanFile(oneByOne, quick("clean.png")),
  ]);
  assert.deepEqual(both.order, [0, 1], "a file waits for a scan of image bytes");
  assert.deepEqual(textsOf(both.results[1]), [payload]);

  // budgetMs counts the scan, not the wait: this call waits for longer than its budget and is still complete.
  const budgetMs = Math.ceil(reportFrom(await scanFile(oneByOne, slow)).trace.total_ms);
  const budgeted = (await together([slow, slow, slow, { ...quick("clean.png"), budgetMs }].map((args) => scanFile(oneByOne, args)))).results;
  const waited = budgeted.slice(0, 3).reduce((sum, result) => sum + result.structuredContent.trace.total_ms, 0);
  assert.ok(waited > budgetMs, `waited ${waited} ms with a budget of ${budgetMs} ms`);
  assert.deepEqual(textsOf(budgeted[3]), [payload]);
  assert.equal(budgeted[3].structuredContent.complete, true, "waiting does not use the budget");
} finally { await oneByOne.close(); }

// A full queue refuses one more call, and a cancelled call frees its own place and no other.
for (const era of ["modern", "legacy"]) {
  const session = Object.assign(await connect(era, { QRSCAN_MCP_ALLOWED_DIRECTORIES: allowed, QRSCAN_MCP_MAX_CONCURRENT: "1" }), { legacy: era === "legacy" });
  try {
    const sent = session.wire.length;
    const calls = Array.from({ length: 1 + MAX_WAITING }, () => {
      const controller = new AbortController();
      const answer = scanFile(session, slowest, { signal: controller.signal });
      return { controller, settled: answer.then((result) => ({ result }), (error) => ({ error })) };
    });
    const more = (path) => scanFile(session, { ...slowest, path });
    // One answer for every path, so a full queue does not tell which files exist.
    const refusals = await Promise.all([slowest.path, join(allowed, "missing.png"), join(outside, "secret.png"), join(outside, "missing.png")].map(more));
    assert.equal(new Set(refusals.map((result) => JSON.stringify(errorFrom(result, "QRSMCP_BUSY")))).size, 1);
    assert.match(errorFrom(refusals[0], "QRSMCP_BUSY").message, /^32 scans already wait for their turn\. Send this call again/);
    calls[5].controller.abort();
    const next = scanFile(session, quick("clean.png"));
    errorFrom(await more(slowest.path), "QRSMCP_BUSY");
    for (const { controller } of calls.slice(1)) controller.abort();
    const { order, results } = await together([calls[0].settled, next]);
    assert.ok(textsOf(results[0].result).length > 0, `${era}: the running scan is not interrupted`);
    assert.deepEqual(textsOf(results[1]), [payload], `${era}: a cancelled call leaves its place to the next one`);
    assert.deepEqual(order, [0, 1], era);
    for (const { settled } of calls.slice(1)) assert.ok((await settled).error, `${era}: a cancelled call has no result`);
    const wire = session.wire.slice(sent).map(({ direction, message }) => ({ direction, ...message }));
    const cancelled = wire.filter(({ direction, method }) => direction === "sent" && method === "notifications/cancelled").map(({ params }) => params.requestId);
    assert.equal(cancelled.length, MAX_WAITING, `${era}: the client told the server about every cancelled call`);
    assert.ok(!wire.some(({ direction, id, method }) => direction === "received" && method === undefined && cancelled.includes(id)), `${era}: no cancelled call was answered`);
  } finally { await session.close(); }
}

for (const [settings, image, code] of [
  [{ QRSCAN_MCP_MAX_INPUT_BYTES: "8" }, fixture, "QRSMCP_INPUT_LIMIT"],
  [{ QRSCAN_MCP_MAX_DIMENSION: "16" }, white, "QRS-002"],
  [{ QRSCAN_MCP_MAX_PIXELS: "100" }, white, "QRS-003"]
]) {
  const session = await connect("modern", settings);
  try { errorFrom(await session.client.callTool({ name: "scan_image", arguments: { imageBase64: image.toString("base64") } }), code); }
  finally { await session.close(); }
}

const byteBoundary = await connect("modern", { QRSCAN_MCP_MAX_INPUT_BYTES: String(white.length) });
try {
  const call = (bytes) => byteBoundary.client.callTool({ name: "scan_image", arguments: { imageBase64: bytes.toString("base64") } });
  assert.deepEqual(reportFrom(await call(white)).detections, [], "exact input-byte ceiling is accepted");
  errorFrom(await call(Buffer.concat([white, Buffer.of(0)])), "QRSMCP_INPUT_LIMIT");
} finally { await byteBoundary.close(); }

const limited = await connect("modern", { QRSCAN_MCP_MAX_CONCURRENT: "1" });
try {
  const call = (image, profile = "frame") => limited.client.callTool({ name: "scan_image", arguments: { imageBase64: image.toString("base64"), profile, budgetMs: 0 } });
  const { results, order } = await together([call(readFileSync(slow.path), "full"), call(white.subarray(0, 40)), call(mixedFixture), call(fixture)]);
  assert.deepEqual(order, [0, 1, 2, 3], "image bytes wait their turn too");
  errorFrom(results[1], "QRS-001");
  assert.deepEqual([results[2], results[3]].map(textsOf), [MIXED_TEXTS, [payload]], "a place comes back after an engine error");
} finally { await limited.close(); }

// Distinct factory instances must not multiply the process-wide native cap, nor the queue.
const { createScannerServer, limitsFromEnvironment } = await import(pathToFileURL(join(packageRoot, "src/server.mjs")));
const factorySessions = [];
try {
  for (const name of ["factory-one", "factory-two"]) {
    const [clientTransport, serverTransport] = InMemoryTransport.createLinkedPair();
    const server = createScannerServer(limitsFromEnvironment({ QRSCAN_MCP_MAX_CONCURRENT: "1" }));
    const client = new ModernClient({ name, version: "1.0.0" });
    await server.connect(serverTransport);
    await client.connect(clientTransport);
    factorySessions.push({ client, server, transport: clientTransport });
  }
  const slowBase64 = readFileSync(slowest.path).toString("base64");
  const call = (index, imageBase64, profile, options) => factorySessions[index].client.callTool({ name: "scan_image", arguments: { imageBase64, profile, budgetMs: 0 } }, options);
  const { results, order } = await together([call(0, slowBase64, "full"), call(1, fixture.toString("base64"), "frame"), call(0, mixedFixture.toString("base64"), "frame")]);
  assert.deepEqual(order, [0, 1, 2], "two servers in one process take turns");
  assert.deepEqual(results.slice(1).map(textsOf), [[payload], MIXED_TEXTS]);
  const controller = new AbortController();
  const waiting = Array.from({ length: 1 + MAX_WAITING }, (_, index) => call(index % 2, slowBase64, "full", { signal: controller.signal }).then(() => "answered", () => "cancelled"));
  for (const index of [0, 1]) errorFrom(await call(index, slowBase64, "full"), "QRSMCP_BUSY");
  controller.abort();
  assert.deepEqual(new Set(await Promise.all(waiting)), new Set(["cancelled"]));
  // A call and its cancellation can arrive together: such a call never enters the queue.
  const running = call(0, slowBase64, "full");
  for (let index = 0; index <= MAX_WAITING; index += 1) {
    const requestId = `cancelled-${index}`;
    factorySessions[1].transport.send({ jsonrpc: "2.0", id: requestId, method: "tools/call", params: { name: "scan_image", arguments: { imageBase64: slowBase64 } } });
    factorySessions[1].transport.send({ jsonrpc: "2.0", method: "notifications/cancelled", params: { requestId } });
  }
  assert.deepEqual(textsOf(await call(1, fixture.toString("base64"), "frame")), [payload], "the queue is empty again");
  assert.ok(textsOf(await running).length > 0);
} finally { for (const { client, server } of factorySessions) { await client.close(); await server.close(); } }

const loaded = Object.keys(require.cache).filter((file) => file.endsWith(".node"));
assert.equal(loaded.length, 1);
assert.ok(!relative(root, loaded[0]).startsWith(".."));
const receipt = { verdict: "PASS", adapter: "0.4.4", scanner: version(), node: process.version, os: process.platform, arch: process.arch, installedEntry: entry, fixtureSha256: sha256(fixture), loadedNative: { path: loaded[0], sha256: sha256(readFileSync(loaded[0])) }, sessions: receipts, scanFile: { eras: ["modern", "legacy"], defaultProfile: DEFAULT_PROFILE, mixedProfiles: ["fast", "frame", "full"], mixedExactPayloads: ["STOCK-4827", "https://qrc-ai.com/76xMa"], refusals, symbolicLinksAndPipeChecked: links }, inputByteCap: true, dimensionCap: true, pixelCap: true, concurrencyCap: true, concurrencyAcrossFactories: true, waitingCap: MAX_WAITING, cancelledWhileWaiting: true, realProductClients: "NOT VERIFIED" };
writeFileSync(join(root, "protocol-receipt.json"), JSON.stringify(receipt, null, 2));
console.log(JSON.stringify(receipt));
