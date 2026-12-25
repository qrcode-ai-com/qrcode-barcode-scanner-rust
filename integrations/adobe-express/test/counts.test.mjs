// SPDX-License-Identifier: MIT
// The sentences that count something, in the plural forms of each language, and the panel's only
// scroll area. Plain Node: no build, no engine and no browser.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { languages, translate } from '../src/i18n.js';
import { messages } from '../src/messages.js';
import { choices, pagesRegion, regionalTools } from '../src/regions-data.js';

// What each placeholder of the sentences stands for. A new one has to be added here, so a number
// cannot reach the panel without a decision about its plural.
//   count  a number of things: the sentence has one form for each plural category of its language
//   limit  a limit of the engine, always 10,000 pixels or 64 megapixels: the sentence agrees with it
//   text   a word, a name, or a size already written with its unit
const PLACEHOLDERS = {
  count: 'count', side: 'limit', total: 'limit',
  formats: 'text', size: 'text', profile: 'text', button: 'text', detail: 'text',
};
const COUNTED = ['hidden', 'moreCodes', 'result'];
const placeholders = (text) => [...text.matchAll(/\{(\w+)\}/g)].map((match) => match[1]);

/** The plural categories that whole numbers from 1 use in a language, each with two of its numbers. */
function categories(language) {
  const rules = new Intl.PluralRules(language);
  const found = {};
  for (let number = 1; number <= 1000; number += 1) {
    const numbers = (found[rules.select(number)] ??= []);
    if (numbers.length < 2) numbers.push(number);
  }
  return found;
}

test('every count of the panel has the plural forms of its language, and no other sentence has any', () => {
  const wrong = [];
  for (const language of languages) {
    const needed = categories(language);
    for (const [key, entry] of Object.entries(messages[language])) {
      const at = `${language}.${key}`;
      const forms = typeof entry === 'string' ? { always: entry } : entry;
      for (const text of Object.values(forms)) {
        for (const name of placeholders(text)) if (!PLACEHOLDERS[name]) wrong.push(`${at}: say in PLACEHOLDERS what {${name}} is`);
      }
      const counts = Object.values(forms).some((text) => placeholders(text).some((name) => PLACEHOLDERS[name] === 'count'));
      if (counts !== COUNTED.includes(key)) wrong.push(`${at}: ${counts ? 'a new count' : 'no count'}`);
      if (!COUNTED.includes(key)) {
        if (typeof entry !== 'string') wrong.push(`${at}: forms without a count`);
        continue;
      }
      if (typeof entry === 'string') {
        wrong.push(`${at}: a count without plural forms`);
        continue;
      }
      if (Object.keys(forms).sort().join() !== Object.keys(needed).sort().join()) wrong.push(`${at}: ${Object.keys(forms)} for ${Object.keys(needed)}`);
      for (const [category, text] of Object.entries(forms)) {
        // "The first code" can do without its number. A form for 1, 21 and 31 cannot.
        if (needed[category]?.length !== 1 && !text.includes('{count}')) wrong.push(`${at}.${category}: the number is not shown`);
        if (text !== text.trim() || /\((?:\{count\}|s)\)/.test(text)) wrong.push(`${at}.${category}: ${text}`);
      }
    }
  }
  assert.deepEqual(wrong, []);
});

