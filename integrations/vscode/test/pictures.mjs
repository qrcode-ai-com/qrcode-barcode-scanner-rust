// SPDX-License-Identifier: MIT
// The pictures of the README: the packaged VSIX in a real VS Code, on a photo of a parcel and on
// one of a market table.
//
//   node test/pictures.mjs --code VSCODE_BINARY [--vsix FILE] [--out DIR] [--only THEME]
//
// It opens a small project whose labels/ folder holds the photos, and takes in the light and in the
// dark theme:
//   scan-menu-THEME.png   the menu of the parcel in the Explorer, on the extension's command
//   five-codes-THEME.png  the list of the five codes of the market table, over its photo and above
//                         the output channel
// The texts must be those of the photo, or it stops. The output channel ends with the version of the
// engine: the picture shows the lines before it, so that a release does not make it old. DIR is
// out/pictures by default; the files of images/ are these, reduced to 256 colours with pngquant. VSCODE_BINARY is the editor's executable, such as
// VSCode-linux-x64/code or "Visual Studio Code.app/Contents/MacOS/Code".
import assert from 'node:assert/strict';
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, extname, join, resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { installEditor, MENU, openEditor, openMenu, outputLines, PICK, ROW, rows, scan, until } from './editor-window.mjs';

const here = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const manifest = JSON.parse(readFileSync(join(here, 'package.json'), 'utf8'));
const engine = manifest.devDependencies['@qrcode-ai-com/qrcode-barcode-scanner-wasm'];
const option = (name, fallback) => {
  const at = process.argv.indexOf(name);
  return at >= 0 ? process.argv[at + 1] : fallback;
};
const code = resolve(option('--code', ''));
const vsix = resolve(option('--vsix', join(here, 'out', `${manifest.name}-${manifest.version}.vsix`)));
const [scene, table] = ['parcel', 'market'].map((name) => join(here, '..', '..', 'docs', 'assets', 'scenes', `${name}.jpg`));
const out = resolve(option('--out', join(here, 'out', 'pictures')));
const only = option('--only', null);
for (const [name, file] of Object.entries({ '--code': code, '--vsix': vsix, 'the parcel': scene, 'the market table': table })) {
  assert.ok(existsSync(file), `${name}: ${file} is missing`);
}
mkdirSync(out, { recursive: true });

const PHOTO = `winter-lemons${extname(scene)}`;
const TABLE = `market-table${extname(table)}`;
const CODES = [['2400612002405', 'EAN-13'], ['48120612', 'Code 128'], ['CRATE-07', 'Data Matrix'],
  ['PAID 14.50', 'Aztec'], ['https://qrcode-ai.com', 'QR Code']];
const PROJECT = {
  'orders/december.csv': 'reference,item,quantity\nSTOCK-4827,Winter lemons,1\n',
  'src/orders.ts': 'export type Order = { reference: string; item: string; quantity: number };\n',
  'src/print-label.ts': "import type { Order } from './orders';\n\nexport const title = (order: Order) => `${order.item} × ${order.quantity}`;\n",
  'package.json': '{\n  "name": "agrumo-shipping",\n  "private": true\n}\n',
  'README.md': '# Agrumo shipping\n\nLabels and orders of the orchard.\n',
};
// Its other photos: names in the Explorer, never opened here.
const NEIGHBOURS = ['blood-oranges', 'clementines', 'yuzu-box'];
// The menu beside the whole label; then narrow enough for the photo to sit below the list.
const MENU_PAGE = { width: 1280, height: 840 };
const SIZE = { width: 1120, height: 960 };
// The panel, as low as the first seven lines of its answer: the photo keeps the room.
const PANEL = 196;

/** Drag the first edge that runs along most of the window, `vertical` or `horizontal`, to POSITION. */
async function dragEdge(editor, direction, position) {
  const [along, across, length] = direction === 'vertical' ? ['y', 'x', 'height'] : ['x', 'y', 'width'];
  const [from] = await editor.evaluate(`all('.monaco-sash.${direction}:not(.disabled)')
    .filter((e) => e.getBoundingClientRect().${length} > ${MENU_PAGE[length] / 2}).map(box).sort((a, b) => a.${across} - b.${across})`);
  assert.ok(from, `the window has a ${direction} edge`);
  const distance = position - from[across];
  // Beside the grip in its middle, which has actions of its own.
  const at = (moved) => ({ [along]: from[along] + 90, [across]: from[across] + moved });
  const mouse = (type, moved, buttons) => editor.send('Input.dispatchMouseEvent', { type, ...at(moved), button: 'left', buttons, clickCount: 1 });
  await editor.move(at(0));
  await mouse('mousePressed', 0, 1);
  for (let step = 1; step <= 8; step += 1) await mouse('mouseMoved', (distance * step) / 8, 1);
  await mouse('mouseReleased', distance, 0);
}

