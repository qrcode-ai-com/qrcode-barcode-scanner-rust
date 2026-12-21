// The pictures and the live preview of the plugin's page in the WordPress Plugin Directory: the
// files of its SVN `assets/` folder.
//
//   node scripts/directory-assets.mjs [--screenshots DIR]
//
// Checks the committed files of directory-assets/: the exact names, the icons (the QR Code AI
// palm, pinned by hash), the banners and the screenshots with their sizes, and the blueprint of
// the Live Preview button. --screenshots first copies the pictures that
// `node test/playground.mjs --screenshots DIR` took. scripts/artwork.mjs draws the banners.
import { createHash } from 'node:crypto';
import { copyFileSync, readdirSync, readFileSync, realpathSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = resolve(dirname(fileURLToPath(import.meta.url)), '..');
export const ASSETS = join(HERE, 'directory-assets');
export const BLUEPRINT = 'blueprints/blueprint.json';
export const SCREENSHOTS = ['screenshot-1.png', 'screenshot-2.png', 'screenshot-3.png'];
const ICONS = {
  'icon-128x128.png': 'a222ee9b0cd833224e70f590d9f1a17818031876c32380881d77964e492a05e8',
  'icon-256x256.png': '9731000a9cc22c128fc3e92158a0687b911669293a270749f41350c855ca6102',
};
const BANNERS = ['banner-772x250.png', 'banner-1544x500.png'];
// The directory's size limits: 1 MB for an icon, 4 MB for a banner, 10 MB for a screenshot.
const MB = 1024 * 1024;
const LIMITS = [[/^icon-/, MB], [/^banner-/, 4 * MB], [/^screenshot-/, 10 * MB]];

/** The width and height of a PNG; throws when the bytes are not one. */
export function pngSize(bytes) {
  if (!bytes.subarray(0, 8).equals(Buffer.from('89504e470d0a1a0a', 'hex'))) throw new Error('not a PNG');
  return [bytes.readUInt32BE(16), bytes.readUInt32BE(20)];
}

/** The problems of a directory assets folder, as sentences; an empty list when it is ready. */
export function assetProblems(directory = ASSETS) {
  const problems = [];
  const expected = [...Object.keys(ICONS), ...BANNERS, ...SCREENSHOTS, 'blueprints', BLUEPRINT].sort();
  const names = readdirSync(directory, { recursive: true }).filter((name) => !name.endsWith('.DS_Store')).sort();
  if (names.join() !== expected.join()) {
    return [`the files are ${names.join(', ')}; expected exactly ${expected.join(', ')}`];
  }
  for (const name of expected.filter((file) => file.endsWith('.png'))) {
    const bytes = readFileSync(join(directory, name));
    const limit = LIMITS.find(([pattern]) => pattern.test(name))[1];
    if (bytes.length > limit) problems.push(`${name} is ${bytes.length} bytes, over ${limit}`);
    const [width, height] = pngSize(bytes);
    const named = /-(\d+)x(\d+)\.png$/.exec(name);
    if (named && `${width}x${height}` !== `${named[1]}x${named[2]}`) problems.push(`${name} is ${width}x${height}`);
    if (ICONS[name] && createHash('sha256').update(bytes).digest('hex') !== ICONS[name]) {
      problems.push(`${name} is not the QR Code AI palm`);
    }
  }
  return problems;
}

const entry = process.argv[1] ? realpathSync(process.argv[1]) : null;
if (entry === realpathSync(fileURLToPath(import.meta.url))) {
  const index = process.argv.indexOf('--screenshots');
  if (index >= 0) {
    if (!process.argv[index + 1]) throw new Error('--screenshots needs a directory');
    for (const name of SCREENSHOTS) copyFileSync(join(process.argv[index + 1], name), join(ASSETS, name));
  }
  const problems = assetProblems();
  for (const text of problems) console.error(`problem: ${text}`);
  if (problems.length > 0) process.exit(1);
  console.log('directory-assets/ is ready');
}
