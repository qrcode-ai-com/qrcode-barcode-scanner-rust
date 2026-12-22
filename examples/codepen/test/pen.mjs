// Checks of the CodePen demo beyond the page contract, in a real browser:
//
//   node pen.mjs URL FIXTURE NOT_AN_IMAGE OUT_DIR [--channel NAME]
//
// 1. The page loads the scanner in a module worker, from the pinned jsDelivr files only, and scans
//    nothing by itself. Opened, "Compare the profiles" scans the tagged sample in fast, frame and
//    full: both codes, engine 0.14.1, no budget cut. Every request outside URL is a pinned address.
// 2. "Scan the sample" gives one card per code, with its format, its exact text and Copy, and Open
//    for the web address only. The outlines are drawn where the report measured the codes. Nothing
//    is asked of the decoded address before Open is pressed.
// 3. The three profile buttons and the #profile list hold one choice, and a new one scans again.
// 4. A file dropped on the drop zone is scanned.
// 5. An image without a code gives an empty result, and a file that is not an image gives an input
//    error with its QRS code and what to choose instead.
// 6. A page that cannot start a worker scans on the page instead.
// 7. A module whose bytes are not the pinned ones is refused: nothing is scanned.
// 8. A file chosen while the scanner still loads waits for it, then is scanned: no error between.
// 9. On a phone, 390 and 320 pixels wide: the title and the two buttons fill the first screen, the
//    result comes into view after a scan, the parts are in their order and nothing overflows. In
//    the wide and low preview of an editor, the image and the texts are side by side.
// 10. Decoded text stays text: markup is shown, and only a whole http or https address gets Open.
// 11. A phone photo that its EXIF tag turns has its outlines on the codes.
// It writes screenshot.png, the picture of the README, to OUT_DIR. Run it from a project that
// installed Playwright.
import { mkdir, readFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { basename, join } from 'node:path';

const args = process.argv.slice(2);
const channelAt = args.indexOf('--channel');
const channel = channelAt >= 0 ? args.splice(channelAt, 2)[1] : undefined;
const [url, fixture, notImage, out] = args;
if (!url || !fixture || !notImage || !out) {
  console.error('usage: node pen.mjs URL FIXTURE NOT_AN_IMAGE OUT_DIR [--channel NAME]');
  process.exit(2);
}
const { chromium } = createRequire(join(process.cwd(), 'package.json'))('playwright');

const CDN = 'https://cdn.jsdelivr.net/npm/@qrcode-ai-com/qrcode-barcode-scanner-wasm@0.14.1/';
const SAMPLE = 'https://cdn.jsdelivr.net/gh/qrcode-ai-com/qrcode-barcode-scanner-rust@v0.14.1/fixtures/symbology/mixed-code128-qr.png';
const WASM_SHA256 = 'b1cac1d54aaa8073a7cb7e69da4ac041a0bacf6602b7df95d45488451fe046a3';
const CODES = ['code128:STOCK-4827', 'qr_code:https://qrc-ai.com/76xMa'];
const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'}  ${what}`);
  if (!ok) failures.push(what);
};

async function opened(browser, { init, route, device } = {}) {
  const context = await browser.newContext(device);
  const requests = [];
  context.on('request', (request) => requests.push(request.url()));
  if (init) await context.addInitScript(init);
  if (route) await context.route(route.pattern, route.handler);
  const page = await context.newPage();
  const errors = [];
  page.on('pageerror', (error) => errors.push(error.message));
  await page.goto(url, { waitUntil: 'domcontentloaded' });
  return { context, page, requests, errors };
}

const sampleDone = async (page) => {
  await page.click('#compare > summary');
  await page.waitForFunction(() => {
    const state = document.getElementById('sample-status').dataset.state;
    return state === 'pass' || state === 'fail' || state === 'error';
  }, null, { timeout: 180000 });
};

const ready = (page) => page.waitForFunction(() => document.getElementById('result').dataset.state === 'ready',
  null, { timeout: 120000 });

