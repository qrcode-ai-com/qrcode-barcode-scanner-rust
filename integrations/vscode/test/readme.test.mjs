// SPDX-License-Identifier: MIT
// The README packed in the VSIX: the Ask AI badges become text links, every other line stays,
// and a Windows checkout with CRLF lines packs the same text.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { FILM_FILE, marketplaceReadme } from '../scripts/marketplace-readme.mjs';
import { formatName, knownFormats } from '../src/scan-core.mjs';

const here = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const readme = readFileSync(join(here, 'README.md'), 'utf8').replace(/\r\n/g, '\n');

test('the Ask AI badges become one line of text links, and nothing else changes', () => {
  const packed = marketplaceReadme(readme);
  const badges = readme.split('\n').filter((line) => /^\[!\[[^\]]+\]\(https:\/\/\S+\.svg\)\]\(https:\/\/\S+\)$/.test(line));
  assert.equal(badges.length, 9);
  const row = packed.split('\n').find((line) => line.startsWith('[Ask ChatGPT]('));
  assert.equal(row.split(' · ').length, 9);
  assert.deepEqual(row.split(' · ').map((link) => /^\[Ask ([^\]]+)\]/.exec(link)[1]), ['ChatGPT', 'Claude', 'Gemini', 'Grok', 'Perplexity', 'Copilot', 'DeepSeek', 'Meta AI', 'Qwen']);
  const film = readme.split('\n').filter((line) => line.startsWith('[![Film: '));
  assert.equal(film.length, 1);
  const player = packed.split('\n').findIndex((line) => line.startsWith('  <video '));
  assert.deepEqual([packed.split('\n')[player - 1], packed.split('\n')[player + 1]], ['<p align="center">', '</p>']);
  const others = packed.split('\n').filter((line, index) => line !== row && Math.abs(index - player) > 1);
  assert.deepEqual(others, readme.split('\n').filter((line) => !badges.includes(line) && !film.includes(line)));
  assert.ok(!/\.svg\)/.test(packed));
});

test('the README names the bundled engine, this version and every format the engine reads', () => {
  const manifest = JSON.parse(readFileSync(join(here, 'package.json'), 'utf8'));
  const engine = manifest.devDependencies['@qrcode-ai-com/qrcode-barcode-scanner-wasm'];
  // The published page once named an engine two releases older than the one it bundled.
  const current = readme.slice(0, readme.indexOf('Older versions keep the license'));
  const versions = [...current.matchAll(/(?:scanner |scanner-wasm\)? |scanner-wasm\/v\/|tree\/v|`v)(\d+\.\d+\.\d+)/g)].map((match) => match[1]);
  assert.ok(versions.length >= 4, String(versions));
  assert.deepEqual([...new Set(versions)], [engine]);
  assert.ok(readme.includes(`out/qrcode-barcode-scanner-${manifest.version}.vsix`));
  const names = { 'rMQR Code': 'rMQR', 'Micro QR Code': 'Micro QR' };
  const list = readme.split('\n').filter((line) => /^- (?:QR codes|Matrix and stacked codes|Retail barcodes|Other barcodes): /.test(line)).join('\n');
  const formats = knownFormats().map(formatName);
  for (const name of formats) assert.ok(list.includes(names[name] ?? name), `${name} is listed`);
  assert.ok(readme.includes(`It reads ${formats.length} formats.`), `${formats.length} formats`);
});

test('the packed README plays the film in the place of its poster, with a link for a page without a player', () => {
  const packed = marketplaceReadme(readme);
  const [, words, address] = /^\[!\[(Film: [^\]]+)\]\([^)]+\)\]\(([^)]+)\)$/m.exec(readme);
  const [, attributes, inside] = /^  <video ([^>]+)>(.+)<\/video>$/m.exec(packed);
  assert.equal(inside, `<a href="${address}">${words}</a>`);
  assert.match(attributes, /^controls muted playsinline preload="metadata" width="100%" title="Film: [^"<>]+" poster="https:\/\/[^"]+\.jpg" src="https:\/\/[^"]+\.mp4"$/);
  assert.ok(attributes.endsWith(`src="${FILM_FILE}"`));
  const poster = /poster="https:\/\/raw\.githubusercontent\.com\/qrcode-ai-com\/qrcode-barcode-scanner-rust\/main\/([^"]+)"/.exec(attributes)[1];
  assert.deepEqual([...readFileSync(join(here, '../..', poster)).subarray(0, 3)], [0xff, 0xd8, 0xff], poster);
  assert.equal(packed.split(`](${address})`).length, 2, 'the sentence keeps its link');
  assert.ok(!packed.includes('films/vscode.jpg'), 'no poster beside the player');
});

test('a CRLF checkout packs the same README', () => {
  assert.equal(marketplaceReadme(readme.replace(/\n/g, '\r\n')), marketplaceReadme(readme));
});

test('an SVG image left anywhere else stops the build', () => {
  assert.throws(() => marketplaceReadme('Text.\n\n![logo](https://example.com/logo.svg)\n'), /still shows an SVG image/);
  assert.throws(() => marketplaceReadme('<img src="https://example.com/logo.svg" alt="">\n'), /still shows an SVG image/);
  assert.equal(marketplaceReadme('[a link to an SVG file](https://example.com/logo.svg)\n'), '[a link to an SVG file](https://example.com/logo.svg)\n');
});

test('no page of the extension shows or links a test image: a reader scans the photo of the parcel', () => {
  for (const name of ['README.md', 'CHANGELOG.md', 'distribution/lane.md']) {
    assert.doesNotMatch(readFileSync(join(here, name), 'utf8'), /fixtures\/|mixed-code128/, name);
  }
});
