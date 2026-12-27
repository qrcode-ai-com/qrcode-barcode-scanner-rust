// SPDX-License-Identifier: MIT
// The form and the help of the node in each language of Node-RED: the package holds them all, no
// text is missing or left in English, the help keeps its structure, its codes and its links, and a
// running Node-RED serves them to its editor.
'use strict';
const assert = require('node:assert/strict');
const { execFileSync } = require('node:child_process');
const { mkdtempSync, mkdirSync, readFileSync, readdirSync, rmSync, symlinkSync, writeFileSync } = require('node:fs');
const { createServer } = require('node:http');
const { tmpdir } = require('node:os');
const { dirname, join } = require('node:path');
const { test } = require('node:test');

const here = join(__dirname, '..');
const locales = join(here, 'nodes/locales');
const HOST = join(dirname(require.resolve('@node-red/editor-client/package.json')), 'locales');
const SOURCE = 'en-US';
// The language of the site for each language of Node-RED.
const SITE = { de: 'de-DE', 'es-ES': 'es-ES', fr: 'fr-FR', ja: 'ja-JP', ko: 'ko-KR', 'pt-BR': 'pt-BR', ru: 'ru-RU', 'zh-CN': 'zh-CN', 'zh-TW': 'zh-TW' };
const pages = JSON.parse(readFileSync(join(here, '../../scripts/site-pages.json'), 'utf8')).languages;
// Texts that a language writes as English does. Node-RED writes the types of the message
// properties in English in its German help.
const SAME = {
  fr: ['Image'],
  de: ['Details', 'buffer | string', 'string', 'number', 'object', 'array'],
};

const catalogOf = (language) => JSON.parse(readFileSync(join(locales, language, 'scan.json'), 'utf8'));
const flat = (value, path = '') => (typeof value === 'string' ? [[path, value]]
  : Object.entries(value).flatMap(([key, item]) => flat(item, path ? `${path}.${key}` : key)));
