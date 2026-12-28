// SPDX-License-Identifier: MIT
// Node unit tests, no browser: the result and image helpers, the controller driven by fake Canva
// functions (the selection of @canva/design and getTemporaryUrl of @canva/asset) with the real
// engine inlined by integrations/wasm-inline, the strings for translation, the manifest, and the
// built dist/app.js (run `npm run build` first).
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath, pathToFileURL } from 'node:url';
// The parser react-intl and the FormatJS command use, installed with them by the lockfile.
import { TYPE, parse } from '@formatjs/icu-messageformat-parser';
import { createIntl } from 'react-intl';
import { writeInline } from '../../wasm-inline/inline.mjs';
import { BUDGET_MS, MAX_IMAGES, createScanner } from '../src/controller.js';
import { ImageReadError, MAX_BYTES, SUPPORTED, imageFormat, readImage } from '../src/image.js';
import {
  combinedState, describeDetections, fileSize, finalState, hasLink, progressValue, ranOutOfTime, reportText,
  symbologyName, visibleText,
} from '../src/results.js';

const HERE = resolve(fileURLToPath(new URL('..', import.meta.url)));
const ROOT = resolve(HERE, '..', '..');
const EXPECTED = [['code128', 'STOCK-4827'], ['qr_code', 'https://qrc-ai.com/76xMa']];
const WASM_SHA256 = 'f210687f005d8240f82f1064db82ab375effd4f8b6d0a587ea07c0dae42b0df7';
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
const sha256 = (bytes) => createHash('sha256').update(bytes).digest('hex');
const scratch = (name) => mkdtempSync(join(tmpdir(), `qrscan-canva-${name}-`));
const contents = (report) => report.detections.map((row) => [row.symbology, row.content.text]).sort();

const fixturePath = execFileSync('python3', [join(ROOT, 'scripts/destination-acceptance.py'), 'stage',
  scratch('fixture')], { encoding: 'utf8' }).trim();
const fixture = new Uint8Array(readFileSync(fixturePath));

// The engine the bundle carries, as Node loads it: the same inlined module and the same calls.
const inlinePath = join(scratch('engine'), 'engine.inline.mjs');
writeInline(HERE, inlinePath);
const inlined = await import(pathToFileURL(inlinePath).href);
const engine = {
  load: async () => { await inlined.initInline(); return inlined.version(); },
  scan: (bytes, profile, budgetMs) => inlined.scan_image(bytes, profile, undefined, undefined, budgetMs),
};

/** A fake of the two Canva functions the controller calls, with a selection the test changes. */
function fakeCanva(files) {
  const calls = { registered: [], urls: [], fetched: [] };
  let onChange = null;
  const canva = {
    selection: {
      registerOnChange(options) {
        calls.registered.push(options.scope);
        onChange = options.onChange;
        return () => { onChange = null; };
      },
    },
    async getTemporaryUrl(options) {
      calls.urls.push(options);
      return { url: `https://canva-temporary.example.com/${options.ref}` };
    },
  };
  const fetchImpl = async (url, init) => {
    calls.fetched.push({ url, init });
    const name = url.split('/').pop();
    if (!Object.hasOwn(files, name)) return new Response(null, { status: 404 });
    return new Response(files[name], { status: 200 });
  };
  const select = (refs) => onChange({
    count: refs.length,
    read: async () => ({ contents: refs.map((ref) => ({ ref })), save: async () => {} }),
  });
  return { canva, fetchImpl, calls, select, listening: () => onChange !== null };
}

const png = (size = 64) => {
  const bytes = new Uint8Array(size);
  bytes.set([0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]);
  return bytes;
};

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

test('image formats are told apart by their first bytes', () => {
  assert.equal(imageFormat(fixture), 'png');
  assert.equal(imageFormat(new Uint8Array([0xFF, 0xD8, 0xFF, 0xE0, 0, 0, 0, 0, 0, 0, 0, 0])), 'jpeg');
  assert.equal(imageFormat(new TextEncoder().encode('RIFF\0\0\0\0WEBPVP8 ')), 'webp');
  assert.equal(imageFormat(new TextEncoder().encode('GIF89a\0\0\0\0\0\0')), 'gif');
  assert.equal(imageFormat(new TextEncoder().encode('<?xml version="1.0"?><svg xmlns="x"/>')), 'svg');
  assert.equal(imageFormat(new TextEncoder().encode('\0\0\0\x18ftypheic\0\0\0\0')), 'heic');
  assert.equal(imageFormat(new TextEncoder().encode('\0\0\0\x18ftypavif\0\0\0\0')), 'avif');
  assert.equal(imageFormat(new Uint8Array([0x49, 0x49, 0x2A, 0, 0, 0, 0, 0, 0, 0, 0, 0])), 'tiff');
  assert.equal(imageFormat(new Uint8Array(4)), 'unknown');
  assert.equal(imageFormat('not bytes'), 'unknown');
});

