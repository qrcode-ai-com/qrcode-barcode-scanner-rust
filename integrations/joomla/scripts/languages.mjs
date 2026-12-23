// The languages of the package, and what each one owes to the English texts.
//
// The texts are in extension/language/<tag>/ for the package and in
// extension/mod_qrcodebarcodescanner/language/<tag>/ for the module, one folder for each language, with
// the tags of the Joomla language packs. To add one: copy the two en-GB folders, translate the values,
// add the tag below and to the package manifest. Joomla shows English in a language that is not here.
export const SOURCE = 'en-GB';

export const LANGUAGES = [
  'en-GB', 'af-ZA', 'ar-AA', 'bg-BG', 'ca-ES', 'cs-CZ', 'da-DK', 'de-AT', 'de-CH', 'de-DE', 'de-LI', 'de-LU',
  'el-GR', 'es-ES', 'fi-FI', 'fr-CA', 'fr-FR', 'he-IL', 'hu-HU', 'it-IT', 'ja-JP', 'ko-KR', 'lt-LT', 'ms-MY',
  'nb-NO', 'nl-BE', 'nl-NL', 'pl-PL', 'pt-BR', 'pt-PT', 'ro-RO', 'ru-RU', 'sk-SK', 'sl-SI', 'sr-RS', 'sr-YU',
  'sv-SE', 'th-TH', 'tr-TR', 'uk-UA', 'zh-CN', 'zh-TW',
];

// Joomla treats these as languages of their own and does not read the other one for them.
export const SAME_TEXTS = {
  'de-AT': 'de-DE', 'de-CH': 'de-DE', 'de-LI': 'de-DE', 'de-LU': 'de-DE', 'nl-BE': 'nl-NL',
};

// The language of qrcode-ai.com for a tag that the site writes in another way.
const SITE_LANGUAGE = { 'ar-AA': 'ar-AE', 'nb-NO': 'no-NO', 'sr-YU': 'sr-RS', ...SAME_TEXTS };

// The name of a standard, the same in every language.
const NAMES = ['MOD_QRCODEBARCODESCANNER_KIND_GS1_DIGITAL_LINK'];
// Words that a language writes as English does, by the last part of their key.
const SAME_WORD = {
  URL: ['da-DK', 'de-DE', 'it-IT', 'nl-NL', 'pl-PL', 'pt-BR', 'ro-RO', 'sr-YU'],
  EMAIL: ['el-GR', 'it-IT'],
  TEXT: ['ca-ES', 'cs-CZ', 'de-DE', 'ro-RO', 'sk-SK', 'sv-SE'],
  ME_CARD: ['fr-CA', 'fr-FR', 'ro-RO'],
  V_CARD: ['fr-CA', 'fr-FR', 'ro-RO'],
};

/** The texts of an .ini language file, by key; a malformed line or a second value is a problem. */
export function iniTexts(text, problems, where) {
  const texts = new Map();
  for (const [index, line] of text.split(/\r?\n/).entries()) {
    if (!line.trim() || line.startsWith(';')) continue;
    const match = /^([A-Z0-9_]+)="((?:[^"\\]|\\.)*)"$/.exec(line);
    if (!match) problems.push(`${where}:${index + 1} is not KEY="value"`);
    else if (texts.has(match[1])) problems.push(`${where}:${index + 1} gives ${match[1]} a second time`);
    else texts.set(match[1], match[2]);
  }
  return texts;
}

const placeholders = (text) => (text.match(/%(?:\d+\$)?[a-z]/g) ?? []).sort().join(' ');
const sameWord = (key, tag) => Object.entries(SAME_WORD)
  .some(([word, tags]) => key.endsWith(`_KIND_${word}`) && tags.includes(SAME_TEXTS[tag] ?? tag));

/**
 * What the TEXTS of language TAG lack next to the ENGLISH ones: a text without a translation, a lost
 * placeholder, a text left in English. HOMES gives the home page of the site in each of its languages.
 */
export function translationProblems(tag, texts, english, homes) {
  const problems = [];
  const home = homes[SITE_LANGUAGE[tag] ?? tag];
  for (const [key, source] of english) {
    const text = texts.get(key);
    if (!text) problems.push(`${tag}: ${key} has no text`);
    else if (key.endsWith('_CREDIT_URL')) {
      if (text !== home) problems.push(`${tag}: ${key} is ${text}, the site has ${home}`);
    } else if (placeholders(text) !== placeholders(source)
      // One code, or a pair of them, is a word in some languages.
      && !(/_COUNT_1$/.test(key) && placeholders(text) === '')) {
      problems.push(`${tag}: ${key} has the placeholders "${placeholders(text)}", not "${placeholders(source)}"`);
    } else if (text === source && tag !== SOURCE && !NAMES.includes(key) && !sameWord(key, tag)) {
      problems.push(`${tag}: ${key} is still in English`);
    }
  }
  for (const [key, text] of texts) {
    // A language may have its own words for each number of codes.
    if (english.has(key) || (/_JS_COUNT_\d+$/.test(key) && ['%d', ''].includes(placeholders(text)))) continue;
    problems.push(`${tag}: ${key} is not a text of the module`);
  }
  return problems;
}
