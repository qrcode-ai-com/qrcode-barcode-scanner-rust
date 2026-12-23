// SPDX-License-Identifier: MIT
// The built add-on package in a Playwright browser, in a page that stands in for Adobe Express.
//
//   node test/express-panel.mjs [--zip build/...zip] [--out build/acceptance]
//                               [--shots build/screenshots] [--browser chromium|firefox|webkit]
//                               [--scene FILE] [--headed]
//
// With --scene, a picture of docs/assets/scenes is the page of the design: the panel reads it, and
// the two pictures of the README are taken with the picture beside the live panel. Compress them
// with `pngquant --quality 85-98 --speed 1` and save them as media/screenshot-light.png and
// media/screenshot-dark.png.
//
// The stand-in has a canvas where text can be pasted, and an iframe for the panel. The iframe has
// the sandbox and permissions policy that Adobe Express derives from the manifest, and its files
// come from the zip itself, at an https origin of their own. The Add-on UI SDK address
// (https://express.adobe.com/static/add-on-sdk/sdk.js) answers with a fake module: it gives the
// panel PNG renditions of test pages, the themes and locales, and records each call. Adobe
// Express itself is not part of this test; running the package there is the owner's step. It
// checks:
//   load      the scanner worker starts the engine from the package and the buttons come alive
//   page      the current page is read in fast, frame and full, through createRenditions with the
//             current-page range, the PNG format and the preview intent
//   copy      nothing of the interface reaches the canvas by selection, shortcut or drag; the
//             Copy button of a value puts exactly that value there
//   cancel    a scan stops at once, from the button or with Escape, during the scan and during a
//             rendition; its worker is ended and the next scan is right
//   progress  an indicator runs during each scan, and counts the pages of a document
//   unopened  after a scan of several pages, the panel says how to read a page again when a code
//             is missing, as on a page that Adobe Express gives blurred until it is opened
//   links     a decoded address opens in a new tab, on a click only
//   close     each message has a close button, and closing keeps the results and the focus
//   file      the formats and the size are stated; files at and above each limit
//   profiles  each profile has its description, tooltip and time
//   expected  the expected text marks each code as matching or not
//   states    no code, several codes, failures of the rendition and of the worker
//   themes    light, dark, forced colors and reduced motion (screenshots written to --shots)
//   languages every language fits at the panel's width and in a narrower one
//   scrolling the page of the panel is its only scroll area: short, tall, with 16 codes, a very long
//             text and the report open, in both themes and from right to left; never sideways
//   network   every request is a file of the package or the SDK address; no error in the page
//   remove    the panel leaves no cookie or storage behind
// The three reports are written to OUT/fast.json, OUT/frame.json and OUT/full.json for
// scripts/destination-acceptance.py to judge, with OUT/run.json for the facts above.
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { basename, dirname, extname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import * as playwright from 'playwright';
import { encodeBitPng, encodePng, noisePng } from '../scripts/png.mjs';
import { readZip } from '../scripts/zip.mjs';
import { languages, translate } from '../src/i18n.js';
import { MAX_BYTES } from '../src/image.js';
import { messages } from '../src/messages.js';
import { reducedPng } from './reduced.mjs';

const HERE = resolve(fileURLToPath(new URL('..', import.meta.url)));
const ROOT = resolve(HERE, '..', '..');
const option = (name, fallback) => {
  const index = process.argv.indexOf(name);
  return index > 0 ? process.argv[index + 1] : fallback;
};
const own = JSON.parse(readFileSync(join(HERE, 'package.json'), 'utf8'));
const zipPath = resolve(option('--zip', join(HERE, 'build', `qrcode-barcode-scanner-adobe-express-${own.version}.zip`)));
const out = resolve(option('--out', join(HERE, 'build', 'acceptance')));
const shots = resolve(option('--shots', join(HERE, 'build', 'screenshots')));
const engineName = option('--browser', 'chromium');
const scenePath = option('--scene', '');

const EXPECTED = [['code128', 'STOCK-4827'], ['qr_code', 'https://qrc-ai.com/76xMa']];
const ADDRESS = 'https://qrc-ai.com/76xMa';
const ADVICE = messages.en.unopened.replace('{button}', messages.en.scanPage);
const ENGINE = own.dependencies['@qrcode-ai-com/qrcode-barcode-scanner-wasm'];
const SDK_URL = 'https://express.adobe.com/static/add-on-sdk/sdk.js';
const ORIGIN = 'https://addon.example.com';
const HOST = 'https://design.example.org';
const PANEL = { width: 320, height: 640 };
const TYPES = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8', '.json': 'application/json', '.md': 'text/markdown; charset=utf-8',
  '.png': 'image/png' };

