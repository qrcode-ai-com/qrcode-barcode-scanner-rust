// SPDX-License-Identifier: MIT
// Check a staged plugin tree without starting anything: each manifest against its published JSON
// schema where one exists, one name, version and repository across every client file, the same
// reviewed MCP launch in every client configuration and install link, the paths the manifests
// name, the skill copies, and the OpenCode and Pi entry points run against stand-in hosts.
//
//   node check-manifests.mjs STAGE --tools DIR [--schemas DIR]
//
// STAGE is the output of `scripts/stage-agent-plugin-satellite.py stage`. DIR under --tools holds
// node_modules with ajv and ajv-formats (development dependencies only). Schemas are fetched from
// their published URLs; --schemas keeps a copy there and reads it back on the next run. Exit 0
// when every check passes, 1 when one fails, 2 for usage.
import { createHash } from 'node:crypto';
import { existsSync, statSync } from 'node:fs';
import { mkdir, readFile, readdir, writeFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { launches, readmeEntries, SERVER } from './launches.mjs';

const ENGINE = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const NAME = 'qrcode-barcode-scanner';
const MARKETPLACE = 'qrcode-ai-com';
const SATELLITE = 'https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin';
const HOMEPAGE = 'https://qrcode-ai.com/en-US/qr-code-scanner/mcp';
const SCHEMAS = {
  'plugin.json': 'https://agent-plugins.org/schemas/1.0.0/plugin.schema.json',
  'mcp.json': 'https://agent-plugins.org/schemas/1.0.0/mcp.schema.json',
  'hermes/plugin.json': 'https://agent-plugins.org/schemas/1.0.0/plugin.schema.json',
  '.claude-plugin/plugin.json': 'https://json.schemastore.org/claude-code-plugin-manifest.json',
  '.claude-plugin/marketplace.json': 'https://json.schemastore.org/claude-code-marketplace.json',
  'claude-directory/.claude-plugin/plugin.json': 'https://json.schemastore.org/claude-code-plugin-manifest.json',
  '.antigravity-plugin/plugin.json': 'https://antigravity.google/schemas/v1/plugin.json',
};
const OPENCODE_SCHEMA = 'https://opencode.ai/config.json';
// Amp publishes the schema of its settings file; the README's Amp entry is checked against it.
const AMP_SCHEMA = 'https://ampcode.com/cli-settings.schema.json';

const args = process.argv.slice(2);
const option = (flag) => { const at = args.indexOf(flag); return at === -1 ? undefined : args.splice(at, 2)[1]; };
const tools = option('--tools');
const cache = option('--schemas');
const [stage] = args;
if (!stage || !tools || args.length !== 1) {
  console.error('usage: node check-manifests.mjs STAGE --tools DIR [--schemas DIR]');
  process.exit(2);
}
const require = createRequire(join(resolve(tools), 'noop.js'));
const Ajv7 = require('ajv').default;
const Ajv2020 = require('ajv/dist/2020').default;
const formats = require('ajv-formats').default;

let failed = 0;
async function check(name, run) {
  try {
    const note = await run();
    console.log(`ok    ${name}${note ? ` · ${note}` : ''}`);
  } catch (error) {
    failed += 1;
    console.log(`FAIL  ${name} · ${error.message}`);
  }
}
const expect = (condition, message) => { if (!condition) throw new Error(message); };
const read = (path) => readFile(join(stage, path), 'utf8');
const json = async (path) => JSON.parse(await read(path));
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);

