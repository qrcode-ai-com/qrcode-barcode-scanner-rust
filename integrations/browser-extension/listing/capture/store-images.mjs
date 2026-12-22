// The store pictures, captured from the real build in Playwright's Chromium, on the scenes of
// docs/assets/scenes.
//
//   node listing/capture/store-images.mjs [--extension build/chrome] [--out listing/images]
//        [--scenes ../../docs/assets/scenes] [--fonts DIR] [--only 1,2,3,4,tiles]
//
// Run `npm run build` first. The script loads the unpacked extension, opens the sites of
// pages.mjs from a local server and writes, under OUT:
//   screenshot-1-scan-1280x800.png    a shop page beside the scanner tab, which read its parcel
//   screenshot-2-popup-1280x800.png   the toolbar popup over a concert page, dark
//   screenshot-3-menu-1280x800.png    the tab "Scan this image" opens, over a café's page
//   screenshot-4-report-1280x800.png  the full JSON report of a drink can, dark
//   promo-marquee-1400x560.png and promo-small-440x280.png, the promotional tiles
// Every extension page is a capture, and every code it shows is held to scenes.json. The sites
// are invented and their addresses end in .example: Chromium resolves them to the local server.
// The text is set in Geist and in the fonts of --fonts (a folder with a fonts.css) when they are
// there, and in the system font otherwise: look at the pictures after making them elsewhere.
//
// This script is outside scripts/, which the source package for Firefox holds: a new picture
// changes no pinned archive.
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { createServer } from 'node:https';
import { tmpdir } from 'node:os';
import { basename, extname, join, resolve } from 'node:path';
import { chromium } from 'playwright';
import { NAME } from '../../scripts/manifest.mjs';
import {
  HERE, ROOT, check, finished, option, readState, ready, same,
} from '../../test/page-contract.mjs';
import { BAR, SITES, WINDOW, desktop, marquee, smallTile } from './pages.mjs';

const extensionDir = resolve(option('--extension', join(HERE, 'build', 'chrome')));
const out = resolve(option('--out', join(HERE, 'listing', 'images')));
const scenes = resolve(option('--scenes', join(ROOT, 'docs', 'assets', 'scenes')));
const fonts = option('--fonts', '');
const only = option('--only', '1,2,3,4,tiles').split(',');
mkdirSync(out, { recursive: true });

const SCALE = 1.25;
const kit = JSON.parse(readFileSync(join(scenes, 'scenes.json'), 'utf8')).scenes;
const TYPES = { '.jpg': 'image/jpeg', '.png': 'image/png', '.webp': 'image/webp',
  '.css': 'text/css', '.woff2': 'font/woff2' };
const dataUrl = (bytes, type = 'image/png') => `data:${type};base64,${bytes.toString('base64')}`;
const logo = dataUrl(readFileSync(join(HERE, 'listing', 'assets', 'logo-300.png')));

function sceneOf(name) {
  const found = kit.find((scene) => scene.name === name);
  if (!found) throw new Error(`docs/assets/scenes has no scene ${name}`);
  return { ...found, path: join(scenes, found.image.file),
    codes: found.codes.map(({ symbology, text }) => [symbology, text]).sort() };
}

// ------------------------------------------------------------------ the sites, on this machine

