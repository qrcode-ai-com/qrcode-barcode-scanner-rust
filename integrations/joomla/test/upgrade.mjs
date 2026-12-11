// The upgrade from the published package 0.1.3 to this folder's package, on a new Joomla site,
// done the way a site administrator does it.
//
//   node test/upgrade.mjs --from pkg_qrcodebarcodescanner-0.1.3.zip
//       [--zip build/pkg_qrcodebarcodescanner-0.1.4.zip] [--image joomla:6.2.0-php8.4-apache]
//       [--db-image mariadb:11.8] [--port 8091] [--out build/upgrade]
//
// It starts the official Joomla Docker image with a MariaDB container, both new. Then, in
// Playwright's Chromium:
//   install    System > Install > Extensions > Upload Package File, with the FROM zip
//   module     a site module with settings that are not the defaults (fast profile, report and
//              credit line on, a class suffix), published in main-top on the home page only
//   before     as a visitor, one scan of the mixed fixture with that module
//   upgrade    Upload Package File again, with the new zip
//   after      the same extension rows at the new version, the same module rows, settings and
//              menu assignment, one update site, the new engine served; as a visitor, the same
//              scan with the new engine, the settings still in effect, no request elsewhere
//   remove     System > Manage > Extensions: Uninstall the package; nothing of it is left
// OUT/upgrade.json records the site, both zips and the database rows before and after. The
// containers and their network are removed at the end. Exits 1 on the first failed check.
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';

const HERE = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const ROOT = resolve(HERE, '..', '..');
const OWN = JSON.parse(readFileSync(join(HERE, 'package.json'), 'utf8'));
const VERSION = OWN.version;
const WASM_SHA256 = OWN.config.wasmSha256;
const MODULE = 'mod_qrcodebarcodescanner';
const SERVED = join(HERE, 'test', 'served.mjs');
const EXPECTED = [['code128', 'STOCK-4827'], ['qr_code', 'https://qrc-ai.com/76xMa']];
const FINAL = ['result', 'empty', 'inconclusive', 'error'];

const args = process.argv.slice(2);
const option = (name, fallback) => {
  const index = args.indexOf(name);
  return index >= 0 && args[index + 1] ? args[index + 1] : fallback;
};
const fromZip = option('--from', null);
if (!fromZip) {
  console.error('usage: node test/upgrade.mjs --from OLD.zip [--zip NEW.zip] [--image IMAGE] [--db-image IMAGE] [--port N] [--out DIR]');
  process.exit(2);
}
const from = resolve(fromZip);
const zip = resolve(option('--zip', join(HERE, 'build', `pkg_qrcodebarcodescanner-${VERSION}.zip`)));
const image = option('--image', 'joomla:6.2.0-php8.4-apache');
const dbImage = option('--db-image', 'mariadb:11.8');
const port = Number(option('--port', '8091'));
const out = resolve(option('--out', join(HERE, 'build', 'upgrade')));

let checks = 0;
function check(condition, what, detail) {
  if (!condition) {
    throw new Error(`FAIL ${what}${detail === undefined ? '' : `: ${JSON.stringify(detail)}`}`);
  }
  checks += 1;
  console.log(`ok   ${what}`);
}
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
const sha256 = (path) => createHash('sha256').update(readFileSync(path)).digest('hex');
const contents = (report) => report.detections.map((row) => [row.symbology, row.content.text]).sort();
const pause = (ms) => new Promise((done) => { setTimeout(done, ms); });

/** The manifest version inside a package zip, read with unzip from the image-free host. */
const zipVersion = (path) => {
  const xml = execFileSync('unzip', ['-p', path, 'pkg_qrcodebarcodescanner.xml'], { encoding: 'utf8' });
  return /<version>([^<]+)<\/version>/.exec(xml)[1];
};

const stageDir = mkdtempSync(join(tmpdir(), 'qrbs-joomla-upgrade-'));
const fixture = execFileSync('python3', [join(ROOT, 'scripts/destination-acceptance.py'), 'stage',
  stageDir], { encoding: 'utf8' }).trim();