const helpOf = (language) => {
  const file = language === SOURCE ? join(here, 'nodes/scan.html') : join(locales, language, 'scan.html');
  return /<script type="text\/html" data-help-name="qrcode-barcode-scanner">(.*?)<\/script>/s.exec(readFileSync(file, 'utf8'))[1];
};
const TEXT = /<(p|h3|dt|dd|li)\b[^>]*>(.*?)<\/\1>/gs;
/** The blocks of a help text: their tag, and their text without tags. */
const blocks = (help) => [...help.matchAll(TEXT)].map(([, tag, body]) => [tag, body.replace(/<[^>]+>/g, '').replace(/[ \n]+/g, ' ').trim()]);
const typesOf = (help) => [...help.matchAll(/property-type">([^<]+)</g)].map((match) => match[1]);
/** What each language keeps: the tags in order, but the links and the codes of a sentence can move. */
const structure = (help) => [...help.matchAll(/<\/?(p|h3|dl|dt|dd|ul|li)\b[^>]*>/g)].map((match) => match[0]);
const codes = (help) => [...help.matchAll(/<code>[^<]+<\/code>/g)].map((match) => match[0]).sort();
const links = (help) => [...help.matchAll(/href="([^"]+)"/g)].map((match) => match[1]);

function problems(language, catalog, help) {
  const found = [];
  const texts = Object.fromEntries(flat(catalog));
  const english = Object.fromEntries(flat(catalogOf(SOURCE)));
  const same = SAME[language] ?? [];
  for (const [key, text] of Object.entries(english)) {
    if (!texts[key]?.trim()) found.push(`${key} has no text`);
    else if (texts[key] === text && !same.includes(text)) found.push(`${key} is still in English`);
    else if (/\(ms\)/.test(text) && !/\((ms|мс|毫秒)\)/.test(texts[key])) found.push(`${key} lost its unit`);
    const profile = /^(\w+): /.exec(text)?.[1];
    if (profile && !texts[key]?.startsWith(profile)) found.push(`${key} does not name ${profile}`);
  }
  for (const key of Object.keys(texts)) if (!Object.hasOwn(english, key)) found.push(`${key} is not a text of the form`);
  // The editor escapes the name of a node twice in the title of its edit panel: "Edit qr &amp; ...".
  if (/[&<>]/.test(texts['qrcode-barcode-scanner.palette'])) found.push('palette holds a sign that the editor escapes twice');
  const source = helpOf(SOURCE);
  if (JSON.stringify(structure(help)) !== JSON.stringify(structure(source))) found.push('the help has another structure');
  if (JSON.stringify(codes(help)) !== JSON.stringify(codes(source))) found.push('the help lost a code');
  const [mine, theirs] = [blocks(help), blocks(source)];
  theirs.forEach(([, text], index) => {
    if (!mine[index]?.[1]) found.push(`the help has no text for "${text.slice(0, 40)}"`);
    else if (mine[index][1] === text && !same.includes(text) && !(language === 'de' && /^\w+ (buffer|string|number|object|array)/.test(text))) {
      found.push(`the help is still in English at "${text.slice(0, 40)}"`);
    }
  });
  typesOf(source).forEach((type, index) => {
    if (typesOf(help)[index] === type && !same.includes(type)) found.push(`the type ${type} is still in English`);
  });
  // The Russian unit is written МиБ, and Korean puts no space before a unit.
  for (const number of [/8 ?[MМ]/, /4096/, /60000/, /0\.1\.2/]) if (!number.test(help)) found.push(`the help lost ${number.source}`);
  return found;
}

test('the node speaks each language of the Node-RED editor, and the package holds them', () => {
  assert.deepEqual(readdirSync(locales).sort(), readdirSync(HOST).sort(), 'one folder for each language of Node-RED');
  const [{ files }] = JSON.parse(execFileSync('npm', ['pack', '--dry-run', '--json', '--ignore-scripts'], { cwd: here, encoding: 'utf8' }));
  const packed = files.map((file) => file.path);
  for (const language of readdirSync(HOST)) {
    // The editor finds the texts beside scan.js, under its own name.
    assert.ok(packed.includes(`nodes/locales/${language}/scan.json`), `${language}: the form`);
    assert.equal(packed.includes(`nodes/locales/${language}/scan.html`), language !== SOURCE, `${language}: the help`);
  }
});

test('the form names its texts by key, and each key has a text', () => {
  const editor = readFileSync(join(here, 'nodes/scan.html'), 'utf8');
  const named = [...editor.matchAll(/data-i18n="([^"]+)"|this\._\('([^']+)'\)/g)].map((match) => match[1] ?? match[2]);
  const own = [...new Set(named.filter((key) => !key.includes('node-red:')))];
  assert.deepEqual(own.sort(), flat(catalogOf(SOURCE)).map(([key]) => key).sort());
  // The word "Name" is the one of Node-RED.
  assert.deepEqual(named.filter((key) => key.includes('node-red:')), ['node-red:common.label.name', '[placeholder]node-red:common.label.name']);
  const form = /data-template-name="qrcode-barcode-scanner">(.*?)<\/script>/s.exec(editor)[1];
  assert.equal(form.replace(/<[^>]+>/g, '').trim(), '', 'no text is written in the form itself');
});

test('every text is translated, and the help keeps its codes', () => {
  assert.deepEqual(problems(SOURCE, catalogOf(SOURCE), helpOf(SOURCE)).filter((problem) => !problem.includes('still in English')), []);
  for (const language of Object.keys(SITE)) assert.deepEqual(problems(language, catalogOf(language), helpOf(language)), [], language);
});

test('the check sees a missing text, a text left in English, a name that breaks the title and a lost code', () => {
  const [catalog, help] = [catalogOf('fr'), helpOf('fr')];
  const changed = (path, text) => {
    const copy = structuredClone(catalog);
    copy['qrcode-barcode-scanner'].label[path] = text;
    return problems('fr', copy, help);
  };
  assert.match(changed('profile', '')[0], /label\.profile has no text/);
  assert.match(changed('profile', 'Profile')[0], /label\.profile is still in English/);
  assert.match(changed('budget', 'Limite')[0], /lost its unit/);
  const named = structuredClone(catalog);
  named['qrcode-barcode-scanner'].palette = 'lecture qr & code-barres';
  assert.deepEqual(problems('fr', named, help), ['palette holds a sign that the editor escapes twice']);
  assert.match(problems('fr', catalog, help.replace('<code>QRSCAN_TIMEOUT</code>', 'une erreur'))[0], /lost a code/);
  assert.match(problems('fr', catalog, help.replace('Entrées', 'Inputs'))[0], /still in English at "Inputs"/);
  assert.match(problems('fr', catalog, help.replace('4096', '2048'))[0], /lost 4096/);
});

test('the links of the help lead to the pages of its language', () => {
  const readme = 'https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/integrations/node-red#readme';
  for (const [language, region] of Object.entries(SITE)) {
    // The guide of Node-RED exists in English only: the list of the guides of the language replaces it.
    const { qr_guides, bc_guides, qr_create, bc_create, qr_scanner, bc_scanner, qr_app, bc_app, home } = pages[region];
    assert.deepEqual(links(helpOf(language)), [readme, qr_guides, bc_guides, qr_create, bc_create, qr_scanner, bc_scanner, qr_app, bc_app, home], language);
  }
});

test('a running Node-RED gives its editor the form and the help in its language', { timeout: 120_000 }, async (context) => {
  const RED = require('node-red');
  const user = mkdtempSync(join(tmpdir(), 'qrscan-node-red-languages-'));
  // The node as npm installs it: its package in node_modules of the user folder.
  const [{ filename }] = JSON.parse(execFileSync('npm', ['pack', '--json', '--ignore-scripts', '--pack-destination', user], { cwd: here, encoding: 'utf8' }));
  const installed = join(user, 'node_modules/@qrcode-ai-com/node-red-qrcode-barcode-scanner');
  mkdirSync(installed, { recursive: true });
  execFileSync('tar', ['-xzf', join(user, filename), '-C', installed, '--strip-components', '1']);
  // Its engine is the one of this folder.
  const engine = join(user, 'node_modules/@qrcode-ai-com/qrcode-barcode-scanner-wasm');
  symlinkSync(join(here, 'node_modules/@qrcode-ai-com/qrcode-barcode-scanner-wasm'), engine, 'junction');
  writeFileSync(join(user, 'package.json'), JSON.stringify({ name: 'flows', version: '0.0.1', dependencies: { '@qrcode-ai-com/node-red-qrcode-barcode-scanner': '*' } }));
  const server = createServer((request, response) => RED.httpAdmin(request, response));
  RED.init(server, { userDir: user, flowFile: 'flows.json', credentialSecret: false, logging: { console: { level: 'off' } }, telemetry: { enabled: false }, editorTheme: { tours: false } });
  await RED.start();
  await new Promise((resolve) => { server.listen(0, '127.0.0.1', resolve); });
  context.after(async () => {
    await RED.stop();
    server.closeAllConnections();
    await new Promise((resolve) => { server.close(resolve); });
    rmSync(user, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
  });
  const root = `http://127.0.0.1:${server.address().port}`;
  const set = '@qrcode-ai-com/node-red-qrcode-barcode-scanner/qrcode-barcode-scanner';
  for (const language of readdirSync(HOST)) {
    const catalogs = await (await fetch(`${root}/nodes/messages?lng=${language}`)).json();
    assert.deepEqual(catalogs[set], catalogOf(language), `${language}: the texts of the form`);
    const html = await (await fetch(`${root}/nodes`, { headers: { accept: 'text/html', 'accept-language': language } })).text();
    assert.ok(html.includes(helpOf(language)), `${language}: the help`);
  }
});
