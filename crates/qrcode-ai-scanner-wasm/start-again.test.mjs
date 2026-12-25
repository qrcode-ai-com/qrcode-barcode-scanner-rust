// start-again.test.mjs: A1-A9, a call that is cut and the calls after it, on the BUILT pkg/ (run
// scripts/build-wasm.sh first; Node >= 22). scripts/wasm-start-again.mjs holds the behaviour.
// Node only, never shipped. QRSCAN_SCAN_PACKAGE selects another package folder (default: ./pkg).
// tests/wasm-browser/cut-call.js cuts the calls, here and in the browsers of the packed test.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { setFlagsFromString } from 'node:v8';
import { runInNewContext } from 'node:vm';
import { cut } from '../../tests/wasm-browser/cut-call.js';
import { withRestart } from '../../scripts/wasm-start-again.mjs';

const PACKAGE = process.env.QRSCAN_SCAN_PACKAGE
  ? pathToFileURL(resolve(process.env.QRSCAN_SCAN_PACKAGE) + '/') : new URL('./pkg/', import.meta.url);
const packaged = (file) => new URL(file, PACKAGE).href;
const { loadScanner } = await import(packaged('node.js'));
const { initSync } = await import(packaged('qrcode-barcode-scanner.js'));

const scanner = await loadScanner();
// initSync() returns the exports of the instance in use, without starting another one.
const instance = () => initSync();
const memory = () => instance().memory.buffer.byteLength;
const stack = () => instance().__wbindgen_add_to_stack_pointer(0);
// The module as it starts, before any scan.
const FRESH = { memory: memory(), stack: stack() };

const image = new Uint8Array(readFileSync(new URL('../../fixtures/clean/gen_v2_l.png', import.meta.url)));
const TEXT = ['qrc.ai/v2l'];
const white = new Uint8Array(64 * 64 * 4).fill(255);
const texts = (report) => report.detections.map((d) => d.content.text);
// A report without its wall-clock fields: everything else of an unbudgeted scan is deterministic.
const untimed = (value) => (Array.isArray(value) ? value.map(untimed)
  : value !== null && typeof value === 'object'
    ? Object.fromEntries(Object.entries(value).filter(([key]) => key !== 'ms' && key !== 'total_ms')
      .map(([key, child]) => [key, untimed(child)]))
    : value);

/** Replaces properties of `WebAssembly` or `globalThis` for one run, awaited before they return. */
async function replacing(target, replacements, run) {
  const originals = Object.fromEntries(Object.keys(replacements).map((name) => [name, target[name]]));
  Object.assign(target, replacements);
  try { return await run(); } finally { Object.assign(target, originals); }
}

const CALLS = {
  scan: () => scanner.scan(image, { budgetMs: 0 }),
  scanFrame: () => scanner.scanFrame({ data: white, width: 64, height: 64 }, { budgetMs: 0 }),
  scan_image: () => scanner.scan_image(image, 'full', undefined, undefined, 0),
  scan_frame: () => scanner.scan_frame(white, 64, 64, 'frame', 0),
};

test('A1 after a trap, each function of the same scanner gives the report it gave before', () => {
  const before = Object.fromEntries(Object.entries(CALLS).map(([name, call]) => [name, untimed(call())]));
  assert.deepEqual(texts(before.scan), TEXT);
  assert.deepEqual(texts(before.scanFrame), []);
  for (const [stopped, stop] of Object.entries(CALLS)) {
    for (const [name, call] of Object.entries(CALLS)) {
      cut(stop);
      assert.deepEqual(untimed(call()), before[name], `${name} after a cut ${stopped}`);
    }
  }
  assert.equal(typeof scanner.version(), 'string');
  cut(CALLS.scan);
  assert.ok(scanner.capabilities().symbologies.includes('qr_code'));
});

test('A2 the cut call throws the error of the runtime, as it was thrown', () => {
  const error = cut(CALLS.scan);
  assert.ok(error instanceof WebAssembly.RuntimeError);
  assert.equal(error.name, 'RuntimeError');
  assert.equal('code' in error, false);
  const thrown = new Error('the clock stopped');
  assert.equal(cut(CALLS.scan, () => { throw thrown; }), thrown);
  assert.deepEqual(texts(CALLS.scan()), TEXT);
});

