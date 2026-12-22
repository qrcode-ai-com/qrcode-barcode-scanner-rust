// Unit tests of the functions that draw the scanner: where the codes are on the picture, which part
// of a link is its site, and which colours of the page can be used. The WordPress plugin and the
// Joomla module ship the same files, which the first test holds.
//
//   node --test test/component.test.mjs
import assert from 'node:assert/strict';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { codeShapes, imageFrame, shownPoint, shownSize } from '../plugin/assets/scanner/picture.js';
import { describeDetections, visibleText } from '../plugin/assets/scanner/results.js';
import { chooseLook, contrast, mix, parseColour } from '../plugin/assets/scanner/theme.js';

const HERE = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const ASSETS = join(HERE, 'plugin', 'assets', 'scanner');
const MEDIA = resolve(HERE, '..', 'joomla', 'extension', 'mod_qrcodebarcodescanner', 'media');

test('the WordPress plugin and the Joomla module ship the same scanner', { skip: !existsSync(MEDIA) }, () => {
  const names = readdirSync(ASSETS).sort();
  assert.deepEqual(names, [...readdirSync(join(MEDIA, 'js')), ...readdirSync(join(MEDIA, 'css'))].sort());
  for (const name of names) {
    const twin = join(MEDIA, name.endsWith('.css') ? 'css' : 'js', name);
    assert.ok(readFileSync(join(ASSETS, name)).equals(readFileSync(twin)), name);
  }
});

test('the drawing of the start area is one drawing, silent for screen readers', () => {
  const files = [join(HERE, 'plugin', 'includes', 'markup.php'), join(HERE, 'plugin', 'src', 'scanner', 'index.js')];
  if (existsSync(MEDIA)) files.push(join(MEDIA, '..', 'tmpl', 'default.php'));
  const drawings = files.map((path) => {
    const [svg] = /<svg class(?:Name)?="qrbs__art"[\s\S]*?<\/svg>/.exec(readFileSync(path, 'utf8')) ?? [];
    assert.ok(svg, path);
    assert.match(svg, /aria-hidden="true" focusable="false"/, path);
    return svg.replaceAll('className', 'class').replace(/\s+/g, ' ');
  });
  assert.equal(new Set(drawings).size, 1);
});

// ------------------------------------------------------------------ the site of a link

const rowOf = (text, kind = 'url') => describeDetections({ detections: [
  { symbology: 'qr_code', content: { text, charset: 'utf8' }, payload: kind === 'text' ? { kind } : { kind, url: text } }] })[0];

test('the site of a link is cut out of its text when the text writes it as the browser does', () => {
  for (const [text, ...parts] of [
    ['https://example.com/room-4', 'https://', 'example.com', '/room-4'],
    ['HTTP://Example.COM', 'HTTP://', 'Example.COM', ''],
    ['https://example.com:8443/a?b#c', 'https://', 'example.com', ':8443/a?b#c'],
    ['https://[2001:db8::1]:80/a', 'https://', '[2001:db8::1]', ':80/a'],
    ['https://xn--ypal-43d9g.example/', 'https://', 'xn--ypal-43d9g.example', '/'],
    // An @ after the site is part of the page's address.
    ['https://example.com/@name?to=a@example.com', 'https://', 'example.com', '/@name?to=a@example.com'],
  ]) {
    const row = rowOf(text);
    assert.deepEqual([row.site, row.opens, row.url], [parts, null, new URL(text).href], text);
    assert.equal(row.site.join(''), row.shown);
  }
  for (const text of ['STOCK-4827', 'https://example.com']) {
    assert.deepEqual([rowOf(text, 'text').site, rowOf(text, 'text').opens], [[], null], 'not a link: no site');
  }
});

test('a link names the site it opens when its text writes it otherwise', () => {
  for (const [text, host] of [
    ['https://\u0440\u0430ypal.example/login', 'xn--ypal-43d9g.example'],
    ['https://ex\u00E4mple.com/a', 'xn--exmple-cua.com'],
    ['https://\uFF42ank.example/', 'bank.example'],
    ['https://b%61nk.example/', 'bank.example'],
    ['https://2130706433/', '127.0.0.1'],
    ['https:///other.example/bank.example', 'other.example'],
    ['https://@other.example/', 'other.example'],
  ]) {
    const row = rowOf(text);
    assert.deepEqual([row.opens, row.site, row.shown], [host, [], text], 'named beside the text, and nothing in bold in it');
    assert.equal(new URL(row.url).hostname, host);
  }
});

test('an address with a user name or a password is shown whole and is not a link', () => {
  for (const text of ['https://bank.example@other.example/login', 'https://bank.example:443@other.example/',
    'https://:secret@other.example/', 'https://bank.example%2Flogin@other.example/']) {
    const row = rowOf(text);
    assert.deepEqual([row.url, row.opens, row.site, row.shown], [null, null, [], text], text);
  }
});

