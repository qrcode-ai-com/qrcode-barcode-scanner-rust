// SPDX-License-Identifier: MIT
// Which files scan_file reads when the operator sets nothing, and what it refuses. This file is
// copied outside the checkout, beside only installed dependencies, and speaks JSON-RPC lines by
// hand: a client that misbehaves is part of what it checks.
import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { closeSync, existsSync, ftruncateSync, mkdirSync, openSync, readFileSync, realpathSync, statSync, symlinkSync, writeFileSync, writeSync } from "node:fs";
import { createServer } from "node:net";
import { userInfo } from "node:os";
import { dirname, join, parse, relative, sep } from "node:path";
import { pathToFileURL } from "node:url";

const root = realpathSync.native(process.cwd());
const entry = join(realpathSync(join(root, "node_modules/@qrcode-ai-com/qrcode-barcode-scanner-mcp")), "src/cli.mjs");
// One small clean QR Code: this file judges which files are read, protocol-consumer.mjs what is read in them.
const picture = readFileSync(join(root, "clean.png"));
const posix = process.platform !== "win32";
const MIB = 1024 * 1024;

// A home folder of our own, so the rules about the home folder are judged on a known tree.
const home = join(root, "workspace", "people", "ada");
const project = join(home, "work", "labels");
const second = join(home, "work", "shelves");
const folders = {
  project, second,
  downloads: join(home, "Downloads"),
  cloned: join(home, "cloned"),
  hidden: join(home, ".config", "app"),
  library: join(home, "Library", "Caches", "app"),
  elsewhere: join(root, "workspace", "elsewhere"),
  repository: join(root, "workspace", "repository"),
  nested: join(root, "workspace", "repository", "packages", "one"),
};
for (const folder of Object.values(folders)) {
  mkdirSync(folder, { recursive: true });
  writeFileSync(join(folder, "label.png"), picture);
}
for (const folder of [home, dirname(home)]) writeFileSync(join(folder, "label.png"), picture);
for (const folder of [folders.cloned, folders.repository, folders.hidden]) mkdirSync(join(folder, ".git"));
writeFileSync(join(second, "only-here.png"), picture);
mkdirSync(join(home, ".ssh"));
writeFileSync(join(home, ".ssh", "label.png"), picture);

// Files a scan must refuse without reading them to the end.
const sparse = (path, size, head) => { const file = openSync(path, "w"); writeSync(file, head); ftruncateSync(file, size); closeSync(file); };
sparse(join(project, "huge.png"), 1024 * 1024 * MIB, picture.subarray(0, 64));
sparse(join(project, "one-over.png"), 8 * MIB + 1, picture.subarray(0, 64));
sparse(join(project, "large.log"), 8 * MIB, Buffer.from("not an image\n"));
const SECRET = "correct horse battery staple";
writeFileSync(join(project, "notes.txt"), `password: ${SECRET}\n`);
writeFileSync(join(project, "notes.png"), `password: ${SECRET}\n`);
writeFileSync(join(project, "photo.heic"), Buffer.concat([Buffer.from([0, 0, 0, 24]), Buffer.from("ftypheic\0\0\0\0mif1heic")]));
writeFileSync(join(project, "page.pdf"), "%PDF-1.7\n");
writeFileSync(join(project, "drawing.svg"), '<?xml version="1.0"?><svg xmlns="http://www.w3.org/2000/svg"/>');
writeFileSync(join(project, "cut.png"), picture.subarray(0, 200));
writeFileSync(join(home, "work", "outside.png"), picture);
let socket;
if (posix) {
  symlinkSync(join(home, "work", "outside.png"), join(project, "escape.png"));
  symlinkSync(join(home, "work"), join(project, "escape-folder"));
  // A project copied from elsewhere may hold links that lead nowhere on this computer.
  symlinkSync(join(home, "work", "absent.png"), join(project, "broken.png"));
  symlinkSync(join(home, "absent-folder"), join(project, "broken-folder"));
  symlinkSync("/dev/zero", join(project, "device.png"));
  symlinkSync(join(project, "label.png"), join(project, "inner.png"));
  symlinkSync(join(project, "loop.png"), join(project, "loop.png"));
  symlinkSync(parse(root).root, join(second, "to-root"));
  assert.equal(spawnSync("mkfifo", [join(project, "pipe.png")]).status, 0);
  socket = createServer();
  // A socket path is short on every system: reach it from its own folder.
  const before = process.cwd();
  process.chdir(project);
  await new Promise((accept, reject) => { socket.once("error", reject); socket.listen("socket.png", accept); });
  process.chdir(before);
}

