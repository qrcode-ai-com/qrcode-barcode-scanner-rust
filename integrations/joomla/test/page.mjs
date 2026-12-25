// The built module on a plain page, in Playwright's Chromium: what a visitor sees and does, on a
// computer that has no Docker. test/joomla.mjs holds the same package on a real Joomla site.
//
//   node test/page.mjs [--out build/page] [--headed]
//
// Run `npm run build` first. The layout, texts, stylesheet and scripts are the packaged ones
// (test/layout.mjs); the pages around them stand for templates:
//   start      one filled button, nothing else than the start area, no engine downloaded
//   result     the row with the picture and a mark on each code, one card per code, copy, the
//              link that never opens by itself, another reading mode, another image
//   many       five codes in one image, each with its mark and its card
//   problems   an image without a code, a cut file, a text file, an unsupported type, no clipboard
//   keyboard   the whole way with Tab, Enter and Escape alone; one polite live region
//   photo      a photo stored on its side: the mark is where the code is seen
//   colours    the template's button when its text can be read, ours when not; light and dark
//   room       320 px wide, 200 % zoom, twice the text size, right to left, a very long link
//   settings   forced colours and reduced motion
//   older      a layout copied from module 0.1.6 works with these scripts
// Exits 1 on the first failed check.
import { mkdirSync, readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';
import { encodePng } from '../scripts/bytes.mjs';
import { LANGUAGES, SAME_TEXTS, SOURCE } from '../scripts/languages.mjs';
import { language, markup, page as pageOf, scriptTexts, serve } from './layout.mjs';

const HERE = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const FIXTURES = resolve(HERE, '..', '..', 'fixtures');
const args = process.argv.slice(2);
const out = resolve(args.includes('--out') ? args[args.indexOf('--out') + 1] : join(HERE, 'build', 'page'));
const TEXTS = scriptTexts();
const TRANSLATED = LANGUAGES.filter((tag) => tag !== SOURCE && !SAME_TEXTS[tag]);

// The two codes of fixtures/symbology/mixed-code128-qr.png, case qr-and-code128 of
// fixtures/consumer-truth.json, sorted by symbology.
const MIXED = join(FIXTURES, 'symbology', 'mixed-code128-qr.png');
const EXPECTED = [['code128', 'STOCK-4827'], ['qr_code', 'https://qrc-ai.com/76xMa']];
const LINK = 'https://qrc-ai.com/76xMa';
const file = (name, mimeType, buffer) => ({ name, mimeType, buffer });
const BLANK = file('no-code.png', 'image/png', encodePng(320, 240, Buffer.alloc(320 * 240 * 4, 0xFF)));
const CUT = file('cut.png', 'image/png', readFileSync(MIXED).subarray(0, 4000));
const TEXT = file('notes.png', 'image/png', Buffer.from('this is text, not an image\n'));
const BMP = file('two.bmp', 'image/bmp', Buffer.from('BM this is a type the engine does not read'));

// Five codes of the fixtures and where they go on one image of 1000 x 700, with their texts.
const FIVE = [['clean/gen_v5_q.png', 20, 20], ['symbology/datamatrix.png', 440, 60], ['symbology/pdf417.png', 680, 400],
  ['symbology/ean13.png', 40, 500], ['symbology/code128.png', 480, 520]];
const TRUTH = JSON.parse(readFileSync(join(FIXTURES, 'consumer-truth.json'), 'utf8')).cases;

let checks = 0;
function check(condition, what, detail) {
  if (!condition) throw new Error(`FAIL ${what}${detail === undefined ? '' : `: ${JSON.stringify(detail)}`}`);
  checks += 1;
  console.log(`ok   ${what}`);
}
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);

// ------------------------------------------------------------------ the pages