test('readImage fetches with CORS and no credentials, and refuses what the engine cannot read', async () => {
  const seen = [];
  const ok = await readImage('https://a.example.com/x', async (url, init) => {
    seen.push(init);
    return new Response(fixture, { status: 200 });
  });
  assert.equal(ok.format, 'png');
  assert.equal(ok.bytes.length, fixture.length);
  assert.deepEqual(seen, [{ mode: 'cors', credentials: 'omit', cache: 'no-store', signal: undefined }]);
  const refused = async (fetchImpl, kind, detail) => {
    await assert.rejects(readImage('https://a.example.com/x', fetchImpl),
      (error) => error instanceof ImageReadError && error.kind === kind && error.detail === detail);
  };
  await refused(async () => new Response(null, { status: 403 }), 'http', 403);
  await refused(async () => { throw new TypeError('Failed to fetch'); }, 'network', 'Failed to fetch');
  await refused(async () => ({ ok: true, headers: new Headers(), arrayBuffer: async () => { throw new TypeError('network error'); } }),
    'network', 'network error');
  await refused(async () => new Response('<svg xmlns="http://www.w3.org/2000/svg"></svg>     '),
    'unsupported', 'svg');
  await refused(async () => new Response(png(), { headers: { 'content-length': String(40 * 1024 * 1024) } }),
    'too-large', 40 * 1024 * 1024);
});

test('result rows show hidden characters and compare an expected text exactly', () => {
  assert.deepEqual(visibleText('a‮b​c'), { shown: 'a⟨U+202E⟩b⟨U+200B⟩c', hidden: 2 });
  const report = { detections: [
    { symbology: 'qr_code', content: { text: 'https://qrc-ai.com/76xMa', charset: 'utf-8' }, payload: { kind: 'url' } },
    { symbology: 'code128', content: { text: 'STOCK-4827', charset: 'iso-8859-1' }, payload: { kind: 'text' } },
    { symbology: 'future_code', content: { text: 'x', charset: 'unknown' }, payload: { kind: 'future' } },
  ] };
  const rows = describeDetections(report, 'STOCK-4827');
  assert.deepEqual(rows.map((row) => [row.format, row.kind, row.matches, row.lossy]), [
    ['QR Code', 'url', false, false], ['Code 128', 'text', true, false], ['future_code', 'text', false, true],
  ]);
  assert.deepEqual(describeDetections(report).map((row) => row.matches), [null, null, null]);
  assert.equal(describeDetections(report, 'stock-4827')[1].matches, false, 'case matters');
  assert.equal(finalState({ detections: [], trace: { budget_exhausted: true } }), 'inconclusive');
  assert.equal(finalState({ detections: [], trace: { budget_exhausted: false } }), 'empty');
  assert.equal(combinedState([{ report: null }, { report }]), 'result');
  assert.equal(combinedState([{ report: null }]), 'error');
  assert.equal(ranOutOfTime({ detections: [{}], trace: { budget_exhausted: true } }), true, 'codes found, yet not all of them');
  assert.equal(ranOutOfTime({ detections: [{}], trace: { budget_exhausted: false } }), false);
  assert.equal(ranOutOfTime(null), false);
  assert.equal(hasLink(report), true);
  assert.equal(hasLink({ detections: [{ payload: { kind: 'gs1_digital_link' } }] }), true);
  assert.equal(hasLink({ detections: report.detections.slice(1) }), false, 'no link, no advice about links');
  assert.equal(hasLink(null), false);
});

test('file sizes and the progress of a scan are numbers a person can read', () => {
  assert.deepEqual(fileSize(1), { unit: 'kilobyte', value: 1 });
  assert.deepEqual(fileSize(31_000), { unit: 'kilobyte', value: 31 });
  assert.deepEqual(fileSize(1024 * 1024), { unit: 'megabyte', value: 1 });
  assert.deepEqual(fileSize(2_500_000), { unit: 'megabyte', value: 2.4 });
  assert.deepEqual(fileSize(MAX_BYTES), { unit: 'megabyte', value: 32 }, 'the limit the panel states');
  const steps = [];
  for (const image of [1, 2, 3]) for (const step of ['start', 'download', 'read']) steps.push(progressValue({ image, total: 3, step }));
  assert.deepEqual(steps, [3, 7, 17, 37, 40, 50, 70, 73, 83]);
  assert.deepEqual(steps, [...steps].sort((a, b) => a - b), 'the bar never goes back');
});