/** One server and a client whose answer to roots/list is `roots`: undefined offers no roots. */
async function start({ cwd = project, env = {}, roots, era = "2025-11-25" } = {}) {
  const modern = era === "2026-07-28";
  const child = spawn(process.execPath, [entry], { cwd, env: { PATH: process.env.PATH, HOME: home, USERPROFILE: home, ...(process.env.SYSTEMROOT ? { SYSTEMROOT: process.env.SYSTEMROOT } : {}), ...env }, stdio: ["pipe", "pipe", "pipe"] });
  const pending = new Map();
  let buffer = "", stderr = "", next = 0, listed = 0;
  let answer = roots;
  const exited = new Promise((accept) => child.once("exit", (code) => accept(code)));
  child.stderr.on("data", (chunk) => { stderr += chunk; });
  child.stdin.on("error", () => {});
  const send = (message) => child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", ...message })}\n`);
  const capabilities = roots === undefined ? {} : { roots: { listChanged: true } };
  const envelope = { "io.modelcontextprotocol/protocolVersion": era, "io.modelcontextprotocol/clientInfo": { name: "workspace-consumer", version: "1.0.0" }, "io.modelcontextprotocol/clientCapabilities": capabilities };
  child.stdout.on("data", (chunk) => {
    buffer += chunk;
    for (let end = buffer.indexOf("\n"); end !== -1; end = buffer.indexOf("\n")) {
      const message = JSON.parse(buffer.slice(0, end));
      buffer = buffer.slice(end + 1);
      if (message.method === "roots/list") {
        listed += 1;
        if (answer === "silent") continue;
        send({ id: message.id, ...(Array.isArray(answer) ? { result: { roots: answer } } : { error: { code: -32603, message: "no roots today" } }) });
      } else if (message.id !== undefined) { pending.get(message.id)?.(message); pending.delete(message.id); }
    }
  });
  const exchange = (method, params = {}) => {
    const id = ++next;
    return new Promise((accept, reject) => {
      const timer = setTimeout(() => reject(new Error(`${method} got no answer; stderr: ${stderr}`)), 60_000);
      pending.set(id, (message) => { clearTimeout(timer); accept(message); });
      send({ id, method, params: modern ? { ...params, _meta: envelope } : params });
    });
  };
  /** The 2026-07-28 round trip: answer the embedded roots/list, then send the request again. */
  const request = async (method, params) => {
    let reply = await exchange(method, params);
    assert.equal(reply.error, undefined, JSON.stringify(reply.error));
    if (reply.result.resultType !== "input_required") return reply.result;
    const inputResponses = {};
    for (const [key, asked] of Object.entries(reply.result.inputRequests)) {
      assert.equal(asked.method, "roots/list");
      listed += 1;
      inputResponses[key] = Array.isArray(answer) ? { roots: answer } : { unexpected: true };
    }
    reply = await exchange(method, { ...params, inputResponses, ...(reply.result.requestState === undefined ? {} : { requestState: reply.result.requestState }) });
    assert.equal(reply.error, undefined, JSON.stringify(reply.error));
    assert.notEqual(reply.result.resultType, "input_required", "one round trip is enough");
    return reply.result;
  };
  if (!modern) {
    await request("initialize", { protocolVersion: era, capabilities, clientInfo: { name: "workspace-consumer", version: "1.0.0" } });
    send({ method: "notifications/initialized" });
  }
  return {
    get listed() { return listed; },
    set roots(value) { answer = value; },
    request,
    file: (path, options = {}) => request("tools/call", { name: "scan_file", arguments: { path, profile: "frame", budgetMs: 0, ...options } }),
    tools: async () => (await request("tools/list")).tools,
    limits: async () => JSON.parse((await request("resources/read", { uri: "qrscan://limits" })).contents[0].text),
    async close() { child.stdin.end(); assert.equal(await exited, 0, stderr); assert.equal(stderr, ""); },
  };
}

