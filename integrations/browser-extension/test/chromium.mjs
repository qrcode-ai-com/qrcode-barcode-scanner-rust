// A Chromium store package in Playwright's Chromium, driven as a user would drive it.
//
//   node test/chromium.mjs [--package ZIP | --extension build/chrome] [--out build/acceptance]
//                          [--channel chromium|chrome|msedge] [--language fr] [--headed]
//
// With --package, the store zip (the Chrome or the Edge one) is extracted into an empty folder and
// that folder is loaded, in a new profile: the test then runs the bytes a store receives.
// --channel chooses Playwright's Chromium (the default) or the installed Google Chrome or
// Microsoft Edge, which load the folder through the DevTools protocol. --language sets the
// language of the browser (default English); every text is compared with the package's catalog of
// that language, and the tool links with the pages of its region.
// It loads the extension, then checks:
//   install   the permissions it holds, no site granted, the "Scan this image" menu item
//   popup     the toolbar page: choose the mixed fixture, read it in fast, frame and full
//   language  the page, its direction and its tool links are those of the browser's language
//   links     a decoded link is shown as text with an explicit button, and is never opened
//   copy      the copy buttons copy the exact decoded texts
//   states    a QR code alone, then a Code 128 barcode alone; an image with no code empties the
//             previous result; a file that is not an image is an error and shows nothing
//   drop      the tab page: drop the image file, then paste it as a screenshot would be
//   menu      the background's "Scan this image" handler, called with the address of an image as
//             a click would: an image its site lets others read (then fast, frame and full), a
//             QR code alone, a Code 128 barcode alone, an image with no code, a data: image,
//             another site's image that needs that site's permission, a blob: image, and an
//             expired request
//   network   every request goes to the local test server or stays inside the extension
//   remove    the extension uninstalls itself and its pages are gone
// The popup and menu reports are written as fast.json, frame.json and full.json, with page.json,
// under OUT/popup and OUT/menu, for scripts/destination-acceptance.py and
// scripts/check-demo-page.py to judge. Exits 1 on the first failed check.
import { createHash } from 'node:crypto';
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { chromium } from 'playwright';
import { readZip } from '../scripts/bytes.mjs';
import { localesFor } from '../scripts/manifest.mjs';
import { regions, routes } from '../src/resources.js';
import {
  ENGINE, EXPECTED, HERE, check, checkCount, chosenProfile, finished, judge, option, pageFacts,
  readState, ready, same, threeProfiles,
} from './page-contract.mjs';
import { comfortChecks, linkChecks, panelChecks, pictureChecks } from './panel.mjs';
import { stagePictures } from './pictures.mjs';

const packageZip = option('--package', null);
const out = resolve(option('--out', join(HERE, 'build', 'acceptance')));

/** The store zip, extracted into an empty folder; readZip refuses an entry leaving it. */
function extract(zip) {
  const directory = mkdtempSync(join(tmpdir(), 'qrscan-extension-package-'));
  for (const [name, bytes] of readZip(readFileSync(zip))) {
    mkdirSync(dirname(join(directory, name)), { recursive: true });
    writeFileSync(join(directory, name), bytes);
  }
  return directory;
}
const extensionDir = packageZip ? extract(resolve(packageZip))
  : resolve(option('--extension', join(HERE, 'build', 'chrome')));
const packageSha256 = packageZip
  ? createHash('sha256').update(readFileSync(resolve(packageZip))).digest('hex') : null;
const headed = process.argv.includes('--headed');
// chromium (Playwright's build, the default), or an installed browser: chrome or msedge.
const channel = option('--channel', 'chromium');
const branded = channel !== 'chromium';
const language = option('--language', 'en-US');

// ------------------------------------------------------------------ inputs

const pictures = stagePictures(mkdtempSync(join(tmpdir(), 'qrscan-extension-')));
const fixture = pictures.mixed.path;
const fixtureBytes = readFileSync(fixture);
const base64 = fixtureBytes.toString('base64');