test('the printed report rounds measurements to one decimal and keeps decoded values', () => {
  const report = {
    detections: [{
      corners: [{ x: 69.7292, y: 78 }],
      content: { text: 'geo:48.85837,2.29448' },
      payload: { kind: 'geo', lat: 48.85837, lon: 2.29448 },
    }],
    score: null,
    trace: { stages: [{ stage: 'deep', ms: 620.8000000000001 }], total_ms: 5793.5, budget_exhausted: false },
    versions: { scanner: '0.16.0', pipeline: 7 },
  };
  assert.deepEqual(JSON.parse(reportText(report)), {
    detections: [{
      corners: [{ x: 69.7, y: 78 }],
      content: { text: 'geo:48.85837,2.29448' },
      payload: { kind: 'geo', lat: 48.85837, lon: 2.29448 },
    }],
    score: null,
    trace: { stages: [{ stage: 'deep', ms: 620.8 }], total_ms: 5793.5, budget_exhausted: false },
    versions: { scanner: '0.16.0', pipeline: 7 },
  });
  assert.equal(report.trace.stages[0].ms, 620.8000000000001, 'the scan report itself is not changed');
});

test('the controller listens to image selections and reads the fixture in fast, frame and full', async () => {
  const host = fakeCanva({ 'img-1': fixture });
  const scanner = createScanner({ canva: host.canva, engine, fetchImpl: host.fetchImpl });
  assert.deepEqual(host.calls.registered, ['image'], 'one registration, scope image');
  assert.equal(await scanner.loaded, true);
  assert.equal(scanner.getState().phase, 'ready');
  assert.equal(scanner.getState().engineVersion, '0.16.0');
  await scanner.scan('full');
  assert.deepEqual(scanner.getState().error, { kind: 'no-selection' }, 'nothing selected yet');
  host.select(['img-1']);
  assert.equal(scanner.getState().selected, 1);
  for (const profile of ['fast', 'frame', 'full']) {
    await scanner.scan(profile);
    const state = scanner.getState();
    assert.equal(state.phase, 'result', profile);
    assert.equal(state.profile, profile);
    assert.equal(state.items.length, 1);
    const [item] = state.items;
    assert.equal(item.format, 'png');
    assert.deepEqual(contents(item.report), EXPECTED, `${profile}: the two exact payloads`);
    assert.equal(item.report.trace.budget_exhausted, false);
    assert.equal(item.report.trace.engine_panics, 0);
  }
  assert.deepEqual(host.calls.urls.at(-1), { type: 'image', ref: 'img-1' });
  const { signal, ...init } = host.calls.fetched.at(-1).init;
  assert.deepEqual(init, { mode: 'cors', credentials: 'omit', cache: 'no-store' });
  assert.ok(signal instanceof AbortSignal && !signal.aborted, 'the download can be stopped');
  assert.equal(scanner.getState().scan, 4);
  scanner.dispose();
  assert.equal(host.listening(), false, 'dispose stops listening to the selection');
});

test('selecting a design image discards an unfinished sample scan', async () => {
  const host = fakeCanva({});
  const sample = readFileSync(join(HERE, 'examples', 'packing-label', 'preview.webp'));
  const sampleUrl = `data:image/webp;base64,${sample.toString('base64')}`;
  let release;
  const response = new Promise((resolveResponse) => { release = resolveResponse; });
  let started;
  const reading = new Promise((resolveStarted) => { started = resolveStarted; });
  const scanner = createScanner({
    canva: host.canva,
    engine,
    fetchImpl: (url) => {
      assert.equal(url, sampleUrl);
      started();
      return response;
    },
  });
  const pending = scanner.scan('fast', sampleUrl);
  await reading;
  host.select(['a-design-image']);
  release(new Response(sample));
  await pending;
  assert.equal(scanner.getState().phase, 'ready');
  assert.equal(scanner.getState().selected, 1);
  assert.deepEqual(scanner.getState().items, []);
  assert.deepEqual(host.calls.urls, []);
  scanner.dispose();
});