// The page writes to this list in place of the clipboard of the machine the check runs on.
// refuse: 'api' leaves only the older copy command, 'all' refuses that one too.
const clipboard = (refuse) => `(() => {
  window.copied = [];
  Object.defineProperty(navigator, 'clipboard', { value: { writeText: (text) => {
    if (${JSON.stringify(refuse)} !== '') return Promise.reject(new Error('refused here'));
    window.copied.push(text);
    return Promise.resolve();
  } } });
  document.execCommand = () => {
    if (${JSON.stringify(refuse)} === 'all') return false;
    const clipboardData = new DataTransfer();
    document.dispatchEvent(new ClipboardEvent('copy', { clipboardData, bubbles: true, cancelable: true }));
    window.copied.push(clipboardData.getData('text/plain'));
    return true;
  };
})()`;

const cards = (page) => page.evaluate(() => [...document.querySelectorAll('#detections > li')].map((card) => ({
  format: card.querySelector('.symbology').textContent, text: card.querySelector('.value')?.textContent ?? null,
  elements: card.querySelector('.value')?.childElementCount ?? 0, scrolls: card.querySelector('.value')?.tabIndex === 0,
  copy: card.querySelectorAll('button.copy').length,
  open: [...card.querySelectorAll('a')].map((link) => ({ href: link.getAttribute('href'), target: link.target,
    rel: link.rel, label: link.firstChild.textContent })),
})));

// The outlines, in pixels of the displayed image, and whether their layer covers it.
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

async function judgeSample(page, runtime, label) {
  await sampleDone(page);
  const facts = await page.evaluate(() => ({
    status: document.getElementById('sample-status').dataset.state,
    said: document.getElementById('sample-status').textContent,
    rows: [...document.querySelectorAll('#sample-table tbody tr')].map((row) => ({
      profile: row.dataset.profile, state: row.dataset.state, codes: row.dataset.codes,
      budget: row.dataset.budgetExhausted, engine: row.dataset.engine })),
    engine: document.getElementById('engine-version').textContent,
    runtime: document.getElementById('runtime').textContent,
    wasm: document.getElementById('wasm-sha256').textContent,
  }));
  check(facts.status === 'pass', `${label}: the sample passes (${facts.status}: ${facts.said})`);
  for (const row of facts.rows) {
    check(row.state === 'pass' && row.codes === JSON.stringify(CODES) && row.budget === 'false' &&
      row.engine === '0.14.1', `${label}: ${row.profile} returns ${row.codes}, budget_exhausted ${row.budget}, engine ${row.engine}`);
  }
  check(facts.rows.map((row) => row.profile).join() === 'fast,frame,full', `${label}: the three profiles`);
  check(facts.engine === '0.14.1', `${label}: engine version ${facts.engine}`);
  check(facts.runtime === runtime, `${label}: runs in ${facts.runtime}`);
  check(facts.wasm === WASM_SHA256, `${label}: WASM SHA-256 ${facts.wasm}`);
}

