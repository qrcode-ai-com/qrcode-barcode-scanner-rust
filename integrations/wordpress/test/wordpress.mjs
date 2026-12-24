// The plugin zip on a real WordPress, Apache and MariaDB in Docker, in the languages of its sites.
//
//   node test/wordpress.mjs [--locales pl_PL,ja,ko_KR,ar,he_IL] [--wp 7.2] [--php 8.3] [--port 8930]
//       [--zip build/qr-code-ai-qr-barcode-scanner-0.1.5.zip] [--out build/languages] [--plugin-check]
//       [--scenes ../../docs/assets/scenes]
//
// It needs Docker and the network: WordPress downloads its own language packs. It starts two
// containers and removes them at the end. For each locale, with the language pack of WordPress:
//   visitor   the page is in the language of the site: the text, the buttons, the count of one, two and
//             five codes, a refused file, the reading modes and the report; in Arabic and in Hebrew it
//             reads from right to left, and an address from left to right; the credit line opens the
//             nine pages of QR Code AI for that language; no request leaves the site
//   editor    the block, its search words, its settings and the credit line are in that language
//   plugins   so are the name, the description and the links of the Plugins screen
//   priority  a translation in wp-content/languages/plugins, where WordPress puts the ones of
//             translate.wordpress.org, replaces the one of the plugin, on the page and in the editor
// A locale without a translation of its own is checked against the one that serves it, or against
// English. The debug log of WordPress must stay free of the plugin. --plugin-check also runs the
// WordPress.org Plugin Check, every category, where a warning is a failure. The five codes are the
// market table of the country in SCENES, or the English one.
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';
import { headers } from '../scripts/build.mjs';
import { PAGES, languageOf, readLanguage, regionOf, sitePages, sourceStrings } from '../scripts/languages.mjs';

const HERE = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const SLUG = 'qr-code-ai-qr-barcode-scanner';
const BLOCK = 'qrcode-barcode-scanner/scanner';
const { version } = JSON.parse(readFileSync(join(HERE, 'package.json'), 'utf8'));
const args = process.argv.slice(2);
const option = (name, fallback) => {
  const index = args.indexOf(name);
  return index >= 0 && args[index + 1] ? args[index + 1] : fallback;
};
const locales = option('--locales', 'pl_PL,ja,ko_KR,ar,he_IL').split(',');
const wp = option('--wp', '7.2');
const php = option('--php', '8.3');
const port = Number(option('--port', '8930'));
const zip = resolve(option('--zip', join(HERE, 'build', `${SLUG}-${version}.zip`)));
const out = resolve(option('--out', join(HERE, 'build', 'languages')));
const scenes = resolve(option('--scenes', join(HERE, '..', '..', 'docs', 'assets', 'scenes')));
const base = `http://127.0.0.1:${port}`;

let checks = 0;
function check(condition, what, detail) {
  if (!condition) throw new Error(`FAIL ${what}${detail === undefined ? '' : `: ${JSON.stringify(detail)}`}`);
  checks += 1;
  console.log(`ok   ${what}`);
}
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);

// ------------------------------------------------------------------ the site

const docker = (...argv) => execFileSync('docker', argv, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] }).trim();
const name = `qrbs-wordpress-${process.pid}`;
const DATABASE = ['-e', 'WORDPRESS_DB_HOST=database', '-e', 'WORDPRESS_DB_USER=wordpress',
  '-e', 'WORDPRESS_DB_PASSWORD=wordpress', '-e', 'WORDPRESS_DB_NAME=wordpress'];
// The log is a file no browser can read.
const LOG = '/tmp/wordpress-debug.log';
const DEBUG = ['-e', 'WORDPRESS_DEBUG=1', '-e',
  `WORDPRESS_CONFIG_EXTRA=define( 'WP_DEBUG_LOG', '${LOG}' ); define( 'WP_DEBUG_DISPLAY', false );`];
const started = [];
let site = null;

/** One command of WP-CLI, on the files and the database of the site. */
function cli(...argv) {
  return docker('run', '--rm', '--network', name, '--volumes-from', site, '--user', '33:33',
    '-e', 'HOME=/tmp', ...DATABASE, ...DEBUG, 'wordpress:cli-php8.3', 'wp', ...argv);
}

async function until(what, ready) {
  for (let attempt = 0; attempt < 90; attempt += 1) {
    if (await ready()) return;
    await new Promise((done) => { setTimeout(done, 1000); });
  }
  throw new Error(`${what} is not ready after 90 s`);
}