let failures = 0;
const facts = { browser: engineName, checks: [] };
function check(name, ok, detail = '') {
  facts.checks.push({ name, ok: Boolean(ok), detail: String(detail) });
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${detail ? `  ${String(detail).slice(0, 400)}` : ''}`);
  if (!ok) failures += 1;
}
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
const found = (count) => translate('en', 'result', { count });

// ------------------------------------------------------------------ inputs
// Code 39: nine bars and spaces per character, w for a wide one, and a narrow space after it.
const CODE39 = { 0: 'nnnwwnwnn', 1: 'wnnwnnnnw', 2: 'nnwwnnnnw', 3: 'wnwwnnnnn', 4: 'nnnwwnnnw', 5: 'wnnwwnnnn',
  6: 'nnwwwnnnn', 7: 'nnnwnnwnw', 8: 'wnnwnnwnn', 9: 'nnwwnnwnn', '*': 'nwnnwnwnn' };
/** A PNG with one Code 39 barcode per number, one under the other. */
function barcodeSheet(numbers) {
  const [width, row, bar] = [640, 90, 3];
  const height = row * numbers.length + 30;
  const rgba = new Uint8Array(width * height * 4).fill(255);
  numbers.forEach((number, index) => {
    let x = 60;
    const top = index * row + 30;
    for (const character of `*${number}*`) {
      [...`${CODE39[character]}n`].forEach((size, at) => {
        const thick = size === 'w' ? bar * 3 : bar;
        if (at % 2 === 0) for (let y = top; y < top + 60; y += 1) for (let dx = 0; dx < thick; dx += 1) rgba.fill(0, (y * width + x + dx) * 4, (y * width + x + dx) * 4 + 3);
        x += thick;
      });
    }
  });
  return encodePng(width, height, rgba);
}

const stageDir = mkdtempSync(join(tmpdir(), 'qrscan-express-panel-'));
const fixturePath = execFileSync('python3', [join(ROOT, 'scripts', 'destination-acceptance.py'),
  'stage', stageDir], { encoding: 'utf8' }).trim();
const fixture = (...parts) => readFileSync(join(ROOT, 'fixtures', ...parts));
const pages = {
  'mixed.png': readFileSync(fixturePath),
  'blank.png': encodePng(64, 64, new Uint8Array(64 * 64 * 4).fill(255)),
  'noise.png': noisePng(3000, 3000),
};
pages['mixed-reduced.png'] = reducedPng(pages['mixed.png'], 4);
const entries = readZip(readFileSync(zipPath));
const manifest = JSON.parse(entries.get('manifest.json').toString('utf8'));
const { sandbox = [], clipboard = [] } = manifest.entryPoints[0].permissions;

const hostPage = `<!doctype html><html lang="en"><title>Stand-in for the design page</title>
<style>body{margin:0;display:flex;gap:16px;background:#e4e4e4}iframe{border:0;width:${PANEL.width}px;height:${PANEL.height}px;background:#fff}
#canvas{flex:1;min-height:300px;background:#fff;margin:16px;padding:8px}</style>
<iframe id="panel" title="Add-on" src="${ORIGIN}/index.html" sandbox="allow-scripts allow-same-origin ${sandbox.join(' ')}" allow="${clipboard.join('; ')}"></iframe>
<div id="canvas" contenteditable="true"></div></html>`;

// The fake Add-on UI SDK, as an ES module. Anything the panel calls that is not here throws.
function sdkModule(locale, theme) {
  const files = Object.fromEntries(Object.entries(pages).map(([name, bytes]) => [name, bytes.toString('base64')]));
  return `const files = ${JSON.stringify(files)};
const bytes = (name) => Uint8Array.from(atob(files[name]), (c) => c.charCodeAt(0));
const host = { renditions: [], events: [], theme: [], locale: [], pages: ['mixed.png'], current: 0, unopened: [],
  fail: null, failPage: null, noMetadata: false, hold: null, running: 0, most: 0 };
window.__host = host;
const constants = {
  Range: { currentPage: 'currentPage', entireDocument: 'entireDocument', specificPages: 'specificPages' },
  RenditionFormat: { png: 'image/png', jpg: 'image/jpeg', mp4: 'video/mp4', pdf: 'application/pdf' },
  RenditionIntent: { export: 'export', preview: 'preview', print: 'print' },
};
const app = {
  ui: { theme: ${JSON.stringify(theme)}, locale: ${JSON.stringify(locale)} },
  on(name, listener) { host.events.push(name); if (name === 'themechange') host.theme.push(listener); if (name === 'localechange') host.locale.push(listener); },
  document: {
    async getPagesMetadata(options) {
      if (host.noMetadata || options.range !== constants.Range.entireDocument) throw new Error('not available');
      return host.pages.map((name, index) => ({ id: 'page-' + index, title: 'Page ' + (index + 1), size: { width: 1080, height: 1080 } }));
    },
    async createRenditions(options, intent) {
      host.renditions.push({ options: { ...options }, intent });
      host.running += 1;
      host.most = Math.max(host.most, host.running);
      try {
        if (host.hold) await host.hold;
        if (host.fail) { const message = host.fail; host.fail = null; throw new Error(message); }
        const chosen = options.range === constants.Range.entireDocument ? host.pages.map((_, index) => index)
          : options.range === constants.Range.specificPages ? options.pageIds.map((id) => Number(id.slice(5))) : [host.current];
        if (chosen.includes(host.failPage) && chosen.length === 1) throw new Error('page refused');
        return chosen.map((index) => ({ type: 'page', title: 'Page ' + (index + 1),
          blob: new Blob([bytes(host.unopened.includes(index) ? host.pages[index].replace('.png', '-reduced.png') : host.pages[index])], { type: 'image/png' }) }));
      } finally { host.running -= 1; }
    },
  },
};
host.setTheme = (theme) => { app.ui.theme = theme; for (const listener of host.theme) listener({ theme }); };
host.setLocale = (locale) => { app.ui.locale = locale; for (const listener of host.locale) listener({ locale }); };
export default { ready: Promise.resolve(), app, constants };
`;
}

// ------------------------------------------------------------------ a page with the panel

const browser = await playwright[engineName].launch({ headless: !process.argv.includes('--headed') });
const requests = { files: [], sdk: 0, outside: [], opened: [] };
const errors = [];

let scene = null;
if (scenePath) {
  scene = JSON.parse(readFileSync(join(dirname(resolve(scenePath)), 'scenes.json'), 'utf8')).scenes
    .find((item) => item.image.file === basename(scenePath));
  if (!scene) throw new Error(`${scenePath} is not in the scenes.json beside it`);
  // Adobe Express gives the panel a PNG of the page.
  const decoder = await browser.newPage();
  const png = await decoder.evaluate(async (source) => {
    const picture = new Image();
    picture.src = source;
    await picture.decode();
    const canvas = Object.assign(document.createElement('canvas'),
      { width: picture.naturalWidth, height: picture.naturalHeight });
    canvas.getContext('2d').drawImage(picture, 0, 0);
    return canvas.toDataURL('image/png');
  }, `data:image/jpeg;base64,${readFileSync(scenePath).toString('base64')}`);
  await decoder.close();
  pages['scene.png'] = Buffer.from(png.split(',')[1], 'base64');
}

async function open({ locale = 'en-US', theme = 'light', blockWorker = false, timedOut = false, longText = '', ...options } = {}) {
  const context = await browser.newContext({ viewport: { width: 760, height: PANEL.height }, deviceScaleFactor: 2, ...options });
  const network = { blockWorker };
  // Each report says that its time ran out before a code was found, as on a very complex image.
  if (timedOut) await context.addInitScript(() => {
    window.Worker = class extends window.Worker {
      set onmessage(handler) {
        super.onmessage = ({ data }) => {
          if (data.report) Object.assign(data.report, { detections: [], trace: { ...data.report.trace, budget_exhausted: true } });
          handler({ data });
        };
      }
    };
  });
  // The first code of each report holds this text, as a code full of text does.
  if (longText) await context.addInitScript((text) => {
    window.Worker = class extends window.Worker {
      set onmessage(handler) {
        super.onmessage = ({ data }) => {
          if (data.report?.detections.length) data.report.detections[0].content.text = text;
          handler({ data });
        };
      }
    };
  }, longText);
  await context.route(/.*/, async (route) => {
    const url = route.request().url();
    if (url === SDK_URL) {
      requests.sdk += 1;
      return route.fulfill({ status: 200, body: sdkModule(locale, theme), headers: {
        'content-type': 'text/javascript; charset=utf-8', 'access-control-allow-origin': '*' } });
    }
    if (url === `${HOST}/`) return route.fulfill({ status: 200, body: hostPage, headers: { 'content-type': TYPES['.html'] } });
    if (url.startsWith(`${ORIGIN}/`)) {
      const name = new URL(url).pathname.slice(1);
      requests.files.push(name);
      const body = entries.get(name);
      if (!body) return route.fulfill({ status: 404 });
      if (name === 'scanner-worker.js' && network.blockWorker) return route.abort('internetdisconnected');
      return route.fulfill({ status: 200, body, headers: { 'content-type': TYPES[extname(name)] ?? 'application/octet-stream' } });
    }
    if (url === ADDRESS) {
      requests.opened.push(url);
      return route.fulfill({ status: 200, body: '<title>opened</title><p>opened</p>', headers: { 'content-type': TYPES['.html'] } });
    }
    requests.outside.push(url);
    return route.abort('blockedbyclient');
  });
  const page = await context.newPage();
  const workers = { live: 0, started: 0 };
  page.on('worker', (worker) => {
    workers.live += 1;
    workers.started += 1;
    worker.on('close', () => { workers.live -= 1; });
  });
  if (!blockWorker) {
    page.on('pageerror', (error) => errors.push(`pageerror: ${error.message}`));
    page.on('console', (message) => { if (message.type() === 'error') errors.push(`console: ${message.text()}`); });
  }
  await page.goto(`${HOST}/`);
  const frame = await (await page.waitForSelector('#panel')).contentFrame();
  const panel = {
    context, page, frame, network, workers,
    host: () => frame.evaluate(() => JSON.parse(JSON.stringify({ ...window.__host, theme: window.__host.theme.length }))),
    set: (values) => frame.evaluate((given) => Object.assign(window.__host, given), values),
    state: () => frame.evaluate(() => {
      const result = document.querySelector('#result');
      const text = (node) => node?.textContent ?? '';
      return {
        state: result.dataset.state,
        scan: Number(result.dataset.scan),
        summary: text(document.querySelector('#summary')),
        title: text(document.querySelector('#result-title')),
        items: [...document.querySelectorAll('#items .item')].map((item) => ({
          heading: text(item.querySelector('h3')),
          rows: [...item.querySelectorAll('.detection')].map((row) => [row.dataset.symbology, text(row.querySelector('.text'))]).sort(),
        })),
        notices: [...document.querySelectorAll('#result .notice')].map((notice) => ({
          key: notice.dataset.notice, lines: [...notice.querySelectorAll('p')].map((line) => line.textContent),
          closable: notice.querySelector('button.notice-close') !== null,
        })),
        help: document.querySelector('#unopened').checkVisibility() ? text(document.querySelector('#unopened')) : '',
        focus: document.activeElement?.id || document.activeElement?.className || document.activeElement?.tagName,
      };
    }),
    async finished(before) {
      await frame.waitForFunction((n) => {
        const result = document.querySelector('#result');
        return Number(result.dataset.scan) === n && result.dataset.state !== 'scanning';
      }, before + 1, { timeout: 90000 });
      return panel.state();
    },
    async click(selector) {
      const before = (await panel.state()).scan;
      await frame.click(selector);
      return panel.finished(before);
    },
    async chooseFile(name, buffer, mimeType = 'image/png') {
      const before = (await panel.state()).scan;
      // Above 50 MB in all, a browser driver wants a file on disk.
      const path = join(stageDir, name);
      writeFileSync(path, buffer);
      await frame.setInputFiles('#file', buffer.length > 1e6 ? path : { name, mimeType, buffer });
      return panel.finished(before);
    },
    async choose(profile) {
      await frame.locator(`.segments label[data-profile="${profile}"]`).click();
      await frame.waitForSelector(`#profile[data-value="${profile}"]`, { state: 'attached' });
    },
    /** A picture of the whole panel at the panel's width. */
    async picture(name, height = null) {
      const full = height ?? await frame.evaluate(() => document.documentElement.scrollHeight);
      await page.setViewportSize({ width: 760, height: Math.max(full, PANEL.height) });
      await page.evaluate((value) => { document.querySelector('#panel').style.height = `${value}px`; }, full);
      await page.locator('#panel').screenshot({ path: join(shots, name), animations: 'disabled' });
      await page.evaluate((value) => { document.querySelector('#panel').style.height = `${value}px`; }, PANEL.height);
      await page.setViewportSize({ width: 760, height: PANEL.height });
    },
  };
  return panel;
}