test('the controller reads at most five images and keeps going past one that fails', async () => {
  const files = { good: fixture, svg: new TextEncoder().encode('<svg xmlns="http://www.w3.org/2000/svg"/>    ') };
  const host = fakeCanva(files);
  const scanner = createScanner({ canva: host.canva, engine, fetchImpl: host.fetchImpl });
  await scanner.loaded;
  host.select(['svg', 'missing', 'good', 'good', 'good', 'good', 'good']);
  await scanner.scan('frame');
  const state = scanner.getState();
  assert.equal(MAX_IMAGES, 5);
  assert.equal(state.items.length, 5);
  assert.deepEqual(state.items.slice(0, 2).map((item) => item.error), [
    { kind: 'unsupported', detail: 'svg' }, { kind: 'http', detail: 404 },
  ]);
  assert.equal(state.phase, 'result');
  assert.deepEqual(contents(state.items[2].report), EXPECTED);
  host.select(['svg']);
  await scanner.scan('fast');
  assert.equal(scanner.getState().phase, 'error');
  assert.deepEqual(scanner.getState().error, { kind: 'unsupported', detail: 'svg' });
  await assert.rejects(scanner.scan('slow'), /unknown profile/);
});

test('an engine that cannot load leaves the panel in a stated error', async () => {
  const host = fakeCanva({});
  const scanner = createScanner({
    canva: host.canva,
    engine: { load: async () => { throw new Error('WebAssembly is not allowed'); }, scan: () => null },
    fetchImpl: host.fetchImpl,
  });
  assert.equal(await scanner.loaded, false);
  assert.deepEqual(scanner.getState().error, { kind: 'engine', detail: 'WebAssembly is not allowed' });
  assert.equal(BUDGET_MS, 20000);
});

test('a scan after a failed start starts the engine again', async () => {
  const host = fakeCanva({ good: fixture });
  let starts = 0;
  const scanner = createScanner({
    canva: host.canva,
    engine: { ...engine, load: async () => { starts += 1; if (starts === 1) throw new Error('out of memory'); return engine.load(); } },
    fetchImpl: host.fetchImpl,
  });
  assert.equal(await scanner.loaded, false);
  assert.equal(scanner.getState().phase, 'error');
  host.select(['good']);
  assert.equal(scanner.getState().phase, 'error', 'the message stays until it is closed or a scan starts');
  await scanner.scan('fast');
  assert.equal(starts, 2);
  assert.equal(scanner.getState().phase, 'result');
  assert.deepEqual(contents(scanner.getState().items[0].report), EXPECTED);
  await scanner.scan('fast');
  assert.equal(starts, 2, 'a started engine is kept');
  scanner.dispose();
});

test('Cancel stops the download, keeps nothing of the scan and leaves the panel ready to scan again', async () => {
  const host = fakeCanva({ good: fixture });
  let slow;
  const waiting = new Promise((resolve) => { slow = resolve; });
  let scans = 0;
  const scanner = createScanner({
    canva: host.canva,
    engine: { ...engine, scan: (...args) => { scans += 1; return engine.scan(...args); } },
    fetchImpl: (url, init) => (url.endsWith('/slow') ? new Promise((resolve, reject) => {
      init.signal.addEventListener('abort', () => reject(init.signal.reason));
      slow(init.signal);
    }) : host.fetchImpl(url, init)),
  });
  await scanner.loaded;
  const seen = [];
  scanner.subscribe(() => { const { phase, progress } = scanner.getState(); seen.push([phase, progress?.image, progress?.total, progress?.step]); });
  host.select(['good', 'slow', 'good']);
  const pending = scanner.scan('fast');
  assert.equal(scanner.getState().phase, 'scanning', 'the panel answers the click at once');
  const signal = await waiting;
  assert.equal(scans, 1, 'the first image was read');
  assert.equal(signal.aborted, false);
  scanner.cancel();
  assert.equal(signal.aborted, true, 'the download is stopped');
  const canceled = scanner.getState();
  assert.equal(canceled.phase, 'canceled');
  assert.deepEqual([canceled.items, canceled.progress, canceled.error], [[], null, null]);
  await pending;
  assert.equal(scanner.getState(), canceled, 'nothing of the canceled scan comes back');
  assert.equal(scans, 1, 'the third image is not read');
  assert.deepEqual(seen, [['ready', undefined, undefined, undefined], ['scanning', 1, 3, 'start'], ['scanning', 1, 3, 'download'],
    ['scanning', 1, 3, 'read'], ['scanning', 2, 3, 'download'], ['canceled', undefined, undefined, undefined]]);
  scanner.cancel();
  assert.equal(scanner.getState(), canceled, 'there is nothing left to cancel');
  host.select(['good']);
  await scanner.scan('fast');
  assert.equal(scanner.getState().phase, 'result');
  scanner.dispose();
});

