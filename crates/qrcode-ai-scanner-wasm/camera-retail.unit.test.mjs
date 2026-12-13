// camera-retail.unit.test.mjs: R1-R20, createRetailWindow of camera.js on reports written out
// by hand, with a fake clock. Node only, no WASM build, never shipped. QRSCAN_CAMERA_PACKAGE
// selects the package directory (default: the directory of this file). The packs below are what
// the engine reports for each frame (spec/01 § Retail); expected items are written out, never
// computed by the implementation.
import test from 'node:test';
import assert from 'node:assert/strict';
import { pathToFileURL } from 'node:url';

const DIRECTORY = process.env.QRSCAN_CAMERA_PACKAGE
  ? pathToFileURL(process.env.QRSCAN_CAMERA_PACKAGE + '/') : new URL('./', import.meta.url);
const { createRetailWindow } = await import(new URL('camera.js', DIRECTORY).href);

// ------------------------------------------------------------------------------ helpers

/** A clock whose time moves only by advance(), running each due timer at its own time. */
function fakeClock() {
  let time = 0;
  let serial = 0;
  const timers = new Map();
  return {
    now: () => time,
    setTimeout(callback, ms) {
      serial += 1;
      timers.set(serial, { due: time + ms, callback });
      return serial;
    },
    clearTimeout(handle) {
      timers.delete(handle);
    },
    advance(to) {
      for (;;) {
        let next = null;
        timers.forEach((timer, handle) => {
          if (timer.due <= to && (next === null || timer.due < next.timer.due)) {
            next = { handle, timer };
          }
        });
        if (next === null) break;
        timers.delete(next.handle);
        time = next.timer.due;
        next.timer.callback();
      }
      time = to;
    },
    pending: () => timers.size,
  };
}

function recorder(options) {
  const clock = fakeClock();
  const items = [];
  const window = createRetailWindow({ clock, onItem: item => items.push(item), ...options });
  return { clock, items, window };
}

const GS = '\u001d';
const GTIN = '09506000134352';
const OTHER_GTIN = '09506000134376';
const element = (ai, value) => ({ ai, value });

// Detections as the engine reports them: only the fields the window reads, and the payload.
const ean13 = gtin => ({ symbology: 'ean13',
  payload: { kind: 'gs1', elements: [element('01', gtin)] } });
const LINK = { symbology: 'qr_code', payload: { kind: 'gs1_digital_link',
  elements: [element('01', GTIN), element('10', 'L4827'), element('21', 'S1001'),
    element('17', '271231')] } };
const LINK_DATA = `010950600013435210L4827${GS}21S1001${GS}17271231`;
const EXPANDED = { symbology: 'data_bar_expanded', payload: { kind: 'gs1',
  elements: [element('01', GTIN), element('17', '271231'), element('10', 'L4827')] } };
const EXPANDED_DATA = '01095060001343521727123110L4827';
const lot = (symbology, value) => ({ symbology,
  payload: { kind: 'gs1', elements: [element('01', GTIN), element('10', value)] } });
const LOT_CONFLICT = 'AI (10) differs between the symbols of this item: L4827 in detection 0, ' +
  'L4828 in detection 1 (GenSpecs 4.15.1)';
const EXPIRY_CONFLICT = 'AI (17) differs between the symbols of this item: 271231 in ' +
  'detection 0, 281231 in detection 1 (GenSpecs 4.15.1)';

const report = (mode, detections, packs) => ({ detections,
  retail: { mode, gtin_conflict: packs.length > 1, packs } });
const pack = (gtin, members, source, syntax, data, extra = {}) =>
  ({ gtin, members, source, syntax, data, ...extra });

// One frame holding only the EAN-13, then one holding only the QR Code Digital Link.
const linearOnly = mode => report(mode, [ean13(GTIN)],
  [pack(GTIN, [0], 0, 'plain', '9506000134352', { gtin_native: '9506000134352' })]);
