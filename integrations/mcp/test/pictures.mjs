// SPDX-License-Identifier: MIT
// The picture of the README: the published server in the MCP Inspector, on the photo of a boarding
// pass.
//
//   npm install --prefix APP @modelcontextprotocol/inspector playwright-core @qrcode-ai-com/qrcode-barcode-scanner-mcp
//   node test/pictures.mjs --app APP [--chrome BINARY] [--out DIR]
//
// The Inspector listens on 127.0.0.1 with a random token and a new home folder. The script copies
// boarding.jpg, a photo of docs/assets/scenes, to /tmp/photos, runs the scan_file tool on it and
// stops unless the result holds the text of the photo. The Inspector shows no image, so the picture
// is the photo above the window. It writes inspector-light.png and inspector-dark.png; the files of
// images/ are these, reduced to 256 colours with pngquant.
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { parseArgs } from 'node:util';

const { values: args } = parseArgs({ options: { app: { type: 'string' }, chrome: { type: 'string' }, out: { type: 'string', default: 'out/pictures' } } });
assert.ok(args.app, '--app must name the folder where the Inspector and the server are installed');
const modules = join(resolve(args.app), 'node_modules');
const out = resolve(args.out);
const { chromium } = createRequire(join(modules, 'package.json'))('playwright-core');
const SCENE = fileURLToPath(new URL('../../../docs/assets/scenes/boarding.jpg', import.meta.url));
const TEXT = 'DEMO AIR QA042 SEAT 12A';
const PORT = '16274';
const WIDTH = 1280;

// The path is in the picture: a short one, in a folder that does not exist yet.
const photos = '/tmp/photos';
mkdirSync(photos);
const photo = join(photos, 'boarding-pass.jpg');
copyFileSync(SCENE, photo);
const home = mkdtempSync(join(tmpdir(), 'inspector-pictures-'));
const config = join(home, 'mcp.json');
writeFileSync(config, JSON.stringify({ mcpServers: { qrscan: {
  type: 'stdio', command: process.execPath, args: [join(modules, '@qrcode-ai-com/qrcode-barcode-scanner-mcp/src/cli.mjs')],
  env: { QRSCAN_MCP_ALLOWED_DIRECTORIES: photos },
} } }));
const token = randomBytes(24).toString('hex');
const server = spawn(process.execPath, [join(modules, '@modelcontextprotocol/inspector/clients/launcher/build/index.js'), '--web', '--config', config], {
  stdio: 'ignore',
  env: { ...process.env, HOME: home, HOST: '127.0.0.1', CLIENT_PORT: PORT, MCP_AUTO_OPEN_ENABLED: 'false', MCP_INSPECTOR_API_TOKEN: token },
});
let browser;
try {
  for (let i = 0; !(await fetch(`http://127.0.0.1:${PORT}/`).catch(() => null))?.ok; i += 1) {
    assert.ok(i < 60, 'the Inspector answers within a minute');
    await sleep(1000);
  }
  browser = await chromium.launch({ executablePath: args.chrome });
  mkdirSync(out, { recursive: true });
  for (const theme of ['light', 'dark']) {
    const context = await browser.newContext({ viewport: { width: WIDTH, height: 800 }, deviceScaleFactor: 2, colorScheme: theme });
    const page = await context.newPage();
    const button = (name) => page.getByRole('button', { name, exact: true });
    await page.goto(`http://127.0.0.1:${PORT}/?MCP_INSPECTOR_API_TOKEN=${token}`);
    await page.getByRole('switch').first().click({ force: true });
    await page.getByText('Tools', { exact: true }).first().click({ timeout: 30_000 });
    await page.getByText('scan_file').click();
    // The form and its result: the protocol panel and the long description are closed.
    await button('Close monitoring sidebar').click();
    await button('Hide description').click();
    await page.getByRole('textbox', { name: /path/i }).fill(photo);
    await button('Execute Tool').click();
    await page.getByText(`"${TEXT}"`).first().waitFor({ timeout: 30_000 });
    // From the path of the photo down to the first lines of the result.
    await button('Execute Tool').evaluate((element) => {
      let pane = element.parentElement;
      while (!(pane.scrollHeight > pane.clientHeight + 4 && /auto|scroll/.test(getComputedStyle(pane).overflowY))) pane = pane.parentElement;
      const label = [...pane.querySelectorAll('label')].find((candidate) => candidate.textContent.startsWith('path'));
      pane.scrollTop += label.getBoundingClientRect().top - pane.getBoundingClientRect().top - 12;
    });
    await page.mouse.move(200, 700);
    await sleep(1000);
    const image = (type, bytes) => `data:image/${type};base64,${bytes.toString('base64')}`;
    const view = image('png', await page.screenshot());
    const sheet = await context.newPage();
    await sheet.setContent(`<style>body{margin:0}img{display:block;width:${WIDTH}px}#photo{height:430px;object-fit:cover;object-position:0 48%}</style>
      <img id="photo" src="${image('jpeg', readFileSync(SCENE))}"><img src="${view}">`);
    await sheet.screenshot({ path: join(out, `inspector-${theme}.png`), fullPage: true });
    await context.close();
  }
  console.log(`inspector-light.png and inspector-dark.png are in ${out}`);
} finally {
  await browser?.close();
  server.kill();
  rmSync(home, { recursive: true, force: true });
  rmSync(photos, { recursive: true, force: true });
}