async function lastScan(page, before) {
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

const scanCount = (page) => page.evaluate(() => Number(document.getElementById('result').dataset.scan));
const codesOf = (report) => report.detections.map((row) => `${row.symbology}:${row.content.text}`).sort();

const browser = await chromium.launch({ channel });
try {
  await mkdir(out, { recursive: true });
  const origin = new URL(url).origin;

  // 1. The page as a visitor opens it.
  {
    const { context, page, requests, errors } = await opened(browser, { init: clipboard(''),
      device: { viewport: { width: 960, height: 900 }, deviceScaleFactor: 2 } });
    // The address of the sample's QR code, answered here: the check sends nothing to it.
    await context.route('https://qrc-ai.com/**', (route) => route.fulfill({ contentType: 'text/html', body: 'stub' }));
    await ready(page);
    const idle = await page.evaluate(() => ({ scan: document.getElementById('result').dataset.scan,
      open: document.querySelectorAll('details[open]').length }));
    check(idle.scan === '0' && idle.open === 0 && !requests.includes(SAMPLE),
      `opened: nothing scanned, nothing unfolded, the sample not fetched (${JSON.stringify(idle)})`);
    await judgeSample(page, 'a module worker', 'worker');
    await page.click('#compare > summary');

    // 2. The sample, in cards and outlines.
    const start = await scanCount(page);
    await page.click('#scan-sample');
    const read = await lastScan(page, start);
    check(read.state === 'result' && JSON.stringify(codesOf(read.report)) === JSON.stringify(CODES), `the sample: ${read.state}: ${read.summary}`);
    const [qr, bar, ...others] = await cards(page);
    check(qr?.format === 'QR Code' && qr.text === 'https://qrc-ai.com/76xMa' && qr.copy === 1 && others.length === 0 &&
      JSON.stringify(qr.open) === JSON.stringify([{ href: 'https://qrc-ai.com/76xMa', target: '_blank',
        rel: 'noopener noreferrer nofollow', label: 'Open qrc-ai.com' }]), `the card of the QR code: ${JSON.stringify(qr)}`);
    check(bar?.format === 'Code 128' && bar.text === 'STOCK-4827' && bar.copy === 1 && bar.open.length === 0,
      `the card of the barcode has no link: ${JSON.stringify(bar)}`);
    const drawn = await outlines(page);
    const measured = read.report.detections.flatMap((row) => row.occurrences.map(({ geometry }) => geometry.points.map(({ x, y }) => [x, y])));
    check(drawn.covers && drawn.viewBox === '0 0 1666 1120' && drawn.shapes.map((points) => points.length).join() === '4,2' &&
      JSON.stringify(drawn.shapes) === JSON.stringify(measured), `the outlines are the measured places: ${JSON.stringify(drawn)}`);
    await page.locator('#detections button.copy').nth(1).click();
    await page.waitForFunction(() => window.copied.length === 1);
    await page.waitForFunction(() => document.querySelectorAll('#detections button.copy')[1].textContent === 'Copied');
    check(await page.evaluate(() => window.copied[0]) === 'STOCK-4827', 'Copy hands over the exact text and says so');
    const faded = () => page.evaluate(() => [...document.querySelectorAll('#outlines > g')].map((group) => group.classList.contains('dim')).join());
    await page.locator('#detections > li').first().hover();
    const pointed = await faded();
    await page.evaluate(() => document.activeElement.blur());
    await page.locator('h1').hover();
    check(pointed === 'false,true' && await faded() === 'false,false', `the outline of the card under the pointer stays, the other fades (${pointed})`);
    // The README's picture: the finished result, down to the profile, before anything is opened.
    await page.waitForFunction(() => document.querySelectorAll('#detections button.copy')[1].textContent === 'Copy');
    await page.evaluate(() => { document.activeElement.blur(); window.scrollTo(0, 0); });
    await page.mouse.move(0, 0);
    const height = await page.evaluate(() => Math.ceil(document.getElementById('result-body').getBoundingClientRect().bottom + 24));
    await page.screenshot({ path: join(out, 'screenshot.png'), fullPage: true, clip: { x: 0, y: 0, width: 960, height }, animations: 'disabled' });
    check(!requests.some((address) => address.startsWith('https://qrc-ai.com')) && context.pages().length === 1,
      'the decoded address is not asked for before Open is pressed');
    const [tab] = await Promise.all([context.waitForEvent('page'), page.click('#detections a')]);
    await tab.waitForURL('https://qrc-ai.com/76xMa');
    check(await tab.evaluate(() => window.opener === null && document.body.textContent === 'stub'), `Open opens ${tab.url()} in a new tab`);
    await tab.close();

    const outside = [...new Set(requests)].filter((address) => !address.startsWith(origin) &&
      !address.startsWith('blob:') && !address.startsWith('data:') && address !== 'https://qrc-ai.com/76xMa');
    const unexpected = outside.filter((address) => !address.startsWith(CDN) && address !== SAMPLE);
    check(unexpected.length === 0, `requests outside the page: only the pinned CDN files and the sample (${unexpected.join(' ') || 'none other'})`);
    check(outside.includes(CDN + 'qrcode-barcode-scanner_bg.wasm') && outside.includes(CDN + 'auto.js'), 'the module and its loader come from the pinned CDN files');

    // 3. The profile, by its buttons and by its list.
    // Its cards and its open report stay in place until the new ones are there.
    await page.click('#report-details > summary');
    await page.evaluate(() => {
      window.gaps = 0;
      const look = () => {
        const cards = document.querySelectorAll('#detections > li').length;
        if (cards !== 2 || document.getElementById('report-details').hidden || document.getElementById('report-json').textContent === '') window.gaps += 1;
        window.looking = requestAnimationFrame(look);
      };
      look();
    });
    for (const [profile, choose] of [['fast', () => page.getByRole('radio', { name: 'Fast' }).check()],
      ['frame', () => page.keyboard.press('ArrowRight')], ['full', () => page.selectOption('#profile', 'full')]]) {
      const earlier = await scanCount(page);
      await choose();
      const again = await lastScan(page, earlier);
      const said = await page.evaluate(() => ({ list: document.getElementById('profile').value,
        button: document.querySelector('input[name="profile-choice"]:checked').value,
        report: document.getElementById('report-json').dataset.profile, line: document.getElementById('profile-hint').textContent }));
      check(again.state === 'result' && again.report.detections.length === 2 && [said.list, said.button, said.report].every((value) => value === profile),
        `the ${profile} profile: ${JSON.stringify(said)}`);
    }
    const gaps = await page.evaluate(() => { cancelAnimationFrame(window.looking); return window.gaps; });
    check(gaps === 0, `the cards and the open report stay in place between two profiles (${gaps} frames without them)`);
    check(errors.length === 0, `no page error (${errors.join(' | ') || 'none'})`);

    // 4. A dropped file.
    const before = await scanCount(page);
    const bytes = [...await readFile(fixture)];
    const transfer = await page.evaluateHandle(([data, name]) => {
      const dt = new DataTransfer();
      dt.items.add(new File([new Uint8Array(data)], name, { type: 'image/png' }));
      return dt;
    }, [bytes, basename(fixture)]);
    await page.dispatchEvent('#drop-zone', 'drop', { dataTransfer: transfer });
    const dropped = await lastScan(page, before);
    check(dropped.state === 'result' && JSON.stringify(codesOf(dropped.report)) === JSON.stringify(CODES) &&
      dropped.report.trace.budget_exhausted === false, `a dropped image: ${dropped.state}, ${dropped.report ? codesOf(dropped.report).join(' ') : dropped.summary}`);

    // 5. An image without a code, made in the page, then a file that is not an image.
    const white = Buffer.from(await page.evaluate(() => {
      const canvas = document.createElement('canvas');
      canvas.width = 320;
      canvas.height = 200;
      const context = canvas.getContext('2d');
      context.fillStyle = '#ffffff';
      context.fillRect(0, 0, canvas.width, canvas.height);
      return canvas.toDataURL('image/png').split(',')[1];
    }), 'base64');
    const blank = await scanCount(page);
    await page.setInputFiles('#file', { name: 'blank.png', mimeType: 'image/png', buffer: white });
    const none = await lastScan(page, blank);
    check(none.state === 'empty' && none.report?.detections.length === 0 && none.report.trace.budget_exhausted === false,
      `an image without a code: ${none.state}: ${none.summary}`);
    const next = await scanCount(page);
    await page.setInputFiles('#file', notImage);
    const refused = await lastScan(page, next);
    check(refused.state === 'error' && refused.error === 'input' && /^QRS-\d{3}$/.test(refused.code ?? '') &&
      refused.summary.includes('Choose a PNG, JPEG, WebP or GIF file') && refused.report === null && await page.isHidden('#result-body'),
      `a file that is not an image: ${refused.state}, ${refused.error}, ${refused.code}: ${refused.summary}`);
    await context.close();
  }

  // 6. No worker: the same scans on the page.
  {
    const { context, page } = await opened(browser, {
      init: () => { window.Worker = function Worker() { throw new Error('workers are refused here'); }; },
    });
    await judgeSample(page, 'the page (no worker)', 'no worker');
    await context.close();
  }

  // 7. A module that is not the pinned one.
  {
    const { context, page } = await opened(browser, {
      // A module header followed by other bytes: served as the CDN serves the module.
      route: { pattern: `${CDN}qrcode-barcode-scanner_bg.wasm`, handler: (route) => route.fulfill({
        status: 200, contentType: 'application/wasm', headers: { 'access-control-allow-origin': '*' },
        body: Buffer.concat([Buffer.from([0, 97, 115, 109, 1, 0, 0, 0]), Buffer.alloc(1024)]),
      }) },
    });
    await page.waitForFunction(() => document.getElementById('result').dataset.state !== 'loading', null, { timeout: 120000 });
    const facts = await page.evaluate(() => ({
      state: document.getElementById('result').dataset.state,
      error: document.getElementById('result').dataset.error,
      sample: document.getElementById('sample-status').dataset.state,
      engine: document.getElementById('engine-version').textContent,
    }));
    check(facts.state === 'error' && facts.error === 'loading' && facts.sample === 'error' && facts.engine === 'not loaded',
      `a changed module is refused before it runs: ${JSON.stringify(facts)}`);
    await context.close();
  }

  // 8. A file chosen before the scanner has loaded.
  {
    let release;
    const held = new Promise((resolve) => { release = resolve; });
    const { context, page } = await opened(browser, {
      route: { pattern: `${CDN}qrcode-barcode-scanner_bg.wasm`, handler: async (route) => {
        await held;
        await route.continue();
      } },
    });
    await page.setInputFiles('#file', fixture);
    const waiting = await page.evaluate(() => ({
      state: document.getElementById('result').dataset.state,
      summary: document.getElementById('summary').textContent,
    }));
    check(waiting.state === 'loading', `a file chosen while the scanner loads: ${waiting.state}: ${waiting.summary}`);
    const early = await scanCount(page);
    release();
    const scanned = await lastScan(page, early);
    check(scanned.state === 'result' && JSON.stringify(codesOf(scanned.report)) === JSON.stringify(CODES),
      `it is scanned once the scanner has loaded: ${scanned.state}, ${scanned.report ? codesOf(scanned.report).join(' ') : scanned.summary}`);
    await context.close();
  }

  // 9. The order of the page on a phone, and what a small window shows first and after a scan.
  for (const [width, viewportHeight] of [[390, 844], [320, 568]]) {
    const { context, page } = await opened(browser, { device: { viewport: { width, height: viewportHeight },
      deviceScaleFactor: 2, isMobile: true, hasTouch: true, reducedMotion: 'reduce' } });
    await ready(page);
    const places = () => page.evaluate(() => {
      const top = (selector) => {
        const box = document.querySelector(selector)?.getBoundingClientRect();
        return box?.height > 0 ? [Math.round(box.top), Math.round(box.bottom)] : null;
      };
      return { wide: document.documentElement.scrollWidth - window.innerWidth, room: window.innerHeight, title: top('h1'),
        choose: top('label[for="file"]'), sample: top('#scan-sample'), summary: top('#summary'), image: top('#stage'),
        card: top('#detections > li'), profile: top('.segments'), compare: top('#compare'), more: top('#more'), facts: top('#runs-here') };
    });
    const first = await places();
    check(first.title[0] >= 0 && first.choose[1] <= first.room && first.sample[1] <= first.room && first.image === null && first.profile === null &&
      first.compare[0] >= first.room && first.more[0] >= first.room, `${width} px, first screen: the title and the two buttons, nothing else (${JSON.stringify(first)})`);
    const earlier = await scanCount(page);
    await page.tap('#scan-sample');
    await lastScan(page, earlier);
    const after = await places();
    const order = ['title', 'choose', 'summary', 'image', 'card', 'profile', 'compare', 'more', 'facts'].map((name) => after[name][0]);
    check(order.every((top, index) => index === 0 || top > order[index - 1]), `${width} px, the order after a scan: ${order.join(' ')}`);
    check(after.summary[0] >= 0 && after.image[1] <= after.room, `${width} px, the result is in view (${JSON.stringify([after.summary, after.image, after.room])})`);
    await page.tap('#compare > summary');
    await page.tap('#runs-here > summary');
    await page.tap('#report-details > summary');
    check(first.wide === 0 && after.wide === 0 && (await places()).wide === 0, `${width} px: nothing is wider than the window`);
    await context.close();
  }

  // The preview strip of an editor: wide and low.
  {
    const { context, page } = await opened(browser, { device: { viewport: { width: 1100, height: 360 }, reducedMotion: 'reduce' } });
    await ready(page);
    const pressable = await page.evaluate(() => ['label[for="file"]', '#scan-sample'].every((selector) => document.querySelector(selector).getBoundingClientRect().bottom <= window.innerHeight));
    const earlier = await scanCount(page);
    await page.click('#scan-sample');
    await lastScan(page, earlier);
    const boxes = await page.evaluate(() => ['#stage', '#detections > li:first-child .value', '#detections > li:last-child .value'].map((selector) => {
      const box = document.querySelector(selector).getBoundingClientRect();
      return [box.left, box.top, box.right, box.bottom].map(Math.round);
    }));
    check(await page.evaluate(() => document.querySelectorAll('#outlines .dim').length) === 0, 'a card that comes under a pointer at rest fades nothing');
    check(pressable && boxes.every(([, top, , bottom]) => top >= 0 && bottom <= 360) && boxes[1][0] > boxes[0][2],
      `a low window shows the two buttons, then the image with both texts beside it (${JSON.stringify(boxes)})`);
    await context.close();
  }

  // 10. Hostile and unusual texts, from a loader that stands in for the engine.
  {
    const long = 'BEGIN:VCARD\n' + 'NOTE:a long card\n'.repeat(80) + 'END:VCARD';
    const texts = [['qr_code', 'javascript:alert(document.domain)', null], ['qr_code', '<img src=x onerror="window.injected = true">', null],
      ['qr_code', 'data:text/html,<script>window.injected = true</script>', null], ['data_matrix', 'https://example.com/a b', null],
      ['aztec', ' https://example.com/', null], ['qr_code', 'https://bank.example@other.example/x', 'Open other.example'],
      ['qr_code', 'HTTP://EXAMPLE.COM/A', 'Open example.com'], ['code128', '', null], ['future_code', long, null]];
    const report = { detections: texts.map(([symbology, text], index) => ({ symbology, content: { text },
      occurrences: index === 0 ? [{ geometry: { kind: 'quad', points: [{ x: 1, y: 1 }, null] } }, {}] : null })),
      trace: { budget_exhausted: false, saturation: { reads: false, detections: false } } };
    const { context, page, errors } = await opened(browser, {
      init: `window.Worker = function Worker() { throw new Error('the page imports the stand-in'); }; ${clipboard('api')}`,
      route: { pattern: `${CDN}auto.js`, handler: (route) => route.fulfill({ contentType: 'text/javascript',
        headers: { 'access-control-allow-origin': '*' }, body: `export const createScannerLoader = () => async () => ({
          version: () => 'stand-in', scan_image: () => (${JSON.stringify(report)}) });` }) },
    });
    await ready(page);
    const earlier = await scanCount(page);
    await page.setInputFiles('#file', fixture);
    await lastScan(page, earlier);
    const seen = await cards(page);
    check(seen.length === texts.length && texts.every(([, text], index) => (seen[index].text ?? '') === text && seen[index].elements === 0) &&
      await page.evaluate(() => window.injected === undefined), 'markup and scripts in a code are shown as text');
    for (const [index, [, text, label]] of texts.entries()) {
      check((seen[index].open[0]?.label ?? null) === label && seen[index].open.length === (label === null ? 0 : 1),
        `${JSON.stringify(text.slice(0, 48))}: ${label ?? 'no link'}`);
    }
    check(seen[7].text === null && seen[7].copy === 0 && seen[8].format === 'future_code' && seen[8].scrolls,
      'a code without text has no Copy, a new format keeps its own name, a long text scrolls in its card');
    check((await outlines(page)).shapes.length === 0, 'an unusable geometry draws nothing');
    await page.locator('#detections button.copy').last().click();
    await page.waitForFunction(() => window.copied.length === 1);
    check(await page.evaluate(() => window.copied[0]) === long, 'without the clipboard API, Copy still hands over the exact text');
    check(context.pages().length === 1 && errors.length === 0, `nothing was opened, no page error (${errors.join(' | ') || 'none'})`);
    await context.close();
  }

  // 11. A photo stored on its side: the sample turned a quarter, with the EXIF tag that turns it back.
  {
    const { context, page } = await opened(browser, { init: clipboard('all') });
    await ready(page);
    const jpeg = Buffer.from(await page.evaluate(async (source) => {
      const image = new Image();
      image.src = `data:image/png;base64,${source}`;
      await image.decode();
      const canvas = document.createElement('canvas');
      canvas.width = image.naturalHeight;
      canvas.height = image.naturalWidth;
      const context2d = canvas.getContext('2d');
      context2d.translate(0, canvas.height);
      context2d.rotate(-Math.PI / 2);
      context2d.drawImage(image, 0, 0);
      return canvas.toDataURL('image/jpeg', 0.95).split(',')[1];
    }, (await readFile(fixture)).toString('base64')), 'base64');
    // One EXIF segment with one field, the orientation: 6, a quarter turn clockwise.
    const exif = Buffer.from('ffe100224578696600004d4d002a000000080001011200030000000100060000' + '00000000', 'hex');
    const earlier = await scanCount(page);
    await page.setInputFiles('#file', { name: 'photo.jpg', mimeType: 'image/jpeg', buffer: Buffer.concat([jpeg.subarray(0, 2), exif, jpeg.subarray(2)]) });
    const photo = await lastScan(page, earlier);
    const drawn = await outlines(page);
    const quad = drawn.shapes.find((points) => points.length === 4) ?? [];
    const box = [Math.min(...quad.map(([x]) => x)), Math.min(...quad.map(([, y]) => y)), Math.max(...quad.map(([x]) => x)), Math.max(...quad.map(([, y]) => y))].map(Math.round);
    // Where the QR code of the upright sample is.
    check(photo.state === 'result' && drawn.viewBox === '0 0 1666 1120' && drawn.covers &&
      box.every((value, index) => Math.abs(value - [665, 118, 1539, 993][index]) < 25), `a turned photo: ${photo.summary} viewBox ${drawn.viewBox}, QR code at ${box.join(' ')}`);
    await page.locator('#detections button.copy').first().click();
    await page.waitForFunction(() => document.querySelector('#detections button.copy').textContent === 'Not copied');
    check(await page.evaluate(() => getSelection().toString()) === 'https://qrc-ai.com/76xMa', 'a refused copy is said, with the text selected');
    await context.close();
  }
} finally {
  await browser.close();
}
console.log(failures.length === 0 ? 'pen: every check passed' : `pen: ${failures.length} check(s) failed`);
process.exit(failures.length === 0 ? 0 : 1);