// One server reached by two names: 127.0.0.1 is the page's site, localhost is another site.
const served = [];
const server = createServer((request, response) => {
  served.push(`${request.method} ${request.headers.host.replace(/:\d+$/, '')}${request.url}`);
  if (request.url === '/page.html') {
    response.writeHead(200, { 'content-type': 'text/html' });
    response.end('<!doctype html><title>Codes</title><img src="/mixed.png" alt="Two codes">');
  } else if (/^\/(cors\/)?(mixed|qr|code128|blank)\.png$/.test(request.url)) {
    const headers = { 'content-type': 'image/png', 'cache-control': 'no-store' };
    if (request.url.startsWith('/cors/')) headers['access-control-allow-origin'] = '*';
    response.writeHead(200, headers);
    response.end(readFileSync(pictures[/(\w+)\.png$/.exec(request.url)[1]].path));
  } else {
    response.writeHead(404);
    response.end();
  }
});
await new Promise((done) => { server.listen(0, '127.0.0.1', done); });
const port = server.address().port;
const site = `http://127.0.0.1:${port}`;
const otherSite = `http://localhost:${port}`;

// ------------------------------------------------------------------ install

// Playwright's Chromium takes the extension on the command line. Branded Chrome and Edge ignore
// --load-extension; they load it through the DevTools protocol instead, which they allow only
// with --enable-unsafe-extension-debugging and over the pipe Playwright talks through.
const context = await chromium.launchPersistentContext('', {
  channel,
  headless: !headed,
  ignoreDefaultArgs: ['--disable-extensions'],
  // The browser's own language: an environment variable on Linux, an argument on Windows. macOS
  // gives the language of the system, so there --language must name that one.
  env: { ...process.env, LANGUAGE: language.replace('-', '_') },
  args: [`--lang=${language}`,
    ...(branded ? ['--enable-unsafe-extension-debugging']
      : [`--disable-extensions-except=${extensionDir}`, `--load-extension=${extensionDir}`])],
});
if (branded) {
  const session = await context.browser().newBrowserCDPSession();
  const loaded = await session.send('Extensions.loadUnpacked', { path: extensionDir });
  check(/^[a-p]{32}$/.test(loaded.id), `${channel} loads the extension through the DevTools `
    + 'protocol', loaded);
}
const outside = [];
await context.route(/.*/, (route) => {
  const url = new URL(route.request().url());
  const local = ['127.0.0.1', 'localhost'].includes(url.hostname) && url.port === String(port);
  if (local || ['chrome-extension:', 'data:', 'blob:'].includes(url.protocol)) {
    return route.continue();
  }
  outside.push(`${route.request().method()} ${route.request().url()}`);
  return route.abort();
});

let [worker] = context.serviceWorkers();
if (!worker) worker = await context.waitForEvent('serviceworker');
const extensionId = new URL(worker.url()).host;
const base = `chrome-extension://${extensionId}`;
const browserVersion = context.browser()?.version() ?? null;
check(/^[a-p]{32}$/.test(extensionId), 'the extension loads with its service worker', extensionId);

const manifest = await worker.evaluate(() => chrome.runtime.getManifest());
check(same(manifest.permissions, ['contextMenus', 'activeTab']) && !manifest.host_permissions,
  'it holds contextMenus and activeTab, and no host permission at install', manifest.permissions);
const uiLanguage = await worker.evaluate(() => chrome.i18n.getUILanguage());
check(uiLanguage.split('-')[0] === language.split('-')[0],
  `the browser runs in ${language}`, uiLanguage);
// Every text the page shows, from the catalog the browser chose.
const texts = await worker.evaluate((keys) => Object.fromEntries(keys.map((key) => [key,
  chrome.i18n.getMessage(key)])), Object.keys(JSON.parse(readFileSync(
  join(extensionDir, '_locales', 'en', 'messages.json'), 'utf8'))));
check(texts.uiLocale.split('_')[0] === language.split('-')[0]
  && Object.values(texts).every((text) => text !== ''),
'the browser reads the package\'s catalog of that language', texts.uiLocale);
check(manifest.name === texts.extensionName && manifest.description === texts.extensionDescription,
  `it is named ${texts.extensionName}`, manifest.name);
const isolated = (value) => `\u2068${value}\u2069`;
const granted = await worker.evaluate(() => chrome.permissions.getAll());
check(granted.origins.length === 0, 'no site is granted after install', granted.origins);
const menu = await worker.evaluate(async () => {
  for (let attempt = 0; attempt < 50; attempt += 1) {
    try {
      await chrome.contextMenus.update('scan-image', {});
      return true;
    } catch {
      await new Promise((done) => { setTimeout(done, 100); });
    }
  }
  return false;
});
check(menu, `the "${texts.scanMenu}" menu item exists`);

// ------------------------------------------------------------------ popup