const ready = (panel) => panel.frame.waitForSelector('#result[data-state="ready"]', { state: 'attached', timeout: 60000 });
mkdirSync(out, { recursive: true });
mkdirSync(shots, { recursive: true });

const main = await open();
const { context, page, frame, host, state, click, choose, chooseFile, set } = main;

// ------------------------------------------------------------------ load
await frame.waitForSelector(`#about[data-engine-version="${ENGINE}"]`, { state: 'attached', timeout: 60000 });
await ready(main);
const about = await frame.evaluate(() => ({ ...document.querySelector('#about').dataset }));
check('load: the worker starts the engine from the package', about.engineVersion === ENGINE
  && about.wasmSha256 === own.config.wasmSha256, JSON.stringify(about));
check('load: the buttons are enabled once the engine is ready', !(await frame.isDisabled('#scan-page'))
  && !(await frame.isDisabled('#scan-document')) && !(await frame.isDisabled('#choose-file')));
check('load: the panel follows theme changes', (await host()).events.includes('themechange'));
const empty = await frame.evaluate(() => ({ report: document.querySelector('#report').hidden, result: getComputedStyle(document.querySelector('#result')).display,
  headings: [...document.querySelectorAll('h1, h2, h3')].filter((node) => node.checkVisibility()).map((node) => node.textContent) }));
check('load: before a scan there is no empty result area or report', empty.report && empty.result === 'none'
  && same(empty.headings, ['QR Code & Barcode Scanner']), JSON.stringify(empty));
await main.picture('panel-start-light.png');

// ------------------------------------------------------------------ profiles
for (const profile of ['full', 'fast', 'frame']) {
  await choose(profile);
  const words = await frame.evaluate((name) => ({ help: document.querySelector('#profile-help').textContent,
    tip: document.querySelector(`.segments label[data-profile="${name}"]`).title }), profile);
  const wanted = messages.en[`profile${profile[0].toUpperCase()}${profile.slice(1)}`];
  check(`profiles: ${profile} is described under the control and in its tooltip`, words.help === wanted && words.tip === wanted, words.help);
}
await frame.click('#compare-profiles summary');
const compared = await frame.locator('#compare-profiles dl').innerText();
check('profiles: the three descriptions can be read together', ['profileFull', 'profileFast', 'profileFrame'].every((key) => compared.includes(messages.en[key])));
await main.picture('panel-profiles-light.png');
await frame.click('#compare-profiles summary');

// ------------------------------------------------------------------ page
for (const profile of ['fast', 'frame', 'full']) {
  await choose(profile);
  const result = await click('#scan-page');
  const [item] = result.items;
  check(`page: ${profile} finds the two codes`, result.state === 'result' && result.items.length === 1
    && same(item.rows, EXPECTED) && result.summary === '2 codes found', JSON.stringify(result.items));
  const name = `${profile[0].toUpperCase()}${profile.slice(1)}`;
  check(`profiles: a result names ${name} and the time it took`,
    new RegExp(`^Page · PNG · 65 kB · ${name} · \\d+(\\.\\d+)? sec$`).test(item.heading), item.heading);
  const shown = await frame.evaluate(() => ({ ...document.querySelector('#report-json').dataset,
    text: document.querySelector('#report-json').textContent }));
  const report = JSON.parse(shown.text);
  const decoded = report.detections.map((row) => [row.symbology, row.content.text]).sort();
  check(`page: ${profile} report`, shown.profile === profile && same(decoded, EXPECTED)
    && report.trace?.budget_exhausted === false, `${report.detections.length} detections`);
  writeFileSync(join(out, `${profile}.json`), `${JSON.stringify(report, null, 2)}\n`);
}
let seen = await host();
check('page: each scan asked for a PNG preview rendition of the current page', seen.renditions.length === 3
  && seen.renditions.every(({ options, intent }) => options.range === 'currentPage' && options.format === 'image/png' && intent === 'preview'),
  JSON.stringify(seen.renditions.at(-1)));
check('page: after a scan the focus is back on its button', (await state()).focus === 'scan-page', (await state()).focus);

// ------------------------------------------------------------------ links
const link = await frame.evaluate(() => {
  const [node, ...others] = document.querySelectorAll('#items a');
  return { href: node.href, target: node.target, rel: node.rel, text: node.textContent, tip: node.title, others: others.length };
});
check('links: the decoded address is a link that opens in a new tab', link.others === 0 && link.href === ADDRESS && link.text === ADDRESS
  && link.target === '_blank' && link.rel === 'noopener noreferrer' && link.tip === `Opens in a new tab: ${ADDRESS}`, JSON.stringify(link));
