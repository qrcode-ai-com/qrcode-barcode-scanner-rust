// Unit tests in Node, no browser: the result helpers, the manifests, the byte writers, the
// background's menu handler with a fake browser API, and the files of each store package.
//
//   node --test test/unit.test.mjs
import assert from 'node:assert/strict';
import { existsSync, mkdtempSync, readFileSync, readdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath, pathToFileURL } from 'node:url';
import vm from 'node:vm';
import { crc32, encodePng, readZip, writeZip } from '../scripts/bytes.mjs';
import {
  packageFiles, pinsText, readPins, scannerPackage, sourceFiles,
} from '../scripts/build.mjs';
import { expectedFiles, inspectStore } from '../scripts/inspect.mjs';
import {
  LIMITS, amoMetadata, chromiumListings, firefoxListings, firefoxPages, ninePages,
  firefoxReviewerNotes, listingTexts,
} from '../scripts/listing.mjs';
import {
  CSP, GECKO_ID, ICON_SIZES, NAME, OPTIONAL_HOST_PERMISSIONS, PERMISSIONS, TARGETS, localesFor,
  manifestFor, storeLanguages,
} from '../scripts/manifest.mjs';
import { kindLabel } from '../src/i18n.js';
import { asShown, jpegOrientation, outline, shapes } from '../src/picture.js';
import { TOOLS, exactRegion } from '../src/region.js';
import { regions, routes } from '../src/resources.js';
import {
  chooseProfile, describeDetections, finalState, fromBase64, openableUrl, payloadName,
  siteParts, symbologyName, toBase64, visibleText,
} from '../src/results.js';
import { decodePng } from './pictures.mjs';

const HERE = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const own = JSON.parse(readFileSync(join(HERE, 'package.json'), 'utf8'));
const CODES = readdirSync(join(HERE, 'src', '_locales')).sort();
const catalogs = Object.fromEntries(CODES.map((code) => [code, JSON.parse(readFileSync(
  join(HERE, 'src', '_locales', code, 'messages.json'), 'utf8'))]));

const detection = (symbology, text, payload, extra = {}) => ({
  symbology, content: { text, raw: Buffer.from(text).toString('base64'), charset: 'utf8' },
  payload, corners: null, meta: {}, engines: ['rxing'], occurrences: [{}], ...extra,
});
const mixed = {
  detections: [
    detection('qr_code', 'https://qrc-ai.com/76xMa',
      { kind: 'url', url: 'https://qrc-ai.com/76xMa' }),
    detection('code128', 'STOCK-4827', { kind: 'text' }),
  ],
  trace: { budget_exhausted: false, engine_panics: 0 },
};

// ------------------------------------------------------------------ results.js

test('symbologies and payloads have human names, and newer wire values pass through', () => {
  assert.equal(symbologyName('qr_code'), 'QR Code');
  assert.equal(symbologyName('code128'), 'Code 128');
  assert.equal(symbologyName('future_code'), 'future_code');
  assert.equal(symbologyName('toString'), 'toString');
  assert.equal(payloadName({ kind: 'url' }), 'Link');
  assert.equal(payloadName({ kind: 'wifi' }), 'Wi-Fi network');
  assert.equal(payloadName(undefined), 'Text');
  assert.equal(payloadName({ kind: 'later' }), 'later');
});

test('only an http or https link can be opened, never a scheme that runs or reads', () => {
  const link = (url) => openableUrl({ payload: { kind: 'url', url } });
  assert.equal(link('https://qrc-ai.com/76xMa'), 'https://qrc-ai.com/76xMa');
  assert.equal(link('http://example.com/a b'), 'http://example.com/a%20b');
  for (const bad of ['javascript:alert(1)', 'data:text/html,x', 'file:///etc/passwd',
    'chrome://settings', 'not a url', '']) {
    assert.equal(link(bad), null, bad);
  }
  assert.equal(openableUrl({ payload: { kind: 'text' } }), null);
  const gs1 = 'https://id.gs1.org/01/09506000134352';
  assert.equal(openableUrl({ payload: { kind: 'gs1_digital_link', url: gs1 } }), gs1);
});

test('hidden and direction-changing characters are shown as marks, and counted', () => {
  assert.deepEqual(visibleText('plain\ttext\n'), { shown: 'plain\ttext\n', hidden: 0 });
  const spoof = `https://example.com/${String.fromCodePoint(0x202E)}gpj.exe`;
  const { shown, hidden } = visibleText(spoof);
  assert.equal(hidden, 1);
  assert.equal(shown, 'https://example.com/⟨U+202E⟩gpj.exe');
  const zero = visibleText(`a${String.fromCodePoint(0x200B)}b${String.fromCodePoint(0x7)}c`);
  assert.deepEqual(zero, { shown: 'a⟨U+200B⟩b⟨U+0007⟩c', hidden: 2 });
});

const linkRow = (text, url = text) => describeDetections({ detections: [
  detection('qr_code', text, { kind: 'url', url })] })[0];

test('each character that cannot be seen is shown as a mark, and never sits in a link', () => {
  // Soft hyphen, joiners, fillers, the blank braille pattern, variation selectors and tags, then
  // those shown from the first version on: a control, direction marks and zero-width characters.
  for (const point of [0x00AD, 0x034F, 0x115F, 0x1160, 0x17B4, 0x180B, 0x2065, 0x2800, 0x3164,
    0xFE00, 0xFFA0, 0xE0001, 0xE0061, 0xE007F, 0xE0100, 0x0000, 0x007F, 0x061C, 0x200B, 0x200F,
    0x202E, 0x2060, 0x2069, 0xFEFF]) {
    const character = String.fromCodePoint(point);
    const mark = `⟨U+${point.toString(16).toUpperCase().padStart(4, '0')}⟩`;
    assert.deepEqual(visibleText(`a${character}b`), { shown: `a${mark}b`, hidden: 1 }, mark);
    for (const text of [`https://bank${character}.example/`, `https://bank.example/${character}x`]) {
      assert.equal(linkRow(text).url, null, `${mark} in a link`);
      assert.equal(linkRow(text).text, text, 'the exact text is kept for copying');
      // The scanner may give the address without the character: the text still holds it.
      assert.equal(linkRow(text, 'https://bank.example/').url, null, `${mark} in the text only`);
    }
  }
});

test('ordinary text keeps its look: letters, line breaks and coloured emoji', () => {
  for (const text of ['STOCK-4827', 'Café 東京 مرحبا 한글', 'a\tb\r\nc', 'I ❤\uFE0F QR ☀\uFE0F']) {
    assert.deepEqual(visibleText(text), { shown: text, hidden: 0 }, text);
  }
  // The selector belongs after an emoji: anywhere else it is as invisible as the others.
  assert.equal(visibleText('bank\uFE0F.example 1\uFE0F').hidden, 2);
});

