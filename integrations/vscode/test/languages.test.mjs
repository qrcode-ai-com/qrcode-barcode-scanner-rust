// SPDX-License-Identifier: MIT
// The texts in each display language: none missing, none that lost a placeholder, none left in
// English, and the command in a French and in a Japanese editor. The report, the names of the
// formats, the setting values and the decoded texts are the same in every language.
import assert from 'node:assert/strict';
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { after, test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { LANGUAGES, languageFiles } from '../scripts/languages.mjs';
import { encodeBmp, decodePng, whitePng } from './images.mjs';
import { createVscode, loadExtension } from './vscode-mock.mjs';

const here = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const repository = resolve(here, '..', '..');
const extensionDir = resolve(process.env.QRSCAN_VSCODE_EXTENSION_DIR ?? join(here, 'out', 'stage'));
const json = (name, folder = extensionDir) => JSON.parse(readFileSync(join(folder, name), 'utf8'));
const work = mkdtempSync(join(tmpdir(), 'qrscan-vscode-languages-'));
after(() => rmSync(work, { recursive: true, force: true }));

// Texts that a language writes as English does.
const SAME = { Images: ['fr'], excellent: ['fr'], acceptable: ['fr'] };
const PRODUCT = 'QR Code & Barcode Scanner';

/** The texts of the program: the first argument of each call to `t`, in the sources. */
const program = [...new Set(['extension.mjs', 'scan-core.mjs'].flatMap((name) => (
  [...readFileSync(join(here, 'src', name), 'utf8').matchAll(/\bt\('((?:[^'\\]|\\.)+)'/g)].map((match) => match[1]))))];

/** What a translation must keep as it is: its placeholders and the names in code. */
const kept = (text) => (text.match(/\{\d+\}|`[^`]+`/g) ?? []).sort();

function problems(language, texts, english) {
  const found = [];
  for (const [key, source] of Object.entries(english)) {
    const text = texts[key];
    if (typeof text !== 'string' || !text.trim()) found.push(`${language}: "${key}" has no text`);
    else if (JSON.stringify(kept(text)) !== JSON.stringify(kept(source))) found.push(`${language}: "${key}" lost ${kept(source)}`);
    else if (text === source && !SAME[source]?.includes(language)) found.push(`${language}: "${key}" is still in English`);
  }
  for (const key of Object.keys(texts)) if (!Object.hasOwn(english, key)) found.push(`${language}: "${key}" is not a text of the extension`);
  return found;
}

test('the extension folder holds two files for each language of VS Code', () => {
  assert.deepEqual(languageFiles(extensionDir), ['package.nls.json', ...LANGUAGES.map((code) => `package.nls.${code}.json`),
    ...LANGUAGES.map((code) => `l10n/bundle.l10n.${code}.json`)].sort());
  assert.equal(json('package.json').l10n, './l10n', 'the program finds its texts');
  // vscode.l10n came with VS Code 1.73.
  assert.equal(json('package.json').engines.vscode, '^1.74.0');
});

test('the manifest names its texts by key, and each key has a text', () => {
  const manifest = json('package.json');
  const named = [...JSON.stringify(manifest).matchAll(/"%([\w.]+)%"/g)].map((match) => match[1]);
  assert.deepEqual([...new Set(named)].sort(), Object.keys(json('package.nls.json')).sort());
  const { contributes } = manifest;
  const shown = [manifest.displayName, manifest.description, contributes.commands[0].title, contributes.commands[0].category,
    contributes.configuration.title, ...Object.values(contributes.configuration.properties)
      .flatMap((setting) => [setting.description ?? setting.markdownDescription, ...(setting.enumDescriptions ?? [])])];
  for (const text of shown) assert.match(text, /^%[\w.]+%$/);
});

test('every text is translated, with its placeholders, and none is left in English', () => {
  assert.ok(program.length >= 50, `${program.length} texts`);
  const manifest = json('package.nls.json');
  for (const language of LANGUAGES) {
    assert.deepEqual(problems(language, json(`package.nls.${language}.json`), manifest), []);
    assert.deepEqual(problems(language, json(`l10n/bundle.l10n.${language}.json`), Object.fromEntries(program.map((text) => [text, text]))), []);
  }
});

test('the check sees a text that is missing, that lost a placeholder or that stays in English', () => {
  const english = { 'Copied the {0} text.': 'Copied the {0} text.', 'budget none': 'budget none', Images: 'Images' };
  const french = { 'Copied the {0} text.': 'Texte copié ({0}).', 'budget none': 'sans limite de temps', Images: 'Images' };
  assert.deepEqual(problems('fr', french, english), []);
  assert.match(problems('fr', { ...french, 'budget none': '' }, english)[0], /has no text/);
  assert.match(problems('fr', { ...french, 'Copied the {0} text.': 'Texte copié.' }, english)[0], /lost \{0\}/);
  assert.match(problems('fr', { ...french, 'budget none': 'budget none' }, english)[0], /still in English/);
  assert.match(problems('de', french, english)[0], /"Images" is still in English/);
  assert.match(problems('fr', { ...french, old: 'ancien' }, english)[0], /is not a text of the extension/);
});

const mixed = readFileSync(join(repository, 'fixtures', 'symbology', 'mixed-code128-qr.png'));
writeFileSync(join(work, 'mixed.png'), mixed);
writeFileSync(join(work, 'white.png'), whitePng(repository));
writeFileSync(join(work, 'broken.png'), 'not an image at all');
const compressed = Buffer.from(encodeBmp(decodePng(new Uint8Array(mixed)), 'rgb24'));
compressed.writeUInt32LE(1, 30); // the header says RLE8, a compression this scanner does not read
writeFileSync(join(work, 'packed.bmp'), compressed);

for (const [language, says] of [
  ['fr', {
    channel: 'Scanner QR code et code-barres', title: '2 codes trouvés dans mixed.png', copied: 'Texte copié (Code 128).',
    score: 'Score de qualité de lecture\u00a0: 100 (excellent)', last: 'Profil full · sans limite de temps · scanner ',
    none: 'Aucun QR code ni code-barres trouvé dans white.png (profil full).', copy: 'Copier le rapport du moteur en JSON',
    broken: /^Impossible de scanner broken\.png\u00a0: ce n’est pas une image PNG, .+ Code d’erreur QRS-001\.$/,
    packed: /^Impossible de scanner packed\.bmp\u00a0: le fichier BMP est endommagé .+ Message du décodeur\u00a0: compressed BMP \(RLE8\) is not supported\.$/,
    progress: ['1 sur 2\u00a0: mixed.png', '2 sur 2\u00a0: white.png'], images: '2 codes trouvés dans 2 images',
  }],
  ['ja', {
    channel: 'QRコード読み取り・バーコードリーダー', title: 'mixed.png で 2 件のコードが見つかりました', copied: 'Code 128 のテキストをコピーしました。',
    score: '読み取り品質スコア: 100 (優秀)', last: 'プロファイル full · 制限時間なし · スキャナー ',
    none: 'white.png にQRコードやバーコードは見つかりませんでした (プロファイル full)。', copy: 'エンジンのレポートを JSON でコピー',
    broken: /^broken\.png を読み取れませんでした: PNG、.+エラーコード QRS-001。$/,
    packed: /^packed\.bmp を読み取れませんでした: BMP ファイルが破損.+compressed BMP \(RLE8\) is not supported。$/,
    progress: ['2 件中 1 件目: mixed.png', '2 件中 2 件目: white.png'], images: '2 件の画像で 2 件のコードが見つかりました',
  }],
]) {
  test(`the command in an editor in "${language}"`, async () => {
    const copy = join(work, language);
    cpSync(extensionDir, copy, { recursive: true });
    const { vscode, state } = createVscode({ workspaceRoot: work, language, extensionDir: copy });
    const extension = loadExtension(join(copy, 'dist', 'extension.js'), vscode);
    extension.activate({ extensionUri: vscode.Uri.file(copy), subscriptions: [] });
    const file = (name) => vscode.Uri.file(join(work, name));
    const run = (...names) => vscode.commands.executeCommand('qrcodeBarcodeScanner.scan', file(names[0]), names.map(file));
    state.config = { 'qrcodeBarcodeScanner.profile': 'full', 'qrcodeBarcodeScanner.budgetMs': 0 };
    assert.equal(state.channels[0].name, says.channel);

    state.choose = (items) => items.find((item) => item.description === 'Code 128');
    await run('mixed.png');
    assert.equal(state.picks[0].options.title, says.title);
    assert.deepEqual(state.picks[0].items.filter((item) => item.action === 'copy').map((item) => [item.description, item.label]).sort(),
      [['Code 128', 'STOCK-4827'], ['QR Code', 'https://qrc-ai.com/76xMa']], 'the names of the formats and the texts are unchanged');
    assert.equal(state.clipboard, 'STOCK-4827');
    assert.equal(state.messages.at(-1).text, says.copied);
    const { lines } = state.channels[0];
    assert.equal(lines[0], says.title);
    assert.ok(lines.includes(`  ${says.score}`), lines.join('\n'));
    assert.ok(lines.at(-1).startsWith(`  ${says.last}`), lines.at(-1));
    assert.ok(lines.includes('  1. QR Code: https://qrc-ai.com/76xMa') || lines.includes('  2. QR Code: https://qrc-ai.com/76xMa'));

    state.press = (_text, items) => items[0];
    const outcome = await run('white.png');
    await new Promise((settle) => { setTimeout(settle, 0); });
    assert.deepEqual([state.messages.at(-2).text, state.messages.at(-2).items], [says.none, [says.copy]]);
    assert.deepEqual(JSON.parse(state.clipboard), outcome.results[0].result.report, 'the report is the one of the engine');

    const refused = await run('broken.png');
    assert.match(state.messages.at(-1).text, says.broken);
    assert.match(refused.results[0].error, /^unsupported or corrupt image: .+ \[QRS-001\]$/, 'the result of the command keeps the words of the engine');
    await run('packed.bmp');
    assert.match(state.messages.at(-1).text, says.packed);
    state.choose = () => undefined;
    await run('mixed.png', 'white.png');
    assert.deepEqual(state.progress.at(-1).reports.map((report) => report.message), says.progress);
    assert.equal(state.picks.at(-1).options.title, says.images);
    extension.deactivate();
  });
}
