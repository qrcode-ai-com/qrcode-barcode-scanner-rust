// SPDX-License-Identifier: MIT
// What a decoded address may look like and where it really leads. Plain Node: no build, no engine
// and no browser. A decoded text comes from an image that anyone can make.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { describeDetections, visibleText, webAddress } from '../src/results.js';

const rowOf = (text) => describeDetections({ detections: [{ symbology: 'qr_code', content: { text }, payload: { kind: 'url' } }] })[0];
const code = (point) => `U+${point.toString(16).toUpperCase().padStart(4, '0')}`;

test('an address with a user name or a password is not a link', () => {
  for (const text of [
    'https://bank.example@other.example/',
    'https://bank.example:443@other.example/',
    'https://:secret@other.example/',
    'https://bank.example%2Flogin@other.example/',
  ]) {
    assert.equal(webAddress(text), null, text);
    assert.deepEqual([rowOf(text).shown, rowOf(text).link], [text, null], 'the whole text stays readable');
  }
  // An @ after the host is part of the page's address.
  assert.equal(webAddress('https://example.com/@name?to=a@example.com'), 'https://example.com/@name?to=a@example.com');
});

test('each character that cannot be seen is shown by its code point, and never sits in a link', () => {
  const points = [0x00AD, 0x034F, 0x115F, 0x1160, 0x17B4, 0x180B, 0x2065, 0x2800, 0x3164, 0xFE00, 0xFFA0, 0xE0001, 0xE0061, 0xE007F, 0xE0100,
    // Shown already before: a control, direction marks and zero-width characters.
    0x0000, 0x007F, 0x061C, 0x200B, 0x200F, 0x202E, 0x2060, 0x2069, 0xFEFF];
  for (const point of points) {
    const hidden = String.fromCodePoint(point);
    assert.deepEqual(visibleText(`a${hidden}b`), { shown: `a\u27E8${code(point)}\u27E9b`, hidden: 1 }, code(point));
    for (const text of [`https://bank${hidden}.example/`, `https://bank.example/${hidden}x`]) assert.equal(webAddress(text), null, `${code(point)} in ${JSON.stringify(text)}`);
  }
});

test('ordinary text keeps its look: letters, line breaks and coloured emoji', () => {
  for (const text of ['STOCK-4827', 'Caf\u00E9 \u6771\u4EAC \u0645\u0631\u062D\u0628\u0627 \uD55C\uAE00', 'a\tb\r\nc', 'I \u2764\uFE0F QR \u2600\uFE0F']) {
    assert.deepEqual(visibleText(text), { shown: text, hidden: 0 }, text);
  }
  // The selector is only expected after an emoji: anywhere else it is as invisible as the others.
  assert.equal(visibleText('bank\uFE0F.example 1\uFE0F').hidden, 2);
});

test('a link names the site it opens when the decoded text writes it otherwise', () => {
  for (const [text, host] of [
    ['https://\u0440\u0430ypal.example/login', 'xn--ypal-43d9g.example'],
    ['https://\uFF42ank.example/', 'bank.example'],
    ['https://b%61nk.example/', 'bank.example'],
    ['https://2130706433/', '127.0.0.1'],
    ['https:///other.example/bank.example', 'other.example'],
    ['https://@other.example/', 'other.example'],
  ]) assert.equal(rowOf(text).host, host, text);
  for (const text of ['https://qrc-ai.com/76xMa', 'HTTP://EXAMPLE.COM/A', 'https://example.com:8443/a', ' https://example.com?q=1\n',
    'https://xn--ypal-43d9g.example/', 'http://[::1]:80/']) {
    assert.notEqual(rowOf(text).link, null, text);
    assert.equal(rowOf(text).host, null, text);
  }
  assert.equal(rowOf('STOCK-4827').host, null);
});

test('the panel writes that site under the link, as text', async () => {
  // As much of a document as the helpers need: a node keeps its attributes and its children.
  class FakeNode {
    constructor(tag) { Object.assign(this, { tag, attributes: {}, children: [] }); }
    setAttribute(name, value) { this.attributes[name] = value; }
    append(...children) { this.children.push(...children); }
    get text() { return this.children.map((child) => child.text ?? child).join(''); }
  }
  globalThis.document = { createElement: (tag) => new FakeNode(tag), createElementNS: (_, tag) => new FakeNode(tag) };
  try {
    const { decodedText } = await import('../src/dom.js');
    const show = (text) => decodedText(rowOf(text), 'Opens in a new tab');
    const [line, site, ...others] = show('https://\u0440\u0430ypal.example/');
    assert.equal(line.children[0].tag, 'a');
    assert.equal(line.children[0].attributes.href, 'https://xn--ypal-43d9g.example/');
    assert.equal(line.text, 'https://\u0440\u0430ypal.example/');
    assert.equal(site.text, 'Opens in a new tab: xn--ypal-43d9g.example');
    assert.equal(others.length, 0);
    assert.deepEqual(show('https://qrc-ai.com/76xMa').map((node) => node.text), ['https://qrc-ai.com/76xMa']);
    const [plain, ...more] = show('https://bank.example@other.example/');
    assert.deepEqual([plain.children, more], [['https://bank.example@other.example/'], []], 'text only, no link');
  } finally {
    delete globalThis.document;
  }
});
