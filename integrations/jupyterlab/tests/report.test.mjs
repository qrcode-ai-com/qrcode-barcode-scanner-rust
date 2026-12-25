// The panel's report logic, on reports of the published engine itself: the 0.14.2 WebAssembly
// module the extension bundles scans the repository's mixed fixture under Node, with each profile,
// and src/report.ts must turn each report into the exact rows and sentence the panel shows.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

import { base64Bytes, formatName, isComplete, isImageName, qrsCode, refusal, summarize } from '../src/report.ts';

const here = dirname(fileURLToPath(import.meta.url));
const require = createRequire(import.meta.url);
const enginePath = require.resolve('@qrcode-ai-com/qrcode-barcode-scanner-wasm/package.json');
const engineDir = dirname(enginePath);
const engine = await import(join(engineDir, 'qrcode-barcode-scanner.js'));
const buildInfo = JSON.parse(readFileSync(join(engineDir, 'build-info.json'), 'utf8'));
const wasm = readFileSync(join(engineDir, 'qrcode-barcode-scanner_bg.wasm'));
const sha256 = (bytes) => createHash('sha256').update(bytes).digest('hex');
assert.equal(sha256(wasm), 'a800100abfe4fc52dae1a23d2a5c461001ef5491ca187bedbd13ea02fd46937a');
assert.equal(buildInfo.wasm.sha256, sha256(wasm));
engine.initSync({ module: wasm });

const fixture = readFileSync(join(here, '..', '..', '..', 'fixtures', 'symbology', 'mixed-code128-qr.png'));
assert.equal(sha256(fixture), 'c636e8d56df483ff1ec06dbe9b5bcba226c579f8fc1c3d10c4ccf4e100762ec8');
const EXPECTED = [
  { symbology: 'code128', text: 'STOCK-4827' },
  { symbology: 'qr_code', text: 'https://qrc-ai.com/76xMa' },
];
const pairs = (rows) => rows.map(({ symbology, text }) => ({ symbology, text }))
  .sort((a, b) => a.symbology.localeCompare(b.symbology));

for (const profile of ['fast', 'frame', 'full']) {
  test(`the ${profile} profile: both codes, a complete scan, the panel's sentence and score`, () => {
    const report = engine.scan_image(fixture, profile, undefined, undefined, 0);
    assert.equal(engine.version(), '0.14.2');
    assert.equal(isComplete(report), true);
    const view = summarize(report, 'mixed-code128-qr.png', profile);
    assert.equal(view.state, 'result');
    assert.deepEqual(pairs(view.rows), EXPECTED);
    assert.equal(view.text, `2 codes found in mixed-code128-qr.png with the ${profile} profile.`);
    const url = view.rows.find((row) => row.symbology === 'qr_code');
    assert.equal(url.kind, 'url');
    if (profile === 'frame') {
      assert.equal(report.score ?? null, null);
      assert.equal(view.score, null);
    } else {
      assert.equal(typeof report.score.value, 'number');
      assert.ok(report.score.value >= 0 && report.score.value <= 100, String(report.score.value));
      assert.match(String(report.score.grade), /^[a-z]+$/);
      assert.equal(view.score,
        `Scannability of the first code: ${report.score.value} out of 100 (${report.score.grade}).`);
    }
  });
}

test('an image without a code is a finished, empty result', () => {
  const blank = { detections: [], score: null,
    trace: { budget_exhausted: false, saturation: { reads: false, detections: false } } };
  const view = summarize(blank, 'blank.png', 'full');
  assert.equal(view.state, 'empty');
  assert.deepEqual(view.rows, []);
  assert.match(view.text, /^No code found in blank\.png with the full profile\./);
});

test('a scan that reached a limit, or whose flags are absent, is never called complete', () => {
  assert.equal(isComplete({}), false);
  assert.equal(isComplete({ trace: { budget_exhausted: false } }), false);
  const cut = { detections: [],
    trace: { budget_exhausted: true, saturation: { reads: false, detections: false } } };
  assert.equal(summarize(cut, 'big.png', 'fast').state, 'inconclusive');
  const partial = { detections: [{ symbology: 'qr_code', content: { text: 'x' } }],
    trace: { budget_exhausted: false, saturation: { reads: true, detections: false } } };
  const view = summarize(partial, 'many.png', 'fast');
  assert.equal(view.state, 'result');
  assert.equal(view.text, '1 code found in many.png with the fast profile. More codes may be present than listed.');
});

test('every format of the report has a name people read', () => {
  const types = readFileSync(join(engineDir, 'report-types.d.ts'), 'utf8');
  const union = /export type Symbology =([^;]+);/.exec(types)[1];
  const symbologies = [...union.matchAll(/"([a-z0-9_]+)"/g)].map((match) => match[1]);
  assert.equal(symbologies.length, 20);
  const names = symbologies.map(formatName);
  assert.equal(new Set(names).size, 20);
  for (const [index, name] of names.entries()) assert.notEqual(name, symbologies[index]);
  assert.deepEqual([formatName('qr_code'), formatName('code128'), formatName('ean13')], ['QR Code', 'Code 128', 'EAN-13']);
  assert.equal(formatName('a_later_format'), 'a_later_format');
  assert.equal(formatName('constructor'), 'constructor');
});

/** The engine's own message for BYTES, which it must refuse. */
function refused(bytes) {
  try {
    engine.scan_image(bytes, 'fast', undefined, undefined, 0);
  } catch (error) {
    return error instanceof Error ? error.message : String(error);
  }
  throw new Error('the engine read what it should refuse');
}

test('a refused file is answered in sentences, with its QRS code once', () => {
  const text = refused(Buffer.from('not an image at all'));
  assert.equal(qrsCode(text), 'QRS-001', text);
  assert.equal(refusal(text, 'not-an-image.png'), 'The scanner cannot read not-an-image.png: it is not a PNG, '
    + 'JPEG, WebP or GIF image, or the file is damaged. The decoder says: The image format could not be '
    + 'determined. Error code QRS-001.');
  for (const bytes of [fixture.subarray(0, 200), fixture.subarray(0, 2000)]) {
    const cut = refusal(refused(bytes), 'cut.png');
    assert.match(cut, /^The scanner cannot read cut\.png: it is not a PNG, JPEG, WebP or GIF image, or the file is damaged\. The decoder says: [^[\]]+[^.]\. Error code QRS-001\.$/);
    assert.equal(cut.match(/QRS-/g).length, 1, cut);
  }
  assert.equal(refusal('image 12000x9000 exceeds limit 10000 [QRS-002]', 'wide.png'),
    'The scanner cannot read wide.png: image 12000x9000 exceeds limit 10000. Error code QRS-002.');
  assert.equal(qrsCode('no code in this sentence'), null);
});

test('the contents API base64 text decodes to the file bytes', () => {
  const text = fixture.toString('base64').replace(/(.{76})/g, '$1\n');
  assert.deepEqual(Buffer.from(base64Bytes(text)), fixture);
});

test('only image names offer the file browser command', () => {
  for (const name of ['a.png', 'B.JPG', 'c.jpeg', 'd.webp', 'e.gif']) assert.equal(isImageName(name), true, name);
  for (const name of ['notes.ipynb', 'png', 'image.png.txt', 'scan.svg']) assert.equal(isImageName(name), false, name);
});
