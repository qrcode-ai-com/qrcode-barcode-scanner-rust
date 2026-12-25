// What the two demo pages share, checked in a real browser. examples/codepen/test/pen.mjs and
// examples/web-vite/test/page.mjs call it, each with its own address, then add their own checks.
//
// With the published engine:
//   1. The first picture of the gallery is scanned by itself; its cards, its outlines and the frame
//      around its bars are right, and nothing is asked of a decoded address before Open is pressed.
//   2. Every picture of the gallery gives the codes that scenes.json states, at one press. Its last
//      picture holds none, and the page says so.
//   3. The three searches, by their buttons and by the #profile list, and their comparison.
//   4. A dropped file, a pasted image, an image without a code, a file that is no image, a photo
//      that its EXIF tag turns.
// With a stand-in for the engine, which answers what a check needs, when it needs it:
//   5. The beam runs while a scan runs and at no other time; with reduced motion nothing moves.
//   6. Each kind of content has its card; decoded text stays text; only a whole http or https
//      address gets Open.
//   7. A card and its outline light up together, both ways; Copy says what it did.
//   8. A preview that answers with a web page in place of a picture is told as a picture that did
//      not load.
//   9. The scanner fits the window of a desktop, and the parts are in order on a phone.
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';

export const PARCEL = ['code128:STOCK-4827', 'qr_code:https://qrc-ai.com/76xMa'];
// The four corners of the bars of each barcode of the gallery, read by eye on an enlarged picture, in
// the order of the cards. The page measures its frames: these tell whether they are right.
const BARS = { parcel: [[[282, 603], [814, 633], [810, 705], [280, 674]]],
  drink: [[[816, 470], [1204, 470], [1204, 610], [816, 610]]],
  market: [[[322, 146], [575, 144], [575, 235], [322, 237]], [[1064, 568], [1305, 566], [1305, 651], [1064, 652]]] };

// A place where a check writes the clipboard, in place of the one of the machine it runs on.
// refuse: 'api' leaves only the older copy command, 'all' refuses that one too.
export const clipboard = (refuse = '') => `(() => {
  window.copied = [];
  Object.defineProperty(navigator, 'clipboard', { value: {
    writeText: (text) => {
      if (${JSON.stringify(refuse)} !== '') return Promise.reject(new Error('refused here'));
      window.copied.push(text);
      return Promise.resolve();
    },
    read: () => window.held ? Promise.resolve(window.held) : Promise.reject(new Error('refused here')),
  } });
  document.execCommand = () => {
    if (${JSON.stringify(refuse)} === 'all') return false;
    const clipboardData = new DataTransfer();
    document.dispatchEvent(new ClipboardEvent('copy', { clipboardData, bubbles: true, cancelable: true }));
    window.copied.push(clipboardData.getData('text/plain'));
    return true;
  };
})()`;

// A stand-in for the scanner worker of either page: it answers window.answer, once window.held is
// not true.
const standIn = (report) => `(() => {
  window.answer = ${JSON.stringify(report)};
  window.waiting = [];
  window.release = () => { window.hold = false; for (const go of window.waiting.splice(0)) go(); };
  window.Worker = class {
    postMessage({ id, type }) {
      const reply = type === 'load' ? { id, ok: true, version: 'stand-in' } : { id, ok: true, report: window.answer, ms: 12 };
      const go = () => setTimeout(() => this.onmessage({ data: reply }), 0);
      if (type !== 'load' && window.hold) window.waiting.push(go); else go();
    }
    terminate() {}
  };
})()`;

export const reportOf = (detections, more = {}) => ({ detections,
  trace: { budget_exhausted: false, saturation: { reads: false, detections: false } }, versions: { scanner: 'stand-in' }, ...more });
const TWO = reportOf([
  { symbology: 'qr_code', content: { text: 'https://example.com/a' }, payload: { kind: 'url' },
    occurrences: [{ geometry: { kind: 'quad', points: [{ x: 760, y: 300 }, { x: 940, y: 300 }, { x: 940, y: 500 }, { x: 760, y: 500 }] } }] },
  { symbology: 'code128', content: { text: 'A-1' }, payload: { kind: 'text' },
    occurrences: [{ geometry: { kind: 'segment', points: [{ x: 20, y: 20 }, { x: 40, y: 20 }] } }] },
]);

export const codesOf = (report) => report.detections.map((row) => `${row.symbology}:${row.content.text}`).sort();
const same = (one, other) => JSON.stringify(one) === JSON.stringify(other);
export const scanCount = (page) => page.evaluate(() => Number(document.getElementById('result').dataset.scan));

// The scan after number `before`, once it has ended.
export async function lastScan(page, before) {
  await page.waitForFunction((count) => {
    const result = document.getElementById('result');
    return Number(result.dataset.scan) > count && !['scanning', 'loading', 'ready'].includes(result.dataset.state);
  }, before, { timeout: 120000 });
  return page.evaluate(() => {
    const result = document.getElementById('result');
    const json = document.getElementById('report-json').textContent;
    return { state: result.dataset.state, error: result.dataset.error ?? null, code: result.dataset.code ?? null,
      summary: document.getElementById('summary').textContent, report: json ? JSON.parse(json) : null };
  });
}

