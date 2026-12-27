// The file browser route, in a running JupyterLab: right-click the sample in the file browser,
// choose "Scan for QR codes and barcodes", and check that the panel reads that file (through the
// Jupyter server's contents API) and lists both codes, first with the default profile, then full.
// Then the keyboard opens the full report and enters its box. The browser console must not say that
// the running JupyterLab is outside the versions the extension asks for ("Unsatisfied version").
//
//   node file-browser.mjs URL FILE_NAME OUT_JSON [--screenshot PNG] [--channel NAME]
//   node file-browser.mjs URL FILE_NAME OUT_JSON --state STATE --summary TEXT [--channel NAME]
//
// URL opens JupyterLab (http://127.0.0.1:PORT/lab) or the file list of Jupyter Notebook 7
// (http://127.0.0.1:PORT/tree), whose root folder holds FILE_NAME, the mixed
// fixture. Run it from a project that installed Playwright, as distribution/acceptance/drivers/
// web-page.mjs is. It writes what the panel showed to OUT_JSON and exits 1 unless both profiles
// listed exactly the QR code and the Code 128 barcode of the fixture. With --state and --summary,
// FILE_NAME is another file: one scan with the default profile, no code, the panel in STATE
// (`empty`, `error`) and a summary that starts with TEXT.
import { writeFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { join } from 'node:path';

const args = process.argv.slice(2);
const flags = { screenshot: undefined, channel: undefined, state: undefined, summary: undefined };
const positional = [];
for (let index = 0; index < args.length; index += 1) {
  const flag = args[index].startsWith('--') ? args[index].slice(2) : undefined;
  if (flag in flags) flags[flag] = args[index += 1];
  else positional.push(args[index]);
}
const [url, fileName, out] = positional;
if (!url || !fileName || !out || !flags.state !== !flags.summary) {
  console.error('usage: node file-browser.mjs URL FILE_NAME OUT_JSON [--state STATE --summary TEXT] [--screenshot PNG] [--channel NAME]');
  process.exit(2);
}
const { chromium } = createRequire(join(process.cwd(), 'package.json'))('playwright');
const EXPECTED = flags.state ? [] : ['code128 STOCK-4827', 'qr_code https://qrc-ai.com/76xMa'];
const STATE = flags.state ?? 'result';
const SUMMARY = flags.summary ?? '2 codes found in ';
const FINAL = ['result', 'empty', 'inconclusive', 'error'];

const browser = await chromium.launch({ headless: true, channel: flags.channel });
const seen = [];
const unsatisfied = [];
let failed = false;
try {
  const page = await browser.newPage({ viewport: { width: 1360, height: 860 }, deviceScaleFactor: 2 });
  page.on('console', (message) => {
    // Other extensions may warn for themselves: the address of the script says which one spoke.
    if (/satisf/i.test(message.text()) && message.location().url.includes('/jupyterlab-qrcode-barcode-scanner/')) unsatisfied.push(message.text());
  });
  await page.goto(url, { waitUntil: 'domcontentloaded', timeout: 120000 });
  const item = page.locator('.jp-DirListing-item', { hasText: fileName }).first();
  await item.waitFor({ timeout: 120000 });
  await item.click();
  await item.click({ button: 'right' });
  await page.locator('.lm-Menu-item', { hasText: 'Scan for QR codes and barcodes' }).first().click();

  const read = () => page.evaluate(() => {
    const result = document.getElementById('result');
    const report = document.getElementById('report-json');
    return { state: result?.dataset.state, scan: Number(result?.dataset.scan ?? 0),
      profile: report?.dataset.profile, summary: document.getElementById('summary')?.textContent ?? '',
      json: report?.textContent ?? '' };
  });
  const until = async (done, what) => {
    const deadline = Date.now() + 120000;
    for (;;) {
      const now = await read();
      if (done(now)) return now;
      if (Date.now() > deadline) throw new Error(`timed out waiting for ${what}`);
      await page.waitForTimeout(250);
    }
  };
  let now = await until((state) => state.scan >= 1 && FINAL.includes(state.state), 'the scan of the file');
  for (const profile of flags.state ? [now.profile] : [now.profile, 'full']) {
    if (profile !== now.profile) {
      const before = now.scan;
      await page.selectOption('#profile', profile);
      now = await until((state) => state.scan > before && FINAL.includes(state.state), `the ${profile} scan`);
    }
    const codes = now.json ? JSON.parse(now.json).detections.map((row) => `${row.symbology} ${row.content.text}`).sort() : [];
    seen.push({ profile: now.profile, state: now.state, summary: now.summary, codes });
    if (now.state !== STATE || !now.summary.startsWith(SUMMARY) || JSON.stringify(codes) !== JSON.stringify(EXPECTED)) failed = true;
    console.log(`${now.profile ?? 'no report'}: ${now.state} · ${codes.join(' · ')} · ${now.summary}`);
  }
  if (!flags.state) {
    // The full report scrolls in its own box: the keyboard opens it, enters it and hears its name.
    await page.locator('#qrcode-barcode-scanner-panel details > summary').press('Enter');
    await page.keyboard.press('Tab');
    const box = await page.evaluate(() => { const { activeElement: node } = document;
      return [node.id, node.getAttribute('role'), node.getAttribute('aria-label'), node.tabIndex].join(' · '); });
    console.log(`keyboard: ${box}`);
    if (box !== "report-json · region · The engine's full report (JSON) · 0") failed = true;
    await page.keyboard.press('Shift+Tab');
    await page.keyboard.press('Enter');
  }
  console.log(`console: ${unsatisfied.length} version warnings of the extension`);
  for (const text of unsatisfied) console.error(`  ${text}`);
  if (unsatisfied.length > 0) failed = true;
  if (flags.screenshot) {
    // A new JupyterLab asks once about its news: answer No, as a person does before a picture.
    await page.getByRole('button', { name: 'No', exact: true }).click({ timeout: 10000 }).catch(() => {});
    await page.waitForTimeout(1000);
    await page.screenshot({ path: flags.screenshot });
  }
} catch (error) {
  failed = true;
  console.error(`file-browser: ${error.message}`);
} finally {
  await browser.close();
}
await writeFile(out, `${JSON.stringify({ opened: url, file: fileName, scans: seen, unsatisfied, passed: !failed }, null, 2)}\n`);
process.exit(failed ? 1 : 0);