check('links: nothing opened without a click', context.pages().length === 1 && requests.opened.length === 0);
const [popup] = await Promise.all([context.waitForEvent('page', { timeout: 10000 }), frame.click('#items a')]);
await popup.waitForLoadState();
const opened = await popup.evaluate(() => ({ url: location.href, opener: window.opener === null, origin: window.origin }));
check('links: a click opens the address in a tab of its own, outside the sandbox', opened.url === ADDRESS && opened.opener
  && opened.origin === 'https://qrc-ai.com', JSON.stringify(opened));
await popup.close();
check('links: the panel stays as it was', (await state()).items.length === 1);

// ------------------------------------------------------------------ copy
const canvasText = async () => {
  await page.locator('#canvas').fill('');
  await page.locator('#canvas').click();
  await page.keyboard.press('ControlOrMeta+V');
  await page.waitForTimeout(150);
  return page.locator('#canvas').innerText();
};
const interfaceState = await frame.evaluate(() => {
  const selection = window.getSelection();
  selection.selectAllChildren(document.body);
  const refused = (type, node) => !node.dispatchEvent(new Event(type, { bubbles: true, cancelable: true }));
  const nodes = [...document.querySelectorAll('h1, p, label, button, a, summary, li, pre, .palm, svg')];
  // Firefox reports 'auto' where the value comes from the parent.
  const selectable = (node) => {
    const style = getComputedStyle(node);
    const value = style.userSelect || style.webkitUserSelect;
    return value === 'auto' && node.parentElement ? selectable(node.parentElement) : value !== 'none';
  };
  return {
    selectable: [...document.querySelectorAll('body *')].filter((node) => !node.matches('#expected') && node.checkVisibility()
      && selectable(node)).map((node) => node.outerHTML.slice(0, 80)),
    unguarded: ['copy', 'cut', 'selectstart', 'contextmenu', 'dragstart'].flatMap((type) => nodes.filter((node) => !refused(type, node)).map((node) => `${type} ${node.tagName}`)),
    images: document.querySelectorAll('img').length,
    typed: ['copy', 'cut', 'selectstart', 'contextmenu'].every((type) => !refused(type, document.querySelector('#expected'))),
  };
});
check('copy: no part of the interface can be selected, copied, dragged or saved as an image', interfaceState.selectable.length === 0
  && interfaceState.unguarded.length === 0 && interfaceState.images === 0, JSON.stringify(interfaceState));
check('copy: the text field keeps its own editing', interfaceState.typed);
check('copy: each decoded value has its Copy button, and nothing else has one', same(await frame.evaluate(() => [...document.querySelectorAll('button')]
  .filter((button) => /copy/i.test(`${button.id} ${button.className} ${button.textContent}`)).map((button) => button.closest('.detection')?.dataset.symbology ?? button.id).sort()),
  ['code128', 'qr_code']));
// A browser driver for WebKit uses the clipboard of the machine, so the two others prove this part.
if (engineName !== 'webkit') {
  await page.locator('#canvas').fill('before');
  await page.locator('#canvas').click();
  await page.keyboard.press('ControlOrMeta+A');
  await page.keyboard.press('ControlOrMeta+C');
  await frame.locator('h1').click();
  await page.keyboard.press('ControlOrMeta+A');
  await page.keyboard.press('ControlOrMeta+C');
  check('copy: select all then copy in the panel puts nothing on the canvas', await canvasText() === 'before', await canvasText());
  const box = await frame.locator('#summary').evaluate(() => {
    const { left, top, right, bottom } = document.querySelector('#items .text').getBoundingClientRect();
    return { left, top, right, bottom };
  });
  await page.mouse.move(box.left + 2, box.top + 4);
  await page.mouse.down();
  await page.mouse.move(box.right - 4, box.bottom + 40, { steps: 5 });
  await page.mouse.up();
  await page.keyboard.press('ControlOrMeta+C');
  check('copy: a selection dragged with the mouse copies nothing', await canvasText() === 'before');
  await frame.locator('#items .detection[data-symbology="code128"] .copy').click();
  await frame.waitForFunction(() => document.querySelector('.copy[data-copied]') !== null);
  const told = await state();
  check('copy: the Copy button copies the value, and says so', await canvasText() === 'STOCK-4827' && told.summary === 'Copied', told.summary);
  await frame.locator('#items .detection[data-symbology="qr_code"] .copy').click();
  await page.waitForTimeout(100);
  check('copy: the value of a link is its address', await canvasText() === ADDRESS);
  await frame.waitForFunction(() => document.querySelector('.copy[data-copied]') === null);
  check('copy: the button is ready again after a moment', await frame.locator('#items .copy').first().textContent() === 'Copy');
}
await frame.evaluate(() => {
  Object.defineProperty(navigator, 'clipboard', { configurable: true, value: { writeText: () => Promise.reject(new Error('refused')) } });
  window.__exec = document.execCommand;
  document.execCommand = () => false;
});
await frame.locator('#items .copy').first().click();
await frame.waitForSelector('.notice[data-notice="copy"]');
check('copy: a refused clipboard says so, in a message that closes', (await state()).notices[0].lines[0] === messages.en.copyError);
await frame.click('.notice[data-notice="copy"] .notice-close');
check('copy: closing it gives the focus back to the Copy button', (await state()).notices.length === 0 && (await state()).focus.includes('copy'));
await frame.evaluate(() => { delete navigator.clipboard; document.execCommand = window.__exec; });

// ------------------------------------------------------------------ expected and themes
await frame.fill('#expected', 'STOCK-4827');
const badges = await frame.evaluate(() => [...document.querySelectorAll('.detection')].map((row) => [row.dataset.symbology,
  row.querySelector('.badge')?.textContent ?? '']).sort());
check('expected: one code matches the expected text and the other differs', same(badges,
  [['code128', 'Matches'], ['qr_code', 'Differs']]), JSON.stringify(badges));
await frame.waitForFunction(() => document.querySelector('#summary').textContent.includes('Matches'));
check('expected: a screen reader hears the comparison only', (await state()).summary.split(', ').sort().join() === 'Code 128: Matches,QR Code: Differs', (await state()).summary);
check('expected: typing keeps the focus in the field', (await state()).focus === 'expected');
await frame.evaluate(() => window.__host.setLocale('fr-CA'));
check('locale: switching the host language retains the comparison', await frame.locator('.match').textContent() === 'Identique'
  && await frame.locator('#expected').inputValue() === 'STOCK-4827');
await frame.selectOption('#language', 'ar-AE');
await frame.evaluate(() => window.__host.setLocale('en-US'));
check('locale: a manual override persists and changes direction', await frame.locator('html').getAttribute('dir') === 'rtl');
await main.picture('panel-rtl-light.png');
await frame.selectOption('#language', '');
check('locale: automatic mode returns to the host language', await frame.locator('html').getAttribute('lang') === 'en');
await main.picture('panel-light.png');
await frame.evaluate(() => window.__host.setTheme('dark'));
const theme = await frame.evaluate(() => [document.documentElement.dataset.theme, getComputedStyle(document.body).backgroundColor]);
await main.picture('panel-dark.png');
check('themes: the dark theme is applied', theme[0] === 'dark' && theme[1] === 'rgb(29, 29, 29)', theme.join(' '));
await frame.evaluate(() => window.__host.setTheme('light'));
await frame.fill('#expected', '');

