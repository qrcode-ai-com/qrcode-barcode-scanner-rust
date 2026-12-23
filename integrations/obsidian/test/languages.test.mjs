// SPDX-License-Identifier: MIT
// The texts in each language of Obsidian: none missing, none that lost a placeholder, none left in
// English, all of them in main.js, and a whole scan in French and in Japanese. The names of the
// formats, the decoded texts and the saved settings are the same in every language.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { before, beforeEach, test } from 'node:test';
import { buildMain, bundleSource, clipboard, CODE128, HERE, loadPlugin, mixedFixture, obsidian, QR, storage, until } from './helpers.mjs';

const { FakeEditor, MarkdownView, Modal, Notice, createApp, createMenu, host, reset } = obsidian;

// The languages Obsidian offers in its settings and this plugin speaks, by Obsidian's codes.
const LANGUAGES = ['ar', 'bg', 'ca', 'cs', 'da', 'de', 'el', 'es', 'fi', 'fr', 'he', 'hu', 'id', 'it', 'ja', 'ko', 'ms', 'nl', 'no',
  'pl', 'pt', 'pt-BR', 'ro', 'ru', 'sk', 'sr', 'sv', 'th', 'tr', 'uk', 'vi', 'zh', 'zh-TW'];
// Texts that a language writes as English does. Obsidian itself calls a callout "Callout" in these.
const SAME = { codesIn: ['de', 'nl'], callout: ['da', 'de', 'he', 'id', 'it', 'ms', 'sv', 'vi'] };

let texts;
let Plugin;

before(async () => {
  texts = await bundleSource('src/texts.ts');
  ({ exports: { default: Plugin } } = loadPlugin(buildMain().code));
});

beforeEach(() => {
  reset();
  storage.clear();
  clipboard.written.length = 0;
});

const placeholders = (text) => (text.match(/\{\d\}/g) ?? []).sort();

function problems(language, translation, english) {
  const found = [];
  for (const [key, source] of Object.entries(english)) {
    const text = translation[key];
    if (typeof text !== 'string' || !text.trim()) found.push(`${language}: ${key} has no text`);
    else if (String(placeholders(text)) !== String(placeholders(source))) found.push(`${language}: ${key} lost ${placeholders(source)}`);
    else if (text === source && !SAME[key]?.includes(language)) found.push(`${language}: ${key} is still in English`);
  }
  for (const key of Object.keys(translation)) if (!Object.hasOwn(english, key)) found.push(`${language}: ${key} is not a text of the plugin`);
  return found;
}

test('every text is translated, with its placeholders, and none is left in English', () => {
  assert.deepEqual(Object.keys(texts.TRANSLATIONS).sort(), [...LANGUAGES].sort());
  for (const language of LANGUAGES) assert.deepEqual(problems(language, texts.TRANSLATIONS[language], texts.ENGLISH), []);
});

test('the check sees a text that is missing, that lost a placeholder or that stays in English', () => {
  const english = { copy: 'Copy', insertInto: 'Insert into {0}', callout: 'Callout' };
  const french = { copy: 'Copier', insertInto: 'Insérer dans {0}', callout: 'Encadré' };
  assert.deepEqual(problems('fr', french, english), []);
  assert.deepEqual(problems('fr', { ...french, copy: undefined }, english), ['fr: copy has no text']);
  assert.deepEqual(problems('fr', { ...french, insertInto: 'Insérer' }, english), ['fr: insertInto lost {0}']);
  assert.deepEqual(problems('fr', { ...french, copy: 'Copy' }, english), ['fr: copy is still in English']);
  assert.deepEqual(problems('fr', { ...french, callout: 'Callout' }, english), ['fr: callout is still in English']);
  assert.deepEqual(problems('fr', { ...french, old: 'ancien' }, english), ['fr: old is not a text of the plugin']);
});

