// The languages of the plugin: every string translated, no placeholder lost, every link on a page in
// the language of its text, and one file in the zip for each language.
//
//   node --test test/languages.test.mjs
//
// The PHP of the plugin runs here on PHP 7.4, the oldest it supports, without WordPress: the few
// functions it calls are written below. test/wordpress.mjs does the same on a real site.
import assert from 'node:assert/strict';
import { cpSync, existsSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import test, { after, before } from 'node:test';
import { fileURLToPath } from 'node:url';
import { readZip } from '../scripts/bytes.mjs';
import { inspectPlugin } from '../scripts/inspect.mjs';
import {
  PAGES, languageFile, languageFiles, languageOf, locales, placeholders, pluralForm, readLanguage,
  regionOf, sitePages, sourceStrings,
} from '../scripts/languages.mjs';

const HERE = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const SLUG = 'qr-code-ai-qr-barcode-scanner';
const own = JSON.parse(readFileSync(join(HERE, 'package.json'), 'utf8'));
const ZIP = join(HERE, 'build', `${SLUG}-${own.version}.zip`);
const REGIONS = JSON.parse(readFileSync(join(HERE, 'site-pages.json'), 'utf8'));
// The languages the listing promises, by plural rule: the form of 0, 1, 2, 3, 5, 11, 21 and 101 codes.
const PLURALS = [
  // One form for every number.
  ['0 0 0 0 0 0 0 0', ['ja', 'ko_KR', 'ms_MY', 'th', 'vi', 'zh_CN', 'zh_TW']],
  // "0 code", "1 code", "2 codes".
  ['0 0 1 1 1 1 1 1', ['fr_FR', 'id_ID', 'pt_BR', 'tr_TR']],
  // "0 codes", "1 code", "2 codes".
  ['1 0 1 1 1 1 1 1', ['af', 'bg_BG', 'ca', 'da_DK', 'de_DE', 'de_DE_formal', 'el', 'es_ES', 'es_MX', 'fi',
    'he_IL', 'hi_IN', 'hu_HU', 'it_IT', 'nb_NO', 'nl_NL', 'pt_PT', 'sv_SE', 'ta_IN']],
  // 21 and 101 end as 1 does, 11 does not.
  ['1 0 1 1 1 1 0 0', ['is_IS']],
  ['2 0 1 1 1 2 0 0', ['lt_LT']],
  ['2 0 1 1 2 2 0 0', ['ru_RU', 'sr_RS', 'uk']],
  // Only 1 is singular; 2 to 4 have a form of their own.
  ['2 0 1 1 2 2 2 2', ['cs_CZ', 'pl_PL', 'sk_SK']],
  // "20 de coduri".
  ['1 0 1 1 1 1 2 2', ['ro_RO']],
  // A form for one, for two and for three or four.
  ['3 0 1 2 3 3 3 0', ['sl_SI']],
  // None, one, two, a few, many and the hundreds.
  ['0 1 2 3 3 4 4 5', ['ar']],
];
const PROMISED = PLURALS.flatMap(([, found]) => found).sort();
// WordPress locales, the translation each one reads and the pages its links open.
const SITES = [
  ['en_US', null, 'en-US'], ['en_GB', null, 'en-GB'], ['en_AU', null, 'en-US'],
  ['fr_FR', 'fr_FR', 'fr-FR'], ['fr_CA', 'fr_FR', 'fr-CA'], ['fr_BE', 'fr_FR', 'fr-FR'],
  ['de_DE', 'de_DE', 'de-DE'], ['de_DE_formal', 'de_DE_formal', 'de-DE'], ['de_AT', 'de_DE', 'de-DE'],
  ['de_CH', 'de_DE_formal', 'de-DE'], ['de_CH_informal', 'de_DE', 'de-DE'],
  ['es_ES', 'es_ES', 'es-ES'], ['es_MX', 'es_MX', 'es-MX'], ['es_AR', 'es_MX', 'es-MX'], ['es_CO', 'es_MX', 'es-MX'],
  ['pt_BR', 'pt_BR', 'pt-BR'], ['pt_PT', 'pt_PT', 'pt-PT'], ['pt_PT_ao90', 'pt_PT', 'pt-PT'], ['pt_AO', 'pt_PT', 'pt-PT'],
  ['it_IT', 'it_IT', 'it-IT'], ['ja', 'ja', 'ja-JP'],
  ['nl_NL', 'nl_NL', 'nl-NL'], ['nl_NL_formal', 'nl_NL', 'nl-NL'], ['nl_BE', 'nl_NL', 'nl-NL'],
  ['nb_NO', 'nb_NO', 'no-NO'], ['nn_NO', 'nb_NO', 'no-NO'], ['da_DK', 'da_DK', 'da-DK'], ['sv_SE', 'sv_SE', 'sv-SE'],
  ['fi', 'fi', 'fi-FI'], ['is_IS', 'is_IS', 'is-IS'], ['af', 'af', 'af-ZA'], ['ca', 'ca', 'ca-ES'], ['ca_valencia', 'ca', 'ca-ES'],
  ['ar', 'ar', 'ar-SA'], ['ary', 'ar', 'ar-SA'], ['he_IL', 'he_IL', 'he-IL'], ['tr_TR', 'tr_TR', 'tr-TR'],
  ['zh_CN', 'zh_CN', 'zh-CN'], ['zh_TW', 'zh_TW', 'zh-TW'], ['zh_HK', 'zh_TW', 'zh-HK'], ['ko_KR', 'ko_KR', 'ko-KR'],
  ['id_ID', 'id_ID', 'id-ID'], ['ms_MY', 'ms_MY', 'ms-MY'], ['vi', 'vi', 'vi-VN'], ['th', 'th', 'th-TH'],
  ['hi_IN', 'hi_IN', 'hi-IN'], ['ta_IN', 'ta_IN', 'ta-IN'], ['ta_LK', 'ta_IN', 'ta-IN'],
  ['pl_PL', 'pl_PL', 'pl-PL'], ['cs_CZ', 'cs_CZ', 'cs-CZ'], ['sk_SK', 'sk_SK', 'sk-SK'], ['sl_SI', 'sl_SI', 'sl-SI'],
  ['sr_RS', 'sr_RS', 'sr-RS'], ['ru_RU', 'ru_RU', 'ru-RU'], ['uk', 'uk', 'uk-UA'], ['bg_BG', 'bg_BG', 'bg-BG'],
  ['ro_RO', 'ro_RO', 'ro-RO'], ['hu_HU', 'hu_HU', 'hu-HU'], ['el', 'el', 'el-GR'], ['lt_LT', 'lt_LT', 'lt-LT'],
  // Neither a translation nor a page in Basque or Welsh: English ones.
  ['eu', null, 'en-US'], ['cy', null, 'en-US'],
];
// The site writes Norwegian "no", WordPress "nb" and "nn".
const siteName = (locale) => locale.split('_')[0].replace(/^n[bn]$/, 'no');

/** A copy of the sources whose French file is changed by `edit`. */
function changedFrench(edit) {
  const root = mkdtempSync(join(tmpdir(), 'qrbs-languages-'));
  for (const path of ['plugin', 'languages', 'site-pages.json']) {
    cpSync(join(HERE, path), join(root, path), { recursive: true });
  }
  const path = join(root, 'languages', 'fr_FR.json');
  const language = JSON.parse(readFileSync(path, 'utf8'));
  edit(language);
  writeFileSync(path, JSON.stringify(language));
  return () => readLanguage('fr_FR', root);
}

test('every string of the plugin is translated in every language it ships', () => {
  const strings = sourceStrings();
  assert.ok(strings.size >= 55, strings.size);
  assert.deepEqual(locales(), PROMISED);
  for (const locale of locales()) {
    const { texts } = readLanguage(locale);
    assert.deepEqual(Object.keys(texts).sort(), [...strings.keys()].sort(), locale);
    // A sentence that reads as the English one was not translated.
    for (const [text, translation] of Object.entries(texts)) {
      if (text.split(' ').length > 3) assert.notEqual(String(translation), text, `${locale}: ${text}`);
    }
  }
});

test('a string without a translation, a lost placeholder and a leftover string stop the build', () => {
  const READING = 'Reading %s…';
  const CREDIT = Object.keys(readLanguage('fr_FR').texts).find((text) => text.includes('%9$s'));
  assert.doesNotThrow(changedFrench(() => {}));
  assert.throws(changedFrench(({ texts }) => { delete texts['Copy text']; }), /"Copy text" has no translation/);
  assert.throws(changedFrench(({ texts }) => { texts['Copy text'] = ' '; }), /"Copy text" has no translation/);
  assert.throws(changedFrench(({ texts }) => { texts[READING] = 'Lecture…'; }), /needs the placeholders %s/);
  assert.throws(changedFrench(({ texts }) => { texts[CREDIT] = texts[CREDIT].replace('%9$s', '%8$s'); }), /%9\$s/);
  assert.throws(changedFrench(({ texts }) => { texts['%s code found'].pop(); }), /1 plural forms, not 2/);
  assert.throws(changedFrench(({ texts }) => { texts['An old text'] = 'Un ancien texte'; }), /not a string of the plugin/);
  assert.throws(changedFrench((language) => { language.keywords.pop(); }), /4 keywords/);
  assert.deepEqual(placeholders('%2$s, %1$s, %d'), ['%1$s', '%2$s', '%d']);
});

test('every language counts codes as it is spoken', () => {
  for (const [forms, found] of PLURALS) {
    for (const locale of found) {
      const { plural, texts } = readLanguage(locale);
      const seen = [0, 1, 2, 3, 5, 11, 21, 101].map((number) => pluralForm(plural, number));
      assert.equal(seen.join(' '), forms, locale);
      // No form is left that no number reads.
      assert.equal(texts['%s code found'].length, Math.max(...seen) + 1, locale);
    }
  }
  assert.throws(() => pluralForm('nplurals=2; plural=n;', 5), /gives 5 the form 5/);
  assert.throws(() => pluralForm('nplurals=2; plural=(n != 1)', 1), /not a plural rule/);
  assert.throws(() => pluralForm('nplurals=2; plural=process.exit(n);', 1), /not a plural rule/);
});

test('a form without its number is only accepted when it answers for that number alone', () => {
  assert.match(readLanguage('he_IL').texts['%s code found'][0], /^[^%]+$/);
  // German keeps its singular for 1, French for 0 and 1.
  assert.throws(changedFrench(({ texts }) => { texts['%s code found'][0] = 'Un code trouvé'; }), /needs the placeholders %s/);
  assert.doesNotThrow(changedFrench((language) => {
    language.plural = 'nplurals=2; plural=(n != 1);';
    language.texts['%s code found'][0] = 'Un code trouvé';
  }));
  assert.throws(changedFrench((language) => {
    language.plural = 'nplurals=2; plural=(n != 1);';
    language.texts['%s code found'][1] = 'Des codes trouvés';
  }), /needs the placeholders %s/);
});

test('the texts are typeset as each language writes them', () => {
  for (const locale of locales()) {
    const language = readLanguage(locale);
    const all = [language.title, language.pluginDescription, language.blockDescription, ...language.keywords,
      ...Object.values(language.texts).flat()];
    for (const text of all) {
      assert.doesNotMatch(text, /\u2014|'|\.\.\.| {2}|^\s|\s$/, `${locale}: ${text}`);
      // A space that breaks before : ; ? ! would leave the sign alone on the next line.
      if (locale.startsWith('fr')) assert.doesNotMatch(text, /[^\u00A0\u202F][:;?!](?!\/)/, `${locale}: ${text}`);
      if (locale.startsWith('es') && /\?/.test(text)) assert.match(text, /¿/, `${locale}: ${text}`);
    }
  }
});

test('the pages of a language are the ones of the site, and every region has them all', () => {
  const pages = sitePages();
  assert.equal(Object.keys(pages).length, Object.keys(REGIONS).length);
  for (const [region, found] of Object.entries(pages)) {
    assert.deepEqual(Object.keys(found).sort(), [...PAGES].sort(), region);
    for (const page of PAGES) {
      const guide = region.startsWith('en-') && page.endsWith('_guides');
      if (guide) assert.match(found[page], /^https:\/\/qrcode-ai\.com\/en-US\/.+\/integrations\/wordpress$/, region);
      else assert.equal(found[page], REGIONS[region][page], `${region} ${page}`);
    }
  }
  for (const [locale, language, region] of SITES) {
    assert.equal(regionOf(locale), region, locale);
    assert.equal(languageOf(locale), language, locale);
    // A translation and the pages it links are in one language.
    if (language) assert.equal(region.split('-')[0], siteName(language), locale);
  }
});

// ------------------------------------------------------------------ the plugin's own PHP

let php = null;

before(async () => {
  // The PHP that WordPress Playground runs on.
  const require = createRequire(createRequire(import.meta.url).resolve('@wp-playground/cli'));
  const { PHP } = await import(require.resolve('@php-wasm/universal'));
  const { loadNodeRuntime } = await import(require.resolve('@php-wasm/node'));
  php = new PHP(await loadNodeRuntime('7.4', { emscriptenOptions: { processId: 1 } }));
  for (const folder of ['includes', 'languages']) php.mkdirTree(`/plugin/${folder}`);
  for (const name of ['languages.php', 'markup.php']) {
    php.writeFile(`/plugin/includes/${name}`, readFileSync(join(HERE, 'plugin', 'includes', name), 'utf8'));
  }
  for (const [name, text] of languageFiles()) php.writeFile(`/plugin/${name}`, text);
  php.writeFile('/stubs.php', `<?php
define( 'ABSPATH', '/' );
define( 'QRCODE_BARCODE_SCANNER_FILE', '/plugin/${SLUG}.php' );
$messages = array();
function add_filter( $name, $callback, $priority, $count ) {
	if ( ! is_callable( $callback ) || ( new ReflectionFunction( $callback ) )->getNumberOfParameters() !== $count ) {
		trigger_error( "filter $name", E_USER_ERROR );
	}
}
function determine_locale() { return $GLOBALS['locale']; }
function plugin_basename( $file ) { return '${SLUG}/' . basename( $file ); }
function esc_url( $url ) { return $url; }
function esc_html( $text ) { return htmlspecialchars( $text, ENT_QUOTES ); }
function __( $text, $domain ) { return $GLOBALS['messages'][ $text ] ?? $text; }
function esc_html__( $text, $domain ) { return esc_html( __( $text, $domain ) ); }
function wp_json_encode( $value ) { return json_encode( $value ); }
function use_locale( $locale ) {
	$GLOBALS['locale']   = $locale;
	$file                = qrcode_barcode_scanner_language_file( $locale );
	$GLOBALS['messages'] = '' === $file ? array() : ( require $file )['messages'];
	return $file;
}
require '/plugin/includes/languages.php';
require '/plugin/includes/markup.php';
`);
});

// Its runtime would keep this process open.
after(() => { php?.exit(); setTimeout(() => process.exit(), 1000).unref(); });

async function runPhp(code) {
  const { text, errors, exitCode } = await php.run({ code: `<?php require '/stubs.php'; ${code}` });
  assert.equal(exitCode, 0, `${errors}${text}`);
  return JSON.parse(text);
}

test('the credit line of every site opens the pages of its language', async () => {
  const locale = JSON.stringify(SITES.map(([name]) => name)).replaceAll('"', "'");
  const seen = await runPhp(`$seen = array();
foreach ( ${locale} as $locale ) {
	$file = use_locale( $locale );
	$seen[ $locale ] = array( basename( $file ), qrcode_barcode_scanner_credit() );
}
echo json_encode( $seen );`);
  const pages = sitePages();
  for (const [name, language, region] of SITES) {
    const [file, credit] = seen[name];
    assert.equal(file, language ? `${SLUG}-${language}.l10n.php` : '', name);
    const links = [...credit.matchAll(/<a href="([^"]+)" rel="noopener">([^<]+)<\/a>/g)];
    assert.deepEqual(links.map(([, href]) => href).sort(), PAGES.map((page) => pages[region][page]).sort(), name);
    assert.equal(new Set(links.map(([, , text]) => text)).size, 9, `${name}: nine different texts`);
    const sentence = credit.replace(/<[^>]+>/g, '');
    assert.doesNotMatch(sentence, /%|<|>/, name);
    // Two or three short sentences, as long as a caption.
    assert.ok(sentence.length <= 320, `${name}: ${sentence.length} characters`);
    if (language) assert.notEqual(sentence, seen.en_US[1].replace(/<[^>]+>/g, ''), name);
  }
});

test('WordPress and its translate.wordpress.org files come before the ones of the plugin', async () => {
  const domain = `'${SLUG}'`;
  const seen = await runPhp(`
$own = '/plugin/languages/';
$pack = '/wordpress/wp-content/languages/plugins/';
$seen = array(
	'folder' => array(
		qrcode_barcode_scanner_language_folder( false, ${domain}, 'fr_FR' ),
		qrcode_barcode_scanner_language_folder( $pack, ${domain}, 'fr_FR' ),
		qrcode_barcode_scanner_language_folder( false, ${domain}, 'eu' ),
		qrcode_barcode_scanner_language_folder( false, 'another-plugin', 'fr_FR' ),
	),
	'file' => array(
		qrcode_barcode_scanner_language_mofile( $own . ${domain} . '-es_AR.mo', ${domain} ),
		qrcode_barcode_scanner_language_mofile( $own . ${domain} . '-eu.mo', ${domain} ),
		qrcode_barcode_scanner_language_mofile( $pack . ${domain} . '-es_AR.mo', ${domain} ),
		qrcode_barcode_scanner_language_mofile( $own . ${domain} . '-../../x.mo', ${domain} ),
	),
);
$GLOBALS['locale'] = 'ja';
$seen['script'] = array(
	qrcode_barcode_scanner_script_translations( null, false, 'handle', ${domain} ),
	qrcode_barcode_scanner_script_translations( null, $pack . 'x.json', 'handle', ${domain} ),
	qrcode_barcode_scanner_script_translations( '{}', false, 'handle', ${domain} ),
	qrcode_barcode_scanner_script_translations( null, false, 'handle', 'another-plugin' ),
);
$GLOBALS['locale'] = 'eu';
$seen['script'][] = qrcode_barcode_scanner_script_translations( null, false, 'handle', ${domain} );
echo json_encode( $seen );`);
  const pack = '/wordpress/wp-content/languages/plugins/';
  assert.deepEqual(seen.folder, ['/plugin/languages/', pack, false, false]);
  assert.deepEqual(seen.file, [`/plugin/languages/${SLUG}-es_MX.mo`, `/plugin/languages/${SLUG}-eu.mo`,
    `${pack}${SLUG}-es_AR.mo`, `/plugin/languages/${SLUG}-../../x.mo`]);
  assert.deepEqual(seen.script.slice(1), [null, '{}', null, null]);
  const { messages } = JSON.parse(seen.script[0]).locale_data;
  assert.equal(messages[''].lang, 'ja');
  assert.match(messages['']['plural-forms'], /^nplurals=1; plural=0;$/);
  // The editor finds every string it asks for.
  const editor = readFileSync(join(HERE, 'plugin/src/scanner/index.js'), 'utf8');
  const texts = [...editor.matchAll(/\b__\( '([^']+)'/g)].map((match) => match[1]);
  assert.ok(texts.length >= 20);
  for (const text of texts) assert.deepEqual(messages[text], [readLanguage('ja').texts[text]], text);
});

test('the links of the Plugins screen open the language of the reader', async () => {
  const seen = await runPhp(`
$line = array( 'Version 1', 'By <a href="https://qrcode-ai.com/en-US">QR Code AI</a>',
	'<a href="https://qrcode-ai.com/en-US/qr-code-scanner/integrations/wordpress">Visit plugin site</a>' );
$seen = array();
foreach ( array( 'fr_FR', 'nl_NL', 'en_US' ) as $locale ) {
	$GLOBALS['locale'] = $locale;
	$seen[ $locale ] = qrcode_barcode_scanner_row_meta( $line, '${SLUG}/${SLUG}.php' );
}
$GLOBALS['locale'] = 'fr_FR';
$seen['other'] = qrcode_barcode_scanner_row_meta( $line, 'other/other.php' );
$seen['line'] = $line;
echo json_encode( $seen );`);
  const hrefs = (line) => [...line.join(' ').matchAll(/href="([^"]+)"/g)].map((match) => match[1]);
  for (const [locale, region] of [['fr_FR', 'fr-FR'], ['nl_NL', 'nl-NL']]) {
    assert.deepEqual(hrefs(seen[locale]), [REGIONS[region].home, REGIONS[region].qr_guides], locale);
  }
  assert.deepEqual(seen.en_US, seen.line);
  assert.deepEqual(seen.other, seen.line);
  // The header of the plugin holds the two addresses the filter looks for.
  const header = readFileSync(join(HERE, 'plugin', `${SLUG}.php`), 'utf8');
  const english = sitePages()['en-US'];
  assert.ok(header.includes(` ${english.qr_guides}\n`) && header.includes(` ${english.home}\n`));
});

// ------------------------------------------------------------------ the zip

/** How well a text reads on a colour, from 1 to 21, as WCAG 2.2 measures it. */
function contrast(...colours) {
  const [dark, light] = colours.map((colour) => [1, 3, 5].map((at) => Number.parseInt(colour.slice(at, at + 2), 16) / 255)
    .map((part) => (part <= 0.04045 ? part / 12.92 : ((part + 0.055) / 1.055) ** 2.4))
    .reduce((sum, part, index) => sum + part * [0.2126, 0.7152, 0.0722][index], 0)).sort((a, b) => a - b);
  return (light + 0.05) / (dark + 0.05);
}

test('the sites of the screenshots have the same words in every language of the listing', () => {
  const { en_US: english, ...others } = JSON.parse(readFileSync(join(HERE, 'scripts', 'sites.json'), 'utf8'));
  // The pictures of a language wait for the photographs of its country.
  for (const [locale, words] of Object.entries(others)) {
    assert.ok(languageOf(locale), locale);
    assert.deepEqual(Object.keys(words).sort(), Object.keys(english).sort(), locale);
    assert.notEqual(words.banner, english.banner, locale);
    for (const shot of ['desktop', 'editor', 'phone']) {
      const { look, ...texts } = words[shot];
      assert.deepEqual(Object.keys(words[shot]).sort(), Object.keys(english[shot]).sort(), `${locale} ${shot}`);
      for (const [name, text] of Object.entries(texts)) {
        assert.ok(text.trim(), `${locale} ${shot} ${name}`);
        // The names of the sites may stay; the sentences may not.
        if (!['scene', 'title'].includes(name)) assert.notEqual(text, english[shot][name], `${locale} ${shot} ${name}`);
      }
      assert.deepEqual(Object.keys(look), ['page', 'text', 'button', 'label', 'ink'], `${locale} ${shot}`);
      for (const pair of [[look.page, look.text], [look.button, look.label], ['#ffffff', look.ink]]) {
        assert.ok(contrast(...pair) >= 4.5, `${locale} ${shot}: ${pair.join(' on ')} is hard to read`);
      }
    }
  }
});

test('the zip holds one translation for each language, and a missing one is refused', { skip: !existsSync(ZIP) }, () => {
  const files = readZip(readFileSync(ZIP));
  for (const locale of locales()) {
    const name = `${SLUG}/languages/${SLUG}-${locale}.l10n.php`;
    assert.equal(String(files.get(name)), languageFile(locale), locale);
    const without = new Map(files);
    without.delete(name);
    assert.ok(inspectPlugin(without).some((text) => text.includes(`missing ${name}`)), locale);
  }
});