for (const [name, images] of [['the only image', ['good']], ['the first of two images', ['good', 'good']]]) {
  test(`a click on Cancel while the engine works on ${name} is honored as soon as it is done`, async () => {
    const host = fakeCanva({ good: fixture });
    let scans = 0;
    const scanner = createScanner({
      canva: host.canva,
      engine: { ...engine, scan: (...args) => {
        scans += 1;
        setTimeout(() => scanner.cancel(), 0); // the browser runs the click when the engine returns
        return engine.scan(...args);
      } },
      fetchImpl: host.fetchImpl,
    });
    await scanner.loaded;
    host.select(images);
    const phases = [];
    scanner.subscribe(() => phases.push(scanner.getState().phase));
    await scanner.scan('fast');
    assert.equal(scanner.getState().phase, 'canceled');
    assert.ok(!phases.includes('result'), 'the canceled result is never shown');
    assert.deepEqual(scanner.getState().items, []);
    assert.equal(scans, 1);
    scanner.dispose();
  });
}

test('every message can be closed: an error, an unfinished scan, and one image of several', async () => {
  const cut = { detections: [], trace: { budget_exhausted: true } };
  const files = { good: fixture, svg: new TextEncoder().encode('<svg xmlns="http://www.w3.org/2000/svg"/>    ') };
  const host = fakeCanva(files);
  let report = null;
  const scanner = createScanner({
    canva: host.canva, engine: { ...engine, scan: (...args) => report ?? engine.scan(...args) }, fetchImpl: host.fetchImpl,
  });
  await scanner.loaded;
  host.select(['svg']);
  await scanner.scan('fast');
  assert.equal(scanner.getState().phase, 'error');
  scanner.dismiss();
  assert.deepEqual([scanner.getState().phase, scanner.getState().items, scanner.getState().error], ['ready', [], null]);
  assert.equal(scanner.getState().selected, 1, 'the selection stays');

  report = cut;
  host.select(['good']);
  await scanner.scan('full');
  assert.equal(scanner.getState().phase, 'inconclusive');
  scanner.dismiss();
  assert.equal(scanner.getState().phase, 'ready');

  report = null;
  host.select(['svg', 'good', 'gone']);
  await scanner.scan('fast');
  scanner.dismiss(0);
  const state = scanner.getState();
  assert.equal(state.phase, 'result', 'the codes stay');
  assert.deepEqual(state.items.map((item) => item.dismissed), [true, false, false]);
  assert.deepEqual(contents(state.items[1].report), EXPECTED);

  host.select(['svg', 'gone']);
  await scanner.scan('fast');
  scanner.dismiss(1);
  assert.equal(scanner.getState().phase, 'error', 'one message is still open');
  scanner.dismiss(0);
  assert.equal(scanner.getState().phase, 'ready');
  scanner.dispose();
});

test('an image Canva does not hand over is reported as such, and the other images are read', async () => {
  const host = fakeCanva({ good: fixture });
  const { getTemporaryUrl } = host.canva;
  host.canva.getTemporaryUrl = async (options) => {
    if (options.ref === 'lost') throw new Error('not found');
    return getTemporaryUrl(options);
  };
  const scanner = createScanner({ canva: host.canva, engine, fetchImpl: host.fetchImpl });
  await scanner.loaded;
  host.select(['lost', 'good']);
  await scanner.scan('fast');
  assert.deepEqual(scanner.getState().items[0].error, { kind: 'selection', detail: 'not found' });
  assert.deepEqual(contents(scanner.getState().items[1].report), EXPECTED);
  scanner.dispose();
});

test('the design editor requests read access to the selection and its private image', () => {
  const manifest = JSON.parse(readFileSync(join(HERE, 'canva-app.json'), 'utf8'));
  assert.deepEqual(manifest.runtime.permissions, [
    { name: 'canva:design:content:read', type: 'mandatory' },
    { name: 'canva:asset:private:read', type: 'mandatory' },
  ]);
  assert.deepEqual(manifest.intent, { design_editor: { enrolled: true } });
});