test('an address with a user name or a password cannot be opened', () => {
  for (const text of ['https://bank.example@other.example/pay',
    'https://bank.example:443@other.example/', 'https://:secret@other.example/',
    'https://bank.example%2Flogin@other.example/', 'https://bank.example:x@y@other.example']) {
    const { shown, url, host } = linkRow(text);
    assert.deepEqual([shown, url, host], [text, null, null], text);
  }
  // An @ after the site is part of the page's address.
  const page = 'https://example.com/@name?to=a@example.com';
  assert.equal(linkRow(page).url, page);
});

test('a link names the site it opens when the text writes it otherwise', () => {
  for (const [text, host] of [
    ['https://\u0440\u0430ypal.example/login', 'xn--ypal-43d9g.example'],
    ['https://пример.example/', 'xn--e1afmkfd.example'],
    ['https://\uFF42ank.example/', 'bank.example'],
    ['https://b%61nk.example/', 'bank.example'],
    ['https://2130706433/', '127.0.0.1'],
    ['https:///other.example/bank.example', 'other.example'],
    ['https://@other.example/', 'other.example'],
  ]) {
    const row = linkRow(text);
    assert.equal(row.url, new URL(text).href, text);
    assert.equal(row.host, host, text);
  }
  assert.equal(linkRow('shop.example', 'https://other.example/').host, 'other.example');
  for (const text of ['https://qrc-ai.com/76xMa', 'HTTP://EXAMPLE.COM/A',
    'https://example.com:8443/a', ' https://example.com?q=1\n', 'https://xn--ypal-43d9g.example/',
    'http://[::1]:80/']) {
    assert.notEqual(linkRow(text).url, null, text);
    assert.equal(linkRow(text).host, null, text);
  }
  assert.equal(describeDetections(mixed)[1].host, null);
});

test('a link shows in bold the site it opens, or nothing in bold', () => {
  const parts = (shown, url = shown) => {
    const found = siteParts(shown, url);
    if (found) assert.equal(found.join(''), shown);
    return found && found[1];
  };
  assert.equal(parts('https://qrc-ai.com/76xMa'), 'qrc-ai.com');
  assert.equal(parts('HTTPS://Example.COM:8443/a?b=c@d.example#e'), 'Example.COM');
  assert.equal(parts('http://[::1]:8080/'), '[::1]');
  assert.equal(parts(' https://example.com?q=1\n'), 'example.com');
  // Letters that only look like those of the site are not in bold: the site is named beside.
  assert.equal(parts('https://\u0440\u0430ypal.example/'), null);
  assert.equal(parts('https://bank.example@other.example/pay'), null);
  // The text of a code can leave the scheme out.
  assert.equal(parts('example.com/menu', 'https://example.com/menu'), 'example.com');
  // Anything the text does not show as it is gets no bold at all.
  assert.equal(parts('https://exa⟨U+200B⟩mple.com/', 'https://exa\u200Bmple.com/'), null);
  assert.equal(parts('https:/example.com/'), null);
  assert.equal(parts('https://a.example/', 'https://b.example/'), null);
  assert.equal(parts('tel:+33100000000', 'not a url'), null);
});

test('a report becomes rows with the exact text kept for copying', () => {
  const rows = describeDetections(mixed);
  assert.deepEqual(rows.map((row) => [row.format, row.kind, row.text, row.url]), [
    ['QR Code', 'Link', 'https://qrc-ai.com/76xMa', 'https://qrc-ai.com/76xMa'],
    ['Code 128', 'Text', 'STOCK-4827', null],
  ]);
  const lossy = describeDetections({ detections: [detection('qr_code', 'a�', { kind: 'text' },
    { content: { text: 'a�', raw: 'YYA=', charset: 'unknown' }, occurrences: [{}, {}] })] });
  assert.equal(lossy[0].lossy, true);
  assert.equal(lossy[0].raw, 'YYA=');
  assert.equal(lossy[0].occurrences, 2);
  assert.deepEqual(describeDetections({}), []);
});

test('the final state follows the page contract', () => {
  assert.equal(finalState(mixed), 'result');
  assert.equal(finalState({ detections: [], trace: { budget_exhausted: false } }), 'empty');
  assert.equal(finalState({ detections: [], trace: { budget_exhausted: true } }), 'inconclusive');
  assert.equal(chooseProfile('frame'), 'frame');
  assert.equal(chooseProfile('slow'), 'full');
  assert.equal(chooseProfile(null), 'full');
});

test('base64 round-trips bytes larger than one chunk', () => {
  const bytes = new Uint8Array(0x8000 * 3 + 17).map((_, index) => (index * 31) & 0xFF);
  assert.deepEqual(fromBase64(toBase64(bytes)), bytes);
  assert.equal(toBase64(new Uint8Array([0, 255, 1])), 'AP8B');
});

test('every format the engine reads has its name, in the page and in the store text', async () => {
  const vendor = join(HERE, 'node_modules', '@qrcode-ai-com', 'qrcode-barcode-scanner-wasm');
  const engine = await import(pathToFileURL(join(vendor, 'qrcode-barcode-scanner.js')).href);
  engine.initSync({ module: readFileSync(join(vendor, 'qrcode-barcode-scanner_bg.wasm')) });
  const { symbologies } = engine.capabilities();
  assert.equal(symbologies.length, 20);
  const { long } = listingTexts();
  assert.match(long, new RegExp(`^- ${symbologies.length} formats: `, 'm'));
  const listed = /formats: (.*)\.$/m.exec(long)[1].split(/, | and /);
  assert.deepEqual(listed.sort(), symbologies.map(symbologyName).sort());
});

// ------------------------------------------------------------------ picture.js

/** The first bytes of a JPEG whose EXIF block, after an unrelated one, holds `value`. */
function jpegWith(value, little) {
  const word = (number) => (little ? [number, 0] : [0, number]);
  const long = (number) => (little ? [number, 0, 0, 0] : [0, 0, 0, number]);
  return new Uint8Array([0xFF, 0xD8, 0xFF, 0xE0, 0, 4, 1, 1, 0xFF, 0xE1, 0, 46,
    ...Buffer.from('Exif\0\0'), ...Buffer.from(little ? 'II' : 'MM'), ...word(42), ...long(8),
    ...word(2), ...(little ? [0x0F, 1] : [1, 0x0F]), ...word(2), ...long(1), ...long(0),
    ...(little ? [0x12, 1] : [1, 0x12]), ...word(3), ...long(1), ...word(value), 0, 0,
    ...long(0), 0xFF, 0xDA]);
}