const PAYLOAD = "https://qrcode-ai.com/c/v5q";
function reads(result, why) {
  assert.equal(result.isError, false, `${why}: ${JSON.stringify(result.content)}`);
  assert.deepEqual(result.structuredContent.codes, [{ symbology: "qr_code", text: PAYLOAD, kind: "url" }], why);
}
function refuses(result, code, why) {
  assert.equal(result.isError, true, why);
  assert.equal(result.structuredContent, undefined, why);
  const text = result.content[0].text;
  const { error } = JSON.parse(text);
  assert.equal(error.code, code, `${why}: ${text}`);
  assert.ok(!text.includes(SECRET), `${why}: a refusal never quotes the file`);
  return text;
}
const uri = (path) => pathToFileURL(path).href;
const checks = [];
const check = async (name, settings, body) => {
  const session = await start(settings);
  try { await body(session); } finally { await session.close(); }
  checks.push(name);
};

// 1 · The working folder of a client that offers no roots, on both protocol eras.
for (const era of ["2025-11-25", "2026-07-28"]) {
  await check(`${era}: a project folder is read without any setting`, { era }, async (session) => {
    assert.deepEqual((await session.tools()).map(({ name }) => name), ["scan_file", "scan_image"]);
    const limits = await session.limits();
    assert.deepEqual(limits.allowedDirectories, [project]);
    assert.equal(limits.fileAccessMode, "workspace");
    reads(await session.file(join(project, "label.png")), "an absolute path");
    reads(await session.file("label.png"), "a path relative to the project");
    reads(await session.file(`.${sep}label.png`), "a dotted relative path");
    assert.equal(session.listed, 0, "a client without the roots capability is not asked");
  });
}

// 2 · Everything outside gets one answer, which never tells what exists there.
await check("traversal, links and outside paths are refused alike", {}, async (session) => {
  const outside = [join(home, "work", "outside.png"), join(home, "work", "missing.png"), join(home, "label.png"), `..${sep}outside.png`, `..${sep}missing.png`,
    `${project}${sep}..${sep}outside.png`, `${project}${sep}..${sep}..${sep}..${sep}..${sep}..${sep}etc${sep}passwd`, join(second, "label.png"), project, ".", "..", home, parse(root).root];
  if (posix) outside.push("escape.png", join("escape-folder", "outside.png"), join("escape-folder", "missing.png"), "broken.png", join("broken-folder", "label.png"), "loop.png", "device.png", "/dev/zero", "/etc/passwd", "/proc/self/environ");
  const answers = new Set();
  for (const path of outside) answers.add(refuses(await session.file(path), "QRSMCP_PATH_DENIED", path));
  assert.equal(answers.size, 1, "one answer for every path outside, existing or not");
  const [answer] = answers;
  assert.ok(!answer.includes("outside.png") && !answer.includes("passwd"), "a refusal does not repeat where a link leads");
  assert.deepEqual(JSON.parse(answer).error.allowedDirectories, [project], "a refusal says what can be read");
  if (posix) reads(await session.file("inner.png"), "a link that stays inside");
});

// 3 · What is inside but is not a readable image.
await check("a huge file, a non-image, a pipe, a socket and a folder are refused", {}, async (session) => {
  for (const name of ["huge.png", "one-over.png"]) refuses(await session.file(name), "QRSMCP_INPUT_LIMIT", name);
  for (const name of ["notes.txt", "notes.png", "large.log", "cut.png"]) refuses(await session.file(name), "QRS-001", name);
  for (const [name, says] of [["photo.heic", /HEIC/], ["page.pdf", /PDF/], ["drawing.svg", /SVG/]]) assert.match(refuses(await session.file(name), "QRS-001", name), says);
  mkdirSync(join(project, "folder.png"), { recursive: true });
  writeFileSync(join(project, "empty.png"), "");
  const names = ["folder.png", "empty.png", "missing.png", join("missing-folder", "missing.png")];
  if (posix) names.push("pipe.png", "socket.png");
  for (const name of names) refuses(await session.file(name), "QRSMCP_FILE", name);
  for (const path of ["label.png\0", "\0"]) refuses(await session.file(path), "QRSMCP_PATH", JSON.stringify(path));
  reads(await session.file("label.png"), "the server still serves after refusals");
});