test('each character that cannot be seen is shown by its code point, and never sits in a link', () => {
  for (const point of [0x00AD, 0x034F, 0x115F, 0x1160, 0x17B4, 0x180B, 0x2065, 0x2800, 0x3164, 0xFE00, 0xFFA0,
    0xE0001, 0xE0061, 0xE007F, 0xE0100,
    // Shown already before: a control, direction marks and zero-width characters.
    0x0000, 0x007F, 0x061C, 0x200B, 0x200F, 0x202E, 0x2060, 0x2069, 0xFEFF]) {
    const hidden = String.fromCodePoint(point);
    const code = `U+${point.toString(16).toUpperCase().padStart(4, '0')}`;
    assert.deepEqual(visibleText(`a${hidden}b`), { shown: `a\u27E8${code}\u27E9b`, hidden: 1 }, code);
    for (const text of [`https://bank${hidden}.example/`, `https://bank.example/${hidden}x`]) {
      const row = rowOf(text);
      assert.deepEqual([row.url, row.opens, row.site, row.hidden], [null, null, [], 1], `${code} in ${JSON.stringify(text)}`);
    }
  }
});

test('ordinary text keeps its look: letters, line breaks and coloured emoji', () => {
  for (const text of ['STOCK-4827', 'Caf\u00E9 \u6771\u4EAC \u0645\u0631\u062D\u0628\u0627 \uD55C\uAE00', 'a\tb\r\nc',
    'I \u2764\uFE0F QR \u2600\uFE0F']) assert.deepEqual(visibleText(text), { shown: text, hidden: 0 }, text);
  // The selector is only expected after an emoji: anywhere else it is as invisible as the others.
  assert.equal(visibleText('bank\uFE0F.example 1\uFE0F').hidden, 2);
});

// ------------------------------------------------------------------ the picture

// A JPEG header: SOI, an Exif segment with this orientation in either byte order, a frame.
function jpeg(width, height, orientation = null, little = false) {
  const segments = [Buffer.from([0xFF, 0xD8])];
  if (orientation !== null) {
    const tiff = Buffer.alloc(26);
    tiff.write(little ? 'II' : 'MM', 0, 'ascii');
    const u16 = (value, at) => (little ? tiff.writeUInt16LE(value, at) : tiff.writeUInt16BE(value, at));
    const u32 = (value, at) => (little ? tiff.writeUInt32LE(value, at) : tiff.writeUInt32BE(value, at));
    u16(42, 2); u32(8, 4); u16(1, 8); u16(0x0112, 10); u16(3, 12); u32(1, 14); u16(orientation, 18);
    const head = Buffer.from([0xFF, 0xE1, 0, 0, ...Buffer.from('Exif\0\0', 'latin1')]);
    head.writeUInt16BE(2 + 6 + tiff.length, 2);
    segments.push(head, tiff);
  }
  const quantization = Buffer.from([0xFF, 0xDB, 0, 4, 0, 0]);
  const frame = Buffer.from([0xFF, 0xC2, 0, 11, 8, 0, 0, 0, 0, 1, 1, 0x11, 0]);
  frame.writeUInt16BE(height, 5);
  frame.writeUInt16BE(width, 7);
  return Buffer.concat([...segments, quantization, frame]);
}

test('imageFrame reads the stored size and the orientation of each image type', () => {
  const file = (...path) => readFileSync(join(HERE, ...path));
  assert.deepEqual(imageFrame(file('directory-assets', 'banner-772x250.png')), { width: 772, height: 250, orientation: 1 });
  const gif = Buffer.from('GIF89a\0\0\0\0', 'latin1');
  gif.writeUInt16LE(320, 6);
  gif.writeUInt16LE(200, 8);
  assert.deepEqual(imageFrame(gif), { width: 320, height: 200, orientation: 1 });
  const webp = (kind, size, fill) => {
    const bytes = Buffer.alloc(size);
    bytes.write('RIFF', 0, 'latin1');
    bytes.write(`WEBP${kind}`, 8, 'latin1');
    fill(bytes);
    return imageFrame(bytes);
  };
  assert.deepEqual(webp('VP8X', 30, (b) => { b.writeUIntLE(1499, 24, 3); b.writeUIntLE(999, 27, 3); }),
    { width: 1500, height: 1000, orientation: 1 });
  assert.deepEqual(webp('VP8L', 30, (b) => { b[20] = 0x2F; b.writeUInt32LE(479 | (319 << 14), 21); }),
    { width: 480, height: 320, orientation: 1 });
  assert.deepEqual(webp('VP8 ', 30, (b) => { b.writeUInt16LE(480, 26); b.writeUInt16LE(320, 28); }),
    { width: 480, height: 320, orientation: 1 });
  assert.deepEqual(imageFrame(jpeg(640, 480)), { width: 640, height: 480, orientation: 1 });
  for (const little of [false, true]) {
    for (let value = 1; value <= 8; value += 1) {
      assert.deepEqual(imageFrame(jpeg(640, 480, value, little)), { width: 640, height: 480, orientation: value });
    }
  }
  assert.equal(imageFrame(jpeg(640, 480, 9)).orientation, 1);
  // A cut header, an empty size and a file of another type have no frame.
  for (const bytes of [jpeg(640, 480, 6).subarray(0, 40), Buffer.from([0xFF, 0xD8, 0xFF]),
    jpeg(0, 0), Buffer.from('BM\x46\0\0\0', 'latin1'), Buffer.alloc(0)]) {
    assert.equal(imageFrame(bytes), null);
  }
});