// ------------------------------------------------------------------ clear
await frame.click('#clear');
let result = await state();
check('close: Clear results empties the panel and gives the focus back', result.state === 'ready' && result.items.length === 0
  && result.focus === 'scan-page' && await frame.locator('#report').isHidden(), JSON.stringify(result));

// ------------------------------------------------------------------ progress and cancel
const progress = () => frame.evaluate(() => {
  const bar = document.querySelector('#progress-bar');
  const shown = (selector) => document.querySelector(selector).checkVisibility({ visibilityProperty: true });
  return { shown: shown('#progress'), label: document.querySelector('#progress-label').textContent, count: document.querySelector('#progress-count').textContent,
    role: bar.getAttribute('role'), now: bar.getAttribute('aria-valuenow'), max: bar.getAttribute('aria-valuemax'),
    moving: getComputedStyle(bar.firstElementChild).animationName, actions: shown('#scan-page'),
    cancel: shown('#cancel'), focus: document.activeElement?.id, locked: document.querySelector('#profile').disabled,
    height: document.documentElement.scrollHeight };
});
const heightBefore = (await progress()).height;
await choose('full');
await set({ pages: ['noise.png'] });
const before = (await state()).scan;
const startedWorkers = main.workers.started;
await frame.click('#scan-page');
await page.waitForTimeout(900);
const during = await progress();
check('progress: a scan shows an indicator, its profile and a Cancel button', during.shown && during.label === 'Scanning with Full…'
  && during.role === 'progressbar' && during.now === null && during.moving === 'travel' && during.cancel && !during.actions, JSON.stringify(during));
check('progress: the panel does not move, and the focus goes to Cancel', during.height === heightBefore && during.focus === 'cancel' && during.locked, JSON.stringify([heightBefore, during.height]));
await main.picture('panel-scanning-light.png', PANEL.height);
await frame.evaluate(() => window.__host.setTheme('dark'));
await main.picture('panel-scanning-dark.png', PANEL.height);
await frame.evaluate(() => window.__host.setTheme('light'));
check('cancel: the scan of a large image in Full is still running', (await state()).state === 'scanning');
let clicked = Date.now();
await frame.click('#cancel');
result = await main.finished(before);
const stopped = Date.now() - clicked;
check('cancel: Cancel stops it at once and says so', result.state === 'canceled' && stopped < 1500 && result.summary === 'Scan canceled.'
  && result.items.length === 0 && result.focus === 'scan-page', `${stopped} ms ${JSON.stringify(result.notices)}`);
// Chromium gives a busy worker two seconds before it ends it by force.
for (let waited = 0; (main.workers.started < 2 || main.workers.live > 1) && waited < 5000; waited += 100) await page.waitForTimeout(100);
check('cancel: its worker is ended and a new one is ready', main.workers.live === 1 && main.workers.started === startedWorkers + 1, JSON.stringify(main.workers));
await main.picture('panel-canceled-light.png');
await set({ pages: ['mixed.png'] });
clicked = Date.now();
result = await click('#scan-page');
check('cancel: the next scan is right, and does not wait for the canceled one', result.state === 'result' && same(result.items[0].rows, EXPECTED)
  && Date.now() - clicked < 15000, `${Date.now() - clicked} ms`);
result = await click('#scan-page');
check('cancel: and so is the one after it', result.state === 'result' && result.items.length === 1);

await set({ pages: ['noise.png'] });
const beforeEscape = (await state()).scan;
await frame.click('#scan-page', { clickCount: 2, delay: 20 });
await page.waitForTimeout(600);
check('cancel: a double click on Scan does not cancel the scan', (await state()).state === 'scanning');
await page.keyboard.press('Escape');
check('cancel: Escape cancels too', (await main.finished(beforeEscape)).state === 'canceled');

// A rendition cannot be interrupted: Cancel leaves it, and the next scan waits for it.
await set({ pages: ['mixed.png'], most: 0 });
await frame.evaluate(() => { window.__host.hold = new Promise((release) => { window.__release = release; }); });
const beforeHold = (await state()).scan;
await frame.click('#scan-page');
await page.waitForTimeout(400);
await frame.click('#cancel');
check('cancel: works while Adobe Express prepares the page', (await main.finished(beforeHold)).state === 'canceled');
await frame.click('#scan-page');
await page.waitForTimeout(300);
await frame.evaluate(() => { window.__host.hold = null; window.__release(); });
result = await main.finished(beforeHold + 1);
check('cancel: then the next scan is right, with one rendition at a time', result.state === 'result' && same(result.items[0].rows, EXPECTED)
  && (await host()).most === 1, JSON.stringify([result.state, (await host()).most]));

// ------------------------------------------------------------------ document
await set({ pages: ['mixed.png', 'blank.png', 'mixed.png', 'blank.png'], failPage: 3, renditions: [] });
result = await click('#scan-document');
seen = await host();
check('document: every page is read, one rendition at a time', result.state === 'result'
  && same(result.items.map((item) => item.heading.split(' · ')[0]), ['Page 1', 'Page 3']) && result.items.every((item) => same(item.rows, EXPECTED))
  && same(seen.renditions.map(({ options }) => [options.range, options.pageIds]), [0, 1, 2, 3].map((n) => ['specificPages', [`page-${n}`]]))
  && seen.most === 1, JSON.stringify(result.items));
check('document: a page without a code and a page that failed are named', same(result.notices.map(({ key, lines }) => [key, lines[0], lines.at(-1)]),
  [['error:rendition:', messages.en.rendition, 'Page 4'], ['empty', messages.en.empty, 'Page 2']]) && result.notices[1].lines.length === 2, JSON.stringify(result.notices));
check('unopened: the advice for a missing code is a line of help text under the results', result.help === ADVICE && result.summary.endsWith(ADVICE)
  && await frame.evaluate(() => {
    const node = document.querySelector('#unopened');
    return node.matches('p.help') && node.closest('.notice') === null && node.parentElement.lastElementChild === node && node.childElementCount === 0;
  }), result.help);
await main.picture('panel-document-light.png');
await frame.click('.notice .notice-close');
result = await state();
check('close: closing a message keeps the results and moves the focus to the next message', result.items.length === 2
  && result.notices.length === 1 && result.focus.includes('notice-close'), JSON.stringify(result.focus));
await frame.fill('#expected', 'x');
check('close: a closed message stays closed', (await state()).notices.length === 1);
await frame.fill('#expected', '');
/** Wait until the panel has kept the same scroll position for 15 frames. */
const scrolled = () => frame.evaluate(() => new Promise((resolve) => {
  let top = window.scrollY;
  let kept = 0;
  const look = () => {
    kept = window.scrollY === top ? kept + 1 : 0;
    top = window.scrollY;
    if (kept < 15) requestAnimationFrame(look);
    else resolve();
  };
  requestAnimationFrame(look);
}));
await scrolled();
const place = await frame.evaluate(() => {
  const box = document.querySelector('.notice');
  box.scrollIntoView({ block: 'center', behavior: 'instant' });
  return { top: window.scrollY, height: box.offsetHeight };
});
await frame.click('.notice .notice-close');
await scrolled();
const moved = Math.abs(await frame.evaluate(() => window.scrollY) - place.top);
check('close: with the mouse, the reader keeps their place', place.top > 300 && moved <= place.height + 24, JSON.stringify({ ...place, moved }));
check('close: after the last one the focus is on the button of the scan', (await state()).focus === 'scan-document' && (await state()).items.length === 2);
check('unopened: the advice stays with the results when the messages are closed', (await state()).help === ADVICE);

