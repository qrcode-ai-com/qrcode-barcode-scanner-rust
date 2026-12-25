// Checks of the CodePen demo beyond the page contract, in a real browser:
//
//   node pen.mjs URL FIXTURE NOT_AN_IMAGE OUT_DIR [--channel NAME] [--scenes DIR]
//
// First the checks this page shares with the Vite example, listed in examples/test/page-checks.mjs.
// Then what is particular to a Pen:
//   1. Every request outside URL is a pinned address: the package at its version, the pictures in
//      one dated folder. The module, its loader and the engine's version are the published ones.
//   2. A page that cannot start a worker scans on the page instead.
//   3. A module whose bytes are not the pinned ones is refused: nothing is scanned.
//   4. A file chosen while the scanner still loads waits for it, then is scanned: no error between,
//      and the first picture does not take its place.
// It writes screenshot.png, the picture of the README, and screenshot-dark.png to OUT_DIR. With
// --scenes, the pictures come from this checkout in place of the site: they are checked before the
// site serves them. That folder holds scenes.json, which says what each one gives. Run it from a project that installed Playwright.
import { mkdir, readFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { clipboard, codesOf, lastScan, PARCEL, scanCount, sharedChecks } from '../../test/page-checks.mjs';

const args = process.argv.slice(2);
const option = (name) => {
  const at = args.indexOf(name);
  return at >= 0 ? args.splice(at, 2)[1] : undefined;
};
const channel = option('--channel');
const local = option('--scenes');
const [url, fixture, notImage, out] = args;
if (!url || !fixture || !notImage || !out) {
  console.error('usage: node pen.mjs URL FIXTURE NOT_AN_IMAGE OUT_DIR [--channel NAME] [--scenes DIR]');
  process.exit(2);
}
const { chromium } = createRequire(join(process.cwd(), 'package.json'))('playwright');
// The folder the site publishes: the pictures of --scenes, and the one without a code.
const SITE_PICTURES = resolve(dirname(fileURLToPath(import.meta.url)), '../../web-vite/public/scenes');
const scenes = local ?? resolve(dirname(fileURLToPath(import.meta.url)), '../../../docs/assets/scenes');

const PACKAGE = 'https://cdn.jsdelivr.net/npm/@qrcode-ai-com/qrcode-barcode-scanner-wasm@0.14.2/';
const PICTURE = /^https:\/\/qrcode-ai-com\.github\.io\/qrcode-barcode-scanner-rust\/scenes\/\d{4}-\d{2}-\d{2}\/[a-z]+(-thumb\.webp|\.jpg)$/;
const WASM = `${PACKAGE}qrcode-barcode-scanner_bg.wasm`;
const WASM_SHA256 = 'a800100abfe4fc52dae1a23d2a5c461001ef5491ca187bedbd13ea02fd46937a';
const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'}  ${what}`);
  if (!ok) failures.push(what);
};
const prepare = async (context) => {
  if (!local) return;
  await context.route(PICTURE, async (route) => {
    const [folder, name] = route.request().url().split('/').slice(-2);
    await route.fulfill({ body: await readFile(join(SITE_PICTURES, folder, name)), contentType: name.endsWith('.jpg') ? 'image/jpeg' : 'image/webp',
      headers: { 'access-control-allow-origin': '*' } });
  });
};

const browser = await chromium.launch({ channel });
async function opened({ init, route, device } = {}) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, ...device });
  const requests = [];
  context.on('request', (request) => requests.push(request.url()));
  if (init) await context.addInitScript(init);
  await prepare(context);
  if (route) await context.route(route.pattern, route.handler);
  const page = await context.newPage();
  await page.goto(url, { waitUntil: 'domcontentloaded' });
  return { context, page, requests };
}
const text = (page, id) => page.textContent(`#${id}`);

