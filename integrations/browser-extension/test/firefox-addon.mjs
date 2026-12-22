// The Firefox store package, installed in a new Firefox profile and driven as a user would.
//
//   node test/firefox-addon.mjs [--package ZIP] [--firefox PATH] [--out build/acceptance]
//                               [--headed]
//
// Firefox is started with a new, empty profile and WebDriver BiDi (test/bidi.mjs). The store zip
// itself is installed with `webExtension.install`, as a temporary add-on: release Firefox installs
// an unsigned add-on only that way, and the signed copy from Firefox Add-ons differs from this zip
// only by Mozilla's signature files. Then it checks:
//   install   the add-on ID, the two permissions, no site granted, the "Scan this image" item
//   popup     the toolbar page in a tab: the mixed fixture, given to the file input, in fast,
//             frame and full (release Firefox refuses input.setFiles on an add-on page, so the
//             file goes through a DataTransfer there: test/bidi.mjs)
//   states    a QR code alone, then a Code 128 barcode alone; an image with no code empties the
//             previous result; a file that is not an image is an error and shows nothing
//   menu      a right-click on the image of a page and the "Scan this image" item of the menu it
//             opens: both codes, the QR code alone, the barcode alone and no code; then an image
//             whose site lets no other site read it: "Allow access", and both codes once allowed
//   network   a local page shows the request listener works; then the only requests that reach a
//             site are those of the clicked images, and the page reports the pinned module
//   remove    `webExtension.uninstall`, then the add-on's page is gone
// FIREFOX or --firefox names the binary (default: firefox on the PATH). Firefox's own question
// after "Allow access" is answered yes by a preference of the test profile, not by a click.
// Writes fast.json, frame.json, full.json and page.json under OUT/firefox-addon.
import { createHash } from 'node:crypto';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { GECKO_ID } from '../scripts/manifest.mjs';
import { Bidi, BidiPage, launchFirefox } from './bidi.mjs';
import {
  ENGINE, HERE, check, checkCount, finished, option, pageFacts, readState, ready, same,
  threeProfiles,
} from './page-contract.mjs';
import { stagePictures } from './pictures.mjs';

const own = JSON.parse(readFileSync(join(HERE, 'package.json'), 'utf8'));
const packageZip = resolve(option('--package',
  join(HERE, 'build', `qrcode-barcode-scanner-firefox-${own.version}.zip`)));
const binary = option('--firefox', process.env.FIREFOX || 'firefox');
const out = resolve(option('--out', join(HERE, 'build', 'acceptance')));
const headed = process.argv.includes('--headed');
const packageSha256 = createHash('sha256').update(readFileSync(packageZip)).digest('hex');

// The add-on's moz-extension:// address is random per profile; this preference fixes it.
const UUID = '5b2e7c1a-93d4-4f0e-8a61-0c7d2e9b4f35';
const base = `moz-extension://${UUID}`;

const pictures = stagePictures(mkdtempSync(join(tmpdir(), 'qrscan-firefox-addon-')));
const fixture = pictures.mixed.path;

const profile = mkdtempSync(join(tmpdir(), 'qrscan-firefox-profile-'));
writeFileSync(join(profile, 'user.js'), [
  `user_pref("extensions.webextensions.uuids", ${JSON.stringify(JSON.stringify({
    [GECKO_ID]: UUID }))});`,
  'user_pref("browser.shell.checkDefaultBrowser", false);',
  'user_pref("datareporting.policy.dataSubmissionEnabled", false);',
  // Grants what `permissions.request` asks for, without the question.
  'user_pref("extensions.webextOptionalPermissionPrompts", false);',
  '',
].join('\n'));

