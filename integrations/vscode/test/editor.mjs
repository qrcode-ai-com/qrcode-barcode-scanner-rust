// SPDX-License-Identifier: MIT
// The packaged VSIX in a real VS Code: installed by the editor's own command into a new profile,
// then driven with the mouse and the keyboard through the DevTools protocol.
//
//   node test/editor.mjs --code VSCODE_BINARY [--vsix FILE] [--out DIR]
//
// It right-clicks each test image in the Explorer, chooses the extension's menu item, reads the
// list, copies a text and reads the output channel:
//   mixed-code128-qr.png    a QR code (https://qrc-ai.com/76xMa) and a Code 128 (STOCK-4827)
//   code128-stock-4827.png  the barcode alone
//   blank.png               no code
//   broken.png              a text file with the name of an image
// It writes a light and a dark screenshot of the first scan and editor.json into DIR
// (out/editor by default). VSCODE_BINARY is the editor's executable, such as
// VSCode-linux-x64/code; on Linux without a display, run it under xvfb-run. Exits 1 on the first
// failed check. No dependency: Node.js 22 has the WebSocket client the protocol needs.
import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:net';
import { tmpdir } from 'node:os';
import { basename, dirname, join, resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { whitePng } from './images.mjs';

const here = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const repository = resolve(here, '..', '..');
const manifest = JSON.parse(readFileSync(join(here, 'package.json'), 'utf8'));
const engine = manifest.devDependencies['@qrcode-ai-com/qrcode-barcode-scanner-wasm'];
const option = (name, fallback) => {
  const at = process.argv.indexOf(name);
  return at >= 0 ? process.argv[at + 1] : fallback;
};
const code = resolve(option('--code', ''));
const vsix = resolve(option('--vsix', join(here, 'out', `${manifest.name}-${manifest.version}.vsix`)));
const out = resolve(option('--out', join(here, 'out', 'editor')));
assert.ok(existsSync(code), `--code must name a VS Code executable, not ${code}`);
assert.ok(existsSync(vsix), `${vsix} is missing: run npm run package first`);
mkdirSync(out, { recursive: true });

const MENU = 'Scan QR codes and barcodes';
const root = mkdtempSync(join(tmpdir(), 'qrscan-editor-'));
const workspace = join(root, 'labels');
const extensions = join(root, 'extensions');
mkdirSync(workspace);
for (const name of ['mixed-code128-qr.png', 'code128-stock-4827.png']) {
  copyFileSync(join(repository, 'fixtures', 'symbology', name), join(workspace, name));
}
writeFileSync(join(workspace, 'blank.png'), whitePng(repository));

// The editor's own command line installs the VSIX, as a user or a provisioning script would.
const cli = join(dirname(code), 'bin', basename(code));
const listed = (args) => execFileSync(cli, [...args, '--extensions-dir', extensions, '--user-data-dir', join(root, 'cli')], {
  encoding: 'utf8', env: { ...process.env, DONT_PROMPT_WSL_INSTALL: '1' },
});
listed(['--install-extension', vsix]);
const identifier = `${manifest.publisher}.${manifest.name}@${manifest.version}`;
assert.ok(listed(['--list-extensions', '--show-versions']).split(/\r?\n/).includes(identifier), `${identifier} is installed`);
const version = listed(['--version']).split(/\r?\n/)[0];
// The current default themes came with 1.77.
const modern = Number(version.split('.')[1]) >= 77 || Number(version.split('.')[0]) > 1;
const THEMES = modern ? { light: 'Default Light Modern', dark: 'Default Dark Modern' }
  : { light: 'Default Light+', dark: 'Default Dark+' };

const freePort = () => new Promise((done, fail) => {
  const server = createServer();
  server.once('error', fail);
  server.listen(0, '127.0.0.1', () => {
    const { port } = server.address();
    server.close(() => done(port));
  });
});

/** Repeat `probe` until it returns something, or fail with what was expected. */
async function until(what, probe, timeout = 60_000) {
  const end = Date.now() + timeout;
  let last;
  while (Date.now() < end) {
    try {
      const value = await probe();
      if (value) return value;
    } catch (error) {
      last = error;
    }
    await sleep(150);
  }
  throw new Error(`timed out waiting for ${what}${last ? `: ${last.message}` : ''}`);
}

async function openEditor(theme) {
  const profile = join(root, `profile-${theme}`);
  mkdirSync(join(profile, 'User'), { recursive: true });
  // Menus drawn by the page instead of the system, no welcome page, no assistant, no network use.
  writeFileSync(join(profile, 'User', 'settings.json'), JSON.stringify({
    'window.titleBarStyle': 'custom', 'window.menuStyle': 'custom', 'window.commandCenter': false,
    'workbench.colorTheme': THEMES[theme], 'window.autoDetectColorScheme': false,
    'workbench.startupEditor': 'none', 'workbench.tips.enabled': false,
    'workbench.secondarySideBar.defaultVisibility': 'hidden', 'workbench.layoutControl.enabled': false,
    'chat.disableAIFeatures': true, 'chat.commandCenter.enabled': false,
    'telemetry.telemetryLevel': 'off', 'update.mode': 'none', 'extensions.autoCheckUpdates': false,
    'extensions.autoUpdate': false, 'extensions.ignoreRecommendations': true,
    'workbench.enableExperiments': false, 'security.workspace.trust.enabled': false, 'git.enabled': false,
  }, null, 2));
  const port = await freePort();
  const child = spawn(code, [
    workspace, '--user-data-dir', profile, '--extensions-dir', extensions, `--remote-debugging-port=${port}`,
    '--no-sandbox', '--disable-gpu', '--skip-welcome', '--skip-release-notes', '--disable-workspace-trust',
    '--disable-telemetry', '--disable-updates', '--password-store=basic', '--window-size=1280,800',
  ], { stdio: 'ignore', env: { ...process.env, ELECTRON_RUN_AS_NODE: undefined } });
  const target = await until('the editor window', async () => {
    const pages = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
    return pages.find((page) => page.type === 'page' && /workbench/.test(page.url));
  });
  const socket = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((done, fail) => {
    socket.addEventListener('open', done, { once: true });
    socket.addEventListener('error', () => fail(new Error('the DevTools connection failed')), { once: true });
  });
  const pending = new Map();
  let next = 0;
  socket.addEventListener('message', ({ data }) => {
    const message = JSON.parse(data);
    const waiting = pending.get(message.id);
    if (!waiting) return;
    pending.delete(message.id);
    if (message.error) waiting.fail(new Error(message.error.message));
    else waiting.done(message.result);
  });
  const send = (method, params = {}) => new Promise((done, fail) => {
    next += 1;
    pending.set(next, { done, fail });
    socket.send(JSON.stringify({ id: next, method, params }));
  });
  // Menus live in a shadow root, so the search walks into every one of them.
  const evaluate = async (expression) => {
    const { result, exceptionDetails } = await send('Runtime.evaluate', {
      expression: `(() => { const all = (selector) => { const found = []; const walk = (node) => {
        found.push(...node.querySelectorAll(selector));
        for (const element of node.querySelectorAll('*')) if (element.shadowRoot) walk(element.shadowRoot);
      }; walk(document); return found; };
      const text = (element) => element.textContent.replace(/\\u00a0/g, ' ').trim();
      const box = (element) => { const r = element.getBoundingClientRect(); return r.width && r.height
        ? { x: r.x + r.width / 2, y: r.y + r.height / 2 } : null; };
      return (${expression}); })()`,
      returnByValue: true, awaitPromise: true,
    });
    if (exceptionDetails) throw new Error(exceptionDetails.exception?.description ?? exceptionDetails.text);
    return result.value;
  };
  const mouse = async ({ x, y }, button = 'left') => {
    await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y });
    for (const type of ['mousePressed', 'mouseReleased']) {
      await send('Input.dispatchMouseEvent', { type, x, y, button, clickCount: 1 });
      await sleep(60);
    }
  };
  const find = (selector, wanted) => evaluate(
    `all(${JSON.stringify(selector)}).filter((e) => text(e).includes(${JSON.stringify(wanted)}) || (e.getAttribute('aria-label') ?? '').includes(${JSON.stringify(wanted)})).map(box).find(Boolean) ?? null`);
  return {
    child, send, evaluate, mouse, find,
    click: async (what, selector, wanted, button) => mouse(await until(what, () => find(selector, wanted)), button),
    async close() {
      socket.close();
      const gone = new Promise((done) => child.once('exit', done));
      child.kill();
      await Promise.race([gone, sleep(10_000).then(() => child.kill('SIGKILL'))]);
    },
  };
}

