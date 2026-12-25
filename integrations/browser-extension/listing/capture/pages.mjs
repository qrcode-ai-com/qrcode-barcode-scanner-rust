// The pages the store pictures are staged on: the sites of invented shops and places, each around
// one scene, with the words of sites.json, the plain browser window drawn around every captured
// page, and the promotional tiles. Nothing here draws the extension: its pages are captured, then
// placed.
//
// Sizes are CSS pixels at a device scale of 1.25: 1024 x 640 here is a picture of 1280 x 800.

export const WINDOW = { width: 1024, height: 640 };
export const BAR = 48;

const SYSTEM = "system-ui, -apple-system, 'Segoe UI', Roboto, sans-serif";
const TEXT = `Geist, ${SYSTEM}`;
// Japanese is set in the Noto Sans JP of --fonts when it is there; Latin letters stay in Geist.
const family = (lang) => (lang === 'ja' ? `Geist, 'Noto Sans JP', ${SYSTEM}` : TEXT);
// The Geist tried here drew the small omega as a small capital: Greek takes the system's letters.
const greek = (text) => (/\p{Script=Greek}/u.test(text) ? ' class="greek"' : '');
const escape = (text) => String(text).replace(/&/g, '&amp;').replace(/</g, '&lt;')
  .replace(/"/g, '&quot;');

const sheet = (css, { fonts, lang = 'en', dir = 'ltr' }) => `<!doctype html>
<html lang="${lang}" dir="${dir}"><head><meta charset="utf-8">
<link rel="icon" href="data:,">${fonts ? '<link rel="stylesheet" href="/fonts/fonts.css">' : ''}
<style>* { box-sizing: border-box; margin: 0; } html, body { height: 100%; overflow: hidden; }
body { font: 14px/1.45 ${family(lang)}; -webkit-font-smoothing: antialiased; } img { display: block; }
:lang(ko) { word-break: keep-all; }
.greek { font-family: ${SYSTEM}; }
${css}</style></head><body>`;

// ------------------------------------------------------------------ the invented sites

// Each takes the words of sites.json for one language, the address of its photograph, the language
// and its direction, whether fonts are served, and `right`, where the QR code of the photograph
// ends, as a part of its width.
const links = (words) => words.map((word) => `<span>${escape(word)}</span>`).join('');

/** A fruit shop: the order page of a parcel of lemons. */
const parcel = ({ words, photo, fonts, lang, dir }) => `${sheet(`
body { background: #fffaf0; color: #0a1a5c; }
header { height: 52px; display: flex; align-items: center; gap: 22px; padding: 0 24px;
  font-weight: 500; white-space: nowrap; }
header b { font: 800 27px/1 'Bricolage Grotesque', ${family(lang)}; font-stretch: 80%; color: #0b2fd6;
  letter-spacing: -.02em; margin-inline-end: auto; }
header i { font-style: normal; background: #ffd21a; border-radius: 99px; padding: 4px 12px; }
.photo { width: 100%; height: 390px; object-fit: cover; }
.order { padding: 20px 24px; display: grid; grid-template-columns: 1fr auto; gap: 14px 20px; }
h1 { font: 800 26px/1.05 'Bricolage Grotesque', ${family(lang)}; letter-spacing: -.02em; }
.order p { margin-top: 5px; color: #3f4c85; }
.go { align-self: center; background: #0b2fd6; color: #fff; border-radius: 99px; padding: 12px 20px;
  font-weight: 600; white-space: nowrap; }
ol { grid-column: 1 / -1; list-style: none; padding: 0; display: grid;
  grid-template-columns: repeat(3, 1fr); gap: 8px; font-size: 13px; color: #5a659a; }
li { border-top: 4px solid #e6dfc8; padding-top: 7px; }
li:first-child { border-color: #ffc400; color: #0a1a5c; font-weight: 600; }
`, { fonts, lang, dir })}<header><b>${escape(words.brand)}</b>${links(words.links)}
<i>${escape(words.basket)}</i></header><img class="photo" src="${photo}" alt="">
<section class="order"><div><h1>${escape(words.title)}</h1><p>${escape(words.order)}</p></div>
<span class="go">${escape(words.follow)}</span>
<ol>${words.steps.map((step) => `<li>${escape(step)}</li>`).join('')}</ol></section></body></html>`;

// The extension covers a side of the two pages below: their words stay at the other one, in a
// language written from right to left too, and so does the card with the code.

/** An open-air concert: its poster on a wall at night. The popup hangs at the right, from x = 604:
 * a photograph whose poster is there moves to the left, up to the end of the poster. */
const concert = ({ words, photo, fonts, lang, dir, right }) => {
  const moved = Math.max(0, Math.round(right * 808 + 26 - 588));
  const fade = moved ? 588 : 560;
  return `${sheet(`
body { background: #170330; color: #ffe3f3; font-family: Archivo, ${family(lang)}; }
header { height: 54px; display: flex; align-items: center; gap: 26px; padding: 0 28px;
  font-weight: 550; white-space: nowrap; } [dir=rtl] header { padding-right: 448px; }
header b { font-size: 25px; font-weight: 850; letter-spacing: -.045em; margin-inline-end: 12px; }
.photo { position: absolute; left: -${moved}px; width: 808px; height: 539px; }
body::after { content: ''; position: absolute; left: ${fade}px; top: 54px; width: ${1024 - fade}px;
  height: 539px; background: linear-gradient(90deg, #17033000, #170330 ${801 - moved - fade}px); }
`, { fonts, lang, dir })}<header><b>${escape(words.brand)}</b>${links(words.links)}</header>
<img class="photo" src="${photo}" alt=""></body></html>`;
};

/** The side of the café's page that the scanner's window takes: the one without the card. */
export const freeSide = (right) => (right > 0.6 ? 'left' : 'right');

/** A café: the page of its menu, with the card that stands on its tables. */
const cafe = ({ words, photo, fonts, lang, dir, right }) => `${sheet(`
body { background: #fff3e4; color: #5a1f0c; }
header { height: 58px; display: flex; align-items: center; gap: 26px; padding: 0 28px;
  font-weight: 550; white-space: nowrap; }
${freeSide(right) === 'right' ? '[dir=rtl] header { padding-right: 476px; }'
    : '[dir=ltr] header { padding-left: 476px; }'}
header b { font: 700 27px/1 Fraunces, ${lang === 'ja' ? "'Kaisei Decol'" : "'New York'"}, Georgia, serif;
  letter-spacing: -.02em; margin-inline-end: 12px; }
.photo { width: 1024px; height: 534px; object-fit: cover; object-position: 50% ${lang === 'it' ? 31 : 40}%; }
`, { fonts, lang, dir })}<header><b>${escape(words.brand)}</b>${links(words.links)}</header>
<img class="photo" src="${photo}" alt=""></body></html>`;

export const SITES = { parcel, concert, cafe };

// ------------------------------------------------------------------ the window

const LOCK = `<svg width="11" height="13" viewBox="0 0 11 13" fill="none" stroke="currentColor"
stroke-width="1.5"><rect x="1" y="5.5" width="9" height="6.5" rx="1.6"/><path
d="M3 5.5V3.6a2.5 2.5 0 0 1 5 0v1.9"/></svg>`;

/**
 * Captured pages in plain browser windows that fill the picture, square corners and no padding,
 * as the stores ask. A window is { x, y, width, height, image, address } plus `icon` (the
 * address belongs to the extension), `dark`, `active` (the toolbar button is pressed) and
 * `front` (it lies over another window). `popup` is { image, x, height, dark }.
 */
export function desktop({ windows, popup, logo, fonts, lang }) {
  const one = (w) => `<section class="window ${w.dark ? 'dark' : ''} ${w.front ? 'front' : ''}"
style="left:${w.x}px;top:${w.y}px;width:${w.width}px;height:${w.height}px"><div class="bar">
<span class="dots"><i></i><i></i><i></i></span><span class="address">${w.icon
    ? `<img src="${logo}" width="15" height="15" alt="">` : LOCK}<span dir="auto"${greek(w.address)}>${escape(w.address)}</span>
</span>${w.icon ? '' : `<span class="button ${w.active ? 'active' : ''}"><img src="${logo}"
width="20" height="20" alt=""></span>`}</div><img class="page" src="${w.image}"
style="width:${w.width}px" alt=""></section>`;
  return `${sheet(`
body { position: relative; background: #dfe3ee; }
.window { position: absolute; overflow: hidden; background: #fff; color: #4a546e; }
.window + .window { border-left: 1px solid #cdd3e2; }
.window.dark { background: #0d1120; color: #aab4cf; border-color: #29304b; }
.front { border: 1px solid #cdd3e2; border-radius: 12px;
  box-shadow: 0 24px 60px rgb(20 12 6 / 42%), 0 3px 10px rgb(20 12 6 / 22%); }
.bar { height: ${BAR}px; display: flex; align-items: center; gap: 12px; padding: 0 12px;
  background: #eef0f6; }
.dark .bar { background: #1b2136; }
.dots { display: flex; gap: 6px; } .dots i { width: 10px; height: 10px; border-radius: 50%;
  background: #c3c9d9; } .dark .dots i { background: #414b6b; }
.address { flex: 1; min-width: 0; height: 28px; border-radius: 14px; background: #fff;
  display: flex; align-items: center; gap: 8px; padding: 0 12px; font-size: 13px;
  font-weight: 500; white-space: nowrap; }
.dark .address { background: #0d1120; }
.button { width: 30px; height: 30px; border-radius: 8px; display: grid; place-items: center; }
.active { background: #d5ccfb; } .dark .active { background: #4b3f8f; }
.popup { position: absolute; top: ${BAR - 3}px; overflow: hidden; border-radius: 12px;
  width: 400px; box-shadow: 0 22px 60px rgb(4 2 20 / 55%), 0 0 0 1px rgb(120 130 170 / 38%); }
.popup img { width: 400px; }
`, { fonts, lang })}${windows.map(one).join('')}${popup ? `<div class="popup"
style="left:${popup.x}px;height:${popup.height}px"><img src="${popup.image}" alt=""></div>` : ''}
</body></html>`;
}

// ------------------------------------------------------------------ the promotional tiles

// The words of a tile: the headline of the English store page, or, in another language, the name of
// the extension with one line under it. Scripts with tall letters, or whose letters join, keep
// their own spacing. save() makes the headline smaller until it fits. A word with a hyphen stays
// whole; "|" marks where a long word, or a name without spaces, may break, with a hyphen between
// Latin letters; "_" is a space where the line does not break. A name with new lines breaks there
// and nowhere else; the line under it may hold one too.
const tight = (text) => /^[\p{Script=Latin}\p{Script=Greek}\p{Script=Cyrillic}\P{L}]*$/u.test(text);
const broken = (title) => (title.includes('\n') ? title.split('\n')
  .map((row) => `<span style="white-space:nowrap">${escape(row)}</span>`).join('<br>') : wrapped(title));
const wrapped = (title) => escape(title)
  .replaceAll('|', tight(title) ? '&shy;' : '&#8203;').replaceAll('_', '&nbsp;').split(' ')
  .map((word) => (word.includes('-') ? `<span style="white-space:nowrap">${word}</span>` : word))
  .join(' ');
const headline = ({ language, dir, title, line }, most) => `<h1 data-fit lang="${language}"
dir="${dir}"${greek(title)} style="font-size:${most}px;${tight(title) ? ''
    : 'letter-spacing:0;line-height:1.22;word-break:keep-all;'}"
>${broken(title)}</h1>${line ? `<div${greek(line)}><p class="line" lang="${language}" dir="${dir}">${
    escape(line).replaceAll('\n', '<br>')}</p></div>` : ''}`;

/** Where the parcel's photo lies in the two tiles, from the corners of its QR code. In the wide tile
 * it is enlarged until the label ends before the results; in the small one the code keeps its place. */
function placed(corners) {
  const [x, y] = ['x', 'y'].map((axis) => corners.map((point) => point[axis]));
  const zoom = Math.min(1.27, Math.max(1, 276 / (776 - Math.max(...x) * 776 / 1500)));
  const width = Math.round(776 * zoom);
  const middle = (Math.min(...y) + Math.max(...y)) / 2 * width / 1500;
  const within = (value, most) => Math.round(Math.min(most, Math.max(0, value)));
  return { wide: { width, left: width - 776, top: within(middle - 191, width / 1.5 - 448) },
    small: { left: within(Math.min(...x) * 562 / 1500 - 17, 562 - 264),
      top: within(Math.min(...y) * 562 / 1500 - 35, 562 / 1.5 - 280) } };
}

/** The wide tile: the parcel, the two results the extension shows for it, and a few words. */
export const marquee = ({ photo, corners, results, logo, name, words, fonts }) => `${sheet(`
body { background: #0b2fd6; color: #fff; position: relative; }
.photo { position: absolute; left: 0; top: 0; width: 776px; height: 448px; overflow: hidden; }
.photo img { position: absolute; width: ${placed(corners).wide.width}px;
  left: -${placed(corners).wide.left}px; top: -${placed(corners).wide.top}px; }
.words { position: absolute; left: 826px; top: 0; width: 272px; height: 448px; display: flex;
  flex-direction: column; justify-content: center; padding: 28px 0; }
.name { display: flex; align-items: center; gap: 12px; font-weight: 600; font-size: 16px;
  line-height: 1.2; margin-bottom: 26px; }
h1 { line-height: 1; font-weight: 800; letter-spacing: -.045em; }
.line { font-size: 20px; line-height: 1.35; margin-top: 20px; }
.results { position: absolute; left: 526px; top: 98px; width: 274px; border-radius: 14px;
  background: #fff; padding: 9px; box-shadow: 0 24px 50px rgb(50 26 0 / 50%); }
.results img { width: 256px; } .results img + img { margin-top: 8px; }
`, { fonts,
  lang: words.language })}<div class="photo"><img src="${photo}" alt=""></div><div class="results">${results.map((image) =>
    `<img src="${image}" alt="">`).join('')}</div>
<div class="words"><p class="name" dir="${words.dir}"><img src="${logo}" width="44" height="44" alt="">
<span>${escape(name).replace('Barcode', '<br>Barcode')}</span></p>${headline(words, 53)}</div>
</body></html>`;

/** The small tile, read at 440 x 280 and at half that size. */
export const smallTile = ({ photo, corners, logo, words, fonts }) => `${sheet(`
body { display: flex; background: #0b2fd6; color: #fff; }
.words { width: 176px; padding: 20px 14px 20px 20px; display: flex; flex-direction: column;
  justify-content: space-between; gap: 14px; }
h1 { line-height: .98; font-weight: 800; letter-spacing: -.045em; }
.photo { flex: 1; min-width: 0; height: 100%; background: url(${photo}) no-repeat -${placed(corners).small.left}px -${placed(corners).small.top}px / 562px; }
`, { fonts, lang: words.language })}<div class="words" style="${words.dir === 'rtl'
    ? 'order:1;padding:20px 20px 20px 14px' : ''}"><img src="${logo}" width="52"
height="52" alt="" style="align-self:${words.dir === 'rtl' ? 'flex-end' : 'flex-start'}">
${headline(words, 29)}</div><div class="photo"></div></body></html>`;