test('the orientation of a phone\'s photo is read, and a broken file has none', () => {
  for (const little of [true, false]) {
    for (let value = 1; value <= 8; value += 1) {
      assert.equal(jpegOrientation(jpegWith(value, little)), value, `${value} ${little}`);
    }
    assert.equal(jpegOrientation(jpegWith(0, little)), 1);
    assert.equal(jpegOrientation(jpegWith(9, little)), 1);
    const whole = jpegWith(6, little);
    for (let length = 0; length < 50; length += 1) {
      assert.equal(jpegOrientation(whole.subarray(0, length)), 1, `${length} bytes`);
    }
    // Bytes that start inside a larger buffer.
    const padded = new Uint8Array([9, 9, 9, ...whole]);
    assert.equal(jpegOrientation(padded.subarray(3)), 6);
  }
  assert.equal(jpegOrientation(encodePng(2, 2, new Uint8Array(16))), 1);
});

test('a stored pixel is placed where its orientation shows it', () => {
  // EXIF names the side of the picture the first row and the first column are on. The stored
  // picture is 40 by 30: its first corner, and the end of its first row.
  const places = { 1: ['top left', 'top right'], 2: ['top right', 'top left'],
    3: ['bottom right', 'bottom left'], 4: ['bottom left', 'bottom right'],
    5: ['top left', 'bottom left'], 6: ['top right', 'bottom right'],
    7: ['bottom right', 'top right'], 8: ['bottom left', 'top left'] };
  for (const [key, corners] of Object.entries(places)) {
    const orientation = Number(key);
    const [width, height] = orientation < 5 ? [40, 30] : [30, 40];
    const named = [{ x: 0, y: 0 }, { x: 40, y: 0 }].map((point) => {
      const { x, y } = asShown(point, orientation, width, height);
      assert.ok([0, width].includes(x) && [0, height].includes(y), `${orientation}: ${x} ${y}`);
      return `${y === 0 ? 'top' : 'bottom'} ${x === 0 ? 'left' : 'right'}`;
    });
    assert.deepEqual(named, corners, key);
  }
});

test('a code has one outline per place it was seen, and a barcode a line', () => {
  const square = [{ x: 0, y: 0 }, { x: 100, y: 0 }, { x: 100, y: 100 }, { x: 0, y: 100 }];
  const line = [{ x: 5, y: 9 }, { x: 95, y: 9 }];
  const seen = (...points) => points.map((list) => ({ geometry: { points: list } }));
  const report = { detections: [
    { occurrences: seen(square, square) },
    { occurrences: [...seen([{ x: 1, y: NaN }, { x: 2, y: 2 }], [{ x: 1, y: 1 }], undefined), {},
      null] },
    { occurrences: seen(line) }, {},
  ] };
  assert.deepEqual(shapes(report).map(({ index, points }) => [index, points.length]),
    [[0, 4], [0, 4], [2, 2]]);
  assert.deepEqual(shapes({}), []);
  assert.deepEqual(shapes(null), []);
  assert.equal(outline(square), 'M-4.0 -4.0L104.0 -4.0L104.0 104.0L-4.0 104.0Z');
  assert.equal(outline(line), 'M5.0 9.0L95.0 9.0');
});

// ------------------------------------------------------------------ languages

test('every catalog holds the same messages, complete and without markup', () => {
  const keys = Object.keys(catalogs.en).sort();
  assert.equal(CODES.length, 59);
  assert.deepEqual(CODES, Object.keys(regions).sort());
  for (const [code, catalog] of Object.entries(catalogs)) {
    assert.deepEqual(Object.keys(catalog).sort(), keys, code);
    for (const [key, { message }] of Object.entries(catalog)) {
      assert.ok(message.trim() === message && message !== '', `${code} ${key}`);
      assert.doesNotMatch(message, /[<>\u2014]|\$\w+\$/, `${code} ${key}`);
    }
    assert.equal(catalog.uiLocale.message, code, code);
    assert.ok(catalog.extensionName.message.length <= LIMITS.name, code);
    assert.ok(catalog.extensionDescription.message.length <= LIMITS.short, code);
  }
});

test('the page and the code ask only for messages the catalogs hold', () => {
  const html = readFileSync(join(HERE, 'src', 'scanner.html'), 'utf8');
  const code = ['scanner.js', 'i18n.js', 'background.js']
    .map((name) => readFileSync(join(HERE, 'src', name), 'utf8')).join('\n');
  const asked = new Set([...html.matchAll(/data-msg(?:-label)?="(\w+)"/g),
    ...code.matchAll(/\bt\('(\w+)'\)/g),
    ...code.matchAll(/getMessage\('(\w+)'\)/g)].map((match) => match[1]));
  assert.ok(asked.size > 25, `${asked.size} messages`);
  for (const key of asked) assert.ok(Object.hasOwn(catalogs.en, key), key);
  const t = (key) => catalogs.fr[key].message;
  assert.equal(kindLabel('Link', t), catalogs.fr.link.message);
  assert.equal(kindLabel('Contact (vCard)', t), `${catalogs.fr.contact.message} (vCard)`);
  assert.equal(kindLabel('GS1 Digital Link', t), 'GS1 Digital Link');
  assert.equal(kindLabel('later', t), 'later');
});

test('the tool links follow the browser\'s language and region, or are hidden', () => {
  assert.equal(exactRegion('fr', 'fr'), 'fr-FR');
  assert.equal(exactRegion('fr', 'fr-CA'), 'fr-CA');
  // A region without pages takes those of its language, never a page in another one.
  assert.equal(exactRegion('fr', 'fr-CH'), 'fr-FR');
  assert.equal(exactRegion('en_AU', 'en-AU'), 'en-GB');
  assert.equal(exactRegion('en', 'en-CA'), 'en-US');
  assert.equal(exactRegion('es_419', 'es-419'), 'es-MX');
  assert.equal(exactRegion('es_419', 'es-CO'), 'es-MX');
  assert.equal(exactRegion('es', 'es-AR'), 'es-MX');
  assert.equal(exactRegion('es', 'es-ES'), 'es-ES');
  assert.equal(exactRegion('es', 'es'), 'es-ES');
  assert.equal(exactRegion('sr', 'sr-Latn-RS'), null);
  assert.equal(exactRegion('hr', 'hr-HR'), null);
  // The store texts and the extension give a language the same pages.
  for (const [code, entry] of Object.entries(existsSync(join(HERE, 'listing',
    'chromium-translations.json')) ? chromiumListings(listingTexts(), 'chrome') : {})) {
    assert.equal(entry.region ?? null, regions[code], code);
  }
  assert.equal(exactRegion('en', 'en-US'), 'en-US');
  assert.equal(exactRegion('en_GB', 'en-GB'), 'en-GB');
  assert.equal(exactRegion('zh_TW', 'zh-TW'), 'zh-TW');
  // The Norwegian pages are Bokmål; the English catalog stands in for a language without one.
  assert.equal(exactRegion('no', 'nb-NO'), 'no-NO');
  assert.equal(exactRegion('en', 'nn-NO'), null);
  assert.equal(exactRegion('en', 'xx'), null);
  assert.equal(exactRegion('am', 'am'), null);
  assert.equal(exactRegion('en', undefined), null);
  assert.equal(exactRegion('../en', 'en'), null);
  for (const [region, pages] of Object.entries(routes)) {
    const links = TOOLS.map((tool) => pages[tool]);
    assert.equal(new Set(links).size, 6, region);
    for (const link of Object.values(pages)) {
      assert.ok(link.startsWith(`https://qrcode-ai.com/${region}/`), link);
    }
    // The two guides of this extension exist in American English only.
    assert.equal(Object.keys(pages).length, region === 'en-US' ? 8 : 6, region);
  }
});

