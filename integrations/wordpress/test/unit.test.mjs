// Unit tests of the plugin's scanner helpers, its build and its inspection.
//
//   node --test test/unit.test.mjs
//
// The build and inspection tests read build/, so `npm run build` runs first.
import assert from 'node:assert/strict';
import { cpSync, existsSync, mkdtempSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { readZip, writeZip } from '../scripts/bytes.mjs';
import { SLUG, checkVersions, headers, scannerPackage } from '../scripts/build.mjs';
import { ASSETS, BLUEPRINT, SCREENSHOTS, TRANSLATED, assetProblems, codeProblems } from '../scripts/directory-assets.mjs';
import { EXPECTED_FILES, inspectPlugin } from '../scripts/inspect.mjs';
import { svnTree } from '../scripts/svn-tree.mjs';
import {
  describeDetections, finalState, format, openableUrl, sniffType, symbologyName, visibleText,
} from '../plugin/assets/scanner/results.js';

const HERE = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const own = JSON.parse(readFileSync(join(HERE, 'package.json'), 'utf8'));
const ZIP = join(HERE, 'build', `qr-code-ai-qr-barcode-scanner-${own.version}.zip`);
const source = (path) => readFileSync(join(HERE, 'plugin', path), 'utf8');

test('sniffType reads the signature, never the name', () => {
  assert.equal(sniffType(Buffer.from([0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0])), 'image/png');
  assert.equal(sniffType(Buffer.from([0xFF, 0xD8, 0xFF, 0xE0])), 'image/jpeg');
  assert.equal(sniffType(Buffer.from('GIF89a....')), 'image/gif');
  assert.equal(sniffType(Buffer.from('GIF87a....')), 'image/gif');
  assert.equal(sniffType(Buffer.from('RIFF\0\0\0\0WEBPVP8 ')), 'image/webp');
  assert.equal(sniffType(Buffer.from('RIFF\0\0\0\0WAVEfmt ')), null);
  assert.equal(sniffType(Buffer.from('BM\x46\0\0\0')), null);
  assert.equal(sniffType(Buffer.from('this is text, not an image\n')), null);
  assert.equal(sniffType(Buffer.alloc(0)), null);
});

test('every format of the shipped engine has a name a visitor can read', () => {
  const types = readFileSync(join(HERE, 'node_modules/@qrcode-ai-com/qrcode-barcode-scanner-wasm/report-types.d.ts'), 'utf8');
  const formats = [.../export type Symbology =([^;]+);/.exec(types)[1].matchAll(/"([a-z0-9_]+)"/g)].map((match) => match[1]);
  assert.equal(formats.length, 20);
  for (const symbology of formats) assert.notEqual(symbologyName(symbology), symbology);
  assert.equal(symbologyName('data_bar_limited'), 'GS1 DataBar Limited');
  assert.equal(symbologyName('a_newer_format'), 'a_newer_format');
});

test('openableUrl keeps http and https only', () => {
  const url = (value, kind = 'url') => openableUrl({ payload: { kind, url: value } });
  assert.equal(url('https://example.com/a?b=1'), 'https://example.com/a?b=1');
  assert.equal(url('http://example.com'), 'http://example.com/');
  assert.equal(url('https://example.com/01/09506000134352', 'gs1_digital_link'),
    'https://example.com/01/09506000134352');
  for (const refused of ['javascript:alert(1)', 'data:text/html,hi', 'file:///etc/passwd', 'not a url']) {
    assert.equal(url(refused), null, refused);
  }
  assert.equal(openableUrl({ payload: { kind: 'text', url: 'https://example.com' } }), null);
  assert.equal(openableUrl({}), null);
});

test('visibleText shows hidden and direction-changing characters by code point', () => {
  assert.deepEqual(visibleText('plain'), { shown: 'plain', hidden: 0 });
  assert.deepEqual(visibleText('a\u200Bb'), { shown: 'a⟨U+200B⟩b', hidden: 1 });
  assert.deepEqual(visibleText('\u202Egnp.exe'), { shown: '⟨U+202E⟩gnp.exe', hidden: 1 });
  assert.deepEqual(visibleText('line\nnext\ttab'), { shown: 'line\nnext\ttab', hidden: 0 });
});

test('describeDetections and finalState follow the report', () => {
  const report = {
    detections: [
      { symbology: 'qr_code', content: { text: 'https://example.com', charset: 'utf-8' },
        payload: { kind: 'url', url: 'https://example.com' } },
      { symbology: 'code128', content: { text: 'STOCK-4827', charset: 'unknown' },
        payload: { kind: 'text' } },
      { symbology: 'future_code', content: { text: 'x' }, payload: { kind: 'future_kind' } },
    ],
    trace: { budget_exhausted: false },
  };
  const rows = describeDetections(report, { url: 'Link', text: 'Text' });
  assert.deepEqual(rows.map((row) => [row.format, row.kind, row.url, row.lossy]), [
    ['QR Code', 'Link', 'https://example.com/', false],
    ['Code 128', 'Text', null, true],
    ['future_code', 'future_kind', null, false],
  ]);
  assert.equal(finalState(report), 'result');
  assert.equal(finalState({ detections: [], trace: { budget_exhausted: false } }), 'empty');
  assert.equal(finalState({ detections: [], trace: { budget_exhausted: true } }), 'inconclusive');
});

test('format fills %s, %d and numbered placeholders', () => {
  assert.equal(format('Codes found: %d.', 2), 'Codes found: 2.');
  assert.equal(format('Reading %1$s with the %2$s profile…', 'a.png', 'fast'),
    'Reading a.png with the fast profile…');
  assert.equal(format('%2$s before %1$s', 'one', 'two'), 'two before one');
  assert.equal(format('missing %s'), 'missing %s');
});

test('every text the script uses is translated by the plugin', () => {
  const view = source('assets/scanner/view.js');
  const markup = source('includes/markup.php');
  const used = [...new Set([...view.matchAll(/\btext\('([A-Za-z]+)'/g)].map((match) => match[1]))];
  assert.ok(used.length >= 10, used.join(' '));
  for (const key of [...used, 'idle', 'empty', 'inconclusive', 'unsupported', 'unreadable']) {
    assert.match(markup, new RegExp(`'${key}'\\s*=>\\s*__\\(`), key);
  }
  // Every translated string names the plugin's text domain.
  for (const call of markup.matchAll(/__\(\s*'(?:[^'\\]|\\.)*',\s*'([^']+)'\s*\)/g)) {
    assert.equal(call[1], 'qr-code-ai-qr-barcode-scanner');
  }
});

test('the credit line is off unless turned on, in the block and in the shortcode', () => {
  const block = JSON.parse(source('src/scanner/block.json'));
  assert.equal(block.attributes.showCredit.default, false);
  assert.equal(block.attributes.showReport.default, false);
  assert.deepEqual(block.attributes.profile.enum, ['full', 'fast', 'frame']);
  assert.equal(block.viewScriptModule, 'qrcode-barcode-scanner-view');
  const main = source('qr-code-ai-qr-barcode-scanner.php');
  assert.match(main, /'credit'\s*=>\s*'no'/);
  assert.match(main, /'showCredit'\s*=>\s*'yes' === \$atts\['credit'\]/);
});

test('the header, readme.txt, block.json and package.json agree', () => {
  const { version } = checkVersions();
  assert.equal(version, own.version);
  const header = headers(source('qr-code-ai-qr-barcode-scanner.php'));
  assert.equal(header['Plugin Name'], 'QR Code AI – QR & Barcode Scanner');
  assert.equal(header.License, 'MIT');
  assert.equal(header['Text Domain'], 'qr-code-ai-qr-barcode-scanner');
  const readme = headers(source('readme.txt'));
  assert.equal(readme.Contributors, 'qrcodeai');
  const block = JSON.parse(source('src/scanner/block.json'));
  assert.equal(block.title, header['Plugin Name']);
  assert.equal(block.textdomain, header['Text Domain']);
  // Existing post content stores this block name and shortcode.
  assert.equal(block.name, 'qrcode-barcode-scanner/scanner');
  assert.match(source('qr-code-ai-qr-barcode-scanner.php'), /add_shortcode\( 'qrcode_barcode_scanner',/);
  assert.equal(readme['Stable tag'], own.version);
  assert.ok(readme.Tags.split(',').length <= 5);
});

test('the engine is the pinned npm package', () => {
  const scanner = scannerPackage();
  assert.equal(scanner.version, own.dependencies['@qrcode-ai-com/qrcode-barcode-scanner-wasm']);
  assert.equal(scanner.wasm_sha256, own.config.wasmSha256);
  assert.match(scanner.integrity, /^sha512-/);
  assert.equal(scanner.license, 'MIT AND Apache-2.0 AND ISC');
});

test('the built zip passes the inspection, and the inspection catches changes', { skip: !existsSync(ZIP) }, () => {
  const files = readZip(readFileSync(ZIP));
  assert.deepEqual([...files.keys()].sort(), EXPECTED_FILES);
  assert.deepEqual(inspectPlugin(new Map(files)), []);
  const changed = (edit) => {
    const copy = new Map(files);
    edit(copy);
    return inspectPlugin(copy);
  };
  const wasm = 'qr-code-ai-qr-barcode-scanner/assets/vendor/qrcode-barcode-scanner-wasm/qrcode-barcode-scanner_bg.wasm';
  assert.ok(changed((copy) => copy.set(wasm, Buffer.from('not the module')))
    .some((text) => text.includes('not the pinned one')));
  assert.ok(changed((copy) => copy.set('qr-code-ai-qr-barcode-scanner/.env', Buffer.from('x')))
    .some((text) => text.includes('entries differ')));
  const markup = 'qr-code-ai-qr-barcode-scanner/includes/markup.php';
  assert.ok(changed((copy) => copy.set(markup, Buffer.from(`${files.get(markup)}\nwp_remote_get( 'https://example.com' );\n`)))
    .some((text) => text.includes('a request to another server')));
  assert.ok(changed((copy) => copy.set(markup, Buffer.from(String(files.get(markup)).replace("defined( 'ABSPATH' ) || exit;", ''))))
    .some((text) => text.includes('does not stop when it is opened directly')));
  const readme = 'qr-code-ai-qr-barcode-scanner/readme.txt';
  assert.ok(changed((copy) => copy.set(readme, Buffer.from(`${files.get(readme)}\n\n\`x.wasm\` is [here](https://example.com).\n`)))
    .some((text) => text.includes('starts with a code span')));
  assert.ok(changed((copy) => copy.set(readme, Buffer.from(`${files.get(readme)}\n${'x'.repeat(5000)}\n`)))
    .some((text) => text.includes('over 10 KB')));
  const view = 'qr-code-ai-qr-barcode-scanner/assets/scanner/view.js';
  assert.ok(changed((copy) => copy.set(view, Buffer.from(`${files.get(view)}\nimport('https://example.com/x.js');\n`)))
    .some((text) => text.includes('a remote import')));
});

test('a zip of the same files has the same bytes', () => {
  const files = new Map([['b.txt', Buffer.from('two')], ['a.txt', Buffer.from('one'.repeat(100))]]);
  const first = writeZip(files);
  assert.ok(first.equals(writeZip(new Map([...files].reverse()))));
  assert.deepEqual([...readZip(first).keys()], ['a.txt', 'b.txt']);
});

test('the directory folder is complete, and each readme caption has its screenshot', () => {
  assert.deepEqual(assetProblems(), []);
  const captions = /== Screenshots ==\n\n([\s\S]*?)\n\n==/.exec(source('readme.txt'))[1].split('\n');
  assert.deepEqual(captions.map((line) => /^(\d+)\. /.exec(line)?.[1]), SCREENSHOTS.map((_, i) => String(i + 1)));
  const copy = mkdtempSync(join(tmpdir(), 'qrbs-assets-'));
  cpSync(ASSETS, copy, { recursive: true });
  writeFileSync(join(copy, 'notes.txt'), 'x');
  assert.match(assetProblems(copy)[0], /notes\.txt/);
});

test('the pictures of another language come whole, under the names the directory looks for', () => {
  assert.deepEqual([...TRANSLATED.keys()].sort(), ['af', 'ar', 'bg', 'ca', 'cs', 'da', 'de', 'el', 'es', 'es_ES', 'fi',
    'fr', 'fr_CA', 'he', 'hi', 'hu', 'id', 'is', 'it', 'ja', 'ko', 'lt', 'ms', 'nb', 'nl', 'pl', 'pt', 'pt_BR', 'ro',
    'ru', 'sk', 'sl', 'sr', 'sv', 'ta', 'th', 'tr', 'uk', 'vi', 'zh_CN', 'zh_HK', 'zh_TW']);
  const copy = mkdtempSync(join(tmpdir(), 'qrbs-assets-'));
  const [last, ...others] = TRANSLATED.get('pt_BR').toReversed();
  // Start without the committed pictures of that language.
  cpSync(ASSETS, copy, { recursive: true, filter: (path) => !path.endsWith('-pt_BR.png') });
  assert.deepEqual(assetProblems(copy), []);
  const own = (name) => join(ASSETS, name.replace('-pt_BR.png', '.png'));
  assert.equal(last, 'screenshot-3-pt_BR.png');
  for (const name of others) cpSync(own(name), join(copy, name));
  assert.match(assetProblems(copy)[0], /expected exactly .*screenshot-3-pt_BR\.png/);
  cpSync(own(last), join(copy, last));
  assert.deepEqual(assetProblems(copy), []);
  cpSync(own(last), join(copy, 'banner-772x250-pt_BR.png'));
  assert.deepEqual(assetProblems(copy), ['banner-772x250-pt_BR.png is 780x1600']);
});

test('the codes of a localized picture open the site in its language', async () => {
  assert.deepEqual(await codeProblems(['banner-1544x500-pt_BR.png']), []);
  const copy = mkdtempSync(join(tmpdir(), 'qrbs-codes-'));
  cpSync(join(ASSETS, 'banner-1544x500-fr.png'), join(copy, 'banner-1544x500-de.png'));
  assert.deepEqual(await codeProblems(['banner-1544x500-de.png'], copy),
    ['banner-1544x500-de.png reads as code128 STOCK-4827, qr_code https://qrcode-ai.com/fr-FR']);
});

test('the live preview installs this plugin and opens a page with the block', () => {
  const blueprint = JSON.parse(readFileSync(join(ASSETS, BLUEPRINT), 'utf8'));
  const [install, page] = blueprint.steps;
  assert.deepEqual(install.pluginData, { resource: 'wordpress.org/plugins', slug: SLUG });
  const block = JSON.parse(source('src/scanner/block.json'));
  assert.ok(page.code.includes(`<!-- wp:${block.name} /-->`));
});

test('the banner and the demo label read as the page says', async () => {
  const engine = await import('@qrcode-ai-com/qrcode-barcode-scanner-wasm');
  const module = import.meta.resolve('@qrcode-ai-com/qrcode-barcode-scanner-wasm/qrcode-barcode-scanner_bg.wasm');
  engine.initSync({ module: readFileSync(fileURLToPath(module)) });
  for (const path of [join(ASSETS, 'banner-1544x500.png'), join(HERE, 'test', 'shelf-label.png')]) {
    const report = engine.scan_image(new Uint8Array(readFileSync(path)), 'full', undefined, undefined, 0);
    assert.deepEqual(report.detections.map((row) => [row.symbology, row.content.text]).sort(),
      [['code128', 'STOCK-4827'], ['qr_code', 'https://qrc-ai.com/76xMa']], path);
  }
});

test('the SVN folder is the built plugin, its tag and the directory assets', { skip: !existsSync(ZIP) }, () => {
  const out = mkdtempSync(join(tmpdir(), 'qrbs-svn-'));
  const tree = svnTree(ZIP, out);
  assert.deepEqual(readdirSync(out).sort(), ['assets', 'tags', 'trunk']);
  assert.deepEqual(readdirSync(join(out, 'tags')), [own.version]);
  assert.equal(tree.trunk.length, EXPECTED_FILES.length);
  assert.deepEqual(tree.trunk.map((name) => `${SLUG}/${name}`), EXPECTED_FILES);
  for (const name of tree.trunk) {
    assert.ok(readFileSync(join(out, 'trunk', name)).equals(readFileSync(join(out, 'tags', own.version, name))), name);
  }
  assert.ok(tree.assets.includes(BLUEPRINT) && tree.assets.includes('banner-772x250.png'));
});
