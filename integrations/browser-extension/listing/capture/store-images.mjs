// The store pictures, captured from the real build in Playwright's Chromium, on the scenes of
// docs/assets/scenes or of another folder with a scenes.json of the same shape.
//
//   node listing/capture/store-images.mjs [--extension build/chrome] [--out listing/images]
//        [--scenes ../../docs/assets/scenes] [--fonts DIR] [--only 1,2,3,4,tiles]
//        [--language en_US] [--sites en]
//
// Run `npm run build` first. The script loads the unpacked extension, opens the sites of
// pages.mjs, in the words of sites.json, from a local server and writes, under OUT:
//   screenshot-1-scan-1280x800.png    a shop page beside the scanner tab, which read its parcel
//   screenshot-2-popup-1280x800.png   the toolbar popup over a concert page, dark
//   screenshot-3-menu-1280x800.png    the tab "Scan this image" opens, over a café's page
//   screenshot-4-report-1280x800.png  a wide tab with the five codes of a market stall, dark
//   promo-marquee-1400x560.png and promo-small-440x280.png, the promotional tiles
// --language takes a folder of the package's _locales: the browser runs in that language, so the
// extension and its name are the translated ones, the tiles carry the name of the extension with a
// line of tiles.json, and the sites around it take the entry of that language in sites.json, or the
// English one. The labels in the photographs are in the language of the scenes: give --scenes a
// folder made for it. --sites takes another entry of sites.json: fr_CA around the French extension.
// Chromium never opens a few languages of Firefox, Icelandic among them: the catalog of src then
// stands in for the English one, in a copy of the extension, and shows what Firefox shows.
// Chromium has no interface of its own for en and en_AU: they have the words of
// en_US and en_GB, and take their pictures.
//
// Every extension page is a capture, and every code it shows is held to scenes.json. The sites
// are invented and their addresses end in .example: Chromium resolves them to the local server.
// The text is set in Geist and in the fonts of --fonts (a folder with a fonts.css) when they are
// there, and in the system font otherwise: look at the pictures after making them elsewhere.
//
// This script is outside scripts/, which the source package for Firefox holds: a new picture
// changes no pinned archive.
import { execFileSync } from 'node:child_process';
import {
  cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync,
} from 'node:fs';
import { createServer } from 'node:https';
import { tmpdir } from 'node:os';
import { basename, extname, join, resolve } from 'node:path';
import { chromium } from 'playwright';
import {
  HERE, ROOT, check, finished, option, readState, ready, same,
} from '../../test/page-contract.mjs';
import { BAR, SITES, WINDOW, desktop, freeSide, marquee, smallTile } from './pages.mjs';

const packaged = resolve(option('--extension', join(HERE, 'build', 'chrome')));
const out = resolve(option('--out', join(HERE, 'listing', 'images')));
const scenes = resolve(option('--scenes', join(ROOT, 'docs', 'assets', 'scenes')));
const fonts = option('--fonts', '');
const only = option('--only', '1,2,3,4,tiles').split(',');
const code = option('--language', 'en_US');
const work = mkdtempSync(join(tmpdir(), 'qrscan-store-images-'));
const opened = existsSync(join(packaged, '_locales', code));
let extensionDir = packaged;
if (!opened) {
  extensionDir = join(work, 'extension');
  cpSync(packaged, extensionDir, { recursive: true });
  for (const english of ['en', 'en_US']) {
    cpSync(join(HERE, 'src', '_locales', code), join(extensionDir, '_locales', english),
      { recursive: true });
  }
}
// The folders no and nb hold the same words, and the browser's name for Norwegian is nb.
const running = code === 'no' ? 'nb' : code;
const language = opened ? running.replace('_', '-') : 'en-US';
const texts = Object.fromEntries(Object.entries(JSON.parse(readFileSync(
  join(HERE, 'src', '_locales', code, 'messages.json'), 'utf8')))
  .map(([key, { message }]) => [key, message]));
const NAME = texts.extensionName;
const tiles = JSON.parse(readFileSync(join(HERE, 'listing', 'capture', 'tiles.json'), 'utf8'));
const line = tiles.lines[code];
const title = tiles.breaks[code] ?? NAME;
// The sites stay in one language, words, lang and dir together: English until theirs is written.
const sites = JSON.parse(readFileSync(join(HERE, 'listing', 'capture', 'sites.json'), 'utf8'));
const wanted = option('--sites', code);
const spoken = Object.hasOwn(sites, wanted) ? wanted : 'en';
const direction = (one) => (['ar', 'fa', 'he'].includes(one) ? 'rtl' : 'ltr');
const whole = title.replaceAll('|', '').replaceAll('_', ' ');
check([' ', ''].some((space) => whole.replaceAll('\n', space) === NAME),
  `the tiles name the extension "${NAME}"`);
