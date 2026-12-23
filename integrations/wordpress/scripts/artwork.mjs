// The drawn pictures of the plugin's directory page, rendered with Playwright's Chromium:
//
//   node scripts/artwork.mjs [--scenes ../../docs/assets/scenes] [--only banner|label]
//       [--locale en_US] [--out directory-assets]
//
//   directory-assets/banner-772x250.png and banner-1544x500.png, the page's header;
//   test/shelf-label.png, the label the Playground test reads for the screenshots.
//
// With another LOCALE it writes the banner alone, under OUT, with the words of scripts/sites.json and
// the name the directory shows to the readers of that language (banner-772x250-fr.png).
//
// The banner shows the parcel of docs/assets/scenes. The QR code and the Code 128 barcode of the
// label are cut from fixtures/symbology/mixed-code128-qr.png. Both hold the same two codes, and
// the unit tests scan the large banner and the label with the pinned engine and require the two
// exact values. The palm is the icon of directory-assets/. The text is set in Geist when it is
// installed, and in the system font otherwise: compare the pictures by eye after rendering them
// on another machine.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { basename, dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';

const HERE = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const picture = (path) => `data:image/png;base64,${readFileSync(join(HERE, path)).toString('base64')}`;
const FIXTURE = picture('../../fixtures/symbology/mixed-code128-qr.png');
const PALM = picture('directory-assets/icon-256x256.png');
const option = (name, fallback) => {
  const index = process.argv.indexOf(name);
  return index >= 0 && process.argv[index + 1] ? process.argv[index + 1] : fallback;
};
const scenes = resolve(option('--scenes', join(HERE, '../../docs/assets/scenes')));
const { image: parcel } = JSON.parse(readFileSync(join(scenes, 'scenes.json'), 'utf8')).scenes
  .find(({ name }) => name === 'parcel');
const PARCEL = `data:image/jpeg;base64,${readFileSync(join(scenes, parcel.file)).toString('base64')}`;
const locale = option('--locale', 'en_US');
const words = JSON.parse(readFileSync(join(HERE, 'scripts', 'sites.json'), 'utf8'))[locale];
if (!words) throw new Error(`scripts/sites.json has no ${locale}`);
const translated = locale !== 'en_US';
if (translated && !process.argv.includes('--out')) throw new Error(`the banner of ${locale} needs --out`);
const out = resolve(option('--out', join(HERE, 'directory-assets')));
const suffix = words.suffix && `-${words.suffix}`;
const only = option('--only', '');
const BARCODE_TEXT = 'STOCK-4827';

// One code of the 1666 x 1120 fixture, with its quiet zone, `width` CSS pixels wide.
const CODES = { qr: [594, 48, 1015, 1015], barcode: [56, 453, 482, 214] };
function code(name, width) {
  const [x, y, w, h] = CODES[name];
  const scale = width / w;
  return `<div style="width:${width}px;height:${h * scale}px;background:#fff url(${FIXTURE}) no-repeat ${-x * scale}px ${-y * scale}px / ${1666 * scale}px ${1120 * scale}px"></div>`;
}

const STYLE = `
  * { box-sizing: border-box; margin: 0; }
  body { font-family: Geist, system-ui, sans-serif; color: #12182b; -webkit-font-smoothing: antialiased; }
  code { font-family: 'Geist Mono', ui-monospace, monospace; }
`;

const banner = `<style>${STYLE}
  body { width: 772px; height: 250px; display: flex; overflow: hidden; background: #fff4d2; color: #0a1a5c; }
  .words { width: 300px; flex: none; padding: 0 14px 0 30px; display: flex; flex-direction: column; justify-content: center; }
  .words img { width: 50px; height: 50px; display: block; }
  h1 { margin-top: 16px; font-size: 32px; line-height: 1; letter-spacing: -0.045em; font-weight: 800; }
  :lang(ja) h1 { margin-top: 12px; font: 800 28px/1.18 'Noto Sans JP', 'Hiragino Sans', sans-serif; letter-spacing: 0; }
  .photo { flex: 1; background: url(${PARCEL}) no-repeat -30px -18px / 502px; }
</style>
<div class="words"><img src="${PALM}" alt=""><h1>${words.banner}</h1></div>
<div class="photo"></div>`;

const label = `<style>${STYLE}
  body { width: 900px; height: 1100px; display: grid; place-items: center; background: #e9e4da; }
  .tag { width: 700px; padding: 54px 56px 48px; background: #fff; border-radius: 26px; box-shadow: 0 22px 60px rgb(60 45 20 / 22%); }
  h1 { font-size: 54px; line-height: 1.1; letter-spacing: -0.02em; }
  .tag > p { margin-top: 10px; font-size: 27px; color: #5b5b5b; }
  .codes { margin-top: 26px; display: grid; justify-items: center; gap: 22px; }
  .codes code { font-size: 30px; font-weight: 600; letter-spacing: 0.06em; }
</style>
<div class="tag"><h1>Canvas tote bag</h1><p>Scan the QR code for the product page.</p>
  <div class="codes">${code('qr', 440)}${code('barcode', 440)}<code>${BARCODE_TEXT}</code></div></div>`;

mkdirSync(out, { recursive: true });
const browser = await chromium.launch({ channel: 'chromium' });
try {
  for (const [html, width, height, scale, path] of [
    [banner, 772, 250, 1, join(out, `banner-772x250${suffix}.png`)],
    [banner, 772, 250, 2, join(out, `banner-1544x500${suffix}.png`)],
    ...(translated ? [] : [[label, 900, 1100, 1, join(HERE, 'test', 'shelf-label.png')]]),
  ]) {
    if (only && !basename(path).includes(only)) continue;
    const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: scale });
    await page.setContent(`<!DOCTYPE html><html lang="${locale.split('_')[0]}">${html}`);
    await page.evaluate(() => document.fonts.ready);
    // A longer title is set a little smaller, on three lines clear of the photograph.
    if (html === banner && locale !== 'ja') {
      await page.evaluate(() => {
        const title = document.querySelector('h1');
        for (let size = 32; title.offsetHeight > 3 * size && size > 26; size -= 1) title.style.fontSize = `${size - 1}px`;
      });
    }
    writeFileSync(path, await page.screenshot());
    await page.close();
    console.log(path);
  }
} finally {
  await browser.close();
}
