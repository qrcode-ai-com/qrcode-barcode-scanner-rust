// SPDX-License-Identifier: MIT
// Node unit tests, no browser and no Photoshop: the polyfills against Node's own TextDecoder and
// TextEncoder, the pixel reading against a stand-in of Photoshop's Imaging API, the manifest and
// the plugin's files, the zip, the listing kit, and the engine bundled as the plugin bundles it,
// run in a bare JavaScript context that has none of TextDecoder, TextEncoder, performance and
// Worker, and whose asynchronous WebAssembly calls throw, as UXP gives a plugin. Run
// `npm run build` first.
import assert from 'node:assert/strict';
import { createHash, randomBytes } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, readdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import vm from 'node:vm';
import { regionalTools } from '../../adobe-express/src/regions-data.js';
import { BuildError, HOST_MODULES, bundle, checkFiles, pluginFiles } from '../scripts/build.mjs';
import { listingIcons } from '../scripts/icons.mjs';
import { decodePng } from '../scripts/png.mjs';
import { readZip, writeZip } from '../scripts/zip.mjs';
import { direction, locales, pixelSize, pluralForm, resolveLocale, textDirection, translate } from '../src/i18n.js';
import { imageFormat } from '../src/image.js';
import { MAX_PIXELS, ReadError, SRGB, readPixels, selectionBounds, targetSize, toRgba } from '../src/photoshop.js';
import { webTools } from '../src/regions.js';
import { Utf8Decoder, Utf8Encoder, installPolyfills } from '../src/polyfills.js';
import { describeDetections, finalState, symbologyName } from '../src/results.js';

const HERE = resolve(fileURLToPath(new URL('..', import.meta.url)));
const ROOT = resolve(HERE, '..', '..');
const EXPECTED = [['code128', 'STOCK-4827'], ['qr_code', 'https://qrc-ai.com/76xMa']];
const WASM_SHA256 = 'f210687f005d8240f82f1064db82ab375effd4f8b6d0a587ea07c0dae42b0df7';
const sha256 = (bytes) => createHash('sha256').update(bytes).digest('hex');
const contents = (report) => report.detections.map((row) => [row.symbology, row.content.text]).sort();
const fixturePath = execFileSync('python3', [join(ROOT, 'scripts/destination-acceptance.py'), 'stage',
  mkdtempSync(join(tmpdir(), 'qrscan-photoshop-'))], { encoding: 'utf8' }).trim();
const fixture = readFileSync(fixturePath);
const zipPath = join(HERE, 'build', 'qrcode-barcode-scanner-photoshop-0.1.6.zip');

/** Every wire name the shipped engine can report, read from its own report types. */
function engineFormats() {
  const types = readFileSync(join(HERE, 'node_modules/@qrcode-ai-com/qrcode-barcode-scanner-wasm/report-types.d.ts'), 'utf8');
  const union = /export type Symbology =([^;]+);/.exec(types)[1];
  return [...union.matchAll(/"([a-z0-9_]+)"/g)].map((match) => match[1]);
}

test('every format of the shipped engine has a name a person can read', () => {
  const formats = engineFormats();
  assert.equal(formats.length, 20);
  for (const symbology of formats) assert.notEqual(symbologyName(symbology), symbology);
  assert.equal(symbologyName('data_bar_limited'), 'GS1 DataBar Limited');
});

test('the UTF-8 decoder agrees with the standard one, fatal or not', () => {
  const samples = ['', 'STOCK-4827', 'https://qrc-ai.com/76xMa', 'é', '€', '𝄞 and 😀', 'a‮b', '﻿bom',
    'Grüße, 你好, مرحبا', String.fromCodePoint(0x10FFFF)];
  for (const text of samples) {
    const bytes = new TextEncoder().encode(text);
    for (const options of [{}, { ignoreBOM: true }, { fatal: true }, { fatal: true, ignoreBOM: true }]) {
      assert.equal(new Utf8Decoder('utf-8', options).decode(bytes), new TextDecoder('utf-8', options).decode(bytes), text);
    }
  }
  const broken = [[0xC0, 0xAF], [0xE0, 0x80, 0xAF], [0xED, 0xA0, 0x80], [0xF4, 0x90, 0x80, 0x80], [0xF8], [0xE2, 0x82],
    [0x61, 0xFF, 0x62], [0xF0, 0x9F, 0x98], [0x80, 0x80], [0xC2, 0x41]];
  for (let index = 0; index < 2000; index += 1) broken.push([...randomBytes(1 + (index % 12))]);
  for (const sequence of broken) {
    const bytes = new Uint8Array(sequence);
    assert.equal(new Utf8Decoder().decode(bytes), new TextDecoder().decode(bytes), sequence.join(','));
    let standard = null;
    try { new TextDecoder('utf-8', { fatal: true }).decode(bytes); } catch (error) { standard = error.name; }
    let ours = null;
    try { new Utf8Decoder('utf-8', { fatal: true }).decode(bytes); } catch (error) { ours = error.name; }
    assert.equal(ours, standard, sequence.join(','));
  }
  assert.equal(new Utf8Decoder().decode(), '');
  assert.equal(new Utf8Decoder().decode(new TextEncoder().encode('xyz').buffer), 'xyz');
  assert.throws(() => new Utf8Decoder('latin1'), RangeError);
});