// ------------------------------------------------------------------ manifests

test('every manifest asks for its short list of permissions and no site at install', () => {
  assert.deepEqual(PERMISSIONS, {
    chrome: ['contextMenus', 'activeTab'], edge: ['contextMenus', 'activeTab'],
    firefox: ['contextMenus'], safari: ['contextMenus', 'activeTab'],
  });
  for (const target of TARGETS) {
    const manifest = manifestFor(target, own.version);
    assert.equal(manifest.manifest_version, 3);
    assert.deepEqual(manifest.permissions, PERMISSIONS[target]);
    assert.equal(manifest.host_permissions, undefined);
    assert.deepEqual(manifest.optional_host_permissions, OPTIONAL_HOST_PERMISSIONS);
    assert.equal(manifest.content_security_policy.extension_pages, CSP);
    assert.equal(manifest.update_url, undefined);
    assert.equal(manifest.default_locale, 'en');
    assert.equal(manifest.name, '__MSG_extensionName__');
    assert.equal(manifest.description, '__MSG_extensionDescription__');
    assert.equal(manifest.version, own.version);
  }
  assert.equal(catalogs.en.extensionName.message, NAME);
  // 'wasm-unsafe-eval' lets the module compile; nothing else may run but the package's files.
  assert.equal(CSP, "script-src 'self' 'wasm-unsafe-eval'; object-src 'self'");
});

test('Chrome and Edge leave out the languages they never open; Firefox and Safari take all', () => {
  assert.equal(localesFor('chrome', CODES).length, 57);
  assert.deepEqual(localesFor('edge', CODES), localesFor('chrome', CODES));
  assert.deepEqual(CODES.filter((code) => !localesFor('chrome', CODES).includes(code)),
    ['is', 'zh_HK']);
  // Chrome 149 in Norwegian reads _locales/nb and shows English without it.
  assert.ok(['nb', 'no'].every((code) => localesFor('chrome', CODES).includes(code)));
  assert.deepEqual(localesFor('firefox', CODES), CODES);
  assert.deepEqual(localesFor('safari', CODES), CODES);
});

test('Chrome, Edge and Safari run a service worker; Firefox an event page with its ID', () => {
  for (const target of ['chrome', 'edge']) {
    const manifest = manifestFor(target, own.version);
    assert.deepEqual(manifest.background, { service_worker: 'background.js' });
    assert.equal(manifest.browser_specific_settings, undefined);
    assert.equal(manifest.minimum_chrome_version, '103');
  }
  const safari = manifestFor('safari', own.version);
  assert.deepEqual(safari.background, { service_worker: 'background.js' });
  // Safari 26.0 is the first to read 'wasm-unsafe-eval' in an extension policy.
  assert.deepEqual(safari.browser_specific_settings, { safari: { strict_min_version: '26.0' } });
  assert.equal(safari.minimum_chrome_version, undefined);
  const firefox = manifestFor('firefox', own.version);
  assert.deepEqual(firefox.background, { scripts: ['background.js'] });
  assert.deepEqual(firefox.browser_specific_settings, { gecko: {
    id: GECKO_ID, strict_min_version: '142.0', data_collection_permissions: { required: ['none'] },
  } });
  assert.throws(() => manifestFor('opera', own.version), /unknown target/);
});

// ------------------------------------------------------------------ bytes

test('CRC-32, zip and PNG writers give fixed bytes', () => {
  assert.equal(crc32(Buffer.from('123456789')), 0xCBF43926);
  const files = new Map([['b.txt', Buffer.from('second')], ['a/x.bin', Buffer.alloc(5000, 7)]]);
  const first = writeZip(files);
  assert.deepEqual(writeZip(new Map([...files].reverse())), first);
  const read = readZip(first);
  assert.deepEqual([...read.keys()], ['a/x.bin', 'b.txt']);
  assert.deepEqual(read.get('a/x.bin'), Buffer.alloc(5000, 7));
  for (const bad of ['../x', 'a/../../x', '/etc/x', 'a\\b', 'C:/x', './x']) {
    assert.throws(() => readZip(writeZip(new Map([[bad, Buffer.from('x')]]))), /unsafe entry/,
      bad);
  }
  const png = encodePng(2, 1, new Uint8Array([255, 0, 0, 255, 0, 0, 255, 128]));
  assert.deepEqual([...png.subarray(0, 8)], [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]);
  assert.equal(png.readUInt32BE(16), 2);
  assert.equal(png.readUInt32BE(20), 1);
});

test('the icons are the palm logo at each size', () => {
  for (const size of ICON_SIZES) {
    const { width, height, rgba } = decodePng(readFileSync(
      join(HERE, 'src', 'icons', `icon-${size}.png`)));
    assert.deepEqual([width, height], [size, size]);
    assert.equal(rgba[(size * (size >> 1) + (size >> 1)) * 4 + 3], 255, `${size}: a solid centre`);
  }
  const logo = decodePng(readFileSync(join(HERE, 'listing', 'assets', 'logo-300.png')));
  assert.deepEqual([logo.width, logo.height], [300, 300]);
});

test('the Chrome store icon is 128 px: 96 px of art inside 16 px of transparent margin', () => {
  const { width, height, rgba } = decodePng(readFileSync(
    join(HERE, 'listing', 'assets', 'icon-128.png')));
  assert.deepEqual([width, height], [128, 128]);
  let [left, top, right, bottom] = [width, height, -1, -1];
  for (let y = 0; y < height; y += 1) {
    for (let x = 0; x < width; x += 1) {
      if (rgba[(y * width + x) * 4 + 3] === 0) continue;
      [left, top] = [Math.min(left, x), Math.min(top, y)];
      [right, bottom] = [Math.max(right, x), Math.max(bottom, y)];
    }
  }
  assert.deepEqual([left, top, right, bottom], [16, 16, 111, 111]);
});

