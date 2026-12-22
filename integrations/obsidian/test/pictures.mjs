// SPDX-License-Identifier: MIT
// The pictures of the README, in a running Obsidian: a note about a concert holds the photo of its
// poster, the command "Scan an image in this note" reads the poster's QR code, and the link goes
// into the note.
//
//   node test/pictures.mjs --app OBSIDIAN_BINARY --plugin DIR [--scenes DIR] [--out DIR] [--only dark|light]
//
// OBSIDIAN_BINARY is the application's executable, such as
// /Applications/Obsidian.app/Contents/MacOS/Obsidian, and DIR the folder with main.js,
// manifest.json and styles.css: the files of a plugin release, or this folder after a build.
// Obsidian starts with a new vault and a new profile in a temporary folder, so it neither reads nor
// changes the vaults and the settings of the person who runs this, and both are deleted at the end.
// It writes THEME-1.png to THEME-4.png and, with gifski and gifsicle, scan-in-a-note-THEME.gif into
// the output folder (out/pictures by default). It fails unless the window lists exactly the codes
// that scenes.json gives for the photo, and the note then holds them. The scenes are in
// docs/assets/scenes of the engine repository; from another place, name their folder.
import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:net';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright-core';

const here = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const option = (name, fallback) => {
  const at = process.argv.indexOf(name);
  return at >= 0 ? process.argv[at + 1] : fallback;
};
const app = resolve(option('--app', ''));
const plugin = resolve(option('--plugin', here));
const scenes = resolve(option('--scenes', join(here, '..', '..', 'docs', 'assets', 'scenes')));
const out = resolve(option('--out', join(here, 'out', 'pictures')));
const only = option('--only');
assert.ok(existsSync(app) && app !== process.cwd(), `--app must name the Obsidian executable, not ${app}`);
assert.ok(existsSync(join(plugin, 'main.js')), `${plugin} has no main.js: name the folder of a release with --plugin`);
mkdirSync(out, { recursive: true });

const SIZE = { width: 1200, height: 800 };
const ID = JSON.parse(readFileSync(join(plugin, 'manifest.json'), 'utf8')).id;
const COMMAND = 'Scan an image in this note';
const NOTE = 'Ondaluna at the harbour';
const PHOTO = 'ondaluna-poster.jpg';
const scene = JSON.parse(readFileSync(join(scenes, 'scenes.json'), 'utf8')).scenes.find(({ name }) => name === 'concert');
const NOTES = {
  [`Concerts/${NOTE}.md`]: `Saturday 14 August, Pier 4. Doors at 19:00, music at 20:30.

![[${PHOTO}|600]]

## From the poster

- [ ] Book four seats, side by side
`,
  'Concerts/Summer nights.md': `- [[${NOTE}]]\n`,
  'Kitchen/Green soup.md': 'Peas, lettuce, limes, basil.\n',
  'Kitchen/Market list.md': '- [ ] Basil\n- [ ] Limes\n',
  'Trips/Ferry times.md': 'The last boat back leaves at 23:40.\n',
  'Welcome.md': 'Notes for the summer.\n',
};

const freePort = () => new Promise((done, fail) => {
  const server = createServer();
  server.once('error', fail);
  server.listen(0, '127.0.0.1', () => {
    const { port } = server.address();
    server.close(() => done(port));
  });
});

