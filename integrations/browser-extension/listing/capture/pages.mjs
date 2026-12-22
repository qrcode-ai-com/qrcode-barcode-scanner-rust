// The pages the store pictures are staged on: the sites of invented shops and places, each around
// one scene of docs/assets/scenes, the plain browser window drawn around every captured page, and
// the promotional tiles. Nothing here draws the extension: its pages are captured, then placed.
//
// Sizes are CSS pixels at a device scale of 1.25: 1024 x 640 here is a picture of 1280 x 800.

export const WINDOW = { width: 1024, height: 640 };
export const BAR = 48;

const TEXT = "Geist, system-ui, -apple-system, 'Segoe UI', Roboto, sans-serif";
const escape = (text) => String(text).replace(/&/g, '&amp;').replace(/</g, '&lt;')
  .replace(/"/g, '&quot;');

const sheet = (css, fonts) => `<!doctype html><html lang="en"><head><meta charset="utf-8">
<link rel="icon" href="data:,">${fonts ? '<link rel="stylesheet" href="/fonts/fonts.css">' : ''}
<style>* { box-sizing: border-box; margin: 0; } html, body { height: 100%; overflow: hidden; }
body { font: 14px/1.45 ${TEXT}; -webkit-font-smoothing: antialiased; } img { display: block; }
${css}</style></head><body>`;

// ------------------------------------------------------------------ the invented sites

/** A fruit shop: the order page of a parcel of lemons. */
const parcel = (fonts) => `${sheet(`
body { background: #fffaf0; color: #0a1a5c; }
header { height: 52px; display: flex; align-items: center; gap: 22px; padding: 0 24px;
  font-weight: 500; }
header b { font: 800 27px/1 'Bricolage Grotesque', ${TEXT}; font-stretch: 80%; color: #0b2fd6;
  letter-spacing: -.02em; margin-right: auto; }
header i { font-style: normal; background: #ffd21a; border-radius: 99px; padding: 4px 12px; }
.photo { width: 100%; height: 390px; object-fit: cover; }
.order { padding: 20px 24px; display: grid; grid-template-columns: 1fr auto; gap: 14px 20px; }
h1 { font: 800 26px/1.05 'Bricolage Grotesque', ${TEXT}; letter-spacing: -.02em; }
.order p { margin-top: 5px; color: #3f4c85; }
.go { align-self: center; background: #0b2fd6; color: #fff; border-radius: 99px; padding: 12px 20px;
  font-weight: 600; }
ol { grid-column: 1 / -1; list-style: none; padding: 0; display: grid;
  grid-template-columns: repeat(3, 1fr); gap: 8px; font-size: 13px; color: #5a659a; }
li { border-top: 4px solid #e6dfc8; padding-top: 7px; }
li.done { border-color: #ffc400; color: #0a1a5c; font-weight: 600; }
`, fonts)}<header><b>Agrumo</b><span>Boxes</span><span>Orchard</span><i>Basket 1</i></header>
<img class="photo" src="/photos/parcel.jpg" alt="">
<section class="order"><div><h1>Winter lemons, 4 kg</h1><p>Order 4827, packed today</p></div>
<span class="go">Follow my parcel</span>
<ol><li class="done">Packed</li><li>On its way</li><li>At your door</li></ol></section></body></html>`;

/** An open-air concert: its poster on a wall at night. The popup covers the right of the page. */
const concert = (fonts) => `${sheet(`
body { background: #170330; color: #ffe3f3; font-family: Archivo, ${TEXT}; }
header { height: 54px; display: flex; align-items: center; gap: 26px; padding: 0 28px;
  font-weight: 550; } header b { font-size: 25px; font-weight: 850; letter-spacing: -.045em;
  margin-right: 12px; }
.photo { width: 808px; height: 539px; }
body::after { content: ''; position: absolute; left: 560px; top: 54px; width: 464px; height: 539px;
  background: linear-gradient(90deg, #17033000, #170330 52%); }
`, fonts)}<header><b>Ondaluna</b><span>Line-up</span><span>Tickets</span><span>Getting there</span>
</header><img class="photo" src="/photos/concert.jpg" alt=""></body></html>`;

/** A café: the page about its tables, with the Wi-Fi card that stands on them. */
const cafe = (fonts) => `${sheet(`
body { background: #fff3e4; color: #5a1f0c; }
header { height: 58px; display: flex; align-items: center; gap: 26px; padding: 0 28px;
  font-weight: 550; } header b { font: 700 27px/1 Fraunces, 'New York', Georgia, serif;
  letter-spacing: -.02em; margin-right: 12px; }
.photo { width: 1024px; height: 534px; object-fit: cover; object-position: 50% 40%; }
`, fonts)}<header><b>Terra</b><span>Menu</span><span>Our tables</span><span>Opening hours</span>
</header><img class="photo" src="/photos/cafe.jpg" alt=""></body></html>`;

/** A soda: the product page of one can. */
const drink = (fonts) => `${sheet(`
body { background: #ffeedb; color: #9c0726; }
header { height: 56px; display: flex; align-items: center; gap: 22px; padding: 0 24px;
  font-weight: 550; } header b { font: 400 28px/1 'Bagel Fat One', ${TEXT}; color: #d3122f;
  margin-right: auto; } header i { font-style: normal; background: #d3122f; color: #ffeedb;
  border-radius: 99px; padding: 4px 13px; }
.photo { width: 100%; height: 342px; object-fit: cover; }
.soda { padding: 22px 24px; display: grid; grid-template-columns: 1fr auto; gap: 16px; }
h1 { font: 800 29px/1.05 'Bricolage Grotesque', ${TEXT}; letter-spacing: -.025em; }
.soda p { margin-top: 6px; color: #7d3a38; } .add { align-self: center; background: #d3122f;
  color: #fff6ec; border-radius: 99px; padding: 12px 22px; font-weight: 650; }
ul { grid-column: 1 / -1; list-style: none; padding: 0; display: flex; gap: 8px; font-size: 13px;
  font-weight: 550; color: #1d5a34; } li { border: 1.5px solid #1d5a3455; border-radius: 99px;
  padding: 5px 13px; }
`, fonts)}<header><b>Volpina</b><span>Sodas</span><span>Our fruit</span><i>Basket 2</i></header>
<img class="photo" src="/photos/drink.jpg" alt="">
<section class="soda"><div><h1>Blood orange soda</h1><p>330 ml can, sold by twelve</p></div>
<span class="add">Add to basket</span>
<ul><li>Real juice</li><li>Lightly sparkling</li><li>No sweetener</li></ul></section></body></html>`;

export const SITES = {
  parcel: { host: 'agrumo.example', path: '/orders/4827', page: parcel },
  concert: { host: 'ondaluna.example', path: '/14-august', page: concert },
  cafe: { host: 'terra.example', path: '/our-tables', page: cafe },
  drink: { host: 'volpina.example', path: '/sodas/blood-orange', page: drink },
};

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
export function desktop({ windows, popup, logo }) {
  const one = (w) => `<section class="window ${w.dark ? 'dark' : ''} ${w.front ? 'front' : ''}"
style="left:${w.x}px;top:${w.y}px;width:${w.width}px;height:${w.height}px"><div class="bar">
<span class="dots"><i></i><i></i><i></i></span><span class="address">${w.icon
    ? `<img src="${logo}" width="15" height="15" alt="">` : LOCK}<span>${escape(w.address)}</span>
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
`)}${windows.map(one).join('')}${popup ? `<div class="popup"
style="left:${popup.x}px;height:${popup.height}px"><img src="${popup.image}" alt=""></div>` : ''}
</body></html>`;
}

// ------------------------------------------------------------------ the promotional tiles

/** The wide tile: the parcel, the two results the extension shows for it, and a few words. */
export const marquee = ({ photo, results, logo, name }) => `${sheet(`
body { background: #0b2fd6; color: #fff; position: relative; }
.photo { position: absolute; left: 0; top: 0; width: 776px; height: 448px; object-fit: cover;
  object-position: 50% 44%; }
.words { position: absolute; left: 826px; top: 0; width: 272px; height: 448px; display: flex;
  flex-direction: column; justify-content: center; }
.name { display: flex; align-items: center; gap: 12px; font-weight: 600; font-size: 16px;
  line-height: 1.2; margin-bottom: 26px; }
h1 { font-size: 53px; line-height: .97; font-weight: 800; letter-spacing: -.05em; }
.results { position: absolute; left: 526px; top: 98px; width: 274px; border-radius: 14px;
  background: #fff; padding: 9px; box-shadow: 0 24px 50px rgb(50 26 0 / 50%); }
.results img { width: 256px; } .results img + img { margin-top: 8px; }
`)}<img class="photo" src="${photo}" alt=""><div class="results">${results.map((image) =>
    `<img src="${image}" alt="">`).join('')}</div>
<div class="words"><p class="name"><img src="${logo}" width="44" height="44" alt=""><span>${
  escape(name).replace('Barcode', '<br>Barcode')}</span></p><h1>Scan QR codes and barcodes in images</h1></div>
</body></html>`;

/** The small tile, read at 440 x 280 and at half that size. */
export const smallTile = ({ photo, logo }) => `${sheet(`
body { display: flex; background: #0b2fd6; color: #fff; }
.words { width: 170px; padding: 20px 0 20px 20px; display: flex; flex-direction: column;
  justify-content: space-between; }
h1 { font-size: 29px; line-height: .98; font-weight: 800; letter-spacing: -.045em; }
.photo { flex: 1; min-width: 0; height: 100%; background: url(${photo}) no-repeat -233px -72px / 562px; }
`)}<div class="words"><img src="${logo}" width="52" height="52" alt="">
<h1>Scan QR codes and barcodes</h1></div><div class="photo"></div></body></html>`;