// The store pictures and the Chrome and Edge translations are in the repository, not in the source
// package, where these tests are skipped.
const inRepository = existsSync(join(HERE, 'listing', 'images'));
const repositoryOnly = { skip: !inRepository && 'in the repository only' };
test('the committed store images have the sizes the stores take', repositoryOnly, () => {
  const sizes = {
    'promo-marquee-1400x560.png': [1400, 560],
    'promo-small-440x280.png': [440, 280],
    'screenshot-1-scan-1280x800.png': [1280, 800],
    'screenshot-2-popup-1280x800.png': [1280, 800],
    'screenshot-3-menu-1280x800.png': [1280, 800],
    'screenshot-4-report-1280x800.png': [1280, 800],
  };
  const folder = join(HERE, 'listing', 'images');
  const entries = readdirSync(folder).sort();
  assert.deepEqual(entries.filter((name) => name.includes('.')), Object.keys(sizes));
  const size = (path, name) => {
    const bytes = readFileSync(path);
    if (name.endsWith('.png')) {
      assert.deepEqual([...bytes.subarray(0, 8)],
        [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A], name);
      return [bytes.readUInt32BE(16), bytes.readUInt32BE(20)];
    }
    assert.equal(bytes.toString('latin1', 0, 4) + bytes.toString('latin1', 8, 12), 'RIFFWEBP', name);
    const kind = bytes.toString('latin1', 12, 16);
    if (kind === 'VP8X') return [bytes.readUIntLE(24, 3) + 1, bytes.readUIntLE(27, 3) + 1];
    assert.equal(kind, 'VP8 ', name);
    return [bytes.readUInt16LE(26) & 0x3FFF, bytes.readUInt16LE(28) & 0x3FFF];
  };
  for (const [name, expected] of Object.entries(sizes)) {
    assert.deepEqual(size(join(folder, name), name), expected, name);
  }
  // The popup and the report of each other language, shown by the translated pages.
  for (const language of entries.filter((name) => !name.includes('.'))) {
    const pictures = readdirSync(join(folder, language)).sort();
    assert.deepEqual(pictures.map((name) => name.replace(/\.(png|webp)$/, '')),
      ['screenshot-2-popup-1280x800', 'screenshot-4-report-1280x800'], language);
    for (const name of pictures) {
      assert.deepEqual(size(join(folder, language, name), name), [1280, 800], `${language}/${name}`);
    }
  }
});

// ------------------------------------------------------------------ background.js

function background({ fetchPlan = [], granted = false, target = 'chrome' } = {}) {
  const listeners = {};
  const created = [];
  const fetched = [];
  const event = (name) => ({ addListener: (fn) => { listeners[name] = fn; } });
  const chrome = {
    i18n: { getMessage: (key) => catalogs.fr[key].message },
    runtime: {
      id: 'extension-id',
      lastError: undefined,
      getURL: (path) => `chrome-extension://extension-id/${path}`,
      getManifest: () => manifestFor(target, own.version),
      onInstalled: event('installed'),
      onStartup: event('startup'),
      onMessage: event('message'),
    },
    contextMenus: {
      removeAll: (done) => { created.length = 0; done(); },
      create: (props, done) => { created.push(props); done(); },
      onClicked: event('clicked'),
    },
    tabs: { create: async (props) => { created.push({ tab: props }); return { id: 9 }; } },
    permissions: { contains: async () => granted },
  };
  const fetchStub = async (url, init) => {
    fetched.push([url, init.credentials]);
    const step = fetchPlan.shift() ?? { throws: true };
    if (step.throws) throw new TypeError('Failed to fetch');
    return { ok: step.status === 200, status: step.status, headers: { get: () => 'image/png' },
      arrayBuffer: async () => new Uint8Array([1, 2, 3]).buffer };
  };
  // The background waits 300 ms before trying the page's own site again; run short waits now.
  const setTimeoutNow = (fn, ms) => { if (ms < 1000) fn(); return 0; };
  const context = vm.createContext({ chrome, fetch: fetchStub, btoa, URL, setTimeout: setTimeoutNow,
    Promise, Map, Uint8Array, String, Date, Number, Error, TypeError });
  vm.runInContext(readFileSync(join(HERE, 'src', 'background.js'), 'utf8'), context);
  // Objects made inside the vm have another realm's prototypes; compare plain copies.
  const plain = (value) => JSON.parse(JSON.stringify(value));
  return { context, listeners, created, fetched, plain };
}

const own_ = { id: 'extension-id', url: 'chrome-extension://extension-id/scanner.html' };
const take = (listeners, message, sender = own_) => new Promise((resolve) => {
  const async = listeners.message(message, sender, resolve);
  if (!async) setTimeout(() => resolve('no answer'), 10);
});

test('the menu item is created once, for images only, in the browser\'s language', () => {
  const { listeners, created, plain } = background();
  listeners.installed();
  listeners.startup();
  assert.deepEqual(plain(created),
    [{ id: 'scan-image', title: catalogs.fr.scanMenu.message, contexts: ['image'] }]);
  assert.equal(catalogs.fr.scanMenu.message, 'Scanner cette image');
});

test('a click opens the scanner next to the tab, and the page takes the bytes once', async () => {
  const { context, listeners, created, fetched, plain } = background({
    fetchPlan: [{ status: 200 }] });
  const id = await context.onMenuClicked({ menuItemId: 'scan-image',
    srcUrl: 'https://cdn.example/a.png', pageUrl: 'https://example.org/' }, { id: 4, index: 2 });
  const url = `chrome-extension://extension-id/scanner.html?request=${id}`;
  assert.deepEqual(plain(created.at(-1)), { tab: { url, index: 3, openerTabId: 4 } });
  const answer = plain(await take(listeners, { type: 'qrscan:take-request', id }));
  assert.equal(answer.ok, true);
  assert.equal(answer.base64, 'AQID');
  assert.equal(answer.host, 'cdn.example');
  assert.deepEqual(fetched, [['https://cdn.example/a.png', 'omit']]);
  assert.deepEqual(plain(await take(listeners, { type: 'qrscan:take-request', id })),
    { ok: false, reason: 'expired' });
  assert.equal(await context.onMenuClicked({ menuItemId: 'other', srcUrl: 'x' }, {}), null);
});