/** Wait until the status bar has shown no start-up work for a while. */
const settled = (editor) => until('the editor to settle', async () => {
  for (let quiet = 0; quiet < 12; quiet += 1) {
    if (await editor.find('.statusbar-item', 'Activating Extensions')) return false;
    await sleep(300);
  }
  return true;
});

const root = mkdtempSync(join(tmpdir(), 'qrscan-'));
const workspace = join(root, 'agrumo-shipping');
let editor;
try {
  for (const [name, text] of Object.entries(PROJECT)) {
    mkdirSync(dirname(join(workspace, name)), { recursive: true });
    writeFileSync(join(workspace, name), text);
  }
  mkdirSync(join(workspace, 'labels'));
  for (const name of [PHOTO, ...NEIGHBOURS.map((neighbour) => neighbour + extname(scene))]) copyFileSync(scene, join(workspace, 'labels', name));
  copyFileSync(table, join(workspace, 'labels', TABLE));
  const installed = installEditor(code, vsix, root, manifest);
  for (const theme of ['light', 'dark'].filter((name) => !only || name === only)) {
    editor = await openEditor(installed, workspace, {
      root, theme, size: MENU_PAGE, scale: 2,
      settings: { 'workbench.editor.enablePreview': false },
    });
    for (const folder of ['src', 'orders', 'labels']) await editor.click(`the folder ${folder}`, ROW, folder);
    await editor.click(PHOTO, ROW, PHOTO);
    await until('the preview of the photo', () => editor.find('.statusbar-item', 'Whole Image'));
    await dragEdge(editor, 'vertical', 272);
    await settled(editor);
    const item = await openMenu(editor, PHOTO, 9);
    await editor.move(item);
    await settled(editor);
    await editor.screenshot(join(out, `scan-menu-${theme}.png`));
    await editor.press('Escape', 'Escape', 27);
    await until('the menu to close', async () => !(await editor.find('.monaco-menu .action-item', MENU)));
    await editor.resize(SIZE);
    await sleep(1000);
    await editor.click(TABLE, ROW, TABLE);
    await until('the preview of the market table', () => editor.find('.statusbar-item', '1500x1000'));
    await scan(editor, TABLE);
    await until('the list of codes', () => editor.find(PICK, 'CRATE-07'), 120_000);
    assert.deepEqual((await rows(editor)).slice(0, CODES.length).sort(), CODES);
    const lines = await until('the answer in the output', async () => {
      const seen = (await outputLines(editor)).filter(Boolean);
      return seen.some((line) => line.includes(`scanner ${engine}`)) ? seen : null;
    });
    console.log(lines.join('\n'));
    await dragEdge(editor, 'horizontal', SIZE.height - PANEL);
    // Back to the first line: the channel shows its last one.
    await editor.send('Input.dispatchMouseEvent', { type: 'mouseWheel', x: SIZE.width - 300, y: SIZE.height - 80, deltaX: 0, deltaY: -600 });
    await until('the first line of the answer', async () => (await outputLines(editor)).filter(Boolean)[0]?.startsWith('5 codes found'));
    await editor.move({ x: SIZE.width - 200, y: SIZE.height - PANEL - 14 });
    await sleep(800);
    await editor.screenshot(join(out, `five-codes-${theme}.png`));
    console.log(`ok   ${theme}: scan-menu and five-codes, VS Code ${installed.version}, ${installed.identifier}`);
    await editor.close();
    editor = null;
  }
} catch (error) {
  await editor?.screenshot(join(out, 'failure.png')).catch(() => {});
  await editor?.close().catch(() => {});
  console.error(error);
  process.exitCode = 1;
} finally {
  rmSync(root, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
}