const words = { language, dir: direction(code) };
mkdirSync(out, { recursive: true });

const SCALE = 1.25;
const kit = JSON.parse(readFileSync(join(scenes, 'scenes.json'), 'utf8')).scenes;
const TYPES = { '.jpg': 'image/jpeg', '.png': 'image/png', '.webp': 'image/webp',
  '.css': 'text/css', '.woff2': 'font/woff2' };
const dataUrl = (bytes, type = 'image/png') => `data:${type};base64,${bytes.toString('base64')}`;
const logo = dataUrl(readFileSync(join(HERE, 'listing', 'assets', 'logo-300.png')));

function sceneOf(name) {
  const found = kit.find((scene) => scene.name === name);
  if (!found) throw new Error(`${scenes} has no scene ${name}`);
  return { ...found, path: join(scenes, found.image.file),
    codes: found.codes.map(({ symbology, text }) => [symbology, text]).sort() };
}

/** Where the QR code of a scene ends, as a part of the width of the photograph. */
function rightOf(name) {
  const { codes, image } = kit.find((scene) => scene.name === name);
  const { points } = codes.find((one) => one.symbology === 'qr_code').geometry;
  return Math.max(...points.map(({ x }) => x)) / image.width;
}

// ------------------------------------------------------------------ the sites, on this machine

/** The address of a site, as its language writes it, and its page. */
function siteOf(name) {
  const { host, path } = sites[spoken][name];
  return { host, path, url: `https://${host}${path}`, page: () => SITES[name]({
    words: sites[spoken][name], photo: `/photos/${encodeURIComponent(basename(sceneOf(name).path))}`,
    fonts: Boolean(fonts), lang: spoken.replace('_', '-'), dir: direction(spoken),
    right: rightOf(name) }) };
}

execFileSync('openssl', ['req', '-x509', '-newkey', 'rsa:2048', '-nodes', '-days', '2',
  '-subj', '/CN=localhost', '-keyout', join(work, 'key.pem'), '-out', join(work, 'cert.pem')],
{ stdio: 'ignore' });
const server = createServer({
  key: readFileSync(join(work, 'key.pem')), cert: readFileSync(join(work, 'cert.pem')),
}, (request, response) => {
  const path = decodeURIComponent(new URL(request.url, 'https://x').pathname);
  const site = Object.keys(SITES).map(siteOf)
    .find(({ host }) => request.headers.host?.startsWith(host));
  const file = path.startsWith('/photos/') ? join(scenes, basename(path))
    : fonts && path.startsWith('/fonts/') ? join(resolve(fonts), basename(path)) : null;
  if (site && path === site.path) {
    response.writeHead(200, { 'content-type': 'text/html' });
    response.end(site.page());
  } else if (file && existsSync(file)) {
    response.writeHead(200, { 'content-type': TYPES[extname(file)] ?? 'application/octet-stream',
      'access-control-allow-origin': '*' });
    response.end(readFileSync(file));
  } else {
    response.writeHead(404);
    response.end();
  }
});
await new Promise((done) => { server.listen(0, '127.0.0.1', done); });
const { port } = server.address();

// The browser's own language: an environment variable on Linux, an argument on Windows. A macOS
// application reads its languages from "-AppleLanguages (fr)". Playwright refuses the value, which
// does not look like an option, and Chromium takes it for the page to open: a launcher adds it in
// place of the blank page. Every address but the invented ones leads nowhere.
let browserFile = { channel: 'chromium' };
if (process.platform === 'darwin') {
  const launcher = join(work, 'chromium.sh');
  writeFileSync(launcher, `#!/bin/sh
for a; do shift; [ "$a" = about:blank ] || set -- "$@" "$a"; done
exec "${chromium.executablePath()}" "$@" -AppleLanguages '(${language})'
`, { mode: 0o755 });
  browserFile = { executablePath: launcher };
}
const context = await chromium.launchPersistentContext('', {
  ...browserFile,
  headless: true,
  env: { ...process.env, LANGUAGE: opened ? running : 'en_US' },
  viewport: WINDOW,
  deviceScaleFactor: SCALE,
  colorScheme: 'light',
  args: [`--lang=${language}`, '--ignore-certificate-errors',
    `--disable-extensions-except=${extensionDir}`, `--load-extension=${extensionDir}`,
    `--host-resolver-rules=MAP *.example 127.0.0.1:${port}, MAP * ~NOTFOUND`],
});
context.setDefaultTimeout(180000);
let [worker] = context.serviceWorkers();
if (!worker) worker = await context.waitForEvent('serviceworker');
const base = `chrome-extension://${new URL(worker.url()).host}`;
const seen = await worker.evaluate(() => chrome.i18n.getMessage('uiLocale'));
check(seen === running,
  `the extension runs in ${running}, not ${seen}`);

