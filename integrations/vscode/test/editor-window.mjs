// SPDX-License-Identifier: MIT
// A real VS Code with the packaged VSIX, driven with the mouse and the keyboard through the
// DevTools protocol. editor.mjs checks the extension with it; pictures.mjs takes the pictures of
// the README with it. No dependency: Node.js 22 has the WebSocket client the protocol needs.
import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:net';
import { basename, dirname, join, resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

export const MENU = 'Scan QR codes and barcodes';
export const ROW = '.explorer-folders-view .monaco-list-row';
export const PICK = '.quick-input-widget .monaco-list-row';

const freePort = () => new Promise((done, fail) => {
  const server = createServer();
  server.once('error', fail);
  server.listen(0, '127.0.0.1', () => {
    const { port } = server.address();
    server.close(() => done(port));
  });
});

/** Repeat `probe` until it returns something, or fail with what was expected. */
export async function until(what, probe, timeout = 60_000) {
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

/**
 * Install VSIX in the editor CODE, with everything it writes under ROOT, and give its version, the
 * folder of its extensions and its light and dark default themes. CODE is the editor's executable:
 * VSCode-linux-x64/code, or Visual Studio Code.app/Contents/MacOS/Code. PACKS are the VSIX files of
 * language packs to install too.
 */
export function installEditor(code, vsix, root, manifest, packs = []) {
  const extensions = join(root, 'extensions');
  // The editor's own command line installs the VSIX, as a user or a provisioning script would.
  const resources = process.platform === 'darwin' ? resolve(dirname(code), '..', 'Resources', 'app') : null;
  const cli = resources ? join(resources, 'bin', 'code') : join(dirname(code), 'bin', basename(code));
  const listed = (args) => execFileSync(cli, [...args, '--extensions-dir', extensions, '--user-data-dir', join(root, 'cli')], {
    encoding: 'utf8', env: { ...process.env, DONT_PROMPT_WSL_INSTALL: '1' },
  });
  for (const file of [vsix, ...packs]) listed(['--install-extension', file]);
  const identifier = `${manifest.publisher}.${manifest.name}@${manifest.version}`;
  assert.ok(listed(['--list-extensions', '--show-versions']).split(/\r?\n/).includes(identifier), `${identifier} is installed`);
  const version = listed(['--version']).split(/\r?\n/)[0];
  return { code, extensions, identifier, version, themes: defaultThemes(resources ?? join(dirname(code), 'resources', 'app')) };
}

/** The light and dark themes a new profile of this editor would start with: their names changed twice. */
function defaultThemes(resources) {
  const file = join(resources, 'extensions', 'theme-defaults', 'package.json');
  const known = existsSync(file)
    ? JSON.parse(readFileSync(file, 'utf8')).contributes.themes.map((theme) => theme.id ?? theme.label) : [];
  const first = (names) => names.find((name) => known.includes(name)) ?? names.at(-1);
  return {
    light: first(['Light 2026', 'Light Modern', 'Default Light Modern', 'Default Light+']),
    dark: first(['Dark 2026', 'Dark Modern', 'Default Dark Modern', 'Default Dark+']),
  };
}

/**
 * Open WORKSPACE in a new profile of the installed EDITOR. `size` is the page the editor draws and
 * `scale` its device scale; without them, the page is the window's. `locale` is the display
 * language, whose language pack is installed: a new profile speaks it from its second start.
 */
export async function openEditor(editor, workspace, { root, theme, settings = {}, size, scale = 1, locale = null }) {
  const profile = join(root, `profile-${locale ?? theme}`);
  mkdirSync(join(profile, 'User'), { recursive: true });
  // Menus drawn by the page instead of the system, no welcome page, no assistant, no network use.
  writeFileSync(join(profile, 'User', 'settings.json'), JSON.stringify({
    'window.titleBarStyle': 'custom', 'window.menuStyle': 'custom', 'window.commandCenter': false,
    'workbench.colorTheme': editor.themes[theme], 'window.autoDetectColorScheme': false,
    'workbench.startupEditor': 'none', 'workbench.tips.enabled': false,
    'workbench.secondarySideBar.defaultVisibility': 'hidden', 'workbench.layoutControl.enabled': false,
    'chat.disableAIFeatures': true, 'chat.commandCenter.enabled': false,
    'telemetry.telemetryLevel': 'off', 'update.mode': 'none', 'extensions.autoCheckUpdates': false,
    'extensions.autoUpdate': false, 'extensions.ignoreRecommendations': true,
    'workbench.enableExperiments': false, 'security.workspace.trust.enabled': false, 'git.enabled': false,
    ...settings,
  }, null, 2));
  const port = await freePort();
  const args = [
    workspace, '--user-data-dir', profile, '--extensions-dir', editor.extensions, `--remote-debugging-port=${port}`,
    '--no-sandbox', '--disable-gpu', '--skip-welcome', '--skip-release-notes', '--disable-workspace-trust',
    '--disable-telemetry', '--disable-updates', '--password-store=basic', '--window-size=1280,800',
    ...(locale ? [`--locale=${locale}`] : []),
    // A window behind another one keeps drawing.
    '--disable-backgrounding-occluded-windows', '--disable-renderer-backgrounding', '--disable-background-timer-throttling',
  ];
  // On macOS, `open -g` leaves the keyboard with the application in use.
  const child = process.platform === 'darwin'
    ? spawn('open', ['-g', '-n', '-W', '-a', resolve(dirname(editor.code), '..', '..'), '--args', ...args], { stdio: 'ignore' })
    : spawn(editor.code, args, { stdio: 'ignore', env: { ...process.env, ELECTRON_RUN_AS_NODE: undefined } });
  const target = await until('the editor window', async () => {
    const pages = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
    return pages.find((page) => page.type === 'page' && /workbench/.test(page.url));
  }, 180_000);
  const { send, socket } = await connect(target.webSocketDebuggerUrl);
  const resize = (page) => send('Emulation.setDeviceMetricsOverride', { ...page, deviceScaleFactor: scale, mobile: false });
  if (size) await resize(size);
  await send('Emulation.setFocusEmulationEnabled', { enabled: true });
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
  const move = ({ x, y }) => send('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y });
  const mouse = async ({ x, y }, button = 'left') => {
    await move({ x, y });
    for (const type of ['mousePressed', 'mouseReleased']) {
      await send('Input.dispatchMouseEvent', { type, x, y, button, clickCount: 1 });
      await sleep(60);
    }
  };
  const press = async (key, code, windowsVirtualKeyCode) => {
    for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', { type, key, code, windowsVirtualKeyCode });
  };
  const find = (selector, wanted) => evaluate(
    `all(${JSON.stringify(selector)}).filter((e) => text(e).includes(${JSON.stringify(wanted)}) || (e.getAttribute('aria-label') ?? '').includes(${JSON.stringify(wanted)})).map(box).find(Boolean) ?? null`);
  return {
    send, evaluate, move, mouse, press, find, resize,
    click: async (what, selector, wanted, button) => mouse(await until(what, () => find(selector, wanted)), button),
    async screenshot(file) {
      const { data } = await send('Page.captureScreenshot', { format: 'png' });
      writeFileSync(file, Buffer.from(data, 'base64'));
    },
    async close() {
      const gone = new Promise((done) => child.once('exit', done));
      try {
        const { webSocketDebuggerUrl } = await (await fetch(`http://127.0.0.1:${port}/json/version`)).json();
        const browser = await connect(webSocketDebuggerUrl);
        await Promise.race([browser.send('Browser.close'), sleep(5_000)]);
        browser.socket.close();
      } catch {
        child.kill();
      }
      socket.close();
      await Promise.race([gone, sleep(20_000).then(() => child.kill('SIGKILL'))]);
    },
  };
}

/** One DevTools connection: `send` a method and wait for its result. */
async function connect(address) {
  const socket = new WebSocket(address);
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
  return { send, socket };
}

/** Right-click NAME in the Explorer, LOWER pixels below the middle of its row, and wait for the extension's MENU item. */
export async function openMenu(editor, name, lower = 0, menu = MENU) {
  const { x, y } = await until(`${name} in the Explorer`, () => editor.find(ROW, name));
  await editor.mouse({ x, y: y + lower }, 'right');
  return until(`the menu item ${menu}`, () => editor.find('.monaco-menu .action-item', menu));
}

/** Right-click NAME in the Explorer and choose the extension's menu item. */
export async function scan(editor, name, menu = MENU) {
  // The editor ignores a press that comes too soon after its menu opened, and the menu stays open:
  // press again until it is gone.
  await openMenu(editor, name, 0, menu);
  await until(`the menu to close on ${menu}`, async () => {
    const place = await editor.find('.monaco-menu .action-item', menu);
    if (!place) return true;
    await sleep(300);
    await editor.mouse(place);
    await sleep(300);
    return !(await editor.find('.monaco-menu .action-item', menu));
  });
}

/** Rows of the open list: [text, format]. */
export const rows = (editor) => editor.evaluate(`all(${JSON.stringify(PICK)}).map((row) => [
  ...row.querySelectorAll('.label-name, .label-description')].map(text).slice(0, 2)).filter((row) => row[0])`);

/** The lines of the output channel, from the top, as the panel shows them. */
export const outputLines = (editor) => editor.evaluate("all('.output-view .view-line, .panel .view-line, .part.panel .view-line').map((line) => [line.getBoundingClientRect().top, text(line)]).sort((a, b) => a[0] - b[0]).map((line) => line[1])");