test('dist/app.js is one file under 5 MB with the engine inside and nothing loaded from elsewhere', () => {
  const path = join(HERE, 'dist', 'app.js');
  assert.ok(existsSync(path), 'run npm run build first');
  const code = readFileSync(path, 'utf8');
  assert.ok(code.length <= 5_000_000, `${code.length} bytes`);
  const { version } = JSON.parse(readFileSync(join(HERE, 'package.json'), 'utf8'));
  assert.ok(code.startsWith(`/*! QR Barcode Scanner for Canva ${version}, by QR Code AI.`));
  assert.match(code, /the scanner engine 0\.16\.0 \(MIT AND\n \* Apache-2\.0 AND ISC, with its GS1 NOTICE\)/, 'the banner names the engine licenses');
  assert.match(code, /QR Code & Barcode Scanner engine 0\.16\.0/, 'the engine license banner is kept');
  assert.match(code, /License of this part: MIT AND Apache-2\.0 AND ISC;/, 'the engine banner names its licenses');
  // Code built from text, a worker or a module loaded from elsewhere would break under Canva's
  // policy: these strings must not appear in the bundle.
  for (const needle of ['import.meta', '_bg.wasm', 'new Worker', 'importScripts', 'eval(']) {
    assert.equal(code.includes(needle), false, needle);
  }
  const base64 = /"([A-Za-z0-9+/]{2900000,}={0,2})"/.exec(code)?.[1] ?? /'([A-Za-z0-9+/]{2900000,}={0,2})'/.exec(code)?.[1];
  assert.ok(base64, 'the inlined module');
  assert.equal(sha256(Buffer.from(base64, 'base64')), WASM_SHA256);
  const receipt = JSON.parse(readFileSync(join(HERE, 'build', 'build-receipt.json'), 'utf8'));
  assert.equal(receipt.app.sha256, sha256(Buffer.from(code)));
  assert.equal(receipt.engine.wasm_sha256, WASM_SHA256);
});

test('dist/app.js ends with the license text of every package it holds', () => {
  const code = readFileSync(join(HERE, 'dist', 'app.js'), 'utf8');
  const receipt = JSON.parse(readFileSync(join(HERE, 'build', 'build-receipt.json'), 'utf8'));
  const start = code.lastIndexOf('/*! Licenses of the parts of this file');
  assert.ok(start > 0 && code.trimEnd().endsWith('*/'), 'one closing comment at the end');
  const footer = code.slice(start);
  assert.equal(footer.indexOf('*/'), footer.length - 3, 'the footer is one comment');
  const names = receipt.bundled.map((item) => item.name);
  for (const name of ['@qrcode-ai-com/qrcode-barcode-scanner-wasm', '@canva/app-ui-kit', '@canva/design',
    '@canva/asset', '@canva/intents', '@canva/app-i18n-kit', 'react', 'react-dom',
    'react-intl']) {
    assert.ok(names.includes(name), name);
  }
  for (const item of receipt.bundled) {
    assert.ok(footer.includes(`${item.name} ${item.version} (${item.license})`), item.name);
  }
  assert.ok(footer.includes('==== @qrcode-ai-com/qrcode-barcode-scanner-wasm 0.16.0 (MIT AND Apache-2.0 AND ISC)'), 'the engine is MIT AND Apache-2.0 AND ISC');
  assert.ok(footer.includes('GS1 Barcode Syntax Dictionary'), 'the engine NOTICE is kept');
  assert.equal(footer.includes('GNU AFFERO GENERAL PUBLIC LICENSE'), false, 'no AGPL part');
  for (const phrase of ['Copyright (c) 2026 SuperNovae Studio', 'Apache License', 'Canva Pty Ltd',
    'You must only use the Software Components and any Derivative on the Canva']) {
    assert.ok(footer.includes(phrase), phrase);
  }
});