const linkOnly = mode => report(mode, [LINK], mode === 'mode1'
  ? [pack(GTIN, [0], 0, 'plain', GTIN)] : [pack(GTIN, [0], 0, 'element_string', LINK_DATA)]);

// ------------------------------------------------------------------------------ cases

test('R1 mode 1 sends a linear-then-2D item once, at the linear frame, with its digits', () => {
  const { clock, items, window } = recorder({ mode: 'mode1' });
  window.push(linearOnly('mode1'));
  assert.deepEqual(items, [{ gtin: GTIN, data: '9506000134352', syntax: 'plain',
    source: 'ean13', at: 0, conflicts: [] }]);
  clock.advance(150);
  window.push(linkOnly('mode1'));
  clock.advance(300);
  window.push(linkOnly('mode1'));
  clock.advance(2000);
  window.flush();
  assert.equal(items.length, 1, 'the 2D frames are absorbed');
  assert.equal(clock.pending(), 0, 'mode 1 arms no timer');
});

test('R2 mode 2 holds a linear and sends the 2D symbol that arrives inside the window', () => {
  const { clock, items, window } = recorder({ mode: 'mode2', windowMs: 400 });
  window.push(linearOnly('mode2'));
  assert.deepEqual(items, [], 'the linear alone is held');
  assert.equal(clock.pending(), 1, 'one timer for the held item');
  clock.advance(250);
  window.push(linkOnly('mode2'));
  assert.deepEqual(items, [{ gtin: GTIN, data: LINK_DATA, syntax: 'element_string',
    source: 'qr_code', at: 250, conflicts: [] }]);
  assert.equal(clock.pending(), 0, 'nothing left to send');
  clock.advance(350);
  window.push(linearOnly('mode2'));
  clock.advance(5000);
  assert.equal(items.length, 1, 'the later linear frame is absorbed');
});

test('R3 mode 2 sends the linear at the window end, by default 400 ms, when no 2D arrives',
  () => {
    const { clock, items, window } = recorder({ mode: 'mode2' });
    window.push(linearOnly('mode2'));
    clock.advance(200);
    window.push(linearOnly('mode2'));
    clock.advance(399);
    assert.deepEqual(items, [], 'held until 400 ms after the item opened');
    clock.advance(400);
    assert.deepEqual(items, [{ gtin: GTIN, data: '9506000134352', syntax: 'plain',
      source: 'ean13', at: 0, conflicts: [] }]);
    clock.advance(500);
    window.push(linkOnly('mode2'));
    assert.equal(items.length, 1, 'a 2D frame after the item was sent is absorbed');
  });

test('R4 mode 2 prefers the linear symbol with more elements, then keeps the first on a tie',
  () => {
    const { clock, items, window } = recorder({ mode: 'mode2' });
    window.push(linearOnly('mode2'));
    clock.advance(100);
    window.push(report('mode2', [EXPANDED],
      [pack(GTIN, [0], 0, 'element_string', EXPANDED_DATA)]));
    clock.advance(200);
    // A GS1-128 of as many elements: a tie, so the DataBar Expanded seen first stays.
    window.push(report('mode2', [{ symbology: 'code128', payload: { kind: 'gs1',
      elements: [element('01', GTIN), element('10', 'L4827'), element('17', '271231')] } }],
    [pack(GTIN, [0], 0, 'element_string', `010950600013435210L4827${GS}17271231`)]));
    clock.advance(400);
    assert.deepEqual(items, [{ gtin: GTIN, data: EXPANDED_DATA, syntax: 'element_string',
      source: 'data_bar_expanded', at: 100, conflicts: [] }]);
  });

test('R5 mode 2 sends a 2D symbol over a held linear one, even with fewer elements', () => {
  const { clock, items, window } = recorder({ mode: 'mode2' });
  window.push(report('mode2', [EXPANDED],
    [pack(GTIN, [0], 0, 'element_string', EXPANDED_DATA)]));
  clock.advance(120);
  window.push(report('mode2', [{ symbology: 'data_matrix',
    payload: { kind: 'gs1', elements: [element('01', GTIN)] } }],
  [pack(GTIN, [0], 0, 'element_string', `01${GTIN}`)]));
  assert.deepEqual(items, [{ gtin: GTIN, data: `01${GTIN}`, syntax: 'element_string',
    source: 'data_matrix', at: 120, conflicts: [] }]);
});

