// SPDX-License-Identifier: MIT
// The images the Canva listing form asks for, written to build/listing/:
//   icon-512.png      the app icon: 512 x 512, full bleed, opaque, no rounded corners, no text,
//                     drawn from code (three QR finder patterns and four barcode bars)
//   featured-1.png    2400 x 1800: the panel beside a cafe card whose QR code it read
//   featured-2.png    2400 x 1800: the panel beside a drink can whose barcode it read
//
//   node scripts/listing-assets.mjs [--shots build/screenshots] [--out build/listing]
//
// The featured images use the pictures that test/canva-csp.mjs takes of the panel, so run that test
// first; --shots takes a folder with the same two pictures from the Canva editor instead, 900 x 1800
// each. Canva takes two featured images at most. Its reviewer asks for the panel on the left in the
// light theme, so it is white, and its rules for an unaltered UI, few elements, colors of one family
// and a light tint behind them. The photographs are docs/assets/scenes of this repository. The rules:
// https://www.canva.dev/docs/apps/app-listing-guidelines/app-icon/ and
// https://www.canva.dev/docs/apps/app-listing-guidelines/featured-image/ (read 22 December 2026).
import { createHash } from 'node:crypto';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';
import { encodePng } from './png.mjs';

const HERE = resolve(fileURLToPath(new URL('..', import.meta.url)));
const option = (name, fallback) => {
  const index = process.argv.indexOf(name);
  return index > 0 ? process.argv[index + 1] : fallback;
};
const shots = resolve(option('--shots', join(HERE, 'build', 'screenshots')));
const out = resolve(option('--out', join(HERE, 'build', 'listing')));

const BACKGROUND = [0x07, 0x0A, 0x16];
const FINDER = [0xA9, 0x8B, 0xFF];
const BARS = [0x43, 0xDF, 0xD2];

// The art in module units on a 17 x 17 grid: finders of 7 modules, a gap of 3, and four bars.
function colourAt(mx, my) {
  const finder = (ox, oy) => {
    const x = mx - ox;
    const y = my - oy;
    if (x < 0 || y < 0 || x >= 7 || y >= 7) return false;
    return x < 1 || y < 1 || x >= 6 || y >= 6 || (x >= 2 && y >= 2 && x < 5 && y < 5);
  };
  if (finder(0, 0) || finder(10, 0) || finder(0, 10)) return FINDER;
  if (my >= 10 && my < 17) {
    for (const [from, to] of [[10, 11], [12, 14], [15, 15.8], [16.4, 17]]) {
      if (mx >= from && mx < to) return BARS;
    }
  }
  return null;
}

/** The icon as PNG bytes: the art inside Canva's keyline area, on an opaque full square. */
export function drawIcon(size = 512) {
  const samples = 8;
  const pad = 0.22;
  const module = (1 - 2 * pad) / 17;
  const rgba = new Uint8Array(size * size * 4);
  for (let py = 0; py < size; py += 1) {
    for (let px = 0; px < size; px += 1) {
      const sum = [0, 0, 0];
      for (let sy = 0; sy < samples; sy += 1) {
        for (let sx = 0; sx < samples; sx += 1) {
          const x = (px + (sx + 0.5) / samples) / size;
          const y = (py + (sy + 0.5) / samples) / size;
          const colour = colourAt((x - pad) / module, (y - pad) / module) ?? BACKGROUND;
          for (let c = 0; c < 3; c += 1) sum[c] += colour[c];
        }
      }
      const at = (py * size + px) * 4;
      for (let c = 0; c < 3; c += 1) rgba[at + c] = Math.round(sum[c] / (samples * samples));
      rgba[at + 3] = 255;
    }
  }
  return encodePng(size, size, rgba);
}

const dataUrl = (bytes, type) => `data:image/${type};base64,${Buffer.from(bytes).toString('base64')}`;

// A photograph for each kind of code, with the part of it to show and the tint behind it.
const FEATURED = [
  { shot: 'listing-qr-code.png', scene: 'cafe.jpg', tint: '#ffe9d6', view: '80 0 1150 1000' },
  { shot: 'listing-barcode.png', scene: 'drink.jpg', tint: '#ffe3dd', view: '80 0 1320 1000' },
];

// The panel fills the height at the left, as in the editor; the photograph is the focal point.
function featuredHtml({ photo, panel, tint, view }) {
  const [x, y, width, height] = view.split(' ').map(Number);
  return `<!doctype html><html><head><meta charset="utf-8"><style>
  body { margin: 0; width: 1200px; height: 900px; display: flex; background: ${tint}; }
  .panel { flex: none; width: 450px; height: 900px; box-shadow: 0 0 24px #5a1e0a26; }
  .design { flex: 1; min-width: 0; padding: 0 30px; display: grid; align-items: center; }
  .photo { position: relative; overflow: hidden; aspect-ratio: ${width} / ${height}; border-radius: 16px; box-shadow: 0 16px 40px #5a1e0a33; }
  .photo img { position: absolute; width: ${1500 / width * 100}%; left: ${-x / width * 100}%; top: ${-y / height * 100}%; }
  </style></head><body>
  <img class="panel" src="${dataUrl(panel, 'png')}" alt="">
  <div class="design"><div class="photo"><img src="${dataUrl(photo, 'jpeg')}" alt=""></div></div>
  </body></html>`;
}

async function main() {
  mkdirSync(out, { recursive: true });
  const files = { 'icon-512.png': drawIcon(512) };
  const browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 1200, height: 900 }, deviceScaleFactor: 2 });
  for (const [index, { shot, scene, tint, view }] of FEATURED.entries()) {
    const panel = readFileSync(join(shots, shot));
    if (panel.readUInt32BE(16) !== 900 || panel.readUInt32BE(20) !== 1800) throw new Error(`${shot} is not 900 x 1800`);
    const photo = readFileSync(join(HERE, '..', '..', 'docs', 'assets', 'scenes', scene));
    await page.setContent(featuredHtml({ photo, panel, tint, view }), { waitUntil: 'load' });
    await page.evaluate(() => Promise.all([...document.images].map((image) => image.decode())));
    files[`featured-${index + 1}.png`] = await page.screenshot({ type: 'png' });
  }
  await browser.close();
  const receipt = {};
  for (const [name, bytes] of Object.entries(files)) {
    writeFileSync(join(out, name), bytes);
    const width = bytes.readUInt32BE(16);
    const height = bytes.readUInt32BE(20);
    receipt[name] = { width, height, bytes: bytes.length,
      sha256: createHash('sha256').update(bytes).digest('hex') };
    console.log(`${name}  ${width} x ${height}  ${bytes.length} bytes`);
  }
  if (receipt['icon-512.png'].width !== 512 || [1, 2].some((n) => {
    const item = receipt[`featured-${n}.png`];
    return item.width !== 2400 || item.height !== 1800;
  })) {
    throw new Error('an image does not have the size Canva asks for');
  }
  writeFileSync(join(out, 'listing-assets.json'), `${JSON.stringify(receipt, null, 2)}\n`);
}

await main();