// A published schema, fetched once per run (three tries: a schema host can be slow to answer).
const fetched = new Map();
async function schema(url) {
  const file = cache && join(cache, url.replace(/^https:\/\//, '').replaceAll('/', '_'));
  let text = fetched.get(url);
  if (text === undefined && file && existsSync(file)) text = await readFile(file, 'utf8');
  for (let attempt = 1; text === undefined; attempt += 1) {
    try {
      const answer = await fetch(url, { redirect: 'follow', signal: AbortSignal.timeout(30000) });
      expect(answer.ok, `${url} answered ${answer.status}`);
      text = await answer.text();
    } catch (error) {
      if (attempt === 3) throw new Error(`${url}: ${error.cause?.code ?? error.message}`);
      await new Promise((done) => setTimeout(done, 2000 * attempt));
    }
  }
  fetched.set(url, text);
  if (file && !existsSync(file)) { await mkdir(cache, { recursive: true }); await writeFile(file, text); }
  return { body: JSON.parse(text), sha256: createHash('sha256').update(text).digest('hex').slice(0, 12) };
}
// A validator for BODY, with the other published schemas it references loaded too.
async function validator(body) {
  const Ajv = String(body.$schema).includes('2020-12') ? Ajv2020 : Ajv7;
  const ajv = new Ajv({ strict: false, allErrors: true });
  formats(ajv);
  ajv.addSchema(body, 'root');
  const loaded = new Set([body.$id]);
  const pending = [body];
  while (pending.length) {
    const refs = JSON.stringify(pending.pop()).matchAll(/"\$ref":"(https:\/\/[^"#]+)/g);
    for (const [, url] of refs) {
      if (loaded.has(url)) continue;
      loaded.add(url);
      const other = (await schema(url)).body;
      ajv.addSchema(other, url);
      pending.push(other);
    }
  }
  return (pointer = '') => ajv.compile({ $ref: `root#${pointer}` });
}
const errors = (validate) => (validate.errors ?? []).map((error) => `${error.instancePath || '/'} ${error.message}`).join('; ');

// Every manifest that has a published schema, against the schema it names.
for (const [path, url] of Object.entries(SCHEMAS)) {
  await check(`${path} matches ${url}`, async () => {
    const manifest = await json(path);
    expect(manifest.$schema === url, `$schema is ${manifest.$schema}`);
    const { body, sha256 } = await schema(url);
    const validate = (await validator(body))();
    expect(validate(manifest), errors(validate));
    return `schema sha256 ${sha256}`;
  });
}

// The Amp settings entry the README shows, against Amp's published settings schema. Continue's
// schema ships only inside its editor extension and Zed publishes none, so those two entries are
// held to their documented keys by launches.mjs.
await check(`README.md Amp settings match ${AMP_SCHEMA}`, async () => {
  const { ampSettings } = readmeEntries(await read('README.md'));
  const { body, sha256 } = await schema(AMP_SCHEMA);
  const validate = (await validator(body))();
  expect(validate(ampSettings), errors(validate));
  return `schema sha256 ${sha256}`;
});

// Every JSON file of the stage parses, and none is empty.
await check('every JSON file parses', async () => {
  const files = [];
  const walk = async (folder) => {
    for (const entry of await readdir(folder, { withFileTypes: true })) {
      const path = join(folder, entry.name);
      if (entry.isDirectory()) await walk(path);
      else if (entry.name.endsWith('.json')) files.push(path);
    }
  };
  await walk(stage);
  for (const file of files) JSON.parse(await readFile(file, 'utf8'));
  return `${files.length} files`;
});

// One identity: name, version, repository, homepage and license agree in every client file.
await check('one name, version and repository in every manifest', async () => {
  const pkg = await json('package.json');
  const version = pkg.version;
  expect(/^\d+\.\d+\.\d+$/.test(version), `package.json version ${version} is not X.Y.Z`);
  const named = {
    'plugin.json': await json('plugin.json'),
    '.claude-plugin/plugin.json': await json('.claude-plugin/plugin.json'),
    '.antigravity-plugin/plugin.json': await json('.antigravity-plugin/plugin.json'),
    '.cursor-plugin/plugin.json': await json('.cursor-plugin/plugin.json'),
    'gemini-extension.json': await json('gemini-extension.json'),
    'kimi.plugin.json': await json('kimi.plugin.json'),
  };
  for (const [path, manifest] of Object.entries(named)) {
    expect(manifest.name === NAME, `${path} is named ${manifest.name}`);
    expect(manifest.version === version, `${path} has version ${manifest.version}, package.json ${version}`);
    if ('repository' in manifest) expect(manifest.repository === SATELLITE, `${path} names repository ${manifest.repository}`);
    if ('homepage' in manifest) expect(manifest.homepage === HOMEPAGE, `${path} names homepage ${manifest.homepage}`);
    if ('license' in manifest) expect(manifest.license === 'MIT', `${path} states license ${manifest.license}`);
  }
  const claude = await json('.claude-plugin/marketplace.json');
  expect(claude.name === MARKETPLACE && claude.plugins.length === 1, 'the Claude marketplace is not one qrcode-ai-com entry');
  expect(claude.plugins[0].name === NAME && claude.plugins[0].version === version && claude.plugins[0].source === './',
    'the Claude marketplace entry is not this plugin at the root');
  const codex = await json('.agents/plugins/marketplace.json');
  expect(codex.name === MARKETPLACE && codex.plugins.length === 1 && codex.plugins[0].name === NAME, 'the Codex marketplace is not one qrcode-ai-com entry');
  expect(same(codex.plugins[0].source, { source: 'local', path: './' }), 'the Codex entry does not point at the root');
  expect(codex.plugins[0].policy.installation === 'AVAILABLE', 'the Codex entry is not installable');
  const junie = await json('.junie-extension/marketplace.json');
  expect(junie.name === MARKETPLACE && junie.extensions.length === 1, 'the Junie marketplace is not one qrcode-ai-com entry');
  expect(junie.extensions[0].name === NAME && junie.extensions[0].version === version, 'the Junie entry is not this extension');
  // Junie reads .claude-plugin/marketplace.json first when a repository holds both, so the README
  // adds this manifest by URL, and a URL-hosted marketplace accepts a git source, not a relative path.
  const source = junie.extensions[0].source;
  expect(same(source, { source: 'git-subdir', url: `${SATELLITE}.git`, path: `junie/${NAME}` }),
    'the Junie entry is not the git-subdir source of the Junie folder in the plugin repository');
  expect((await json(`${source.path}/extension.json`)).name === NAME, 'the Junie extension folder names another extension');
  expect(pkg.name === '@qrcode-ai-com/qrcode-barcode-scanner-plugin' && pkg.license === 'MIT', 'package.json is not the scoped MIT package');
  expect(pkg.repository?.url === `git+${SATELLITE}.git`, `package.json names repository ${pkg.repository?.url}`);
  return `${NAME} ${version}`;
});

// The paths the manifests name exist in the stage.
await check('the paths the manifests name exist', async () => {
  const plugin = await json('plugin.json');
  const openai = plugin.extensions['com.openai'].interface;
  const paths = [openai.composerIcon, openai.logo, (await json('.claude-plugin/plugin.json')).icon, (await json('.antigravity-plugin/plugin.json')).logo,
    (await json('.cursor-plugin/plugin.json')).logo, `${(await json('kimi.plugin.json')).skills}${NAME}/SKILL.md`,
    `${(await json('kimi.plugin.json')).interface.locales}zh-CN.json`];
  const pkg = await json('package.json');
  paths.push(pkg.exports['./server'], ...pkg.pi.extensions, ...pkg.pi.skills.map((folder) => `${folder}/${NAME}/SKILL.md`));
  for (const path of paths) expect(existsSync(join(stage, path)), `${path} is missing`);
  return `${paths.length} paths`;
});

// What a directory shows beside the name: the description of a listing (Antigravity asks for 120
// to 160 characters), and the documentation, support, privacy and terms pages. OpenAI and
// Anthropic each read their own keys; both lists must name the same pages.
await check('the listing fields are complete and the same everywhere', async () => {
  const { description } = await json('package.json');
  expect(description.length >= 120 && description.length <= 160, `the description has ${description.length} characters`);
  const described = ['plugin.json', '.claude-plugin/plugin.json', '.antigravity-plugin/plugin.json', '.cursor-plugin/plugin.json',
    'gemini-extension.json', 'kimi.plugin.json', `junie/${NAME}/extension.json`];
  for (const path of described) expect((await json(path)).description === description, `${path} has another description`);
  expect((await json('.claude-plugin/marketplace.json')).plugins[0].description === description, 'the Claude marketplace has another description');
  expect((await json('.junie-extension/marketplace.json')).extensions[0].description === description, 'the Junie marketplace has another description');
  const claude = await json('.claude-plugin/plugin.json');
  const openai = (await json('plugin.json')).extensions['com.openai'].interface;
  const titles = [claude.displayName, openai.displayName, (await json('.antigravity-plugin/plugin.json')).displayName,
    (await json('kimi.plugin.json')).interface.displayName,
    (await json('.claude-plugin/marketplace.json')).plugins[0].displayName];
  for (const title of titles) expect(title === 'QR Code & Barcode Scanner', `a manifest is titled ${title}`);
  for (const key of ['documentationUrl', 'supportUrl', 'privacyPolicyUrl', 'termsOfServiceUrl']) {
    expect(/^https:\/\/\S+$/.test(claude[key]), `.claude-plugin/plugin.json ${key} is ${claude[key]}`);
  }
  const pages = { websiteURL: HOMEPAGE, supportURL: claude.supportUrl, privacyPolicyURL: claude.privacyPolicyUrl, termsOfServiceURL: claude.termsOfServiceUrl };
  for (const [key, url] of Object.entries(pages)) expect(openai[key] === url, `plugin.json ${key} is ${openai[key]}, not ${url}`);
  return `${description.length} characters`;
});

// The skill: the copy every client reads and the Junie copy are the source skill of this commit
// (the stage copies it byte for byte), and the README names its version and its engine.
await check('the skill copies are equal and the README names their version', async () => {
  const root = await read(`skills/${NAME}/SKILL.md`);
  const front = /^---\n([\s\S]*?)\n---\n/.exec(root)?.[1] ?? '';
  expect(/^name: qrcode-barcode-scanner$/m.test(front), 'SKILL.md is not named qrcode-barcode-scanner');
  const version = /^ {2}version: "(\d+\.\d+\.\d+)"$/m.exec(front)?.[1];
  const engine = /^ {2}engine: "@qrcode-ai-com\/qrcode-barcode-scanner@(\d+\.\d+\.\d+)"$/m.exec(front)?.[1];
  expect(version && engine, 'SKILL.md names no exact version or engine');
  const readme = await read('README.md');
  expect(readme.includes(`| Skill \`${NAME}\` | ${version} |`), `README.md does not name skill ${version}`);
  expect(readme.includes(`--save-exact @qrcode-ai-com/qrcode-barcode-scanner@${engine}\n`), `README.md does not install engine ${engine}`);
  const list = async (folder) => (await readdir(folder, { recursive: true }))
    .filter((file) => statSync(join(folder, file)).isFile()).sort();
  const files = await list(join(stage, 'skills', NAME));
  const junie = join('junie', NAME, 'skills', NAME);
  expect(same(files, await list(join(stage, junie))), `${junie} holds other files`);
  for (const file of files) {
    expect((await readFile(join(stage, 'skills', NAME, file))).equals(await readFile(join(stage, junie, file))), `${junie}/${file} differs`);
  }
  return `skill ${version} on engine ${engine}, ${files.length} files, twice`;
});

// The folder Anthropic's directory reads: the same listing as the full plugin, one skill on the
// skill's engine, and nothing that starts by itself. An unverified organization may submit only
// instructions, and a README whose pictures are HTML waits for a reviewer. Its form refuses the
// field `network` and an author name that resembles one of its own products, so this folder has
// no such field and writes the author in one word.
await check('the Claude directory folder is the same listing, with instructions only', async () => {
  const folder = 'claude-directory';
  const { keywords: a, ...listing } = await json(`${folder}/.claude-plugin/plugin.json`);
  const { keywords: b, network, ...full } = await json('.claude-plugin/plugin.json');
  expect(listing.author?.name === 'QRCodeAI', `${folder}/.claude-plugin/plugin.json names the author ${listing.author?.name}`);
  expect(same(listing, { ...full, author: { ...full.author, name: 'QRCodeAI' } }), `${folder}/.claude-plugin/plugin.json and .claude-plugin/plugin.json differ beyond their keywords, the network field and the author name`);
  const files = (await readdir(join(stage, folder), { recursive: true }))
    .filter((file) => statSync(join(stage, folder, file)).isFile()).sort();
  const skill = `skills/${NAME}/SKILL.md`;
  expect(same(files, ['.claude-plugin/plugin.json', 'LICENSE', 'README.md', 'assets/logo.svg', skill]), `${folder} holds ${files.join(', ')}`);
  const engine = /^ {2}engine: "(\S+)"$/m.exec(await read(skill))?.[1];
  const text = await read(`${folder}/${skill}`);
  expect(engine && text.includes(`  engine: "${engine}"\n`) && text.includes(`--save-exact ${engine}\n`), `${folder}/${skill} does not install ${engine}`);
  const readme = await read(`${folder}/README.md`);
  expect(!/<[a-z!]/i.test(readme), `${folder}/README.md holds HTML`);
  expect(readme.includes(`version ${engine.slice(engine.lastIndexOf('@') + 1)},`), `${folder}/README.md names another engine`);
  return `${files.length} files on ${engine}`;
});

// The folder Hermes's catalog reads: the same listing, and the skill without a server. Hermes starts a
// server in the folder of the plugin and names no other folder to it, so scan_file could read no
// picture there; the skill's helper reads any picture by its path. Its catalog takes a skill that names the
// scanner it means and sends nobody to our pages, so its SKILL.md is the skill without its last section.
await check('the Hermes folder is the same listing, with the skill only', async () => {
  const folder = 'hermes';
  const { homepage, ...listing } = await json(`${folder}/plugin.json`);
  const { homepage: other, extensions, ...full } = await json('plugin.json');
  expect(same(listing, full), `${folder}/plugin.json and plugin.json differ beyond their homepage and extensions`);
  expect(homepage === 'https://qrcode-ai.com/en-US/qr-code-scanner/integrations/hermes', `${folder}/plugin.json opens ${homepage}`);
  const list = async (at) => (await readdir(join(stage, at), { recursive: true }))
    .filter((file) => statSync(join(stage, at, file)).isFile()).sort();
  const skill = await list(`skills/${NAME}`);
  const files = await list(folder);
  expect(same(files, ['LICENSE', 'README.md', 'plugin.json', ...skill.map((file) => `skills/${NAME}/${file}`)].sort()), `${folder} holds ${files.join(', ')}`);
  for (const file of skill.filter((path) => path !== 'SKILL.md')) {
    expect((await readFile(join(stage, 'skills', NAME, file))).equals(await readFile(join(stage, folder, 'skills', NAME, file))), `${folder}: ${file} differs`);
  }
  const front = (text) => text.slice(0, text.indexOf('\n---\n', 4));
  const own = await read(`${folder}/skills/${NAME}/SKILL.md`);
  expect(same(front(own), front(await read(`skills/${NAME}/SKILL.md`))), `${folder}: the head of SKILL.md differs`);
  expect(!/https?:|qrcode-ai\.com/.test(own), `${folder}: SKILL.md names a page`);
  expect(own.includes('MCP server `@qrcode-ai-com/qrcode-barcode-scanner-mcp`') && !own.includes('a tool named `scan_file`'), `${folder}: SKILL.md does not name its server`);
  const readme = await read(`${folder}/README.md`);
  expect(!/<[a-z!]/i.test(readme), `${folder}/README.md holds HTML, which Hermes's marketplace drops`);
  const engine = /^ {2}engine: "\S+@([\d.]+)"$/m.exec(await read(`skills/${NAME}/SKILL.md`))?.[1];
  expect(readme.includes(`version ${engine},`), `${folder}/README.md names another engine`);
  return `${files.length} files on ${engine}`;
});

// Every client configuration and install link starts the same launch and nothing else: one exact
// version of the adapter, either the published one (distribution/readme-actions.json) or the source
// of this commit, which check-launch.mjs rehearses until npm has it.
let pin;
await check('every launch is the same pinned launch', async () => {
  const reviewed = JSON.parse(await readFile(join(ENGINE, 'distribution/readme-actions.json'), 'utf8')).mcpLaunch;
  const adapter = JSON.parse(await readFile(join(ENGINE, 'integrations/mcp/package.json'), 'utf8'));
  const allowed = [reviewed.args.at(-1), `${adapter.name}@${adapter.version}`];
  const found = await launches(stage);
  const want = [reviewed.command, ...reviewed.args.slice(0, -1), found['mcp.json'].at(-1)];
  expect(allowed.includes(want.at(-1)), `mcp.json pins ${want.at(-1)}, not ${[...new Set(allowed)].join(' or ')}`);
  for (const [where, got] of Object.entries(found)) expect(same(got, want), `${where} starts ${JSON.stringify(got)}`);
  pin = want.at(-1).slice(want.at(-1).lastIndexOf('@'));
  return `${Object.keys(found).length} configurations start ${want.join(' ')}`;
});

// No text file of the plugin itself names the adapter without that exact version.
await check('no other adapter reference', async () => {
  const own = ['README.md', '.antigravity-plugin/README.md', 'plugin.json', 'mcp.json', '.mcp.json', 'mcp_config.json', 'gemini-extension.json', 'kimi.plugin.json',
    `junie/${NAME}/mcp/.mcp.json`, 'goose/qrscan-extension.yaml', 'opencode/plugin.mjs', 'pi/extension.js', 'package.json'];
  for (const path of own) {
    // The block between these marks is generated from distribution/readme-actions.json, which names
    // the published adapter; its own check holds it to that file.
    const text = (await read(path)).replace(/<!-- qrcode-ai-readme-actions:v2 -->[\s\S]*?<!-- \/qrcode-ai-readme-actions:v2 -->/g, '');
    for (const match of text.matchAll(/@qrcode-ai-com\/qrcode-barcode-scanner-mcp(@\d+\.\d+\.\d+(?:-[\w.]+)?|@[A-Za-z][\w.-]*)?/g)) {
      expect(match[1] === pin, `${path} names ${match[0]}`);
    }
    // The one program named by its tag is a client's own: npm holds pre-releases of it only, and
    // finds none of them without a tag.
    expect(!text.replaceAll('npx @deepseek-ai/dsh@latest', '').includes('@latest'), `${path} names @latest`);
  }
  return `${own.length} files`;
});

// One rule, in the two forms its clients read: Cursor takes the .mdc file its manifest names, and
// Antigravity takes .md files that state a trigger. The description and the text are the same.
await check('the Cursor rule and the Antigravity rule are one opt-in rule', async () => {
  const parts = async (path) => /^---\n([\s\S]*?)\n---\n([\s\S]*)$/.exec(await read(path)) ?? [];
  const [, cursor = '', text] = await parts(`rules/${NAME}.mdc`);
  const [, antigravity = '', copy] = await parts(`rules/${NAME}.md`);
  const description = /^description: (\S.+)$/m;
  expect(description.test(cursor) && /^alwaysApply: false$/m.test(cursor), 'the .mdc file has no description or no alwaysApply: false');
  expect(/^trigger: model_decision$/m.test(antigravity) && description.exec(antigravity)?.[1] === description.exec(cursor)[1],
    'the .md file has no trigger: model_decision or another description');
  expect(text?.trim() && copy === text, 'the two files give other instructions');
  expect((await json('.cursor-plugin/plugin.json')).rules === `./rules/${NAME}.mdc`, 'the Cursor manifest does not name its own rule, so Cursor would load both files');
});

// The page Antigravity shows before an install: plain Markdown, since a page with HTML may not render there.
await check('the Antigravity page is plain Markdown with absolute links', async () => {
  const page = await read('.antigravity-plugin/README.md');
  expect(!/<[a-z!]/i.test(page), 'it holds HTML');
  const relative = [...page.matchAll(/\]\((?!https:\/\/|#)([^)]+)\)/g)].map((match) => match[1]);
  expect(relative.length === 0, `it links ${relative.join(', ')}`);
  const { suggestedPrompts } = await json('.antigravity-plugin/plugin.json');
  expect(suggestedPrompts.length === 3, `the manifest suggests ${suggestedPrompts.length} prompts, Antigravity shows three`);
});

// package.json: Pi runs npm install on it, so it carries no dependency and no script.
await check('package.json installs nothing and runs nothing', async () => {
  const pkg = await json('package.json');
  for (const key of ['dependencies', 'optionalDependencies', 'peerDependencies', 'scripts', 'bin']) expect(!(key in pkg), `package.json declares ${key}`);
  expect(pkg.type === 'module' && pkg.keywords.includes('pi-package'), 'package.json is not an ES module tagged pi-package');
  const adapter = JSON.parse(await readFile(join(ENGINE, 'integrations/mcp/package.json'), 'utf8'));
  expect(pkg.engines?.node === adapter.engines.node, `engines.node ${pkg.engines?.node} differs from the adapter's ${adapter.engines.node}`);
});

// OpenCode 1: the config hook adds the server and the skills folder, keeps the user's own entries,
// and its result is a valid OpenCode configuration.
await check('OpenCode 1 config hook', async () => {
  const plugin = (await import(pathToFileURL(join(stage, 'opencode/plugin.mjs')).href)).default;
  const hooks = await plugin.server();
  const config = { $schema: OPENCODE_SCHEMA };
  await hooks.config(config);
  await hooks.config(config);
  const skills = resolve(stage, 'skills');
  expect(same(config.mcp, { [SERVER]: { type: 'local', command: config.mcp[SERVER].command, enabled: true } }), 'mcp is not one enabled local qrscan server');
  expect(same(config.skills, { paths: [skills] }), `skills is ${JSON.stringify(config.skills)}`);
  const own = { mcp: { [SERVER]: { type: 'local', command: ['my-qrscan'] } }, skills: ['/my/skills'] };
  await hooks.config(own);
  expect(same(own.mcp[SERVER].command, ['my-qrscan']), 'a server the user named qrscan was replaced');
  expect(same(own.skills, ['/my/skills', skills]), `a list of skill folders became ${JSON.stringify(own.skills)}`);
  const { body, sha256 } = await schema(OPENCODE_SCHEMA);
  const validate = (await validator(body))();
  expect(validate(config), errors(validate));
  return `valid against ${OPENCODE_SCHEMA} (sha256 ${sha256})`;
});

// OpenCode 2: setup changes servers and skills only through their transforms.
await check('OpenCode 2 setup', async () => {
  const plugin = (await import(pathToFileURL(join(stage, 'opencode/plugin.mjs')).href)).default;
  expect(plugin.id === NAME, `the plugin id is ${plugin.id}`);
  const servers = new Map([['other', { type: 'remote', url: 'https://example.test' }]]);
  const skills = new Map();
  const editor = (map, write) => ({ get: (key) => map.get(key), list: () => [...map.values()], [write]: (...value) => (value.length === 2 ? map.set(...value) : map.set(value[0].id, value[0])) });
  const ctx = { mcp: { transform: async (edit) => edit(editor(servers, 'set')) }, skill: { transform: async (edit) => edit(editor(skills, 'add')) } };
  await plugin.setup(ctx);
  await plugin.setup(ctx);
  expect(servers.size === 2 && servers.get('other').url === 'https://example.test', 'another server changed');
  const { body } = await schema(OPENCODE_SCHEMA);
  const validate = (await validator(body))('/$defs/Mcp.LocalConfigEncoded');
  expect(validate(servers.get(SERVER)), errors(validate));
  const text = await read(`skills/${NAME}/SKILL.md`);
  const skill = skills.get(NAME);
  expect(skill && skill.name === NAME && resolve(skill.path) === resolve(stage, 'skills', NAME, 'SKILL.md'), 'the skill is not added from the shipped SKILL.md');
  expect(text.endsWith(skill.content) && text.includes(`description: ${skill.description}\n`), 'the skill body or description differs from SKILL.md');
  servers.set(SERVER, { type: 'local', command: ['my-qrscan'] });
  await plugin.setup(ctx);
  expect(same(servers.get(SERVER).command, ['my-qrscan']), 'a server the user named qrscan was replaced');
  return 'server valid against Mcp.LocalConfigEncoded';
});

// Pi: the extension registers one stdio server with documented keys only.
await check('Pi extension', async () => {
  const extension = (await import(pathToFileURL(join(stage, 'pi/extension.js')).href)).default;
  const calls = [];
  extension({ registerMcpServer: (name, config) => calls.push([name, config]) });
  const documented = ['command', 'args', 'env', 'cwd', 'url', 'headers', 'oauth', 'exposure', 'toolExposure', 'description', 'enabled', 'timeout'];
  expect(calls.length === 1 && calls[0][0] === SERVER, 'not exactly one qrscan registration');
  const extra = Object.keys(calls[0][1]).filter((key) => !documented.includes(key));
  expect(extra.length === 0, `undocumented keys ${extra.join(', ')}`);
});

await check('the README pins the current Pi package', async () => {
  const pi = JSON.parse(await readFile(join(ENGINE, 'integrations/pi/package.json'), 'utf8'));
  const pin = `${pi.name}@${pi.version}`;
  expect((await read('README.md')).includes(`pi install npm:${pin}`), `README.md does not pin ${pin}`);
  return pin;
});

// DeepSeek Harness: package.json names one layer, the layer adds only the skill provider that ships
// with the harness, and the expression in it leads to the skills folder of the package. The harness
// evaluates that text as JavaScript with `baseUrl` in the package or in the profile that holds it.
await check('DeepSeek Harness bundle', async () => {
  const pkg = await json('package.json');
  expect(pkg.dsh?.bundle?.patch === './cordis.patch.yml', `package.json names the layer ${pkg.dsh?.bundle?.patch}`);
  expect(pkg.keywords.includes('dsh-plugin'), 'package.json lacks the keyword dsh-plugin, which the plugin pages search');
  const layer = await read('cordis.patch.yml');
  const rows = [...layer.matchAll(/^ +name: '([^']+)'$/gm)].map((match) => match[1]);
  expect(same(rows, ['@deepseek-ai/dsh-skill-filesystem']), `cordis.patch.yml loads ${rows.join(', ')}`);
  const expressions = [...layer.matchAll(/!!js "([^"]+)"/g)].map((match) => match[1]);
  expect(expressions.length === 1, `cordis.patch.yml holds ${expressions.length} expressions, expected one`);
  const folder = new Function('baseUrl', `return ${expressions[0]}`)(pathToFileURL(join(stage, 'cordis.patch.yml')).href);
  expect(existsSync(join(folder, NAME, 'SKILL.md')), `the layer reads skills in ${folder}`);
  const shots = await json('screenshots.json');
  expect(shots.length >= 1 && shots.length <= 8 && shots.every((url) => url.startsWith('https://raw.githubusercontent.com/qrcode-ai-com/')), 'screenshots.json does not list 1 to 8 of our pictures');
  return `${rows.length} row, ${shots.length} pictures`;
});

// The README: every link stays inside the stage or is absolute.
await check('README links work in the plugin repository', async () => {
  const readme = await read('README.md');
  const relative = [...readme.matchAll(/\]\((?!https:\/\/|#)([^)]+)\)/g)].map((match) => match[1]);
  for (const path of relative) expect(existsSync(join(stage, path)), `${path} is not in the stage`);
  return `${relative.length} relative links`;
});

console.log(failed ? `${failed} check(s) failed in ${relative(process.cwd(), stage) || stage}` : 'all checks passed');
process.exit(failed ? 1 : 0);