export const cards = (page) => page.evaluate(() => [...document.querySelectorAll('#detections > li')].map((card) => ({
  title: card.querySelector('h3').textContent, format: card.querySelector('.symbology').textContent,
  text: card.querySelector('.value')?.textContent ?? null, elements: card.querySelector('.value')?.childElementCount ?? 0,
  scrolls: card.querySelector('.value')?.tabIndex === 0,
  fields: [...card.querySelectorAll('.fields > div')].map((row) => [row.children[0].textContent, row.children[1].textContent]),
  copies: [...card.querySelectorAll('button.copy')].map((button) => button.textContent),
  open: [...card.querySelectorAll('a')].map((link) => ({ href: link.getAttribute('href'), target: link.target,
    rel: link.rel, label: link.firstChild.textContent })),
  mark: card.querySelector('.card-actions > .mark[alt=""]')?.naturalWidth > 0,
})));

// The outlines, in pixels of the image, and whether their layer covers it.
const outlines = (page) => page.evaluate(() => {
  const image = document.getElementById('preview-image').getBoundingClientRect();
  const layer = document.getElementById('outlines').getBoundingClientRect();
  return {
    viewBox: document.getElementById('outlines').getAttribute('viewBox'),
    covers: ['left', 'top', 'width', 'height'].every((key) => Math.abs(image[key] - layer[key]) < 1),
    shapes: [...document.querySelectorAll('#outlines .edge')].map((edge) => edge.getAttribute('points')
      .split(' ').map((point) => point.split(',').map(Number))),
  };
});

// How far a frame stands from a code, given the four corners of both: { along, across }, the least and
// the most of each, in pixels of the picture. `along` is counted along the first side.
function clearance(frame, corners) {
  const unit = (from, to) => { const d = [to[0] - from[0], to[1] - from[1]]; const l = Math.hypot(...d); return d.map((value) => value / l); };
  const [u, v] = [unit(corners[0], corners[1]), unit(corners[0], corners[3])];
  const gaps = corners.map((corner, index) => {
    const d = [0, 1].map((axis) => (frame?.[index]?.[axis] ?? 0) - corner[axis]);
    return [(d[0] * u[0] + d[1] * u[1]) * ([1, 2].includes(index) ? 1 : -1), (d[0] * v[0] + d[1] * v[1]) * (index > 1 ? 1 : -1)];
  });
  const range = (values) => [Math.min(...values), Math.max(...values)];
  return { along: range(gaps.map(([one]) => one)), across: range(gaps.map(([, one]) => one)) };
}
const inside = ([least, most], low, high) => least >= low && most <= high;

// A file on its way over the page, then dropped where `selector` is.
async function drag(page, type, selector, file) {
  const transfer = await page.evaluateHandle(({ data, name, mime }) => {
    const held = new DataTransfer();
    held.items.add(new File([Uint8Array.from(atob(data), (letter) => letter.charCodeAt(0))], name, { type: mime }));
    return held;
  }, file);
  await page.dispatchEvent(selector, type, { dataTransfer: transfer });
}

