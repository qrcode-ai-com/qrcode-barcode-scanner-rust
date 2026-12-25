// The plugin zip on a new WordPress site, installed and removed the way a site owner does it.
//
//   node test/playground.mjs [--zip build/qr-code-ai-qr-barcode-scanner-0.1.8.zip] [--wp latest]
//       [--php 8.3] [--out build/acceptance] [--port 9400] [--screenshots DIR] [--headed]
//
// It starts WordPress Playground (WordPress on PHP compiled to WebAssembly, with SQLite) with
// nothing installed, then in Playwright's Chromium:
//   install    uploads the zip in Plugins > Add New > Upload Plugin, installs and activates it
//   editor     the block is in the editor, is inserted with its settings, and the page is published
//   block      on the published page, as a visitor: the three mixed scans (fast, frame, full),
//              no request to another server, no link to another site, the worker running
//   images     a QR code alone, a Code 128 alone, both on one label and an image without a code; a
//              cut PNG and a text file are refused as unreadable, a BMP image as unsupported
//   phone      the same label at 390 px wide: both codes, and nothing wider than the screen
//   shortcode  a page with [qrcode_barcode_scanner profile="fast"]: the three mixed scans
//   credit     a block with the credit line turned on shows the nine QR Code AI links
//   remove     Deactivate, then Delete; the plugin's files answer 404 and no option is left
// Each scanner's reports are written as fast.json, frame.json and full.json, with page.json, under
// OUT/block, OUT/shortcode and OUT/credit (page.json only), in the shape of the engine's
// distribution/acceptance/drivers/web-page.mjs, for scripts/destination-acceptance.py and
// scripts/check-demo-page.py, which it runs: OUT/receipts holds the two acceptance receipts, closed
// by the removal while the site still answers. OUT/install.json records the site and the plugin.
// Exits 1 on the first failed check.
import { execFileSync, spawn } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { encodePng } from '../scripts/bytes.mjs';
import { runCLI } from '@wp-playground/cli';
import { chromium } from 'playwright';

const HERE = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const ROOT = resolve(HERE, '..', '..');
const SLUG = 'qr-code-ai-qr-barcode-scanner';
const TITLE = 'QR Code AI – QR & Barcode Scanner';
const OWN = JSON.parse(readFileSync(join(HERE, 'package.json'), 'utf8'));
const VERSION = OWN.version;
const ENGINE = OWN.dependencies['@qrcode-ai-com/qrcode-barcode-scanner-wasm'];
const WASM_SHA256 = OWN.config.wasmSha256;
const SERVED = join(HERE, 'test', 'served.mjs');
// The two codes of fixtures/symbology/mixed-code128-qr.png (case qr-and-code128 of
// fixtures/consumer-truth.json), each exactly once, sorted by symbology.
const EXPECTED = [['code128', 'STOCK-4827'], ['qr_code', 'https://qrc-ai.com/76xMa']];
const PROFILES = ['fast', 'frame', 'full'];
const FINAL = ['result', 'empty', 'inconclusive', 'error'];

const args = process.argv.slice(2);
const option = (name, fallback) => {
  const index = args.indexOf(name);
  return index >= 0 && args[index + 1] ? args[index + 1] : fallback;
};
const zip = resolve(option('--zip', join(HERE, 'build', `${SLUG}-${VERSION}.zip`)));
const wp = option('--wp', 'latest');
const php = option('--php', '8.3');
const out = resolve(option('--out', join(HERE, 'build', 'acceptance')));
const port = Number(option('--port', '9400'));
const screenshots = option('--screenshots', null);
const headed = args.includes('--headed');