// 4 · Which working folders count as a project.
const none = async (session, why) => {
  assert.deepEqual((await session.tools()).map(({ name }) => name), ["scan_file", "scan_image"], "the tool stays listed and explains itself");
  assert.deepEqual((await session.limits()).allowedDirectories, [], why);
  const answers = new Set();
  for (const path of ["label.png", join(home, "label.png"), join(home, "missing.png")]) answers.add(refuses(await session.file(path), "QRSMCP_NO_FOLDER", why));
  assert.equal(answers.size, 1);
  assert.match([...answers][0], /QRSCAN_MCP_ALLOWED_DIRECTORIES/, "the refusal names the setting that helps");
};
for (const [why, cwd] of [["the home folder", home], ["the folder of all homes", dirname(home)], ["the filesystem root", parse(root).root],
  ["a folder directly under home without a repository", folders.downloads], ["a hidden folder of home, even with a repository", folders.hidden],
  ["the system's Library folder", folders.library], ["a folder outside home without a repository", folders.elsewhere], ["the account's home folder when HOME names another", userInfo().homedir]]) {
  await check(`not a project: ${why}`, { cwd }, (session) => none(session, why));
}
for (const [why, cwd] of [["a repository directly under home", folders.cloned], ["a repository outside home", folders.repository], ["a folder inside a repository outside home", folders.nested]]) {
  await check(`a project: ${why}`, { cwd }, async (session) => {
    assert.deepEqual((await session.limits()).allowedDirectories, [cwd], "the folder itself, never its repository");
    reads(await session.file("label.png"), why);
    refuses(await session.file(join(dirname(cwd), "label.png")), "QRSMCP_PATH_DENIED", `${why}: its parent`);
  });
}

// 5 · Roots: a client that offers them decides, for each call.
for (const era of ["2025-11-25", "2026-07-28"]) {
  await check(`${era}: the client's roots replace the working folder`, { era, roots: [{ uri: uri(second), name: "shelves" }] }, async (session) => {
    assert.deepEqual((await session.limits()).allowedDirectories, [second]);
    reads(await session.file(join(second, "label.png")), "a file of the root");
    reads(await session.file("only-here.png"), "a path relative to the root");
    refuses(await session.file(join(project, "label.png")), "QRSMCP_PATH_DENIED", "the working folder is not a root");
    if (posix) refuses(await session.file(join("to-root", "etc", "passwd")), "QRSMCP_PATH_DENIED", "a link from a root to /");
    session.roots = [{ uri: uri(project) }, { uri: uri(second) }];
    reads(await session.file(join(project, "label.png")), "a root added since the last call");
    reads(await session.file("only-here.png"), "the first root that holds the relative path");
    session.roots = [];
    await none(session, "a client that shares no folder");
    assert.ok(session.listed >= 6, "roots are read again for each call");
  });
  await check(`${era}: a root that is /, a home folder or not a folder is ignored`, { era, roots: [{ uri: uri(parse(root).root) }] }, async (session) => {
    await none(session, "a root of /");
    for (const ignored of [uri(home), uri(dirname(home)), uri(userInfo().homedir), uri(join(project, "label.png")), uri(join(root, "absent")), "https://example.com/project", "file://remote.example/share", "not a uri", "", 7, null]) {
      session.roots = [{ uri: ignored }, ignored];
      await none(session, `a root of ${ignored}`);
    }
    if (posix) {
      session.roots = [{ uri: uri(join(second, "to-root")) }];
      await none(session, "a root that links to /");
    }
    session.roots = [{ uri: uri(home) }, { uri: "https://example.com/project" }, { uri: uri(project) }];
    assert.deepEqual((await session.limits()).allowedDirectories, [project], "the other roots still count");
  });
  await check(`${era}: a private or system folder is ignored, whichever path leads to it`, { era, roots: [{ uri: uri(join(home, ".ssh")) }] }, async (session) => {
    await none(session, "a root of ~/.ssh");
    const refused = [join(home, ".config"), folders.hidden, join(home, "Library"), folders.library, join(root, "workspace")];
    if (posix) refused.push("/etc", "/dev", "/usr", "/var");
    // macOS keeps the user's disk under a second path, where the home folder and its parents are too.
    const data = "/System/Volumes/Data";
    const twin = existsSync(data + home);
    if (process.platform === "darwin") refused.push("/System", "/System/Volumes", data, "/Library", "/Volumes", "/private");
    if (process.platform === "linux") refused.push(...["/mnt", "/media", "/home", "/run"].filter(existsSync));
    if (twin) refused.push(data + home, data + dirname(home), data + join(home, ".ssh"), data + folders.library);
    for (const folder of refused) {
      assert.ok(existsSync(folder), folder);
      session.roots = [{ uri: uri(folder) }];
      await none(session, `a root of ${folder}`);
    }
    for (const folder of [folders.downloads, folders.elsewhere, ...(twin ? [data + project] : [])]) {
      session.roots = [{ uri: uri(join(home, ".ssh")) }, { uri: uri(folder) }];
      assert.deepEqual((await session.limits()).allowedDirectories, [folder], "a folder the client shares counts beside a refused one");
      reads(await session.file("label.png"), folder);
    }
  });
  await check(`${era}: a client that fails to list its roots gets the working folder rule`, { era, roots: "error" }, async (session) => {
    reads(await session.file("label.png"), "the project the server started in");
  });
}
await check("a client that never answers roots/list does not block a scan for long", { roots: "silent" }, async (session) => {
  const before = Date.now();
  reads(await session.file("label.png"), "the project the server started in");
  reads(await session.file("label.png"), "a second scan");
  assert.equal(session.listed, 1, "a silent client is asked once");
  assert.ok(Date.now() - before < 50_000);
});
await check("at most sixteen roots are read", { roots: Array.from({ length: 40 }, (_, index) => { const folder = join(home, "work", `many-${index}`); mkdirSync(folder); return { uri: uri(folder) }; }) }, async (session) => {
  assert.equal((await session.limits()).allowedDirectories.length, 16);
});