// The control page: WebDriver BiDi reports http(s) requests, not the add-on's own files, so the
// network check first proves on this page that a request is seen. The same server gives the
// pages and the images of the menu test. Any site may read the images, but for closed.png, which
// comes without the CORS header, as on most sites. `served` counts the reads of the add-on, which
// Firefox marks with its origin.
const served = [];
const server = createServer((request, response) => {
  const image = /^\/(mixed|qr|code128|blank|closed)\.png$/.exec(request.url);
  if (image) {
    if (/^moz-extension:/.test(request.headers.origin ?? '')) {
      served.push(`${request.method} ${request.url}`);
    }
    const headers = { 'content-type': 'image/png', 'cache-control': 'no-store' };
    if (image[1] !== 'closed') headers['access-control-allow-origin'] = '*';
    response.writeHead(200, headers);
    response.end(readFileSync(pictures[image[1] === 'closed' ? 'mixed' : image[1]].path));
    return;
  }
  response.writeHead(200, { 'content-type': 'text/html', 'cache-control': 'no-store' });
  const shown = /^\/page\/(\w+\.png)$/.exec(request.url);
  // A data: icon, so that no favicon request arrives after the add-on page has opened.
  response.end('<!doctype html><title>Control</title><link rel="icon" href="data:,">'
    + `${shown ? `<img src="/${shown[1]}" alt="" width="400">` : '<p>Control page</p>'}`);
});
await new Promise((done) => { server.listen(0, '127.0.0.1', done); });
const site = `http://127.0.0.1:${server.address().port}`;
const control = `${site}/control.html`;

// ------------------------------------------------------------------ install