async function start() {
  docker('network', 'create', name);
  started.push(['network', 'rm', name]);
  const database = docker('run', '-d', '--network', name, '--network-alias', 'database',
    '-e', 'MARIADB_RANDOM_ROOT_PASSWORD=1', '-e', 'MARIADB_USER=wordpress', '-e', 'MARIADB_PASSWORD=wordpress',
    '-e', 'MARIADB_DATABASE=wordpress', 'mariadb:11.4');
  started.push(['rm', '-f', '-v', database]);
  site = docker('run', '-d', '--network', name, '-p', `127.0.0.1:${port}:80`, ...DATABASE, ...DEBUG,
    `wordpress:${wp}-php${php}-apache`);
  started.push(['rm', '-f', '-v', site]);
  await until('WordPress', () => fetch(`${base}/wp-admin/install.php`).then((answer) => answer.status === 200, () => false));
  cli('core', 'install', `--url=${base}`, '--title=Scanner', '--admin_user=admin', '--admin_password=password',
    '--admin_email=admin@example.com', '--skip-email');
  docker('cp', zip, `${site}:/var/www/html/plugin.zip`);
  cli('plugin', 'install', '/var/www/html/plugin.zip', '--activate');
}

const inSite = (...argv) => docker('exec', '-u', 'www-data', site, ...argv);

// ------------------------------------------------------------------ the texts of a locale

/** What the plugin says in a locale: its translation, the one that serves it, or English. */
function textsOf(locale) {
  const language = languageOf(locale);
  const block = JSON.parse(readFileSync(join(HERE, 'plugin/src/scanner/block.json'), 'utf8'));
  if (language) {
    const found = readLanguage(language);
    const rule = /plural=([^;]+);/.exec(found.plural)[1];
    return {
      ...found,
      say: (text) => found.texts[text],
      count: (n) => found.texts['%s code found'][Number(new Function('n', `return ${rule}`)(n))].replace('%s', n),
    };
  }
  const header = headers(readFileSync(join(HERE, 'plugin', `${SLUG}.php`), 'utf8'));
  return {
    title: block.title,
    blockDescription: block.description,
    pluginDescription: header.Description,
    keywords: block.keywords,
    say: (text) => text,
    count: (n) => (n === 1 ? '1 code found' : `${n} codes found`),
  };
}

const CREDIT = [...sourceStrings().keys()].find((text) => text.includes('%9$s'));
const CREDIT_WORDS = ['QR code scanner', 'barcode scanner', 'QR codes', 'barcodes', 'QR code generator',
  'barcode generator', 'QR code guide', 'barcode guide'];
const creditOf = ({ say }) => say(CREDIT).replace(/%(\d)\$s/g,
  (_, index) => (index === '1' ? 'QR Code AI' : say(CREDIT_WORDS[Number(index) - 2])));

/** How the lines of a language break: between phrases in Japanese, at the spaces in Korean. */
const breaksOf = (locale) => ({ ja: 'auto-phrase', ko_KR: 'keep-all' })[locale] ?? 'normal';

/** The photograph of a market table of a locale's country, and the five codes on it. */
function marketOf(locale) {
  const folder = [locale.replace('_', '-').toLowerCase(), locale.split('_')[0], '']
    .map((own) => join(scenes, own)).find((path) => existsSync(join(path, 'scenes.json')));
  const { image, codes } = JSON.parse(readFileSync(join(folder, 'scenes.json'), 'utf8')).scenes
    .find((scene) => scene.name === 'market');
  return { path: join(folder, image.file), codes: codes.map(({ text }) => text).sort() };
}

// ------------------------------------------------------------------ one locale

