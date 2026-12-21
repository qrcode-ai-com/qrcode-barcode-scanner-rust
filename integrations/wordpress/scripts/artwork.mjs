// The drawn pictures of the plugin's directory page, rendered with Playwright's Chromium:
//
//   node scripts/artwork.mjs
//
//   directory-assets/banner-772x250.png and banner-1544x500.png, the page's header;
//   test/shelf-label.png, the label the Playground test reads for the screenshots.
//
// The QR code and the Code 128 barcode in them are cut from fixtures/symbology/
// mixed-code128-qr.png, so every picture still reads: the unit tests scan the large banner and
// the label with the pinned engine and require the two exact values. The palm is the icon of
// directory-assets/. The text is set in Geist when it is installed, and in the system font
// otherwise: compare the pictures by eye after rendering them on another machine.
import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';

const HERE = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const picture = (path) => `data:image/png;base64,${readFileSync(join(HERE, path)).toString('base64')}`;
const FIXTURE = picture('../../fixtures/symbology/mixed-code128-qr.png');
const PALM = picture('directory-assets/icon-256x256.png');
const QR_TEXT = 'https://qrc-ai.com/76xMa';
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
  body { width: 772px; height: 250px; display: flex; align-items: center; justify-content: space-between;
    padding: 0 34px; background: linear-gradient(120deg, #f5f3ff 0%, #eef3ff 48%, #e6f8f6 100%); }
  .words { width: 324px; }
  .words img { width: 58px; height: 58px; display: block; }
  h1 { margin-top: 15px; font-size: 29px; line-height: 1.12; letter-spacing: -0.025em; font-weight: 700; }
  .words p { margin-top: 10px; font-size: 14.5px; line-height: 1.4; color: #47506a; }
  .card { background: #fff; border: 1px solid #dfe4f1; border-radius: 14px; box-shadow: 0 10px 28px rgb(40 50 110 / 12%); }
  .label { display: flex; flex-direction: column; align-items: center; gap: 8px; padding: 12px; }
  .reads { display: grid; gap: 10px; }
  .read { padding: 11px 14px; width: 206px; }
  .read p { font-size: 11.5px; color: #5d6681; }
  .read code { display: block; margin-top: 3px; font-size: 12.5px; font-weight: 600; white-space: nowrap; }
  .right { display: flex; align-items: center; gap: 12px; }
</style>
<div class="words"><img src="${PALM}" alt="">
  <h1>Read QR codes and barcodes on your site</h1>
  <p>A block and a shortcode. The image stays in the visitor’s browser.</p></div>
<div class="right">
  <div class="card label">${code('qr', 122)}${code('barcode', 122)}</div>
  <div class="reads">
    <div class="card read"><p>QR Code · Link</p><code>${QR_TEXT}</code></div>
    <div class="card read"><p>Code 128 · Text</p><code>${BARCODE_TEXT}</code></div>
  </div>
</div>`;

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

const browser = await chromium.launch();
try {
  for (const [html, width, height, scale, path] of [
    [banner, 772, 250, 1, 'directory-assets/banner-772x250.png'],
    [banner, 772, 250, 2, 'directory-assets/banner-1544x500.png'],
    [label, 900, 1100, 1, 'test/shelf-label.png'],
  ]) {
    const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: scale });
    await page.setContent(html);
    await page.evaluate(() => document.fonts.ready);
    writeFileSync(join(HERE, path), await page.screenshot());
    await page.close();
    console.log(path);
  }
} finally {
  await browser.close();
}