test('the background tells the page why an image could not be read', async () => {
  const reasons = async (srcUrl, plan, pageUrl = 'https://example.org/', granted = false) => {
    const { context } = background({ fetchPlan: plan, granted });
    return JSON.parse(JSON.stringify(await context.readImage(srcUrl, pageUrl)));
  };
  assert.equal((await reasons('blob:https://example.org/1', [])).reason, 'unsupported');
  assert.equal((await reasons('file:///tmp/a.png', [])).scheme, 'file');
  assert.deepEqual(await reasons('https://cdn.example/a.png', [{ status: 404 }]), {
    srcUrl: 'https://cdn.example/a.png', host: 'cdn.example', scheme: 'https', ok: false,
    reason: 'http', status: 404 });
  const closed = await reasons('https://cdn.example:8443/a.png',
    [{ throws: true }, { throws: true }]);
  assert.equal(closed.reason, 'permission');
  assert.equal(closed.pattern, 'https://cdn.example/*');
  assert.equal((await reasons('https://cdn.example/a.png', [{ throws: true }, { throws: true }],
    'https://example.org/', true)).reason, 'unreadable');
  // A sign-in image: refused without cookies, read with them.
  const signedIn = await reasons('https://cdn.example/a.png', [{ status: 403 }, { status: 200 }]);
  assert.equal(signedIn.ok, true);
});

test('an image of the page\'s own site is tried again once, for the activeTab grant', async () => {
  const { context, fetched } = background({ fetchPlan: [{ throws: true }, { throws: true },
    { status: 200 }] });
  const answer = await context.readImage('https://example.org/a.png', 'https://example.org/page');
  assert.equal(answer.ok, true);
  assert.equal(fetched.length, 3);
});

test('in Firefox, which has no such grant, the page asks for the site at once', async () => {
  const { context, fetched } = background({ target: 'firefox',
    fetchPlan: [{ throws: true }, { throws: true }] });
  const answer = await context.readImage('https://example.org/a.png', 'https://example.org/page');
  assert.equal(answer.reason, 'permission');
  assert.equal(answer.pattern, 'https://example.org/*');
  assert.equal(fetched.length, 2);
});

test('messages from anything but the extension\'s own pages are ignored', async () => {
  const { context, listeners } = background({ fetchPlan: [{ status: 200 }] });
  const id = await context.onMenuClicked(
    { menuItemId: 'scan-image', srcUrl: 'https://cdn.example/a.png' }, { id: 1, index: 0 });
  for (const sender of [{ id: 'other', url: 'chrome-extension://other/x' },
    { id: 'extension-id', url: 'https://example.org/' }]) {
    assert.equal(listeners.message({ type: 'qrscan:take-request', id }, sender, () => {}), false);
  }
  assert.equal((await take(listeners, { type: 'qrscan:take-request', id })).ok, true);
  assert.equal(listeners.message({ type: 'other' }, own_, () => {}), false);
});

// ------------------------------------------------------------------ store packages

test('each store package holds exactly the expected files, with the pinned module', () => {
  const scanner = scannerPackage();
  assert.equal(scanner.version, own.dependencies['@qrcode-ai-com/qrcode-barcode-scanner-wasm']);
  assert.equal(scanner.wasm_sha256, own.config.wasmSha256);
  assert.match(scanner.integrity, /^sha512-/);
  for (const target of TARGETS) {
    const files = packageFiles(target, scanner, own.version);
    assert.deepEqual([...files.keys()].sort(), expectedFiles(target));
    const { wasmSha256 } = inspectStore(target, readZip(writeZip(files)));
    assert.equal(wasmSha256, own.config.wasmSha256);
    const notice = files.get('NOTICE.md').toString();
    assert.doesNotMatch(notice, /AGPL/);
    assert.match(notice, /extension is available under the MIT License, and the scanner engine it bundles under\nMIT AND Apache-2\.0 AND ISC/);
    assert.match(notice, /GS1 Barcode Syntax Dictionary/);
    assert.ok(files.has('vendor/qrcode-barcode-scanner-wasm/NOTICE'), 'the engine NOTICE travels with it');
    assert.match(notice, new RegExp(scanner.source_revision));
  }
});

test('SHA256SUMS pins one hash per archive, in sha256sum form, sorted by name', repositoryOnly, () => {
  const pins = readPins(join(HERE, 'SHA256SUMS'));
  const names = [...TARGETS.map((target) => `qrcode-barcode-scanner-${target}-${own.version}.zip`),
    `qrcode-barcode-scanner-source-${own.version}.zip`].sort();
  assert.deepEqual([...pins.keys()], names);
  for (const hash of pins.values()) assert.match(hash, /^[0-9a-f]{64}$/);
  const archives = [...pins].map(([path, sha256]) => ({ path, sha256 })).reverse();
  assert.equal(pinsText(archives), readFileSync(join(HERE, 'SHA256SUMS'), 'utf8'));
  // An extracted source package has no pin: the build there only builds.
  assert.equal(readPins(join(mkdtempSync(join(tmpdir(), 'qrscan-pins-')), 'SHA256SUMS')), null);
});

test('the source package rebuilds the stores and quotes no archive hash', repositoryOnly, () => {
  const files = sourceFiles(own.version);
  const top = `qrcode-barcode-scanner-browser-extension-${own.version}/`;
  const inside = [...files.keys()].map((name) => name.slice(top.length));
  for (const need of ['SOURCE.md', 'package-lock.json', 'listing/texts.md', 'scripts/build.mjs']) {
    assert.ok(inside.includes(need), need);
  }
  assert.ok(!inside.includes('SHA256SUMS') && !inside.includes('README.md'));
  assert.deepEqual(inside.filter((name) => name.startsWith('listing/')).sort(),
    ['listing/PRIVACY.md', 'listing/assets/icon-128.png', 'listing/assets/logo-300.png',
      'listing/firefox-translations.json', 'listing/texts.md']);
  const pins = [...readPins(join(HERE, 'SHA256SUMS')).values()];
  for (const [name, bytes] of files) {
    for (const hash of pins) assert.ok(!bytes.toString('latin1').includes(hash), name);
  }
});

test('every archive hash a store kit quotes is the pinned one', repositoryOnly, () => {
  const pins = readPins(join(HERE, 'SHA256SUMS'));
  const known = new Set([...pins.values(), own.config.wasmSha256]);
  for (const name of readdirSync(join(HERE, 'listing')).filter((file) => file.endsWith('.md'))) {
    const text = readFileSync(join(HERE, 'listing', name), 'utf8');
    for (const [hash] of text.matchAll(/\b[0-9a-f]{64}\b/g)) {
      assert.ok(known.has(hash), `${name} quotes ${hash}, which SHA256SUMS does not pin`);
    }
  }
});