const popup = await context.newPage();
await popup.setViewportSize({ width: 400, height: 640 });
// Count the addresses given to pictures: each one must be released.
await popup.addInitScript(() => {
  window.addresses = { made: 0, open: 0 };
  const { createObjectURL, revokeObjectURL } = URL;
  URL.createObjectURL = (blob) => {
    window.addresses.made += 1;
    window.addresses.open += 1;
    return createObjectURL.call(URL, blob);
  };
  URL.revokeObjectURL = (address) => {
    window.addresses.open -= 1;
    revokeObjectURL.call(URL, address);
  };
});
await popup.goto(`${base}/scanner.html?view=popup`);
let seen = await ready(popup);
check(seen.state === 'ready', 'the popup loads the scanner', seen.summary);
await threeProfiles(popup, 'popup', join(out, 'popup'),
  () => popup.setInputFiles('#file', fixture));
const facts = await pageFacts(popup, join(out, 'popup'),
  { name: 'chromium', version: browserVersion });
check(facts.package.engine_version === ENGINE && facts.package.version === ENGINE,
  'the page names the package and the engine it loaded', facts.package);
const shown = await popup.evaluate(() => ({
  lang: document.documentElement.lang,
  dir: document.documentElement.dir,
  title: document.querySelector('h1').textContent,
  choose: document.getElementById('choose').textContent,
  links: [...document.querySelectorAll('#resources a')].map((link) => link.href),
}));
const region = uiLanguage.includes('-') && Object.hasOwn(routes, uiLanguage)
  ? uiLanguage : regions[texts.uiLocale];
const regionPages = routes[region];
check(shown.lang === texts.uiLocale.replace('_', '-') && shown.dir === 'ltr'
  && shown.title === texts.extensionName && shown.choose === texts.choose,
'the page is written in that language', shown);
check(same([...shown.links].sort(), Object.values(regionPages).sort()),
  `the tool links are the ${Object.keys(regionPages).length} pages of ${region}`, shown.links);
mkdirSync(join(out, 'screenshots'), { recursive: true });
await popup.screenshot({ path: join(out, 'screenshots', 'popup-400.png'), fullPage: true });

const pagesBefore = context.pages().length;
const open = await popup.$$eval('.detection .open', (links) => links.map((link) => ({
  href: link.href, target: link.target, rel: link.rel })));
const button = { href: 'https://qrc-ai.com/76xMa', target: '_blank', rel: 'noopener noreferrer' };
check(same(open, [button]), 'the decoded link has one explicit open button', open);
check(context.pages().length === pagesBefore, 'no tab was opened for the decoded link');

// The clipboard is replaced by a recorder: the check is what the buttons hand to it.
await popup.evaluate(() => {
  window.copied = [];
  Object.defineProperty(navigator, 'clipboard', {
    configurable: true,
    value: { writeText: async (text) => { window.copied.push(text); } },
  });
});
const copyButtons = popup.locator('.detection .copy');
const confirmed = [];
for (let index = 0; index < await copyButtons.count(); index += 1) {
  const [label, { width }] = [await copyButtons.nth(index).textContent(),
    await copyButtons.nth(index).boundingBox()];
  await copyButtons.nth(index).click();
  await popup.waitForFunction(({ at, text }) => document.querySelectorAll('.detection .copy')[at]
    .textContent === text, { at: index, text: texts.copied });
  confirmed.push(Math.abs((await copyButtons.nth(index).boundingBox()).width - width) < 1
    || (await copyButtons.nth(index).boundingBox()).width > width);
  await popup.waitForFunction(({ at, text }) => document.querySelectorAll('.detection .copy')[at]
    .textContent === text, { at: index, text: label });
}
check(confirmed.length === 2 && confirmed.every(Boolean),
  `each copy is confirmed on its button ("${texts.copied}"), which never gets narrower`);
const copied = (await popup.evaluate(() => window.copied)).sort();
check(same(copied, EXPECTED.map((row) => row[1]).sort()), 'copy gives the exact decoded texts',
  copied);

for (const [name, what] of [['qr', 'a QR code alone'], ['code128', 'a Code 128 barcode alone']]) {
  seen = await readState(popup);
  await popup.setInputFiles('#file', pictures[name].path);
  seen = await finished(popup, seen.scan);
  check(seen.state === 'result' && same(seen.shown, pictures[name].codes),
    `a chosen file with ${what} gives that code and nothing else`, seen.shown);
}
await popup.setInputFiles('#file', pictures.blank.path);
seen = await finished(popup, seen.scan);
check(seen.state === 'empty' && seen.shown.length === 0 && seen.summary.startsWith(texts.empty),
  'an image without a code: empty, and the previous codes are gone', seen);
