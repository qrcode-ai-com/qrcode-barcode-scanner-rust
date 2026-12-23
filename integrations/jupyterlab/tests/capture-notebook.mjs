// The picture of the README, in a running JupyterLab: run the open notebook, right-click the photo
// in the file browser, choose "Scan for QR codes and barcodes", move the panel to the right of the
// notebook as a person does, and save the page.
//
//   node capture-notebook.mjs URL PHOTO EXPECTED_JSON PNG [--theme light|dark] [--channel NAME]
//
// capture_notebook.py starts JupyterLab and runs this from tests/wasm-browser, where Playwright is
// installed. EXPECTED_JSON holds the sorted "symbology text" lines the panel must list, and the texts
// the notebook's table must show. Exits 1 on the first difference.
import { readFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { join } from 'node:path';

const args = process.argv.slice(2);
const flags = { theme: 'light', channel: undefined };
const positional = [];
for (let index = 0; index < args.length; index += 1) {
  const flag = args[index].startsWith('--') ? args[index].slice(2) : undefined;
  if (flag in flags) flags[flag] = args[index += 1];
  else positional.push(args[index]);
}
const [url, photo, expectedFile, picture] = positional;
if (!picture) {
  console.error('usage: node capture-notebook.mjs URL PHOTO EXPECTED_JSON PNG [--theme light|dark] [--channel NAME]');
  process.exit(2);
}
const { chromium } = createRequire(join(process.cwd(), 'package.json'))('playwright');
const expected = JSON.parse(await readFile(expectedFile, 'utf8'));
const TIMEOUT = 120000;

const browser = await chromium.launch({ headless: true, channel: flags.channel });
let page;
try {
  page = await browser.newPage({ viewport: { width: 1440, height: 920 }, deviceScaleFactor: 2 });
  page.setDefaultTimeout(TIMEOUT);
  await page.goto(url, { waitUntil: 'domcontentloaded', timeout: TIMEOUT });
  const item = page.locator('.jp-DirListing-item', { hasText: photo }).first();
  await item.waitFor();
  await page.locator('.jp-Notebook .jp-Cell').first().waitFor();
  // A new JupyterLab asks once about its news.
  await page.getByRole('button', { name: 'No', exact: true }).click({ timeout: 5000 }).catch(() => {});
  const menu = async (...path) => {
    await page.locator('.lm-MenuBar-item', { hasText: path[0] }).first().click();
    for (const label of path.slice(1)) await page.locator('.lm-Menu-item', { hasText: label }).first().click();
  };
  if (flags.theme === 'dark') {
    await menu('Settings', 'Theme', 'JupyterLab Dark');
    await page.locator('body[data-jp-theme-light="false"]').waitFor({ state: 'attached' });
  }
  await page.locator('#jp-main-statusbar', { hasText: '| Idle' }).waitFor();
  await page.waitForTimeout(1000);
  await menu('Run', 'Run All Cells');
  await page.locator('.jp-OutputArea-output table').first().waitFor();

  await item.click();
  await item.click({ button: 'right' });
  await page.locator('.lm-Menu-item', { hasText: 'Scan for QR codes and barcodes' }).first().click();
  await page.locator('#result[data-state="result"]').waitFor();
  await page.selectOption('#profile', 'full');
  await page.locator('#report-json[data-profile="full"]').waitFor({ state: 'attached' });
  await page.locator('#result[data-state="result"]').waitFor();
  const codes = JSON.parse(await page.locator('#report-json').textContent()).detections
    .map((row) => `${row.symbology} ${row.content.text}`).sort();
  if (JSON.stringify(codes) !== JSON.stringify(expected.panel)) throw new Error(`the panel lists ${codes}, want ${expected.panel}`);

  // Drag the panel's tab to the right edge of the work area, then the split between the two.
  const drag = async (from, to) => {
    await page.mouse.move(from.x, from.y);
    await page.mouse.down();
    for (let step = 1; step <= 20; step += 1) {
      await page.mouse.move(from.x + ((to.x - from.x) * step) / 20, from.y + ((to.y - from.y) * step) / 20);
      await page.waitForTimeout(15);
    }
    await page.waitForTimeout(400);
    await page.mouse.up();
    await page.waitForTimeout(600);
  };
  const middle = (box) => ({ x: box.x + box.width / 2, y: box.y + box.height / 2 });
  const dock = await page.locator('#jp-main-dock-panel').boundingBox();
  const tab = page.locator('#jp-main-dock-panel .lm-TabBar-tab', { hasText: 'QR Code' }).first();
  await drag(middle(await tab.boundingBox()), { x: dock.x + dock.width - 12, y: dock.y + dock.height / 2 });
  const edge = await page.locator('#jp-main-dock-panel > .lm-DockPanel-handle:not(.lm-mod-hidden)').first().boundingBox();
  await drag(middle(edge), { x: dock.x + dock.width * 0.61, y: edge.y + edge.height / 2 });

  const table = await page.locator('.jp-OutputArea-output table').first().textContent();
  for (const text of expected.table) {
    if (!table.includes(text)) throw new Error(`the notebook's table has no ${text}`);
  }
  await page.mouse.move(5, 5);
  await page.waitForTimeout(1500);
  await page.screenshot({ path: picture });
  console.log(`${flags.theme}: ${codes.join(' · ')} · ${picture}`);
} catch (error) {
  console.error(`capture-notebook: ${error.message}`);
  await page?.screenshot({ path: picture.replace(/\.png$/, '-failure.png') }).catch(() => {});
  process.exitCode = 1;
} finally {
  await browser.close();
}