await set({ pages: ['mixed.png', 'noise.png', 'mixed.png'], failPage: null });
const beforePages = (await state()).scan;
await frame.click('#scan-document');
await frame.waitForFunction(() => document.querySelector('#progress-bar').getAttribute('aria-valuenow') === '1', null, { timeout: 60000 });
const counted = await progress();
check('progress: a document counts its pages', counted.count === 'Page 2 / 3' && counted.max === '3' && counted.moving === 'none', JSON.stringify(counted));
await main.picture('panel-pages-light.png', PANEL.height);
await frame.click('#cancel');
result = await main.finished(beforePages);
check('cancel: the pages already read are kept', result.state === 'canceled' && result.items.length === 1 && same(result.items[0].rows, EXPECTED)
  && result.summary === `2 codes found Scan canceled. ${ADVICE}` && result.help === ADVICE, JSON.stringify(result.summary));
await set({ pages: Array(23).fill('blank.png'), renditions: [] });
result = await click('#scan-document');
check('document: 20 pages at most, and no other is rendered', result.state === 'empty' && (await host()).renditions.length === 20, String((await host()).renditions.length));
check('unopened: the advice is there too when no page has a code', result.help === ADVICE, result.help);
await frame.click('.notice .notice-close');
check('unopened: it goes with the last message', (await state()).help === '' && (await state()).state === 'ready', JSON.stringify(await state()));
await set({ pages: ['mixed.png', 'blank.png'], noMetadata: true, renditions: [] });
result = await click('#scan-document');
check('document: without the page list, the whole document is asked for once', result.state === 'result' && result.items.length === 1
  && same((await host()).renditions.map(({ options }) => options.range), ['entireDocument']));
// The panel scrolls to a new result. On a slow machine that scroll can outlast the key press below.
await scrolled();
await frame.focus('.notice .notice-close');
await page.keyboard.press('Enter');
await scrolled();
const reached = await frame.evaluate(() => {
  const { top, bottom } = document.activeElement.getBoundingClientRect();
  // A browser scrolls by whole pixels, while a line of text can end between two of them.
  return { id: document.activeElement.id, visible: top > -1 && bottom < window.innerHeight + 1, top, bottom, panel: window.innerHeight };
});
check('close: with the keyboard, the control that gets the focus is in view', reached.id === 'scan-document' && reached.visible, JSON.stringify(reached));
await set({ noMetadata: false });

// ------------------------------------------------------------------ unopened
// The second page was not opened: its rendition is blurred, at the size of a sharp one.
await set({ pages: ['mixed.png', 'mixed.png'], current: 0, unopened: [1] });
result = await click('#scan-document');
check('unopened: a page that was not opened loses its barcode, and the advice says what to do', same(result.items.map((item) => item.rows), [EXPECTED, [EXPECTED[1]]])
  && result.notices.length === 0 && result.help === ADVICE, JSON.stringify(result));
await main.picture('panel-unopened-light.png');
await set({ current: 1, unopened: [] });
result = await click('#scan-page');
check('unopened: open the page, scan it, and both codes are there', result.items.length === 1 && same(result.items[0].rows, EXPECTED), JSON.stringify(result.items));
check('unopened: no such advice after Scan this page', result.help === '' && !result.summary.includes(ADVICE), result.help);
await set({ pages: ['mixed.png'], current: 0 });
result = await click('#scan-document');
check('unopened: nor for a document of one page', result.state === 'result' && result.help === '', result.help);

// ------------------------------------------------------------------ file
check('file: the formats and the size are stated under the button, and tied to it',
  await frame.locator('#file-help').textContent() === 'Supported formats: PNG, JPG, JPEG, WebP, GIF. Maximum file size: 32 MB.'
  && await frame.locator('#choose-file').getAttribute('aria-describedby') === 'file-help', await frame.locator('#file-help').textContent());
const [chooser] = await Promise.all([page.waitForEvent('filechooser'), frame.click('#choose-file')]);
check('file: the button opens the file dialog', !chooser.isMultiple());
await set({ renditions: [] });
result = await chooseFile('codes.png', pages['mixed.png']);
check('file: a chosen image is read', result.state === 'result' && result.items[0].heading.startsWith('codes.png · PNG')
  && same(result.items[0].rows, EXPECTED) && result.help === '', JSON.stringify(result.items));
for (const [name, bytes] of [['photo.jpg', fixture('symbology', 'exif6-rotated-ean.jpg')], ['photo.jpeg', fixture('degraded', 'exif6-rotated-qr.jpg')],
  ['style.webp', fixture('artistic', 'blob-style-monkey-logo.webp')]]) {
  result = await chooseFile(name, bytes);
  check(`file: ${name} is read, and one code is counted as one`, result.state === 'result' && result.items[0].rows.length === 1
    && result.title === '1 code found' && result.summary === '1 code found', JSON.stringify([result.summary, result.items]));
}
const atLimit = Buffer.concat([pages['mixed.png'], Buffer.alloc(MAX_BYTES - pages['mixed.png'].length)]);
result = await chooseFile('at-the-limit.png', atLimit);
check(`file: ${atLimit.length} bytes are read`, result.state === 'result' && same(result.items[0].rows, EXPECTED), JSON.stringify(result.items));
result = await chooseFile('above-the-limit.png', Buffer.concat([atLimit, Buffer.alloc(1)]));
check(`file: ${atLimit.length + 1} bytes are refused with the limit`, result.state === 'error' && result.notices[0].lines[0] === messages.en.tooLarge
  && result.notices[0].lines[1].includes('32 MB'), JSON.stringify(result.notices));
await choose('frame');
result = await chooseFile('8000x8000.png', encodeBitPng(8000, 8000));
check('file: 64 megapixels are read', result.state === 'empty', JSON.stringify(result.notices));
for (const [name, bytes] of [['8001x8000.png', encodeBitPng(8001, 8000)], ['10001x100.png', encodeBitPng(10001, 100)]]) {
  result = await chooseFile(name, bytes);
  check(`file: ${name} is refused with the limit`, result.state === 'error' && result.notices[0].lines[0].includes('10,000 pixels per side and 64 megapixels'), JSON.stringify(result.notices));
}
await choose('full');
result = await chooseFile('notes.png', Buffer.from('this is text, not an image\n'));
check('file: a file that is not an image is refused, with what to do', result.state === 'error'
  && result.notices[0].lines[0] === 'This file is not a supported image.' && result.notices[0].lines[1].startsWith('Supported formats:')
  && result.notices[0].lines[2] === messages.en.convert, JSON.stringify(result.notices));
await main.picture('panel-error-light.png');
result = await chooseFile('brochure.pdf', Buffer.from('%PDF-1.7\n%test file\n'), 'application/pdf');
check('file: a known format is named', result.notices[0].lines[0] === 'This file is not a supported image (PDF).', result.summary);
result = await chooseFile('broken.png', pages['mixed.png'].subarray(0, 400));
check('file: an image that cannot be decoded', result.state === 'error' && result.notices[0].lines[0] === messages.en.scanError
  && !/QRS-|corrupt/.test(result.summary), result.summary);
result = await chooseFile('empty.png', Buffer.alloc(0));
check('file: an empty file', result.state === 'error' && result.notices[0].closable, result.summary);
await frame.click('.notice .notice-close');
check('close: closing the only message leaves the panel as at the start', (await state()).state === 'ready' && (await state()).focus === 'choose-file');
seen = await host();
check('file: a chosen file asks Adobe Express for no rendition', seen.renditions.length === 0);

