// SPDX-License-Identifier: MIT
// Node unit tests, no browser: the result and format helpers, the manifest, the package checks,
// the zip, the listing kit, and the built scanner worker run in a plain JavaScript context with
// the real engine. Run `npm run build` first.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, readdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import vm from 'node:vm';
import { BuildError, SDK_URL, ZIP_LIMIT, checkFiles, packageFiles } from '../scripts/build.mjs';
import { readZip, writeZip } from '../scripts/zip.mjs';
import { imageFormat } from '../src/image.js';
import { combinedState, describeDetections, finalState, visibleText } from '../src/results.js';

const HERE = resolve(fileURLToPath(new URL('..', import.meta.url)));
const ROOT = resolve(HERE, '..', '..');
const EXPECTED = [['code128', 'STOCK-4827'], ['qr_code', 'https://qrc-ai.com/76xMa']];
const WASM_SHA256 = 'f8c856d828549baf05350bd4d78df53213d4495f5b149424af76b271c72642eb';
const sha256 = (bytes) => createHash('sha256').update(bytes).digest('hex');
const contents = (report) => report.detections.map((row) => [row.symbology, row.content.text]).sort();
const fixturePath = execFileSync('python3', [join(ROOT, 'scripts/destination-acceptance.py'), 'stage',
  mkdtempSync(join(tmpdir(), 'qrscan-express-'))], { encoding: 'utf8' }).trim();
const fixture = readFileSync(fixturePath);
const zipPath = join(HERE, 'build', 'qrcode-barcode-scanner-adobe-express-0.1.9.zip');

/** The built worker in its own context, as a browser runs a classic worker script. */
function startWorker() {
  const code = readFileSync(join(HERE, 'dist', 'scanner-worker.js'), 'utf8');
  const replies = [];
  // In a worker, `self` is the global scope; the engine reads performance from it.
  const self = vm.createContext({
    postMessage: (message) => replies.push(JSON.parse(JSON.stringify(message))),
    WebAssembly, TextDecoder, TextEncoder, performance, console,
  });
  self.self = self;
  vm.runInContext(code, self, { filename: 'scanner-worker.js' });
  let id = 0;
  return async (message) => {
    id += 1;
    const before = replies.length;
    await self.onmessage({ data: { ...message, id } });
    assert.equal(replies.length, before + 1, 'one reply per message');
    const reply = replies.at(-1);
    assert.equal(reply.id, id);
    return reply;
  };
}

test('result rows show hidden characters and compare an expected text exactly', () => {
  assert.deepEqual(visibleText('a‮b'), { shown: 'a⟨U+202E⟩b', hidden: 1 });
  const report = { detections: [
    { symbology: 'qr_code', content: { text: 'https://qrc-ai.com/76xMa' }, payload: { kind: 'url' } },
    { symbology: 'code128', content: { text: 'STOCK-4827' }, payload: { kind: 'text' } },
  ] };
  assert.deepEqual(describeDetections(report, 'STOCK-4827').map((row) => [row.format, row.kind, row.matches]),
    [['QR Code', 'url', false], ['Code 128', 'text', true]]);
  assert.equal(finalState({ detections: [], trace: { budget_exhausted: true } }), 'inconclusive');
  assert.equal(combinedState([{ report: null }, { report }]), 'result');
  assert.equal(imageFormat(new Uint8Array(fixture)), 'png');
  assert.equal(imageFormat(new TextEncoder().encode('<svg xmlns="x"></svg>')), 'svg');
});