// url: the page. fixture: an image with the two codes of PARCEL. notImage: another file. scenes: the
// folder of the pictures. prepare(context): what this page needs before it is opened.
export async function sharedChecks({ browser, url, fixture, notImage, scenes, check, prepare = async () => {} }) {
  const { scenes: listed } = JSON.parse(await readFile(join(scenes, 'scenes.json'), 'utf8'));
  const picture = { name: 'photo.png', mime: 'image/png', data: (await readFile(fixture)).toString('base64') };

  async function opened({ init = [], device = {}, route } = {}) {
    const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, ...device });
    const errors = [];
    const requests = [];
    context.on('request', (request) => requests.push(request.url()));
    for (const script of init) await context.addInitScript(script);
    await prepare(context);
    if (route) await context.route(route.pattern, route.handler);
    // The addresses inside the codes, answered here: a check sends nothing to them.
    await context.route(/^https:\/\/(qrc-ai\.com|example\.com)\//, (one) => one.fulfill({ contentType: 'text/html', body: 'stub' }));
    const page = await context.newPage();
    page.on('pageerror', (error) => errors.push(error.message));
    await page.goto(url, { waitUntil: 'domcontentloaded' });
    return { context, page, errors, requests };
  }

  // 1. The page as a visitor opens it.
  {
    const { context, page, errors, requests } = await opened({ init: [clipboard()] });
    const first = await lastScan(page, 0);
    check(first.state === 'result' && same(codesOf(first.report), PARCEL) && await page.getAttribute('[data-picture="parcel"]', 'aria-pressed') === 'true',
      `opened: the first picture is scanned by itself: ${first.summary}`);
    const [qr, bar, ...others] = await cards(page);
    check(others.length === 0 && qr?.title === 'Web address' && qr.format === 'QR Code' && qr.text === 'https://qrc-ai.com/76xMa' &&
      same(qr.open, [{ href: 'https://qrc-ai.com/76xMa', target: '_blank', rel: 'noopener noreferrer nofollow', label: 'Open qrc-ai.com' }]),
      `the card of the QR code: ${JSON.stringify(qr)}`);
    check(bar?.title === 'Text' && bar.format === 'Code 128' && bar.text === 'STOCK-4827' && bar.open.length === 0, `the card of the barcode has no link: ${JSON.stringify(bar)}`);
    const levels = await page.evaluate(() => [...document.querySelectorAll('h1, h2, h3')].filter((node) => !node.closest('[hidden]')).map((node) => Number(node.tagName[1])));
    check(levels.every((level, index) => index === 0 || level <= levels[index - 1] + 1), `the cards of a scan skip no heading level: ${levels.slice(0, 5).join(' ')}`);
    const drawn = await outlines(page);
    const quad = first.report.detections[0].occurrences[0].geometry.points.map(({ x, y }) => [x, y]);
    const side = Math.hypot(quad[1][0] - quad[0][0], quad[1][1] - quad[0][1]);
    const room = clearance(drawn.shapes[0], quad);
    check(drawn.covers && drawn.viewBox === '0 0 1500 1000' && inside(room.along, side * 0.05, side * 0.13) && inside(room.across, side * 0.05, side * 0.13),
      `the outline of the QR code goes round the place the report states, clear of it by ${room.along[0].toFixed()} to ${room.across[1].toFixed()} pixels`);
    await page.locator('#detections button.copy').nth(1).click();
    await page.waitForFunction(() => document.querySelectorAll('#detections button.copy')[1].textContent.startsWith('Copied'));
    check(same(await page.evaluate(() => window.copied), ['STOCK-4827']) && await page.textContent('#notice') === 'Copied the text of code 2.', 'Copy hands over the exact text and says so');
    check(!requests.some((address) => address.startsWith('https://qrc-ai.com')) && context.pages().length === 1, 'the decoded address is not asked for before Open is pressed');
    const [tab] = await Promise.all([context.waitForEvent('page'), page.click('#detections a')]);
    await tab.waitForURL('https://qrc-ai.com/76xMa');
    check(await tab.evaluate(() => window.opener === null && document.body.textContent === 'stub'), `Open opens ${tab.url()} in a new tab`);
    await tab.close();

    // 2. The gallery.
    const shown = await page.evaluate(() => [...document.querySelectorAll('[data-picture]')].map((button) => ({ ...button.dataset })));
    check(same(shown.map(({ picture: name }) => name).sort(), [...listed.map(({ name }) => name), 'coffee'].sort()) && shown[0].picture === 'parcel' && shown.at(-1).picture === 'coffee', `the gallery: ${shown.map(({ picture: name }) => name).join(' ')}`);
    for (const { name, codes, alt } of listed) {
      const before = await scanCount(page);
      await page.click(`[data-picture="${name}"]`);
      const read = await lastScan(page, before);
      const facts = await page.evaluate((one) => ({ pressed: [...document.querySelectorAll('[data-picture][aria-pressed="true"]')].map((button) => button.dataset.picture).join(),
        hue: document.documentElement.style.getPropertyValue('--hue') === document.querySelector(`[data-picture="${one}"]`).dataset.hue,
        alt: document.getElementById('preview-image').alt, drawn: document.querySelectorAll('#outlines .edge').length,
        lines: document.querySelectorAll('#outlines .line').length }), name);
      const expected = codes.map(({ symbology, text }) => `${symbology}:${text}`).sort();
      check(read.report !== null && same(codesOf(read.report), expected) && facts.pressed === name && facts.hue && facts.alt === alt && facts.drawn >= codes.length,
        `the ${name} picture: ${read.report ? codesOf(read.report).join(' ') : read.summary} (${facts.drawn} outlines, ${facts.lines} of them a line)`);
      const frames = await page.evaluate(() => [...document.querySelectorAll('#outlines g.linear .edge')].map((edge) => edge.getAttribute('points').split(' ').map((point) => point.split(',').map(Number))));
      const bars = BARS[name] ?? [];
      const rooms = bars.map((corners, index) => ({ length: Math.hypot(corners[1][0] - corners[0][0], corners[1][1] - corners[0][1]), ...clearance(frames[index], corners) }));
      if (bars.length + frames.length > 0) {
        check(frames.length === bars.length && rooms.every(({ length, along, across }) => inside(along, length * 0.05, length * 0.13) && inside(across, 0, 16)),
          `the ${name} picture: a frame round the bars of ${bars.length}, with the margin a reader needs (${rooms.map(({ along, across }) => `${along.map(Math.round).join('-')} at the ends, ${across.map(Math.round).join('-')} above and below`).join('; ')})`);
      }
    }

    // The last picture holds no code: the page says so in plain words, and offers one that does.
    let before = await scanCount(page);
    await page.click('[data-picture="coffee"]');
    const without = await lastScan(page, before);
    const offered = await page.evaluate(() => [...document.querySelectorAll('#next button')].map((button) => button.textContent));
    check(without.state === 'empty' && without.report?.detections.length === 0 && without.summary.startsWith('No code found') && without.summary.includes('the coffee picture') &&
      same(offered, ['Scan the parcel picture']) && (await outlines(page)).shapes.length === 0 && await page.locator('#preview-image').isVisible(),
      `the picture without a code: ${without.summary} Next: ${offered.join(', ')}`);

    // 3. The three searches. The cards and the open report stay until the new ones are there.
    before = await scanCount(page);
    await page.click('[data-picture="parcel"]');
    await lastScan(page, before);
    await page.click('#report-details > summary');
    await page.evaluate(() => {
      window.gaps = 0;
      const look = () => {
        if (document.querySelectorAll('#detections > li').length !== 2 || document.getElementById('report-details').hidden ||
          document.getElementById('report-json').textContent === '') window.gaps += 1;
        window.looking = requestAnimationFrame(look);
      };
      look();
    });
    for (const [profile, choose] of [['frame', () => page.getByRole('radio', { name: 'Quick' }).check()],
      ['fast', () => page.keyboard.press('ArrowRight')], ['full', () => page.selectOption('#profile', 'full')]]) {
      before = await scanCount(page);
      await choose();
      const again = await lastScan(page, before);
      const said = await page.evaluate(() => ({ list: document.getElementById('profile').value, button: document.querySelector('input[name="profile-choice"]:checked').value,
        report: document.getElementById('report-json').dataset.profile, words: document.querySelector('input[name="profile-choice"]:checked + span').textContent }));
      check(same(codesOf(again.report), PARCEL) && [said.list, said.button, said.report].every((value) => value === profile), `the search ${JSON.stringify(said)}`);
    }
    const gaps = await page.evaluate(() => { cancelAnimationFrame(window.looking); return window.gaps; });
    check(gaps === 0, `the cards and the open report stay in place between two searches (${gaps} frames without them)`);
    await page.click('#compare > summary');
    await page.waitForFunction(() => ['done', 'error'].includes(document.getElementById('compare-status').dataset.state), null, { timeout: 120000 });
    const rows = await page.evaluate(() => [...document.querySelectorAll('#compare-table tr[data-profile]')].map((row) => ({ ...row.dataset, text: row.textContent })));
    check(same(rows.map(({ profile }) => profile), ['frame', 'fast', 'full']) && rows.every(({ codes, complete, engine }) => codes === JSON.stringify(PARCEL) && complete === 'true' && engine === '0.14.2'),
      `the comparison: ${rows.map(({ text }) => text).join(' | ')}`);

    // 4. Images of the visitor.
    before = await scanCount(page);
    await drag(page, 'dragenter', 'footer', picture);
    const over = await page.evaluate(() => getComputedStyle(document.querySelector('.drop-cue')).opacity !== '0' || document.getElementById('scanner').classList.contains('dragging'));
    await drag(page, 'dragleave', 'footer', picture);
    const left = await page.evaluate(() => document.getElementById('scanner').classList.contains('dragging'));
    await drag(page, 'dragenter', 'footer', picture);
    await drag(page, 'drop', 'footer', picture);
    const dropped = await lastScan(page, before);
    check(over && !left && same(codesOf(dropped.report), PARCEL) && await page.evaluate(() => !document.getElementById('scanner').classList.contains('dragging')),
      `a file over the page shows where it goes, and a drop anywhere scans it: ${dropped.summary}`);
    before = await scanCount(page);
    await page.evaluate(({ data, name, mime }) => {
      const clipboardData = new DataTransfer();
      clipboardData.items.add(new File([Uint8Array.from(atob(data), (letter) => letter.charCodeAt(0))], name, { type: mime }));
      document.body.dispatchEvent(new ClipboardEvent('paste', { clipboardData, bubbles: true, cancelable: true }));
    }, picture);
    const pasted = await lastScan(page, before);
    check(same(codesOf(pasted.report), PARCEL) && pasted.summary.includes('the pasted image'), `a pasted image: ${pasted.summary}`);
    before = await scanCount(page);
    await page.evaluate(({ data, mime }) => {
      const blob = new Blob([Uint8Array.from(atob(data), (letter) => letter.charCodeAt(0))], { type: mime });
      window.held = [{ types: ['text/html', mime], getType: async () => blob }];
    }, picture);
    await page.click('#paste');
    const pressed = await lastScan(page, before);
    check(same(codesOf(pressed.report), PARCEL), `the Paste button: ${pressed.summary}`);

    const white = Buffer.from(await page.evaluate(() => {
      const canvas = Object.assign(document.createElement('canvas'), { width: 320, height: 200 });
      const context2d = canvas.getContext('2d');
      context2d.fillStyle = '#ffffff';
      context2d.fillRect(0, 0, 320, 200);
      return canvas.toDataURL('image/png').split(',')[1];
    }), 'base64');
    await page.selectOption('#profile', 'frame');
    before = await scanCount(page);
    await page.setInputFiles('#file', { name: 'blank.png', mimeType: 'image/png', buffer: white });
    const none = await lastScan(page, before);
    const steps = () => page.evaluate(() => [...document.querySelectorAll('#next button')].map((button) => button.textContent));
    check(none.state === 'empty' && none.report?.detections.length === 0 && same(await steps(), ['Run the thorough search', 'Choose another image', 'Scan the parcel picture']),
      `an image without a code: ${none.summary} Next: ${(await steps()).join(', ')}`);
    before = await scanCount(page);
    await page.click('#next button >> nth=0');
    const thorough = await lastScan(page, before);
    check(thorough.state === 'empty' && await page.inputValue('#profile') === 'full' && same(await steps(), ['Choose another image', 'Scan the parcel picture']),
      `the thorough search is not offered again: ${(await steps()).join(', ')}`);
    before = await scanCount(page);
    await page.setInputFiles('#file', notImage);
    const refused = await lastScan(page, before);
    check(refused.state === 'error' && refused.error === 'input' && refused.code === 'QRS-001' && refused.summary.includes('Choose a PNG, JPEG, WebP or GIF file') &&
      refused.report === null && await page.isHidden('#preview-image'), `a file that is not an image: ${refused.code}: ${refused.summary}`);

    // The image turned a quarter, with the EXIF tag that turns it back: one field, the orientation 6.
    const { data: turned, size } = await page.evaluate(async (source) => {
      const image = new Image();
      image.src = `data:image/png;base64,${source}`;
      await image.decode();
      const canvas = Object.assign(document.createElement('canvas'), { width: image.naturalHeight, height: image.naturalWidth });
      const context2d = canvas.getContext('2d');
      context2d.translate(0, canvas.height);
      context2d.rotate(-Math.PI / 2);
      context2d.drawImage(image, 0, 0);
      return { data: canvas.toDataURL('image/jpeg', 0.95).split(',')[1], size: [image.naturalWidth, image.naturalHeight] };
    }, picture.data);
    const jpeg = Buffer.from(turned, 'base64');
    const exif = Buffer.from('ffe100224578696600004d4d002a00000008000101120003000000010006000000000000', 'hex');
    const upright = pressed.report.detections.find(({ symbology }) => symbology === 'qr_code').occurrences[0].geometry.points;
    before = await scanCount(page);
    await page.setInputFiles('#file', { name: 'photo.jpg', mimeType: 'image/jpeg', buffer: Buffer.concat([jpeg.subarray(0, 2), exif, jpeg.subarray(2)]) });
    const photo = await lastScan(page, before);
    const place = await outlines(page);
    const spread = (points, axis) => [Math.min(...points.map((point) => point[axis])), Math.max(...points.map((point) => point[axis]))];
    const at = photo.report.detections.findIndex(({ symbology }) => symbology === 'qr_code');
    const off = Math.max(...[0, 1].map((axis) => { // the frame grows on all sides: its middle stays
      const [one, other] = [place.shapes[at] ?? [[0, 0]], upright.map(({ x, y }) => [x, y])].map((points) => spread(points, axis).reduce((sum, value) => sum + value) / 2);
      return Math.abs(one - other);
    }));
    check(place.viewBox === `0 0 ${size.join(' ')}` && place.covers && off < 25, `a photo stored on its side: the outline is on the code, ${off.toFixed(1)} pixels off at most`);
    check(errors.length === 0, `no page error (${errors.join(' | ') || 'none'})`);
    await context.close();
  }

  // 5. Motion.
  for (const reducedMotion of ['no-preference', 'reduce']) {
    const { context, page } = await opened({ init: ['window.hold = true;', standIn(TWO)], device: { reducedMotion } });
    await page.waitForFunction(() => window.waiting.length === 1);
    const moving = () => page.evaluate(() => ({ state: document.getElementById('scanner').dataset.state,
      beam: getComputedStyle(document.querySelector('.beam')).visibility === 'visible',
      moves: document.getAnimations({ subtree: true }).filter((one) => one.playState === 'running').length }));
    const during = await moving();
    await page.evaluate(() => window.release());
    await lastScan(page, 0);
    const just = await moving();
    await page.waitForTimeout(1500);
    const after = await moving();
    check(during.state === 'scanning' && during.beam && !just.beam && !after.beam && after.moves === 0 &&
      (reducedMotion === 'reduce' ? during.moves === 0 && just.moves === 0 : during.moves > 0 && just.moves > 0),
      `motion ${reducedMotion}: during a scan ${JSON.stringify(during)}, at its end ${JSON.stringify(just)}, then ${JSON.stringify(after)}`);
    await context.close();
  }

  // The marks leave the codes readable: what the screen shows is scanned again, on a desktop and on a
  // phone, as someone would with another phone or from a screenshot.
  for (const device of [{ viewport: { width: 1280, height: 800 } }, { viewport: { width: 390, height: 844 }, deviceScaleFactor: 3 }]) {
    const { context, page } = await opened({ device: { ...device, reducedMotion: 'reduce' } });
    await lastScan(page, 0);
    for (const name of ['parcel', 'skincare', 'boarding']) {
      const before = await scanCount(page);
      await page.click(`[data-picture="${name}"]`);
      const read = codesOf((await lastScan(page, before)).report);
      await page.waitForTimeout(200);
      const screen = await page.locator('#photo').screenshot();
      const then = await scanCount(page);
      await page.setInputFiles('#file', { name: 'screen.png', mimeType: 'image/png', buffer: screen });
      const again = await lastScan(page, then);
      check(again.report !== null && same(codesOf(again.report), read), `${device.viewport.width} px wide: the ${name} picture is read again from the screen, outlines and all: ${again.report ? codesOf(again.report).join(' ') : again.summary}`);
    }
    await context.close();
  }

  // 6. The cards, for every kind of content the report states, then for texts that mean harm.
  {
    const kinds = [
      [{ kind: 'url' }, 'https://example.com/a', 'Web address', []],
      [{ kind: 'wifi', ssid: 'Quai 9', password: 'p;w', security: 'WPA', hidden: false }, 'WIFI:x', 'Wi-Fi network', [['Network', 'Quai 9'], ['Password', 'p;w'], ['Security', 'WPA']]],
      [{ kind: 'gs1', gtin: '04006381333931', conformant: true, issues: [] }, '4006381333931', 'Product number', []],
      [{ kind: 'gs1', gtin: '02000000000008', restricted_circulation: 'region', conformant: true }, '2000000000008', 'Number for internal use', []],
      [{ kind: 'gs1', gtin: '04006381333931', elements: [{ ai: '01', value: '04006381333931' }, { ai: '10', value: 'A7' }, { ai: '91', value: 'x' }], conformant: true }, '(01)04006381333931(10)A7(91)x', 'Product number', [['GTIN', '04006381333931'], ['Batch or lot', 'A7'], ['GS1 (91)', 'x']]],
      [{ kind: 'gs1_digital_link', gtin: '04006381333931' }, 'https://example.com/01/04006381333931', 'GS1 Digital Link', [['GTIN', '04006381333931']]],
      [{ kind: 'me_card', name: 'Ada', tel: '1', email: 'a@b.c' }, 'MECARD:x', 'Contact', [['Name', 'Ada'], ['Phone', '1'], ['Email', 'a@b.c']]],
      [{ kind: 'v_card', raw: 'x' }, 'BEGIN:VCARD', 'Contact', []], [{ kind: 'v_event', raw: 'x' }, 'BEGIN:VEVENT', 'Calendar event', []],
      [{ kind: 'email', to: 'a@b.c', subject: 'Hi' }, 'mailto:a@b.c', 'Email', [['To', 'a@b.c'], ['Subject', 'Hi']]],
      [{ kind: 'sms', number: '12', body: 'Hi' }, 'sms:12', 'Text message', [['Number', '12'], ['Message', 'Hi']]],
      [{ kind: 'tel', number: '12' }, 'tel:12', 'Phone number', [['Number', '12']]],
      [{ kind: 'geo', lat: 1.5, lon: 0 }, 'geo:1.5,0', 'Location', [['Latitude', '1.5'], ['Longitude', '0']]],
      [{ kind: 'crypto', scheme: 'bitcoin', address: 'q', amount: '1' }, 'bitcoin:q', 'Payment address', [['Scheme', 'bitcoin'], ['Address', 'q'], ['Amount', '1']]],
      [{ kind: 'text' }, 'plain', 'Text', []], [{ kind: 'something_new' }, 'plain', 'Text', []], [undefined, 'plain', 'Text', []],
    ];
    const long = `BEGIN:VCARD\n${'NOTE:a long card\n'.repeat(80)}END:VCARD`;
    const texts = [['qr_code', 'javascript:alert(document.domain)', null], ['qr_code', '<img src=x onerror="window.injected = true">', null],
      ['qr_code', 'data:text/html,<script>window.injected = true</script>', null], ['data_matrix', 'https://example.com/a b', null],
      ['aztec', ' https://example.com/', null], ['qr_code', 'https://bank.example@other.example/x', 'Open other.example'],
      ['qr_code', 'https://qrcode-ai.com/barcode-scanner', 'Open qrcode-ai.com', true], ['qr_code', 'https://qrcode-ai.com.example/', 'Open qrcode-ai.com.example'],
      ['qr_code', 'https://qrcode-ai.com@other.example/', 'Open other.example'], ['qr_code', 'http://qrcode-ai.com/', 'Open qrcode-ai.com'],
      ['qr_code', 'https://qrcode-ai.com:8443/', 'Open qrcode-ai.com:8443'], ['qr_code', 'https://qrc-ai.com/76xMa', 'Open qrc-ai.com'],
      ['qr_code', 'HTTP://EXAMPLE.COM/A', 'Open example.com'], ['code128', '', null], ['future_code', long, null]];
    const { context, page, errors } = await opened({ init: [clipboard('api'), standIn(reportOf(kinds.map(([payload, text]) => ({ symbology: 'qr_code', content: { text }, payload }))))] });
    await lastScan(page, 0);
    const seen = await cards(page);
    for (const [index, [payload, text, title, fields]] of kinds.entries()) {
      check(seen[index].title === title && same(seen[index].fields, fields) && seen[index].text === text, `a payload ${payload?.kind}: ${seen[index].title} ${JSON.stringify(seen[index].fields)}`);
    }
    check(seen.every(({ title, format }) => !/^[a-z_\d]+$/.test(title) && !/^[a-z_\d]+$/.test(format)), "no card shows a field name of the report, such as url");
    await page.getByRole('button', { name: 'Copy the password' }).click();
    await page.waitForFunction(() => window.copied.length === 1);
    check(await page.evaluate(() => window.copied[0]) === 'p;w', 'the password of a network has its own Copy, which works without the clipboard API');

    await page.evaluate((report) => { window.answer = report; }, reportOf(texts.map(([symbology, text], index) => ({ symbology, content: { text },
      payload: { kind: 'wifi', ssid: text }, occurrences: index === 0 ? [{ geometry: { kind: 'quad', points: [{ x: 1, y: 1 }, null] } }, {}] : null }))));
    let before = await scanCount(page);
    await page.click('[data-picture] >> nth=1');
    await lastScan(page, before);
    const hostile = await cards(page);
    check(hostile.length === texts.length && texts.every(([, text], index) => (hostile[index].text ?? '') === text && hostile[index].elements === 0) &&
      await page.evaluate(() => window.injected === undefined && document.querySelectorAll('#detections img:not(.mark), #detections script').length === 0), 'markup and scripts in a code are shown as text');
    for (const [index, [, text, label]] of texts.entries()) {
      check((hostile[index].open[0]?.label ?? null) === label && hostile[index].open.length === (label === null ? 0 : 1), `${JSON.stringify(text.slice(0, 48))}: ${label ?? 'no link'}`);
    }
    check(texts.every(([, , , ours = false], index) => hostile[index].mark === ours), 'the logo stands beside a link to https://qrcode-ai.com, and beside no other');
    const [bare, late] = hostile.slice(-2);
    check(bare.text === null && bare.copies.length === 0 && late.format === 'future_code' && late.scrolls, 'a code without text has no Copy, a new format keeps its own name, a long text scrolls in its card');
    check((await outlines(page)).shapes.length === 0, 'an unusable geometry draws nothing');
    await page.evaluate(() => { window.answer = { ...window.answer, detections: [], trace: { budget_exhausted: true } }; });
    before = await scanCount(page);
    await page.click('[data-picture] >> nth=2');
    const cut = await lastScan(page, before);
    check(cut.state === 'inconclusive' && !cut.summary.includes('No code found'), `an empty list the scan cut short proves nothing: ${cut.summary}`);
    check(context.pages().length === 1 && errors.length === 0, `nothing was opened, no page error (${errors.join(' | ') || 'none'})`);
    await context.close();
  }

  // 7. Cards and outlines, by the pointer and by the keyboard.
  {
    const { context, page } = await opened({ init: [clipboard('all'), standIn(TWO)] });
    await lastScan(page, 0);
    const lit = () => page.evaluate(() => ['#outlines g', '#outline-tags .tag', '#detections > li']
      .map((selector) => [...document.querySelectorAll(selector)].map((node) => (node.classList.contains('lit') ? 1 : 0)).join('')).join(' '));
    await page.waitForTimeout(900);
    const seen = [];
    await page.mouse.move(4, 4);
    for (const point of [() => page.hover('#detections > li >> nth=0'), () => page.hover('#outlines g >> nth=0'), () => page.hover('#outline-tags .tag >> nth=1'), () => page.hover('h1')]) {
      await point();
      seen.push(await lit());
    }
    check(same(seen, ['10 10 10', '10 10 10', '01 01 01', '00 00 00']), `the card, the outline and the number under the pointer light up together (${seen.join(' | ')})`);
    check(await page.locator('#detections > li').nth(1).locator('.line-note').count() === 1 && await page.locator('#detections > li').nth(0).locator('.line-note').count() === 0,
      'where the bars have no frame, the card says what the line is');
    // Points that form no known shape are dots, never a frame, and the card says so.
    const partial = structuredClone(TWO);
    partial.detections[0].occurrences[0].geometry = { kind: 'partial', points: [{ x: 760, y: 300 }, { x: 940, y: 300 }, { x: 940, y: 500 }] };
    const loose = await opened({ init: [standIn(partial)] });
    await lastScan(loose.page, 0);
    const dots = await loose.page.evaluate(() => [document.querySelectorAll('#outlines .dots .edge').length, document.querySelector('#outlines .dots .ends:not(.halo)')?.getAttribute('d'),
      document.querySelector('#detections > li .line-note')?.textContent]);
    check(dots[0] === 0 && dots[1] === 'M760 300h0.01M940 300h0.01M940 500h0.01' && dots[2]?.includes('could not confirm the edge'), `points without a shape are dots: ${dots.join(' | ')}`);
    await loose.context.close();
    await page.focus('#outline-tags .tag >> nth=1');
    await page.keyboard.press('Enter');
    check(await page.evaluate(() => document.activeElement === document.querySelectorAll('#detections > li')[1]) && await lit() === '01 01 01', 'the number of a code leads the keyboard to its card');
    // The Tab key: each stop has a name, is in the window and shows that it has the focus.
    const walk = await opened({ init: [standIn(TWO)] });
    await lastScan(walk.page, 0);
    const stops = [];
    for (let count = 0; count < 150; count += 1) {
      await walk.page.keyboard.press('Tab');
      const stop = await walk.page.evaluate(() => {
        const one = document.activeElement;
        if (one === null || one === document.body) return null;
        const shown = one.matches('input') ? document.querySelector(`label[for="${one.id}"]`) ?? one.closest('label') : one;
        const { bottom, top, width } = shown.getBoundingClientRect();
        const ring = [one, shown, ...shown.querySelectorAll('*')].some((node) => getComputedStyle(node).outlineStyle !== 'none' && parseFloat(getComputedStyle(node).outlineWidth) >= 2);
        const name = one.getAttribute('aria-label') ?? (shown.textContent.trim() || shown.querySelector('img')?.alt || '');
        return { name: name.trim().replace(/\s+/g, ' ').slice(0, 40), tag: one.tagName, right: ring && width > 4 && bottom > 0 && top < window.innerHeight };
      });
      if (stop === null) break;
      stops.push(stop);
    }
    const lost = stops.filter(({ name, right }) => name === '' || !right);
    check(stops.length > 20 && lost.length === 0 && stops.some(({ name }) => name.startsWith('Parcel')), `the Tab key makes ${stops.length} stops, each one named and visible (${lost.map(({ tag, name }) => `${tag} ${name}`).join(', ') || 'all'})`);
    await walk.context.close();
    await page.locator('#detections button.copy').first().click();
    await page.waitForFunction(() => document.querySelector('#detections button.copy').textContent.startsWith('Not copied'));
    check(await page.evaluate(() => getSelection().toString()) === 'https://example.com/a', 'a refused copy is said, with the text selected');
    const before = await scanCount(page);
    await page.focus('[data-picture] >> nth=1');
    await page.keyboard.press('Enter');
    await lastScan(page, before);
    check(await page.getAttribute('[data-picture] >> nth=1', 'aria-pressed') === 'true', 'the keyboard scans a picture of the gallery');
    await context.close();
  }

  // 8. A server that answers with something else in place of a picture.
  for (const [what, reply] of [['a web page', { contentType: 'text/html', body: '<!doctype html><title>asleep</title>' }],
    ['other bytes', { contentType: 'image/jpeg', body: Buffer.from('not the picture') }], ['HTTP 404', { status: 404, body: '' }], ['nothing at all', null]]) {
    const { context, page, errors } = await opened({ init: [standIn(TWO)], route: { pattern: '**/parcel.jpg', handler: (route) => (reply === null ? route.abort() : route.fulfill({ headers: { 'access-control-allow-origin': '*' }, ...reply })) } });
    const read = await lastScan(page, 0);
    check(read.state === 'error' && read.report === null && read.summary.startsWith('The picture did not load') && read.summary.includes('Reload the page') && !/QRS|not an image|fetch/i.test(read.summary) && errors.length === 0,
      `${what} in place of a picture: ${read.summary}`);
    check(await page.evaluate(() => getComputedStyle(document.getElementById('photo'), '::before').content) === '"Drop an image here"' && !await page.locator('#preview-image').isVisible(),
      'in place of the picture, the page asks for an image');
    // The scanner itself has loaded: an image of the visitor is still scanned.
    const before = await scanCount(page);
    await page.setInputFiles('#file', fixture);
    check((await lastScan(page, before)).state === 'result' && await page.locator('#preview-image').isVisible(), 'an image of the visitor is scanned all the same');
    await context.close();
  }

  // The gallery without its small pictures: a plain tile above each name, never a broken image.
  {
    const { context, page } = await opened({ init: [standIn(TWO)], route: { pattern: '**/*-thumb.webp', handler: (route) => route.fulfill({ status: 404, body: '' }) } });
    await lastScan(page, 0);
    await page.waitForFunction(() => [...document.querySelectorAll('.picture img')].every((image) => image.complete && image.naturalWidth === 480), null, { timeout: 10000 }).catch(() => {});
    const tiles = await page.evaluate(() => [...document.querySelectorAll('.picture img')].map((image) => [image.naturalWidth, Math.round((image.clientWidth / image.clientHeight) * 10)]));
    check(tiles.length === 9 && tiles.every(([width, ratio]) => width === 480 && ratio === 15), `without its small pictures the gallery shows ${tiles.length} plain tiles`);
    await context.close();
  }

  // 9. The room the scanner takes.
  const boxes = (page) => page.evaluate(() => {
    const box = (selector) => { const { top, bottom, left, right, height } = document.querySelector(selector)?.getBoundingClientRect() ?? {}; return height > 0 ? [top, bottom, left, right].map(Math.round) : null; };
    return { title: box('h1'), photo: box('#photo'), choose: box('label[for="file"]'), gallery: box('#gallery'), summary: box('#summary'), card: box('#detections > li'),
      copy: box('#detections > li .card-actions'), search: box('.segments'), compare: box('#compare'), reading: box('.reading') };
  });
  // Each element that a visitor would have to scroll sideways to see, apart from the strips made for it.
  const outside = (page, width) => page.evaluate((room) => [...document.querySelectorAll('body *')].filter((node) => {
    const { width: wide, right, left } = node.getBoundingClientRect();
    return wide > 0 && (right > room + 1 || left < -1) && node.closest('.gallery, .steps, pre, .offstage, .scene, .photo, svg') === null;
  }).map((node) => `${node.tagName} ${node.className}`).concat(document.documentElement.scrollWidth > room ? ['the page itself'] : []), width);
  const shifts = `window.shifted = 0; new PerformanceObserver((list) => { for (const one of list.getEntries()) if (!one.hadRecentInput) window.shifted += one.value; }).observe({ type: 'layout-shift', buffered: true });`;
  for (const [width, height] of [[1280, 800], [1440, 900], [1920, 1080], [1100, 360], [820, 1180], [390, 844], [320, 568]]) {
    const phone = width < 700;
    const { context, page } = await opened({ init: [shifts, standIn(TWO)], device: { viewport: { width, height }, isMobile: phone, hasTouch: phone, reducedMotion: 'reduce' } });
    await lastScan(page, 0);
    await page.waitForTimeout(300);
    const at = await boxes(page);
    const inside = (names) => names.every((name) => at[name] !== null && at[name][0] >= 0 && at[name][1] <= height);
    const said = `${width} x ${height}`;
    if (width >= 1280) check(inside(['title', 'photo', 'choose', 'gallery', 'summary', 'card']), `${said}: the picture, the gallery and the first card share the window (${JSON.stringify(at)})`);
    if (phone) {
      const order = ['title', 'photo', 'choose', 'gallery', 'summary', 'card', 'search', 'compare', 'reading'].map((name) => at[name][0]);
      check(order.every((top, index) => index === 0 || top > order[index - 1]) && at.choose[1] <= height, `${said}: the parts are in order: ${order.join(' ')}`);
      const before = await scanCount(page);
      await page.tap('[data-picture] >> nth=1');
      await lastScan(page, before);
      const then = await boxes(page);
      check(then.summary[0] >= 0 && then.summary[1] <= height, `${said}: after a press, the result is in view (${JSON.stringify([then.photo, then.summary, then.card])})`);
    }
    if (height === 360) {
      const before = await scanCount(page);
      await page.click('[data-picture] >> nth=1');
      await lastScan(page, before);
      const then = await boxes(page);
      check(then.photo[0] >= 0 && then.photo[1] <= height && then.card[2] >= then.photo[3] && then.card[0] < height - 60, `${said}, the low window of an editor: the picture is whole, the first card beside it (${JSON.stringify([then.photo, then.card])})`);
    }
    const wide = await outside(page, width);
    check(wide.length === 0, `${said}: nothing is wider than the window (${wide.slice(0, 3).join(', ') || 'nothing'})`);
    const shifted = await page.evaluate(() => window.shifted);
    check(shifted < 0.02, `${said}: the page does not jump while it loads (${shifted.toFixed(4)})`);
    await context.close();
  }
}