// The workflow is in the repository, not in the source package: there the test is skipped.
const WORKFLOW = join(HERE, '..', '..', '.github', 'workflows', 'integration-browser-extension.yml');
test('the workflow rebuilds the pinned WebAssembly module from the recorded revision',
  { skip: !existsSync(WORKFLOW) && 'no workflow outside the repository' }, () => {
  const workflow = readFileSync(WORKFLOW, 'utf8');
  const job = workflow.slice(workflow.indexOf('\n  wasm-rebuild:'));
  assert.ok(job.includes(`echo "${own.config.wasmSha256}  $module"`));
  const info = JSON.parse(readFileSync(join(HERE, 'node_modules',
    '@qrcode-ai-com', 'qrcode-barcode-scanner-wasm', 'build-info.json'), 'utf8'));
  assert.ok(job.includes(`= ${info.source_revision}`));
  assert.ok(job.includes(`RUST_TOOLCHAIN: "${/release: (\S+)/.exec(info.toolchain.rustc)[1]}"`));
  assert.ok(job.includes(`tool: ${info.toolchain.wasm_pack.replace(' ', '@')}`));
});

// ------------------------------------------------------------------ store texts

test('the English texts fit their fields and carry their pages in sentences', () => {
  const texts = listingTexts();
  assert.equal(texts.name, NAME);
  assert.equal(texts.short, catalogs.en.extensionDescription.message);
  assert.ok(texts.long.length >= LIMITS.longMin && texts.long.length <= LIMITS.longMax);
  for (const [text, pages] of [[texts.long, ninePages('en-US')],
    [texts.firefoxDescription, firefoxPages('en-US')]]) {
    assert.deepEqual(siteLinks(text), readable(pages));
    for (const link of pages) {
      const sentence = text.split('\n').find((line) => new RegExp(`${link}(?=[),. ]|$)`).test(line));
      assert.ok(sentence && sentence.split(' ').length > 12, `${link} is in a sentence`);
    }
  }
  for (const [key, value] of Object.entries(texts)) {
    assert.doesNotMatch(value, /[\u2014\u2013]/, `${key} has no dash`);
    // Edge refuses a listing that names another browser: the shared texts name none.
    if (!/^(firefox|release)/.test(key)) assert.doesNotMatch(value, /chrome|firefox|safari/i, key);
  }
  assert.match(texts.reviewerNotes, new RegExp(`qrcode-barcode-scanner-wasm ${
    own.dependencies['@qrcode-ai-com/qrcode-barcode-scanner-wasm']}: `));
});

// The pages of qrcode-ai.com a text gives, once each. The texts of Chrome and Edge show the addresses
// as written, so theirs are readable (créer-qr-code), and those of Firefox are encoded links.
const readable = (links) => [...new Set(links.map((link) => decodeURI(link)))].sort();
const siteLinks = (text) => readable([...text.matchAll(/https:\/\/qrcode-ai\.com\/[^\s)、。，]+/g)]
  .map(([link]) => link.replace(/[.,;:]$/, '')));

test('each Chrome and Edge text names its own browser and links pages in its own language',
  repositoryOnly, () => {
  const texts = listingTexts();
  for (const target of ['chrome', 'edge']) {
    const listings = chromiumListings(texts, target);
    assert.deepEqual(Object.keys(listings).sort(), storeLanguages(CODES));
    for (const [code, entry] of Object.entries(listings)) {
      const label = `${target} ${code}`;
      assert.ok(entry.description.length >= LIMITS.longMin
        && entry.description.length <= LIMITS.longMax, label);
      assert.doesNotMatch(entry.description, /[{}\u2014]/, label);
      assert.doesNotMatch(entry.description,
        target === 'edge' ? /chrome|firefox|safari/i : /\bedge\b|firefox|safari/i, label);
      const links = siteLinks(entry.description);
      if (!entry.region) {
        // No page in this language: the English one, in a sentence that says it is in English.
        assert.deepEqual(links, [routes['en-US'].QR_SCAN], label);
        continue;
      }
      assert.deepEqual(links, readable(ninePages(entry.region)), label);
    }
  }
  assert.throws(() => chromiumListings(texts, 'firefox'), /no Chromium store/);
});

test('the search terms of Edge fit its form and add words the name lacks', repositoryOnly, () => {
  const terms = JSON.parse(readFileSync(join(HERE, 'listing', 'edge-search-terms.json'), 'utf8'));
  for (const [code, list] of Object.entries(terms)) {
    assert.ok(Object.hasOwn(catalogs, code), code);
    assert.ok(list.length <= 7 && new Set(list).size === list.length, code);
    assert.ok(list.every((term) => term.length <= 30), code);
    assert.ok(list.join(' ').split(' ').length <= 21, code);
    const name = catalogs[code].extensionName.message.toLowerCase();
    for (const term of list) assert.ok(!name.includes(term.toLowerCase()), `${code}: ${term}`);
  }
});

test('each Firefox language has a caption for each screenshot', repositoryOnly, () => {
  const captions = JSON.parse(readFileSync(join(HERE, 'listing', 'firefox-captions.json'), 'utf8'));
  assert.deepEqual(Object.keys(captions), Object.keys(firefoxListings(listingTexts())));
  for (const [language, lines] of Object.entries(captions)) {
    assert.equal(lines.length, 4, language);
    // The store takes 280 characters. The third caption names the menu item as the add-on shows it.
    for (const line of lines) assert.ok(line.length > 0 && line.length <= 280, language);
    assert.deepEqual(quoted(lines[2]), [catalogs[catalogOf(language)].scanMenu.message], language);
  }
});

// The region of the site for a language of Firefox Add-ons that has pages there.
const regionOf = (language) => ({ 'en-US': 'en-US', 'en-CA': 'en-GB', 'es-AR': 'es-MX', 'es-CL': 'es-MX',
  'nb-NO': 'no-NO', 'nn-NO': 'no-NO' })[language]
  ?? Object.keys(routes).find((region) => region === language)
  ?? Object.keys(routes).find((region) => region.split('-')[0] === language);

// The film of the add-on, in English with captions in 40 languages.
const FILM = 'https://www.youtube.com/watch?v=AQG6EoAth6g';
// The public page names it in the other 35 languages.
const FILMLESS = ['dsb', 'fa', 'fur', 'fy-NL', 'hsb', 'ia', 'ka', 'kab', 'sq'];

