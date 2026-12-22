// SPDX-License-Identifier: MIT
// The picture of the README: the published node in a running Node-RED, on the photo of a can.
//
//   npm install --prefix APP node-red playwright-core node-red-contrib-image-output @qrcode-ai-com/node-red-qrcode-barcode-scanner
//   node test/pictures.mjs --app APP [--chrome BINARY] [--out DIR]
//
// Node-RED finds the nodes in APP/node_modules and starts with a new user folder, on 127.0.0.1. The
// flow downloads drink.jpg, a photo of docs/assets/scenes, shows it with the image node of
// node-red-contrib-image-output and scans it. The script presses the inject button, opens the
// result in the debug panel and stops unless it holds the number under the bars of the photo.
// It writes flow-light.png and flow-dark.png; the files of images/ are these, reduced to 256
// colours with pngquant.
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { parseArgs } from 'node:util';

const { values: args } = parseArgs({ options: { app: { type: 'string' }, chrome: { type: 'string' }, out: { type: 'string', default: 'out/pictures' } } });
assert.ok(args.app, '--app must name the folder where Node-RED and the nodes are installed');
const app = resolve(args.app);
const out = resolve(args.out);
const { chromium } = createRequire(join(app, 'package.json'))('playwright-core');
const PHOTO = 'https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/drink.jpg';
const TEXT = '2400482700159';
const PORT = 18_880;
const EDITOR = `http://127.0.0.1:${PORT}/`;

const user = mkdtempSync(join(tmpdir(), 'node-red-pictures-'));
const id = (n) => `a1b2c3d4e5f6000${n}`;
const node = (n, type, name, x, y, wires, more) => ({ id: id(n), type, z: id(1), name, x, y, wires, ...more });
const debug = { active: true, tosidebar: true, console: false, tostatus: false, targetType: 'msg' };
writeFileSync(join(user, 'flows.json'), JSON.stringify([
  { id: id(1), type: 'tab', label: 'Bottling line', disabled: false, info: '' },
  node(2, 'inject', 'new photo', 85, 60, [[id(3)]], { props: [], repeat: '', once: false, topic: '' }),
  node(3, 'http request', 'get photo', 225, 60, [[id(4), id(5)]], { method: 'GET', ret: 'bin', paytoqs: 'ignore', url: PHOTO, headers: [] }),
  node(4, 'qrcode-barcode-scanner', '', 440, 60, [[id(6)]], { property: 'payload', profile: 'full', budgetMs: '' }),
  node(5, 'image', 'preview', 120, 150, [], { width: '700', data: 'payload', dataType: 'msg', active: true, pass: false, outputs: 0 }),
  node(6, 'switch', 'found?', 600, 60, [[id(7)], [id(8)]], { property: 'texts.length', propertyType: 'msg', rules: [{ t: 'gt', v: '0', vt: 'num' }, { t: 'else' }], checkall: 'false', outputs: 2 }),
  node(7, 'debug', 'decoded codes', 755, 40, [], { ...debug, complete: 'codes' }),
  node(8, 'debug', 'no code', 735, 80, [], { ...debug, complete: 'payload' }),
]));
writeFileSync(join(user, 'settings.js'), `module.exports = {
  flowFile: 'flows.json', uiHost: '127.0.0.1', uiPort: ${PORT}, credentialSecret: false,
  telemetry: { enabled: false, updateNotification: false }, editorTheme: { tours: false, projects: { enabled: false } },
};`);

const server = spawn(process.execPath, [join(app, 'node_modules/node-red/red.js'), '--userDir', user], { cwd: user, stdio: 'ignore' });
let browser;
try {
  for (let i = 0; !(await fetch(EDITOR).catch(() => null))?.ok; i += 1) {
    assert.ok(i < 60, 'Node-RED answers within a minute');
    await sleep(1000);
  }
  browser = await chromium.launch({ executablePath: args.chrome });
  mkdirSync(out, { recursive: true });
  for (const theme of ['light', 'dark']) {
    const context = await browser.newContext({ viewport: { width: 1400, height: 800 }, deviceScaleFactor: 2, colorScheme: theme });
    const page = await context.newPage();
    await page.goto(EDITOR);
    await page.locator('.red-ui-flow-node').first().waitFor({ timeout: 60_000 });
    await sleep(1500);
    // The palette on its parser group, where the node is, and the debug panel: the rest is closed.
    for (const panel of ['Explorer', 'Information']) {
      const toggle = page.locator(`button[aria-label="${panel}"].selected`);
      if (await toggle.count()) await toggle.click();
    }
    for (const group of ['common', 'function', 'network', 'output', 'sequence']) await page.locator(`#red-ui-palette-header-${group}`).click();
    await page.mouse.click(700, 760);
    await page.locator(`[id="${id(2)}"] .red-ui-flow-node-button-button`).click();
    // The list, its first code, then what the code holds.
    for (let i = 0; i < 3; i += 1) {
      await page.locator('.red-ui-debug-msg-object-handle').nth(i).click({ timeout: 30_000 });
      await sleep(400);
    }
    const shown = await page.locator('.red-ui-debug-msg').innerText();
    assert.ok(shown.includes(`text: "${TEXT}"`), `the debug panel shows ${TEXT}, not: ${shown}`);
    await page.mouse.move(700, 780);
    await sleep(1000);
    await page.screenshot({ path: join(out, `flow-${theme}.png`) });
    await context.close();
  }
  console.log(`flow-light.png and flow-dark.png are in ${out}`);
} finally {
  await browser?.close();
  server.kill();
  rmSync(user, { recursive: true, force: true });
}