const numbers = Array.from({ length: 18 }, (_, index) => String(48270001 + index * 1117));
result = await chooseFile('sheet.png', barcodeSheet(numbers));
const more = await frame.evaluate(() => [...document.querySelectorAll('.item > .notice')].map((notice) => [notice.textContent.trim(), notice.querySelector('.notice-close') !== null]));
check('file: a sheet with more codes than one report lists says so', result.summary === '16 codes found' && result.items[0].rows.length === 16
  && result.items[0].rows.every(([format, text]) => format === 'code39' && numbers.includes(text))
  && more.length === 1 && more[0][0] === 'Only the first 16 codes are listed.' && more[0][1], JSON.stringify([result.summary, more]));
await frame.click('.item > .notice .notice-close');
check('file: that message closes too, and the codes stay', (await frame.locator('.item > .notice').count()) === 0 && (await state()).items[0].rows.length === 16);

// ------------------------------------------------------------------ states
await set({ pages: ['blank.png'], current: 0 });
result = await click('#scan-page');
check('states: Full finds no code: what to change in the image', result.state === 'empty' && same(result.notices[0].lines.slice(0, 2), [messages.en.empty, messages.en.tryLarger])
  && result.notices[0].closable && / · Full · /.test(result.notices[0].lines[2]), JSON.stringify(result.notices));
await main.picture('panel-empty-light.png');
await choose('fast');
result = await click('#scan-page');
check('states: Fast finds no code: Full reads more', result.notices[0].lines[1] === messages.en.tryFull, JSON.stringify(result.notices));
await choose('full');
await set({ fail: 'rendition refused' });
result = await click('#scan-page');
check('states: a rendition Adobe Express fails to make', result.state === 'error' && same(result.notices[0].lines, [messages.en.rendition, messages.en.retry])
  && result.notices[0].closable, JSON.stringify(result.notices));
check('states: the panel is usable again', !(await frame.isDisabled('#scan-page')));
result = await chooseFile('three.png', fixture('symbology', 'qr-twins-code128.png'));
check('states: several codes are listed and counted', result.state === 'result' && result.items[0].rows.length >= 2
  && result.title === found(result.items[0].rows.length), JSON.stringify(result.items));

// ------------------------------------------------------------------ keyboard
await frame.locator('#language').focus();
const order = [];
for (let index = 0; index < 9; index += 1) {
  order.push(await frame.evaluate(() => document.activeElement.id || document.activeElement.value || document.activeElement.parentElement?.id));
  await page.keyboard.press(engineName === 'webkit' ? 'Alt+Tab' : 'Tab');
}
check('keyboard: Tab goes through every control in reading order',
  same(order.slice(0, 8), ['language', 'full', 'compare-profiles', 'expected', 'scan-page', 'scan-document', 'choose-file', 'clear']), order.join(' '));
await frame.locator('input[value="full"]').focus();
await page.keyboard.press('ArrowRight');
check('keyboard: the arrows change the profile and its description', await frame.locator('#profile-help').textContent() === messages.en.profileFast);
await page.keyboard.press('ArrowLeft');

// ------------------------------------------------------------------ languages
if (engineName === 'chromium') {
  const wide = await open();
  await ready(wide);
  await wide.set({ pages: ['mixed.png', 'blank.png'] });
  await wide.frame.fill('#expected', 'STOCK-4827');
  const { help } = await wide.click('#scan-document');
  check('languages: the advice for unopened pages is measured with the rest', help === ADVICE, help);
  await wide.frame.click('#compare-profiles summary');
  const cut = [];
  for (const width of [280, 320, 400]) {
    await wide.page.evaluate((value) => { document.querySelector('#panel').style.width = `${value}px`; }, width);
    for (const code of languages) {
      const problems = await wide.frame.evaluate((locale) => {
        window.__host.setLocale(locale);
        const found = [];
        const root = document.documentElement;
        const measure = (when) => {
          if (root.scrollWidth > root.clientWidth) found.push(`${when}: the panel scrolls sideways, ${root.scrollWidth} > ${root.clientWidth}`);
          for (const node of document.querySelectorAll('h1, h2, h3, p, label, legend, button, summary, dt, dd, a')) {
            if (!node.checkVisibility({ visibilityProperty: true }) || node.closest('.visually-hidden')) continue;
            const range = document.createRange();
            range.selectNodeContents(node);
            const { left, right } = range.getBoundingClientRect();
            if (node.scrollWidth > node.clientWidth + 1 && getComputedStyle(node).display !== 'inline') found.push(`${when}: cut ${node.textContent}`);
            if (left < -0.5 || right > root.clientWidth + 0.5) found.push(`${when}: outside ${node.textContent}`);
            if (node.textContent.trim() === '' && node.matches('p, button:not([aria-label])')) found.push(`${when}: empty ${node.id}`);
          }
        };
        measure('results');
        const progressBox = document.querySelector('#progress');
        progressBox.hidden = false;
        document.querySelector('#actions').classList.add('waiting');
        const label = document.querySelector('#progress-label');
        label.textContent = document.title;
        document.querySelector('#progress-count').textContent = '20 / 20';
        measure('progress');
        const { bottom } = progressBox.querySelector('#cancel').getBoundingClientRect();
        if (bottom > document.querySelector('#actions').getBoundingClientRect().bottom) found.push('progress: taller than the buttons');
        progressBox.hidden = true;
        document.querySelector('#actions').classList.remove('waiting');
        return found;
      }, code);
      for (const problem of problems) cut.push(`${width} ${code} ${problem}`);
    }
  }
  check(`languages: ${languages.length} languages fit at 280, 320 and 400 pixels`, cut.length === 0, cut.slice(0, 6).join(' | '));
  await wide.context.close();

  const contrast = await open({ forcedColors: 'active', reducedMotion: 'reduce' });
  await ready(contrast);
  await contrast.click('#scan-page');
  await contrast.frame.fill('#expected', 'STOCK-4827');
  await contrast.picture('panel-forced-colors.png');
  const forced = await contrast.frame.evaluate(() => {
    const colour = (selector) => getComputedStyle(document.querySelector(selector)).backgroundColor;
    return [colour('.segments label:has(input:checked)'), colour('.segments label[data-profile="fast"]')];
  });
  check('themes: forced colors keep the chosen profile visible', forced[0] !== forced[1], forced.join(' '));
  await contrast.set({ pages: ['noise.png'] });
  await contrast.frame.click('#scan-page');
  await contrast.page.waitForTimeout(500);
  await contrast.picture('panel-forced-colors-scanning.png', PANEL.height);
  check('themes: with reduced motion the bar does not travel', await contrast.frame.evaluate(() => getComputedStyle(document.querySelector('#progress-bar span')).animationName) === 'breathe');
  await contrast.context.close();
}

// ------------------------------------------------------------------ scrolling
/**
 * How the panel scrolls. `boxes` are the elements a person could scroll by their style, besides the
 * page itself; `moving` the ones, page included, that do move; `ends` says that scrolling the page
 * shows the panel from its first pixel to its last one.
 */
