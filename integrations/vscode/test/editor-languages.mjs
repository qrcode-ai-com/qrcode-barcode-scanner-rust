// SPDX-License-Identifier: MIT
// The packaged VSIX in a real VS Code in other display languages: the menu item, the list, the
// message after a copy, the output and the settings, each in the language of the editor.
//
//   node test/editor-languages.mjs --code VSCODE_BINARY --pack fr=PACK.vsix [--pack ja=PACK.vsix]
//     [--vsix FILE] [--out DIR]
//
// PACK.vsix is Microsoft's language pack for that language, such as MS-CEINTL.vscode-language-pack-fr
// from Open VSX, for this VS Code or an older one. It writes a screenshot of the list and one of the
// settings of each language into DIR (out/editor by default). Exits 1 on the first failed check.
import assert from 'node:assert/strict';
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { parseArgs } from 'node:util';
import { installEditor, openEditor, outputLines, PICK, ROW, rows, scan, until } from './editor-window.mjs';

const here = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const manifest = JSON.parse(readFileSync(join(here, 'package.json'), 'utf8'));
const { values } = parseArgs({ options: {
  code: { type: 'string', default: '' }, pack: { type: 'string', multiple: true, default: [] },
  vsix: { type: 'string', default: join(here, 'out', `${manifest.name}-${manifest.version}.vsix`) },
  out: { type: 'string', default: join(here, 'out', 'editor') },
} });
const packs = values.pack.map((pack) => pack.split('='));
for (const file of [values.code, values.vsix, ...packs.map(([, file]) => file)]) assert.ok(existsSync(file), `${file} is missing`);
assert.ok(packs.length > 0, 'give at least one --pack LANGUAGE=FILE');
mkdirSync(values.out, { recursive: true });

// A short name: the editor opens a socket in its profile, whose path macOS limits to 103 characters.
const root = mkdtempSync(join(tmpdir(), 'qrscan-'));
const workspace = join(root, 'labels');
mkdirSync(workspace);
copyFileSync(resolve(here, '..', '..', 'fixtures', 'symbology', 'mixed-code128-qr.png'), join(workspace, 'mixed-code128-qr.png'));
const NAME = 'mixed-code128-qr.png';
const fill = (text, ...args) => text.replace(/\{(\d+)\}/g, (_, index) => args[index]);
const plain = (text) => text.replace(/\u00a0/g, ' ');

let editor;
try {
  const installed = installEditor(resolve(values.code), resolve(values.vsix), root, manifest, packs.map(([, file]) => resolve(file)));
  console.log(`ok   VS Code ${installed.version} installs ${installed.identifier} and ${packs.length} language packs`);
  for (const [locale] of packs) {
    const nls = JSON.parse(readFileSync(join(here, `package.nls.${locale}.json`), 'utf8'));
    const texts = JSON.parse(readFileSync(join(here, 'l10n', `bundle.l10n.${locale}.json`), 'utf8'));
    const say = (key, ...args) => plain(fill(texts[key], ...args));
    // The first start of a profile writes the list of its language packs, which the next one reads.
    const listed = join(root, `profile-${locale}`, 'languagepacks.json');
    editor = await openEditor(installed, workspace, { root, theme: 'light', locale });
    await until('the list of the language packs', () => existsSync(listed) && readFileSync(listed, 'utf8').includes(`"${locale}"`));
    await editor.close();
    editor = await openEditor(installed, workspace, { root, theme: 'light', locale });
    await until('the test image in the Explorer', () => editor.find(ROW, NAME));
    assert.equal(await editor.evaluate('document.documentElement.lang'), locale, 'the editor is in this language');
    await editor.click(`${NAME} in the Explorer`, ROW, NAME);
    await sleep(1500);
    await scan(editor, NAME, nls['command.scan.title']);
    await until('the list of codes', () => editor.find(PICK, 'STOCK-4827'));
    assert.deepEqual((await rows(editor)).slice(0, 2).sort(), [['STOCK-4827', 'Code 128'], ['https://qrc-ai.com/76xMa', 'QR Code']]);
    for (const key of ['Copy the engine report as JSON', 'Show the scan output', 'Select to copy the text.']) {
      assert.ok(await editor.find(PICK, say(key)), `the list says "${say(key)}"`);
    }
    const title = say('{0} codes found in {1}', 2, NAME);
    await until(`the title "${title}"`, () => editor.find('.quick-input-widget', title));
    const lines = await until('the answer in the output', async () => {
      const seen = (await outputLines(editor)).filter(Boolean);
      return seen[0] === title && seen.length === 5 ? seen : null;
    });
    assert.ok(lines[4].startsWith(say('Profile {0} · {1} · scanner {2}', 'full', say('budget profile default'), '')), lines.join('\n'));
    await sleep(500);
    await editor.screenshot(join(values.out, `editor-${locale}.png`));
    console.log(`ok   ${locale}: the menu item, the list and the output are in this language`);
    await editor.click('the Code 128 row', PICK, 'STOCK-4827');
    await until('the message after the copy', () => editor.find('.notification-toast', say('Copied the {0} text.', 'Code 128')));
    console.log(`ok   ${locale}: the message after a copy is in this language`);
    // The settings editor, on the settings of the extension.
    const modifier = process.platform === 'darwin' ? 4 : 2;
    for (const type of ['keyDown', 'keyUp']) {
      await editor.send('Input.dispatchKeyEvent', { type, key: ',', code: 'Comma', windowsVirtualKeyCode: 188, modifiers: modifier });
    }
    await until('the settings', () => editor.evaluate("all('.settings-editor .suggest-input-container').map(box).find(Boolean) ?? null"));
    await editor.mouse(await editor.evaluate("all('.settings-editor .suggest-input-container').map(box).find(Boolean)"));
    await editor.send('Input.insertText', { text: 'qrcodeBarcodeScanner' });
    await until('the settings of the extension', () => editor.find('.settings-editor .setting-item-description', plain(nls['setting.profile.description'])));
    await until('the settings group', () => editor.find('.settings-editor', plain(nls.displayName)));
    await sleep(500);
    await editor.screenshot(join(values.out, `settings-${locale}.png`));
    console.log(`ok   ${locale}: the settings are in this language`);
    await editor.close();
    editor = null;
  }
} catch (error) {
  if (editor) {
    await editor.screenshot(join(values.out, 'failure.png')).catch(() => {});
    await editor.close().catch(() => {});
  }
  console.error(error);
  process.exitCode = 1;
} finally {
  rmSync(root, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
}