await popup.setInputFiles('#file', pictures.notImage.path);
seen = await finished(popup, seen.scan);
check(seen.state === 'error' && seen.shown.length === 0 && seen.json === '',
  'a file that is not an image: an error, nothing shown', seen.summary);
const after = await popup.evaluate(() => ({
  picture: document.getElementById('frame').hidden
    && !document.getElementById('preview').hasAttribute('src'),
  drop: !document.getElementById('drop').hidden, addresses: window.addresses }));
check(after.picture && after.drop, 'after an error the drop zone is back, and no picture', after);
check(after.addresses.made === 5 && after.addresses.open === 0,
  'the address of each picture shown was released', after.addresses);
// Chromium never answers a decode() whose picture was removed meanwhile. Here no answer comes at all.
const stuck = await popup.evaluate(() => {
  const { decode } = HTMLImageElement.prototype;
  HTMLImageElement.prototype.decode = () => new Promise(() => {});
  window.answerAgain = () => { HTMLImageElement.prototype.decode = decode; };
  return window.addresses.made;
});
await popup.setInputFiles('#file', pictures.notImage.path);
await finished(popup, seen.scan);
const unanswered = await popup.evaluate(() => {
  window.answerAgain();
  return window.addresses;
});
check(unanswered.made === stuck + 1 && unanswered.open === 0,
  'the address is released even when the browser never answers the decoding', unanswered);
await pictureChecks(popup, pictures);
await panelChecks(popup, { texts, pictures,
  codes: localesFor('chrome', Object.keys(regions)) });
await linkChecks(await context.newPage(), `${base}/scanner.html?view=popup`, pictures);

// ------------------------------------------------------------------ drop and paste

const tab = await context.newPage();
await tab.setViewportSize({ width: 1280, height: 800 });
await tab.goto(`${base}/scanner.html`);
await ready(tab);
for (const how of ['drop', 'paste']) {
  const before = (await readState(tab)).scan;
  await tab.evaluate(({ data, kind }) => {
    const bytes = Uint8Array.from(atob(data), (character) => character.charCodeAt(0));
    const transfer = new DataTransfer();
    transfer.items.add(new File([bytes], 'mixed-code128-qr.png', { type: 'image/png' }));
    const init = { bubbles: true, cancelable: true };
    if (kind === 'drop') {
      document.getElementById('drop').dispatchEvent(new DragEvent('drop', { ...init,
        dataTransfer: transfer }));
    } else {
      document.dispatchEvent(new ClipboardEvent('paste', { ...init, clipboardData: transfer }));
    }
  }, { data: base64, kind: how });
  judge(await finished(tab, before), how, await chosenProfile(tab));
}
await tab.screenshot({ path: join(out, 'screenshots', 'result-1280x800.png') });
await comfortChecks(tab, pictures);

// ------------------------------------------------------------------ the menu item

const pageTab = await context.newPage();
await pageTab.goto(`${site}/page.html`);
// Without the tabs permission a query cannot filter by address: the newest tab is this page.
const tabInfo = await worker.evaluate(async () => (await chrome.tabs.query({}))
  .sort((a, b) => b.id - a.id)[0]);
check(Number.isInteger(tabInfo?.id), 'the test page is a tab', tabInfo);

async function fromMenu(srcUrl) {
  const opened = context.waitForEvent('page');
  const id = await worker.evaluate(({ src, page, clicked }) => onMenuClicked(
    { menuItemId: 'scan-image', srcUrl: src, pageUrl: page }, clicked),
  { src: srcUrl, page: `${site}/page.html`, clicked: tabInfo });
  const page = await opened;
  // Branded Chrome announces the tab before its first address commits.
  await page.waitForURL((url) => url.href !== 'about:blank' && url.href !== '',
    { waitUntil: 'domcontentloaded', timeout: 15000 }).catch(() => {});
  check(page.url() === `${base}/scanner.html?request=${encodeURIComponent(id)}`,
    `the menu item opens the scanner page for ${srcUrl.slice(0, 32)}...`, page.url());
  return page;
}

const firstScan = (page) => page.waitForFunction(
  () => Number(document.getElementById('report-json').dataset.scan) > 0, undefined,
  { timeout: 120000 });