test('R6 different GTINs are different items, in pack order', () => {
  const two = mode => report(mode, [ean13(GTIN), ean13(OTHER_GTIN)], [
    pack(GTIN, [0], 0, 'plain', '9506000134352', { gtin_native: '9506000134352' }),
    pack(OTHER_GTIN, [1], 1, 'plain', '9506000134376', { gtin_native: '9506000134376' })]);
  const first = { gtin: GTIN, data: '9506000134352', syntax: 'plain', source: 'ean13', at: 0,
    conflicts: [] };
  const second = { gtin: OTHER_GTIN, data: '9506000134376', syntax: 'plain', source: 'ean13',
    at: 0, conflicts: [] };

  const one = recorder({ mode: 'mode1' });
  one.window.push(two('mode1'));
  assert.deepEqual(one.items, [first, second], 'mode 1 sends both at once');

  const held = recorder({ mode: 'mode2' });
  held.window.push(two('mode2'));
  held.clock.advance(100);
  held.window.push(linkOnly('mode2'));
  assert.deepEqual(held.items, [{ gtin: GTIN, data: LINK_DATA, syntax: 'element_string',
    source: 'qr_code', at: 100, conflicts: [] }], 'the 2D symbol of the first GTIN sends it');
  held.clock.advance(400);
  assert.deepEqual(held.items.slice(1), [second], 'the other GTIN at its own window end');

  const later = recorder({ mode: 'mode1' });
  later.window.push(linearOnly('mode1'));
  later.clock.advance(100);
  later.window.push(report('mode1', [ean13(OTHER_GTIN)],
    [pack(OTHER_GTIN, [0], 0, 'plain', '9506000134376', { gtin_native: '9506000134376' })]));
  assert.deepEqual(later.items, [first, { ...second, at: 100 }],
    'a new GTIN inside an open window is its own item');
});

test('R7 an attribute conflict is carried onto the item', () => {
  const lots = mode => report(mode, [lot('code128', 'L4827'), lot('data_bar_expanded', 'L4828')],
    [mode === 'mode1' ? pack(GTIN, [0, 1], 0, 'plain', GTIN, { conflicts: [LOT_CONFLICT] })
      : pack(GTIN, [0, 1], 0, 'element_string', '010950600013435210L4827',
        { conflicts: [LOT_CONFLICT] })]);
  const expiries = report('mode2', [LINK, { symbology: 'data_matrix', payload: { kind: 'gs1',
    elements: [element('01', GTIN), element('17', '281231')] } }],
  [pack(GTIN, [0, 1], 0, 'element_string', LINK_DATA, { conflicts: [EXPIRY_CONFLICT] })]);

  const held = recorder({ mode: 'mode2' });
  held.window.push(lots('mode2'));
  held.clock.advance(100);
  held.window.push(lots('mode2'));
  held.clock.advance(200);
  held.window.push(expiries);
  assert.deepEqual(held.items, [{ gtin: GTIN, data: LINK_DATA, syntax: 'element_string',
    source: 'qr_code', at: 200, conflicts: [LOT_CONFLICT, EXPIRY_CONFLICT] }],
  'mode 2: each conflict once, in the order first seen');

  const sent = recorder({ mode: 'mode1' });
  sent.window.push(lots('mode1'));
  sent.clock.advance(100);
  sent.window.push(report('mode1', expiries.detections,
    [pack(GTIN, [0, 1], 0, 'plain', GTIN, { conflicts: [EXPIRY_CONFLICT] })]));
  assert.deepEqual(sent.items, [{ gtin: GTIN, data: GTIN, syntax: 'plain', source: 'code128',
    at: 0, conflicts: [LOT_CONFLICT] }],
  'mode 1: the conflicts of the pack that opened the item');
});

