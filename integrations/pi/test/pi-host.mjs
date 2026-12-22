// SPDX-License-Identifier: MIT
// Installs the packed package in a real Pi, the way its README says, and reads both codes of the
// sample in one Pi session. The model is a stand-in on this machine: it answers each request with
// the next line of SCRIPT, so the run needs no account, spends nothing and always takes the same path.
//
//   node pi-host.mjs --archive /abs/file.tgz --out DIR    before publication: a registry on this
//                                                         machine serves the archive, npm the rest
//   node pi-host.mjs --version X.Y.Z --out DIR            after publication: npm serves everything
//   --pi /abs/cli.js    use a Pi that is already installed, at the version PI names
import assert from "node:assert/strict";
import { execFile, execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs, promisify } from "node:util";

const NAME = "@qrcode-ai-com/pi-qrcode-barcode-scanner";
const PI = "@earendil-works/pi-coding-agent@1.11.0";
const TOOL = "mcp__qrscan__scan_file";
const SCRIPT = [
  { tool: TOOL, arguments: { path: "label.png", profile: "full", budgetMs: 0 } }, // no time limit, for a busy machine
  { tool: TOOL, arguments: { path: "../outside.png" } },
  { text: "done" },
];

const { values: options } = parseArgs({ options: { archive: { type: "string" }, version: { type: "string" }, out: { type: "string" }, pi: { type: "string" } } });
assert.ok(options.out && Boolean(options.archive) !== Boolean(options.version), "Supply --out and either --archive or --version");
const sample = resolve(dirname(fileURLToPath(import.meta.url)), "../../../fixtures/symbology/mixed-code128-qr.png");
const work = mkdtempSync(join(tmpdir(), "qrscan-pi-host-"));
const project = join(work, "project");
const agent = join(work, "agent");
for (const folder of [project, agent, join(work, "home"), options.out]) mkdirSync(folder, { recursive: true });
copyFileSync(sample, join(project, "label.png"));
copyFileSync(sample, join(work, "outside.png"));

const servers = [];
async function listen(answer) {
  const server = createServer((request, response) => {
    Promise.resolve(answer(request, response)).catch((error) => response.writeHead(500).end(String(error)));
  });
  await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
  servers.push(server);
  return `http://127.0.0.1:${server.address().port}`;
}

const json = (response, value) => response.writeHead(200, { "content-type": "application/json" }).end(JSON.stringify(value));

/** A registry that holds the archive and sends every other request to npm. */
async function registryWith(archive) {
  const bytes = readFileSync(archive);
  const manifest = JSON.parse(execFileSync("tar", ["-xzOf", archive, "package/package.json"], { encoding: "utf8" }));
  assert.equal(manifest.name, NAME);
  const address = await listen((request, response) => {
    const path = decodeURIComponent(request.url);
    if (path === `/${NAME}`) {
      const dist = { tarball: `${address}/archive.tgz`, integrity: `sha512-${createHash("sha512").update(bytes).digest("base64")}` };
      return json(response, { name: NAME, "dist-tags": { latest: manifest.version }, versions: { [manifest.version]: { ...manifest, dist } } });
    }
    if (path === "/archive.tgz") return response.writeHead(200).end(bytes);
    return response.writeHead(302, { location: `https://registry.npmjs.org${request.url}` }).end();
  });
  return { address, version: manifest.version };
}

/** The model: it keeps what Pi sends and plays SCRIPT, one step for each request. */
const requests = [];
const model = await listen(async (request, response) => {
  let body = "";
  for await (const part of request) body += part;
  const step = SCRIPT[requests.push(JSON.parse(body)) - 1];
  assert.ok(step, "Pi sent more requests than the script holds");
  const delta = step.tool
    ? { tool_calls: [{ index: 0, id: `call_${requests.length}`, type: "function", function: { name: step.tool, arguments: JSON.stringify(step.arguments) } }] }
    : { content: step.text };
  response.writeHead(200, { "content-type": "text/event-stream" });
  for (const choice of [{ delta: { role: "assistant", ...delta } }, { delta: {}, finish_reason: step.tool ? "tool_calls" : "stop" }]) {
    response.write(`data: ${JSON.stringify({ id: "stand-in", object: "chat.completion.chunk", model: "stand-in", choices: [{ index: 0, ...choice }] })}\n\n`);
  }
  response.end("data: [DONE]\n\n");
});

