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
import { encodeBitPng } from '../scripts/png.mjs';
import { formatAmount } from '../src/i18n.js';
import { MAX_BYTES, MAX_PIXELS, MAX_SIDE, SUPPORTED, imageFormat } from '../src/image.js';
import {
  combinedState, describeDetections, finalState, hasMoreCodes, symbologyName, visibleText, webAddress,
} from '../src/results.js';
import { EngineError, StoppedError, scannerSource } from '../src/scanner.js';
import { reducedPng } from './reduced.mjs';

const HERE = resolve(fileURLToPath(new URL('..', import.meta.url)));
const ROOT = resolve(HERE, '..', '..');
const EXPECTED = [['code128', 'STOCK-4827'], ['qr_code', 'https://qrc-ai.com/76xMa']];
const own = JSON.parse(readFileSync(join(HERE, 'package.json'), 'utf8'));
const WASM_SHA256 = 'f210687f005d8240f82f1064db82ab375effd4f8b6d0a587ea07c0dae42b0df7';
const sha256 = (bytes) => createHash('sha256').update(bytes).digest('hex');
const contents = (report) => report.detections.map((row) => [row.symbology, row.content.text]).sort();
const fixturePath = execFileSync('python3', [join(ROOT, 'scripts/destination-acceptance.py'), 'stage',
  mkdtempSync(join(tmpdir(), 'qrscan-express-'))], { encoding: 'utf8' }).trim();
const fixture = readFileSync(fixturePath);
const zipPath = join(HERE, 'build', `qrcode-barcode-scanner-adobe-express-${own.version}.zip`);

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
  assert.equal(imageFormat(new TextEncoder().encode('%PDF-1.7 and more')), 'pdf');
  assert.equal(hasMoreCodes({ trace: { saturation: { detections: true } } }), true);
  assert.equal(hasMoreCodes(report), false);
});

test('only a whole http or https address becomes a link', () => {
  for (const [text, href] of [
    ['https://qrc-ai.com/76xMa', 'https://qrc-ai.com/76xMa'],
    ['HTTP://EXAMPLE.COM/A b'.replace(' b', ''), 'http://example.com/A'],
    ['https://example.com/01/09506000134352?10=A%20B#x\n', 'https://example.com/01/09506000134352?10=A%20B#x'],
    // The tooltip and the browser get the ASCII host, so a look-alike host shows.
    ['https://раypal.example/', 'https://xn--ypal-43d9g.example/'],
  ]) assert.equal(webAddress(text), href, text);
  for (const text of ['STOCK-4827', 'example.com', 'javascript:alert(1)', 'data:text/html,x', 'file:///etc/hosts', 'ftp://example.com/',
    'mailto:a@example.com', 'https://', 'https:///', 'see https://example.com', 'https://example.com and more', 'https://example.com/\u202Egnp.exe',
    'https://example\u200B.com/', ' ', '']) assert.equal(webAddress(text), null, JSON.stringify(text));
  const report = { detections: [{ symbology: 'qr_code', content: { text: 'https://example.com/\uFFFD', charset: 'unknown' }, payload: { kind: 'url' } }] };
  assert.equal(describeDetections(report)[0].link, null, 'a text that lost bytes is not an address');
});