async function visitorChecks(browser, locale, url, texts) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 1000 } });
  context.setDefaultTimeout(90000);
  const page = await context.newPage();
  const requests = [];
  page.on('request', (request) => requests.push(request.url()));
  await page.goto(url);
  const scanner = page.locator('[data-qrbs-root]');
  const seen = await scanner.evaluate((root) => ({
    lang: document.documentElement.lang.replace('-', '_'),
    lead: root.querySelector('.qrbs__lead').textContent,
    buttons: [...root.querySelectorAll('.qrbs__drop .qrbs__actions .qrbs__button')].map((button) => button.textContent.trim()),
    modes: [...root.querySelectorAll('option')].map((mode) => mode.textContent),
    other: root.querySelector('.qrbs__controls label').textContent,
    report: root.querySelector('.qrbs__report summary').textContent,
    credit: root.querySelector('.qrbs__credit').textContent,
    links: [...root.querySelectorAll('.qrbs__credit a')].map((link) => link.getAttribute('href')),
  }));
  const pages = sitePages()[regionOf(locale)];
  const { say } = texts;
  // WordPress names a formal or informal variant in the tag too: de_DE_formal is de-DE-formal.
  check(locale.startsWith(seen.lang) || seen.lang.replaceAll('-', '_') === locale, `${locale} visitor: the page is in ${locale}`, seen.lang);
  check(seen.lead === say('Choose an image or take a photo of a QR code or a barcode. The image is read in your browser and is never uploaded.')
    && same(seen.buttons, [say('Choose an image'), say('Take a photo')]), `${locale} visitor: "${seen.buttons.join('", "')}"`, seen);
  check(same(seen.modes, ['Thorough, for difficult images', 'Fast, for clear images', 'Quickest, for very clear images'].map(say))
    && seen.other === say('Not the right result? Try another reading mode:') && seen.report === say('Full report (JSON)'),
  `${locale} visitor: the reading modes and the report`, seen);
  const lines = await page.locator('.qrbs').first().evaluate((scanner) => getComputedStyle(scanner).wordBreak);
  check(lines === breaksOf(locale), `${locale} visitor: where the lines break`, lines);
  check(seen.credit === creditOf(texts), `${locale} visitor: the credit line`, seen.credit);
  check(same([...seen.links].sort(), PAGES.map((key) => pages[key]).sort()), `${locale} visitor: its links open ${regionOf(locale)}`, seen.links);

  const read = async (path, state) => {
    const before = await scanner.locator('[data-qrbs="result"]').getAttribute('data-scan');
    await scanner.locator('[data-qrbs="file"]').setInputFiles(path);
    await page.waitForFunction(([scan, wanted]) => {
      const result = document.querySelector('[data-qrbs-root] [data-qrbs="result"]');
      return result.dataset.scan !== scan && result.dataset.state === wanted;
    }, [before, state], { timeout: 60000 });
    return scanner.locator('[data-qrbs="summary"]').textContent();
  };
  const many = await read(join(HERE, 'test', 'shelf-label.png'), 'result');
  check(many === texts.count(2), `${locale} visitor: "${many}"`, texts.count(2));
  const cards = await scanner.locator('.qrbs__detections').innerText();
  for (const text of ['Copy text', 'Open link', 'This link was not opened. Read the address before you open it.']) {
    check(cards.includes(say(text)), `${locale} visitor: "${say(text)}"`, cards);
  }
  check(cards.includes(`· ${say('Link')}`) && cards.includes(`· ${say('Text')}`), `${locale} visitor: the kinds of the codes`, cards);
  mkdirSync(out, { recursive: true });
  await page.screenshot({ path: join(out, `${wp}-${locale}-page.png`), fullPage: true, animations: 'disabled' });
  const sides = await scanner.evaluate((root) => {
    const style = (element) => { const { direction, textAlign } = getComputedStyle(element); return { direction, textAlign }; };
    return { scanner: style(root.querySelector('.qrbs__summary')).direction,
      address: style([...root.querySelectorAll('.qrbs__text')].find((element) => element.textContent.startsWith('https://'))) };
  });
  const right = /^(ar|he)/.test(locale);
  check(sides.scanner === (right ? 'rtl' : 'ltr') && sides.address.direction === 'ltr'
    && (right ? ['right'] : ['left', 'start']).includes(sides.address.textAlign),
  `${locale} visitor: the page reads from the ${right ? 'right' : 'left'}, an address from the left`, sides);
  const market = marketOf(locale);
  const five = await read(market.path, 'result');
  const listed = await scanner.locator('.qrbs__text').allTextContents();
  check(five === texts.count(market.codes.length) && same(listed.sort(), market.codes), `${locale} visitor: "${five}"`, listed);
  await page.screenshot({ path: join(out, `${wp}-${locale}-market.png`), fullPage: true, animations: 'disabled' });
  const one = await read(join(HERE, '..', '..', 'fixtures', 'clean', 'gen_v5_q.png'), 'result');
  check(one === texts.count(1), `${locale} visitor: "${one}"`, texts.count(1));
  const refused = await read(join(HERE, 'test', 'served.mjs'), 'error');
  check(refused === say('This file could not be read as a PNG, JPEG, WebP or GIF image. Choose another file.'),
    `${locale} visitor: a refused file`, refused);
  const elsewhere = requests.filter((address) => /^https?:/.test(address) && new URL(address).origin !== base);
  check(elsewhere.length === 0, `${locale} visitor: no request leaves the site`, elsewhere);
  await context.close();
}