test('R8 an item ends once its GTIN has gone unseen for windowMs', () => {
  const { clock, items, window } = recorder({ mode: 'mode1', windowMs: 300 });
  // Seen every 250 ms for two seconds: one item.
  for (let at = 0; at <= 2000; at += 250) {
    clock.advance(at);
    window.push(linearOnly('mode1'));
  }
  assert.equal(items.length, 1, 'an item seen without a gap is sent once');
  clock.advance(2299);
  window.push(linearOnly('mode1'));
  assert.equal(items.length, 1, '299 ms after the last sighting it is the same item');
  clock.advance(2598);
  window.push(linearOnly('mode1'));
  assert.equal(items.length, 1, 'each sighting moves the end');
  clock.advance(2897);
  window.push(report('mode1', [], []));
  clock.advance(2898);
  window.push(linearOnly('mode1'));
  assert.deepEqual(items.map(item => item.at), [0, 2898],
    'after 300 ms unseen the same GTIN is a new item');
});

test('R9 flush sends the held items in opening order; reset drops them', () => {
  const flushed = recorder({ mode: 'mode2' });
  flushed.window.push(linearOnly('mode2'));
  flushed.clock.advance(50);
  flushed.window.push(report('mode2', [ean13(OTHER_GTIN)],
    [pack(OTHER_GTIN, [0], 0, 'plain', '9506000134376', { gtin_native: '9506000134376' })]));
  flushed.window.flush();
  assert.deepEqual(flushed.items.map(item => [item.gtin, item.at]), [[GTIN, 0], [OTHER_GTIN, 50]]);
  assert.equal(flushed.clock.pending(), 0, 'flush disarms the timer');
  flushed.clock.advance(60);
  flushed.window.push(linkOnly('mode2'));
  assert.equal(flushed.items.length, 3, 'flush ended every item: the same GTIN opens a new one');

  const dropped = recorder({ mode: 'mode2' });
  dropped.window.push(linearOnly('mode2'));
  dropped.window.reset();
  assert.equal(dropped.clock.pending(), 0, 'reset disarms the timer');
  dropped.clock.advance(1000);
  dropped.window.flush();
  assert.deepEqual(dropped.items, [], 'a reset item is never sent');
});

test('R10 invalid options throw', () => {
  const onItem = () => {};
  for (const windowMs of [0, -1, NaN, Infinity, -Infinity, '400', null]) {
    assert.throws(() => createRetailWindow({ mode: 'mode2', windowMs, onItem }),
      { name: 'RangeError', message: 'windowMs must be finite and positive.' }, String(windowMs));
  }
  for (const mode of ['off', 'Mode1', 'mode4', undefined]) {
    assert.throws(() => createRetailWindow({ mode, onItem }), { name: 'RangeError',
      message: 'mode must be \'mode1\', \'mode2\' or \'mode3\', the retail mode of the scans.' },
    String(mode));
  }
  assert.throws(() => createRetailWindow({ mode: 'mode1' }),
    { name: 'TypeError', message: 'onItem must be a function.' });
  assert.throws(() => createRetailWindow({ mode: 'mode1', onItem, clock: { now: () => 0 } }),
    { name: 'TypeError', message: 'clock must provide now(), setTimeout() and clearTimeout().' });
  assert.throws(() => createRetailWindow(null),
    { name: 'TypeError', message: 'Retail window options must be an object.' });
});

test('R11 a report without retail, or in the other mode, throws and changes nothing', () => {
  const { clock, items, window } = recorder({ mode: 'mode2' });
  window.push(linearOnly('mode2'));
  clock.advance(100);
  const missing = { message: 'push() needs a report scanned with the retail option: ' +
    'report.retail is missing.', name: 'TypeError' };
  assert.throws(() => window.push({ detections: [LINK] }), missing);
  assert.throws(() => window.push(null), missing);
  assert.throws(() => window.push(linkOnly('mode1')),
    { name: 'TypeError', message: 'push() needs a report scanned in mode2, not in mode1.' });
  assert.throws(() => window.push(report('mode2', [], [pack(GTIN, [0], 0, 'plain', GTIN)])),
    { name: 'TypeError',
      message: 'A retail pack needs a gtin, its data and a source in report.detections.' });
  assert.deepEqual(items, [], 'the refused 2D frame upgraded nothing');
  clock.advance(400);
  assert.deepEqual(items, [{ gtin: GTIN, data: '9506000134352', syntax: 'plain',
    source: 'ean13', at: 0, conflicts: [] }], 'the held item is sent once, at its time');
});