test('every format the engine names has a name in the panel', () => {
  const types = readFileSync(join(HERE, 'node_modules', '@qrcode-ai-com', 'qrcode-barcode-scanner-wasm', 'report-types.d.ts'), 'utf8');
  const union = types.match(/export type Symbology =([^;]+);/)[1];
  const values = [...union.matchAll(/['"](\w+)['"]/g)].map((match) => match[1]);
  assert.ok(values.length >= 20 && values.includes('data_bar_limited'), values.join());
  for (const value of values) assert.notEqual(symbologyName(value), value, `${value} has no name`);
});

test('stopping a scan ends its worker, and the next call starts another one', async () => {
  const made = [];
  class FakeWorker {
    constructor() { this.sent = []; this.ended = false; made.push(this); }
    postMessage(message) { this.sent.push(message); }
    terminate() { this.ended = true; }
    answer(reply) { this.onmessage({ data: { id: this.sent.at(-1).id, ...reply } }); }
  }
  const scanners = scannerSource(() => new FakeWorker());
  const first = scanners.engine();
  assert.equal(scanners.engine(), first, 'one worker at a time');
  made[0].answer({ ok: true, version: 'x' });
  assert.equal((await first.ready).version, 'x');
  const scan = first.call({ type: 'scan' });
  scanners.stop();
  await assert.rejects(scan, StoppedError);
  assert.equal(made[0].ended, true);
  made[0].answer({ ok: true, report: {} });
  await assert.rejects(first.call({ type: 'scan' }), StoppedError, 'the ended worker takes no other scan');
  const second = scanners.engine();
  assert.notEqual(second, first);
  assert.equal(made.length, 2);
  made[1].onerror({ message: 'cannot load' });
  await assert.rejects(second.ready, (error) => error instanceof EngineError && error.message === 'cannot load');
  const third = scanners.engine();
  assert.equal(made.length, 3, 'a worker that could not load is replaced');
  made[2].answer({ ok: false, error: 'no engine' });
  await assert.rejects(third.ready, EngineError);
  assert.equal(made[2].ended, true);
  const fourth = scanners.engine();
  made[3].answer({ ok: true });
  await fourth.ready;
  const refused = fourth.call({ type: 'scan' });
  made[3].answer({ ok: false, error: 'corrupt [QRS-001]' });
  await assert.rejects(refused, (error) => !(error instanceof EngineError) && /QRS-001/.test(error.message));
  assert.equal(made[3].ended, false, 'an image it cannot read does not end the worker');
});

test('the colours of the panel have enough contrast in the light and dark themes', () => {
  const css = readFileSync(join(HERE, 'src', 'styles.css'), 'utf8');
  assert.doesNotMatch(css, /Adobe Clean/, "Adobe's brand guide keeps this font for Adobe");
  const block = (selector) => Object.fromEntries([...css.split(`${selector} {`)[1].split('}')[0].matchAll(/--([\w-]+): (#[0-9a-f]{6});/g)].map((match) => [match[1], match[2]]));
  const light = block(':root');
  const themes = { light, dark: { ...light, ...block(':root[data-theme="dark"]') } };
  const luminance = (hex) => [1, 3, 5].map((at) => Number.parseInt(hex.slice(at, at + 2), 16) / 255)
    .map((value) => (value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4))
    .reduce((sum, value, index) => sum + value * [0.2126, 0.7152, 0.0722][index], 0);
  const ratio = (a, b) => { const [high, low] = [luminance(a), luminance(b)].sort((x, y) => y - x); return (high + 0.05) / (low + 0.05); };
  for (const [name, theme] of Object.entries(themes)) {
    for (const [front, back, least] of [
      ['fg', 'bg', 4.5], ['fg', 'soft', 4.5], ['muted', 'bg', 4.5], ['muted', 'soft', 4.5], ['link', 'bg', 4.5],
      ['accent-fg', 'accent-fill', 4.5], ['badge-fg', 'match', 4.5], ['badge-fg', 'differ', 4.5], ['match', 'bg', 4.5],
      ['fg', 'field', 4.5], ['field-line', 'bg', 3], ['accent', 'bg', 3], ['accent', 'line', 3], ['accent-fill', 'bg', 3],
      ['link', 'soft', 3], ['warning', 'soft', 3], ['differ', 'soft', 3],
    ]) {
      const value = ratio(theme[front], theme[back]);
      assert.ok(value >= least, `${name}: ${front} on ${back} is ${value.toFixed(2)}, under ${least}`);
    }
  }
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

test('the manifest is version 2, one panel, preview renditions, and only the permissions for opened links and copied values', () => {
  const manifest = JSON.parse(readFileSync(join(HERE, 'src', 'manifest.json'), 'utf8'));
  assert.equal(manifest.manifestVersion, 2);
  assert.equal(manifest.version, own.version);
  assert.deepEqual(manifest.requirements, { apps: [{ name: 'Express', apiVersion: 1 }], renditionPreview: true });
  assert.deepEqual(manifest.entryPoints, [{ type: 'panel', id: 'panel1', main: 'index.html', permissions: {
    sandbox: ['allow-popups', 'allow-popups-to-escape-sandbox'], clipboard: ['clipboard-write'],
  } }]);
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
  assert.throws(() => checkFiles(planted('styles.css', '.x { background: url("https://cdn.example.com/x.png"); }')), /not in the package/);
  const index = map().get('index.js').toString('utf8');
  assert.deepEqual([...index.matchAll(/https:\/\/[^'"\s]{6,}/g)].map((match) => match[0]),
    [SDK_URL, 'https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust'],
    'the panel loads one remote address, the Adobe Express SDK, and links to its source');
  for (const [name, bytes] of map()) {
    if (name.endsWith('.js') && !name.startsWith('scanner-')) assert.doesNotMatch(bytes.toString('utf8'), /innerHTML|outerHTML|insertAdjacentHTML|document\.write/, name);
  }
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
  assert.match(notice, /distributed under MIT AND Apache-2\.0 AND ISC/);
  assert.match(notice, /GS1 Barcode Syntax Dictionary/);
  assert.match(entries.get('LICENSE-APACHE-2.0').toString('utf8'), /Apache License/);
  assert.equal(entries.get('NOTICE').toString('utf8'), readFileSync(join(HERE, 'node_modules', ...'@qrcode-ai-com/qrcode-barcode-scanner-wasm'.split('/'), 'NOTICE'), 'utf8'));
  assert.doesNotMatch(notice, /AGPL/);
  assert.match(notice, /5ea7888781268ca5be238836ed05b2b9926d6161/);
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
  assert.equal(field('Add-on name'), 'QR Code Barcode Scanner');
  assert.match(field('Add-on name'), /^[A-Za-z0-9 ]+$/);
  assert.ok(field('Add-on name').length <= 25);
  assert.ok(field('Summary').length <= 50, field('Summary'));
  assert.ok(field('Keywords').length <= 100, field('Keywords'));
  const [description, notes] = listing.split('```text\n').slice(1).map((part) => part.split('\n```')[0]);
  assert.deepEqual(description.match(/https:\/\/\S+/g), ['qr-code-scanner/app', 'barcode-scanner/app', 'qr-code-scanner',
    'barcode-scanner', 'qr-code-generator', 'barcode-generator'].map((page) => `https://qrcode-ai.com/en-US/${page}`));
  assert.ok(description.length <= 1000);
  assert.match(listing, new RegExp(`\\*\\*Full description\\*\\* \\(${description.length} characters\\)`));
  assert.ok(notes.length <= 1000);
  assert.match(listing, new RegExp(`\\*\\*Release notes\\*\\* \\(${notes.length} characters\\)`));
  assert.ok(existsSync(zipPath), 'run npm run build first');
  const zip = readFileSync(zipPath);
  assert.match(listing, new RegExp(`\\| SHA-256 \\| \`${sha256(zip)}\` \\|`), 'LISTING.md names the SHA-256 of the built zip');
  assert.match(listing, new RegExp(`\\| Size \\| ${zip.length.toLocaleString('en-US')} bytes`));
});

test('the built worker starts the engine and reads the fixture in fast, frame and full', async () => {
  const send = startWorker();
  const init = await send({ type: 'init' });
  assert.equal(init.ok, true);
  assert.equal(init.version, '0.16.0');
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

test('a reduced rendition has the size of a sharp one and loses the thin bars', async () => {
  const reduced = reducedPng(fixture, 4);
  assert.deepEqual([16, 20].map((at) => reduced.readUInt32BE(at)), [1666, 1120]);
  assert.deepEqual([16, 20].map((at) => fixture.readUInt32BE(at)), [1666, 1120]);
  const send = startWorker();
  await send({ type: 'init' });
  const { report } = await send({ type: 'scan', bytes: Uint8Array.from(reduced).buffer, profile: 'full', budgetMs: 600000 });
  assert.equal(report.trace.budget_exhausted, false);
  assert.deepEqual(contents(report), [EXPECTED[1]]);
});

test('the profile table of the README states the codes that its three images give', async () => {
  const images = new Map([
    ['A clear label with a QR code and a barcode', 'symbology/mixed-code128-qr.png'],
    ['A styled QR code', 'artistic/builder-template-hearts-web-1024.png'],
    ['An artistic QR code', 'artistic/OK_1069ms_85_8b6a54b3.png'],
  ]);
  const readme = readFileSync(join(HERE, 'README.md'), 'utf8');
  const cell = String.raw`(no|\d) codes?, [\d.]+ s`;
  const rows = [...readme.matchAll(new RegExp(String.raw`^\| ([^|]+) \| ${cell} \| ${cell} \| ${cell} \|$`, 'gm'))];
  assert.deepEqual(rows.map(([, name]) => name), [...images.keys()]);
  const send = startWorker();
  await send({ type: 'init' });
  for (const [, name, ...stated] of rows) {
    const found = [];
    for (const profile of ['full', 'fast', 'frame']) {
      const { report } = await send({ type: 'scan', bytes: Uint8Array.from(readFileSync(join(ROOT, 'fixtures', images.get(name)))).buffer, profile, budgetMs: 600000 });
      found.push(report.detections.length);
    }
    assert.deepEqual(found, stated.map((count) => (count === 'no' ? 0 : Number(count))), name);
  }
});

test('the limits and formats that the panel states are the ones of the engine', async () => {
  const send = startWorker();
  await send({ type: 'init' });
  const scan = (bytes) => send({ type: 'scan', bytes: Uint8Array.from(bytes).buffer, profile: 'frame', budgetMs: 20000 });
  assert.equal(MAX_PIXELS, 8000 * 8000);
  assert.equal((await scan(encodeBitPng(8000, 8000))).ok, true);
  assert.match((await scan(encodeBitPng(8001, 8000))).error, /\[QRS-003\]/);
  assert.equal((await scan(encodeBitPng(MAX_SIDE, 16))).ok, true);
  assert.match((await scan(encodeBitPng(MAX_SIDE + 1, 16))).error, /\[QRS-002\]/);
  assert.equal(MAX_BYTES, 33554432);
  assert.equal(formatAmount('en', MAX_BYTES / 1024 / 1024, 'megabyte'), '32 MB');
  const read = async (format, ...parts) => {
    const bytes = readFileSync(join(ROOT, 'fixtures', ...parts));
    assert.equal(imageFormat(new Uint8Array(bytes)), format);
    assert.ok((await scan(bytes)).ok, parts.join('/'));
    return format;
  };
  const gif = Buffer.from('R0lGODdhAQABAIAAAP///wAAACwAAAAAAQABAAACAkQBADs=', 'base64');
  assert.equal(imageFormat(new Uint8Array(gif)), 'gif');
  assert.equal((await scan(gif)).ok, true);
  assert.deepEqual([await read('png', 'symbology', 'mixed-code128-qr.png'), await read('jpeg', 'symbology', 'exif6-rotated-ean.jpg'),
    await read('webp', 'artistic', 'blob-style-monkey-logo.webp'), 'gif'], SUPPORTED);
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
  assert.ok(translate('fr', 'unsupported', { detail: '<p>$&{count}</p>' }).includes('<p>$&{count}</p>'));
  assert.deepEqual(['en', 'fr', 'fi', 'ru'].map((code) => formatAmount(code, 32, 'megabyte').replace(/\s/g, ' ')), ['32 MB', '32 Mo', '32 Mt', '32 МБ']);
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
    // The 20 pages and the 20 seconds are MAX_PAGES and BUDGET_MS in src/index.js.
    assert.ok(dict.tryProfile.includes('{profile}') && !dict.inconclusive.includes('{'), code);
    assert.ok(dict.profileFull.includes('20') && !dict.profileFast.includes('20'), code);
    assert.ok(translate(code, 'unopened', { button: dict.scanPage }).includes(dict.scanPage), code);
    assert.ok(dict.tryFull.includes('Full') && dict.convert.includes('PNG') && dict.convert.includes('JPEG'), code);
    assert.equal(new Set(['profileFull', 'profileFast', 'profileFrame'].map((key) => dict[key])).size, 3, code);
    if (code !== 'en') for (const key of ['cancelled', 'fileHelp', 'convert', 'retry', 'profileFull', 'tryLarger', 'unopened']) assert.notEqual(dict[key], messages.en[key], `${code}:${key} is not translated`);
    for (const [key, entry] of Object.entries(dict)) {
      // The forms of a counted sentence are checked in counts.test.mjs.
      for (const value of typeof entry === 'string' ? [entry] : Object.values(entry)) {
        assert.ok(value.trim() && !value.includes('Photoshop'), code + ':' + key);
        assert.ok(!/MiB|Mio|\uFFFD| {2}/.test(value) && !/(?<!Adobe )Express/.test(value), code + ':' + key);
        if (typeof entry === 'string') assert.deepEqual(tokens(value), tokens(messages.en[key]), code + ':' + key);
      }
    }
  }
});

test('the two exported Adobe Express captures decode exactly in all three profiles', async () => {
  const out = mkdtempSync(join(tmpdir(), 'qrscan-express-screens-'));
  execFileSync(process.execPath, [join(HERE, 'scripts', 'listing-assets.mjs'), '--out', out]);
  const receipt = JSON.parse(readFileSync(join(out, 'listing-assets.json'), 'utf8'));
  const send = startWorker();
  const init = await send({ type: 'init' });
  assert.equal(init.version, '0.16.0');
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