test('the counts read well for one, for a few and for many', () => {
  const read = (language, key, ...counts) => counts.map((count) => translate(language, key, { count }));
  assert.deepEqual(read('en', 'result', 1, 2, 16), ['1 code found', '2 codes found', '16 codes found']);
  assert.deepEqual(read('en', 'moreCodes', 1, 16), ['Only the first code is listed.', 'Only the first 16 codes are listed.']);
  assert.deepEqual(read('en', 'hidden', 1, 2, 1234), ['1 invisible character is shown as its Unicode value.',
    '2 invisible characters are shown as Unicode values.', '1,234 invisible characters are shown as Unicode values.']);
  assert.deepEqual(read('fr', 'result', 1, 2), ['1 code détecté', '2 codes détectés']);
  assert.deepEqual(read('pl', 'result', 1, 3, 5, 22), ['Znaleziono 1 kod', 'Znaleziono 3 kody', 'Znaleziono 5 kodów', 'Znaleziono 22 kody']);
  assert.deepEqual(read('ru', 'result', 1, 3, 5, 21), ['Найден 1 код', 'Найдено 3 кода', 'Найдено 5 кодов', 'Найден 21 код']);
  assert.deepEqual(read('sl', 'result', 1, 2, 3, 5), ['Najdena 1 koda', 'Najdeni 2 kodi', 'Najdene 3 kode', 'Najdenih 5 kod']);
  assert.deepEqual(read('ro', 'result', 1, 3, 20), ['1 cod găsit', '3 coduri găsite', '20 de coduri găsite']);
  assert.deepEqual(read('ar', 'result', 1, 2, 3, 11, 100), ['عُثر على رمز واحد', 'عُثر على رمزين', 'عُثر على 3 رموز', 'عُثر على 11 رمزًا', 'عُثر على 100 رمز']);
  assert.deepEqual(read('ja', 'result', 1, 2), ['1件のコードを検出しました', '2件のコードを検出しました']);
});

test('nothing in the panel scrolls but its page', () => {
  const read = (name) => readFileSync(new URL(`../src/${name}`, import.meta.url), 'utf8');
  const css = read('styles.css').replace(/\/\*[\s\S]*?\*\//g, '');
  const found = [...css.matchAll(/([^{}]+)\{([^{}]*)\}/g)].filter(([, , rules]) => /overflow[\w-]*:[^;]*(?:auto|scroll)|max-(?:block-size|height):/.test(rules));
  assert.deepEqual(found.map(([, selector]) => selector.trim()), []);
  assert.doesNotMatch(read('index.html'), /style=|<textarea|<iframe/);
});

test('every reader gets nine pages: of the region, else of the language, else in English', () => {
  for (const [input, expected] of [['fr-FR', 'fr-FR'], ['fr_CA', 'fr-CA'], ['fr-CH', 'fr-FR'], ['fr', 'fr-FR'],
    ['es-ES', 'es-ES'], ['es', 'es-ES'], ['es-AR', 'es-MX'], ['es-419', 'es-MX'], ['es-CL', 'es-MX'],
    ['en-US', 'en-US'], ['en-CA', 'en-US'], ['en-AU', 'en-GB'], ['en-AE', 'en-US'], ['de-AT', 'de-DE'], ['ar-EG', 'ar-AE'],
    ['pt-PT', 'pt-PT'], ['pt-AO', 'pt-BR'], ['nb-NO', 'no-NO'], ['nn-NO', 'no-NO'], ['iw-IL', 'he-IL'],
    ['zh-Hant-HK', 'zh-TW'], ['zh-HK', 'zh-TW'], ['zh-Hans-CN', 'zh-CN'], ['zh-SG', 'zh-CN'], ['zh', 'zh-CN'],
    ['cy-GB', 'en-US'], ['bn-IN', 'en-US'], ['fil-PH', 'en-US'], ['et-EE', 'en-US'], ['constructor', 'en-US'], ['', 'en-US'], [undefined, 'en-US']]) {
    assert.equal(pagesRegion(input), expected, String(input));
  }
  // The panel's language and the language of the pages differ only where the site has none.
  const spoken = (tag) => tag.split('-')[0].replace(/^n[bn]$/, 'no');
  assert.deepEqual([...choices, ...languages].filter((tag) => spoken(pagesRegion(tag)) !== spoken(tag)), ['bn-IN', 'cy-GB', 'fil-PH', 'bn', 'cy', 'fil']);
  for (const [region, links] of Object.entries(regionalTools)) {
    assert.equal(links.length, 9, region);
    assert.equal(new Set(links.map(([, url]) => url)).size, 9, region);
    for (const [label, url] of links) assert.ok(label.trim() && `${url}/`.startsWith(`https://qrcode-ai.com/${region}/`), url);
  }
});