test('the UTF-8 encoder agrees with the standard one, encodeInto included', () => {
  for (const text of ['', 'STOCK-4827', 'é€𝄞', 'lone \uD800 high', 'lone \uDC00 low', '😀😀', 'x'.repeat(10000)]) {
    assert.deepEqual(new Utf8Encoder().encode(text), new TextEncoder().encode(text), text.slice(0, 20));
    for (const room of [0, 1, 3, 4, 7]) {
      const mine = new Uint8Array(room);
      const theirs = new Uint8Array(room);
      assert.deepEqual(new Utf8Encoder().encodeInto(text, mine), new TextEncoder().encodeInto(text, theirs), `${text.slice(0, 10)} ${room}`);
      assert.deepEqual(mine, theirs);
    }
  }
});

test('the polyfills are installed only where the host lacks them', () => {
  const bare = {};
  assert.deepEqual(installPolyfills(bare), ['TextDecoder', 'TextEncoder', 'performance']);
  assert.equal(typeof bare.performance.now(), 'number');
  const host = { TextDecoder, TextEncoder, performance };
  assert.deepEqual(installPolyfills(host), []);
  assert.equal(host.TextDecoder, TextDecoder);
  // A host class that refuses the glue's options, or a read-only property, is replaced as well.
  class PartialDecoder { constructor(label, options) { if (options) throw new TypeError('no options'); } }
  const partial = { TextDecoder: PartialDecoder, TextEncoder, performance: {} };
  Object.defineProperty(partial, 'performance', { get: () => ({}), configurable: true });
  assert.deepEqual(installPolyfills(partial), ['TextDecoder', 'performance']);
  assert.equal(partial.TextDecoder, Utf8Decoder);
  assert.equal(typeof partial.performance.now(), 'number');
});

/** A stand-in for require('photoshop') holding one document of RGB pixels. */
function standIn({ width, height, rgb, selection = null, title = 'Test.psd' }) {
  const calls = { modal: [], getPixels: [], disposed: 0 };
  const photoshop = {
    app: { activeDocument: { id: 7, title, width, height, selection: { bounds: selection } } },
    core: {
      async executeAsModal(fn, options) {
        calls.modal.push(options);
        return fn({ isCancelled: false });
      },
    },
    imaging: {
      async getPixels(options) {
        calls.getPixels.push(options);
        const { left, top, right, bottom } = options.sourceBounds;
        let w = right - left;
        let h = bottom - top;
        let data = new Uint8Array(w * h * 3);
        for (let y = 0; y < h; y += 1) data.set(rgb.subarray(((top + y) * width + left) * 3, ((top + y) * width + right) * 3), y * w * 3);
        if (options.targetSize) {
          const [tw, th] = [options.targetSize.width, options.targetSize.height];
          const scaled = new Uint8Array(tw * th * 3);
          for (let y = 0; y < th; y += 1) {
            for (let x = 0; x < tw; x += 1) {
              const from = (Math.floor((y * h) / th) * w + Math.floor((x * w) / tw)) * 3;
              scaled.set(data.subarray(from, from + 3), (y * tw + x) * 3);
            }
          }
          [w, h, data] = [tw, th, scaled];
        }
        return { imageData: { width: w, height: h, components: 3, async getData() { return data; }, dispose() { calls.disposed += 1; } } };
      },
    },
  };
  return { photoshop, calls };
}

function rgbOf({ width, height, rgba }) {
  const rgb = new Uint8Array(width * height * 3);
  for (let index = 0; index < width * height; index += 1) rgb.set(rgba.subarray(index * 4, index * 4 + 3), index * 3);
  return rgb;
}