const corsPage = await fromMenu(`${otherSite}/cors/mixed.png`);
await firstScan(corsPage);
seen = await readState(corsPage);
check(seen.state === 'result' && same(seen.shown, EXPECTED),
  'menu: an image its site lets others read is scanned', seen.summary);
const from = await corsPage.evaluate(() => ({
  site: document.getElementById('image-name').textContent,
  address: document.getElementById('image-name').title,
  box: document.getElementById('source').hidden }));
check(from.site === isolated('localhost') && from.address === `${otherSite}/cors/mixed.png`
  && from.box, 'menu: the page names the site the image came from, beside the image', from);
await threeProfiles(corsPage, 'menu', join(out, 'menu'));
await pageFacts(corsPage, join(out, 'menu'), { name: 'chromium', version: browserVersion });

for (const [name, what] of [['qr', 'a QR code alone'], ['code128', 'a Code 128 barcode alone'],
  ['blank', 'no code']]) {
  const page = await fromMenu(`${otherSite}/cors/${name}.png`);
  await firstScan(page);
  seen = await readState(page);
  check(seen.state === (name === 'blank' ? 'empty' : 'result')
    && same(seen.shown, pictures[name].codes),
  `menu: an image of a page with ${what} gives that and nothing else`, seen);
  await page.close();
}

const dataPage = await fromMenu(`data:image/png;base64,${base64}`);
await firstScan(dataPage);
seen = await readState(dataPage);
check(seen.state === 'result' && same(seen.shown, EXPECTED), 'menu: a data: image is scanned',
  seen.shown);

const closedPage = await fromMenu(`${otherSite}/mixed.png`);
const says = (page, text) => page.waitForFunction((expected) => document
  .getElementById('source-message').textContent === expected, text, { timeout: 60000 });
await says(closedPage, texts.permission);
const asked = await closedPage.evaluate(() => ({
  hidden: document.getElementById('allow-site').hidden,
  button: document.getElementById('allow-site').textContent,
  message: document.getElementById('source-message').textContent,
  scan: document.getElementById('result').dataset.scan,
}));
check(!asked.hidden && asked.button === `${texts.allow} \u00B7 ${isolated('localhost')}`
  && asked.scan === '0',
'menu: another site\'s closed image asks for that one site and scans nothing', asked);

const blobPage = await fromMenu(`blob:${site}/0d6c9a4e-0000-4000-8000-000000000000`);
await says(blobPage, texts.readError);
check(true, 'menu: a blob: image says it must be saved first');

const expired = await context.newPage();
await expired.goto(`${base}/scanner.html?request=unknown`);
await says(expired, texts.expired);
check(true, 'an unknown or expired menu request says so');

// ------------------------------------------------------------------ network and removal

check(outside.length === 0, 'no request went beyond the local test server', outside);
const allowed = new Set(['GET 127.0.0.1/page.html', 'GET 127.0.0.1/mixed.png',
  'GET localhost/cors/mixed.png', 'GET localhost/cors/qr.png', 'GET localhost/cors/code128.png',
  'GET localhost/cors/blank.png', 'GET localhost/mixed.png']);
check(served.every((line) => allowed.has(line)),
  'the only requests to a site are GETs of the page and of the clicked images', served);

const last = await context.newPage();
await last.goto(`${base}/scanner.html`);
// The uninstall closes the page that asked for it, sometimes before the call returns.
await last.evaluate(() => chrome.management.uninstallSelf({ showConfirmDialog: false }))
  .catch(() => {});
await new Promise((done) => { setTimeout(done, 1500); });
let gone;
const probe = await context.newPage();
try {
  const response = await probe.goto(`${base}/scanner.html`, { timeout: 10000 });
  gone = response === null || !response.ok();
} catch {
  gone = true;
}
check(gone && context.serviceWorkers().every((sw) => !sw.url().startsWith(base)),
  'after uninstallSelf the extension pages and worker are gone');

await context.close();
server.close();
writeFileSync(join(out, 'chromium-run.json'), `${JSON.stringify({
  checks: checkCount(), extension: extensionDir, fixture, browser: `${channel} ${browserVersion}`,
  language: uiLanguage,
  package: packageZip ? { path: resolve(packageZip), sha256: packageSha256 } : null, served,
}, null, 2)}\n`);
console.log(`${checkCount()} checks passed`);