// ------------------------------------------------------------------ the site, in Docker

const run = `qrbs-joomla-upgrade-${process.pid}`;
const network = run;
const dbName = `${run}-db`;
const webName = `${run}-web`;
// Throwaway credentials of a throwaway site that listens on 127.0.0.1 only.
const DB_PASSWORD = 'qrbs-test-database-password';
const ADMIN = { username: 'qrbsadmin', password: 'qrbs-test-admin-password-2026', email: 'admin@example.com' };
const PREFIX = 'qrbs_';
const docker = (...rest) => execFileSync('docker', rest, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] }).trim();
const sql = (query) => docker('exec', dbName, 'mariadb', '-uroot', `-p${DB_PASSWORD}`, '-N', '-B',
  'joomla', '-e', query);

function startSite() {
  docker('network', 'create', network);
  docker('run', '--detach', '--name', dbName, '--network', network,
    '--env', `MARIADB_ROOT_PASSWORD=${DB_PASSWORD}`, '--env', 'MARIADB_DATABASE=joomla', dbImage);
  docker('run', '--detach', '--name', webName, '--network', network,
    '--publish', `127.0.0.1:${port}:80`,
    '--env', `JOOMLA_DB_HOST=${dbName}`, '--env', 'JOOMLA_DB_USER=root',
    '--env', `JOOMLA_DB_PASSWORD=${DB_PASSWORD}`, '--env', 'JOOMLA_DB_NAME=joomla',
    '--env', `JOOMLA_DB_PREFIX=${PREFIX}`,
    '--env', 'JOOMLA_SITE_NAME=Scanner upgrade site', '--env', 'JOOMLA_ADMIN_USER=Site Administrator',
    '--env', `JOOMLA_ADMIN_USERNAME=${ADMIN.username}`, '--env', `JOOMLA_ADMIN_PASSWORD=${ADMIN.password}`,
    '--env', `JOOMLA_ADMIN_EMAIL=${ADMIN.email}`, image);
}

function stopSite() {
  for (const name of [webName, dbName]) {
    try { docker('rm', '--force', '--volumes', name); } catch { /* not started */ }
  }
  try { docker('network', 'rm', network); } catch { /* not created */ }
}

async function waitForSite(base) {
  const deadline = Date.now() + 300000;
  let last = 'no answer';
  while (Date.now() < deadline) {
    try {
      const response = await fetch(`${base}/administrator/index.php`, { redirect: 'manual' });
      const body = await response.text();
      if (response.status === 200 && /mod-login-username|name="username"/.test(body)) return;
      last = `${response.status}`;
    } catch (problem) {
      last = problem.message;
    }
    await pause(3000);
  }
  throw new Error(`the site did not answer within 5 minutes (${last})`);
}

// ------------------------------------------------------------------ the database rows

const rowsOf = (query) => sql(query).split('\n').filter(Boolean).map((line) => line.split('\t'));

