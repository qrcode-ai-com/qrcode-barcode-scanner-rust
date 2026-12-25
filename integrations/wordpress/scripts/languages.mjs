// The plugin's own translations and the QR Code AI pages of each language.
//
// languages/<locale>.json holds one language, named by its WordPress locale. A new language is
// one more file there and nothing else:
//   plural             the Plural-Forms rule of the language, as WordPress writes it
//   serves             other locales this file also answers for: a language ("es" is every Spanish
//                      locale without a file of its own) or one locale ("de_CH")
//   title              the name of the plugin and of its block
//   pluginDescription  the description in the Plugins screen
//   blockDescription   the description in the block editor
//   keywords           the block's search words, as many as in block.json
//   texts              every other string: the English text, then its translation; a string with a
//                      plural has the list of its forms. A form that answers for one number only may
//                      write it in words, without the placeholder: "one code" in Hebrew
// The build reads the strings out of the PHP and JavaScript sources, so a string that is missing,
// left over or without one of its placeholders stops it.
//
// site-pages.json holds the pages of qrcode-ai.com that exist in each language, by region. It is
// the only source of an address: a language that is not there gets the English pages.
import { readdirSync, readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const SLUG = 'qr-code-ai-qr-barcode-scanner';
const SOURCES = [`plugin/${SLUG}.php`, 'plugin/includes/markup.php', 'plugin/includes/languages.php',
  'plugin/src/scanner/index.js'];
export const PAGES = ['home', 'qr_scanner', 'bc_scanner', 'qr_app', 'bc_app', 'qr_create', 'bc_create',
  'qr_guides', 'bc_guides'];
// The two guides to this plugin are written in English only. English sites open them; a site in
// another language opens the page that lists the guides of its language.
const WORDPRESS_GUIDES = {
  qr_guides: 'https://qrcode-ai.com/en-US/qr-code-scanner/integrations/wordpress',
  bc_guides: 'https://qrcode-ai.com/en-US/barcode-scanner/integrations/wordpress',
};
// The region of a language with several, for a WordPress locale that names none of them.
const DEFAULT_REGIONS = {
  ar: 'ar-SA', en: 'en-US', es: 'es-MX', fr: 'fr-FR', pt: 'pt-PT', ru: 'ru-RU', zh: 'zh-CN',
};
// WordPress writes Norwegian as nb_NO and nn_NO, the site as no-NO, and gives Moroccan Arabic a
// name of its own.
const OTHER_NAMES = { nb: 'no', nn: 'no', ary: 'ar' };

function fail(message) {
  throw new Error(`languages: ${message}`);
}

const readJson = (path) => JSON.parse(readFileSync(path, 'utf8'));

/** The placeholders of a text, sorted: "%s", "%1$s". */
export function placeholders(text) {
  return (text.match(/%(?:\d+\$)?[sd]/g) ?? []).sort();
}

/** The form a plural rule gives a number: 0 for the first. */
export function pluralForm(rule, number) {
  const [, count, expression] = /^nplurals=(\d); plural=([n\d\s%=!<>&|?:()]+);$/.exec(rule) ?? [];
  if (!expression) fail(`"${rule}" is not a plural rule`);
  // The rule is a C expression, and JavaScript reads the ones that pass this test in the same way.
  const form = Number(new Function('n', `return ${expression};`)(number));
  if (!(form >= 0 && form < count)) fail(`"${rule}" gives ${number} the form ${form}`);
  return form;
}

/** The strings of the sources: a Map of the English text to its plural, or to null. */
export function sourceStrings(root = HERE) {
  const strings = new Map();
  for (const file of SOURCES) {
    const source = readFileSync(join(root, file), 'utf8');
    const calls = source.match(/\b(?:_[_enx]|_nx|esc_(?:html|attr)_[_ex])\(\s/g) ?? [];
    const found = [
      ...source.matchAll(/\b(?:__|_e|esc_(?:html|attr)_[_e])\(\s+'([^'\\]+)',\s+'([^']+)'\s+\)/g),
      ...source.matchAll(/\b_n\(\s+'([^'\\]+)',\s+'([^'\\]+)',\s+[^']+,\s+'([^']+)'\s+\)/g),
    ];
    if (found.length !== calls.length) {
      fail(`${file}: ${calls.length} translated strings, ${found.length} of them readable`);
    }
    for (const [, text, second, third] of found) {
      const plural = third ? second : null;
      if ((third ?? second) !== SLUG) fail(`${file}: "${text}" is not in the text domain ${SLUG}`);
      if (strings.has(text) && strings.get(text) !== plural) fail(`"${text}" has two plurals`);
      strings.set(text, plural);
    }
  }
  return strings;
}

/** The locales the plugin ships, from the names of the files in languages/. */
export function locales(root = HERE) {
  return readdirSync(join(root, 'languages')).filter((name) => name.endsWith('.json')).sort()
    .map((name) => name.slice(0, -'.json'.length));
}

/** One language, checked against the sources. */
export function readLanguage(locale, root = HERE, strings = sourceStrings(root)) {
  const language = readJson(join(root, 'languages', `${locale}.json`));
  const block = readJson(join(root, 'plugin/src/scanner/block.json'));
  const problem = (text) => fail(`${locale}: ${text}`);
  if (!/^[a-z]{2,3}(_[A-Z]{2})?(_[a-z0-9]+)?$/.test(locale)) problem('is not a WordPress locale');
  if (!language.plural) problem('has no plural rule');
  // How many numbers each form answers for, up to 200.
  const numbers = Array(Number(/^nplurals=(\d)/.exec(language.plural)?.[1] ?? 0)).fill(0);
  for (let number = 0; number <= 200; number += 1) numbers[pluralForm(language.plural, number)] += 1;
  for (const field of ['title', 'pluginDescription', 'blockDescription']) {
    if (!language[field]?.trim()) problem(`has no ${field}`);
  }
  if (language.keywords?.length !== block.keywords.length) {
    problem(`has ${language.keywords?.length ?? 0} keywords, block.json has ${block.keywords.length}`);
  }
  for (const [text, plural] of strings) {
    const translation = language.texts[text];
    if (!translation) problem(`"${text}" has no translation`);
    if (Array.isArray(translation) !== (plural !== null)) problem(`"${text}" needs ${plural ? 'the list of its plural forms' : 'one text'}`);
    if (plural && translation.length !== numbers.length) {
      problem(`"${text}" has ${translation.length} plural forms, not ${numbers.length}`);
    }
    for (const [index, form] of (plural ? translation : [translation]).entries()) {
      if (!form.trim()) problem(`"${text}" has no translation`);
      const inWords = plural && numbers[index] === 1 && placeholders(form).length === 0;
      if (!inWords && String(placeholders(form)) !== String(placeholders(text))) {
        problem(`"${form}" needs the placeholders ${placeholders(text).join(' ') || '(none)'} of "${text}"`);
      }
    }
  }
  for (const text of Object.keys(language.texts)) {
    if (!strings.has(text)) problem(`"${text}" is not a string of the plugin`);
  }
  return language;
}

/** A PHP string: single quotes, and the two control characters of a translation key in double. */
function phpString(text) {
  return text.split(/([\0\x04])/).filter((part) => part !== '')
    .map((part) => (part === '\0' ? '"\\0"' : part === '\x04' ? '"\\4"'
      : `'${part.replaceAll('\\', '\\\\').replaceAll("'", "\\'")}'`))
    .join(' . ');
}

function phpArray(entries) {
  return entries.map(([key, value]) => `\t\t${phpString(key)} => ${phpString(value)},\n`).join('');
}

/** languages/<slug>-<locale>.l10n.php, the translation format WordPress reads since 6.5. */
export function languageFile(locale, root = HERE, strings = sourceStrings(root)) {
  const language = readLanguage(locale, root, strings);
  const block = readJson(join(root, 'plugin/src/scanner/block.json'));
  const header = readFileSync(join(root, `plugin/${SLUG}.php`), 'utf8');
  const field = (name) => new RegExp(`^ \\* ${name}:\\s+(.+)$`, 'm').exec(header)[1];
  const messages = [
    [field('Plugin Name'), language.title],
    [field('Description'), language.pluginDescription],
    [`block title\x04${block.title}`, language.title],
    [`block description\x04${block.description}`, language.blockDescription],
    ...block.keywords.map((word, index) => [`block keyword\x04${word}`, language.keywords[index]]),
    ...[...strings].map(([text, plural]) => [text,
      plural ? language.texts[text].join('\0') : language.texts[text]]),
  ];
  return `<?php
/**
 * ${locale}: the texts of the scanner, written by the build from languages/${locale}.json.
 *
 * @package QRCodeBarcodeScanner
 */

defined( 'ABSPATH' ) || exit;

return array(
	'domain'       => '${SLUG}',
	'language'     => '${locale}',
	'plural-forms' => ${phpString(language.plural)},
	'messages'     => array(
${phpArray(messages)}	),
);
`;
}

/** The file that answers for a locale: its own, the one that names it, the one of its language. */
export function languageOf(locale, root = HERE) {
  const own = locales(root);
  if (own.includes(locale)) return locale;
  const serves = served(root);
  return serves[locale] ?? serves[locale.split('_')[0]] ?? null;
}

function served(root) {
  const found = {};
  for (const locale of locales(root)) {
    for (const other of readJson(join(root, 'languages', `${locale}.json`)).serves ?? []) {
      if (found[other]) fail(`${locale} and ${found[other]} both serve ${other}`);
      found[other] = locale;
    }
  }
  return found;
}

/** The pages of every region, checked, with the English guides to this plugin. */
export function sitePages(root = HERE) {
  const regions = readJson(join(root, 'site-pages.json'));
  for (const [region, pages] of Object.entries(regions)) {
    for (const key of PAGES) {
      if (!pages[key]?.startsWith(`https://qrcode-ai.com/${region}`)) fail(`${region} has no ${key} page`);
    }
    if (region.startsWith('en-')) Object.assign(pages, WORDPRESS_GUIDES);
  }
  return regions;
}

/** The region of a WordPress locale; the same rule as qrcode_barcode_scanner_pages() in PHP. */
export function regionOf(locale, root = HERE) {
  const { regions, languages } = regionTable(root);
  const [language, country] = locale.split('_');
  const exact = `${language}-${country}`;
  return regions[exact] ? exact : languages[language] ?? 'en-US';
}

function regionTable(root) {
  const regions = sitePages(root);
  const languages = {};
  for (const region of Object.keys(regions)) (languages[region.split('-')[0]] ??= []).push(region);
  for (const [language, found] of Object.entries(languages)) {
    const region = found.length === 1 ? found[0] : DEFAULT_REGIONS[language];
    if (!found.includes(region)) fail(`${language} has ${found.length} regions and no default one`);
    languages[language] = region;
  }
  for (const [name, language] of Object.entries(OTHER_NAMES)) languages[name] = languages[language];
  return { regions, languages };
}

/** includes/site-languages.php: which file and which pages a WordPress locale gets. */
export function siteLanguagesFile(root = HERE) {
  const { regions, languages } = regionTable(root);
  const blocks = Object.entries(regions).map(([region, pages]) => `\t\t'${region}' => array(
${PAGES.map((key) => `\t\t\t'${key}' => ${phpString(pages[key])},\n`).join('')}\t\t),\n`).join('');
  return `<?php
/**
 * The languages of the plugin and of qrcode-ai.com, written by the build from languages/ and
 * site-pages.json: the translation that answers for a locale without its own, the region of the
 * site for a language, and the pages of each region.
 *
 * @package QRCodeBarcodeScanner
 */

defined( 'ABSPATH' ) || exit;

return array(
	'serves'  => array(
${phpArray(Object.entries(served(root)))}	),
	'regions' => array(
${phpArray(Object.entries(languages).sort(([a], [b]) => (a < b ? -1 : 1)))}	),
	'pages'   => array(
${blocks}	),
);
`;
}

/** Every generated file of the languages, by its path in the plugin. */
export function languageFiles(root = HERE) {
  const strings = sourceStrings(root);
  return new Map([
    ...locales(root).map((locale) => [`languages/${SLUG}-${locale}.l10n.php`, languageFile(locale, root, strings)]),
    ['includes/site-languages.php', siteLanguagesFile(root)],
  ]);
}