const ROW = '.explorer-folders-view .monaco-list-row';
const PICK = '.quick-input-widget .monaco-list-row';

async function scan(editor, name) {
  await editor.click(`${name} in the Explorer`, ROW, name, 'right');
  // The editor ignores a press that comes too soon after its menu opened, and the menu stays open:
  // press again until it is gone.
  const item = () => editor.find('.monaco-menu .action-item', MENU);
  await until(`the menu item ${MENU}`, item);
  await until(`the menu to close on ${MENU}`, async () => {
    const place = await item();
    if (!place) return true;
    await sleep(300);
    await editor.mouse(place);
    await sleep(300);
    return !(await item());
  });
}

/** Rows of the open list: [text, format]. */
const rows = (editor) => editor.evaluate(`all(${JSON.stringify(PICK)}).map((row) => [
  ...row.querySelectorAll('.label-name, .label-description')].map(text).slice(0, 2)).filter((row) => row[0])`);

const results = { vscode: version, extension: identifier, engine, vsixSha256: createHash('sha256').update(readFileSync(vsix)).digest('hex'), checks: [] };
const passed = (what) => {
  results.checks.push(what);
  console.log(`ok   ${what}`);
};
const message = (editor, wanted) => until(`the message "${wanted}"`, () => editor.find('.notification-toast', wanted));