test('the exact public title appears in the panel and notices, independently of the optional development name', async () => {
  const { files, manifest } = await packageFiles();
  assert.equal(Object.hasOwn(manifest, 'name'), false);
  const text = Object.fromEntries(files.map(({ name, bytes }) => [name, bytes.toString()]));
  assert.match(text['index.html'], /<title>QR Code &amp; Barcode Scanner<\/title>/);
  assert.match(text['index.html'], /<h1 data-i18n="title">QR Code &amp; Barcode Scanner<\/h1>/);
  assert.match(text['index.html'], /By QR Code AI/);
  assert.match(text['NOTICE.md'], /^# QR Code & Barcode Scanner for Adobe Express/);
});

test('the manifest is version 2, one panel, preview renditions and only the sandbox permission for opening links', () => {
  const manifest = JSON.parse(readFileSync(join(HERE, 'src', 'manifest.json'), 'utf8'));
  const own = JSON.parse(readFileSync(join(HERE, 'package.json'), 'utf8'));
  assert.equal(manifest.manifestVersion, 2);
  assert.equal(manifest.version, own.version);
  assert.deepEqual(manifest.requirements, { apps: [{ name: 'Express', apiVersion: 1 }], renditionPreview: true });
  assert.deepEqual(manifest.entryPoints, [{ type: 'panel', id: 'panel1', main: 'index.html', permissions: { sandbox: ['allow-popups'] } }]);
});

test('the package checks refuse hidden files, outside imports and code built from text', async () => {
  const { files } = await packageFiles();
  const map = () => new Map(files.map(({ name, bytes }) => [name, bytes]));
  assert.doesNotThrow(() => checkFiles(map()));
  const planted = (name, bytes) => { const copy = map(); copy.set(name, Buffer.from(bytes)); return copy; };
  assert.throws(() => checkFiles(planted('.DS_Store', 'x')), BuildError);
  assert.throws(() => checkFiles(planted('index.js', "import x from 'https://cdn.example.com/x.js';\n")), /imports/);
  assert.throws(() => checkFiles(planted('results.js', 'eval(text);\n')), /builds code/);
  assert.throws(() => checkFiles(planted('index.html', '<script src="/abs.js"></script>')), /not in the package/);
  assert.throws(() => checkFiles(planted('scanner-worker.js', 'new URL("x_bg.wasm", import.meta.url)')), /import\.meta/);
  const index = map().get('index.js').toString('utf8');
  assert.equal([...index.matchAll(/https:\/\/[^'"\s]+/g)].map((match) => match[0]).join(), SDK_URL,
    'the panel names one remote address, the Adobe Express SDK');
});

test('the zip holds dist/ at its root, under the limit, with the same bytes each time', async () => {
  assert.ok(existsSync(zipPath), 'run npm run build first');
  const zip = readFileSync(zipPath);
  assert.ok(zip.length <= ZIP_LIMIT);
  const entries = readZip(zip);
  const names = [...entries.keys()];
  assert.equal(names[0], 'manifest.json');
  assert.deepEqual([...names].sort(), readdirSync(join(HERE, 'dist')).sort());
  for (const name of names) {
    assert.ok(!name.includes('/') && !name.startsWith('.'), name);
    assert.equal(sha256(entries.get(name)), sha256(readFileSync(join(HERE, 'dist', name))), name);
  }
  const { files } = await packageFiles();
  assert.equal(sha256(writeZip(files)), sha256(zip), 'the same inputs give the same zip');
  const receipt = JSON.parse(readFileSync(join(HERE, 'build', 'build-receipt.json'), 'utf8'));
  assert.equal(receipt.zip.sha256, sha256(zip));
  assert.equal(receipt.engine.wasm_sha256, WASM_SHA256);
  const notice = entries.get('NOTICE.md').toString('utf8');
  assert.match(notice, /distributed under MIT AND Apache-2\.0/);
  assert.match(notice, /GS1 Barcode Syntax Dictionary/);
  assert.match(entries.get('LICENSE-APACHE-2.0').toString('utf8'), /Apache License/);
  assert.equal(entries.get('NOTICE').toString('utf8'), readFileSync(join(HERE, 'node_modules', ...'@qrcode-ai-com/qrcode-barcode-scanner-wasm'.split('/'), 'NOTICE'), 'utf8'));
  assert.doesNotMatch(notice, /AGPL/);
  assert.match(notice, /2cf442052d9c0da247a7e80f6f87db4a28c0314a/);
  assert.match(entries.get('LICENSE').toString('utf8'), /^MIT License\n/);
  assert.throws(() => writeZip([{ name: '../x', bytes: Buffer.from('x') }]), /relative/);
});

test('panel and listing use the approved palm, while the publisher upload stays separate', () => {
  const out = mkdtempSync(join(tmpdir(), 'qrscan-express-logos-'));
  execFileSync(process.execPath, [join(HERE, 'scripts', 'listing-assets.mjs'), '--logos-only', '--out', out]);
  const receipt = JSON.parse(readFileSync(join(out, 'listing-logos.json'), 'utf8'));
  const zip = readZip(readFileSync(zipPath));
  for (const [name, size, hash] of [
    ['icon-144.png', 144, '979b2bdbe0385882b3786cf8e42a01b9c3c85b25bae6f883368014ddcd42342e'],
    ['qrcode-ai-publisher-250.png', 250, '606818984d52b144f850e9c1cad34e81243d22e8b919e47aaa27b96149ae2920'],
  ]) {
    const bytes = readFileSync(join(out, name));
    assert.equal(sha256(bytes), hash);
    assert.deepEqual(receipt[name], { width: size, height: size, bytes: bytes.length, sha256: hash });
    assert.equal(zip.has(name), false);
    if (size === 144) assert.deepEqual(Buffer.from(zip.get('panel-palm.png')), bytes);
  }
});

test('the listing kit stays within Adobe\'s limits and names the zip that was built', () => {
  const listing = readFileSync(join(HERE, 'LISTING.md'), 'utf8');
  const field = (name) => listing.match(new RegExp(`^\\| ${name} \\|[^|]*\\| \`([^\`]+)\``, 'm'))?.[1];
  const quotes = listing.split('\n').filter((line) => line.startsWith('> ')).map((line) => line.slice(2));
  assert.equal(field('Add-on name'), 'QR Code Barcode Scanner');
  assert.match(field('Add-on name'), /^[A-Za-z0-9 ]+$/);
  assert.ok(field('Add-on name').length <= 25);
  assert.ok(field('Summary').length <= 50, field('Summary'));
  assert.ok(field('Keywords').length <= 100, field('Keywords'));
  const [notes] = quotes;
  const description = listing.split('```text\n')[1].split('\n```')[0];
  assert.equal(new Set(description.match(/https:\/\/qrcode-ai\.com\/en-US\/\S+/g)).size, 6);
  assert.ok(description.length <= 1000);
  assert.match(listing, new RegExp(`\\*\\*Full description\\*\\* \\(${description.length} characters\\)`));
  assert.ok(notes.length <= 1000);
  assert.ok(existsSync(zipPath), 'run npm run build first');
  const zip = readFileSync(zipPath);
  assert.match(listing, new RegExp(`\\| SHA-256 \\| \`${sha256(zip)}\` \\|`), 'LISTING.md names the SHA-256 of the built zip');
  assert.match(listing, new RegExp(`\\| Size \\| ${zip.length.toLocaleString('en-US')} bytes`));
});

test('the built worker starts the engine and reads the fixture in fast, frame and full', async () => {
  const send = startWorker();
  const init = await send({ type: 'init' });
  assert.equal(init.ok, true);
  assert.equal(init.version, '0.14.0');
  assert.equal(init.engine.wasm_sha256, WASM_SHA256);
  for (const profile of ['fast', 'frame', 'full']) {
    const bytes = new Uint8Array(fixture).buffer;
    const reply = await send({ type: 'scan', bytes, profile, budgetMs: 20000 });
    assert.equal(reply.ok, true, reply.error);
    assert.deepEqual(contents(reply.report), EXPECTED, profile);
    assert.equal(reply.report.trace.budget_exhausted, false);
    assert.equal(reply.report.trace.engine_panics, 0);
  }
  const unknown = await send({ type: 'other' });
  assert.deepEqual([unknown.ok, unknown.error], [false, 'unknown message other']);
  const broken = await send({ type: 'scan', bytes: new TextEncoder().encode('not an image').buffer, profile: 'fast', budgetMs: 1000 });
  assert.equal(broken.ok, false);
  assert.ok(broken.error.length > 0);
});

import { languages, resolveLocale, translate } from '../src/i18n.js';
import { messages } from '../src/messages.js';

test('Adobe, region, script and malformed locale tags select a bundled dictionary', () => {
  for (const [input, expected] of [['fr_CA','fr'], ['zh-Hant-HK','zh-TW'], ['zh-HK','zh-TW'],
    ['zh-Hans-CN','zh-CN'], ['pt-PT','pt-PT'], ['pt','pt-BR'], ['nb-NO','no'], ['nn','no'],
    ['ar-SA','ar'], ['iw-IL','he'], ['tl-PH','fil'], ['zz-ZZ','en'], ['__proto__','en'], [undefined,'en']]) {
    assert.equal(resolveLocale(input), expected, input);
  }
  assert.equal(translate('xx', 'matches'), 'Matches');
  assert.equal(translate('fr', 'matches'), 'Identique');
  assert.ok(translate('fr', 'scanError', { detail: '<p>$&{count}</p>' }).includes('<p>$&{count}</p>'));
});

test('all packaged panel strings are complete and preserve runtime placeholders', () => {
  const zip = readZip(readFileSync(zipPath));
  assert.equal(zip.get('messages.js').toString(), readFileSync(join(HERE, 'src/messages.js'), 'utf8'));
  const tokens = (s) => [...s.matchAll(/\{\w+\}/g)].map((m) => m[0]).sort();
  assert.equal(languages.length, 43);
  for (const code of languages) {
    assert.equal(resolveLocale(code), code);
    const dict = messages[code];
    assert.deepEqual(Object.keys(dict).sort(), Object.keys(messages.en).sort());
    assert.ok(dict.title.length <= 25 && dict.scanPages.includes('20'));
    for (const [key, value] of Object.entries(dict)) {
      assert.ok(value.trim() && !value.includes('Photoshop'), code + ':' + key);
      assert.deepEqual(tokens(value), tokens(messages.en[key]), code + ':' + key);
    }
  }
});

test('the two exported Express captures decode exactly in all three profiles', async () => {
  const out = mkdtempSync(join(tmpdir(), 'qrscan-express-screens-'));
  execFileSync(process.execPath, [join(HERE, 'scripts', 'listing-assets.mjs'), '--out', out]);
  const receipt = JSON.parse(readFileSync(join(out, 'listing-assets.json'), 'utf8'));
  const send = startWorker();
  const init = await send({ type: 'init' });
  assert.equal(init.version, '0.14.0');
  for (const [name, format, value] of [
    ['01-Alta-Mar.jpg', 'qr_code', 'https://example.com/alta'],
    ['02-Melo.jpg', 'code128', '48270136'],
  ]) {
    const image = readFileSync(join(out, name));
    assert.deepEqual(receipt[name], { width: 1360, height: 800, bytes: image.length, sha256: sha256(image) });
    assert.deepEqual(image, readFileSync(join(HERE, 'listing', name)));
    for (const profile of ['full', 'fast', 'frame']) {
      const reply = await send({ type: 'scan', bytes: Uint8Array.from(image).buffer, profile, budgetMs: 20000 });
      assert.equal(reply.ok, true, reply.error);
      assert.deepEqual(contents(reply.report), [[format, value]], name + ' ' + profile);
    }
  }
});
