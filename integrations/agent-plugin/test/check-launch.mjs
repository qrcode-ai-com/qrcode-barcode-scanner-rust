// SPDX-License-Identifier: MIT
// Start what a staged plugin tree tells each client to start, and scan the mixed test image.
//
//   node check-launch.mjs STAGE OUT [--public]
//
// The launches of the stage name one exact version of the MCP server. When npm has that version,
// npx downloads it from npm, as a user's first start does. When npm does not have it yet, the
// launches run against rehearsal-registry.mjs, which serves the packed source of integrations/mcp
// under that version and sends every other request to npm; the receipts then say "rehearsal".
// --public refuses the rehearsal: run it that way before the plugin repository is released. The
// expected engine is the one that version depends on. The skill helper runs on the engine its
// staged SKILL.md pins, which can be another version.
//
// For every client configuration (launches.mjs) it starts the server with that exact command,
// through distribution/acceptance/drivers/mcp-server.mjs, and lets the destination-acceptance
// contract judge the three profiles. The server also runs through `scan_file` twice: in an open
// project with no setting, and with an allowed directory. The skill's helper runs from both of its
// copies against the engine installed the way SKILL.md says. Last, the npx copy and the engine
// runtime are removed and every receipt must close as PASS. HOME is a new, empty folder under OUT.
// Receipts land in OUT/receipts. Exit 0 when all pass, 1 otherwise.
import { spawn, spawnSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { copyFile, mkdir, readFile, rm, writeFile } from 'node:fs/promises';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { launches } from './launches.mjs';

const ENGINE = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const DRIVER = join(ENGINE, 'distribution/acceptance/drivers/mcp-server.mjs');
const ACCEPTANCE = join(ENGINE, 'scripts/destination-acceptance.py');
const NAME = 'qrcode-barcode-scanner';

const args = process.argv.slice(2);
const at = args.indexOf('--public');
const publicOnly = at !== -1 && args.splice(at, 1).length === 1;
if (args.length !== 2) {
  console.error('usage: node check-launch.mjs STAGE OUT [--public]');
  process.exit(2);
}
const stage = resolve(args[0]);
const out = resolve(args[1]);
if (existsSync(out)) {
  console.error(`check-launch: ${out} exists; give a new folder`);
  process.exit(2);
}
const home = join(out, 'home');
const work = join(out, 'work');
const receipts = join(out, 'receipts');
for (const folder of [home, work, receipts]) await mkdir(folder, { recursive: true });
const env = { ...process.env, HOME: home, npm_config_cache: join(home, '.npm') };
for (const key of Object.keys(env)) if (key.startsWith('QRSCAN_MCP_')) delete env[key];

function run(command, argv, options = {}) {
  const result = spawnSync(command, argv, { cwd: work, env, encoding: 'utf8', maxBuffer: 64 << 20, ...options });
  if (result.error) throw result.error;
  return result;
}
const slug = (text) => text.replace(/^\./, 'dot-').replace(/[^A-Za-z0-9.]+/g, '-').replace(/^-|-$/g, '');
const shell = (argv) => argv.map((part) => (/^[\w@%+=:,./-]+$/.test(part) ? part : `'${part.replaceAll("'", "'\\''")}'`)).join(' ');

const image = run('python3', [ACCEPTANCE, 'stage', join(out, 'input')]).stdout.trim();
if (!existsSync(image)) throw new Error(`the fixture was not staged: ${image}`);
// The adapter the client configurations start (check-manifests.mjs holds them all to one launch).
const found = await launches(stage);
const pinned = found['mcp.json'].at(-1);
const adapter = { name: pinned.slice(0, pinned.lastIndexOf('@')), version: pinned.slice(pinned.lastIndexOf('@') + 1) };
const released = await onNpm(adapter);
if (publicOnly && !released) throw new Error(`${pinned} is not on npm: publish the adapter before the plugin`);
const source = JSON.parse(await readFile(join(ENGINE, 'integrations/mcp/package.json'), 'utf8'));
if (!released && (source.name !== adapter.name || source.version !== adapter.version)) {
  throw new Error(`${pinned} is neither on npm nor the source ${source.name}@${source.version}`);
}
const version = (released ?? source).dependencies['@qrcode-ai-com/qrcode-barcode-scanner'];
const registry = released ? undefined : await rehearse();
if (registry) env.npm_config_registry = registry.url;
const suffix = released ? '' : ' · rehearsal, not on npm yet';
console.log(`${pinned} on engine ${version}, ${released ? 'from npm' : 'rehearsed from integrations/mcp'}`);

// The published manifest of one version, or undefined when npm answers 404.
async function onNpm({ name, version }) {
  for (let attempt = 1; ; attempt += 1) {
    const answer = await fetch(`https://registry.npmjs.org/${name.replace('/', '%2f')}/${version}`, { signal: AbortSignal.timeout(30000) }).catch((error) => error);
    if (answer.status === 200) return answer.json();
    if (answer.status === 404) return undefined;
    if (attempt === 3) throw new Error(`npm did not say whether ${name}@${version} exists: ${answer.status ?? answer.message}`);
    await new Promise((done) => setTimeout(done, 2000 * attempt));
  }
}
async function rehearse() {
  const child = spawn('node', [join(ENGINE, 'integrations/agent-plugin/test/rehearsal-registry.mjs'), join(ENGINE, 'integrations/mcp'), join(out, 'registry')],
    { stdio: ['ignore', 'pipe', 'inherit'] });
  process.once('exit', () => child.kill());
  const url = await new Promise((done, fail) => {
    child.stdout.once('data', (chunk) => done(String(chunk).trim()));
    child.once('exit', (code) => fail(new Error(`the rehearsal registry ended with ${code}`)));
  });
  child.unref();
  return { child, url };
}
// The skill helper's own version and engine, from the copy the stage holds.
const front = /^---\n([\s\S]*?)\n---\n/.exec(await readFile(join(stage, 'skills', NAME, 'SKILL.md'), 'utf8'))?.[1] ?? '';
const skillVersion = /^ {2}version: "(\d+\.\d+\.\d+)"$/m.exec(front)?.[1];
const skillEngine = /^ {2}engine: "@qrcode-ai-com\/qrcode-barcode-scanner@(\d+\.\d+\.\d+)"$/m.exec(front)?.[1];
if (!skillVersion || !skillEngine) throw new Error('the staged SKILL.md names no exact version or engine');
const results = [];

async function judge(id, kind, producedBy, reports, extra, engineVersion = version) {
  const receipt = join(receipts, `${slug(id)}.json`);
  const judged = run('python3', [ACCEPTANCE, 'reports', '--kind', kind, '--produced-by', producedBy,
    '--fast', join(reports, 'fast.json'), '--frame', join(reports, 'frame.json'), '--full', join(reports, 'full.json'),
    '--destination', `Agent plugin · ${id}${kind === 'server' ? suffix : ''}`, '--version', engineVersion, ...extra, '--receipt', receipt]);
  results.push({ id, receipt, judged: judged.status === 0, note: judged.stderr.trim() || judged.stdout.trim() });
}

// 1. Every client configuration, with the command it holds, through scan_image.
const names = [...Object.keys(found), 'scan-file-project', 'scan-file-folder', 'skill helper', 'skill helper · Junie copy'].map(slug);
if (new Set(names).size !== names.length) throw new Error(`two routes would share a receipt name: ${names.join(', ')}`);
for (const [id, argv] of Object.entries(found)) {
  const reports = join(out, 'reports', slug(id));
  const began = Date.now();
  const started = run('node', [DRIVER, image, reports, '--', ...argv]);
  process.stdout.write(`${id} · ${((Date.now() - began) / 1000).toFixed(1)} s with three scans\n${started.stdout}`);
  if (started.status !== 0) {
    results.push({ id, judged: false, note: started.stderr.trim().split('\n').slice(0, 6).join(' | ') });
    continue;
  }
  const server = JSON.parse(await readFile(join(reports, 'server.json'), 'utf8'));
  if (server.serverInfo?.version !== adapter.version || !server.tools.includes('scan_image') || !server.tools.includes('scan_file')) {
    results.push({ id, judged: false, note: `server ${JSON.stringify(server.serverInfo)} listed ${server.tools.join(', ')}` });
    continue;
  }
  await writeFile(join(receipts, `server-${slug(id)}.json`), JSON.stringify(server, null, 2));
  await judge(id, 'server', `node mcp-server.mjs -- ${shell(argv)}`, reports,
    ['--identifier', pinned, '--url', `https://www.npmjs.com/package/${adapter.name}/v/${adapter.version}`, '--install', shell(argv)]);
}

// 2. The same server through scan_file: in an open project with no setting, then in a folder that
//    is no project, with that folder allowed.
const project = join(work, 'project');
await mkdir(join(project, '.git'), { recursive: true });
const inside = join(project, 'mixed-code128-qr.png');
await copyFile(image, inside);
const fileRoutes = {
  'scan-file-project': { id: 'mcp.json · scan_file in the open project', file: inside, cwd: project, setting: {} },
  'scan-file-folder': { id: 'mcp.json · scan_file in an allowed directory', file: image, cwd: work, setting: { QRSCAN_MCP_ALLOWED_DIRECTORIES: dirname(image) } },
};
for (const [folder, { id, file, cwd, setting }] of Object.entries(fileRoutes)) {
  const reports = join(out, 'reports', folder);
  const started = run('node', [DRIVER, file, reports, '--tool', 'scan_file', '--', ...found['mcp.json']], { cwd, env: { ...env, ...setting } });
  process.stdout.write(`${id}\n${started.stdout}`);
  if (started.status === 0) {
    const words = Object.entries(setting).map(([key, value]) => `${key}=${value} `).join('');
    await judge(id, 'server', `${words}node mcp-server.mjs --tool scan_file -- ${shell(found['mcp.json'])}`,
      reports, ['--identifier', pinned, '--url', `https://www.npmjs.com/package/${adapter.name}/v/${adapter.version}`, '--install', shell(found['mcp.json'])]);
  } else {
    results.push({ id, judged: false, note: started.stderr.trim().split('\n').slice(0, 6).join(' | ') });
  }
}

// 3. The skill's helper, from both copies, with the engine installed as SKILL.md says.
const runtime = join(work, '.qrcode-barcode-scanner-runtime');
const engine = `@qrcode-ai-com/qrcode-barcode-scanner@${skillEngine}`;
const install = ['install', '--prefix', runtime, '--ignore-scripts', '--no-audit', '--no-fund', '--save-exact', engine];
const installed = run('npm', install);
if (installed.status !== 0) throw new Error(`npm ${install.join(' ')} failed: ${installed.stderr.slice(-800)}`);
const helpers = { 'skill helper': join(stage, 'skills', NAME), 'skill helper · Junie copy': join(stage, 'junie', NAME, 'skills', NAME) };
for (const [id, folder] of Object.entries(helpers)) {
  const reports = join(out, 'reports', slug(id));
  await mkdir(reports, { recursive: true });
  let ok = true;
  for (const profile of ['fast', 'frame', 'full']) {
    const scanned = run('node', [join(folder, 'scripts/scan.mjs'), '--engine-root', runtime, '--profile', profile, '--budget-ms', '0', '--', image]);
    await writeFile(join(reports, `${profile}.json`), scanned.stdout);
    if (scanned.status !== 0) { ok = false; results.push({ id, judged: false, note: `${profile}: exit ${scanned.status} ${scanned.stderr.slice(0, 300)}` }); break; }
  }
  if (ok) {
    await judge(id, 'package', `node scan.mjs --engine-root .qrcode-barcode-scanner-runtime --profile PROFILE --budget-ms 0 -- IMAGE`, reports,
      ['--identifier', `${NAME} skill ${skillVersion}`, '--url', 'https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin', '--install', `npm ${install.join(' ')}`],
      skillEngine);
  }
}

// 4. Removal: the copy npx kept, then the engine runtime. Each receipt records its own route's end.
await rm(join(home, '.npm', '_npx'), { recursive: true, force: true });
await rm(runtime, { recursive: true, force: true });
for (const result of results.filter((row) => row.judged)) {
  const helper = result.id.startsWith('skill helper');
  const gone = helper
    ? `node ${join(helpers[result.id], 'scripts/scan.mjs')} --engine-root ${runtime} --profile fast -- ${image}`
    : `sh -c 'npx --no ${pinned} < /dev/null'`;
  const removed = run('python3', [ACCEPTANCE, 'removed', '--gone', gone, '--uninstall', helper ? 'rm -r .qrcode-barcode-scanner-runtime' : 'rm -r ~/.npm/_npx',
    '--receipt', result.receipt]);
  const checked = run('python3', [ACCEPTANCE, 'check', result.receipt]);
  result.pass = removed.status === 0 && checked.status === 0;
  result.note = (removed.stderr + checked.stderr + checked.stdout).trim().split('\n').slice(-1)[0];
}

let failures = 0;
for (const result of results) {
  const pass = result.judged && result.pass;
  if (!pass) failures += 1;
  console.log(`${pass ? 'PASS' : 'FAIL'}  ${result.id}${result.note ? ` · ${result.note}` : ''}`);
}
console.log(`${results.length - failures}/${results.length} routes pass; receipts in ${receipts}`);
registry?.child.kill();
process.exit(failures ? 1 : 0);