async function editorTexts(admin) {
  const page = await admin.newPage();
  await page.goto(`${base}/wp-admin/post-new.php?post_type=page`);
  await page.waitForFunction((block) => window.wp?.blocks?.getBlockType(block) && wp.data.select('core/editor'), BLOCK,
    { timeout: 60000 });
  await page.evaluate((block) => {
    wp.data.dispatch('core/preferences')?.set('core/edit-post', 'welcomeGuide', false);
    const scanner = wp.blocks.createBlock(block, { showCredit: true });
    wp.data.dispatch('core/block-editor').insertBlocks(scanner);
    wp.data.dispatch('core/block-editor').selectBlock(scanner.clientId);
    wp.data.dispatch('core/edit-post')?.openGeneralSidebar?.('edit-post/block');
  }, BLOCK);
  const drawn = page.frameLocator('iframe[name="editor-canvas"]').locator('.qrbs');
  await drawn.locator('.qrbs__credit').waitFor({ timeout: 60000 });
  await page.locator('.block-editor-block-inspector select').first().waitFor({ timeout: 60000 });
  const settings = await page.locator('.block-editor-block-inspector').evaluate((panel) => panel.textContent);
  const type = await page.evaluate((block) => {
    const { title, description, keywords } = wp.blocks.getBlockType(block);
    return { title, description, keywords };
  }, BLOCK);
  return { page, type, settings, lead: await drawn.locator('.qrbs__lead').textContent(),
    buttons: await drawn.locator('.qrbs__button').allTextContents(), credit: await drawn.locator('.qrbs__credit').textContent(),
    lines: await drawn.evaluate((scanner) => getComputedStyle(scanner).wordBreak) };
}

async function adminChecks(admin, locale, texts) {
  const { say } = texts;
  const { page, type, settings, lead, buttons, credit, lines } = await editorTexts(admin);
  check(type.title === texts.title && type.description === texts.blockDescription && same(type.keywords, texts.keywords),
    `${locale} editor: the block is "${type.title}"`, type);
  check(lead === say('Choose an image or take a photo of a QR code or a barcode. The image is read in your browser and is never uploaded.')
    && same(buttons.map((text) => text.trim()), [say('Choose an image'), say('Take a photo')]) && credit === creditOf(texts),
  `${locale} editor: the block shows itself as on the page`, { lead, buttons, credit });
  check(lines === breaksOf(locale), `${locale} editor: where the lines break`, lines);
  for (const text of ['Scanner', 'Reading mode chosen first', 'Visitors can change it under the results.',
    'Show the full report', 'A section under the results, with the complete JSON report of the last scan.',
    'Show a credit line', 'A sentence about the open-source engine with links to QR Code AI. Off unless you turn it on.']) {
    check(settings.includes(say(text)), `${locale} editor: "${say(text)}"`, settings);
  }
  await page.screenshot({ path: join(out, `${wp}-${locale}-editor.png`) });
  await page.close();

  const screen = await admin.newPage();
  await screen.goto(`${base}/wp-admin/plugins.php`);
  const row = screen.locator(`tr[data-plugin="${SLUG}/${SLUG}.php"]`);
  const found = { text: await row.textContent(),
    links: await row.locator('.plugin-version-author-uri a').evaluateAll((all) => all.map((link) => link.getAttribute('href'))) };
  check(found.text.includes(texts.title) && found.text.includes(texts.pluginDescription),
    `${locale} plugins: the name and the description`, found.text);
  const pages = sitePages()[regionOf(locale)];
  check(found.links.includes(pages.home), `${locale} plugins: the author link opens ${pages.home}`, found.links);
  // WordPress replaces the plugin's own link by its details window once the directory knows it.
  check(found.links.every((link) => !link.startsWith('https://qrcode-ai.com') || Object.values(pages).includes(link)),
    `${locale} plugins: no link to another language`, found.links);
  await screen.close();
}