let editor;
try {
  passed(`VS Code ${version} installs ${identifier} from its VSIX`);
  for (const theme of ['light', 'dark']) {
    editor = await openEditor(theme);
    await until('the test images in the Explorer', () => editor.find(ROW, 'mixed-code128-qr.png'));
    await editor.click('mixed-code128-qr.png in the Explorer', ROW, 'mixed-code128-qr.png');
    await sleep(1500);
    await scan(editor, 'mixed-code128-qr.png');
    await until('the list of codes', () => editor.find(PICK, 'STOCK-4827'));
    const codes = (await rows(editor)).slice(0, 2).sort();
    assert.deepEqual(codes, [['STOCK-4827', 'Code 128'], ['https://qrc-ai.com/76xMa', 'QR Code']]);
    // What the panel shows by itself, with nothing scrolled: the whole answer. The pointer waits
    // over the panel, away from the tabs, so that no tip covers the screenshot.
    const LINES = "all('.output-view .view-lines, .panel .view-lines').filter(box)";
    const pane = await until('the output channel', () => editor.evaluate(`${LINES}.map((lines) => box(lines.closest('.monaco-editor'))).find(Boolean) ?? null`));
    await editor.send('Input.dispatchMouseEvent', { type: 'mouseMoved', ...pane });
    const shown = () => editor.evaluate("all('.output-view .view-line, .panel .view-line').map((line) => [line.getBoundingClientRect().top, text(line)]).sort((a, b) => a[0] - b[0]).map((line) => line[1])");
    const lines = await until('the answer in the output', async () => {
      const seen = (await shown()).filter(Boolean);
      if (seen.at(-1)?.startsWith('Profile full')) return seen;
      throw new Error(`the panel shows ${JSON.stringify(seen)}`);
    });
    assert.equal(lines[0], '2 codes found in mixed-code128-qr.png', lines.join('\n'));
    assert.equal(lines.at(-1), `Profile full · budget profile default · scanner ${engine}`, lines.join('\n'));
    assert.equal(lines.length, 5, lines.join('\n'));
    assert.ok(lines.some((line) => /^\d\. QR Code: https:\/\/qrc-ai\.com\/76xMa$/.test(line)), lines.join('\n'));
    assert.ok(lines.some((line) => /^\d\. Code 128: STOCK-4827$/.test(line)), lines.join('\n'));
    assert.ok(await editor.find(PICK, 'STOCK-4827'), 'the list is still open');
    await sleep(500);
    const { data } = await editor.send('Page.captureScreenshot', { format: 'png' });
    writeFileSync(join(out, `scan-result-${theme}.png`), Buffer.from(data, 'base64'));
    passed(`right-click on the mixed image, ${theme} theme: both texts in the list and in the output of scanner ${engine}`);
    if (theme === 'light') {
      await editor.click('the Code 128 row', PICK, 'STOCK-4827');
      await message(editor, 'Copied the Code 128 text.');
      passed('choosing the Code 128 row copies its text');
      await scan(editor, 'code128-stock-4827.png');
      await until('the list of the barcode image', () => editor.find('.quick-input-widget', '1 code found in code128-stock-4827.png'));
      assert.deepEqual((await rows(editor))[0], ['STOCK-4827', 'Code 128']);
      const score = await until('the score line of the barcode image', async () => (
        (await shown()).find((line) => /quality score/.test(line) && !/100 \(excellent\)/.test(line))));
      assert.match(score, /^Scan quality score: \d+ \([a-z]+\)$/);
      passed(`a barcode alone is listed and scored without the words "QR": ${score}`);
      await editor.send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27 });
      await editor.send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27 });
      await scan(editor, 'blank.png');
      await message(editor, 'No QR code or barcode found in blank.png');
      passed('an image without a code says so');
      // A message slides into its place: press its button once it has stopped moving.
      const button = () => editor.find('.notification-toast .monaco-button', 'Copy the engine report as JSON');
      const still = await until('the button of that message to settle', async () => {
        const before = await button();
        await sleep(300);
        const after = await button();
        return before && after && before.x === after.x && before.y === after.y ? after : null;
      });
      await editor.mouse(still);
      await message(editor, 'Copied the engine report as JSON.');
      passed('the message of an image without a code copies its report');
    } else {
      // Written now, after both pictures: the README shows the three good images only.
      writeFileSync(join(workspace, 'broken.png'), 'a text file with the name of an image');
      await until('broken.png in the Explorer', () => editor.find(ROW, 'broken.png'));
      await editor.send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27 });
      await editor.send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27 });
      await scan(editor, 'broken.png');
      await message(editor, 'Could not scan broken.png: it is not a PNG, JPEG, WebP, GIF or BMP image, or the file is damaged.');
      // The panel wraps a long line: its rows make the reason together.
      const reason = await until('the reason in the output', async () => {
        const seen = (await shown()).filter(Boolean);
        const at = seen.lastIndexOf('Could not scan broken.png');
        return at >= 0 && seen.at(-1).endsWith('QRS-001.') ? seen.slice(at + 1).join(' ') : null;
      });
      assert.match(reason, /^Reason: it is not a PNG, [^[\]]+ Error code QRS-001\.$/);
      passed('a file that is not an image gets a reason in sentences and its error code once');
    }
    await editor.close();
    editor = null;
  }
  writeFileSync(join(out, 'editor.json'), `${JSON.stringify(results, null, 2)}\n`);
  console.log(`${results.checks.length} checks passed in VS Code ${version}`);
} catch (error) {
  if (editor) {
    const { data } = await editor.send('Page.captureScreenshot', { format: 'png' }).catch(() => ({ data: '' }));
    if (data) writeFileSync(join(out, 'failure.png'), Buffer.from(data, 'base64'));
    await editor.close().catch(() => {});
  }
  console.error(error);
  process.exitCode = 1;
} finally {
  rmSync(root, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
}