const template = (rules) => `<style>body{margin:16px;font:16px/1.5 system-ui,sans-serif}${rules}</style>`;
const NAVY = '.btn{border-radius:4px;transition:all .3s}.btn-primary{background:#112855;color:#fff}';
// Real QR codes whose address looks like another one: a host in look-alike letters, a blank braille
// pattern in a host, and a user name that reads like a site.
const MISLEADING = {
  'look-alike host': { text: 'https://\u0440\u0430ypal.example/login', opens: 'xn--ypal-43d9g.example', picture: 'iVBORw0KGgoAAAANSUhEUgAAAIQAAACEAQAAAAB5P74KAAAAxUlEQVR42u1WQQoDQQySfiD//6U/sJrZHtpDKdjjysAMOUhi'
    + 'THahDxB35D0CYDSc8+ADn/glYp7Rssw+Gh7MUGP4UfIMwH/wgKms5NkjtfqkTYuyX8cAr6SKfOwiyqkIFU/sYz/CFxoek8SD'
    + 'PE1reIL4mVW/nEgYrtEodLbMAULX+JDrQCuNSh9XxHhnMmJlPqkqtlbp51S1C6idL1vHUDvvvtnmc9bO6oOWh7szxHo/52sh'
    + '1vvwGo96H6YqlHN6/xV8iTwB/qYND6oFUeEAAAAASUVORK5CYII=' },
  'blank braille pattern': { text: 'https://bank\u27E8U+2800\u27E9.example/', opens: null, picture: 'iVBORw0KGgoAAAANSUhEUgAAAIQAAACEAQAAAAB5P74KAAAAxElEQVR42u1WwQ3DQAizuoD339IbUOzrp3lUVd1nCNEhHhbB'
    + 'mAvmYsKdec8AIIcnGD1wtW8yi7MIpBbLQYOzEBCUoMSRFuYPOD5qHDvjVX/Cl63kK/yv8US/f5eQkuBONfWI5hzGa+rRCyBw'
    + 'Dc4ghGWoOxyuK0PU8E5XpHHHp5qf06F9Or2nDB8qdWGmVvFgxbttx8ecYUp9OWC2YrkP5+zWdv8cubPT6dHoDuKo36urr+nv'
    + 'C/lVtzfCV26dTu/3X8GHzBMvHwAcPFAocwAAAABJRU5ErkJggg==' },
  'user name': { text: 'https://bank.example@other.example/login', opens: null, picture: 'iVBORw0KGgoAAAANSUhEUgAAAJQAAACUAQAAAABdRz15AAAA/UlEQVR42u1WMQ4DMQiz+gH+/0v/gNpwQ6Vb2sbjRRlQBgsb'
    + 'A0HfDvG8/fIGoIAubth84X6+fRNetbEEVOXwHA8CAsiaMIJn5uIew1u+ITxDNla8gH4u6nUi9R3flAlf8SlfYRmnKBkD+k0N'
    + 'dAaZCf3sZ/mF5n2OR4NdJUFAP/etqEq9QqTfyr2mq7GQ0M+pie/iJfwsBT1aZBtWxH+1nVuZ/JyUMvOAcRuf81VXyM5SEC70'
    + 'ef/a0J874Lgenlf01ZTuyHzBKFidmKez32zoXtdk9httmY74z/tjipzRb/eR0dip/QY7cFAz+u1nZAd/ZL8R8z2I9MfzJ/z/'
    + '7Q3ujpFmRikQLgAAAABJRU5ErkJggg==' },
};

// A layout copied into a template from module 0.1.6: the reading mode above, no list role, and the
// whole result announced.
const older = markup().replace(/ {4}<p class="qrbs__controls" hidden>[\s\S]*?<\/p>\n/, '')
  .replace(' role="list"', '')
  .replace('    <div class="qrbs__result" data-qrbs="result" data-state="idle" data-scan="0">',
    `    <p class="qrbs__controls"><label for="old">Profile</label> <select id="old" data-qrbs="profile">
      <option value="full" selected>full</option><option value="fast">fast</option></select></p>
    <div class="qrbs__result" data-qrbs="result" data-state="idle" data-scan="0" aria-live="polite">`);
const PAGES = new Map(Object.entries({
  '/': pageOf(markup({ showReport: true }), { head: template(NAVY) }),
  '/two': pageOf(markup() + markup({ id: 8, profile: 'fast' }), { head: template(NAVY) }),
  '/credit': pageOf(markup({ showCredit: true }), { head: template(NAVY) }),
  '/plain': pageOf(markup(), { head: template('') }),
  '/pale': pageOf(markup(), { head: template('.btn-primary{background:#ffd21a;color:#fff;border-radius:0}') }),
  '/dark': pageOf(markup({ showCredit: true }), { head: template(`${NAVY}body{background:#141a30;color:#eef0ff}`) }),
  '/switch': pageOf(markup(), { head: template('html[data-bs-theme="dark"] body{background:#111;color:#eee}'
    + '.btn-primary{background:#0a7d4f;color:#fff}html[data-bs-theme="dark"] .btn-primary{background:#7be0b5;color:#062417}') }),
  '/rtl': pageOf(markup({ showCredit: true }), { head: template(NAVY), attributes: 'lang="ar" dir="rtl"' }),
  '/large': pageOf(markup({ showCredit: true, showReport: true }), { head: template(`${NAVY}html{font-size:200%}body{font-size:1rem}`) }),
  '/older': pageOf(older, { head: template(NAVY) }),
  ...Object.fromEntries(TRANSLATED.map((tag) => [`/${tag}`, pageOf(markup({ showCredit: true, tag }), { head: template(NAVY),
    attributes: `lang="${tag}" dir="${/^(ar|he)-/.test(tag) ? 'rtl' : 'ltr'}"` })])),
}));

// ------------------------------------------------------------------ in the page

const scanner = (page) => page.locator('[data-qrbs-root]').first();
const part = (page, name) => scanner(page).locator(`[data-qrbs="${name}"]`);

async function finished(page, before) {
  await page.waitForFunction((count) => {
    const root = document.querySelector('[data-qrbs-root]');
    const [result, report] = ['result', 'report'].map((name) => root.querySelector(`[data-qrbs="${name}"]`));
    return Number(result.dataset.scan) > count && report.dataset.scan === result.dataset.scan
      && ['result', 'empty', 'inconclusive', 'error'].includes(result.dataset.state);
  }, before, { timeout: 120000 });
  return page.evaluate(() => {
    const root = document.querySelector('[data-qrbs-root]');
    const at = (name) => root.querySelector(`[data-qrbs="${name}"]`);
    return { state: at('result').dataset.state, summary: at('summary').textContent,
      profile: at('report').dataset.profile, json: at('report').textContent,
      shown: [...root.querySelectorAll('.qrbs__detection')].map((row) => [row.dataset.symbology,
        row.querySelector('.qrbs__text').textContent]).sort() };
  });
}
const started = async (page) => Number(await part(page, 'result').getAttribute('data-scan'));
async function choose(page, path) {
  const before = await started(page);
  await part(page, 'file').setInputFiles(path);
  return finished(page, before);
}
const pictureDrawn = (page) => page.waitForFunction(() => !document.querySelector('[data-qrbs="picture"]').hidden
  && document.querySelectorAll('.qrbs__mark').length > 0, undefined, { timeout: 15000 });

