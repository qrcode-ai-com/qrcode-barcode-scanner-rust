// SPDX-License-Identifier: MIT
// The images the Creative Cloud Marketplace listing asks for, written to build/listing/:
//   icon-48.png, icon-96.png, icon-192.png
//                     approved QR Code AI palm artwork at each Marketplace size
//   screenshot-1.png  1360 x 800: a document with a QR code and a barcode beside the panel's light
//   screenshot-2.png  screenshot, then its dark one
//
//   node scripts/listing-assets.mjs [--shots build/screenshots] [--out build/listing]
//                                   [--scene ../../docs/assets/scenes/skincare.jpg]
//
// The screenshots use the ones test/uxp-panel.mjs takes of the built plugin, so run that test
// first. With --scene, given to both scripts, the document is that picture, and the two files are
// the README's: compress them with `pngquant --quality 85-98 --speed 1` and save them as
// media/screenshot-light.png and media/screenshot-dark.png.
// Adobe's sizes for these images:
// https://developer.adobe.com/uxp/guides/how-to/distribution/listing/ (read 21 November 2026).
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';
import { listingIcons } from './icons.mjs';

const HERE = resolve(fileURLToPath(new URL('..', import.meta.url)));
const ROOT = resolve(HERE, '..', '..');
const option = (name, fallback) => {
  const index = process.argv.indexOf(name);
  return index > 0 ? process.argv[index + 1] : fallback;
};
const shots = resolve(option('--shots', join(HERE, 'build', 'screenshots')));
const out = resolve(option('--out', join(HERE, 'build', 'listing')));
const scene = option('--scene', '');

const SCREENSHOT = { width: 1360, height: 800 };

const dataUrl = (bytes) => `data:image/png;base64,${Buffer.from(bytes).toString('base64')}`;

function featuredHtml({ fixture, panel, dark }) {
  const workspace = dark ? '#202020' : '#bdbdbd';
  const chrome = dark ? '#323232' : '#f0f0f0';
  return `<!doctype html><html><head><meta charset="utf-8"><style>
  html, body { margin: 0; width: ${SCREENSHOT.width}px; height: ${SCREENSHOT.height}px; overflow: hidden; }
  body { background: #070a16; display: grid; grid-template-columns: 1fr 360px;
    gap: 40px; padding: 48px; box-sizing: border-box; }
  .document { background: ${workspace}; border-radius: 16px; display: grid; place-items: center; padding: 40px; }
  .document img { max-width: 100%; max-height: 100%; background: #fff;
    box-shadow: 0 0 0 4px #a98bff; }
  .panel { border-radius: 16px; overflow: hidden; background: ${chrome}; }
  .panel img { width: 100%; display: block; margin-top: -184px; } /* from the profile to the codes found */
  </style></head><body>
  <div class="document"><img src="${dataUrl(fixture)}" alt=""></div>
  <div class="panel"><img src="${dataUrl(panel)}" alt=""></div>
  </body></html>`;
}

/** The document at the left, and the panel beside it for the whole height. */
function sceneHtml({ picture, panel, dark }) {
  return `<!doctype html><html><head><meta charset="utf-8"><style>
  html, body { margin: 0; width: ${SCREENSHOT.width}px; height: ${SCREENSHOT.height}px; overflow: hidden; }
  body { background: url(${picture}) no-repeat left center / auto 100%; position: relative; }
  .panel { position: absolute; top: 0; right: 0; bottom: 0; width: 372px; overflow: hidden;
    background: ${dark ? '#323232' : '#f0f0f0'}; box-shadow: 0 0 36px rgba(0, 0, 0, 0.35); }
  .panel img { width: 100%; display: block; }
  </style></head><body>
  <div class="panel"><img src="${dataUrl(panel)}" alt=""></div>
  </body></html>`;
}

async function main() {
  mkdirSync(out, { recursive: true });
  const files = listingIcons();
  if (process.argv.includes('--icons-only')) {
    writeAssets(files);
    return;
  }
  const stage = mkdtempSync(join(tmpdir(), 'qrscan-photoshop-listing-'));
  const fixturePath = execFileSync('python3', [join(ROOT, 'scripts', 'destination-acceptance.py'),
    'stage', stage], { encoding: 'utf8' }).trim();
  const fixture = readFileSync(fixturePath);
  const browser = await chromium.launch();
  const page = await browser.newPage({ viewport: SCREENSHOT, deviceScaleFactor: 1 });
  for (const [name, dark] of [['screenshot-1.png', false], ['screenshot-2.png', true]]) {
    const panel = readFileSync(join(shots, `${scene ? 'scene' : 'panel'}-${dark ? 'dark' : 'light'}.png`));
    const html = scene
      ? sceneHtml({ picture: `data:image/jpeg;base64,${readFileSync(scene).toString('base64')}`, panel, dark })
      : featuredHtml({ fixture, panel, dark });
    await page.setContent(html, { waitUntil: 'load' });
    files[name] = await page.screenshot({ type: 'png' });
  }
  await browser.close();
  rmSync(stage, { recursive: true, force: true });
  writeAssets(files);
}

function writeAssets(files) {
  const receipt = {};
  for (const [name, bytes] of Object.entries(files)) {
    writeFileSync(join(out, name), bytes);
    const width = bytes.readUInt32BE(16);
    const height = bytes.readUInt32BE(20);
    receipt[name] = { width, height, bytes: bytes.length,
      sha256: createHash('sha256').update(bytes).digest('hex') };
    console.log(`${name}  ${width} x ${height}  ${bytes.length} bytes`);
  }
  for (const name of ['screenshot-1.png', 'screenshot-2.png']) {
    if (!(name in receipt)) continue;
    if (receipt[name].width !== SCREENSHOT.width || receipt[name].height !== SCREENSHOT.height) {
      throw new Error(`${name} does not have the size Adobe asks for`);
    }
  }
  writeFileSync(join(out, 'listing-assets.json'), `${JSON.stringify(receipt, null, 2)}\n`);
}

await main();