test('shownPoint moves a stored point to where a browser shows it, for the eight orientations', () => {
  // Where the stored top left and top right corners of a 40 x 30 picture are shown.
  const shown = {
    1: ['topLeft', 'topRight'], 2: ['topRight', 'topLeft'], 3: ['bottomRight', 'bottomLeft'],
    4: ['bottomLeft', 'bottomRight'], 5: ['topLeft', 'bottomLeft'], 6: ['topRight', 'bottomRight'],
    7: ['bottomRight', 'topRight'], 8: ['bottomLeft', 'topLeft'],
  };
  for (const [orientation, [first, second]] of Object.entries(shown)) {
    const frame = { width: 40, height: 30, orientation: Number(orientation) };
    const { width, height } = shownSize(frame);
    assert.deepEqual([width, height], Number(orientation) >= 5 ? [30, 40] : [40, 30]);
    const at = (name) => [name.endsWith('Right') ? width : 0, name.startsWith('bottom') ? height : 0];
    assert.deepEqual(shownPoint(frame, { x: 0, y: 0 }), at(first), `origin, orientation ${orientation}`);
    assert.deepEqual(shownPoint(frame, { x: 40, y: 0 }), at(second), `top right, orientation ${orientation}`);
  }
});

test('codeShapes draws an outline around a quad, a scan line as its two ends, and nothing without a measure', () => {
  const frame = { width: 100, height: 100, orientation: 1 };
  const at = (kind, points) => ({ occurrences: [{ geometry: { kind, points, reader: 'rxing' } }] });
  const quad = [{ x: 10, y: 10 }, { x: 30, y: 12 }, { x: 28, y: 32 }, { x: 8, y: 30 }];
  const shapes = codeShapes({ detections: [
    at('quad', quad),
    at('segment', [{ x: 20, y: 60 }, { x: 80, y: 60 }]),
    at('partial', quad.slice(0, 3)),
    at('unavailable', []),
    at('quad', [...quad.slice(0, 3), { x: NaN, y: 1 }]),
    { symbology: 'qr_code' },
    { occurrences: [...at('quad', quad).occurrences, ...at('quad', quad).occurrences] },
  ] }, frame);
  assert.deepEqual(shapes.map(({ index }) => index), [0, 1, 6, 6]);
  // The outline leaves the empty margin of the code free: each corner moves out by 8 % of both sides.
  assert.deepEqual(shapes[0].points.map((point) => point.map((value) => Number(value.toFixed(2)))),
    [[8.56, 8.24], [31.76, 10.56], [29.44, 33.76], [6.24, 31.44]]);
  assert.deepEqual(shapes[1].points, [[20, 60], [80, 60]], 'no height is made up');
  assert.deepEqual(codeShapes(null, frame), []);
  assert.deepEqual(codeShapes({ detections: [] }, frame), []);
});

test('the shapes of a real report lie on the codes of its picture', async () => {
  const engine = await import('@qrcode-ai-com/qrcode-barcode-scanner-wasm');
  engine.initSync({ module: readFileSync(fileURLToPath(
    import.meta.resolve('@qrcode-ai-com/qrcode-barcode-scanner-wasm/qrcode-barcode-scanner_bg.wasm'))) });
  const bytes = new Uint8Array(readFileSync(join(HERE, 'test', 'shelf-label.png')));
  const frame = imageFrame(bytes);
  const report = engine.scan_image(bytes, 'full', undefined, undefined, 0);
  const shapes = codeShapes(report, frame);
  assert.deepEqual(shapes.map(({ index }) => report.detections[index].symbology).sort(), ['code128', 'qr_code']);
  for (const { index, points } of shapes) {
    assert.equal(points.length, report.detections[index].symbology === 'qr_code' ? 4 : 2);
    for (const [x, y] of points) assert.ok(x >= 0 && y >= 0 && x <= frame.width && y <= frame.height, `${x} ${y}`);
  }
});