test('the source shows no text that is not in the list', () => {
  const used = new Set();
  for (const file of ['main.ts', 'modals.ts', 'settings.ts', 'format.ts']) {
    const source = readFileSync(join(HERE, 'src', file), 'utf8');
    for (const [, key] of source.matchAll(/\bt\('(\w+)'/g)) used.add(key);
    assert.doesNotMatch(source, /(?:Notice|setText|setTitle|setButtonText|setPlaceholder|setName|setDesc)\(['`]|\b(?:name|desc): ['`]/, file);
  }
  assert.deepEqual([...used].sort(), Object.keys(texts.ENGLISH).sort());
});

async function start(settings = null) {
  const app = createApp({ files: { 'Inbox.md': new Uint8Array(), 'mixed.png': mixedFixture() }, notes: { 'Inbox.md': [{ link: 'mixed.png', line: 0 }] } });
  app.pluginData = settings;
  const plugin = new Plugin(app, { id: 'qrcode-barcode-scanner' });
  await plugin.onload();
  return { app, plugin, names: plugin.commands.map(({ id, name }) => [id, name]) };
}

test('main.js speaks each language of the app, and English in any other', async () => {
  for (const language of LANGUAGES) {
    host.language = language;
    const { plugin, names } = await start();
    const { scanNote, scanOpen, profile, inserted, full, fast, frame } = texts.TRANSLATIONS[language];
    assert.deepEqual(names, [['scan-image-in-note', scanNote], ['scan-open-image', scanOpen]], language);
    const [first, second] = plugin.settingTabs[0].getSettingDefinitions();
    assert.deepEqual([first.name, second.name], [profile, inserted], language);
    assert.deepEqual(first.control.options, { full, fast, frame }, language);
    assert.ok([full, fast, frame].every((name) => first.desc.includes(name)), `${language}: ${first.desc}`);
    assert.doesNotMatch(first.desc, /\{\d\}/);
  }
  for (const language of ['en', 'en-GB', 'ta', 'nan-TW']) {
    host.language = language;
    assert.equal((await start()).names[0][1], 'Scan an image in this note', language);
  }
});

test('before Obsidian 1.8.7 the language comes from where the app keeps it', async () => {
  for (const version of ['1.0.0', '1.8.6']) {
    storage.clear();
    Object.assign(host, { version, language: 'not asked' });
    assert.equal((await start()).names[0][1], 'Scan an image in this note', 'no entry means English');
    storage.set('language', 'fr');
    assert.equal((await start()).names[0][1], 'Scanner une image de cette note');
  }
  Object.assign(host, { version: '1.8.7', language: 'ja' });
  assert.equal((await start()).names[0][1], 'このノートの画像をスキャン');
});

for (const [language, says] of [
  ['fr', {
    menu: 'Scanner les QR codes et les codes-barres', scanning: 'Scan de mixed.png…', title: 'Codes dans mixed.png', copy: 'Copier', insert: 'Insérer dans Inbox',
    copied: 'Copié dans le presse-papiers.', format: { list: 'Liste', callout: 'Encadré' },
    broken: /^broken\.png n’a pas pu être lu comme une image\u00a0: .*\[QRS-001\]/, slow: 'Le profil «\u00a0Express\u00a0» a atteint sa limite de temps avant la fin du scan. Choisissez «\u00a0Approfondi\u00a0» dans les paramètres pour chercher plus longtemps.',
    parts: '- EAN-13 (texte incomplet): `caf?`\n- QR Code: (vide)',
  }],
  ['ja', {
    menu: 'QRコードとバーコードをスキャン', scanning: 'mixed.png をスキャンしています…', title: 'mixed.png のコード', copy: 'コピー', insert: 'Inbox に挿入',
    copied: 'クリップボードにコピーしました。', format: { list: 'リスト', callout: 'コールアウト' },
    broken: /^broken\.png を画像として読み込めませんでした: .*\[QRS-001\]/, slow: 'スキャンが終わる前に、プロファイル「最速」の制限時間に達しました。さらに時間をかけて探すには、設定で「精密」を選択してください。',
    parts: '- EAN-13 (テキストが不完全): `caf?`\n- QR Code: (空)',
  }],
]) {
  test(`a scan in an app in "${language}": menu, notice, window, note and settings`, async () => {
    host.language = language;
    const { app, plugin } = await start({ profile: 'full', format: 'callout' });
    const editor = new FakeEditor(['![[mixed.png]]', '']);
    app.workspace.activeView = new MarkdownView(app.file('Inbox.md'), editor);
    const menu = createMenu();
    app.workspace.trigger('file-menu', menu, app.file('mixed.png'));
    assert.equal(menu.items[0].title, says.menu);
    menu.items[0].handler();
    const modal = await until(() => Modal.opened[0], 'the result window');
    assert.equal(Notice.shown[0].message, says.scanning);
    assert.equal(modal.titleEl.text, says.title);
    const rows = modal.contentEl.all('li').map((item) => item.children.map((part) => part.text));
    assert.deepEqual(rows.sort(), [['Code 128', CODE128], ['QR Code', QR]], 'the names of the formats and the texts are unchanged');
    const buttons = modal.contentEl.allButtons();
    assert.deepEqual(buttons.map((entry) => entry.text), [says.copy, says.insert]);
    await buttons[0].click();
    await until(() => Notice.shown.length === 2, 'the notice of the copy');
    assert.equal(Notice.shown[1].message, says.copied);
    buttons[1].click();
    const [title, ...lines] = editor.inserted[0].slice(0, -1).split('\n');
    assert.equal(title, `> [!info] ${says.title}`);
    assert.deepEqual(lines.sort(), [`> - Code 128: \`${CODE128}\``, `> - QR Code: \`${QR}\``]);

    const [tab] = plugin.settingTabs;
    tab.display();
    const dropdowns = tab.containerEl.children.flatMap((child) => child.dropdowns);
    assert.deepEqual(dropdowns[1].options, says.format);
    await dropdowns[1].select('list');
    assert.deepEqual(plugin.saved, { profile: 'full', format: 'list' }, 'the saved settings are unchanged');
  });

  test(`a broken file, a scan out of time and partial texts in "${language}"`, async () => {
    host.language = language;
    const { app, plugin } = await start();
    app.vault.readBinary = async () => new TextEncoder().encode('not a picture').buffer;
    const { TFile } = obsidian;
    app.vault.getAbstractFileByPath = (path) => new TFile(path);
    assert.equal(await plugin.scanAndShow(new TFile('broken.png'), null), null);
    assert.match(Notice.shown.at(-1).message, says.broken);

    // Each source file is bundled alone here, with an app of its own.
    const modals = await bundleSource('test/language-parts.mjs');
    modals.host.language = language;
    const parts = [{ symbology: 'ean13', text: 'caf?', complete: false }, { symbology: 'qr_code', text: '', complete: true }];
    assert.equal(modals.codesMarkdown(parts, 'a.png', 'list'), says.parts);
    const slow = new modals.ResultModal(app, new TFile('a.png'), { codes: [], budgetExhausted: true, profile: 'frame', engine: '' }, 'list', null);
    slow.open();
    assert.equal(slow.contentEl.all('p')[1].text, says.slow);
    const full = new modals.ResultModal(app, new TFile('a.png'), { codes: [], budgetExhausted: true, profile: 'full', engine: '' }, 'list', null);
    full.open();
    assert.ok(!full.contentEl.all('p')[1].text.includes(says.slow.split(/[.。] ?/)[1]), 'the full profile does not send the reader to itself');
  });
}