// The text of a QR code, the site its link opens or null for no link, its picture and what is held.
const MISLEADING = [['https://\u0440\u0430ypal.example/login', 'xn--ypal-43d9g.example',
  'iVBORw0KGgoAAAANSUhEUgAAAIQAAACEAQAAAAB5P74KAAAAxUlEQVR42u1WQQoDQQySfiD//6U/sJrZHtpDKdjjysAM'
  + 'OUhiTHahDxB35D0CYDSc8+ADn/glYp7Rssw+Gh7MUGP4UfIMwH/wgKms5NkjtfqkTYuyX8cAr6SKfOwiyqkIFU/sYz/C'
  + 'Fxoek8SDPE1reIL4mVW/nEgYrtEodLbMAULX+JDrQCuNSh9XxHhnMmJlPqkqtlbp51S1C6idL1vHUDvvvtnmc9bO6oOW'
  + 'h7szxHo/52sh1vvwGo96H6YqlHN6/xV8iTwB/qYND6oFUeEAAAAASUVORK5CYII=',
  'a link in look-alike letters names the site it opens'], ['https://bank.example@other.example/login', null,
  'iVBORw0KGgoAAAANSUhEUgAAAJQAAACUAQAAAABdRz15AAAA/UlEQVR42u1WMQ4DMQiz+gH+/0v/gNpwQ6Vb2sbjRRlQ'
  + 'BgsbA0HfDvG8/fIGoIAubth84X6+fRNetbEEVOXwHA8CAsiaMIJn5uIew1u+ITxDNla8gH4u6nUi9R3flAlf8SlfYRmn'
  + 'KBkD+k0NdAaZCf3sZ/mF5n2OR4NdJUFAP/etqEq9QqTfyr2mq7GQ0M+pie/iJfwsBT1aZBtWxH+1nVuZ/JyUMvOAcRuf'
  + '81VXyM5SEC70ef/a0J874Lgenlf01ZTuyHzBKFidmKez32zoXtdk9httmY74z/tjipzRb/eR0dip/QY7cFAz+u1nZAd/'
  + 'ZL8R8z2I9MfzJ/z/7Q3ujpFmRikQLgAAAABJRU5ErkJggg==',
  'an address with a user name is not a link']];

let checks = 0;
function check(condition, what, detail) {
  if (!condition) {
    throw new Error(`FAIL ${what}${detail === undefined ? '' : `: ${JSON.stringify(detail)}`}`);
  }
  checks += 1;
  console.log(`ok   ${what}`);
}
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
// A child process, without blocking: Playground's server answers from this process's event loop,
// so a synchronous child that asks the site something would wait for an answer that cannot come.
const runChild = (command, argv, stdio = 'inherit') => new Promise((done) => {
  const child = spawn(command, argv, { stdio });
  child.on('error', () => done(127));
  child.on('close', (code) => done(code ?? 1));
});
const contents = (report) => report.detections.map((row) => [row.symbology, row.content.text]).sort();

// ------------------------------------------------------------------ inputs

const stageDir = mkdtempSync(join(tmpdir(), 'qrbs-wordpress-'));
const fixture = execFileSync('python3', [join(ROOT, 'scripts/destination-acceptance.py'), 'stage',
  stageDir], { encoding: 'utf8' }).trim();
// A valid 2 x 2 BMP: an image type the engine does not read, refused before any scan.
const bmpPath = join(stageDir, 'two-by-two.bmp');
const bmp = Buffer.alloc(70);
bmp.write('BM', 0, 'ascii');
bmp.writeUInt32LE(70, 2);
bmp.writeUInt32LE(54, 10);
bmp.writeUInt32LE(40, 14);
bmp.writeInt32LE(2, 18);
bmp.writeInt32LE(2, 22);
bmp.writeUInt16LE(1, 26);
bmp.writeUInt16LE(24, 28);
bmp.writeUInt32LE(16, 34);
bmp.fill(0xFF, 54);
writeFileSync(bmpPath, bmp);
const textPath = join(stageDir, 'notes.png');
writeFileSync(textPath, 'this is text, not an image\n');
const cutPath = join(stageDir, 'cut.png');
writeFileSync(cutPath, readFileSync(fixture).subarray(0, 4000));
const blankPath = join(stageDir, 'no-code.png');
writeFileSync(blankPath, encodePng(320, 240, Buffer.alloc(320 * 240 * 4, 0xFF)));
const LABEL = join(HERE, 'test', 'shelf-label.png');
const QR_ALONE = join(ROOT, 'fixtures', 'clean', 'gen_v5_q.png');
const BARCODE_ALONE = join(ROOT, 'fixtures', 'symbology', 'code128-stock-4827.png');

// ------------------------------------------------------------------ the scanner on a page

const scannerState = (page) => page.evaluate(() => {
  const root = document.querySelector('[data-qrbs-root]');
  const part = (name) => root.querySelector(`[data-qrbs="${name}"]`);
  const result = part('result');
  const report = part('report');
  return {
    state: result.dataset.state,
    scan: Number(result.dataset.scan),
    reportScan: Number(report.dataset.scan),
    profile: report.dataset.profile,
    summary: part('summary').textContent,
    json: report.textContent,
    shown: [...root.querySelectorAll('.qrbs__detection')].map((item) => [item.dataset.symbology,
      item.querySelector('.qrbs__text').textContent]).sort(),
  };
});

async function waitFinished(page, before) {
  await page.waitForFunction((count) => {
    const root = document.querySelector('[data-qrbs-root]');
    const result = root.querySelector('[data-qrbs="result"]');
    const report = root.querySelector('[data-qrbs="report"]');
    return Number(result.dataset.scan) > count && report.dataset.scan === result.dataset.scan
      && ['result', 'empty', 'inconclusive', 'error'].includes(result.dataset.state);
  }, before, { timeout: 180000 });
  return scannerState(page);
}