const work = mkdtempSync(join(tmpdir(), 'qrscan-store-images-'));
execFileSync('openssl', ['req', '-x509', '-newkey', 'rsa:2048', '-nodes', '-days', '2',
  '-subj', '/CN=localhost', '-keyout', join(work, 'key.pem'), '-out', join(work, 'cert.pem')],
{ stdio: 'ignore' });
const server = createServer({
  key: readFileSync(join(work, 'key.pem')), cert: readFileSync(join(work, 'cert.pem')),
}, (request, response) => {
  const path = new URL(request.url, 'https://x').pathname;
  const site = Object.values(SITES).find(({ host }) => request.headers.host?.startsWith(host));
  const file = path.startsWith('/photos/') ? join(scenes, basename(path))
    : fonts && path.startsWith('/fonts/') ? join(resolve(fonts), basename(path)) : null;
  if (site && path === site.path) {
    response.writeHead(200, { 'content-type': 'text/html' });
    response.end(site.page(Boolean(fonts)));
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

const context = await chromium.launchPersistentContext('', {
  channel: 'chromium',
  headless: true,
  locale: 'en-US',
  viewport: WINDOW,
  deviceScaleFactor: SCALE,
  colorScheme: 'light',
  args: ['--lang=en-US', '--ignore-certificate-errors',
    `--disable-extensions-except=${extensionDir}`, `--load-extension=${extensionDir}`,
    `--host-resolver-rules=MAP *.example 127.0.0.1:${port}`],
});
context.setDefaultTimeout(180000);
let [worker] = context.serviceWorkers();
if (!worker) worker = await context.waitForEvent('serviceworker');
const base = `chrome-extension://${new URL(worker.url()).host}`;

// ------------------------------------------------------------------ captures

const png = async (page, options) => dataUrl(await page.screenshot(options));

/** The site around one scene, at the size of the window's page. */
async function site(name, width, height) {
  const { host, path } = SITES[name];
  const page = await context.newPage();
  await page.setViewportSize({ width, height });
  await page.goto(`https://${host}${path}`);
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

// The summary shows how long the scan took, and this machine may be busy: read the picture a few
// more times and keep the first quick one. Each number shown is that of a real scan.
async function calm(page, scene) {
  for (let turn = 0; turn < 8; turn += 1) {
    const seen = await readState(page);
    judge(seen, scene, `${scene.name}: the codes of scenes.json (${seen.summary.split(' · ').pop()})`);
    if (Number(/(\d+) ms$/.exec(seen.summary)?.[1]) < 1000) return;
    for (const profile of ['fast', 'full']) {
      const before = (await readState(page)).scan;
      await page.selectOption('#profile', profile);
      await finished(page, before);
    }
  }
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
  await finished(page, before);
  await calm(page, scene);
  return page;
}

async function save(html, name, width, height) {
  const page = await context.newPage();
  await page.setViewportSize({ width: width / SCALE, height: height / SCALE });
  await page.setContent(html);
  await page.evaluate(async () => {
    await document.fonts.ready;
    await Promise.all([...document.images].map((image) => image.decode()));
  });
  await page.screenshot({ path: join(out, name) });
  await page.close();
  console.log(`wrote ${join(out, name)}`);
}
const picture = (scene, name) => save(desktop({ logo, ...scene }), name, 1280, 800);
const HEIGHT = WINDOW.height - BAR;

// 1 · a shop page, and the scanner tab in a window beside it.
if (only.includes('1')) {
  const page = await scanner('parcel', { width: 440, height: HEIGHT });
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
  const { host, path } = SITES.cafe;
  const behind = await site('cafe', WINDOW.width, HEIGHT);
  const from = await context.newPage();
  await from.goto(`https://${host}${path}`);
  const opened = context.waitForEvent('page');
  await worker.evaluate(async ({ src, page }) => {
    const [tab] = (await chrome.tabs.query({})).sort((a, b) => b.id - a.id);
    await onMenuClicked({ menuItemId: 'scan-image', srcUrl: src, pageUrl: page }, tab);
  }, { src: `https://${host}/photos/${scene.image.file}`, page: `https://${host}${path}` });
  const page = await opened;
  await page.setViewportSize({ width: 424, height: 530 });
  await page.waitForFunction(() => Number(document.getElementById('report-json').dataset.scan) > 0);
  await calm(page, scene);
  check(await page.textContent('#source-title') === `Image · \u2068${host}\u2069`,
    'the menu tab names the site of the image');
  await picture({ windows: [
    { x: 0, y: 0, ...WINDOW, ...behind },
    { x: 576, y: 54, width: 424, height: 530 + BAR, front: true, icon: true, address: NAME,
      image: await png(page) },
  ] }, 'screenshot-3-menu-1280x800.png');
  await page.close();
  await from.close();
}

// 4 · the full report of one can, opened, in the dark theme.
if (only.includes('4')) {
  const page = await scanner('drink', { width: 500, height: HEIGHT, dark: true });
  await page.evaluate(() => {
    document.getElementById('report').open = true;
    const top = document.getElementById('summary').getBoundingClientRect().top + window.scrollY;
    window.scrollTo(0, top - 10);
  });
  await page.waitForTimeout(300);
  await picture({ windows: [
    { x: 0, y: 0, width: 500, height: WINDOW.height, image: await png(page), icon: true,
      dark: true, address: NAME },
    { x: 500, y: 0, width: 524, height: WINDOW.height, dark: true,
      ...await site('drink', 524, HEIGHT) },
  ] }, 'screenshot-4-report-1280x800.png');
  await page.close();
}

// The promotional tiles, with the two results of the parcel.
if (only.includes('tiles')) {
  const page = await scanner('parcel', { width: 332, height: HEIGHT });
  const results = [];
  for (const row of await page.locator('.detection').all()) results.push(await png(row));
  await page.close();
  const photo = dataUrl(readFileSync(sceneOf('parcel').path), 'image/jpeg');
  await save(marquee({ photo, results, logo, name: NAME }), 'promo-marquee-1400x560.png', 1400, 560);
  await save(smallTile({ photo, logo }), 'promo-small-440x280.png', 440, 280);
}

await context.close();
server.close();
rmSync(work, { recursive: true, force: true });
