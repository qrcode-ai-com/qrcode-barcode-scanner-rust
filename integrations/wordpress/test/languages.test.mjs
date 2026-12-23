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
  PAGES, languageFile, languageFiles, languageOf, locales, placeholders, readLanguage, regionOf,
  sitePages, sourceStrings,
} from '../scripts/languages.mjs';

const HERE = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const SLUG = 'qr-code-ai-qr-barcode-scanner';
const own = JSON.parse(readFileSync(join(HERE, 'package.json'), 'utf8'));
const ZIP = join(HERE, 'build', `${SLUG}-${own.version}.zip`);
const REGIONS = JSON.parse(readFileSync(join(HERE, 'site-pages.json'), 'utf8'));
// The languages the listing promises.
const PROMISED = ['de_DE', 'es_ES', 'es_MX', 'fr_FR', 'it_IT', 'ja', 'pt_BR'];
// WordPress locales, the translation each one reads and the pages its links open.
const SITES = [
  ['en_US', null, 'en-US'], ['en_GB', null, 'en-GB'], ['en_AU', null, 'en-US'],
  ['fr_FR', 'fr_FR', 'fr-FR'], ['fr_CA', 'fr_FR', 'fr-CA'], ['fr_BE', 'fr_FR', 'fr-FR'],
  ['de_DE', 'de_DE', 'de-DE'], ['de_DE_formal', 'de_DE_formal', 'de-DE'], ['de_AT', 'de_DE', 'de-DE'],
  ['de_CH', 'de_DE_formal', 'de-DE'], ['de_CH_informal', 'de_DE', 'de-DE'],
  ['es_ES', 'es_ES', 'es-ES'], ['es_MX', 'es_MX', 'es-MX'], ['es_AR', 'es_MX', 'es-MX'], ['es_CO', 'es_MX', 'es-MX'],
  ['pt_BR', 'pt_BR', 'pt-BR'], ['pt_PT', null, 'pt-PT'], ['pt_PT_ao90', null, 'pt-PT'],
  ['it_IT', 'it_IT', 'it-IT'], ['ja', 'ja', 'ja-JP'],
  ['nl_NL', null, 'nl-NL'], ['nl_BE', null, 'nl-NL'], ['nb_NO', null, 'no-NO'], ['ar', null, 'ar-SA'],
  ['zh_CN', null, 'zh-CN'], ['zh_TW', null, 'zh-TW'], ['ko_KR', null, 'ko-KR'], ['uk', null, 'uk-UA'],
  // No page in Basque or Welsh: the English ones.
  ['eu', null, 'en-US'], ['cy', null, 'en-US'],
];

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
  assert.deepEqual(PROMISED.filter((locale) => !locales().includes(locale)), []);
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
    if (language) assert.equal(region.split('-')[0], language.split('_')[0], locale);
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
		qrcode_barcode_scanner_language_folder( false, ${domain}, 'nl_NL' ),
		qrcode_barcode_scanner_language_folder( false, 'another-plugin', 'fr_FR' ),
	),
	'file' => array(
		qrcode_barcode_scanner_language_mofile( $own . ${domain} . '-es_AR.mo', ${domain} ),
		qrcode_barcode_scanner_language_mofile( $own . ${domain} . '-nl_NL.mo', ${domain} ),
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
$GLOBALS['locale'] = 'nl_NL';
$seen['script'][] = qrcode_barcode_scanner_script_translations( null, false, 'handle', ${domain} );
echo json_encode( $seen );`);
  const pack = '/wordpress/wp-content/languages/plugins/';
  assert.deepEqual(seen.folder, ['/plugin/languages/', pack, false, false]);
  assert.deepEqual(seen.file, [`/plugin/languages/${SLUG}-es_MX.mo`, `/plugin/languages/${SLUG}-nl_NL.mo`,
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

test('the sites of the screenshots have the same words in every language of the listing', () => {
  const { en_US: english, ...others } = JSON.parse(readFileSync(join(HERE, 'scripts', 'sites.json'), 'utf8'));
  assert.deepEqual(Object.keys(others).sort(), PROMISED);
  for (const [locale, words] of Object.entries(others)) {
    assert.deepEqual(Object.keys(words).sort(), Object.keys(english).sort(), locale);
    assert.notEqual(words.banner, english.banner, locale);
    for (const shot of ['desktop', 'editor', 'phone']) {
      assert.deepEqual(Object.keys(words[shot]).sort(), Object.keys(english[shot]).sort(), `${locale} ${shot}`);
      for (const [name, text] of Object.entries(words[shot])) {
        assert.ok(text.trim(), `${locale} ${shot} ${name}`);
        // The names of the sites may stay; the sentences may not.
        if (!['scene', 'title'].includes(name)) assert.notEqual(text, english[shot][name], `${locale} ${shot} ${name}`);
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