const scrolling = (view) => view.evaluate(() => {
  const root = document.documentElement;
  const name = (node) => node.localName + (node.id ? `#${node.id}` : node.className ? `.${node.className}` : '');
  const scrolls = (node) => /auto|scroll/.test(`${getComputedStyle(node).overflowX} ${getComputedStyle(node).overflowY}`);
  const moves = (node, side) => {
    const before = node[side];
    node[side] = before + 1;
    if (node[side] === before) node[side] = before - 1;
    const moved = node[side] !== before;
    node[side] = before;
    return moved;
  };
  // A list of options scrolls in the browser's own window, not in the panel.
  const all = [...document.querySelectorAll('*')].filter((node) => node === root || !node.closest('select'));
  const candidates = all.filter((node) => node === root || scrolls(node));
  const main = document.querySelector('main');
  const at = window.scrollY;
  window.scrollTo(0, 0);
  const { top } = main.getBoundingClientRect();
  window.scrollTo(0, 1e6);
  const { bottom } = main.getBoundingClientRect();
  window.scrollTo(0, at);
  return {
    boxes: [...new Set(all.filter((node) => node !== root && scrolls(node)).map(name))],
    moving: [...new Set(candidates.filter((node) => moves(node, 'scrollTop')).map(name))],
    sideways: candidates.filter((node) => moves(node, 'scrollLeft')).map(name),
    ends: top === 0 && bottom < window.innerHeight + 1,
  };
});
const longText = `https://qrcode-ai.com/qr-code-scanner?${'section=7&'.repeat(200)}end`;
const long = await open({ longText });
await ready(long);
const measureScrolling = async (what, height, moving) => {
  for (const [theme, locale] of [['light', 'en-US'], ['dark', 'en-US'], ['light', 'ar-AE']]) {
    await long.frame.evaluate((given) => { window.__host.setTheme(given.theme); window.__host.setLocale(given.locale); }, { theme, locale });
    for (const width of [280, PANEL.width]) {
      await long.page.evaluate((size) => Object.assign(document.querySelector('#panel').style, { width: `${size.width}px`, height: `${size.height}px` }), { width, height });
      // Firefox gives the frame its new size a moment later: a measure taken at once sees the old one.
      await long.frame.waitForFunction((size) => window.innerWidth === size.width && window.innerHeight === size.height, { width, height });
      const measured = await scrolling(long.frame);
      check(`scrolling: ${what}, ${width} x ${height}, ${theme}, ${locale}`, same(measured, { boxes: [], moving, sideways: [], ends: true }), JSON.stringify(measured));
    }
  }
};
await measureScrolling('a short panel', 320, ['html']);
await measureScrolling('a tall panel', 1200, []);
await long.chooseFile('sheet.png', barcodeSheet(numbers));
await long.frame.fill('#expected', longText);
await long.frame.click('#report summary');
await long.frame.click('#compare-profiles summary');
check('scrolling: 16 codes, a very long text and the report are longer than ten panels', await long.frame.evaluate((text) => document.querySelector('main').offsetHeight > 10 * window.innerHeight
  && document.querySelector('#items .text').textContent === text && document.querySelector('#report-json').offsetHeight > window.innerHeight, longText));
await measureScrolling('very long results', PANEL.height, ['html']);
await long.context.close();

// ------------------------------------------------------------------ a scan that times out
const slow = await open({ timedOut: true });
await ready(slow);
for (const [profile, advice] of [['full', 'Try Fast.'], ['fast', 'Try Frame.'], ['frame', messages.en.tryLarger]]) {
  await slow.choose(profile);
  const { notices } = await slow.click('#scan-page');
  check(`states: a scan that times out in ${profile} advises something else`, notices.length === 1 && notices[0].closable
    && same(notices[0].lines.slice(0, 2), ['The scan timed out.', advice]), JSON.stringify(notices));
}
await slow.context.close();

// ------------------------------------------------------------------ a worker that cannot load
const offline = await open({ blockWorker: true });
await offline.frame.waitForSelector('#result[data-state="error"]', { state: 'attached', timeout: 60000 });
result = await offline.state();
check('states: a scanner that cannot load says so, with a close button', same(result.notices[0].lines, [messages.en.engineError, messages.en.retry])
  && result.notices[0].closable && !(await offline.frame.isDisabled('#scan-page')), JSON.stringify(result.notices));
result = await offline.click('#scan-page');
check('states: it says so again after a scan', result.state === 'error' && result.notices[0].lines[0] === messages.en.engineError);
offline.network.blockWorker = false;
result = await offline.click('#scan-page');
check('states: back online, the next scan works without reopening the panel', result.state === 'result' && same(result.items[0].rows, EXPECTED), result.state);
await offline.context.close();

// ------------------------------------------------------------------ the pictures of the README
if (scene) {
  const shown = await open({ viewport: { width: 1400, height: 900 }, deviceScaleFactor: 1.25 });
  await ready(shown);
  await shown.set({ pages: ['scene.png'] });
  await shown.frame.fill('#expected', scene.codes[0].text);
  const read = await shown.click('#scan-page');
  const wanted = scene.codes.map((code) => [code.symbology, code.text]).sort();
  check(`scene: the codes of ${scene.name} are read, and the first matches`, read.state === 'result'
    && same(read.items[0].rows, wanted) && await shown.frame.locator('.badge.match').count() === 1, JSON.stringify(read.items));
  // The page of the design in the space that the panel leaves, and the panel at its own width for
  // the whole height: the code that was read is whole.
  await shown.page.evaluate(({ picture, panel }) => {
    const design = document.createElement('div');
    Object.assign(design.style, { position: 'absolute', inset: `0 ${panel}px 0 0`,
      background: `url(${picture}) 34% center / auto 100%` });
    document.querySelector('#canvas').replaceWith(design);
    Object.assign(document.body.style, { height: '100vh', display: 'block', overflow: 'hidden' });
    Object.assign(document.querySelector('#panel').style, { position: 'absolute', top: '0', right: '0',
      width: `${panel}px`, height: '100vh', boxShadow: '0 0 36px rgb(0 0 0 / 35%)' });
  }, { picture: `data:image/jpeg;base64,${readFileSync(scenePath).toString('base64')}`, panel: PANEL.width });
  for (const name of ['light', 'dark']) {
    await shown.frame.evaluate((value) => {
      window.__host.setTheme(value);
      document.activeElement?.blur();
      scrollTo(0, 0);
    }, name);
    await shown.page.screenshot({ path: join(shots, `scene-${name}.png`), animations: 'disabled' });
  }
  await shown.context.close();
}

// ------------------------------------------------------------------ network and remove
check('network: every request is a file of the package or the SDK', requests.outside.length === 0
  && requests.files.every((name) => entries.has(name)) && requests.files.includes('scanner-worker.js')
  && requests.opened.length === 1, JSON.stringify({ outside: requests.outside, opened: requests.opened }));
check('network: no error in the page', errors.length === 0, errors.join(' | '));
const storage = await context.storageState();
check('remove: no cookie and no storage left behind', storage.cookies.length === 0
  && storage.origins.every((origin) => origin.localStorage.length === 0), JSON.stringify(storage));
await context.close();
check('remove: the page is closed', page.isClosed());
await browser.close();

facts.zip = zipPath;
facts.files_served = [...new Set(requests.files)].sort();
writeFileSync(join(out, 'run.json'), `${JSON.stringify(facts, null, 2)}\n`);
rmSync(stageDir, { recursive: true, force: true });
console.log(failures ? `${failures} check(s) failed` : `all ${facts.checks.length} checks passed`);
process.exit(failures ? 1 : 0);