test('the document and the selection are read as 8-bit sRGB RGBA, large ones at a smaller size', async () => {
  assert.equal(targetSize(4096, 4096), null);
  assert.equal(targetSize(8192, 2048), null, 'the limit is area, not either dimension');
  assert.equal(targetSize(2048, 8192), null);
  assert.ok(targetSize(8192, 2049).width < 8192);
  assert.deepEqual(targetSize(8000, 6000), { width: 4729, height: 3547 });
  assert.ok(4729 * 3547 <= MAX_PIXELS);
  assert.deepEqual(toRgba(new Uint8Array([1, 2, 3, 4, 5, 6]), 2, 1, 3), new Uint8Array([1, 2, 3, 255, 4, 5, 6, 255]));
  assert.deepEqual(toRgba(new Uint8Array([9]), 1, 1, 1), new Uint8Array([9, 9, 9, 255]));
  assert.throws(() => toRgba(new Uint8Array(5), 2, 1, 3), ReadError);
  const document = { width: 100, height: 50, selection: { bounds: { left: -5, top: 10.5, right: 40.2, bottom: 80 } } };
  assert.deepEqual(selectionBounds(document), { left: 0, top: 10, right: 41, bottom: 50 });
  assert.equal(selectionBounds({ width: 10, height: 10, selection: { bounds: null } }), null);
  assert.equal(selectionBounds({ width: 10, height: 10, selection: { bounds: { left: 20, top: 0, right: 30, bottom: 5 } } }), null);

  const image = decodePng(fixture);
  const { photoshop, calls } = standIn({ ...image, rgb: rgbOf(image), selection: { left: 0, top: 0, right: 700, bottom: 1120 } });
  const whole = await readPixels(photoshop, 'document');
  assert.deepEqual([whole.width, whole.height, whole.scaled], [1666, 1120, false]);
  assert.deepEqual(whole.rgba, image.rgba);
  assert.deepEqual(calls.getPixels[0], { documentID: 7, sourceBounds: { left: 0, top: 0, right: 1666, bottom: 1120 },
    colorSpace: 'RGB', colorProfile: SRGB, componentSize: 8, applyAlpha: true });
  assert.deepEqual(calls.modal, [{ commandName: 'Read QR codes and barcodes' }]);
  const part = await readPixels(photoshop, 'selection');
  assert.deepEqual([part.width, part.height], [700, 1120]);
  assert.equal(calls.disposed, 2, 'each image data is disposed');

  const big = standIn({ width: 5000, height: 4000, rgb: new Uint8Array(5000 * 4000 * 3) });
  const scaled = await readPixels(big.photoshop, 'document');
  assert.equal(scaled.scaled, true);
  assert.deepEqual(big.calls.getPixels[0].targetSize, targetSize(5000, 4000));
  await assert.rejects(readPixels(big.photoshop, 'selection'), (error) => error.kind === 'no-selection');
  await assert.rejects(readPixels({ app: { activeDocument: null } }, 'document'), (error) => error.kind === 'no-document');
});

test('the result helpers name the codes and compare an expected text exactly', () => {
  const report = { detections: [
    { symbology: 'qr_code', content: { text: 'https://qrc-ai.com/76xMa' }, payload: { kind: 'url' } },
    { symbology: 'code128', content: { text: 'STOCK-4827' }, payload: { kind: 'text' } },
  ] };
  assert.deepEqual(describeDetections(report, 'STOCK-4827').map((row) => [row.format, row.matches]),
    [['QR Code', false], ['Code 128', true]]);
  assert.equal(finalState({ detections: [], trace: { budget_exhausted: true } }), 'inconclusive');
  assert.equal(imageFormat(new Uint8Array(fixture)), 'png');
});