function snapshot() {
  const extensions = rowsOf(`SELECT extension_id, element, type, client_id, enabled, manifest_cache FROM ${PREFIX}extensions `
    + "WHERE element IN ('pkg_qrcodebarcodescanner', 'mod_qrcodebarcodescanner') ORDER BY type")
    .map(([id, element, type, client, enabled, cache]) => ({
      id: Number(id), element, type, client: Number(client), enabled: Number(enabled),
      version: JSON.parse(cache).version,
    }));
  const modules = rowsOf(`SELECT id, title, position, published, access, showtitle, language, ordering, params FROM ${PREFIX}modules `
    + `WHERE module = '${MODULE}' ORDER BY id`)
    .map(([id, title, position, published, access, showtitle, language, ordering, params]) => ({
      id: Number(id), title, position, published: Number(published), access: Number(access),
      showtitle: Number(showtitle), language, ordering: Number(ordering), params: JSON.parse(params || '{}'),
    }));
  const ids = modules.map((row) => row.id);
  const menus = ids.length === 0 ? [] : rowsOf(`SELECT moduleid, menuid FROM ${PREFIX}modules_menu `
    + `WHERE moduleid IN (${ids.join(',')}) ORDER BY moduleid, menuid`).map(([moduleid, menuid]) => [Number(moduleid), Number(menuid)]);
  const updateSites = rowsOf(`SELECT s.update_site_id, s.location, s.enabled, e.element FROM ${PREFIX}update_sites s `
    + `LEFT JOIN ${PREFIX}update_sites_extensions x ON x.update_site_id = s.update_site_id `
    + `LEFT JOIN ${PREFIX}extensions e ON e.extension_id = x.extension_id `
    + "WHERE s.location LIKE '%integrations/joomla/updates.xml' ORDER BY s.update_site_id")
    .map(([id, location, enabled, element]) => ({ id: Number(id), location, enabled: Number(enabled), element }));
  const installed = docker('exec', webName, 'sh', '-c',
    `grep -o '<version>[^<]*</version>' /var/www/html/modules/${MODULE}/${MODULE}.xml /var/www/html/administrator/manifests/packages/pkg_qrcodebarcodescanner.xml`);
  return { extensions, modules, menus, updateSites, installed };
}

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

/** One visit of the home page and one scan of the fixture with the module's own profile. */
async function visitAndScan(browser, base, label) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 } });
  const page = await context.newPage();
  const requests = [];
  page.on('request', (request) => requests.push(request.url()));
  await page.goto(`${base}/`);
  check(await page.locator('[data-qrbs-root]').count() === 1, `${label}: one scanner on the home page`);
  const shown = await page.evaluate(() => {
    const root = document.querySelector('[data-qrbs-root]');
    const report = root.querySelector('[data-qrbs="report"]');
    return {
      profile: root.querySelector('[data-qrbs="profile"]').value,
      package: root.dataset.qrbsVersion,
      wasm: root.dataset.qrbsWasmSha256,
      credit: [...root.querySelectorAll('.qrbs__credit a')].map((link) => link.href),
      report: report.closest('[hidden]') === null && getComputedStyle(report).display !== 'none',
      suffix: document.querySelector('.upgrade-check, [class*="upgrade-check"]') !== null,
    };
  });
  const before = (await scannerState(page)).scan;
  await page.locator('[data-qrbs-root] [data-qrbs="file"]').first().setInputFiles(fixture);
  const seen = await waitFinished(page, before);
  check(FINAL.includes(seen.state) && seen.state === 'result', `${label}: a finished scan with codes`, seen.summary);
  const report = JSON.parse(seen.json);
  check(same(contents(report), EXPECTED), `${label}: the QR code and the Code 128, once each`, contents(report));
  check(report.trace.budget_exhausted === false && report.trace.engine_panics === 0,
    `${label}: uncut, no engine panic`, report.trace);
  const engine = await page.evaluate(() => document.querySelector('[data-qrbs-root]').dataset.qrbsEngineVersion);
  const elsewhere = [...new Set(requests.filter((url) => new URL(url).origin !== new URL(base).origin))];
  check(elsewhere.length === 0, `${label}: every request goes to the site itself`, elsewhere);
  await page.locator('[data-qrbs-root]').first().scrollIntoViewIfNeeded();
  try {
    await page.screenshot({ path: join(out, `${label}.png`), animations: 'disabled', caret: 'hide', timeout: 60000 });
  } catch (problem) {
    console.error(`no screenshot ${label}: ${problem.message.split('\n')[0]}`);
  }
  await context.close();
  return { ...shown, profileScanned: seen.profile, engine, codes: contents(report) };
}

// ------------------------------------------------------------------ the run