const { child, url } = await launchFirefox(binary, { profile, headless: !headed });
const bidi = await Bidi.connect(url);
let finishedCleanly = false;
try {
  const session = await bidi.send('session.new', { capabilities: {} });
  const browserVersion = session.capabilities.browserVersion;
  console.log(`firefox ${browserVersion} from ${binary}`);

  const requests = [];
  bidi.onEvent((message) => {
    if (message.method === 'network.beforeRequestSent' && message.params.context) {
      requests.push({ context: message.params.context, url: message.params.request.url });
    }
  });
  await bidi.send('session.subscribe', { events: ['network.beforeRequestSent'] });

  const installed = await bidi.send('webExtension.install',
    { extensionData: { type: 'archivePath', path: packageZip } });
  check(installed.extension === GECKO_ID, 'the store zip installs as add-on '
    + `${GECKO_ID}`, installed);

  const tree = await bidi.send('browsingContext.getTree', {});
  const page = new BidiPage(bidi, tree.contexts[0].context);
  await page.goto(control);
  check(requests.some((row) => row.url === control),
    'control: the request listener sees a page request', requests);
  const sinceControl = requests.length;
  await page.goto(`${base}/scanner.html?view=popup`);
  let seen = await ready(page);
  check(seen.state === 'ready', 'the popup page loads the scanner in the add-on', seen.summary);

  const manifest = await page.evaluate(() => browser.runtime.getManifest());
  // Firefox gives back the manifest it normalized: an absent list reads as [].
  const gecko = manifest.browser_specific_settings?.gecko ?? {};
  check(same(manifest.permissions, ['contextMenus'])
    && (manifest.host_permissions ?? []).length === 0 && gecko.id === GECKO_ID,
  'it holds contextMenus only, its ID, and no host permission at install',
  { permissions: manifest.permissions, host: manifest.host_permissions, id: gecko.id });
  check(same(gecko.data_collection_permissions?.required, ['none'])
    && (gecko.data_collection_permissions?.optional ?? []).length === 0,
  'Firefox reads the declaration that no data is collected', gecko.data_collection_permissions);
  const granted = await page.evaluate(() => browser.permissions.getAll());
  check(granted.origins.length === 0, 'no site is granted after install', granted.origins);
  const menu = await page.evaluate(async () => {
    for (let attempt = 0; attempt < 50; attempt += 1) {
      try {
        await browser.contextMenus.update('scan-image', {});
        return true;
      } catch {
        await new Promise((done) => { setTimeout(done, 100); });
      }
    }
    return false;
  });
  check(menu, 'the "Scan this image" menu item exists');

  // ---------------------------------------------------------------- the three profiles

  await threeProfiles(page, 'firefox-addon', join(out, 'firefox-addon'),
    () => page.setInputFiles('#file', fixture));
  const facts = await pageFacts(page, join(out, 'firefox-addon'),
    { name: 'firefox', version: browserVersion });
  check(facts.package.engine_version === ENGINE && facts.package.version === ENGINE,
    'the page names the package and the engine it loaded', facts.package);

  for (const [name, what] of [['qr', 'a QR code alone'], ['code128', 'a Code 128 barcode alone']]) {
    seen = await readState(page);
    await page.setInputFiles('#file', pictures[name].path);
    seen = await finished(page, seen.scan);
    check(seen.state === 'result' && same(seen.shown, pictures[name].codes),
      `a chosen file with ${what} gives that code and nothing else`, seen.shown);
  }
  await page.setInputFiles('#file', pictures.blank.path);
  seen = await finished(page, seen.scan);
  check(seen.state === 'empty' && seen.shown.length === 0,
    'an image without a code: empty, and the previous codes are gone', seen.summary);
  await page.setInputFiles('#file', pictures.notImage.path);
  seen = await finished(page, seen.scan);
  check(seen.state === 'error' && seen.shown.length === 0 && seen.json === '',
    'a file that is not an image: an error, nothing shown', seen.summary);

  // ---------------------------------------------------------------- the menu item

  // A right-click on the picture of a page, then the item of the menu that opens. Both are the
  // browser's own: the protocol moves and presses the mouse, and the menu, which is part of the
  // browser window and not of the page, runs its item as a click on it does.
  const windows = await bidi.send('browsingContext.getTree', { 'moz:scope': 'chrome' });
  const browserWindow = new BidiPage(bidi,
    windows.contexts.find((row) => row.url.endsWith('/browser.xhtml')).context);
  const web = new BidiPage(bidi,
    (await bidi.send('browsingContext.create', { type: 'tab' })).context);
  const scanFromMenu = async (picture) => {
    await bidi.send('browsingContext.activate', { context: web.context });
    await web.goto(`${site}/page/${picture}`);
    await web.waitForFunction(() => document.querySelector('img').naturalWidth > 0);
    const known = new Set((await bidi.send('browsingContext.getTree', {})).contexts
      .map((row) => row.context));
    await bidi.send('input.performActions', { context: web.context, actions: [{
      type: 'pointer', id: 'mouse', actions: [{ type: 'pointerMove', x: 60, y: 60 },
        { type: 'pointerDown', button: 2 }, { type: 'pointerUp', button: 2 }] }] });
    const label = await browserWindow.waitForFunction(() => {
      const open = document.getElementById('contentAreaContextMenu');
      const item = open.state === 'open' && open.querySelector('[id$="-menuitem-_scan-image"]');
      if (!item || item.hidden) return null;
      open.activateItem(item);
      return item.label;
    });
    check(label === 'Scan this image', `right-click on ${picture}: the menu offers the scan`,
      label);
    let opened;
    for (let attempt = 0; attempt < 100 && !opened; attempt += 1) {
      opened = (await bidi.send('browsingContext.getTree', {})).contexts
        .find((row) => !known.has(row.context) && row.url.startsWith(`${base}/scanner.html?r`));
      if (!opened) await new Promise((done) => { setTimeout(done, 100); });
    }
    check(/\?request=[a-z0-9]+-\d+$/.test(opened?.url ?? ''),
      `right-click on ${picture}: the scanner page opens`, opened?.url);
    return new BidiPage(bidi, opened.context);
  };
  const scanned = (menuPage) => menuPage.waitForFunction(
    () => Number(document.getElementById('report-json')?.dataset.scan) > 0, undefined,
    { timeout: 120000 });

  for (const [name, what] of [['mixed', 'both codes'], ['qr', 'a QR code alone'],
    ['code128', 'a Code 128 barcode alone'], ['blank', 'no code']]) {
    const menuPage = await scanFromMenu(`${name}.png`);
    await scanned(menuPage);
    seen = await readState(menuPage);
    check(seen.state === (name === 'blank' ? 'empty' : 'result')
      && same(seen.shown, pictures[name].codes),
    `menu: an image of a page with ${what} gives that and nothing else`, seen);
    await bidi.send('browsingContext.close', { context: menuPage.context });
  }

  // The same picture without the header that lets other sites read it. In Firefox the click opens
  // no site, not even the page's own: the scanner page has to ask.
  const closedPage = await scanFromMenu('closed.png');
  const asked = await closedPage.waitForFunction(() => {
    const button = document.getElementById('allow-site');
    return button.hidden ? null : { button: button.textContent,
      codes: document.querySelectorAll('.detection').length };
  });
  check(asked.button.startsWith('Allow access') && asked.button.includes('127.0.0.1')
    && asked.codes === 0, 'menu: an image its own site keeps closed: "Allow access" for that site',
  asked);
  // Firefox grants a site on a user's press only: this one goes through the browser window, at the
  // place of the button.
  const button = await closedPage.evaluate(() => {
    const box = document.getElementById('allow-site').getBoundingClientRect();
    return { x: box.x + box.width / 2, y: box.y + box.height / 2 };
  });
  await browserWindow.evaluate((place) => {
    const shown = gBrowser.selectedBrowser.getBoundingClientRect();
    const [x, y] = [shown.x + place.x, shown.y + place.y];
    for (const [type, clickCount] of [['mousemove', 0], ['mousedown', 1], ['mouseup', 1]]) {
      if (window.synthesizeMouseEvent) {
        window.synthesizeMouseEvent(type, x, y, { button: 0, clickCount }, {});
      } else {
        window.windowUtils.sendMouseEvent(type, x, y, 0, clickCount, 0);
      }
    }
  }, button);
  await scanned(closedPage);
  seen = await readState(closedPage);
  check(seen.state === 'result' && same(seen.shown, pictures.mixed.codes),
    'menu: once that site is allowed, its image gives both codes', seen);
  const allowed = await page.evaluate(() => browser.permissions.getAll());
  check(same(allowed.origins, ['http://127.0.0.1/*']), 'only that site was granted',
    allowed.origins);
  await bidi.send('browsingContext.close', { context: closedPage.context });
  await bidi.send('browsingContext.close', { context: web.context });

  // ---------------------------------------------------------------- network and removal

  const names = ['mixed', 'qr', 'code128', 'blank', 'closed'].map((name) => `${name}.png`);
  const images = names.flatMap((name) => [`${site}/${name}`, `${site}/page/${name}`]);
  const outside = requests.slice(sinceControl)
    .filter((row) => !/^(moz-extension|data|blob|about):/.test(row.url)
      && !images.includes(row.url));
  check(outside.length === 0, 'no other request of the add-on left the browser', outside);
  // The closed image: refused without and with cookies, then read once its site is allowed.
  const reads = served.filter((row) => row !== 'GET /closed.png');
  check(same(reads, names.slice(0, 4).map((name) => `GET /${name}`)),
    'each clicked image was read once, from its own site', reads);
  check(served.length - reads.length >= 2 && served.length - reads.length <= 4,
    'the closed image was asked for without and with cookies, and again once allowed', served);
  check(facts.package.wasm_sha256 === own.config.wasmSha256,
    'the page reports the pinned WebAssembly module', facts.package.wasm_sha256);

  await bidi.send('webExtension.uninstall', { extension: GECKO_ID });
  let gone;
  try {
    await page.goto(`${base}/scanner.html`);
    gone = !(await page.evaluate(() => Boolean(document.getElementById('result'))));
  } catch {
    gone = true;
  }
  check(gone, 'after webExtension.uninstall the add-on page is gone');

  writeFileSync(join(out, 'firefox-addon-run.json'), `${JSON.stringify({
    checks: checkCount(), package: { path: packageZip, sha256: packageSha256 }, fixture,
    browser: `firefox ${browserVersion}`, binary, file_route: page.fileRoute, served,
    requests: requests.map((row) => row.url),
  }, null, 2)}\n`);
  // Release Firefox may close the connection instead of answering; either way the run is over.
  await bidi.send('session.end', {}, { timeout: 5000 }).catch(() => {});
  finishedCleanly = true;
  console.log(`${checkCount()} checks passed`);
} finally {
  bidi.close();
  child.kill();
  server.close();
  // The profile is a temporary folder of this run only.
  rmSync(profile, { recursive: true, force: true });
  if (!finishedCleanly) process.exitCode = 1;
}
