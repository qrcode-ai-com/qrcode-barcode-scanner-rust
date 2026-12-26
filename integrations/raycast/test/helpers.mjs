// SPDX-License-Identifier: MIT
// Bundles the extension source against the stand-ins of `@raycast/api` and `@raycast/utils`, and finds the qrscan the
// live tests run.
import { execFileSync } from 'node:child_process';
import { existsSync, mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { crc32, deflateSync } from 'node:zlib';
import { build } from 'esbuild';

export const HERE = resolve(dirname(fileURLToPath(import.meta.url)), '..');
export const QR = 'https://qrc-ai.com/76xMa';
export const CODE128 = 'STOCK-4827';

/** The mixed fixture: a QR code and a Code 128 barcode in one picture. */
export function mixedFixture() {
  for (const path of [join(HERE, 'test/fixtures/mixed-code128-qr.png'), join(HERE, '../../fixtures/symbology/mixed-code128-qr.png')]) {
    if (existsSync(path)) return path;
  }
  throw new Error('the mixed fixture is missing');
}

/** A new white PNG of 64 by 64 pixels, blank.png: an image with no code. */
export function blankImage() {
  const chunk = (type, data) => {
    const body = Buffer.concat([Buffer.from(type, 'latin1'), data]);
    const length = Buffer.alloc(4);
    length.writeUInt32BE(data.length);
    const crc = Buffer.alloc(4);
    crc.writeUInt32BE(crc32(body));
    return Buffer.concat([length, body, crc]);
  };
  const header = Buffer.alloc(13);
  header.writeUInt32BE(64, 0);
  header.writeUInt32BE(64, 4);
  header.set([8, 0, 0, 0, 0], 8); // 8-bit grey, no interlace
  const row = Buffer.concat([Buffer.from([0]), Buffer.alloc(64, 255)]);
  const pixels = deflateSync(Buffer.concat(Array(64).fill(row)));
  const file = join(mkdtempSync(join(tmpdir(), 'qrscan-raycast-')), 'blank.png');
  writeFileSync(file, Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk('IHDR', header), chunk('IDAT', pixels), chunk('IEND', Buffer.alloc(0)),
  ]));
  return file;
}

/**
 * The published qrscan for the live tests: the path in QRSCAN. Without it the live tests are
 * skipped, unless QRSCAN_RAYCAST_LIVE=required, as in CI.
 */
export function liveQrscan() {
  const path = process.env.QRSCAN;
  if (path && existsSync(path)) return { path, version: qrscanVersion(path), skip: false };
  if (process.env.QRSCAN_RAYCAST_LIVE === 'required') throw new Error('QRSCAN must name an installed qrscan');
  return { path: null, version: null, skip: 'set QRSCAN to an installed qrscan to run the live scans' };
}

/** The version `qrscan --version` prints: the one each of its reports must name. */
export function qrscanVersion(path) {
  const printed = execFileSync(path, ['--version'], { encoding: 'utf8' }).trim();
  const version = /^qrscan (\d+\.\d+\.\d+)$/.exec(printed)?.[1];
  if (!version) throw new Error(`${path} --version printed ${JSON.stringify(printed)}`);
  return version;
}

/** One source file of the extension, bundled with React and the stand-ins of Raycast's packages. */
export async function bundleSource(entry) {
  const result = await build({
    entryPoints: [join(HERE, entry)],
    bundle: true,
    format: 'esm',
    platform: 'node',
    target: 'node22',
    jsx: 'automatic',
    write: false,
    // The stand-ins stay outside the bundle, so the test and the extension share their state.
    plugins: [{
      name: 'raycast-mock',
      setup(context) {
        context.onResolve({ filter: /^@raycast\/api$/ }, () => ({ path: pathToFileURL(join(HERE, 'test/raycast-mock.mjs')).href, external: true }));
        context.onResolve({ filter: /^@raycast\/utils$/ }, () => ({ path: pathToFileURL(join(HERE, 'test/utils-mock.mjs')).href, external: true }));
      },
    }],
    logLevel: 'silent',
  });
  const folder = mkdtempSync(join(tmpdir(), 'qrscan-raycast-'));
  const file = join(folder, 'bundle.mjs');
  writeFileSync(file, result.outputFiles[0].text);
  return import(pathToFileURL(file).href);
}

/** Every element of a React element tree, depth first. */
export function elements(node) {
  if (node === null || node === undefined || typeof node !== 'object') return [];
  if (Array.isArray(node)) return node.flatMap(elements);
  const children = node.props ? Object.entries(node.props).filter(([key]) => key === 'children' || key === 'actions').map(([, value]) => value) : [];
  return [node, ...children.flatMap(elements)];
}

/** The elements of TREE whose component is named NAME. */
export function named(tree, name) {
  return elements(tree).filter((element) => element.type?.displayName === name);
}