test('R12 a throw from onItem reaches the caller after every due item was delivered', () => {
  const clock = fakeClock();
  const seen = [];
  const window = createRetailWindow({ mode: 'mode1', clock, onItem: item => {
    seen.push(item.gtin);
    if (item.gtin === GTIN) throw new Error('host refused');
  } });
  const both = report('mode1', [ean13(GTIN), ean13(OTHER_GTIN)], [
    pack(GTIN, [0], 0, 'plain', '9506000134352', { gtin_native: '9506000134352' }),
    pack(OTHER_GTIN, [1], 1, 'plain', '9506000134376', { gtin_native: '9506000134376' })]);
  assert.throws(() => window.push(both), { message: 'host refused' });
  assert.deepEqual(seen, [GTIN, OTHER_GTIN], 'the second item was delivered');
  clock.advance(100);
  window.push(both);
  assert.deepEqual(seen, [GTIN, OTHER_GTIN], 'both items stay sent');
});

// ------------------------------------------------------------- restricted circulation numbers

// EAN-13 2012345000001 (GS1 Prefix 20) and UPC-A 412345678903 (GS1 Prefix 04): numbers the
// report sets aside, never in a pack (spec/01 § Retail).
const RCN = '02012345000001';
const RCN_DIGITS = '2012345000001';
const COMPANY_RCN = '00412345678903';
const COMPANY_DIGITS = '412345678903';
const rcnDetection = (symbology, gtin, scope) => ({ symbology, payload: { kind: 'gs1',
  elements: [element('01', gtin)], gtin, restricted_circulation: scope } });
const RCN_EAN = rcnDetection('ean13', RCN, 'region');
const RCN_UPC = rcnDetection('upc_a', COMPANY_RCN, 'company');
const number = (source, scope, data, extra = {}) => ({ source, scope, data, ...extra });
// A report whose block sets numbers aside, as the engine writes it: the key only when listed.
const withNumbers = (mode, detections, packs, numbers) => {
  const written = report(mode, detections, packs);
  written.retail.restricted_circulation = numbers;
  return written;
};
const rcnOnly = mode => withNumbers(mode, [RCN_EAN], [], [number(0, 'region', RCN_DIGITS)]);
// The QR Code Digital Link and the RCN EAN-13 of one item in one frame (dual marking).
const linkAndRcn = mode => withNumbers(mode, [LINK, RCN_EAN], mode === 'mode1'
  ? [pack(GTIN, [0], 0, 'plain', GTIN)] : [pack(GTIN, [0], 0, 'element_string', LINK_DATA)],
[number(1, 'region', RCN_DIGITS)]);
const RCN_ITEM = { gtin: RCN, data: RCN_DIGITS, syntax: 'plain', source: 'ean13', at: 0,
  conflicts: [], restricted_circulation: 'region' };

test('R13 mode 1 sends a number alone at once, as its pack was sent, with its scope', () => {
  const { clock, items, window } = recorder({ mode: 'mode1' });
  window.push(rcnOnly('mode1'));
  assert.deepEqual(items, [RCN_ITEM]);
  assert.equal(clock.pending(), 0, 'mode 1 arms no timer');
  clock.advance(200);
  window.push(rcnOnly('mode1'));
  window.flush();
  assert.equal(items.length, 1, 'a number held in view is sent once');
});