/** The three mixed scans through the scanner's own controls; the reports, by profile. */
async function threeScans(page, label) {
  const reports = {};
  let seen = await scannerState(page);
  check(seen.state === 'idle' && seen.scan === 0, `${label}: the scanner waits for an image`, seen);
  // The image is read in the profile the page starts with; the choice then shows under the results.
  const select = page.locator('[data-qrbs-root] [data-qrbs="profile"]').first();
  check(await select.isHidden(), `${label}: no reading mode to choose before a scan`);
  const first = await select.inputValue();
  for (const profile of [first, ...PROFILES.filter((name) => name !== first)]) {
    const before = seen.scan;
    if (profile === first) {
      await page.locator('[data-qrbs-root] [data-qrbs="file"]').first().setInputFiles(fixture);
    } else {
      await select.selectOption(profile);
    }
    seen = await waitFinished(page, before);
    check(FINAL.includes(seen.state) && seen.profile === profile,
      `${label} ${profile}: a finished scan with this profile`, seen.summary);
    check(seen.state === 'result', `${label} ${profile}: codes found`, seen.summary);
    const report = JSON.parse(seen.json);
    check(same(contents(report), EXPECTED), `${label} ${profile}: the QR code and the Code 128, once each`,
      contents(report));
    check(same(seen.shown, EXPECTED), `${label} ${profile}: both shown as text`, seen.shown);
    check(report.trace.budget_exhausted === false && report.trace.engine_panics === 0,
      `${label} ${profile}: uncut, no engine panic`, report.trace);
    reports[profile] = report;
  }
  return reports;
}

async function pageFacts(page, opened) {
  return page.evaluate((openedUrl) => {
    const root = document.querySelector('[data-qrbs-root]');
    return {
      opened: openedUrl,
      page: location.href,
      frame: location.href,
      in_frame: false,
      title: document.title,
      package: {
        name: root.dataset.qrbsPackage,
        version: root.dataset.qrbsVersion,
        wasm_sha256: root.dataset.qrbsWasmSha256,
        engine_version: root.dataset.qrbsEngineVersion || 'not loaded yet',
      },
      links: [...root.querySelectorAll('a[href]')].map((link) => ({
        text: link.textContent.trim(), href: link.href, rel: link.getAttribute('rel') })),
    };
  }, opened);
}

async function writeReports(directory, reports, facts, browser, page) {
  mkdirSync(directory, { recursive: true });
  for (const [profile, report] of Object.entries(reports)) {
    writeFileSync(join(directory, `${profile}.json`), JSON.stringify(report));
  }
  writeFileSync(join(directory, 'page.json'), `${JSON.stringify({
    ...facts,
    browser: { name: browser.browserType().name(), version: browser.version() },
    user_agent: await page.evaluate(() => navigator.userAgent),
    read_at: new Date().toISOString().replace(/\.\d+Z$/, 'Z'),
  }, null, 2)}\n`);
}

// ------------------------------------------------------------------ the run

mkdirSync(out, { recursive: true });
// WP_HTTP_BLOCK_EXTERNAL: WordPress itself calls api.wordpress.org from the admin screens; the
// site is kept offline so that those calls fail at once instead of holding the server, and so
// that nothing the plugin does on the server can depend on another site. No auto-login: the
// admin signs in through wp-login.php, and the visitor's browser has no session at all.
// One PHP worker: with several, a worker can still see a file that another one deleted.
const site = await runCLI({ command: 'server', php, wp, port, quiet: true, workers: 1,
  'define-bool': { WP_HTTP_BLOCK_EXTERNAL: true } });