test('dist/messages_en.json holds every string with a description, under Canva\'s limits', () => {
  const messages = JSON.parse(readFileSync(join(HERE, 'dist', 'messages_en.json'), 'utf8'));
  const source = readFileSync(join(HERE, 'src', 'messages.js'), 'utf8');
  const ids = [...source.matchAll(/id: '([a-z0-9_.]+)'/g)].map((match) => match[1]);
  assert.deepEqual(Object.keys(messages).sort(), [...new Set(ids)].sort());
  assert.equal(new Set(ids).size, ids.length, 'ids are unique');
  assert.ok(ids.length <= 500);
  // Formats and the size limit are stated before a scan, and again in the messages about them.
  for (const id of ['scanner.formats', 'scanner.formats.none', 'scanner.error.unsupported', 'scanner.error.unknown']) {
    for (const format of SUPPORTED) assert.ok(messages[id].defaultMessage.includes(format.toUpperCase()), `${id} ${format}`);
  }
  for (const id of ['scanner.formats', 'scanner.formats.none', 'scanner.error.too_large']) {
    assert.match(messages[id].defaultMessage, /\{size\}/, id);
  }
  for (const [id, { defaultMessage, description }] of Object.entries(messages)) {
    assert.ok(defaultMessage.length > 0 && defaultMessage.length < 500, id);
    assert.ok(description.length > 0 && description.length < 500, id);
    // Canva's writing guidelines: no jargon, no exclamation mark; a straight apostrophe is an ICU escape.
    assert.doesNotMatch(defaultMessage, /['!]|status|error|failed/i, id);
  }
});

// What each placeholder of the strings stands for. A new placeholder has to be added here, so a
// number cannot reach the panel without a decision about its plural.
//   count     a number of things: the message has a form for one and a form for the others
//   position  a rank or a part, such as image 2 of 5: the word beside it does not change with it
//   text      a word, a name, a version, or a size already written with its unit
const PLACEHOLDERS = {
  count: 'count', max: 'count', seconds: 'count', total: 'count',
  number: 'position', scanned: 'position',
  size: 'text', format: 'text', kind: 'text', version: 'text',
};
// Plural messages that do not show their number: a button, and the only image of a scan.
const WITHOUT_NUMBER = { 'scanner.scan': ['one', 'other'], 'scanner.scanning': ['one'] };

/** The placeholders of a message, from FormatJS's own parser, with the forms they are nested in. */
function placeholders(parts, inside = null) {
  return parts.flatMap((part) => {
    if (part.type === TYPE.literal || part.type === TYPE.pound) return [];
    const own = [{ ...part, inside }];
    if (!part.options) return own;
    return [...own, ...Object.values(part.options).flatMap((option) => placeholders(option.value, part.value))];
  });
}

test('every count of the strings has a singular and a plural form for the translators', () => {
  const strings = JSON.parse(readFileSync(join(HERE, 'dist', 'messages_en.json'), 'utf8'));
  const wrong = [];
  for (const [id, { defaultMessage, description }] of Object.entries(strings)) {
    const found = placeholders(parse(defaultMessage));
    for (const { type, value, inside, options, offset } of found) {
      const kind = PLACEHOLDERS[value];
      if (!kind) wrong.push(`${id}: say in PLACEHOLDERS what {${value}} is`);
      if (kind === 'count' && type !== TYPE.plural) wrong.push(`${id}: {${value}} is a count without plural forms`);
      if (type === TYPE.plural) {
        if (kind !== 'count') wrong.push(`${id}: {${value}} is not a count`);
        // https://www.canva.dev/docs/apps/localization/icu-syntax/ lists what Canva's upload refuses.
        if (inside || offset) wrong.push(`${id}: Canva refuses a nested plural and an offset`);
        const forms = Object.entries(options);
        if (!same(forms.map(([name]) => name), ['one', 'other'])) wrong.push(`${id}: one and other, in this order`);
        for (const [name, form] of forms) {
          const shown = form.value.some((part) => part.type === TYPE.pound);
          if (shown === (WITHOUT_NUMBER[id] ?? []).includes(name)) wrong.push(`${id}: # in the form "${name}"`);
        }
      } else if (!description.includes(`{${value}}`)) {
        wrong.push(`${id}: the note for translators does not explain {${value}}`);
      }
    }
    if (found.filter(({ type }) => type === TYPE.plural).length > 1) wrong.push(`${id}: Canva takes one plural in a message`);
    // A number written in the text itself has no plural either. GS1 is a name.
    if (/\d/.test(defaultMessage.replaceAll('GS1', ''))) wrong.push(`${id}: a number is written in the text`);
  }
  assert.deepEqual(wrong, []);
});

test('the counts read well for one and for several', () => {
  const strings = JSON.parse(readFileSync(join(HERE, 'dist', 'messages_en.json'), 'utf8'));
  const intl = createIntl({ locale: 'en', messages: {} });
  const text = (id, values) => intl.formatMessage({ id, defaultMessage: strings[id].defaultMessage }, values);
  assert.deepEqual([1, 5].map((n) => [
    text('scanner.selected.some', { count: n }), text('scanner.selected.many', { max: n }),
    text('scanner.scan', { count: n }), text('scanner.scanning', { number: 1, total: n }),
    text('scanner.scanning.help', { seconds: n }), text('scanner.found', { count: n }),
    text('scanner.images.scanned', { scanned: 1, total: n }), text('scanner.hidden', { count: n }),
  ]), [
    ['1 image selected', 'Only the first 1 image is scanned.', 'Scan selected image', 'Scanning the image…',
      'A large image can take up to 1 second.', '1 code found', '1 of 1 image scanned',
      '1 hidden character is shown between ⟨ and ⟩.'],
    ['5 images selected', 'Only the first 5 images are scanned.', 'Scan selected images', 'Scanning image 1 of 5…',
      'A large image can take up to 5 seconds.', '5 codes found', '1 of 5 images scanned',
      '5 hidden characters are shown between ⟨ and ⟩.'],
  ]);
});

test('the panel label and the original design return both values in every profile', async () => {
  const dir = join(HERE, 'examples', 'packing-label');
  const host = fakeCanva({ label: readFileSync(join(dir, 'studio-dispatch-packing-label.png')) });
  const sample = 'data:image/webp;base64,' + readFileSync(join(dir, 'preview.webp')).toString('base64');
  const scanner = createScanner({ canva: host.canva, engine,
    fetchImpl: (url, init) => url === sample ? fetch(url, init) : host.fetchImpl(url, init) });
  for (const profile of ['fast', 'frame', 'full']) {
    for (const inPanel of [true, false]) {
      host.select(inPanel ? [] : ['label']);
      await scanner.scan(profile, inPanel ? sample : undefined);
      const { items, phase } = scanner.getState();
      assert.equal(phase, 'result', profile);
      assert.deepEqual(contents(items[0].report), EXPECTED, profile);
      assert.equal(items[0].report.trace.budget_exhausted, false);
      assert.equal(items[0].report.trace.engine_panics, 0);
    }
  }
  assert.equal(host.calls.urls.length, 3);
  scanner.dispose();
});

test('switching images never shows the old report, even if a download finishes late', async () => {
  const host = fakeCanva({ good: fixture });
  let release, start;
  const waiting = new Promise((resolve) => { start = resolve; });
  const pending = new Promise((resolve) => { release = resolve; });
  const scanner = createScanner({ canva: host.canva, engine,
    fetchImpl: (url, init) => {
      if (!url.endsWith('/slow')) return host.fetchImpl(url, init);
      start();
      return pending;
    } });
  await scanner.loaded;
  host.select(['slow', 'stale']);
  const old = scanner.scan('frame');
  await waiting;
  host.select(['good']);
  await scanner.scan('fast');
  const current = scanner.getState();
  assert.equal(current.phase, 'result');
  release(new Response(null, { status: 404 }));
  await old;
  assert.equal(scanner.getState(), current);
  assert.deepEqual(host.calls.urls.map(({ ref }) => ref), ['slow', 'good']);
  host.select(['another']);
  assert.equal(scanner.getState().phase, 'ready');
  assert.deepEqual(scanner.getState().items, []);
  scanner.dispose();
});

test('late selection errors cannot replace a fresh selection', async () => {
  let changed, fail, ready;
  const started = new Promise((resolve) => { ready = resolve; });
  const scanner = createScanner({ canva: { selection: {
    registerOnChange: ({ onChange }) => { changed = onChange; },
  } }, engine });
  await scanner.loaded;
  changed({ count: 1, read: () => new Promise((resolve, reject) => { fail = reject; ready(); }) });
  const pending = scanner.scan('fast');
  await started;
  changed({ count: 0 });
  fail(new Error('previous selection expired'));
  await pending;
  assert.equal(scanner.getState().phase, 'ready');
  assert.equal(scanner.getState().error, null);
  scanner.dispose();
});

test('the panel keeps the listing name, with no external action or source button', () => {
  const panel = readFileSync(join(HERE, 'src/app.jsx'), 'utf8');
  const messages = readFileSync(join(HERE, 'src/messages.js'), 'utf8');
  assert.match(messages, /QR Barcode Scanner · \{version\}/);
  assert.doesNotMatch(messages, /QR Code & Barcode Scanner|Source code and licenses|Open full-size label/);
  assert.doesNotMatch(panel, /requestOpenExternalUrl|window\.open|href=|https?:\/\//);
  const used = new Set([...panel.matchAll(/messages\.([A-Za-z0-9]+)/g)].map((match) => match[1]));
  const profiles = ['profileFull', 'profileFast', 'profileFrame'];
  const declared = [...messages.matchAll(/^  ([a-zA-Z0-9]+): \{/gm)].map((match) => match[1]);
  assert.deepEqual(declared.filter((name) => !used.has(name) && !profiles.includes(name) && !name.startsWith('kind')), [],
    'every string sent for translation is used');
});
