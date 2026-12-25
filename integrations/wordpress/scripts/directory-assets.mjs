// The pictures and the live preview of the plugin's page in the WordPress Plugin Directory: the
// files of its SVN `assets/` folder.
//
//   node scripts/directory-assets.mjs [--screenshots DIR] [--read]
//
// Checks the committed files of directory-assets/: the exact names, the icons (the QR Code AI
// palm, pinned by hash), the banners and the screenshots with their sizes, and the blueprint of
// the Live Preview button. The directory shows screenshot-1-fr.png in place of screenshot-1.png to
// a reader in French: the pictures of a language of scripts/sites.json come all together, two
// banners and three screenshots, or not at all. --screenshots first takes the pictures of DIR, as
// scripts/screenshots.mjs and scripts/artwork.mjs write them, makes them lighter with pngquant and
// reads their codes. --read reads the codes of every localized picture that is committed.
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { copyFileSync, existsSync, readdirSync, readFileSync, realpathSync } from 'node:fs';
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
/** The pictures of each other language, by the ending the directory looks for: `fr`, `pt_BR`. */
export const TRANSLATED = new Map(Object.values(JSON.parse(readFileSync(join(HERE, 'scripts', 'sites.json'), 'utf8')))
  .filter(({ suffix }) => suffix)
  .map(({ suffix }) => [suffix, [...BANNERS, ...SCREENSHOTS].map((name) => name.replace('.png', `-${suffix}.png`))]));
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
  const names = readdirSync(directory, { recursive: true }).filter((name) => !name.endsWith('.DS_Store')).sort();
  const translated = [...TRANSLATED.values()].filter((set) => set.some((name) => names.includes(name))).flat();
  const expected = [...Object.keys(ICONS), ...BANNERS, ...SCREENSHOTS, ...translated, 'blueprints', BLUEPRINT].sort();
  if (names.join() !== expected.join()) {
    return [`the files are ${names.join(', ')}; expected exactly ${expected.join(', ')}`];
  }
  for (const name of expected.filter((file) => file.endsWith('.png'))) {
    const bytes = readFileSync(join(directory, name));
    const limit = LIMITS.find(([pattern]) => pattern.test(name))[1];
    if (bytes.length > limit) problems.push(`${name} is ${bytes.length} bytes, over ${limit}`);
    const [width, height] = pngSize(bytes);
    const named = /-(\d+)x(\d+)(?:-[a-z]+(?:_[A-Z]+)?)?\.png$/.exec(name);
    if (named && `${width}x${height}` !== `${named[1]}x${named[2]}`) problems.push(`${name} is ${width}x${height}`);
    if (ICONS[name] && createHash('sha256').update(bytes).digest('hex') !== ICONS[name]) {
      problems.push(`${name} is not the QR Code AI palm`);
    }
  }
  return problems;
}

const ENGINE = '@qrcode-ai-com/qrcode-barcode-scanner-wasm';
const BARCODE = 'code128 STOCK-4827';
// What each picture shows, in the codes of its photograph. The barcode of the small banner is under
// the size a scanner needs.
const CODES = { 'banner-772x250': ['qr_code'], 'banner-1544x500': [BARCODE, 'qr_code'],
  'screenshot-1': [BARCODE, 'qr_code'], 'screenshot-2': ['qr_code'], 'screenshot-3': ['qr_code'] };

/** The problems of the codes of localized pictures, read as a visitor's scanner reads them. */
export async function codeProblems(names, directory = ASSETS) {
  const engine = await import(ENGINE);
  engine.initSync({ module: readFileSync(fileURLToPath(import.meta.resolve(`${ENGINE}/qrcode-barcode-scanner_bg.wasm`))) });
  const problems = [];
  for (const name of names) {
    const [, picture, suffix] = /^(banner-\d+x\d+|screenshot-\d)-(.+)\.png$/.exec(name);
    const language = suffix === 'nb' ? 'no' : suffix.split('_')[0];
    const site = `qr_code https://qrcode-ai.com/${language}-`;
    const { detections } = engine.scan_image(new Uint8Array(readFileSync(join(directory, name))), 'full', undefined, undefined, 0);
    const read = detections.map(({ symbology, content }) => `${symbology} ${content.text}`).sort();
    const known = read.map((code) => (code.startsWith(site) ? 'qr_code' : code))
      .filter((code) => picture !== 'banner-772x250' || code !== BARCODE);
    if (known.join() !== CODES[picture].join()) problems.push(`${name} reads as ${read.join(', ') || 'nothing'}`);
  }
  return problems;
}

/**
 * Copies the picture `name` of the folder `from` in at most 256 colours, its photographs dithered. A
 * dither can cost a code: other ones are tried until the codes of a localized picture read, and the
 * picture stays as it is when none of them does.
 */
async function lighten(name, from) {
  for (const speed of [1, 3, 5]) {
    const { status, error, stderr } = spawnSync('pngquant', ['--force', '--strip', '--speed', String(speed),
      '--quality', '70-95', '--output', join(ASSETS, name), join(from, name)], { encoding: 'utf8' });
    if (error?.code === 'ENOENT') throw new Error('--screenshots needs pngquant (https://pngquant.org)');
    if (status !== 0) throw new Error(`pngquant refused ${name}: ${error ?? stderr}`);
    if (SCREENSHOTS.includes(name) || (await codeProblems([name])).length === 0) return;
  }
  copyFileSync(join(from, name), join(ASSETS, name));
}

const entry = process.argv[1] ? realpathSync(process.argv[1]) : null;
if (entry === realpathSync(fileURLToPath(import.meta.url))) {
  const localized = [...TRANSLATED.values()];
  let toRead = process.argv.includes('--read') ? localized.flat().filter((name) => existsSync(join(ASSETS, name))) : [];
  const index = process.argv.indexOf('--screenshots');
  if (index >= 0) {
    if (!process.argv[index + 1]) throw new Error('--screenshots needs a directory');
    const from = process.argv[index + 1];
    const sets = [SCREENSHOTS, ...localized].filter((set) => set.some((name) => existsSync(join(from, name))));
    if (sets.length === 0) throw new Error(`${from} has no picture of the directory page`);
    for (const name of sets.flat()) await lighten(name, from);
    toRead = [...new Set([...toRead, ...sets.flat().filter((name) => !SCREENSHOTS.includes(name))])];
  }
  const problems = assetProblems();
  if (problems.length === 0) problems.push(...await codeProblems(toRead));
  for (const text of problems) console.error(`problem: ${text}`);
  if (problems.length > 0) process.exit(1);
  console.log(`directory-assets/ is ready${toRead.length > 0 ? `, ${toRead.length} pictures read` : ''}`);
}