// ------------------------------------------------------------------ the colours of the page

const BLACK = [0, 0, 0, 1];
const WHITE = [255, 255, 255, 1];
const NAVY = [17, 40, 85, 1];

test('parseColour reads what browsers compute, contrast follows WCAG', () => {
  assert.deepEqual(parseColour('rgb(17, 40, 85)'), NAVY);
  assert.deepEqual(parseColour('rgba(0, 0, 0, 0.5)'), [0, 0, 0, 0.5]);
  assert.deepEqual(parseColour('rgb(1 2 3 / 40%)'), [1, 2, 3, 0.4]);
  assert.equal(parseColour('color(srgb 0.1 0.2 0.3)'), null);
  assert.equal(parseColour(''), null);
  assert.equal(contrast(BLACK, WHITE), 21);
  assert.equal(contrast(WHITE, BLACK), 21);
  assert.equal(contrast(NAVY, NAVY), 1);
  assert.equal(contrast([119, 119, 119], [255, 255, 255]).toFixed(2), '4.48');
  assert.deepEqual(mix([255, 255, 255], [0, 0, 0], 0.5), [128, 128, 128]);
});

test('chooseLook takes the button of the page when its text can be read', () => {
  const look = chooseLook({ text: BLACK, surface: WHITE,
    buttons: [{ fill: NAVY, ink: WHITE, radius: '4px' }] });
  assert.equal(look.from, 'page');
  assert.equal(look.scheme, 'light');
  assert.equal(look.accent, 'rgb(17 40 85)');
  assert.equal(look.ink, 'rgb(255 255 255)');
  assert.equal(look.radius, '4px');
});

test('chooseLook uses our colours when those of the page fail', () => {
  const own = (buttons, page = { text: BLACK, surface: WHITE }) => chooseLook({ ...page, buttons });
  const failing = {
    'white on yellow, 1.4 to 1': { fill: [255, 210, 26, 1], ink: WHITE, radius: '0px' },
    'a grey at 4.48 to 1': { fill: [119, 119, 119, 1], ink: WHITE, radius: '0px' },
    'no fill': { fill: [0, 0, 0, 0], ink: BLACK, radius: '0px' },
    'a gradient': { fill: null, ink: WHITE, radius: '0px' },
    'the colour of the page itself': { fill: WHITE, ink: BLACK, radius: '0px' },
    'the grey WordPress gives to a theme that chose none': { fill: [50, 55, 60, 1], ink: WHITE, radius: '0px' },
  };
  for (const [label, button] of Object.entries(failing)) {
    const look = own([button]);
    assert.equal(look.from, 'own', label);
    assert.equal(look.accent, 'rgb(106 79 216)', label);
    assert.equal(look.radius, '0px', `${label}: the corners of the page stay`);
  }
  assert.equal(own([]).from, 'own');
  // On a dark page, a dark blue button would vanish.
  const dark = own([{ fill: NAVY, ink: WHITE, radius: '4px' }], { text: [238, 240, 255, 1], surface: [20, 26, 48, 1] });
  assert.deepEqual([dark.from, dark.scheme, dark.accent], ['own', 'dark', 'rgb(169 139 255)']);
});

test('our own colours, their hover and the muted text pass 4.5 to 1', () => {
  const channels = (value) => /rgb\((\d+) (\d+) (\d+)\)/.exec(value).slice(1).map(Number);
  for (const [text, surface] of [[BLACK, WHITE], [WHITE, BLACK], [[34, 38, 42, 1], [248, 248, 248, 1]],
    [[238, 240, 255, 1], [20, 26, 48, 1]]]) {
    const look = chooseLook({ text, surface, buttons: [] });
    for (const [front, back] of [[look.ink, look.accent], [look.ink, look.hover]]) {
      assert.ok(contrast(channels(front), channels(back)) >= 4.5, `${front} on ${back}`);
    }
    assert.ok(contrast(channels(look.muted), surface) >= 4.5, look.muted);
  }
  // A page whose own text is barely readable keeps it: nothing is made fainter.
  assert.equal(chooseLook({ text: [118, 118, 118, 1], surface: WHITE, buttons: [] }).muted, 'inherit');
});

test('chooseLook keeps corners as the page has them, and a share of the size is a pill', () => {
  const radius = (...values) => chooseLook({ text: BLACK, surface: WHITE,
    buttons: values.map((value) => ({ fill: null, ink: null, radius: value })) }).radius;
  assert.equal(radius('0px', '7.25px'), '0px');
  assert.equal(radius('50%'), '999px');
  assert.equal(radius('0%'), '0%');
  assert.equal(radius('7.25px', '4px'), '4px');
  assert.equal(radius('7.25px'), null);
});