// ------------------------------------------------------------------ captures

const png = async (page, options) => dataUrl(await page.screenshot(options));

/** The site around one scene, at the size of the window's page. */
async function site(name, width, height) {
  const { host, path, url } = siteOf(name);
  const page = await context.newPage();
  await page.setViewportSize({ width, height });
  await page.goto(url);
  await page.evaluate(async () => {
    await document.fonts.ready;
    await Promise.all([...document.images].map((image) => image.decode()));
  });
  const image = await png(page);
  await page.close();
  return { image, address: `${host}${path}` };
}

/** Holds a finished scan to the codes scenes.json gives for the scene. */
function judge(seen, scene, what) {
  check(seen.state === 'result' && same(seen.shown, scene.codes), what, seen.shown);
}

/** Wait for the outlines, and for the short fades of a new result. */
async function drawn(page) {
  await page.waitForFunction(() => document.querySelector('#outlines g'));
  await page.evaluate(() => Promise.all(document.getAnimations().map((one) => one.finished)));
}

/** The scanner page after reading the scene's file. */
async function scanner(name, { width, height, view = '', dark = false }) {
  const scene = sceneOf(name);
  const page = await context.newPage();
  await page.emulateMedia({ colorScheme: dark ? 'dark' : 'light' });
  await page.setViewportSize({ width, height });
  await page.goto(`${base}/scanner.html${view}`);
  await ready(page);
  const before = (await readState(page)).scan;
  await page.setInputFiles('#file', scene.path);
  judge(await finished(page, before), scene, `${scene.name}: the codes of scenes.json`);
  await drawn(page);
  return page;
}

/** Lower the zoom, as a browser's own does, until the window's edge cuts no line in two. */
async function settle(page, height) {
  for (let zoom = 100; zoom >= 80; zoom -= 1) {
    // A folded section keeps the boxes of its lines: only the lines that show count.
    const cut = await page.evaluate(({ value, edge }) => {
      document.documentElement.style.zoom = value;
      dispatchEvent(new Event('resize'));
      return [...document.querySelectorAll('footer p, summary, nav div')]
        .filter((row) => row.checkVisibility()).map((row) => row.getBoundingClientRect())
        .some((box) => box.top < edge && box.bottom > edge - 4);
    }, { value: zoom / 100, edge: height });
    if (!cut) return;
  }
  throw new Error('no zoom from 80 % shows whole lines');
}

async function save(html, name, width, height) {
  const page = await context.newPage();
  await page.setViewportSize({ width: width / SCALE, height: height / SCALE });
  // From an address of the local server, so that the page may use the fonts it serves.
  if (fonts) await page.goto('https://window.example/fonts/fonts.css');
  await page.setContent(html);
  await page.evaluate(async () => {
    await document.fonts.ready;
    await Promise.all([...document.images].map((image) => image.decode()));
    // The longest names in the largest letters that hold in their column, on four lines at most.
    for (const title of document.querySelectorAll('[data-fit]')) {
      const column = title.parentElement;
      const holds = () => {
        const edge = column.getBoundingClientRect().bottom
          - parseFloat(getComputedStyle(column).paddingBottom);
        const lines = title.offsetHeight / parseFloat(getComputedStyle(title).lineHeight);
        return title.scrollWidth <= title.clientWidth && lines < 4.5
          && column.lastElementChild.getBoundingClientRect().bottom <= edge + 0.5;
      };
      let size = parseFloat(title.style.fontSize);
      while (!holds()) {
        size -= 0.5;
        if (size < 12) throw new Error(`"${title.textContent}" does not fit`);
        title.style.fontSize = `${size}px`;
      }
    }
  });
  await page.screenshot({ path: join(out, name) });
  await page.close();
  console.log(`wrote ${join(out, name)}`);
}
const picture = (scene, name) => save(desktop({ logo, fonts, lang: language, ...scene }), name,
  1280, 800);
const HEIGHT = WINDOW.height - BAR;

// 1 · a shop page, and the scanner tab in a window beside it.
if (only.includes('1')) {
  const page = await scanner('parcel', { width: 440, height: HEIGHT });
  await settle(page, HEIGHT);
  await picture({ windows: [
    { x: 0, y: 0, width: 584, height: WINDOW.height, ...await site('parcel', 584, HEIGHT) },
    { x: 584, y: 0, width: 440, height: WINDOW.height, image: await png(page), icon: true,
      address: NAME },
  ] }, 'screenshot-1-scan-1280x800.png');
  await page.close();
}