const base = String(site.serverUrl).replace(/\/$/, '');
const origin = new URL(base).origin;
console.log(`WordPress Playground at ${base} (WordPress ${wp}, PHP ${php})`);
// Paint holding keeps the previous page on screen until the next one paints; in headless
// Chromium a tab that followed a link or submitted a form in wp-admin can then stop drawing
// frames for good (no click, no screenshot), so it is turned off.
const browser = await chromium.launch({ headless: !headed, args: ['--disable-features=PaintHolding'] });
// PHP in WebAssembly is slow on a busy computer: a page may take more than Playwright's 30 s.
const newContext = async (options) => {
  const opened = await browser.newContext(options);
  opened.setDefaultTimeout(180000);
  return opened;
};
async function shot(target, path) {
  try {
    await target.screenshot({ path, animations: 'disabled', caret: 'hide', timeout: 90000 });
  } catch (problem) {
    console.error(`no screenshot ${path}: ${problem.message.split('\n')[0]}`);
  }
}
// The page as a visitor sees it, with the scanner, or one part of it, near the top of the screen.
async function scannerShot(target, path, part = '[data-qrbs-root]', above = 96) {
  await target.evaluate(([selector, space]) => {
    const top = document.querySelector(selector).getBoundingClientRect().top + window.scrollY;
    window.scrollTo(0, Math.max(0, top - space));
  }, [part, above]);
  await shot(target, path);
}
let failed = false;
try {
  const context = await newContext({ viewport: { width: 1280, height: 900 } });
  // Each admin step opens its page in a new tab of the same browser session, so that no step
  // depends on what an earlier page left running.
  let page = null;
  const adminTab = async (url) => {
    if (page) await page.close();
    page = await context.newPage();
    page.on('dialog', (dialog) => { void dialog.accept(); });
    await page.goto(url);
    return page;
  };

  // -------------------------------------------------------------- sign in
  // Playground's administrator account.
  await adminTab(`${base}/wp-login.php`);
  // WordPress moves the cursor to the first field a moment later, and would take a typed password there.
  await page.evaluate(() => {
    document.querySelector('#user_login').value = 'admin';
    document.querySelector('#user_pass').value = 'password';
  });
  await page.locator('#wp-submit').click();
  // The dashboard is enough once it is there: its news boxes can hold the page's load event.
  await page.waitForURL(/\/wp-admin\/?$/, { waitUntil: 'commit' });
  await page.locator('#wpadminbar').waitFor({ state: 'attached' });
  check(await page.locator('#wpadminbar').count() === 1, 'the administrator is signed in');

  // -------------------------------------------------------------- the site before
  await adminTab(`${base}/wp-admin/options.php`);
  const optionNames = () => page.$$eval('form table input[name], form table textarea[name]',
    (fields) => fields.map((field) => field.getAttribute('name')).filter((name) => name !== 'page_options'));
  const optionsBefore = new Set(await optionNames());
  check(optionsBefore.size > 20, 'the site lists its options', optionsBefore.size);
  const versions = await page.evaluate(() => ({
    wordpress: document.querySelector('#footer-upgrade')?.textContent.trim() ?? null,
  }));

  // -------------------------------------------------------------- install
  await adminTab(`${base}/wp-admin/plugin-install.php?tab=upload`);
  await page.locator('#pluginzip').setInputFiles(zip);
  await page.locator('#install-plugin-submit').click();
  await page.waitForLoadState('domcontentloaded');
  const installText = await page.locator('#wpbody-content').innerText();
  check(/Plugin installed successfully/i.test(installText), 'install: the zip installs', installText.slice(0, 400));
  // The installer's Activate Plugin link, followed as a click would.
  const activate = await page.locator('a[href*="action=activate"]').first().getAttribute('href');
  await adminTab(new URL(activate, page.url()).href);
  const PLUGIN_ROW = `tr[data-plugin="${SLUG}/${SLUG}.php"]`;
  const row = page.locator(PLUGIN_ROW);
  check(await row.count() === 1, 'install: the plugin is listed');
  check((await row.getAttribute('class')).split(/\s+/).includes('active'), 'install: the plugin is active');
  const rowText = await row.innerText();
  check(rowText.includes(TITLE) && rowText.includes(`Version ${VERSION}`),
    'install: name and version as in the header', rowText);

  // -------------------------------------------------------------- the editor
  await adminTab(`${base}/wp-admin/post-new.php?post_type=page`);
  await page.waitForFunction(() => window.wp && wp.blocks && wp.data && wp.data.select('core/editor')
    && wp.blocks.getBlockTypes().length > 10, undefined, { timeout: 120000 });
  const blockType = await page.evaluate(() => {
    wp.data.dispatch('core/preferences')?.set('core/edit-post', 'welcomeGuide', false);
    const type = wp.blocks.getBlockType('qrcode-barcode-scanner/scanner');
    return type ? { title: type.title, attributes: Object.keys(type.attributes).sort() } : null;
  });
  check(blockType && blockType.title === TITLE, 'editor: the block is registered', blockType);
  check(['profile', 'showCredit', 'showReport'].every((name) => blockType.attributes.includes(name)),
    'editor: the block has its three settings', blockType.attributes);
  await page.evaluate(() => {
    const block = wp.blocks.createBlock('qrcode-barcode-scanner/scanner', { showReport: true });
    wp.data.dispatch('core/block-editor').insertBlocks(block);
    wp.data.dispatch('core/block-editor').selectBlock(block.clientId);
    wp.data.dispatch('core/editor').editPost({ title: 'Scan a code', status: 'publish' });
  });
  const canvas = page.frameLocator('iframe[name="editor-canvas"]');
  // The block draws itself: the text and the two buttons a visitor finds, with the theme's button.
  const drawn = canvas.locator('.wp-block-qrcode-barcode-scanner-scanner .qrbs');
  await drawn.locator('.qrbs__drop').waitFor({ timeout: 60000 });
  await canvas.locator('.qrbs[data-qrbs-colours]').waitFor({ timeout: 60000 });
  const editorLook = await drawn.evaluate((root) => ({
    lead: root.querySelector('.qrbs__lead').textContent,
    buttons: [...root.querySelectorAll('.qrbs__button')].map((button) => button.textContent),
    active: root.querySelectorAll('input, button, a, select').length,
    colours: root.dataset.qrbsColours,
    accent: root.style.getPropertyValue('--qrbs-accent'),
    radius: root.style.getPropertyValue('--qrbs-radius'),
  }));
  check(same(editorLook.buttons, ['Choose an image', 'Take a photo']) && editorLook.active === 0,
    'editor: the block shows itself, with nothing to press', editorLook);
  await page.evaluate(() => {
    const [id] = wp.data.select('core/block-editor').getBlocksByName('qrcode-barcode-scanner/scanner');
    wp.data.dispatch('core/block-editor').updateBlockAttributes(id, { showCredit: true });
  });
  await canvas.locator('.qrbs__credit').waitFor();
  check(/^Open-source scanner by QR Code AI, also online as a QR code scanner and a barcode scanner,/.test(await canvas.locator('.qrbs__credit').innerText()),
    'editor: the credit line shows when it is turned on');
  // The same block in a column of 200 px, as in the editor of a sidebar.
  const narrow = await drawn.evaluate((root) => {
    root.parentElement.style.width = '200px';
    const box = root.getBoundingClientRect();
    const outside = [...root.querySelectorAll('*')].filter((element) => {
      const { left, right } = element.getBoundingClientRect();
      return left < box.left - 1 || right > box.right + 1;
    }).length;
    root.parentElement.style.width = '';
    return { width: Math.round(box.width), outside };
  });
  check(narrow.width === 200 && narrow.outside === 0, 'editor: the block fits a column of 200 px', narrow);
  await page.evaluate(() => {
    const [id] = wp.data.select('core/block-editor').getBlocksByName('qrcode-barcode-scanner/scanner');
    wp.data.dispatch('core/block-editor').updateBlockAttributes(id, { showCredit: false });
  });
  await page.evaluate(() => wp.data.dispatch('core/edit-post')?.openGeneralSidebar?.('edit-post/block'));
  await page.getByText('Show a credit line').first().waitFor({ timeout: 30000 });
  if (screenshots) {
    mkdirSync(screenshots, { recursive: true });
    await shot(page, join(screenshots, 'screenshot-2.png'));
  }
  await page.evaluate(() => wp.data.dispatch('core/editor').savePost());
  await page.waitForFunction(() => {
    const editor = wp.data.select('core/editor');
    return !editor.isSavingPost() && editor.getCurrentPost().status === 'publish';
  }, undefined, { timeout: 60000 });
  const blockUrl = await page.evaluate(() => wp.data.select('core/editor').getCurrentPost().link);
  const saved = await page.evaluate(() => wp.data.select('core/editor').getEditedPostContent());
  check(saved.includes('<!-- wp:qrcode-barcode-scanner/scanner {"showReport":true} /-->'),
    'editor: the page saves the block with its setting and no markup', saved);
  const created = await page.evaluate(async () => {
    const make = (title, content) => wp.apiFetch({ path: '/wp/v2/pages', method: 'POST',
      data: { title, content, status: 'publish' } });
    const shortcode = await make('Scan with a shortcode', '[qrcode_barcode_scanner profile="fast"]');
    const credit = await make('Scan with the credit line',
      '<!-- wp:qrcode-barcode-scanner/scanner {"showCredit":true} /-->');
    const label = await make('Scan a label', '<!-- wp:qrcode-barcode-scanner/scanner /-->');
    return { shortcode: shortcode.link, credit: credit.link, label: label.link };
  });

  // -------------------------------------------------------------- as a visitor
  const visitor = await newContext({ viewport: { width: 1280, height: 900 } });
  const visit = await visitor.newPage();
  const requests = [];
  visit.on('request', (request) => requests.push(request.url()));
  const workers = [];
  visit.on('worker', (worker) => workers.push(worker.url()));

  await visit.goto(blockUrl);
  check(await visit.locator('[data-qrbs-root]').count() === 1, 'block: one scanner on the page');
  check(await visit.locator('#wpadminbar').count() === 0, 'block: seen by a visitor who is not signed in');
  const visitorLook = await visit.locator('[data-qrbs-root]').evaluate((root) => ({
    lead: root.querySelector('.qrbs__lead').textContent,
    buttons: [...root.querySelectorAll('.qrbs__button')].filter((button) => button.getClientRects().length)
      .map((button) => button.innerText.trim()),
    colours: root.dataset.qrbsColours,
    accent: root.style.getPropertyValue('--qrbs-accent'),
    radius: root.style.getPropertyValue('--qrbs-radius'),
  }));
  check(same(visitorLook, { ...editorLook, active: undefined }), 'block: the visitor sees what the editor shows',
    { visitorLook, editorLook });
  const loadedBefore = requests.filter((url) => url.endsWith('.wasm'));
  check(loadedBefore.length === 0, 'block: the engine is not downloaded with the page', loadedBefore);
  const blockReports = await threeScans(visit, 'block');
  // The full report scrolls in its own box: the keyboard goes into it, and hears its title.
  await visit.locator('[data-qrbs-root] .qrbs__report summary').press('Enter');
  await visit.keyboard.press('Tab');
  const box = await visit.evaluate(() => { const { activeElement: element } = document;
    return { part: element.dataset.qrbs, role: element.getAttribute('role'), label: element.getAttribute('aria-label'),
      own: element.tabIndex, ring: getComputedStyle(element).outlineStyle }; });
  check(same(box, { part: 'report', role: 'region', label: 'Full report (JSON)', own: 0, ring: 'solid' }),
    'block: the keyboard enters the full report, named and with a ring', box);
  const blockFacts = await pageFacts(visit, blockUrl);
  check(blockFacts.package.engine_version === ENGINE, `block: the engine ${ENGINE} is loaded`, blockFacts.package);
  check(await visit.locator('[data-qrbs-root] .qrbs__credit').count() === 0, 'block: no credit line by default');
  // The only links in the scanner are the decoded link's own button, never opened by itself.
  check(blockFacts.links.every((link) => link.href === 'https://qrc-ai.com/76xMa'
    && link.rel === 'noopener noreferrer nofollow'), 'block: the only link is the decoded one, marked nofollow',
  blockFacts.links);
  check(await visit.locator('a[href*="qrcode-ai.com"]').count() === 0, 'block: no link to QR Code AI on the page');
  check(workers.some((url) => url.includes(`/wp-content/plugins/${SLUG}/assets/scanner/worker.js`)),
    'block: the scan runs in the plugin\'s module worker', workers);
  await writeReports(join(out, 'block'), blockReports, blockFacts, browser, visit);

  // -------------------------------------------------------------- one image after another
  await visit.goto(created.label);
  const choose = async (target, path) => {
    const before = (await scannerState(target)).scan;
    await target.locator('[data-qrbs-root] [data-qrbs="file"]').first().setInputFiles(path);
    return waitFinished(target, before);
  };
  const preview = visit.locator('[data-qrbs-root] [data-qrbs="picture"]');
  check(await preview.isHidden(), 'images: no preview before an image is chosen');
  for (const [path, codes, label] of [[QR_ALONE, [['qr_code', 'https://qrcode-ai.com/c/v5q']], 'a QR code alone'],
    [BARCODE_ALONE, [EXPECTED[0]], 'a Code 128 barcode alone'], [LABEL, EXPECTED, 'both on one label']]) {
    const seen = await choose(visit, path);
    check(seen.state === 'result' && same(seen.shown, codes), `images: ${label}`, seen);
    await preview.waitFor({ state: 'visible', timeout: 10000 });
    const marks = await visit.locator('[data-qrbs-root] .qrbs__mark').count();
    check(marks === codes.length, `images: ${label}: the image is shown with a mark on each code`, marks);
    const counted = codes.length === 1 ? '1 code found' : `${codes.length} codes found`;
    check(seen.summary === counted, `images: ${label}: ${counted}`, seen.summary);
  }
  if (screenshots) await scannerShot(visit, join(screenshots, 'screenshot-1.png'));
  // Two real QR codes whose address looks like another one.
  for (const [text, opens, picture, label] of MISLEADING) {
    const { shown } = await choose(visit, { name: 'code.png', mimeType: 'image/png', buffer: Buffer.from(picture, 'base64') });
    const card = await visit.locator('[data-qrbs-root] .qrbs__detection').evaluate((row) => ({
      opens: row.querySelector('.qrbs__opens')?.textContent ?? null, link: row.querySelector('.qrbs__open')?.href ?? null }));
    check(same(shown, [['qr_code', text]]) && same(card, opens
      ? { opens: `The site this link opens: ${opens}`, link: `https://${opens}/login` } : { opens: null, link: null }),
    `images: ${label}`, { shown, card });
  }
  const texts = await visit.evaluate(() => JSON.parse(document.querySelector('[data-qrbs-root]').dataset.qrbsTexts));
  for (const [path, state, message, label] of [
    [blankPath, 'empty', 'empty', 'an image without a code'],
    [cutPath, 'error', 'unreadable', 'a cut PNG'],
    [bmpPath, 'error', 'unsupported', 'a BMP image'],
    [textPath, 'error', 'unreadable', 'a text file']]) {
    const seen = await choose(visit, path);
    check(seen.state === state && seen.summary === texts[message] && seen.shown.length === 0,
      `images: ${label} gives the ${message} message, and no code`, seen);
  }
  check(await preview.isHidden(), 'images: a refused file leaves no older preview');

  // -------------------------------------------------------------- on a phone
  const phone = await newContext({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 2,
    isMobile: true, hasTouch: true });
  const mobile = await phone.newPage();
  mobile.on('request', (request) => requests.push(request.url()));
  await mobile.goto(created.label);
  const onPhone = await choose(mobile, LABEL);
  check(same(onPhone.shown, EXPECTED), 'phone: the QR code and the Code 128 barcode are read', onPhone);
  const width = await mobile.evaluate(() => document.documentElement.scrollWidth);
  check(width <= 390, 'phone: nothing is wider than the screen', width);
  if (screenshots) await scannerShot(mobile, join(screenshots, 'screenshot-3.png'), '[data-qrbs="source"]', 24);
  await phone.close();

  // -------------------------------------------------------------- the shortcode
  await visit.goto(created.shortcode);
  const chosen = await visit.locator('[data-qrbs-root] [data-qrbs="profile"]').first().inputValue();
  check(chosen === 'fast', 'shortcode: profile="fast" is chosen first', chosen);
  const shortcodeReports = await threeScans(visit, 'shortcode');
  await writeReports(join(out, 'shortcode'), shortcodeReports, await pageFacts(visit, created.shortcode),
    browser, visit);

  // -------------------------------------------------------------- the credit line
  await visit.goto(created.credit);
  const creditLinks = await visit.$$eval('[data-qrbs-root] .qrbs__credit a', (links) => links.map((link) => link.href));
  check(new Set(creditLinks).size === 9 && creditLinks.every((href) => href.startsWith('https://qrcode-ai.com/en-US')),
    'credit: the credit line shows nine links when turned on', creditLinks);
  // The page names its engine once loaded: one scan loads it.
  await visit.locator('[data-qrbs-root] [data-qrbs="file"]').first().setInputFiles(fixture);
  await waitFinished(visit, 0);
  await writeReports(join(out, 'credit'), {}, await pageFacts(visit, created.credit), browser, visit);

  const elsewhere = [...new Set(requests.filter((url) => new URL(url).origin !== origin))];
  check(elsewhere.length === 0, 'network: every request of the visitor goes to the site itself', elsewhere);
  await visitor.close();

  // -------------------------------------------------------------- remove
  // Deactivate, as its link does; then Delete on the plugins screen, which asks for a
  // confirmation (accepted) and deletes the files in the background.
  // Two of the plugin's static files, served until they are deleted. After the removal, a
  // missing file under wp-content/plugins/ may answer 404 or a redirect to a guessed page: what
  // matters is that the file is no longer served (test/served.mjs).
  const pluginFiles = {
    'readme.txt': null,
    'assets/vendor/qrcode-barcode-scanner-wasm/qrcode-barcode-scanner_bg.wasm': WASM_SHA256,
  };
  const served = async (file) => await runChild(process.execPath, [SERVED,
    `${base}/wp-content/plugins/${SLUG}/${file}`, ...(pluginFiles[file] ? [pluginFiles[file]] : [])],
  'ignore') === 0;
  for (const file of Object.keys(pluginFiles)) {
    check(await served(file), `remove: ${file} is served before the removal`);
  }
  await adminTab(`${base}/wp-admin/plugins.php`);
  const deactivate = await page.locator(`${PLUGIN_ROW} .deactivate a`).getAttribute('href');
  await adminTab(new URL(deactivate, page.url()).href);
  check(!(await page.locator(PLUGIN_ROW).getAttribute('class')).split(/\s+/).includes('active'),
    'remove: the plugin is deactivated');
  await adminTab(`${base}/wp-admin/plugins.php`);
  await page.locator(`${PLUGIN_ROW} .delete a`).click();
  await page.waitForFunction((selector) => !document.querySelector(selector)
    || /deleted/i.test(document.querySelector(selector).textContent), PLUGIN_ROW, { timeout: 60000 });
  await adminTab(`${base}/wp-admin/plugins.php`);
  check(await page.locator(PLUGIN_ROW).count() === 0, 'remove: the plugin is no longer listed');
  for (const file of Object.keys(pluginFiles)) {
    check(!(await served(file)), `remove: ${file} is no longer served`);
  }
  await adminTab(`${base}/wp-admin/options.php`);
  const added = (await optionNames()).filter((name) => !optionsBefore.has(name)
    && !/^_(site_)?transient_/.test(name));
  // The options added during the run are WordPress's own (recently_activated records the last
  // deactivation; can_compress_scripts and theme_mods_<theme> come from the admin screens and the
  // theme). None may belong to the plugin: no name names it, and no value holds its slug.
  const optionValues = await page.$$eval('form table input[name], form table textarea[name]',
    (fields) => fields.map((field) => [field.getAttribute('name'), field.value]));
  const left = added.filter((name) => name !== 'recently_activated' && (/qrcode|qrbs|barcode|scanner/i.test(name)
    || optionValues.some(([field, value]) => field === name && /qrcode|qrbs/i.test(value))));
  check(left.length === 0, 'remove: no option of the plugin is left behind', { added, left });

  // -------------------------------------------------------------- the judges
  // The repository's own judges, run while the site still answers so that the removal is
  // checked against it: the reports of each scanner, the page facts and the removal.
  const judge = async (script, ...rest) => {
    const code = await runChild('python3', [join(ROOT, 'scripts', script), ...rest]);
    check(code === 0, `judge: ${script} ${rest[0].startsWith('/') ? '' : rest[0]}`.trim(), code);
  };
  const env = process.env;
  const runUrl = env.GITHUB_RUN_ID
    ? `${env.GITHUB_SERVER_URL}/${env.GITHUB_REPOSITORY}/actions/runs/${env.GITHUB_RUN_ID}` : null;
  const sourceUrl = env.GITHUB_SHA
    ? `${env.GITHUB_SERVER_URL}/${env.GITHUB_REPOSITORY}/tree/${env.GITHUB_SHA}/integrations/wordpress`
    : 'https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/integrations/wordpress';
  const wasmUrl = `${base}/wp-content/plugins/${SLUG}/assets/vendor/qrcode-barcode-scanner-wasm/qrcode-barcode-scanner_bg.wasm`;
  await judge('check-demo-page.py', join(out, 'credit', 'page.json'), '--example', HERE);
  for (const record of ['block', 'shortcode']) {
    const reports = join(out, record);
    const receipt = join(out, 'receipts', `${record}.json`);
    mkdirSync(dirname(receipt), { recursive: true });
    await judge('destination-acceptance.py', 'reports', '--kind', 'page',
      '--produced-by', `node test/playground.mjs (${record})`,
      '--fast', join(reports, 'fast.json'), '--frame', join(reports, 'frame.json'),
      '--full', join(reports, 'full.json'),
      '--destination', `WordPress plugin zip, ${record}, WordPress ${wp} on PHP ${php} (Playground)`,
      '--identifier', `${SLUG}-${VERSION}.zip`, '--version', ENGINE, '--url', sourceUrl,
      '--install', 'wp-admin Plugins > Add New > Upload Plugin, then Activate',
      ...(runUrl ? ['--run-url', runUrl] : []), '--receipt', receipt);
    await judge('destination-acceptance.py', 'removed', '--gone', `${process.execPath} ${SERVED} ${wasmUrl} ${WASM_SHA256}`,
      '--uninstall', 'wp-admin Plugins: Deactivate, then Delete', '--receipt', receipt);
  }

  writeFileSync(join(out, 'install.json'), `${JSON.stringify({
    schema: 'qrscan-wordpress-playground/1',
    site: { url: base, wordpress_requested: wp, php_requested: php, footer: versions.wordpress },
    plugin: { zip, version: VERSION },
    pages: { block: blockUrl, ...created },
    removal: {
      uninstall: 'wp-admin Plugins: Deactivate, then Delete',
      gone: wasmUrl,
      options_added: added,
    },
    checks,
  }, null, 2)}\n`);
  console.log(`${checks} checks passed`);
} catch (error) {
  failed = true;
  console.error(error.message);
  // What the browser showed when a check failed, for the run's artifacts.
  for (const [index, open] of browser.contexts().flatMap((context) => context.pages()).entries()) {
    await shot(open, join(out, `failure-${index}.png`));
  }
} finally {
  await browser.close();
  await site[Symbol.asyncDispose]?.();
  await site.server?.close?.();
}
process.exit(failed ? 1 : 0);
