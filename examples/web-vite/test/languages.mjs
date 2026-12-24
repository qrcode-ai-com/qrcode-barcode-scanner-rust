// Opens the page in each of its languages, in a real browser, and writes down what it finds:
//
//   node languages.mjs URL OUT_DIR [--only TAG,TAG] [--channel NAME] [--lanes N] [--social]
//
// The languages are the files of ../texts, or those that --only names. Each page is opened by a
// browser that asks for another language, scans the parcel by itself, then every picture of its
// gallery, is given a file that is no image, and copies a text. OUT_DIR/languages.json then holds, for each page, its head, its links,
// its texts, the codes of each picture next to those it announces, the pictures it fetched, what it
// said at each step and what did not fit at 1280, 390 and 320 pixels. It judges
// nothing: scripts/check-demo-page.py --languages does. --social also writes the picture that a
// shared link shows, one for each language but English. Four pages are open at a time, or as many as
// --lanes says. Run it from a project that installed Playwright.
import { mkdir, readFile, readdir, writeFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { clipboard, codesOf, lastScan } from '../../test/page-checks.mjs';
import { socialCard } from './social.mjs';

const args = process.argv.slice(2);
const social = args.includes('--social');
if (social) args.splice(args.indexOf('--social'), 1);
const option = (name) => (args.includes(name) ? args.splice(args.indexOf(name), 2)[1] : undefined);
const channel = option('--channel');
const only = option('--only')?.split(',');
const lanes = Number(option('--lanes') ?? 4);
const [url, out] = args;
if (!url || !out) {
  console.error('usage: node languages.mjs URL OUT_DIR [--only TAG,TAG] [--channel NAME] [--lanes N] [--social]');
  process.exit(2);
}
const { chromium } = createRequire(join(process.cwd(), 'package.json'))('playwright');
const here = dirname(fileURLToPath(import.meta.url));
const texts = join(here, '../texts');
const languages = (await Promise.all((await readdir(texts)).filter((name) => name.endsWith('.json')).sort()
  .map(async (name) => JSON.parse(await readFile(join(texts, name), 'utf8')).language)))
  .filter(({ tag }) => only === undefined || only.includes(tag));

// What the page says of itself: its head, its links and every text a visitor reads or hears.
const facts = () => {
  const all = (selector, read) => [...document.querySelectorAll(selector)].map(read);
  const meta = (name) => document.querySelector(`meta[name="${name}"], meta[property="${name}"]`)?.content ?? null;
  const lines = [];
  const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  while (walker.nextNode()) {
    const node = walker.currentNode;
    const text = node.data.replace(/\s+/g, ' ').trim();
    if (/\p{L}/u.test(text) && !node.parentElement.closest('script, style, code, pre, textarea, .mono, .search-key')) lines.push(text);
  }
  for (const name of ['alt', 'aria-label', 'title', 'placeholder']) lines.push(...all(`[${name}]`, (node) => node.getAttribute(name).trim()).filter((text) => text !== ''));
  return {
    lang: document.documentElement.lang, direction: getComputedStyle(document.body).direction, title: document.title, h1: all('h1', (node) => node.textContent.trim()),
    description: meta('description'), social: { title: meta('og:title'), description: meta('og:description'), locale: meta('og:locale'), url: meta('og:url'), image: meta('og:image'), alt: meta('og:image:alt') },
    data: all('script[type="application/ld+json"]', (node) => JSON.parse(node.textContent)),
    canonical: all('link[rel="canonical"]', (node) => node.href),
    alternates: all('link[rel="alternate"][hreflang]', (node) => [node.hreflang, node.href]),
    links: all('a[href]', (node) => ({ text: node.textContent.trim(), href: node.href, hreflang: node.getAttribute('hreflang') })),
    lines: [...new Set(lines)],
  };
};
// What does not fit: the page itself when it scrolls sideways, each text that leaves the window and
// each box that is narrower than what it holds. A row to swipe may be longer than the window, and a
// decoded value on a small card ends in dots. A box one pixel wide speaks to a screen reader alone.
const misfits = () => {
  const found = document.documentElement.scrollWidth > window.innerWidth ? [`the page is ${document.documentElement.scrollWidth} px wide`] : [];
  const apart = '.offstage, .language-button, pre, .steps, [popover]:not(:popover-open), svg, figcaption code';
  const swiped = (node) => node.closest(apart) !== null || (window.innerWidth < 768 && node.closest('.gallery') !== null);
  const start = (node) => node.textContent.replace(/\s+/g, ' ').trim().slice(0, 40);
  const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  const range = document.createRange();
  while (walker.nextNode()) {
    const node = walker.currentNode;
    if (node.data.trim() === '' || swiped(node.parentElement)) continue;
    range.selectNodeContents(node);
    const { left, right, width } = range.getBoundingClientRect();
    if (width > 0 && (left < 8 || right > window.innerWidth - 8)) found.push(`text beyond the edge: ${start(node)}`);
  }
  for (const node of document.querySelectorAll('header *, main *:not(section), footer *')) {
    if (swiped(node) || node.querySelector('.gallery, .steps') || getComputedStyle(node).display === 'inline') continue;
    if (node.clientWidth > 1 && node.scrollWidth > node.clientWidth + 6) found.push(`${node.tagName.toLowerCase()} is too narrow: ${start(node)}`);
  }
  return found;
};

const browser = await chromium.launch({ channel });
const pages = [];
const waiting = [...languages.entries()];
// The pages load one after the other, up to the end of their first scan: a small test server drops
// requests that come at the same instant. The rest of their checks run side by side.
let door = Promise.resolve();
const inTurn = (load) => {
  const mine = door.then(load);
  door = mine.catch(() => {});
  return mine;
};
// In the first minutes after a deployment the host sometimes answers one address with an error page.
// Such an answer is asked for again, twice at most; an address that stays wrong keeps its status.
const visit = async (page, address) => {
  let answer = await page.goto(address);
  for (let tries = 1; tries <= 2 && !answer.ok(); tries += 1) {
    await page.waitForTimeout(tries * 5000);
    answer = await page.goto(address);
  }
  return answer;
};
const open = async () => {
  for (let next = waiting.shift(); next !== undefined; next = waiting.shift()) {
    const [place, { tag, folder }] = next;
    const opened = new URL(folder === '' ? './' : `${folder}/`, url).href;
    // A visitor whose browser asks for another language stays on the page that was opened.
    const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, locale: tag === 'en' ? 'fr-FR' : 'en-US', reducedMotion: 'reduce' });
    const page = await context.newPage();
    await page.addInitScript(clipboard());
    const fetched = new Set();
    page.on('request', (request) => { if (/\.(jpg|webp|png|svg)$/.test(new URL(request.url()).pathname)) fetched.add(request.url().replace(new URL('./', url).href, '')); });
    const [answer, scan] = await inTurn(async () => [await visit(page, opened), await lastScan(page, 0)])
      .catch((error) => { throw new Error(`${opened} did not scan its first picture: ${error.message}`); });
    const row = { tag, opened, status: answer.status() };
    // A heading keeps a name such as QR-Code on one line with a span, which is no part of its text.
    const raw = (await answer.text()).replace(/<\/?span[^>]*>/g, '');
    row.scan = { state: scan.state, summary: scan.summary, codes: scan.report ? codesOf(scan.report) : [] };
    row.landed = page.url();
    Object.assign(row, await page.evaluate(facts));
    row.in_html = [row.title, ...row.h1].every((text) => raw.includes(text.replaceAll('&', '&amp;')));

    await page.click('#detections .card .button:not(a)');
    await page.waitForFunction(() => document.getElementById('notice').textContent !== '');
    row.copied = await page.textContent('#notice');

    const count = () => page.evaluate(() => Number(document.getElementById('result').dataset.scan));
    let before;
    row.pictures = {};
    for (const name of await page.evaluate(() => [...document.querySelectorAll('.gallery [data-picture]')].map((node) => node.dataset.picture))) {
      before = await count();
      await page.click(`.gallery [data-picture="${name}"]`);
      const one = await lastScan(page, before);
      row.pictures[name] = { codes: one.report ? codesOf(one.report) : [], alt: await page.getAttribute('#preview-image', 'alt'),
        announced: await page.$$eval(`[data-scan-picture="${name}"] + div code`, (nodes) => nodes.map((node) => node.textContent)) };
      if (name === 'coffee') row.none = { state: one.state, summary: one.summary };
    }
    before = await count();
    await page.setInputFiles('#file', { name: 'notes.png', mimeType: 'image/png', buffer: Buffer.from('no image here') });
    const refused = await lastScan(page, before);
    row.refused = { state: refused.state, summary: refused.summary };

    // The menu of languages, from the keyboard alone: the names in sight, then those that are folded.
    await page.focus('.language-button');
    await page.keyboard.press('Enter');
    await page.waitForFunction(() => document.getElementById('languages').matches(':popover-open'), null, { timeout: 5000 });
    const reached = [];
    for (let stop = ''; reached.length < 2 * languages.length + 60; reached.push(stop)) {
      await page.keyboard.press('Tab');
      stop = await page.evaluate(() => {
        const node = document.activeElement;
        return node.closest('#languages') === null ? null : node.lang || node.tagName.toLowerCase();
      });
      if (stop === null) break;
      if (stop === 'summary') await page.keyboard.press('Enter');
    }
    row.menu = { reached, links: await page.$$eval('#languages a', (nodes) => nodes.map((node) => ({ text: node.textContent.trim(), lang: node.lang,
      href: node.href, current: node.getAttribute('aria-current'), folded: node.closest('details') !== null }))) };
    row.foot = await page.$$eval('.language-list a', (nodes) => nodes.map((node) => node.lang));
    await page.keyboard.press('Escape');

    // The pictures further down are fetched when they come near the window.
    await page.evaluate(async () => {
      for (const picture of document.images) { picture.scrollIntoView(); await picture.decode().catch(() => {}); }
      window.scrollTo(0, 0);
    });
    row.undrawn = await page.$$eval('img', (nodes) => nodes.filter((node) => !node.hidden && node.naturalWidth === 0).map((node) => node.src));
    row.fetched = [...fetched].sort();

    // Every fold is open, and the menu of languages too: each name must fit.
    await page.evaluate(() => {
      for (const fold of document.querySelectorAll('.more-languages')) fold.open = true;
      document.getElementById('languages').showPopover();
    });
    row.misfits = {};
    for (const width of [1280, 390, 320]) {
      await page.setViewportSize({ width, height: 800 });
      await page.waitForTimeout(150);
      row.misfits[width] = await page.evaluate(misfits);
    }
    await context.close();
    pages[place] = row;
    console.log(`${tag}  ${row.scan.summary} | ${row.none.summary} | ${row.copied}`);
    if (social && folder !== '') await socialCard(browser, opened, join(out, `social-card-${folder}.jpg`));
  }
};
try {
  await mkdir(out, { recursive: true });
  await Promise.all(Array.from({ length: lanes }, open));
  await writeFile(join(out, 'languages.json'), `${JSON.stringify({ site: url, pages }, null, 1)}\n`);
} finally {
  await browser.close();
}