// 6 · The operator's setting wins over both, as in 0.3.7: absolute paths in its folders only.
await check("QRSCAN_MCP_ALLOWED_DIRECTORIES replaces roots and the working folder", { env: { QRSCAN_MCP_ALLOWED_DIRECTORIES: second }, roots: [{ uri: uri(project) }] }, async (session) => {
  const limits = await session.limits();
  assert.deepEqual(limits.allowedDirectories, [second]);
  assert.equal(limits.fileAccessMode, "operator");
  reads(await session.file(join(second, "label.png")), "the operator's folder");
  refuses(await session.file(join(project, "label.png")), "QRSMCP_PATH_DENIED", "a root is not the operator's folder");
  refuses(await session.file("label.png"), "QRSMCP_PATH", "a relative path, as before");
  assert.equal(session.listed, 0, "the client's roots are not asked for");
});
// A disk that is mounted outside the home folder: Linux lists its mounts, and a runner has some that hold no repository.
const isMount = (path) => { try { return statSync(path).isDirectory() && statSync(path).dev !== statSync(dirname(path)).dev && !existsSync(join(path, ".git")); } catch { return false; } };
const mounted = process.platform !== "linux" ? undefined : readFileSync("/proc/mounts", "utf8").split("\n").map((line) => line.split(" ")[1] ?? "/")
  .find((path) => path !== "/" && !/^\/(etc|dev|proc|sys|boot)(\/|$)/.test(path) && !`${root}/`.startsWith(`${path}/`) && isMount(path));
if (mounted !== undefined) await check("the root of a mounted disk is ignored", { roots: [{ uri: uri(mounted) }] }, (session) => none(session, `a root of ${mounted}`));
await check("the operator may name a hidden folder", { env: { QRSCAN_MCP_ALLOWED_DIRECTORIES: join(home, ".ssh") } }, async (session) => {
  assert.deepEqual((await session.limits()).allowedDirectories, [join(home, ".ssh")]);
  reads(await session.file(join(home, ".ssh", "label.png")), "a folder named in the setting");
});
if (posix) await check("a device inside an allowed folder is never opened", { env: { QRSCAN_MCP_ALLOWED_DIRECTORIES: "/dev" } }, async (session) => {
  refuses(await session.file("/dev/zero"), "QRSMCP_FILE", "/dev/zero");
});