/** A file where WordPress keeps the translations of translate.wordpress.org, with two other words. */
async function priorityChecks(browser, admin, locale, url) {
  const folder = '/var/www/html/wp-content/languages/plugins';
  const directory = mkdtempSync(join(tmpdir(), 'qrbs-pack-'));
  const pack = `${SLUG}-${locale}`;
  writeFileSync(join(directory, `${pack}.l10n.php`),
    "<?php\nreturn array( 'messages' => array( 'Choose an image' => 'PACK IMAGE' ) );\n");
  // One name per script, from the path of the script in the plugin.
  const script = inSite('php', '-r', "echo md5( 'build/scanner/index.js' );");
  writeFileSync(join(directory, `${pack}-${script}.json`), JSON.stringify({
    locale_data: { messages: { '': { domain: 'messages', lang: locale }, 'Choose an image': ['PACK IMAGE'] } } }));
  const names = [`${pack}.l10n.php`, `${pack}-${script}.json`];
  inSite('mkdir', '-p', folder);
  for (const file of names) docker('cp', join(directory, file), `${site}:${folder}/${file}`);
  // The containers of the image check a changed PHP file every two seconds.
  await new Promise((done) => { setTimeout(done, 3000); });
  const visit = await browser.newPage();
  await visit.goto(url);
  const button = (await visit.locator('[data-qrbs-root] .qrbs__button').first().textContent()).trim();
  check(button === 'PACK IMAGE', `${locale} priority: a translation of the site comes first on the page`, button);
  await visit.close();
  const { page, buttons } = await editorTexts(admin);
  check(buttons[0].trim() === 'PACK IMAGE', `${locale} priority: and in the editor`, buttons);
  await page.close();
  docker('exec', site, 'rm', ...names.map((file) => `${folder}/${file}`));
  await new Promise((done) => { setTimeout(done, 3000); });
}

// ------------------------------------------------------------------ the run

let failed = false;
let browser = null;
try {
  await start();
  const url = cli('post', 'create', '--post_type=page', '--post_status=publish', '--post_title=Scanner', '--porcelain',
    `--post_content=<!-- wp:${BLOCK} {"showCredit":true,"showReport":true} /-->`);
  const page = `${base}/?page_id=${url}`;
  // Paint holding can stop a headless tab from drawing (test/playground.mjs says more).
  browser = await chromium.launch({ args: ['--disable-features=PaintHolding'] });
  const admin = await browser.newContext({ viewport: { width: 1440, height: 1000 } });
  admin.setDefaultTimeout(90000);
  // The sign-in form, sent as the browser would: its first answer sets the cookie WordPress tests.
  await admin.request.get(`${base}/wp-login.php`);
  const signedIn = await admin.request.post(`${base}/wp-login.php`, {
    form: { log: 'admin', pwd: 'password', testcookie: '1', redirect_to: `${base}/wp-admin/` } });
  check(signedIn.url() === `${base}/wp-admin/`, 'the administrator is signed in', signedIn.url());
  const running = cli('core', 'version');
  console.log(`WordPress ${running}, PHP ${php}, ${locales.join(', ')}`);
  for (const locale of locales) {
    if (locale !== 'en_US') cli('language', 'core', 'install', locale);
    cli('site', 'switch-language', locale);
    const texts = textsOf(locale);
    await visitorChecks(browser, locale, page, texts);
    await adminChecks(admin, locale, texts);
    if (locale !== 'en_US') await priorityChecks(browser, admin, locale, page);
  }
  let log = '';
  try { log = inSite('cat', LOG); } catch { log = ''; }
  const ours = log.split('\n').filter((line) => /qr-code-ai|qrcode_barcode/i.test(line));
  check(ours.length === 0, 'the debug log says nothing about the plugin', ours.slice(0, 5));
  if (args.includes('--plugin-check')) {
    cli('plugin', 'install', 'plugin-check', '--activate');
    const found = cli('plugin', 'check', SLUG, '--include-experimental', '--format=csv',
      '--require=/var/www/html/wp-content/plugins/plugin-check/cli.php');
    check(/Success/.test(found) || found === '', 'Plugin Check finds nothing', found);
  }
  console.log(`${checks} checks passed on WordPress ${running}`);
} catch (error) {
  failed = true;
  console.error(error.stderr ? `${error.message}\n${error.stderr}` : error.message);
} finally {
  await browser?.close();
  if (!args.includes('--keep')) {
    for (const argv of started.reverse()) {
      try { docker(...argv); } catch (error) { console.error(`left behind: docker ${argv.join(' ')}: ${error.message}`); }
    }
  } else {
    console.log(`kept: ${started.map((argv) => argv.at(-1)).join(' ')}`);
  }
}
process.exit(failed ? 1 : 0);