test('the Firefox metadata holds every language and the licenses', () => {
  const texts = listingTexts();
  const listings = firefoxListings(texts);
  const scanner = scannerPackage();
  const license = readFileSync(join(HERE, 'LICENSE'), 'utf8');
  const metadata = amoMetadata(texts, listings, { license, scanner });
  assert.deepEqual(metadata.categories,
    { firefox: ['photos-music-videos', 'privacy-security'] });
  assert.equal(Object.keys(listings).length, 44);
  for (const [language, entry] of Object.entries(listings)) {
    assert.ok(entry.name.length <= LIMITS.firefoxName, `${language} name`);
    assert.ok(entry.summary.length <= LIMITS.summary, `${language} summary`);
    for (const key of ['name', 'summary', 'description', 'developer_comments', 'privacy_policy']) {
      assert.ok(entry[key], `${language} ${key}`);
      // The store turns an e-mail address in these fields into a link to its own home page.
      assert.doesNotMatch(entry[key], /@/, `${language} ${key} has no e-mail address`);
      assert.doesNotMatch(entry[key], /\u2014|chrome/i, `${language} ${key}`);
    }
    for (const key of ['description', 'developer_comments', 'privacy_policy']) {
      assert.equal(metadata[key][language], entry[key]);
    }
    // One plain link leads to the film: the store shows no player and keeps no video tag.
    assert.equal(entry.description.split(`](${FILM})`).length - 1, FILMLESS.includes(language) ? 0 : 1, `${language} and the film`);
    assert.equal(metadata.version.release_notes[language], entry.release_notes);
    const links = siteLinks(entry.description);
    if (['dsb', 'hsb', 'kab'].includes(language)) {
      assert.deepEqual(links, [], language);
      continue;
    }
    // Without a page in its language, a text gives the English one and says it is in English.
    if (['fa', 'fur', 'fy-NL', 'hr', 'ia', 'ka', 'sq'].includes(language)) {
      assert.deepEqual(links, [routes['en-US'].QR_SCAN], language);
      continue;
    }
    // The others give the nine pages in their own language, and how to make the two codes of the
    // first picture. The site publishes Norwegian in Bokmål; the Nynorsk text says so. It has one
    // region for the Spanish of Latin America, and the British pages serve the other English ones.
    const region = regionOf(language);
    assert.deepEqual(links, readable(firefoxPages(region)), language);
    // Every text says how to scan in three steps, what for in three points and what the reader gets
    // in six.
    assert.equal(entry.description.match(/^\d\. /gm)?.length, 3, language);
    assert.equal(entry.description.match(/^- /gm)?.length, 9, language);
  }
  // A change of the name or the summary takes the page out of the search engines: neither is sent.
  assert.equal(metadata.name, undefined);
  assert.equal(metadata.summary, undefined);
  // The public listing holds a homepage and a support page for each language: they stay.
  assert.equal(metadata.homepage, undefined);
  assert.equal(metadata.support_url, undefined);
  // The notes name the permissions of this package, not those of Chrome and Edge.
  assert.equal(metadata.version.approval_notes, firefoxReviewerNotes(texts));
  assert.doesNotMatch(metadata.version.approval_notes, /activeTab/);
  assert.match(metadata.version.approval_notes, /^Permissions: contextMenus .* nothing else/m);
  assert.match(texts.reviewerNotes, /^Permissions: contextMenus .* activeTab /m);
  assert.equal(metadata.version.license, undefined);
  const terms = metadata.version.custom_license.text['en-US'];
  assert.ok(terms.includes(license.trimEnd()), 'the MIT text, verbatim');
  assert.match(terms, /scanner engine it bundles under MIT AND Apache-2\.0 AND ISC/);
  assert.match(terms, /GS1 Barcode Syntax Dictionary/);
  assert.doesNotMatch(terms, /AGPL/);
  assert.doesNotMatch(metadata.version.custom_license.name['en-US'], /AGPL/);
  const tag = `tag v${scanner.version} (revision ${scanner.source_revision})`;
  assert.ok(terms.includes(tag), tag);
});

// A store text that names a button must name it as that language's extension shows it. The pairs of
// quotation marks are those the texts use; German closes with the mark that opens an English
// quotation.
const QUOTED = /„([^“”„]+)[“”]|«\s?([^»]+?)\s?»|»([^«]+)«|“([^”“]+)”|”([^”]+)”|‘([^’]+)’|「([^」]+)」|"([^"]+)"|״([^״]+)״/g;
const quoted = (text) => [...text.matchAll(QUOTED)].map((match) => match.slice(1).find(Boolean));

// The catalog a browser takes for a language of Firefox Add-ons: its own, the language without
// the region, or English, the default of the manifest.
const catalogOf = (language) => [language.replace('-', '_'), language.split('-')[0]]
  .find((code) => Object.hasOwn(catalogs, code)) ?? 'en';

test('every button a Firefox text names has that name in the extension', () => {
  assert.equal(catalogOf('nb-NO'), 'nb');
  assert.equal(catalogOf('es-MX'), 'es');
  assert.equal(catalogOf('dsb'), 'en');
  assert.deepEqual(quoted('„a b“ „c” « d » «e» »f« “g” ”h” ‘i’ 「j」 "k" ״l״'),
    ['a b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l']);
  for (const [language, entry] of Object.entries(firefoxListings(listingTexts()))) {
    const catalog = catalogs[catalogOf(language)];
    const names = Object.values(catalog).map(({ message }) => message);
    for (const [key, text] of Object.entries(entry)) {
      for (const name of quoted(text)) assert.ok(names.includes(name), `${language} ${key}: ${name}`);
    }
    // The privacy policy names the menu item, in its own quotation marks.
    assert.ok(quoted(entry.privacy_policy).includes(catalog.scanMenu.message), language);
    // It has the paragraph on the language and the links, before the contact.
    assert.equal(entry.privacy_policy.split('\n\n').length, 5, language);
  }
});

test('every button a Chrome or Edge text names has that name in the extension', repositoryOnly,
  () => {
  for (const target of ['chrome', 'edge']) {
    for (const [code, entry] of Object.entries(chromiumListings(listingTexts(), target))) {
      // Lithuanian also puts the names of products in quotation marks.
      const names = ['QR Code AI', 'Google Chrome', 'Microsoft Edge',
        ...Object.values(catalogs[code]).map(({ message }) => message)];
      const found = quoted(entry.description);
      for (const name of found) assert.ok(names.includes(name), `${target} ${code}: ${name}`);
      assert.ok(found.includes(catalogs[code].scanMenu.message), `${target} ${code}`);
    }
  }
});

test('the store kits quote this version, this engine and the live publisher pages', () => {
  const engine = own.dependencies['@qrcode-ai-com/qrcode-barcode-scanner-wasm'];
  for (const name of ['chrome-web-store.md', 'edge-add-ons.md', 'firefox-add-ons.md',
    'safari.md', 'texts.md', 'PRIVACY.md', '../SOURCE.md', '../README.md']) {
    const path = join(HERE, 'listing', name);
    if (!existsSync(path)) continue;
    const text = readFileSync(path, 'utf8');
    for (const [, version] of text.matchAll(/qrcode-barcode-scanner-\w+-(\d+\.\d+\.\d+)\.zip/g)) {
      assert.equal(version, own.version, name);
    }
    for (const [, version] of text.matchAll(/scanner-wasm` (\d+\.\d+\.\d+)/g)) {
      assert.equal(version, engine, name);
    }
    assert.doesNotMatch(text, /live after the owner's review/, name);
  }
});