test('R14 modes 2 and 3 hold a number alone and send it at the window end', () => {
  const held = recorder({ mode: 'mode2' });
  held.window.push(withNumbers('mode2', [RCN_UPC], [], [number(0, 'company', COMPANY_DIGITS)]));
  held.clock.advance(399);
  assert.deepEqual(held.items, [], 'held for the window');
  held.clock.advance(400);
  assert.deepEqual(held.items, [{ gtin: COMPANY_RCN, data: COMPANY_DIGITS, syntax: 'plain',
    source: 'upc_a', at: 0, conflicts: [], restricted_circulation: 'company' }]);

  const labelled = recorder({ mode: 'mode3' });
  labelled.window.push(withNumbers('mode3', [RCN_EAN], [],
    [number(0, 'region', RCN_DIGITS, { label: '00000001' })]));
  labelled.window.flush();
  assert.deepEqual(labelled.items, [{ ...RCN_ITEM, label: '00000001',
    transmissions: [{ source: 'ean13', syntax: 'plain', data: RCN_DIGITS }] }]);
});

test('R15 a number beside a 2D pack in one frame is never sent, in every mode', () => {
  const sentLink = { gtin: GTIN, data: GTIN, syntax: 'plain', source: 'qr_code', at: 0,
    conflicts: [] };
  const one = recorder({ mode: 'mode1' });
  one.window.push(linkAndRcn('mode1'));
  assert.deepEqual(one.items, [sentLink], 'mode 1: the 2D item alone');

  const held = recorder({ mode: 'mode2' });
  held.window.push(linkAndRcn('mode2'));
  held.clock.advance(150);
  held.window.push(rcnOnly('mode2'));
  held.clock.advance(1000);
  held.window.flush();
  assert.deepEqual(held.items, [{ ...sentLink, data: LINK_DATA, syntax: 'element_string' }],
    'mode 2: a later frame of the number alone is absorbed, nothing is held');
});

test('R16 mode 2 drops a held number once a frame shows it beside a 2D pack', () => {
  const { clock, items, window } = recorder({ mode: 'mode2' });
  window.push(rcnOnly('mode2'));
  clock.advance(200);
  window.push(linkAndRcn('mode2'));
  clock.advance(2000);
  window.flush();
  assert.deepEqual(items, [{ gtin: GTIN, data: LINK_DATA, syntax: 'element_string',
    source: 'qr_code', at: 200, conflicts: [] }], 'the 2D item only');

  // A 2D frame that does not show the number says nothing of it: it is sent at its time.
  const apart = recorder({ mode: 'mode2' });
  apart.window.push(rcnOnly('mode2'));
  apart.clock.advance(200);
  apart.window.push(linkOnly('mode2'));
  apart.clock.advance(400);
  assert.deepEqual(apart.items, [{ gtin: GTIN, data: LINK_DATA, syntax: 'element_string',
    source: 'qr_code', at: 200, conflicts: [] }, RCN_ITEM]);
});

test('R17 two numbers are two items; the same number twice in a frame is one', () => {
  const { items, window } = recorder({ mode: 'mode1' });
  window.push(withNumbers('mode1', [RCN_EAN, RCN_UPC, RCN_EAN], [], [
    number(0, 'region', RCN_DIGITS), number(1, 'company', COMPANY_DIGITS),
    number(2, 'region', RCN_DIGITS)]));
  assert.deepEqual(items, [RCN_ITEM, { gtin: COMPANY_RCN, data: COMPANY_DIGITS, syntax: 'plain',
    source: 'upc_a', at: 0, conflicts: [], restricted_circulation: 'company' }]);
});

// Mode 3 reports: each pack carries its label and what is sent of each member.
const linearMode3 = () => report('mode3', [ean13(GTIN)], [pack(GTIN, [0], 0, 'plain',
  '9506000134352', { gtin_native: '9506000134352', label: '00000001',
    transmissions: [{ source: 0, syntax: 'plain', data: '9506000134352' }] })]);
const linkMode3 = () => report('mode3', [LINK], [pack(GTIN, [0], 0, 'element_string', LINK_DATA,
  { label: '00000001', transmissions: [{ source: 0, syntax: 'element_string',
    data: LINK_DATA }] })]);