test('A3 a thousand cut calls leave the memory and the stack of a module that has just started', () => {
  for (let i = 0; i < 1000; i += 1) cut(i % 2 === 0 ? CALLS.scan_image : CALLS.scan_frame);
  assert.deepEqual({ memory: memory(), stack: stack() }, FRESH);
  assert.deepEqual(texts(CALLS.scan()), TEXT);
  // Whatever cut it: an exception that crosses the module, or a trap while an argument is copied in.
  CALLS.scan();
  assert.ok(memory() > FRESH.memory, 'a scan takes memory, which the next lines give back');
  assert.throws(() => scanner.scan(image, { formats: [7] }), /array contains a value of the wrong type/);
  assert.deepEqual({ memory: memory(), stack: stack() }, FRESH);
  CALLS.scan();
  assert.throws(() => scanner.scan(image, { profile: Symbol('fast') }), WebAssembly.RuntimeError);
  assert.deepEqual({ memory: memory(), stack: stack() }, FRESH);
  assert.deepEqual(texts(CALLS.scan()), TEXT);
});

test('A4 a restart compiles nothing, fetches nothing and starts one instance', async () => {
  const seen = [];
  const refuse = (name) => (...args) => { seen.push(name); throw new Error(`${name}(${args.length})`); };
  const Instance = WebAssembly.Instance;
  const counted = new Proxy(Instance, { construct(target, args) { seen.push('Instance'); return new target(...args); } });
  await replacing(globalThis, { fetch: refuse('fetch') }, () => replacing(WebAssembly, { Instance: counted,
    Module: refuse('Module'), compile: refuse('compile'), compileStreaming: refuse('compileStreaming'),
    instantiate: refuse('instantiate'), instantiateStreaming: refuse('instantiateStreaming') }, () => {
    cut(CALLS.scan);
    assert.deepEqual(texts(CALLS.scan()), TEXT);
    cut(CALLS.scan_frame);
    assert.deepEqual(texts(CALLS.scan()), TEXT);
  }));
  assert.deepEqual(seen, ['Instance', 'Instance']);
});

test('A5 a scan that ends and a refusal keep the instance', () => {
  CALLS.scan();
  const kept = instance();
  CALLS.scanFrame();
  assert.throws(() => scanner.scan(new Uint8Array([1, 2, 3])), /QRS-001/);
  assert.throws(() => scanner.scan(image, { formats: ['nope'] }), /QRS-006/);
  assert.throws(() => scanner.scan(image, { profile: 'fastest' }), /unknown profile/);
  assert.throws(() => scanner.scan_image(null), TypeError);
  assert.equal(instance(), kept);
  assert.equal(stack(), FRESH.stack);
});

// Chrome before 115 refuses `new WebAssembly.Instance` on a page's main thread for this size.
const refusedAtOnce = new Proxy(WebAssembly.Instance, { construct() {
  throw new RangeError('WebAssembly.Instance is disallowed on the main thread, if the buffer size is larger than 4KB.');
} });
const aMomentLater = () => new Promise((done) => { setTimeout(done, 50); });

test('A6 where no instance is given at once, the old one answers until the fresh one is ready', async () => {
  await replacing(WebAssembly, { Instance: refusedAtOnce }, async () => {
    const old = instance();
    assert.ok(cut(CALLS.scan) instanceof WebAssembly.RuntimeError, 'the error is still the one of the cut');
    assert.equal(instance(), old);
    assert.deepEqual(texts(CALLS.scan()), TEXT);
    await aMomentLater();
    assert.notEqual(instance(), old);
    assert.deepEqual({ memory: memory(), stack: stack() }, FRESH);
    assert.deepEqual(texts(CALLS.scan()), TEXT);
  });
});

test('A7 where no instance is given at all, the old one still answers, and the next cut asks again', async () => {
  const old = instance();
  await replacing(WebAssembly, { Instance: refusedAtOnce,
    instantiate: () => Promise.reject(new RangeError('could not allocate memory')) }, async () => {
    cut(CALLS.scan);
    await aMomentLater();
    assert.equal(instance(), old);
    assert.deepEqual(texts(CALLS.scan()), TEXT);
  });
  cut(CALLS.scan);
  assert.notEqual(instance(), old);
  assert.deepEqual({ memory: memory(), stack: stack() }, FRESH);
});

test('A8 an error the page keeps does not keep the old instance', async () => {
  setFlagsFromString('--expose-gc');
  const collect = runInNewContext('gc');
  const old = new WeakRef(instance().memory);
  const kept = [cut(CALLS.scan)];
  for (let turn = 0; turn < 20 && old.deref() !== undefined; turn += 1) {
    await aMomentLater();
    collect();
  }
  assert.equal(old.deref(), undefined);
  assert.match(kept[0].stack, /^RuntimeError/);
});

test('A9 a generated file in another shape is refused, and one that has the restart is left as it is', () => {
  const glue = readFileSync(new URL(packaged('qrcode-barcode-scanner.js')), 'utf8');
  assert.equal(withRestart(glue), glue);
  assert.throws(() => withRestart('export function scan_image() {}\n'), /the start of an export 0 times, not 1/);
  assert.throws(() => withRestart(''), /the start of an export 0 times/);
});