mkdirSync(out, { recursive: true });
const base = `http://127.0.0.1:${port}`;
let browser = null;
let failed = false;
const record = {
  schema: 'qrscan-joomla-upgrade/1',
  from: { zip: from, sha256: sha256(from), version: zipVersion(from) },
  to: { zip, sha256: sha256(zip), version: zipVersion(zip) },
};
try {
  check(record.to.version === VERSION && record.from.version !== VERSION,
    `the zips: ${record.from.version} then ${record.to.version}`, [record.from.version, record.to.version]);
  startSite();
  await waitForSite(base);
  sql(`UPDATE ${PREFIX}extensions SET enabled = 0 WHERE type = 'plugin' AND folder = 'system' AND element IN ('guidedtours', 'stats')`);
  const joomla = docker('exec', webName, 'php', '-r',
    "define('_JEXEC', 1); require '/var/www/html/libraries/src/Version.php'; echo (new Joomla\\CMS\\Version())->getShortVersion();");
  const php = docker('exec', webName, 'php', '-r', 'echo PHP_VERSION;');
  record.site = { image, database: dbImage, joomla, php };
  console.log(`Joomla ${joomla} on PHP ${php} at ${base} (${image})`);
  browser = await chromium.launch({ args: ['--disable-features=PaintHolding'] });
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 } });
  let page = null;
  const adminTab = async (url) => {
    if (page) await page.close();
    page = await context.newPage();
    page.on('dialog', (dialog) => { void dialog.accept(); });
    await page.goto(url);
    return page;
  };
  const admin = (query) => `${base}/administrator/index.php${query}`;
  const messages = () => page.locator('#system-message-container').innerText().catch(() => '');
  const upload = async (path) => {
    await adminTab(admin('?option=com_installer&view=install'));
    await page.locator('#install_package').setInputFiles(path);
    await page.waitForFunction(() => /successful|error|failed/i.test(
      document.querySelector('#system-message-container')?.innerText ?? ''), undefined, { timeout: 120000 });
    return messages();
  };

  // -------------------------------------------------------------- sign in
  await adminTab(admin(''));
  await page.locator('#mod-login-username').fill(ADMIN.username);
  await page.locator('#mod-login-password').fill(ADMIN.password);
  await page.locator('#btn-login-submit').click();
  await page.locator('#mod-login-username').waitFor({ state: 'detached', timeout: 60000 });
  await page.waitForLoadState('domcontentloaded');
  check(await page.locator('body.admin').count() === 1, 'the administrator is signed in');

  // -------------------------------------------------------------- install the old package
  const installText = await upload(from);
  check(/was successful/i.test(installText) && !/error|failed/i.test(installText),
    `install ${record.from.version}: the package installs`, installText);
  const installed = snapshot();
  check(installed.extensions.length === 2 && installed.extensions.every((row) => row.enabled === 1
    && row.version === record.from.version), `install ${record.from.version}: package and module registered at that version`,
  installed.extensions);

  // -------------------------------------------------------------- a configured module
  const home = Number(sql(`SELECT id FROM ${PREFIX}menu WHERE home = 1 AND client_id = 0 AND published = 1 ORDER BY id LIMIT 1`));
  check(home > 0, 'module: the site has a home menu item', home);
  await adminTab(admin('?option=com_modules&view=select&client_id=0'));
  const card = page.locator('a', { hasText: 'QR Code & Barcode Scanner' }).first();
  check(await card.count() === 1, 'module: QR Code & Barcode Scanner is among the site module types');
  await adminTab(new URL(await card.getAttribute('href'), page.url()).href);
  await page.locator('#jform_title').fill('Scan a code before the upgrade');
  await page.evaluate((menuId) => {
    document.getElementById('jform_params_profile').value = 'fast';
    document.getElementById('jform_params_show_report1').checked = true;
    document.getElementById('jform_params_show_report0').checked = false;
    document.getElementById('jform_params_show_credit1').checked = true;
    document.getElementById('jform_params_show_credit0').checked = false;
    document.getElementById('jform_params_moduleclass_sfx').value = 'upgrade-check';
    const select = document.getElementById('jform_position');
    const fancy = select.closest('joomla-field-fancy-select');
    if (fancy && fancy.choicesInstance) fancy.choicesInstance.setChoiceByValue('main-top');
    if (select.value !== 'main-top') {
      if (![...select.options].some((item) => item.value === 'main-top')) select.add(new Option('main-top', 'main-top'));
      select.value = 'main-top';
    }
    const assignment = document.getElementById('jform_assignment');
    assignment.value = '1';
    assignment.dispatchEvent(new Event('change', { bubbles: true }));
    for (const box of document.querySelectorAll('input[name="jform[assigned][]"]')) {
      box.checked = Number(box.value) === menuId;
    }
    document.getElementById('jform_published').value = '1';
  }, home);
  await Promise.all([page.waitForURL(/view=modules/), page.evaluate(() => Joomla.submitbutton('module.save'))]);
  check(/Module saved/i.test(await messages()), 'module: saved');
  const before = snapshot();
  const configured = before.modules.find((row) => row.title === 'Scan a code before the upgrade');
  check(configured && configured.position === 'main-top' && configured.published === 1,
    'module: published in main-top', configured);
  check(configured.params.profile === 'fast' && String(configured.params.show_report) === '1'
    && String(configured.params.show_credit) === '1' && configured.params.moduleclass_sfx === 'upgrade-check',
  'module: fast profile, report and credit line on, class suffix', configured.params);
  check(same(before.menus.filter(([id]) => id === configured.id), [[configured.id, home]]),
    'module: shown on the home page only', before.menus);
  record.before = before;

  // -------------------------------------------------------------- the old package at work
  record.visitBefore = await visitAndScan(browser, base, 'before');
  check(record.visitBefore.profile === 'fast' && record.visitBefore.profileScanned === 'fast',
    'before: the module scans with its fast profile', record.visitBefore);
  check(record.visitBefore.credit.length === 1, 'before: one credit link', record.visitBefore.credit);

  // -------------------------------------------------------------- the upgrade
  const upgradeText = await upload(zip);
  record.upgradeMessage = upgradeText;
  check(/was successful/i.test(upgradeText) && !/error|failed/i.test(upgradeText),
    `upgrade to ${record.to.version}: the package installs over ${record.from.version}`, upgradeText);
  const after = snapshot();
  record.after = after;
  check(same(after.extensions.map(({ version, ...rest }) => rest), before.extensions.map(({ version, ...rest }) => rest)),
    'upgrade: the same package and module rows, still enabled', { before: before.extensions, after: after.extensions });
  check(after.extensions.every((row) => row.version === record.to.version),
    `upgrade: both rows at ${record.to.version}`, after.extensions);
  check(after.installed.split('\n').every((line) => line.endsWith(`<version>${record.to.version}</version>`)),
    'upgrade: the installed manifests carry the new version', after.installed);
  check(same(after.modules, before.modules), 'upgrade: every module row, its settings included, is unchanged',
    { before: before.modules, after: after.modules });
  check(same(after.menus, before.menus), 'upgrade: every menu assignment is unchanged', { before: before.menus, after: after.menus });
  check(after.updateSites.length === 1 && same(after.updateSites, before.updateSites)
    && after.updateSites[0].enabled === 1 && after.updateSites[0].element === 'pkg_qrcodebarcodescanner',
  'upgrade: one update site, the same, still linked to the package', after.updateSites);
  const wasmUrl = `${base}/media/${MODULE}/vendor/qrcode-barcode-scanner-wasm/qrcode-barcode-scanner_bg.wasm`;
  const served = (url, sha) => {
    try {
      execFileSync(process.execPath, [SERVED, url, ...(sha ? [sha] : [])], { stdio: 'ignore' });
      return true;
    } catch {
      return false;
    }
  };
  check(served(wasmUrl, WASM_SHA256), 'upgrade: the new engine module is served', WASM_SHA256);

  // -------------------------------------------------------------- the new package at work
  record.visitAfter = await visitAndScan(browser, base, 'after');
  check(record.visitAfter.profile === 'fast' && record.visitAfter.profileScanned === 'fast',
    'after: the module still scans with its fast profile', record.visitAfter);
  check(same(record.visitAfter.credit, record.visitBefore.credit), 'after: the same credit link', record.visitAfter.credit);
  check(record.visitAfter.report === record.visitBefore.report && record.visitAfter.suffix === record.visitBefore.suffix,
    'after: the report and the class suffix as before', record.visitAfter);
  check(record.visitAfter.wasm === WASM_SHA256 && record.visitAfter.wasm !== record.visitBefore.wasm,
    'after: the page names the new engine module', [record.visitBefore.wasm, record.visitAfter.wasm]);
  check(record.visitAfter.engine === '0.13.0', 'after: the engine 0.13.0 is loaded',
    [record.visitBefore.engine, record.visitAfter.engine]);

  // -------------------------------------------------------------- remove
  await adminTab(admin('?option=com_installer&view=manage&filter[search]=QR Code'));
  const packageRow = page.locator('tr', { hasText: 'QR Code & Barcode Scanner' }).filter({ hasText: 'Package' }).first();
  check(await packageRow.count() === 1, 'remove: the package is listed once in Extensions: Manage');
  await packageRow.locator('input[name="cid[]"]').check();
  await page.locator('#toolbar button.button-status-group').click();
  await page.locator('#toolbar button.button-delete').click();
  await page.locator('joomla-dialog').getByRole('button', { name: 'Yes' }).click();
  const removed = await page.getByText(/Uninstalling the package (QR Code & Barcode Scanner )?was successful/).first()
    .waitFor({ timeout: 120000 }).then(() => true, () => false);
  check(removed, 'remove: the upgraded package uninstalls', removed ? undefined : await messages());
  check(!served(wasmUrl, WASM_SHA256), 'remove: the engine module is no longer served');
  const left = {
    extensions: sql(`SELECT COUNT(*) FROM ${PREFIX}extensions WHERE element LIKE '%qrcodebarcodescanner%'`),
    modules: sql(`SELECT COUNT(*) FROM ${PREFIX}modules WHERE module = '${MODULE}'`),
    update_sites: sql(`SELECT COUNT(*) FROM ${PREFIX}update_sites WHERE location LIKE '%integrations/joomla/updates.xml'`),
    folder: docker('exec', webName, 'sh', '-c', `ls -d /var/www/html/modules/${MODULE} /var/www/html/media/${MODULE} 2>/dev/null | wc -l`),
  };
  check(same(left, { extensions: '0', modules: '0', update_sites: '0', folder: '0' }),
    'remove: no extension, module, update site or folder is left', left);
  record.left = left;
  record.checks = checks;
  if (process.env.GITHUB_RUN_ID) {
    record.run = `${process.env.GITHUB_SERVER_URL}/${process.env.GITHUB_REPOSITORY}/actions/runs/${process.env.GITHUB_RUN_ID}`;
  }
  writeFileSync(join(out, 'upgrade.json'), `${JSON.stringify(record, null, 2)}\n`);
  console.log(`${checks} checks passed`);
} catch (error) {
  failed = true;
  console.error(error.message);
  writeFileSync(join(out, 'upgrade-failed.json'), `${JSON.stringify({ ...record, error: error.message, checks }, null, 2)}\n`);
  if (browser) {
    for (const [index, open] of browser.contexts().flatMap((context) => context.pages()).entries()) {
      try {
        await open.screenshot({ path: join(out, `failure-${index}.png`), timeout: 30000 });
      } catch { /* the page is gone */ }
    }
  }
  try {
    writeFileSync(join(out, 'docker-web.log'), execFileSync('docker', ['logs', webName],
      { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'], maxBuffer: 64 * 1024 * 1024 }));
  } catch { /* no container */ }
} finally {
  if (browser) await browser.close();
  stopSite();
}
process.exit(failed ? 1 : 0);
