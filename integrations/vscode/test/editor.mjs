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
// (out/editor by default); pictures.mjs takes the pictures of the README. VSCODE_BINARY is the
// editor's executable, such as VSCode-linux-x64/code or, on macOS,
// "Visual Studio Code.app/Contents/MacOS/Code"; on Linux without a display, run it under xvfb-run.
// Exits 1 on the first failed check. No dependency: Node.js 22 has the WebSocket client the
// protocol needs.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { installEditor, openEditor, outputLines, PICK, ROW, rows, scan, until } from './editor-window.mjs';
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

const root = mkdtempSync(join(tmpdir(), 'qrscan-editor-'));
const workspace = join(root, 'labels');
mkdirSync(workspace);
for (const name of ['mixed-code128-qr.png', 'code128-stock-4827.png']) {
  copyFileSync(join(repository, 'fixtures', 'symbology', name), join(workspace, name));
}
writeFileSync(join(workspace, 'blank.png'), whitePng(repository));

const installed = installEditor(code, vsix, root, manifest);
const { version, identifier } = installed;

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
    editor = await openEditor(installed, workspace, { root, theme });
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
    await editor.move(pane);
    const shown = () => outputLines(editor);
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
    await editor.screenshot(join(out, `editor-${theme}.png`));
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
      await editor.press('Escape', 'Escape', 27);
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
      writeFileSync(join(workspace, 'broken.png'), 'a text file with the name of an image');
      await until('broken.png in the Explorer', () => editor.find(ROW, 'broken.png'));
      await editor.press('Escape', 'Escape', 27);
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
    await editor.screenshot(join(out, 'failure.png')).catch(() => {});
    await editor.close().catch(() => {});
  }
  console.error(error);
  process.exitCode = 1;
} finally {
  rmSync(root, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
}