/** The visible texts of the scanner under 4.5 to 1 on what is behind them, as the page draws them. */
const faintTexts = (page) => page.evaluate(() => {
  const parse = (value) => {
    const srgb = /^color\(srgb ([\d.e-]+) ([\d.e-]+) ([\d.e-]+)(?: \/ ([\d.e-]+))?\)$/.exec(value);
    if (srgb) return [...srgb.slice(1, 4).map((part) => Number(part) * 255), Number(srgb[4] ?? 1)];
    const parts = value.match(/[\d.]+/g).map(Number);
    return [...parts.slice(0, 3), parts[3] ?? 1];
  };
  const over = (front, back) => [0, 1, 2].map((i) => front[i] * front[3] + back[i] * (1 - front[3]));
  const light = (colour) => colour.slice(0, 3).map((value) => value / 255)
    .map((value) => (value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4))
    .reduce((sum, value, i) => sum + value * [0.2126, 0.7152, 0.0722][i], 0);
  const behind = (element) => {
    if (!element) return [255, 255, 255];
    const own = parse(getComputedStyle(element).backgroundColor);
    return own[3] === 1 ? own.slice(0, 3) : over(own, behind(element.parentElement));
  };
  const root = document.querySelector('[data-qrbs-root]');
  const faint = [];
  for (const element of root.querySelectorAll('p, span, label, strong, button, a, select, summary')) {
    const own = [...element.childNodes].some((node) => node.nodeType === 3 && node.textContent.trim());
    const box = element.getBoundingClientRect();
    if ((!own && element.localName !== 'select') || box.width < 2 || box.height < 2) continue;
    const back = behind(element);
    const [a, b] = [light(over(parse(getComputedStyle(element).color), back)), light(back)].sort((x, y) => y - x);
    const ratio = (a + 0.05) / (b + 0.05);
    if (ratio < 4.5) faint.push([element.className || element.localName, element.textContent.trim().slice(0, 30), Number(ratio.toFixed(2))]);
  }
  return faint;
});
const fill = (locator) => locator.evaluate((element) => getComputedStyle(element).backgroundColor);
const overflow = (page) => page.evaluate(() => {
  const root = document.querySelector('[data-qrbs-root]');
  const box = root.getBoundingClientRect();
  return [document.documentElement.scrollWidth - document.documentElement.clientWidth,
    ...[...root.querySelectorAll('*')].filter((element) => !element.closest('.qrbs__status, svg, pre, .qrbs__input'))
      .map((element) => element.getBoundingClientRect())
      .filter(({ width, left, right }) => width > 0 && (left < box.left - 1 || right > box.right + 1)).map(() => 'outside')];
});

// ------------------------------------------------------------------ the run