async function take(theme, root) {
  const vault = join(root, 'Notebook');
  const profile = join(root, 'profile');
  const settings = join(vault, '.obsidian');
  const installed = join(settings, 'plugins', ID);
  for (const folder of ['Attachments', 'Concerts', 'Kitchen', 'Trips']) mkdirSync(join(vault, folder), { recursive: true });
  mkdirSync(installed, { recursive: true });
  mkdirSync(profile);
  for (const [name, text] of Object.entries(NOTES)) writeFileSync(join(vault, name), text);
  copyFileSync(join(scenes, scene.image.file), join(vault, 'Attachments', PHOTO));
  for (const name of ['main.js', 'manifest.json', 'styles.css']) copyFileSync(join(plugin, name), join(installed, name));
  writeFileSync(join(settings, 'community-plugins.json'), JSON.stringify([ID]));
  writeFileSync(join(settings, 'appearance.json'), JSON.stringify({ theme: theme === 'dark' ? 'obsidian' : 'moonstone' }));
  // The core plugins a new vault turns on, without Sync, which shows an alert when it has no account.
  writeFileSync(join(settings, 'core-plugins.json'), JSON.stringify(Object.fromEntries([
    'file-explorer', 'global-search', 'switcher', 'graph', 'backlink', 'canvas', 'outgoing-link', 'tag-pane', 'page-preview',
    'daily-notes', 'templates', 'note-composer', 'command-palette', 'editor-status', 'bookmarks', 'outline', 'word-count',
    'file-recovery', 'bases',
  ].map((name) => [name, true]).concat([['sync', false], ['publish', false]]))));
  writeFileSync(join(settings, 'app.json'), JSON.stringify({ attachmentFolderPath: 'Attachments' }));
  writeFileSync(join(profile, 'obsidian.json'), JSON.stringify({
    vaults: { a1b2c3d4e5f60718: { path: vault, ts: Date.now(), open: true } }, updateDisabled: true,
  }));

  const port = await freePort();
  const args = [`--user-data-dir=${profile}`, `--remote-debugging-port=${port}`,
    '--disable-backgrounding-occluded-windows', '--disable-renderer-backgrounding', '--disable-background-timer-throttling'];
  // On macOS, `open -g` leaves the keyboard with the application in use.
  const child = process.platform === 'darwin'
    ? spawn('open', ['-g', '-n', '-W', '-a', resolve(dirname(app), '..', '..'), '--args', ...args], { stdio: 'ignore' })
    : spawn(app, ['--no-sandbox', ...args], { stdio: 'ignore' });
  const gone = new Promise((done) => child.once('exit', done));
  let browser;
  let session;
  try {
    for (const end = Date.now() + 90_000; !browser;) {
      browser = await chromium.connectOverCDP(`http://127.0.0.1:${port}`).catch(() => null);
      if (!browser && Date.now() > end) throw new Error('Obsidian did not open its debugging port');
      if (!browser) await sleep(500);
    }
    const [context] = browser.contexts();
    const page = context.pages().find((open) => open.url().startsWith('app://')) ?? await context.waitForEvent('page');
    page.setDefaultTimeout(60_000);
    session = await context.newCDPSession(page);
    await session.send('Emulation.setDeviceMetricsOverride', { ...SIZE, deviceScaleFactor: 2, mobile: false });
    await session.send('Emulation.setFocusEmulationEnabled', { enabled: true });
    let step = 0;
    const picture = async () => {
      // Let the notices go and the caret and the transitions rest.
      await page.locator('.notice').first().waitFor({ state: 'detached' });
      await page.mouse.move(SIZE.width - 4, SIZE.height / 2);
      await sleep(700);
      const { data } = await session.send('Page.captureScreenshot', { format: 'png' });
      writeFileSync(join(out, `${theme}-${step += 1}.png`), Buffer.from(data, 'base64'));
    };

    // A new vault with a community plugin asks for trust once, then shows its settings: in a window
    // of their own since Obsidian 1.15, and every later dialog would open there.
    await page.getByRole('button', { name: 'Trust author and enable plugins' }).click();
    await sleep(2500);
    for (const other of context.pages()) if (other !== page) await other.close();
    if (await page.locator('.modal.mod-settings').count()) await page.keyboard.press('Escape');
    await page.locator('.modal').first().waitFor({ state: 'detached' });
    await page.waitForFunction(() => globalThis.activeWindow === globalThis);

    await page.locator('.nav-folder-title', { hasText: 'Attachments' }).click();
    await page.locator('.nav-folder-title', { hasText: 'Concerts' }).click();
    await page.locator('.nav-file-title', { hasText: NOTE }).click();
    await page.locator('.cm-content .image-embed img').first().waitFor();
    // The caret goes to the end of the note, as a click below the text puts it.
    await page.locator('.cm-line').last().click();
    await page.keyboard.press(process.platform === 'darwin' ? 'Meta+ArrowDown' : 'Control+End');
    await picture();

    await page.keyboard.press(process.platform === 'darwin' ? 'Meta+p' : 'Control+p');
    await page.locator('.prompt-input').pressSequentially('scan', { delay: 40 });
    await page.locator('.suggestion-item.is-selected', { hasText: COMMAND }).waitFor();
    await picture();

    await page.keyboard.press('Enter');
    const codes = page.locator('.qrcode-barcode-scanner-codes li');
    await codes.first().waitFor();
    const listed = await codes.evaluateAll((items) => items.map((item) => [...item.children].map((part) => part.textContent)));
    assert.deepEqual(listed, scene.codes.map(({ format, text }) => [format, text]), 'the window lists the codes of the photo');
    await picture();

    await page.getByRole('button', { name: `Insert into ${NOTE}` }).click();
    await page.locator('.modal').first().waitFor({ state: 'detached' });
    await picture();
    for (const end = Date.now() + 10_000; ;) {
      const written = readFileSync(join(vault, `Concerts/${NOTE}.md`), 'utf8');
      if (scene.codes.every(({ format, text }) => written.includes(`- ${format}: \`${text}\``))) break;
      assert.ok(Date.now() < end, `the note holds the codes: ${written}`);
      await sleep(300);
    }
    console.log(`ok   ${theme}: ${listed.map((row) => row.join(' ')).join(' · ')}, read and written into the note`);
  } catch (error) {
    if (session) {
      const { data } = await session.send('Page.captureScreenshot', { format: 'png' });
      writeFileSync(join(out, `${theme}-failure.png`), Buffer.from(data, 'base64'));
    }
    throw error;
  } finally {
    if (browser) {
      const whole = await browser.newBrowserCDPSession();
      await Promise.race([whole.send('Browser.close').catch(() => {}), sleep(5_000)]);
    }
    await Promise.race([gone, sleep(15_000).then(() => child.kill('SIGKILL'))]);
  }
}

/** One GIF of the four steps. Each frame is encoded alone: together, the encoder leaves traces of the frame before. */
function animate(theme, root) {
  const frames = [160, 220, 280, 360].map((delay, index) => {
    const frame = join(root, `${index}.gif`);
    const png = join(out, `${theme}-${index + 1}.png`);
    execFileSync('gifski', ['--quiet', '--fps', '1', '--width', '1600', '--quality', '92', '--output', frame, png, png]);
    execFileSync('gifsicle', ['--no-warnings', frame, '#0', '--output', frame]);
    return [`--delay=${delay}`, frame];
  });
  const file = join(out, `scan-in-a-note-${theme}.gif`);
  execFileSync('gifsicle', ['--no-warnings', '--optimize=3', '--loopcount=0', ...frames.flat(), '--output', file]);
  console.log(`ok   ${file}`);
}

for (const theme of only ? [only] : ['dark', 'light']) {
  const root = mkdtempSync(join(tmpdir(), 'qrscan-'));
  try {
    await take(theme, root);
    animate(theme, root);
  } finally {
    rmSync(root, { recursive: true, force: true, maxRetries: 5, retryDelay: 500 });
  }
}