// 7 · Off, and settings that contradict each other.
for (const era of ["2025-11-25", "2026-07-28"]) await check(`${era}: QRSCAN_MCP_FILE_ACCESS=off is the bytes-only server`, { era, env: { QRSCAN_MCP_FILE_ACCESS: "off" }, roots: [{ uri: uri(project) }] }, async (session) => {
  assert.deepEqual((await session.tools()).map(({ name }) => name), ["scan_image"]);
  const limits = await session.limits();
  assert.deepEqual(limits.allowedDirectories, []);
  assert.equal(limits.fileAccess, "no client paths");
  assert.equal(limits.fileAccessMode, "off");
  assert.equal(session.listed, 0);
  reads(await session.request("tools/call", { name: "scan_image", arguments: { imageBase64: picture.toString("base64"), profile: "frame", budgetMs: 0 } }), "bytes are still scanned");
});
// A client that installs from the MCP Registry writes an empty string for a variable left blank.
const blank = (...names) => Object.fromEntries(names.map((name) => [`QRSCAN_MCP_${name}`, ""]));
await check("an empty limit or file access setting is no setting", { env: blank("FILE_ACCESS", "MAX_INPUT_BYTES", "MAX_DIMENSION", "MAX_PIXELS", "MAX_CONCURRENT") }, async (session) => {
  assert.deepEqual((await session.limits()).allowedDirectories, [project]);
  reads(await session.file("label.png"), "the project folder");
});
// An empty list stopped 0.3.7. It names no folder, so it does not open the project on its own.
for (const env of [blank("ALLOWED_DIRECTORIES"), blank("ALLOWED_DIRECTORIES", "FILE_ACCESS"), { ...blank("ALLOWED_DIRECTORIES"), QRSCAN_MCP_FILE_ACCESS: "off" }]) {
  await check(`an empty list of folders reads no file: ${JSON.stringify(env)}`, { env, roots: [{ uri: uri(project) }] }, async (session) => {
    assert.deepEqual((await session.tools()).map(({ name }) => name), ["scan_image"]);
    assert.equal((await session.limits()).fileAccessMode, "off");
    assert.equal(session.listed, 0);
  });
}
await check("an empty list of folders beside FILE_ACCESS=workspace, as the MCP Registry entry installs it", { env: { ...blank("ALLOWED_DIRECTORIES"), QRSCAN_MCP_FILE_ACCESS: "workspace" } }, async (session) => {
  assert.deepEqual((await session.limits()).allowedDirectories, [project]);
  reads(await session.file("label.png"), "the project folder");
});
await check("QRSCAN_MCP_FILE_ACCESS=workspace does not widen the operator's folders", { env: { QRSCAN_MCP_FILE_ACCESS: "workspace", QRSCAN_MCP_ALLOWED_DIRECTORIES: second } }, async (session) => {
  assert.deepEqual((await session.limits()).allowedDirectories, [second]);
  refuses(await session.file(join(project, "label.png")), "QRSMCP_PATH_DENIED", "the project folder");
});
for (const env of [{ QRSCAN_MCP_FILE_ACCESS: "on" }, { QRSCAN_MCP_FILE_ACCESS: "OFF" }, { QRSCAN_MCP_FILE_ACCESS: "off", QRSCAN_MCP_ALLOWED_DIRECTORIES: project }]) {
  const refused = spawnSync(process.execPath, [entry], { cwd: project, env: { PATH: process.env.PATH, HOME: home, ...env }, input: "", encoding: "utf8", timeout: 20_000 });
  assert.equal(refused.status, 1, JSON.stringify(env));
  assert.equal(refused.stdout, "");
  assert.match(refused.stderr, /^qrscan-mcp: QRSCAN_MCP_FILE_ACCESS /, JSON.stringify(env));
}
checks.push("contradictory or unknown file access settings stop the server");

socket?.close();
const receipt = { verdict: "PASS", node: process.version, os: process.platform, folders: Object.keys(folders).map((name) => relative(root, folders[name])), checks };
writeFileSync(join(root, "workspace-receipt.json"), JSON.stringify(receipt, null, 2));
console.log(JSON.stringify(receipt));
