// SPDX-License-Identifier: MIT
// The packed host packages, installed outside the checkout the way a host installs them, then
// loaded through their host entry points and run on the mixed fixture in the three profiles, then
// with no profile named, which must give the fast report.
//
//   node integrations/automation-js-core/test/packed-consumers.mjs \
//     [--n8n <tgz>] [--node-red <tgz>] [--activepieces <tgz>] [--registry] [--out <receipt.json>]
//
// Each tarball's file list is checked against what its host loads, its sha256 and npm integrity
// are recorded, and `npm install <tgz>` runs in a new temporary folder with lifecycle scripts
// disabled. With --registry the same version is installed by name from the public npm registry,
// which must serve the tarball's own bytes. The engine comes from the npm registry at the pinned
// version, as on a real host.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { EventEmitter } from 'node:events';
import { mkdtempSync, readFileSync, realpathSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { basename, join, resolve } from 'node:path';

const ENGINE = '@qrcode-ai-com/qrcode-barcode-scanner-wasm';
const ENGINE_VERSION = '0.16.0';
const fixture = readFileSync(new URL('../../../fixtures/symbology/mixed-code128-qr.png', import.meta.url));
const EXPECTED = ['https://qrc-ai.com/76xMa', 'STOCK-4827'];
const PROFILES = ['fast', 'frame', 'full'];
// The profile a scan that names none runs, since the hosts' 0.1.2.
const DEFAULT_PROFILE = 'fast';
/** A report without its timings, which differ from one scan to the next. */
const untimed = ({ trace, ...report }) => ({ ...report, trace: { ...trace, total_ms: 0, stages: trace.stages.map((stage) => ({ ...stage, ms: 0 })) } });

// The languages of the Node-RED editor; scan.html itself holds the English help.
const EDITOR_LANGUAGES = ['de', 'es-ES', 'fr', 'ja', 'ko', 'pt-BR', 'ru', 'zh-CN', 'zh-TW'];
const EDITOR_TEXTS = ['en-US/scan.json', ...EDITOR_LANGUAGES.flatMap((language) => [`${language}/scan.json`, `${language}/scan.html`])];

// The languages of Activepieces besides English.
const BUILDER_TEXTS = ['ar', 'de', 'es', 'fr', 'ja', 'nl', 'pt', 'zh', 'zh-TW'].map((language) => `src/i18n/${language}.json`);

const HOSTS = {
  n8n: {
    name: '@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner',
    files: [
      'LICENSE', 'README.md', 'package.json',
      'dist/nodes/QrcodeBarcodeScanner/QrcodeBarcodeScanner.node.js',
      'dist/nodes/QrcodeBarcodeScanner/QrcodeBarcodeScanner.node.json',
      'dist/nodes/QrcodeBarcodeScanner/scanCore.js',
      'dist/nodes/QrcodeBarcodeScanner/qrcodeBarcodeScanner.svg',
      'dist/nodes/QrcodeBarcodeScanner/qrcodeBarcodeScanner.dark.svg',
    ],
    allowed: /^(LICENSE|README\.md|package\.json|dist\/(package\.json|nodes\/QrcodeBarcodeScanner\/[^/]+\.(js|d\.ts|js\.map|json|svg)))$/,
    scan: scanWithN8n,
  },
  'node-red': {
    name: '@qrcode-ai-com/node-red-qrcode-barcode-scanner',
    files: ['LICENSE', 'README.md', 'package.json', 'nodes/scan.js', 'nodes/scan.html', 'nodes/scan-core.js', 'examples/scan-image.json',
      ...EDITOR_TEXTS.map((name) => `nodes/locales/${name}`)],
    allowed: /^(LICENSE|README\.md|package\.json|nodes\/scan(-core)?\.js|nodes\/scan\.html|nodes\/locales\/[a-z]{2}(-[A-Z]{2})?\/scan\.(json|html)|examples\/[^/]+\.json)$/,
    scan: scanWithNodeRed,
  },
  activepieces: {
    name: '@qrcode-ai-com/piece-qrcode-barcode-scanner',
    files: ['LICENSE', 'README.md', 'package.json', 'src/index.js', 'THIRD-PARTY-NOTICES.txt', ...BUILDER_TEXTS],
    allowed: /^(LICENSE|README\.md|package\.json|src\/index\.js|src\/i18n\/[a-z]{2}(-[A-Z]{2})?\.json|THIRD-PARTY-NOTICES\.txt)$/,
    scan: scanWithActivepieces,
  },
};

/**
 * n8n: the node class run through the IExecuteFunctions surface it uses. A parameter the workflow
 * does not set gets the default the node declares, as n8n gives it. `profile` undefined names none.
 */
async function scanWithN8n(root, profile) {
  const requireHere = createRequire(join(root, 'package.json'));
  const { QrcodeBarcodeScanner } = requireHere('./dist/nodes/QrcodeBarcodeScanner/QrcodeBarcodeScanner.node.js');
  const node = new QrcodeBarcodeScanner();
  const declared = Object.fromEntries(node.description.properties.map(({ name, default: value }) => [name, value]));
  const items = [{ json: {}, binary: { data: { data: fixture.toString('base64'), mimeType: 'image/png', fileName: 'label.png' } } }];
  const parameters = { binaryPropertyName: 'data', output: 'image', options: { budgetMs: 0 }, ...(profile === undefined ? {} : { profile }) };
  const context = {
    getInputData: () => items,
    getNode: () => ({ name: 'QR Code & Barcode Scanner', type: `${HOSTS.n8n.name}.qrcodeBarcodeScanner`, typeVersion: 1, parameters }),
    continueOnFail: () => false,
    getNodeParameter: (name, _index, fallback) => parameters[name] ?? declared[name] ?? fallback,
    helpers: {
      assertBinaryData: (index, field) => items[index].binary[field],
      getBinaryDataBuffer: async (index, field) => Buffer.from(items[index].binary[field].data, 'base64'),
    },
  };
  const [[item]] = await node.execute.call(context);
  return { texts: item.json.texts, report: item.json.report, profile: item.json.profile };
}

/**
 * Node-RED: the module's register function given the runtime API surface the node calls. A named
 * profile comes in msg.profile over a node configured with frame; `profile` undefined is a node
 * whose configuration and message name none.
 */
async function scanWithNodeRed(root, profile) {
  const requireHere = createRequire(join(root, 'package.json'));
  const types = new Map();
  const RED = {
    nodes: {
      // As the runtime does: registerType makes the constructor inherit from its Node class, and
      // createNode initialises that node.
      registerType(type, constructor) {
        Object.setPrototypeOf(constructor.prototype, EventEmitter.prototype);
        types.set(type, constructor);
      },
      createNode(node) {
        EventEmitter.call(node);
        node.status = () => {};
      },
    },
    util: { getMessageProperty: (msg, property) => msg[property] },
    settings: {},
  };
  requireHere('./nodes/scan.js')(RED);
  const Node = types.get('qrcode-barcode-scanner');
  const node = new Node(profile === undefined ? { property: 'payload', budgetMs: '' } : { property: 'payload', profile: 'frame', budgetMs: '' });
  const msg = await new Promise((resolveMessage, reject) => {
    node.emit('input', { payload: fixture, ...(profile === undefined ? {} : { profile }), budgetMs: 0 }, resolveMessage, (error) => error && reject(error));
  });
  return { texts: msg.texts, report: msg.payload, profile: null };
}

/** Activepieces: the bundle's Piece export found as the engine finds it, then its action. */
async function scanWithActivepieces(root, profile) {
  const requireHere = createRequire(join(root, 'package.json'));
  const bundle = requireHere('./src/index.js');
  const piece = Object.values(bundle).find((value) => value?.constructor?.name === 'Piece');
  const action = piece.getAction('scan_image');
  assert.equal(action.props.profile.defaultValue, DEFAULT_PROFILE, 'a new step starts on the fast profile');
  const result = await action.run({
    propsValue: { image: { filename: 'label.png', data: fixture, extension: 'png' }, ...(profile === undefined ? {} : { profile }), budgetMs: 0, includeReport: true },
  });
  return { texts: result.texts, report: result.report, profile: result.profile };
}

const args = process.argv.slice(2);
const option = (flag) => {
  const index = args.indexOf(flag);
  return index === -1 ? null : resolve(args[index + 1]);
};
const REGISTRY = 'https://registry.npmjs.org';
const fromRegistry = args.includes('--registry');
const receipt = { engine: `${ENGINE}@${ENGINE_VERSION}`, node: process.version, installSource: fromRegistry ? 'registry' : 'archive', packages: [] };

for (const [host, spec] of Object.entries(HOSTS)) {
  const tarball = option(`--${host}`);
  if (!tarball) continue;
  const bytes = readFileSync(tarball);
  const integrity = `sha512-${createHash('sha512').update(bytes).digest('base64')}`;
  const { version } = JSON.parse(execFileSync('tar', ['-xzOf', tarball, 'package/package.json'], { encoding: 'utf8' }));
  const entries = execFileSync('tar', ['-tzf', tarball], { encoding: 'utf8' }).split('\n').filter(Boolean)
    .map((entry) => entry.replace(/^package\//, '')).filter((entry) => !entry.endsWith('/'));
  for (const file of spec.files) assert.ok(entries.includes(file), `${basename(tarball)} holds ${file}`);
  for (const entry of entries) assert.match(entry, spec.allowed, `${basename(tarball)} holds only what ${host} loads: ${entry}`);

  const consumer = realpathSync(mkdtempSync(join(tmpdir(), `qrscan-${host}-consumer-`)));
  writeFileSync(join(consumer, 'package.json'), '{ "private": true }\n');
  const wanted = fromRegistry ? `${spec.name}@${version}` : tarball;
  execFileSync('npm', ['install', '--ignore-scripts', '--no-audit', '--no-fund', `--registry=${REGISTRY}`, wanted], { cwd: consumer, stdio: 'inherit' });
  const locked = JSON.parse(readFileSync(join(consumer, 'package-lock.json'), 'utf8')).packages[`node_modules/${spec.name}`];
  assert.equal(locked.integrity, integrity, `${host}: npm installed the bytes of ${basename(tarball)}`);
  if (fromRegistry) assert.equal(locked.resolved, `${REGISTRY}/${spec.name}/-/${spec.name.split('/')[1]}-${version}.tgz`);
  const root = join(consumer, 'node_modules', ...spec.name.split('/'));
  const manifest = JSON.parse(readFileSync(join(root, 'package.json'), 'utf8'));
  assert.deepEqual([manifest.name, manifest.version], [spec.name, version]);
  assert.deepEqual(manifest.dependencies, { [ENGINE]: ENGINE_VERSION });
  assert.equal(manifest.license, 'MIT');
  const engine = JSON.parse(readFileSync(join(consumer, 'node_modules', ...ENGINE.split('/'), 'package.json'), 'utf8'));
  assert.deepEqual([engine.version, engine.license], [ENGINE_VERSION, 'MIT AND Apache-2.0 AND ISC']);

  const scans = {};
  const reports = {};
  for (const profile of PROFILES) {
    const { texts, report } = await spec.scan(root, profile);
    assert.deepEqual(texts, EXPECTED, `${host} ${profile}`);
    assert.equal(report.versions.scanner, ENGINE_VERSION);
    assert.equal(report.trace.budget_exhausted, false);
    assert.equal(report.score === null, profile === 'frame');
    scans[profile] = { texts, score: report.score === null ? null : report.score.value };
    reports[profile] = report;
  }
  const byDefault = await spec.scan(root, undefined);
  assert.deepEqual(byDefault.texts, EXPECTED, `${host} with no profile`);
  assert.notEqual(byDefault.report.score, null, `${host}: the default profile scores, which frame never does`);
  assert.deepEqual(untimed(byDefault.report), untimed(reports[DEFAULT_PROFILE]), `${host}: no profile named runs the fast profile`);
  if (byDefault.profile !== null) assert.equal(byDefault.profile, DEFAULT_PROFILE, `${host} reports the profile it ran`);
  scans.default = { profile: DEFAULT_PROFILE, texts: byDefault.texts, score: byDefault.report.score.value };
  receipt.packages.push({
    host,
    name: spec.name,
    version,
    tarball: basename(tarball),
    bytes: bytes.length,
    sha256: createHash('sha256').update(bytes).digest('hex'),
    integrity,
    files: entries.sort(),
    scans,
  });
  console.log(`${host}: ${fromRegistry ? `${wanted} from npm` : basename(tarball)} installed and scanned in ${PROFILES.join(', ')} and with no profile (${DEFAULT_PROFILE})`);
}

assert.ok(receipt.packages.length > 0, 'pass at least one of --n8n, --node-red, --activepieces');
const out = option('--out');
if (out) writeFileSync(out, `${JSON.stringify(receipt, null, 2)}\n`);
console.log(JSON.stringify(receipt.packages.map(({ tarball, sha256, integrity }) => ({ tarball, sha256, integrity })), null, 2));
// The engine workers are unref'd once idle, so the process exits on its own.