test('R18 mode 3 groups as mode 2 and sends every symbol seen under the item label', () => {
  const { clock, items, window } = recorder({ mode: 'mode3' });
  window.push(linearMode3());
  clock.advance(50);
  window.push(linearMode3());
  assert.deepEqual(items, [], 'the linear alone is held, as in mode 2');
  clock.advance(100);
  window.push(linkMode3());
  clock.advance(700);
  window.push(withNumbers('mode3', [RCN_EAN], [],
    [number(0, 'region', RCN_DIGITS, { label: '00000001' })]));
  window.flush();
  assert.deepEqual(items, [
    { gtin: GTIN, data: LINK_DATA, syntax: 'element_string', source: 'qr_code', at: 100,
      conflicts: [], label: '00000001', transmissions: [
        { source: 'ean13', syntax: 'plain', data: '9506000134352' },
        { source: 'qr_code', syntax: 'element_string', data: LINK_DATA }] },
    { ...RCN_ITEM, at: 700, label: '00000002',
      transmissions: [{ source: 'ean13', syntax: 'plain', data: RCN_DIGITS }] },
  ], 'labels count the items of the session, not the report labels');
});

test('R19 mode 3 labels go on after flush() and start again after reset()', () => {
  const { clock, items, window } = recorder({ mode: 'mode3' });
  window.push(linkMode3());
  window.flush();
  clock.advance(10);
  window.push(linkMode3());
  window.reset();
  clock.advance(20);
  window.push(linkMode3());
  assert.deepEqual(items.map(item => [item.label, item.at]),
    [['00000001', 0], ['00000002', 10], ['00000001', 20]]);
  const twoD = withNumbers('mode3', [LINK, RCN_EAN], [pack(GTIN, [0], 0, 'element_string',
    LINK_DATA, { label: '00000001', transmissions: [{ source: 0, syntax: 'element_string',
      data: LINK_DATA }] })], [number(1, 'region', RCN_DIGITS, { label: '00000002' })]);
  window.reset();
  window.push(twoD);
  window.flush();
  assert.deepEqual(items.slice(3).map(item => [item.gtin, item.label]), [[GTIN, '00000001']],
    'a number beside a 2D pack takes no label');
});

test('R20 a malformed mode 3 pack or number throws and changes nothing', () => {
  const { clock, items, window } = recorder({ mode: 'mode3' });
  window.push(linearMode3());
  const noTransmissions = report('mode3', [LINK],
    [pack(GTIN, [0], 0, 'element_string', LINK_DATA, { label: '00000001' })]);
  assert.throws(() => window.push(noTransmissions), { name: 'TypeError',
    message: 'A mode3 retail pack needs its transmissions as an array.' });
  const badTransmission = report('mode3', [LINK], [pack(GTIN, [0], 0, 'element_string',
    LINK_DATA, { transmissions: [{ source: 4, syntax: 'element_string', data: LINK_DATA }] })]);
  assert.throws(() => window.push(badTransmission), { name: 'TypeError', message: 'A retail ' +
    'transmission needs a syntax, its data and a source in report.detections.' });
  assert.throws(() => window.push(withNumbers('mode3', [LINK], [], { source: 0 })),
    { name: 'TypeError',
      message: 'A retail report\'s restricted_circulation, when present, is an array.' });
  assert.throws(() => window.push(withNumbers('mode3', [], [], [number(0, 'region', RCN_DIGITS)])),
    { name: 'TypeError', message: 'A restricted circulation number needs its scope, its data ' +
      'and a source in report.detections.' });
  assert.deepEqual(items, [], 'the refused 2D frames sent nothing');
  clock.advance(400);
  assert.deepEqual(items, [{ gtin: GTIN, data: '9506000134352', syntax: 'plain',
    source: 'ean13', at: 0, conflicts: [], label: '00000001',
    transmissions: [{ source: 'ean13', syntax: 'plain', data: '9506000134352' }] }]);
});