test('the manifest is version 5, one panel, a file picker and https links, its icons in the plugin', async () => {
  const manifest = JSON.parse(readFileSync(join(HERE, 'src', 'manifest.json'), 'utf8'));
  const own = JSON.parse(readFileSync(join(HERE, 'package.json'), 'utf8'));
  assert.equal(manifest.manifestVersion, 5);
  assert.equal(manifest.version, own.version);
  assert.equal(manifest.id, '23049618');
  assert.equal(manifest.name, 'QR Code Barcode Scanner');
  assert.match(manifest.name, /^[A-Za-z0-9 ]+$/, 'Adobe rejects special characters in the public plugin name');
  assert.equal(manifest.entrypoints[0].label.default, manifest.name);
  assert.deepEqual(manifest.host, { app: 'PS', minVersion: '25.0.0' });
  // The file picker, and https pages of the browser: no network access, no other scheme, no file.
  assert.deepEqual(manifest.requiredPermissions,
    { localFileSystem: 'request', launchProcess: { schemes: ['https'], extensions: [] } });
  assert.deepEqual(manifest.entrypoints.map((entry) => [entry.type, entry.id]), [['panel', 'scanner']]);
  const { files } = await pluginFiles();
  const map = new Map(files.map(({ name, bytes }) => [name, bytes]));
  assert.deepEqual(map.get('icons/palm.png'), readFileSync(join(HERE, 'media/icons/icon-96.png')));
  assert.match(map.get('index.html').toString(), /<img src="icons\/palm.png" width="40" height="40" alt="">/);
  for (const [name, size] of [['icons/dark.png', 23], ['icons/dark@2x.png', 46], ['icons/light.png', 23], ['icons/light@2x.png', 46]]) {
    const icon = decodePng(map.get(name));
    assert.deepEqual([icon.width, icon.height], [size, size], name);
    const mask = decodePng(readFileSync(join(HERE, 'media', 'icons', `mask-${size}.png`)));
    const ink = name.includes('dark') ? 232 : 75;
    assert.equal(icon.rgba[3], 0, 'transparent corner');
    assert.ok(icon.rgba.some((value, index) => index % 4 === 3 && value === 255), 'visible mark');
    for (let i = 0; i < icon.rgba.length; i += 4) {
      assert.equal(icon.rgba[i + 3], mask.rgba[i + 3], `${name} preserves the palm silhouette`);
      if (icon.rgba[i + 3]) assert.deepEqual([...icon.rgba.slice(i, i + 3)], [ink, ink, ink], name);
    }
  }
  const planted = (name, bytes) => { const copy = new Map(map); copy.set(name, Buffer.from(bytes)); return copy; };
  assert.doesNotThrow(() => checkFiles(map, manifest));
  assert.throws(() => checkFiles(planted('.DS_Store', 'x'), manifest), BuildError);
  assert.throws(() => checkFiles(planted('index.js', 'const x = require("fs");\n__require("fs");'), manifest), /requires fs/);
  assert.throws(() => checkFiles(planted('index.js', 'new Worker("x.js")'), manifest), /Worker/);
  assert.throws(() => checkFiles(planted('index.html', '<script src="other.js"></script>'), manifest), /not in the plugin/);
  const index = map.get('index.js').toString('utf8');
  assert.deepEqual([...new Set([...index.matchAll(/__require\("([^"]+)"\)/g)].map((match) => match[1]))].sort(), HOST_MODULES);
  // Outside its comments the panel script holds the engine's licence addresses and the QR Code AI
  // pages of the region data, as plain text for openExternal; it has no way to request one.
  const pages = new Set(Object.values(regionalTools).flat().map(([, url]) => url));
  const addresses = index.replace(/\/\*[\s\S]*?\*\//g, '').match(/https?:\/\/[^\s"'`<>)\\]+/g) ?? [];
  const other = addresses.filter((url) => !pages.has(url)
    && !/^https?:\/\/(?:github\.com\/qrcode-ai-com|www\.apache\.org|www\.gnu\.org|fsf\.org|opensource\.org)/.test(url));
  assert.deepEqual(other, [], 'the panel script names no other address');
  const source = readFileSync(join(HERE, 'src/index.js'), 'utf8');
  assert.equal(source.match(/openExternal\(/g).length, 1, 'one call leaves the panel');
  assert.equal(source.match(/openTool\(/g).length, 2, 'its definition, and the click on a region link');
  assert.doesNotMatch(source, /location\s*=|window\.open|href/);
});

test('Marketplace uses the approved QR Code AI palm exports without re-encoding', () => {
  const icons = listingIcons();
  assert.deepEqual(Object.fromEntries(Object.entries(icons).map(([name, bytes]) => [name, sha256(bytes)])), {
    'icon-48.png': 'af222abcee9b89171078b0999caadf7089d7c39ff82297d012b6cc021f999eab',
    'icon-96.png': '3bfc3d0be8636e350221c41567d4851bd18f494e7ec745930d943c352a075b94',
    'icon-192.png': '1ad590e9e5ad844f9d2f2c0fb874b1b81653e23d774dcadccb5c21b1521d3995',
  });
  for (const [name, bytes] of Object.entries(icons)) {
    const { width, height, rgba } = decodePng(bytes);
    assert.equal(name, `icon-${width}.png`);
    assert.equal(height, width);
    assert.equal(rgba[3], 0, 'transparent corner');
    assert.equal(rgba[((height / 2) * width + width / 2) * 4 + 3], 255, 'opaque center');
  }
});

test('the zip holds dist/ at its root with the same bytes each time', async () => {
  assert.ok(existsSync(zipPath), 'run npm run build first');
  const zip = readFileSync(zipPath);
  const entries = readZip(zip);
  const names = [...entries.keys()];
  assert.equal(names[0], 'manifest.json');
  const onDisk = [...readdirSync(join(HERE, 'dist')).filter((name) => name !== 'icons'),
    ...readdirSync(join(HERE, 'dist', 'icons')).map((name) => `icons/${name}`)];
  assert.deepEqual([...names].sort(), onDisk.sort());
  for (const name of names) assert.equal(sha256(entries.get(name)), sha256(readFileSync(join(HERE, 'dist', name))), name);
  const { files } = await pluginFiles();
  assert.equal(sha256(writeZip(files)), sha256(zip), 'the same inputs give the same zip');
  const receipt = JSON.parse(readFileSync(join(HERE, 'build', 'build-receipt.json'), 'utf8'));
  const packed = JSON.parse(entries.get('manifest.json').toString('utf8'));
  assert.equal(packed.id, '23049618');
  assert.deepEqual(receipt.plugin, { id: packed.id, name: packed.name });
  assert.equal(receipt.zip.sha256, sha256(zip));
  assert.equal(receipt.engine.wasm_sha256, WASM_SHA256);
  const notice = entries.get('NOTICE.md').toString('utf8');
  assert.match(notice, /distributed under MIT AND Apache-2\.0 AND ISC/);
  assert.match(notice, /GS1 Barcode Syntax Dictionary/);
  assert.doesNotMatch(notice, /AGPL/);
  assert.match(notice, /5ea7888781268ca5be238836ed05b2b9926d6161/);
  assert.match(entries.get('LICENSE').toString('utf8'), /^MIT License\n/);
  assert.match(entries.get('LICENSE-APACHE-2.0').toString('utf8'), /Apache License/);
  assert.equal(entries.get('NOTICE').toString('utf8'), readFileSync(join(HERE, 'node_modules', ...'@qrcode-ai-com/qrcode-barcode-scanner-wasm'.split('/'), 'NOTICE'), 'utf8'));
});

test('the listing kit stays within Adobe\'s limits and names the plugin that was built', () => {
  const listing = readFileSync(join(HERE, 'LISTING.md'), 'utf8');
  const field = (name) => listing.match(new RegExp(`^\\| ${name} \\|[^|]*\\| \`([^\`]+)\``, 'm'))?.[1];
  const quotes = listing.split('\n\n').filter((block) => block.startsWith('> ')).map(
    (block) => block.replace(/^> ?/gm, ''),
  );
  const manifest = JSON.parse(readFileSync(join(HERE, 'src', 'manifest.json'), 'utf8'));
  assert.equal(field('Public plugin name'), manifest.name);
  assert.ok(field('Public plugin name').length <= 45);
  assert.match(manifest.name, /^[\x20-\x7e]+$/, 'the manifest name is ASCII');
  assert.doesNotMatch(field('Public plugin name'), /adobe|photoshop/i, 'no Adobe trademark in the name');
  assert.equal(field('Subtitle'), 'Check codes before printing');
  assert.ok(field('Subtitle').length <= 30, field('Subtitle'));
  assert.ok(field('Tags').length <= 300, field('Tags'));
  assert.equal(quotes.length, 3, 'the description, the version details and the note to reviewers');
  const [description, details, notes] = quotes;
  assert.equal(description, JSON.parse(readFileSync(join(HERE, 'listings.json'), 'utf8'))[0].description);
  assert.ok(description.length <= 5000);
  assert.match(listing, new RegExp(`\\*\\*Description\\*\\* \\(${description.length.toLocaleString('en-US')} characters\\)`));
  assert.ok(details.length <= 1000);
  assert.ok(notes.length <= 1000);
  assert.doesNotMatch(listing, /canva|figma/i, 'the listing names no competing product');
  assert.ok(existsSync(zipPath), 'run npm run build first');
  const zip = readFileSync(zipPath);
  assert.match(listing, new RegExp(`\\| SHA-256 \\| \`${sha256(zip)}\` \\|`), 'LISTING.md names the SHA-256 of the built zip');
  assert.match(listing, new RegExp(`\\| Size \\| ${zip.length.toLocaleString('en-US')} bytes`));
  assert.match(listing, new RegExp(`\\| Contents \\| ${readZip(zip).size} files`));
});

test('the engine starts and reads the fixture in a context shaped like UXP', async () => {
  const entry = join(HERE, 'test', 'engine-entry.js');
  const { code } = await bundle(entry);
  const refused = [];
  const refuse = (name) => () => { refused.push(name); throw new Error(`${name} is not used in UXP`); };
  const Wasm = { Module: WebAssembly.Module, Instance: WebAssembly.Instance, Memory: WebAssembly.Memory,
    Table: WebAssembly.Table, Global: WebAssembly.Global, CompileError: WebAssembly.CompileError,
    LinkError: WebAssembly.LinkError, RuntimeError: WebAssembly.RuntimeError,
    compile: refuse('WebAssembly.compile'), instantiate: refuse('WebAssembly.instantiate'),
    compileStreaming: refuse('WebAssembly.compileStreaming'), instantiateStreaming: refuse('WebAssembly.instantiateStreaming') };
  const context = vm.createContext({ console, setTimeout, WebAssembly: Wasm });
  for (const name of ['TextDecoder', 'TextEncoder', 'performance', 'Worker', 'fetch', 'atob']) {
    assert.equal(vm.runInContext(`typeof ${name}`, context), 'undefined', name);
  }
  vm.runInContext(code.toString('utf8'), context, { filename: 'engine-entry.js' });
  const engine = context.engine;
  const started = engine.startEngine();
  assert.equal(started.version, '0.16.0');
  assert.equal(started.engine.wasm_sha256, WASM_SHA256);
  assert.deepEqual([...started.polyfills], ['TextDecoder', 'TextEncoder', 'performance']);
  const image = decodePng(fixture);
  for (const profile of ['fast', 'frame', 'full']) {
    const report = JSON.parse(JSON.stringify(engine.scanPixels(image.rgba, image.width, image.height, profile, 20000)));
    assert.deepEqual(contents(report), EXPECTED, profile);
    assert.equal(report.trace.budget_exhausted, false);
    assert.equal(report.trace.engine_panics, 0);
    const fromFile = JSON.parse(JSON.stringify(engine.scanFile(new Uint8Array(fixture), profile, 20000)));
    assert.deepEqual(contents(fromFile), EXPECTED, `${profile} file`);
  }
  // Use the same selection boundaries as the reviewer exercise, including both quiet zones.
  for (const [left, right, expected] of [[0, 600, EXPECTED[0]], [600, image.width, EXPECTED[1]]]) {
    const selection = { left, top: 0, right, bottom: image.height };
    const { photoshop, calls } = standIn({ ...image, rgb: rgbOf(image), selection });
    const pixels = await readPixels(photoshop, 'selection');
    assert.equal(calls.disposed, 1);
    for (const profile of ['fast', 'frame', 'full']) {
      const report = JSON.parse(JSON.stringify(engine.scanPixels(pixels.rgba, pixels.width, pixels.height, profile, 20000)));
      assert.deepEqual(contents(report), [expected], profile + ' selection ' + left);
      assert.equal(report.trace.budget_exhausted, false);
      const [match] = describeDetections(report, expected[1]);
      const [mismatch] = describeDetections(report, 'STOCK-0001');
      assert.equal(match.matches, true);
      assert.equal(mismatch.matches, false);
    }
  }
  assert.throws(() => engine.scanFile(new TextEncoder().encode('not an image'), 'fast', 1000));
  assert.deepEqual(refused, [], 'no asynchronous WebAssembly call');
});

const COUNTED = ['hidden', 'result'];
const NUMBERS = Array.from({ length: 1000 }, (_, index) => index + 1);

test('every string is in every panel language, with its placeholders', () => {
  const manifest = JSON.parse(readFileSync(join(HERE, 'src/manifest.json'), 'utf8'));
  const labels = manifest.entrypoints[0].label;
  const html = readFileSync(join(HERE, 'src/index.html'), 'utf8');
  const picker = html.match(/<select id="language">([\s\S]*?)<\/select>/)[1];
  const offered = [...picker.matchAll(/value="([^"]+)"/g)].map((match) => match[1]);
  assert.deepEqual(offered, ['auto', ...Object.keys(locales)]);
  assert.equal(Object.keys(locales).length, 23);
  assert.deepEqual(readdirSync(join(HERE, 'src/locales')).sort(), Object.keys(locales).map((locale) => `${locale}.json`).sort());
  assert.equal(labels.default, locales.en.title);
  const vars = (text) => (text.match(/\{\w+\}/g) ?? []).sort();
  for (const [locale, strings] of Object.entries(locales)) {
    assert.equal(labels[locale.replace('-', '_')], strings.title, locale);
    assert.deepEqual(Object.keys(strings).sort(), Object.keys(locales.en).sort(), locale);
    const needed = [...new Set(NUMBERS.map((count) => pluralForm(locale, count)))].sort();
    for (const [key, entry] of Object.entries(strings)) {
      const counted = COUNTED.includes(key);
      assert.equal(typeof entry, counted ? 'object' : 'string', `${locale}.${key}`);
      // A new sentence with a count has to be added to COUNTED, with its plural forms.
      if (!counted) assert.deepEqual(vars(entry), vars(locales.en[key]).filter((name) => name !== '{count}'), `${locale}.${key}`);
      else assert.deepEqual(Object.keys(entry).sort(), needed, `${locale}.${key}`);
      for (const [form, text] of counted ? Object.entries(entry) : [['always', entry]]) {
        const at = `${locale}.${key}.${form}`;
        assert.ok(text.trim().length && text === text.trim(), at);
        assert.doesNotMatch(text, /[<>]|Adobe Express|Canva|\(\{count\}\)/, at);
        // Only a form for a single number, such as one or two in Arabic, can do without it.
        if (counted && NUMBERS.filter((count) => pluralForm(locale, count) === form).length > 1) assert.deepEqual(vars(text), ['{count}'], at);
      }
    }
    assert.match(strings.source, / · MIT AND Apache-2\.0 AND ISC$/, locale);
    assert.match(strings.tools, /qrcode-ai\.com/, locale);
    // A sentence left in English would pass the checks above.
    if (locale !== 'en') {
      const kept = Object.keys(strings).filter((key) => strings[key] === locales.en[key]);
      assert.ok(kept.every((key) => ['document', 'url', 'contact', 'sms', 'text', 'title'].includes(key)), `${locale}: ${kept}`);
    }
  }
  for (const [, key, value] of html.matchAll(/data-i18n="([^"]+)">([^<]+)</g)) assert.equal(value, locales.en[key], key);
  const code = readFileSync(join(HERE, 'src/index.js'), 'utf8');
  for (const [, key] of code.matchAll(/\bt\('(\w+)'/g)) assert.ok(locales.en[key], key);
});

test('the panel follows the language of Photoshop, and falls back to English', () => {
  for (const [input, expected] of [['en_US', 'en'], ['en_GB', 'en'], ['de_DE', 'de'], ['fr_FR', 'fr'], ['fr_CA', 'fr'],
    ['fr_MA', 'fr'], ['ja_JP', 'ja'], ['ko_KR', 'ko'], ['es_ES', 'es'], ['es_MX', 'es'], ['pt_BR', 'pt-BR'], ['pt_PT', 'pt-BR'],
    ['nb_NO', 'nb'], ['no_NO', 'nb'], ['hu_HU', 'hu'], ['uk_UA', 'uk'], ['zh_CN', 'zh-CN'], ['zh_TW', 'zh-TW'],
    ['zh_Hant_HK', 'zh-TW'], ['zh', 'zh-CN'], ['ar_AE', 'ar'], ['he_IL', 'he'], ['en_AE', 'en'], ['en_IL', 'en'],
    ['ro_RO', 'en'], ['xx', 'en'], ['constructor', 'en'], ['', 'en'], [null, 'en'], [undefined, 'en']]) {
    assert.equal(resolveLocale(input), expected, String(input));
  }
  for (const locale of Object.keys(locales)) assert.equal(resolveLocale(locale), locale);
  assert.equal(translate('en', 'readError', { detail: '$& {count} <text>' }),
    'Photoshop could not read the pixels. $& {count} <text>');
  assert.throws(() => translate('en', 'nothing'), /Unknown translation key/);
});

test('a count takes the plural form of its language, as Intl would choose it', () => {
  for (const locale of Object.keys(locales)) {
    const rules = new Intl.PluralRules(locale);
    for (const count of NUMBERS) assert.equal(pluralForm(locale, count), rules.select(count), `${locale} ${count}`);
  }
  const read = (locale, ...counts) => counts.map((count) => translate(locale, 'result', { count }));
  assert.deepEqual(read('en', 1, 2), ['1 code found', '2 codes found']);
  assert.deepEqual(read('fr', 1, 2), ['1 code détecté', '2 codes détectés']);
  assert.deepEqual(read('pl', 1, 3, 5, 22), ['Znaleziono 1 kod', 'Znaleziono 3 kody', 'Znaleziono 5 kodów', 'Znaleziono 22 kody']);
  assert.deepEqual(read('ru', 1, 3, 11, 21), ['Найден 1 код', 'Найдено 3 кода', 'Найдено 11 кодов', 'Найден 21 код']);
  assert.deepEqual(read('ar', 1, 2, 3, 11, 100), ['عُثر على رمز واحد', 'عُثر على رمزين', 'عُثر على 3 رموز', 'عُثر على 11 رمزًا', 'عُثر على 100 رمز']);
});

test('texts carry the direction of their own script, and a size keeps width before height', () => {
  assert.deepEqual(Object.keys(locales).filter((locale) => direction(locale) === 'rtl'), ['ar', 'he']);
  for (const locale of Object.keys(locales)) assert.equal(textDirection(locales[locale].title), direction(locale), locale);
  for (const [text, expected] of [['https://qrc-ai.com/76xMa', 'ltr'], ['STOCK-4827', 'ltr'], ['4827', 'ltr'], ['', 'ltr'],
    ['شحنة 4827', 'rtl'], ['4827 שלום', 'rtl'], ['ABC שלום', 'ltr'], ['日本語 שלום', 'ltr'], ['Привет', 'ltr'], ['\ufedd', 'rtl']]) {
    assert.equal(textDirection(text), expected, text);
  }
  assert.equal(pixelSize('en', 800, 1120), '800 × 1120 px');
  for (const locale of ['ar', 'he']) {
    assert.equal(pixelSize(locale, 800, 1120), '\u200e800 × 1120 px');
    assert.match(locales[locale].scaled, /\u200e\{width\} × \{height\}/);
  }
});

test('the QR Code AI links are in the region of the reader, else in the language, else in English', () => {
  for (const [host, region] of [['fr_CA', 'fr-CA'], ['fr_MA', 'fr-FR'], ['es_MX', 'es-MX'], ['es_AR', 'es-MX'], ['en_GB', 'en-GB'],
    ['en_AU', 'en-GB'], ['en_CA', 'en-US'], ['en_AE', 'en-US'], ['nb_NO', 'no-NO'], ['zh_Hant_HK', 'zh-TW'], ['bn_IN', 'en-US'],
    ['xx', 'en-US'], [undefined, 'en-US']]) {
    assert.equal(webTools('auto', host).region, region, String(host));
    assert.equal(webTools('auto', host).links, regionalTools[region]);
  }
  assert.equal(webTools('fr', 'fr_CA').region, 'fr-CA', 'the region of Photoshop is kept in its own language');
  assert.equal(webTools('fr', 'en_US').region, 'fr-FR');
  assert.equal(webTools('en', 'en_AE').region, 'en-US', 'a chosen language has its own region');
  assert.equal(webTools('nb', 'en_US').region, 'no-NO');
  for (const locale of Object.keys(locales)) {
    const { region, links } = webTools(locale, 'xx');
    assert.equal(links.length, 9, locale);
    for (const [label, url] of links) {
      assert.ok(label.trim() && `${url}/`.startsWith(`https://qrcode-ai.com/${region}/`), url);
      assert.equal(new URL(url).href, url);
      assert.equal(new URL(url).search, '');
    }
  }
});

test('the store texts match the panel titles and carry the QR Code AI pages of their region', () => {
  const listings = JSON.parse(readFileSync(join(HERE, 'listings.json'), 'utf8'));
  assert.equal(listings.length, 20);
  for (const { code, region, title, subtitle, description } of listings) {
    assert.equal(title, locales[code].title);
    assert.ok(title.length <= 45 && subtitle.length <= 30 && description.length <= 5000, code);
    const links = webTools(code, region).links.map(([, url]) => url);
    // The Photoshop guides exist in English only: the other languages open their list of guides.
    const guide = code === 'en' ? 'integrations/photoshop' : 'integrations';
    const written = description.match(/https:\/\/[^\s]+/g);
    // The nine pages of the panel, with the guide for Photoshop itself in English, and two generators more.
    const pages = links.map((url) => url.replace(/integrations$/, guide));
    assert.deepEqual(pages.filter((url) => !written.includes(url)), [], code);
    assert.equal(written.length, 11, code);
    assert.ok(written.every((url) => pages.includes(url) || url.startsWith(`${links[4]}/`) || url.startsWith(`${links[5]}/`)), code);
    assert.equal(written.at(-1), `https://qrcode-ai.com/${region}`, 'the home page comes last');
    assert.doesNotMatch(description, /canva|figma/i, code);
  }
});
