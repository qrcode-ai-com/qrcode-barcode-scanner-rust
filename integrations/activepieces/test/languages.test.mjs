// SPDX-License-Identifier: MIT
// The texts of the piece in the languages of Activepieces, read from build/package/ (written by
// build.mjs) by the framework's own pieceTranslation, as the engine does when it installs a piece:
// every text the builder shows is there in each language, with its numbers, and none stays in
// English. The name of the piece, the names of the output fields, the values and the errors are
// not translated by Activepieces.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { readdirSync, readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const require = createRequire(import.meta.url);
const { pieceTranslation } = require('@activepieces/pieces-framework');
const root = fileURLToPath(new URL('./build/package/', import.meta.url));
const piece = Object.values(require(`${root}src/index.js`)).find((value) => value?.constructor?.name === 'Piece');
const metadata = { name: '@qrcode-ai-com/piece-qrcode-barcode-scanner', ...piece.metadata() };

// The languages of Activepieces besides English. Arabic is not in its menu, but a browser in
// Arabic gets it.
const LANGUAGES = ['ar', 'de', 'es', 'fr', 'ja', 'nl', 'pt', 'zh', 'zh-TW'];
// Words that are the same in English.
const SAME = { fr: ['Image'] };

/** The texts Activepieces translates in this piece, by the paths its framework names. */
function texts(from) {
  const found = [];
  const walk = (value, [key, ...rest]) => {
    if (key === undefined) {
      if (typeof value === 'string') found.push(value);
    } else if (value !== null && typeof value === 'object') {
      for (const next of key === '*' ? Object.values(value) : [value[key]]) walk(next, rest);
    }
  };
  for (const path of pieceTranslation.pathsToValuesToTranslate) walk(from, path.split('.'));
  return found;
}

const numbers = (text) => (text.match(/\d+/g) ?? []).sort();

function problems(language, translations, english) {
  const found = [];
  for (const text of english) {
    const translated = translations[text];
    if (typeof translated !== 'string' || !translated.trim()) found.push(`${language}: no text for "${text}"`);
    else if (String(numbers(translated)) !== String(numbers(text))) found.push(`${language}: other numbers in "${translated}"`);
    else if (translated === text && !SAME[language]?.includes(text)) found.push(`${language}: "${text}" is still in English`);
  }
  for (const text of Object.keys(translations)) if (!english.includes(text)) found.push(`${language}: the piece does not show "${text}"`);
  return found;
}

const english = [...new Set(texts(metadata))];

test('the archive holds the languages, and the framework reads each of them', async () => {
  assert.equal(english.length, 14, 'the texts of the piece, its action, its four inputs and the three profiles');
  const [packed] = JSON.parse(execFileSync('npm', ['pack', '--dry-run', '--json'], { cwd: root, encoding: 'utf8' }));
  const names = LANGUAGES.map((language) => `src/i18n/${language}.json`);
  assert.deepEqual(packed.files.map(({ path }) => path).filter((path) => path.startsWith('src/i18n/')).sort(), names.sort());
  assert.deepEqual(readdirSync(new URL('../src/i18n/', import.meta.url)).sort(), LANGUAGES.map((language) => `${language}.json`).sort());
  const i18n = await pieceTranslation.initializeI18n(root);
  assert.deepEqual(Object.keys(i18n).sort(), LANGUAGES);
  for (const language of LANGUAGES) assert.deepEqual(problems(language, i18n[language], english), []);
});

test('the check sees a text that is missing, that lost a number or that stays in English', () => {
  const source = ['Image', 'Budget (ms)', 'At most 8 MiB'];
  const german = { Image: 'Bild', 'Budget (ms)': 'Zeitlimit (ms)', 'At most 8 MiB': 'Höchstens 8 MiB' };
  assert.deepEqual(problems('de', german, source), []);
  assert.deepEqual(problems('de', { ...german, Image: undefined }, source), ['de: no text for "Image"']);
  assert.deepEqual(problems('de', { ...german, 'At most 8 MiB': 'Höchstens 6 MiB' }, source), ['de: other numbers in "Höchstens 6 MiB"']);
  assert.deepEqual(problems('de', { ...german, Image: 'Image' }, source), ['de: "Image" is still in English']);
  assert.deepEqual(problems('fr', { ...german, Image: 'Image' }, source), []);
  assert.deepEqual(problems('de', { ...german, Old: 'Alt' }, source), ['de: the piece does not show "Old"']);
});

test('the builder shows the piece in French and in Japanese, with the same values', async () => {
  const i18n = await pieceTranslation.initializeI18n(root);
  for (const [locale, title, image, labels, budget] of [
    ['fr', 'Scanner une image', 'Image', ['Rapide\u00a0: lecture et score QR réduit (par défaut)', 'Express\u00a0: lecture sans score', 'Approfondi\u00a0: lecture et score QR complet'], 'Limite de temps (ms)'],
    ['ja', '画像をスキャン', '画像', ['高速: 読み取りと簡易QR品質スコア（既定）', '最速: 読み取りのみ（スコアなし）', '精密: 読み取りと完全なQR品質スコア'], '制限時間 (ms)'],
  ]) {
    const shown = pieceTranslation.translatePiece({ piece: { ...metadata, i18n }, locale });
    const action = shown.actions.scan_image;
    assert.deepEqual([shown.displayName, action.name, action.displayName], ['QR Code & Barcode Scanner', 'scan_image', title]);
    assert.deepEqual([action.props.image.displayName, action.props.budgetMs.displayName], [image, budget]);
    assert.deepEqual(action.props.profile.options.options.map(({ label }) => label), labels);
    assert.deepEqual(action.props.profile.options.options.map(({ value }) => value), ['fast', 'frame', 'full']);
    assert.deepEqual(texts(shown).filter((text) => english.includes(text) && !SAME[locale]?.includes(text)), [], `${locale}: no English left`);
  }
});