// 2 · the toolbar popup over a concert page, at the height a browser gives it: 600 px at most.
if (only.includes('2')) {
  const page = await scanner('concert', { width: 400, height: 580, view: '?view=popup', dark: true });
  const height = Math.min(592, await page.evaluate(() => Math.ceil(
    document.querySelector('main').getBoundingClientRect().height)));
  await page.setViewportSize({ width: 400, height });
  await picture({
    windows: [{ x: 0, y: 0, ...WINDOW, dark: true, active: true,
      ...await site('concert', WINDOW.width, HEIGHT) }],
    popup: { x: 604, height, image: await png(page) },
  }, 'screenshot-2-popup-1280x800.png');
  await page.close();
}

// 3 · "Scan this image" on a café's page: the background handler, called as a click calls it,
// and the tab it opens, moved to a window of its own.
if (only.includes('3')) {
  const scene = sceneOf('cafe');
  const { host, url } = siteOf('cafe');
  const behind = await site('cafe', WINDOW.width, HEIGHT);
  const from = await context.newPage();
  await from.goto(url);
  const opened = context.waitForEvent('page');
  await worker.evaluate(async ({ src, page }) => {
    const [tab] = (await chrome.tabs.query({})).sort((a, b) => b.id - a.id);
    await onMenuClicked({ menuItemId: 'scan-image', srcUrl: src, pageUrl: page }, tab);
  }, { src: new URL(`/photos/${encodeURIComponent(scene.image.file)}`, url).href, page: url });
  const page = await opened;
  await page.setViewportSize({ width: 424, height: 530 });
  await page.waitForFunction(() => Number(document.getElementById('report-json').dataset.scan) > 0);
  judge(await readState(page), scene, `${scene.name}: the codes of scenes.json`);
  await drawn(page);
  // The tab opened at the size of the browser; at this width its links wait for a click.
  // A language that takes more lines is shown a little smaller, whole above the edge.
  const height = await page.evaluate((most) => {
    document.getElementById('about').open = false;
    const main = document.querySelector('main');
    for (let zoom = 100; ; zoom -= 1) {
      document.documentElement.style.zoom = zoom / 100;
      dispatchEvent(new Event('resize'));
      const tall = Math.ceil(main.getBoundingClientRect().height);
      if (tall <= most) return tall;
      if (zoom === 80) throw new Error('no zoom from 80 % shows the whole panel');
    }
  }, WINDOW.height - 54 - BAR - 20);
  await page.setViewportSize({ width: 424, height });
  check(await page.textContent('#image-name') === `\u2068${host}\u2069`,
    'the menu tab names the site of the image');
  await picture({ windows: [
    { x: 0, y: 0, ...WINDOW, ...behind },
    { x: freeSide(rightOf('cafe')) === 'left' ? 24 : 576, y: 54, width: 424, height: height + BAR,
      front: true, icon: true, address: NAME,
      image: await png(page) },
  ] }, 'screenshot-3-menu-1280x800.png');
  await page.close();
  await from.close();
}

// 4 · five formats in one photo, in a tab of the whole window, dark, its links folded.
if (only.includes('4')) {
  const page = await scanner('market', { width: WINDOW.width, height: HEIGHT, dark: true });
  await page.evaluate(() => { document.getElementById('about').open = false; });
  await settle(page, HEIGHT);
  await picture({ windows: [{ x: 0, y: 0, ...WINDOW, image: await png(page), icon: true,
    dark: true, address: NAME }] }, 'screenshot-4-report-1280x800.png');
  await page.close();
}

// The promotional tiles, with the two results of the parcel.
if (only.includes('tiles')) {
  const page = await scanner('parcel', { width: 332, height: HEIGHT });
  const results = [];
  for (const row of await page.locator('.detection').all()) results.push(await png(row));
  await page.close();
  const photo = dataUrl(readFileSync(sceneOf('parcel').path), 'image/jpeg');
  const corners = kit.find((scene) => scene.name === 'parcel').codes
    .find((one) => one.symbology === 'qr_code').geometry.points;
  await save(marquee({ photo, corners, results, logo, fonts, name: line ? 'QR Code AI' : NAME, words: { ...words,
    title: line ? title : 'Scan QR codes and barcodes in images', line } }),
  'promo-marquee-1400x560.png', 1400, 560);
  await save(smallTile({ photo, corners, logo, fonts, words: { ...words,
    title: line ? title : 'Scan QR codes and barcodes' } }), 'promo-small-440x280.png', 440, 280);
}

await context.close();
server.close();
rmSync(work, { recursive: true, force: true });