try {
  await mkdir(out, { recursive: true });
  await sharedChecks({ browser, url, fixture, notImage, scenes, check, prepare });

  // 1. The addresses and the published module, then the pictures of the README.
  for (const colorScheme of ['light', 'dark']) {
    const { context, page, requests } = await opened({ init: clipboard(), device: { colorScheme, deviceScaleFactor: 2 } });
    const read = await lastScan(page, 0);
    if (colorScheme === 'light') {
      await page.waitForFunction(() => document.getElementById('package-version').textContent !== 'reading');
      const outside = [...new Set(requests)].filter((address) => !/^(blob|data):/.test(address) && !address.startsWith(new URL(url).origin));
      const others = outside.filter((address) => !address.startsWith(PACKAGE) && !PICTURE.test(address));
      check(others.length === 0 && outside.includes(WASM) && outside.includes(`${PACKAGE}auto.js`), `requests outside the page: ${outside.length}, all of them pinned (${others.join(' ') || 'no other'})`);
      const facts = await Promise.all(['package-name', 'package-version', 'wasm-sha256', 'engine-version', 'runtime'].map((id) => text(page, id)));
      check(JSON.stringify(facts) === JSON.stringify(['@qrcode-ai-com/qrcode-barcode-scanner-wasm', '0.14.2', WASM_SHA256, '0.14.2', 'a module worker']), `what runs here: ${facts.join(' ')}`);
    }
    check(read.state === 'result', `the ${colorScheme} picture of the README: ${read.summary}`);
    await page.waitForFunction(() => [...document.images].every((image) => image.complete));
    await page.waitForTimeout(1200);
    await page.screenshot({ path: join(out, colorScheme === 'light' ? 'screenshot.png' : 'screenshot-dark.png'), animations: 'disabled' });
    await context.close();
  }

  // 2. No worker: the same scan on the page.
  {
    const { context, page } = await opened({ init: () => { window.Worker = function Worker() { throw new Error('workers are refused here'); }; } });
    const read = await lastScan(page, 0);
    check(read.state === 'result' && JSON.stringify(codesOf(read.report)) === JSON.stringify(PARCEL) && await text(page, 'runtime') === 'the page (no worker)',
      `without a worker, in ${await text(page, 'runtime')}: ${read.summary}`);
    await context.close();
  }

  // 3. A module that is not the pinned one: its header, then other bytes, served as the CDN does.
  {
    const { context, page } = await opened({ route: { pattern: WASM, handler: (route) => route.fulfill({ contentType: 'application/wasm',
      headers: { 'access-control-allow-origin': '*' }, body: Buffer.concat([Buffer.from([0, 97, 115, 109, 1, 0, 0, 0]), Buffer.alloc(1024)]) }) } });
    await page.waitForFunction(() => document.getElementById('result').dataset.state === 'error', null, { timeout: 120000 });
    const summary = await text(page, 'summary');
    await page.click('[data-picture] >> nth=1');
    const pressed = await page.evaluate(() => [document.getElementById('result').dataset.state, document.getElementById('result').dataset.error, document.getElementById('detections').childElementCount]);
    check(summary.includes('not the pinned one') && await text(page, 'engine-version') === 'not loaded' && JSON.stringify(pressed) === '["error","loading",0]',
      `a changed module is refused before it runs: ${summary}`);
    await context.close();
  }

  // 4. A file chosen before the scanner has loaded.
  {
    let release;
    const held = new Promise((done) => { release = done; });
    const { context, page } = await opened({ route: { pattern: WASM, handler: async (route) => { await held; await route.continue(); } } });
    await page.setInputFiles('#file', fixture);
    const waiting = await page.evaluate(() => [document.getElementById('result').dataset.state, document.getElementById('summary').textContent]);
    const before = await scanCount(page);
    release();
    const read = await lastScan(page, before);
    check(waiting[0] === 'loading' && read.state === 'result' && JSON.stringify(codesOf(read.report)) === JSON.stringify(PARCEL) && read.summary.includes('mixed'),
      `a file chosen while the scanner loads: ${waiting.join(': ')} Then: ${read.summary}`);
    await context.close();
  }
} finally {
  await browser.close();
}
console.log(failures.length === 0 ? 'pen: every check passed' : `pen: ${failures.length} check(s) failed`);
process.exit(failures.length === 0 ? 0 : 1);