const run = async (command, args, cwd) => {
  const running = promisify(execFile)(command, args, { cwd, env, maxBuffer: 64 * 1024 * 1024, timeout: 240_000 });
  running.child.stdin.end(); // Pi adds what it reads there to the request, and waits for its end
  const { stdout } = await running.catch((error) => assert.fail(`${command} ${args.join(" ")}: ${error.message}\n${error.stderr}`));
  return stdout;
};

let env;
try {
  const local = options.archive ? await registryWith(resolve(options.archive)) : { address: "https://registry.npmjs.org", version: options.version };
  // Only what a program needs to start: no key, token or setting of the machine reaches Pi or npm.
  env = {
    PATH: process.env.PATH,
    HOME: join(work, "home"),
    TMPDIR: tmpdir(),
    PI_CODING_AGENT_DIR: agent,
    PI_OFFLINE: "1",
    npm_config_registry: local.address,
    npm_config_cache: join(work, "npm-cache"),
    npm_config_audit: "false",
    npm_config_fund: "false",
  };
  if (!options.pi) await run("npm", ["install", "--prefix", join(work, "host"), "--ignore-scripts", "--save-exact", PI], work);
  const pi = options.pi ?? join(work, "host/node_modules/@earendil-works/pi-coding-agent/dist/bundle/cli.js");
  assert.equal((await run("node", [pi, "--version"], project)).trim(), PI.split("@").at(-1));
  writeFileSync(join(agent, "models.json"), JSON.stringify({
    providers: { "stand-in": { baseUrl: `${model}/v1`, apiKey: "none", api: "openai-completions", models: [{ id: "stand-in" }] } },
  }));

  await run("node", [pi, "install", `npm:${NAME}@${local.version}`], project);
  const listed = await run("node", [pi, "list"], project);
  assert.ok(listed.includes(`npm:${NAME}@${local.version}`), listed);
  const events = await run("node", [pi, "--provider", "stand-in", "--model", "stand-in", "--mode", "json", "--print", "Read the codes in label.png."], project);

  const text = (content) => typeof content === "string" ? content : (content ?? []).map((part) => part.text ?? "").join("");
  const system = requests[0].messages.filter(({ role }) => role !== "user").map(({ content }) => text(content)).join("\n");
  const tools = requests[0].tools.map((tool) => tool.function.name);
  const results = requests.at(-1).messages.filter(({ role }) => role === "tool").map(({ content }) => text(content));
  writeFileSync(join(options.out, "session.jsonl"), events);
  writeFileSync(join(options.out, "first-request.json"), JSON.stringify(requests[0], null, 2));
  writeFileSync(join(options.out, "results.json"), JSON.stringify(results, null, 2));

  assert.ok(tools.includes(TOOL), `Pi declares ${TOOL} to the model, among ${tools}`);
  assert.match(system, /<name>qrcode-barcode-scanner<\/name>/, "Pi lists the skill");
  assert.equal(requests.length, SCRIPT.length);
  const { codes, complete } = JSON.parse(results[0]);
  assert.deepEqual(codes.map(({ symbology, text: value }) => [symbology, value]).sort(), [["code128", "STOCK-4827"], ["qr_code", "https://qrc-ai.com/76xMa"]]);
  assert.equal(complete, true);
  assert.ok(!results[1].includes("STOCK-4827"), "A picture outside the project folder stays unread");

  const lock = JSON.parse(readFileSync(join(agent, "npm/package-lock.json")));
  const entry = lock.packages[`node_modules/${NAME}`];
  const receipt = { outcome: "PASS", package: NAME, version: entry.version, integrity: entry.integrity, installSource: options.archive ? "archive" : "registry", pi: PI, node: process.version, tools: tools.filter((name) => name.startsWith("mcp__")), refusal: results[1] };
  writeFileSync(join(options.out, "pi-host.json"), `${JSON.stringify(receipt, null, 2)}\n`);
  console.log(JSON.stringify(receipt, null, 2));
} finally {
  for (const server of servers) server.close();
  rmSync(work, { recursive: true, force: true });
}