mkdirSync(out, { recursive: true });
const site = await serve(PAGES);
const browser = await chromium.launch({ headless: !args.includes('--headed') });
const opened = [];
const open = async (path, options = {}) => {
  const context = await browser.newContext({ viewport: { width: 640, height: 900 }, ...options });
  context.setDefaultTimeout(30000);
  const page = await context.newPage();
  const problems = [];
  page.on('pageerror', (error) => problems.push(error.message));
  const requests = [];
  page.on('request', (request) => requests.push(request.url()));
  await page.goto(`${site.origin}${path}`);
  await page.waitForSelector('[data-qrbs-ready="true"]');
  Object.assign(page, { problems, requests });
  opened.push(page);
  return page;
};
const close = async (page, what) => {
  check(page.problems.length === 0, `${what}: no script error`, page.problems);
  const elsewhere = page.requests.filter((url) => !url.startsWith(site.origin) && !/^(blob|data):/.test(url));
  check(elsewhere.length === 0, `${what}: no request to another server`, elsewhere);
  opened.splice(opened.indexOf(page), 1);
  await page.context().close();
};
let failed = false;
try {
  // ---------------------------------------------------------------- start and result
  // Without motion, so that a colour is read when it is final. Motion has its own checks below.
  const still = { reducedMotion: 'reduce' };
  let page = await open('/', { ...still, permissions: ['clipboard-read', 'clipboard-write'] });
  const buttons = scanner(page).locator('.qrbs__button:visible');
  check(same(await buttons.allInnerTexts(), ['Choose an image', 'Take a photo']), 'start: two buttons');
  check(await fill(buttons.nth(0)) === 'rgb(17, 40, 85)' && await fill(buttons.nth(1)) === 'rgba(0, 0, 0, 0)',
    'start: one is filled, the other quiet');
  for (const name of ['result', 'summary', 'profile', 'report', 'source']) {
    check(await part(page, name).isHidden(), `start: no ${name} yet`);
  }
  check(page.requests.every((url) => !url.endsWith('.wasm')), 'start: the engine is not downloaded with the page');
  const art = await scanner(page).locator('.qrbs__art').evaluate((svg) => ({ hidden: svg.getAttribute('aria-hidden'),
    width: svg.getBoundingClientRect().width, frame: getComputedStyle(svg.querySelector('.qrbs__art-frame')).stroke }));
  check(same(art, { hidden: 'true', width: 40, frame: 'rgb(17, 40, 85)' }),
    'start: a drawing of 40 px in the colour of the template, silent for screen readers', art);

  const popups = [];
  page.context().on('page', (popup) => popups.push(popup.url()));
  let seen = await choose(page, MIXED);
  check(seen.state === 'result' && same(seen.shown, EXPECTED), 'result: both codes, exact texts', seen.shown);
  check(seen.summary === '2 codes found', 'result: the number of codes in words', seen.summary);
  check(await part(page, 'drop').isHidden(), 'result: the start area gives its place to one row');
  await pictureDrawn(page);
  const share = await page.evaluate(() => document.querySelector('.qrbs__picture').getBoundingClientRect().width
    / document.querySelector('.qrbs__source').getBoundingClientRect().width);
  check(share > 0.35 && share < 0.42, 'result: the picture takes about two fifths of the row', share);
  check(await scanner(page).locator('.qrbs__detection').first().evaluate((item) =>
    item.getBoundingClientRect().bottom < innerHeight), 'result: the first code is in view under the picture');
  const row = await part(page, 'source').innerText();
  check(['2 codes found', 'Read in your browser, never uploaded', 'Read another image'].every((text) => row.includes(text)),
    'result: the row says how many, that nothing is uploaded, and offers another image', row);
  await pictureDrawn(page);
  // Each mark in the pixels of the file, held to the black of the two codes measured in it: the
  // QR code from (664, 118), 875 wide, and the bars from (96, 453) to (497, 666). The outline of the
  // QR code stands 70 pixels away on each side, to leave its empty margin free.
  const places = await page.evaluate((json) => {
    const image = document.querySelector('[data-qrbs="preview"]');
    const box = image.getBoundingClientRect();
    const scale = image.naturalWidth / box.width;
    const marks = [...document.querySelectorAll('.qrbs__mark')].map((mark) => mark.getBoundingClientRect());
    return Object.fromEntries(JSON.parse(json).detections.map(({ symbology }, index) => [symbology, [marks[index].x - box.x,
      marks[index].y - box.y, marks[index].width, marks[index].height].map((value) => Math.round(value * scale))]));
  }, seen.json);
  check([594, 48, 1015, 1015].every((value, index) => Math.abs(places.qr_code[index] - value) <= 20),
    'result: the outline of the QR code stands just around it, to 20 pixels of a picture of 1666', places);
  const [left, top, across, down] = places.code128;
  check(Math.abs(left - 96) <= 25 && Math.abs(left + across - 497) <= 25 && top >= 453 && top + down <= 666,
    'result: the line of the barcode goes from its first bar to its last, inside the bars', places);
  const drawn = await scanner(page).evaluate((root) => {
    const line = root.querySelector('.qrbs__mark--line');
    const id = /url\("?#(.+?)"?\)/.exec(line.querySelector('.qrbs__line').getAttribute('stroke'))[1];
    return { dots: line.querySelector('.qrbs__dot').getAttribute('d').split('M').length - 1,
      colours: [...document.getElementById(id).children].map((stop) => getComputedStyle(stop).stopColor) };
  });
  check(drawn.dots === 2 && new Set(drawn.colours).size === 2, 'result: the line is a gradient with a dot at each end', drawn);
  const card = scanner(page).locator('.qrbs__detection[data-symbology="qr_code"]');
  check(await card.locator('.qrbs__meta').innerText() === 'QR Code · Link', 'result: a card names the format and the kind');
  check(await card.locator('.qrbs__text strong').innerText() === 'qrc-ai.com', 'result: the site of the link is in bold');
  const link = card.locator('a');
  check(await link.getAttribute('href') === LINK && await link.getAttribute('rel') === 'noopener noreferrer nofollow'
    && await link.getAttribute('target') === '_blank', 'result: Open link leads to the decoded address');
  const copy = card.locator('.qrbs__copy');
  const [wide, colour] = [(await copy.boundingBox()).width, await fill(copy)];
  check(colour === 'rgb(17, 40, 85)' || colour === 'rgb(15, 34, 73)', 'result: Copy text is filled', colour);
  await copy.click();
  await page.waitForFunction((text) => document.querySelector('.qrbs__copy--done')?.textContent === text, TEXTS.copied);
  check(await page.evaluate(() => navigator.clipboard.readText()) === LINK, 'result: the exact text is on the clipboard');
  check(Math.abs((await copy.boundingBox()).width - wide) < 0.5, 'result: Copied does not move the button beside it');
  await page.waitForFunction((text) => !document.querySelector('.qrbs__copy--done')
    && document.querySelector('.qrbs__copy').textContent === text, TEXTS.copy, { timeout: 10000 });
  check(true, 'result: Copy text comes back');
  check(popups.length === 0 && page.url() === `${site.origin}/`, 'result: the link did not open by itself', popups);

  // Another reading mode, under the results.
  const [list, mode] = [await part(page, 'detections').boundingBox(), await part(page, 'profile').boundingBox()];
  check(mode.y > list.y + list.height, 'mode: the choice is under the results');
  check(same(await part(page, 'profile').locator('option').allInnerTexts(), ['Thorough, for difficult images',
    'Fast, for clear images', 'Quickest, for very clear images']), 'mode: three plain names');
  check(await part(page, 'profile').evaluate((select) => getComputedStyle(select).fontSize
    === getComputedStyle(document.body).fontSize), 'mode: the type size of the page');
  for (const profile of ['fast', 'frame']) {
    const before = await started(page);
    await part(page, 'profile').selectOption(profile);
    seen = await finished(page, before);
    check(seen.profile === profile && same(seen.shown, EXPECTED), `mode: ${profile} reads the same image again`, seen);
  }
  check(await scanner(page).locator('details').isVisible(), 'mode: the full report shows once there is one');

  // Another image: back to the start, nothing of the last one left.
  await part(page, 'again').click();
  check(await part(page, 'drop').isVisible() && await part(page, 'source').isHidden()
    && await part(page, 'profile').isHidden(), 'again: the start area is back, alone');
  check(await scanner(page).evaluate((root) => root.querySelectorAll('.qrbs__detection, .qrbs__mark, img[src]').length === 0
    && root.querySelector('[data-qrbs="report"]').textContent === ''), 'again: no code, picture or report is left');
  check(await part(page, 'file').evaluate((input) => input === document.activeElement), 'again: the keyboard is on Choose an image');

  // Dropped on the start area, then on the results.
  for (const target of ['drop', 'source']) {
    const before = await started(page);
    const transfer = await page.evaluateHandle((bytes) => {
      const data = new DataTransfer();
      data.items.add(new File([Uint8Array.from(bytes)], 'dropped.png', { type: 'image/png' }));
      return data;
    }, [...readFileSync(MIXED)]);
    await part(page, target).dispatchEvent('drop', { dataTransfer: transfer });
    check(same((await finished(page, before)).shown, EXPECTED), `drop: an image dropped on the ${target} area is read`);
  }
  await close(page, 'result');

  // ---------------------------------------------------------------- many codes
  page = await open('/plain', still);
  const five = file('five.png', 'image/png', Buffer.from(await page.evaluate(async (pictures) => {
    const canvas = new OffscreenCanvas(1000, 700);
    const context = canvas.getContext('2d');
    context.fillStyle = '#fff';
    context.fillRect(0, 0, 1000, 700);
    for (const [bytes, x, y] of pictures) {
      context.drawImage(await createImageBitmap(new Blob([Uint8Array.from(bytes)])), x, y);
    }
    return [...new Uint8Array(await (await canvas.convertToBlob({ type: 'image/png' })).arrayBuffer())];
  }, FIVE.map(([path, x, y]) => [[...readFileSync(join(FIXTURES, path))], x, y]))));
  seen = await choose(page, five);
  await pictureDrawn(page);
  const wanted = FIVE.map(([path]) => TRUTH.find((entry) => entry.file === path).contents[0])
    .map(({ symbology, text }) => [symbology, text]).sort();
  check(same(seen.shown, wanted) && seen.summary === '5 codes found', 'many: five codes, five cards, exact texts', seen.shown);
  check(await scanner(page).locator('.qrbs__mark').count() === 5, 'many: five marks');
  await close(page, 'many');

  // ---------------------------------------------------------------- problems
  page = await open('/', still);
  for (const [input, state, key, offered] of [[BLANK, 'empty', 'empty', true], [CUT, 'error', 'unreadable', false],
    [BMP, 'error', 'unsupported', false], [TEXT, 'error', 'unreadable', false]]) {
    seen = await choose(page, input);
    check(seen.state === state && seen.summary === TEXTS[key] && seen.shown.length === 0, `problems: ${input.name} gives the ${key} message`, seen);
    check(/\. (Try|Choose|Reload) /.test(seen.summary), `problems: ${input.name}: the message says what to do next`);
    await page.waitForFunction(() => getComputedStyle(document.querySelector('[data-qrbs="again"]')).backgroundColor === 'rgb(17, 40, 85)');
    check(await scanner(page).locator('.qrbs__privacy').isVisible() === offered,
      `problems: ${input.name}: ${offered ? 'says' : 'does not say'} that the image was read`);
    check(await part(page, 'profile').isVisible() === offered, `problems: ${input.name}: another mode is ${offered ? '' : 'not '}offered`);
  }
  check(await part(page, 'picture').isHidden(), 'problems: a refused file leaves no older picture');
  check(['loadFailed', 'scanFailed', 'inconclusive'].every((key) => / (Try|Reload) /.test(TEXTS[key])),
    'problems: the other messages say what to do next too');
  // A page without a clipboard, as every page without https is.
  await page.evaluate(() => { Object.defineProperty(navigator, 'clipboard', { value: undefined }); });
  await choose(page, MIXED);
  await scanner(page).locator('.qrbs__detection[data-symbology="qr_code"] .qrbs__copy').click();
  await page.getByRole('button', { name: TEXTS.copyFailed }).waitFor();
  check(await page.evaluate(() => String(getSelection())) === LINK, 'problems: without a clipboard, the text is selected');
  await close(page, 'problems');

  // ---------------------------------------------------------------- the keyboard and screen readers
  page = await open('/');
  const said = page.locator('[role="status"]');
  check(await scanner(page).evaluate((root) => root.querySelectorAll('[aria-live], output, [role="status"], [role="alert"], [role="log"]').length) === 1,
    'keyboard: one live region');
  const focused = () => page.evaluate(() => {
    const { activeElement: element } = document;
    const ring = getComputedStyle(element.closest('.qrbs__button') ?? element);
    return { name: element.closest('label')?.innerText.trim() ?? element.dataset.qrbs ?? element.innerText,
      ring: ring.outlineStyle === 'solid' && parseFloat(ring.outlineWidth) >= 2 };
  });
  // Listen before the keys: the browser needs a moment before it hands its file window to the test.
  const choosing = page.waitForEvent('filechooser');
  choosing.catch(() => {});
  await page.keyboard.press('Tab');
  check(same(await focused(), { name: 'Choose an image', ring: true }), 'keyboard: Tab reaches Choose an image, with a ring', await focused());
  await page.keyboard.press('Enter');
  const chooser = await choosing;
  const before = await started(page);
  await chooser.setFiles(MIXED);
  await finished(page, before);
  const order = [await focused()];
  for (let step = 0; step < 4; step += 1) {
    await page.keyboard.press('Tab');
    order.push(await focused());
  }
  check(same(order.map(({ name }) => name), ['again', TEXTS.copy, TEXTS.openLink, TEXTS.copy, 'profile'])
    || same(order.map(({ name }) => name), ['again', TEXTS.copy, TEXTS.copy, TEXTS.openLink, 'profile']),
  'keyboard: after a scan, Tab goes from the row through the cards to the reading mode', order);
  check(order.every(({ ring }) => ring), 'keyboard: each stop shows its ring', order);
  await said.filter({ hasText: '2 codes found' }).waitFor({ state: 'attached' });
  check(true, 'keyboard: the live region says the number of codes');
  const names = await scanner(page).ariaSnapshot();
  check(/list:\n\s+- listitem:/.test(names) && names.includes(`button "${TEXTS.copy}"`) && names.includes(`link "${TEXTS.openLink}"`)
    && names.includes(`img "${TEXTS.preview}"`) && names.includes('combobox "Not the right result? Try another reading mode:"'),
  'keyboard: every control has its name', names);
  const described = await scanner(page).locator('.qrbs__copy').first().evaluate((button) =>
    document.getElementById(button.getAttribute('aria-describedby')).textContent);
  check(EXPECTED.some(([, text]) => text === described), 'keyboard: Copy text is described by its own code', described);
  // The full report scrolls in its own box: the keyboard goes into it, and hears its title.
  await page.keyboard.press('Tab');
  const title = (await focused()).name;
  await page.keyboard.press('Enter');
  await page.keyboard.press('Tab');
  const box = await page.evaluate(() => { const { activeElement: element } = document;
    return { part: element.dataset.qrbs, role: element.getAttribute('role'), label: element.getAttribute('aria-label'),
      own: element.tabIndex, scrolls: element.scrollHeight > element.clientHeight }; });
  check(same(box, { part: 'report', role: 'region', label: title, own: 0, scrolls: true }) && (await focused()).ring,
    'keyboard: the full report opens with Enter, and Tab enters its box, named and with a ring', { title, box });
  await close(page, 'keyboard');

  page = await open('/two');
  check(await page.evaluate(() => { const ids = [...document.querySelectorAll('[id]')].map(({ id }) => id); return ids.length === new Set(ids).size; }),
    'two modules: no id is used twice');
  check(await page.locator('[data-qrbs="profile"]').nth(1).inputValue() === 'fast', 'two modules: each keeps its own reading mode');
  await close(page, 'two modules');

  // ---------------------------------------------------------------- addresses made to mislead
  page = await open('/');
  for (const [name, { picture, text, opens }] of Object.entries(MISLEADING)) {
    await choose(page, file(`${name}.png`, 'image/png', Buffer.from(picture, 'base64')));
    const card = await scanner(page).locator('.qrbs__detection').evaluate((row) => {
      const link = row.querySelector('.qrbs__open');
      return { shown: row.querySelector('.qrbs__text').textContent, bold: row.querySelector('.qrbs__text strong')?.textContent ?? null,
        opens: row.querySelector('.qrbs__opens')?.textContent ?? null, link: link && new URL(link.href).hostname,
        described: link && link.getAttribute('aria-describedby').split(' ').map((id) => document.getElementById(id).textContent).join(' ') };
    });
    const site = opens && `${TEXTS.opens} ${opens}`;
    check(same(card, { shown: text, bold: null, opens: site, link: opens, described: opens && `${text} ${site}` }),
      `misleading: ${name}: ${opens ? 'the card names the site the link opens' : 'the text is not a link'}`, card);
    const faint = await faintTexts(page);
    check(faint.length === 0, `misleading: ${name}: every text passes 4.5 to 1`, faint);
  }
  await close(page, 'misleading');

  // ---------------------------------------------------------------- a photo stored on its side
  page = await open('/');
  // The mixed picture in the top left quarter of a larger one, as a JPEG file.
  const stored = Buffer.from(await page.evaluate(async (bytes) => {
    const picture = await createImageBitmap(new Blob([Uint8Array.from(bytes)]));
    const canvas = new OffscreenCanvas(picture.width * 2, picture.height * 2);
    const context = canvas.getContext('2d');
    context.fillStyle = '#fff';
    context.fillRect(0, 0, canvas.width, canvas.height);
    context.drawImage(picture, 0, 0);
    return [...new Uint8Array(await (await canvas.convertToBlob({ type: 'image/jpeg', quality: 0.95 })).arrayBuffer())];
  }, [...readFileSync(MIXED)]));
  const turned = (orientation) => file(`turned-${orientation}.jpg`, 'image/jpeg', Buffer.concat([stored.subarray(0, 2),
    Buffer.from([0xFF, 0xE1, 0, 34]), Buffer.from('Exif\0\0MM\0*\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01', 'latin1'),
    Buffer.from([0, orientation, 0, 0, 0, 0, 0, 0]), stored.subarray(2)]));
  // Which quarter of the picture the visitor sees holds the codes.
  for (const [orientation, right, below] of [[1, false, false], [3, true, true], [6, true, false], [8, false, true]]) {
    seen = await choose(page, turned(orientation));
    check(same(seen.shown, EXPECTED), `photo: orientation ${orientation}: both codes are read`, seen.shown);
    await pictureDrawn(page);
    const quarters = await page.evaluate(() => {
      const box = document.querySelector('[data-qrbs="preview"]').getBoundingClientRect();
      return [...document.querySelectorAll('.qrbs__mark')].map((mark) => mark.getBoundingClientRect())
        .map((mark) => [mark.x + mark.width / 2 > box.x + box.width / 2, mark.y + mark.height / 2 > box.y + box.height / 2]);
    });
    check(quarters.length === 2 && quarters.every((quarter) => same(quarter, [right, below])),
      `photo: orientation ${orientation}: the marks are where the codes are seen`, quarters);
  }
  await close(page, 'photo');

  // ---------------------------------------------------------------- the colours of the template
  const main = (target) => scanner(target).locator('.qrbs__button').first();
  for (const [path, from, scheme, background, corner] of [['/', 'page', 'light', 'rgb(17, 40, 85)', '4px'],
    ['/plain', 'own', 'light', 'rgb(106, 79, 216)', '8px'], ['/pale', 'own', 'light', 'rgb(106, 79, 216)', '0px'],
    ['/dark', 'own', 'dark', 'rgb(169, 139, 255)', '4px']]) {
    page = await open(path, still);
    const look = await main(page).evaluate((button) => ({ from: button.closest('.qrbs').dataset.qrbsColours,
      scheme: button.closest('.qrbs').dataset.qrbsScheme, background: getComputedStyle(button).backgroundColor,
      corner: getComputedStyle(button).borderTopLeftRadius }));
    check(same(look, { from, scheme, background, corner }), `colours: ${path}: ${from === 'page' ? 'the button of the template' : 'our own colours'}`, look);
    let faint = await faintTexts(page);
    check(faint.length === 0, `colours: ${path}: every text of the start passes 4.5 to 1`, faint);
    await choose(page, MIXED);
    await scanner(page).locator('.qrbs__copy').first().hover();
    faint = await faintTexts(page);
    check(faint.length === 0, `colours: ${path}: every text of the results passes 4.5 to 1`, faint);
    await scanner(page).screenshot({ path: join(out, `colours${path === '/' ? '' : `-${path.slice(1)}`}.png`) });
    await close(page, `colours ${path}`);
  }
  page = await open('/switch', still);
  check(await fill(main(page)) === 'rgb(10, 125, 79)', 'colours: a template with two themes, in its light one');
  await page.evaluate(() => { document.documentElement.dataset.bsTheme = 'dark'; });
  await page.waitForFunction(() => document.querySelector('.qrbs').dataset.qrbsScheme === 'dark');
  check(await fill(main(page)) === 'rgb(123, 224, 181)', 'colours: the scanner follows when the visitor changes the theme');
  await close(page, 'colours /switch');

  // ---------------------------------------------------------------- room
  const long = `https://example.com/${'a-very-long-address-without-a-space'.repeat(12)}`;
  for (const [label, path, options] of [['320 px', '/credit', { viewport: { width: 320, height: 700 } }],
    ['200 % zoom of 640 px', '/credit', { viewport: { width: 320, height: 450 }, deviceScaleFactor: 2 }],
    ['twice the text size at 640 px', '/large', {}], ['twice the text size at 320 px', '/large', { viewport: { width: 320, height: 700 } }],
    ['right to left at 320 px', '/rtl', { viewport: { width: 320, height: 700 } }]]) {
    page = await open(path, options);
    check(same(await overflow(page), [0]), `room: ${label}: the start fits`, await overflow(page));
    await choose(page, MIXED);
    await pictureDrawn(page);
    const above = await page.evaluate(() => {
      const [image, about] = ['.qrbs__preview', '.qrbs__about'].map((name) => document.querySelector(name).getBoundingClientRect());
      return image.bottom <= about.top && image.width > 0.75 * document.querySelector('.qrbs__source').clientWidth;
    });
    check(above, `room: ${label}: the picture is above the text, as wide as its height allows`);
    await page.evaluate((text) => { document.querySelector('.qrbs__text').textContent = text; }, long);
    check(same(await overflow(page), [0]), `room: ${label}: the results fit, with a very long link`, await overflow(page));
    await close(page, `room ${label}`);
  }
  for (const tag of TRANSLATED) {
    const texts = scriptTexts(language(tag));
    page = await open(`/${tag}`, { viewport: { width: 320, height: 700 } });
    const start = await overflow(page);
    const chosen = await choose(page, MIXED);
    await pictureDrawn(page);
    const copy = await scanner(page).locator('.qrbs__copy').first().innerText();
    check(same([start, await overflow(page)], [[0], [0]]), `${tag}: the start and the results fit at 320 px`, [start, await overflow(page)]);
    check(same(chosen.shown, EXPECTED) && chosen.summary === texts.counts[1] && copy === texts.copy,
      `${tag}: both codes are read, and the page says so in this language`, chosen.summary);
    if (['fr-FR', 'ja-JP', 'ar-AA'].includes(tag)) await scanner(page).screenshot({ path: join(out, `language-${tag}.png`) });
    await close(page, tag);
  }
  page = await open('/rtl');
  await choose(page, MIXED);
  await pictureDrawn(page);
  const sides = await scanner(page).evaluate((root) => {
    const text = root.querySelector('[data-symbology="qr_code"] .qrbs__text');
    const range = document.createRange();
    range.selectNodeContents(text);
    const [box, letters, picture, about] = [text, range, root.querySelector('.qrbs__picture'), root.querySelector('.qrbs__about')]
      .map((node) => node.getBoundingClientRect());
    return { direction: getComputedStyle(text).direction, right: Math.abs(box.right - letters.right) < 2, picture: picture.left > about.left };
  });
  check(same(sides, { direction: 'ltr', right: true, picture: true }),
    'right to left: the address reads left to right at the right edge, after the picture', sides);
  await scanner(page).screenshot({ path: join(out, 'right-to-left.png') });
  await close(page, 'right to left');

  // ---------------------------------------------------------------- the visitor's settings
  page = await open('/', { forcedColors: 'active' });
  const edges = () => scanner(page).locator('.qrbs__button:visible').evaluateAll((all) => all.map((button) => {
    const style = getComputedStyle(button);
    return style.borderTopStyle === 'solid' && parseFloat(style.borderTopWidth) >= 1 && style.borderTopColor !== style.backgroundColor;
  }));
  check((await edges()).every(Boolean), 'forced colours: every button of the start has its edge');
  await choose(page, MIXED);
  await pictureDrawn(page);
  check((await edges()).length === 4 && (await edges()).every(Boolean), 'forced colours: every button of the results has its edge');
  await scanner(page).screenshot({ path: join(out, 'forced-colours.png') });
  await close(page, 'forced colours');
  for (const [reducedMotion, moves] of [['no-preference', true], ['reduce', false]]) {
    page = await open('/', { reducedMotion });
    await page.evaluate(() => {
      window.moved = 0;
      document.addEventListener('animationstart', () => { window.moved += 1; }, true);
      document.addEventListener('transitionrun', () => { window.moved += 1; }, true);
    });
    // An image held over the scanner opens the frame of the drawing a little.
    const held = await page.evaluateHandle(() => {
      const data = new DataTransfer();
      data.items.add(new File(['x'], 'held.png', { type: 'image/png' }));
      return data;
    });
    await scanner(page).dispatchEvent('dragover', { dataTransfer: held });
    await page.waitForTimeout(400);
    const frame = await scanner(page).locator('.qrbs__art-frame').evaluate((path) => getComputedStyle(path).transform);
    check(frame === (moves ? 'matrix(1.14, 0, 0, 1.14, 0, 0)' : 'none'), `motion: ${reducedMotion}: the drawing ${moves ? 'opens' : 'stays still'} under a held image`, frame);
    await choose(page, MIXED);
    await scanner(page).locator('.qrbs__copy').first().hover();
    await page.waitForTimeout(400);
    const count = await page.evaluate(() => window.moved);
    check(count > 0 === moves, `motion: ${reducedMotion}: ${moves ? 'small motion' : 'nothing moves'}`, count);
    await close(page, `motion ${reducedMotion}`);
  }

  // ---------------------------------------------------------------- a layout copied from 0.1.6
  page = await open('/older');
  seen = await choose(page, MIXED);
  await pictureDrawn(page);
  check(same(seen.shown, EXPECTED) && seen.summary === '2 codes found', 'older layout: the row, the picture and the cards', seen);
  check(await scanner(page).evaluate((root) => root.querySelectorAll('[aria-live], [role="status"]').length) === 1, 'older layout: one live region');
  await close(page, 'older layout');
  console.log(`${checks} checks passed`);
} catch (error) {
  failed = true;
  console.error(error.message);
  for (const [index, left] of opened.entries()) {
    await left.screenshot({ path: join(out, `failure-${index}.png`), fullPage: true }).catch(() => {});
  }
} finally {
  await browser.close();
  await site.close();
}
process.exit(failed ? 1 : 0);
